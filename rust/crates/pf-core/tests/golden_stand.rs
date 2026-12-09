//! Golden test of the tree stand planner (`stand_<world>.txt`, the "stand" section of `GoldenDump`): for forest chunks of
//! four worlds the Java plans (`TreeStandPlan.of`) and what they are made of — the stand map per column, the crown
//! sites and territories of the kept candidates, the surely-treeless checks and the forest blend's share field.
//!
//! The test reads the chunks' habitat codes, water depths and elevations (made in Java by the landscape model, the
//! classifier and the ecotone, which are not all ported yet), loads the palette from the mod's generated
//! `tree_stand.json` and replays the two functions of the landscape model the stand map calls: the classifier codes the
//! forest blend samples (`sample` lines) and the Tatra park (`park` lines). Everything else is computed here and must
//! match bit for bit; a sample or park point Java never asked for fails the test as well.
//!
//! The `seed_to_codes_*` tests close the loop "seed → trees" in Rust: they compute the chunks' tree codes themselves, as
//! `TreeStandFeature` gets them (the landscape model's samples of the chunk and its 8 neighbors, the classifier, the
//! world's `ForestBlend` on the classifier and `Ecotone.effective` of the tree layer), and the water depths from the
//! column samples (`StandDump`'s stand-in for the surface plan of the game: water level above the surface, at least
//! one block, the same approximation on both sides), and compare them with the recorded ones.

mod common;

use common::{require, Fields};
use pf_core::habitat::{HabitatClassifier, Mode};
use pf_core::landscape::{LandscapeModel, LandscapeScale};
use pf_core::noise::Noise;
use pf_core::stand::ecotone::{self, Layer, Region};
use pf_core::stand::forest_blend::{ForestBlend, SHARES};
use pf_core::stand::species_ramp::{self, WAVELENGTH};
use pf_core::stand::tree_stand_plan::{self, Candidates, Stand};
use pf_core::stand::TreePalette;
use pf_core::tree::crown_territories::MAX_REACH;
use pf_core::tree::{CrownTerritories, ForestStandMap, StandMap};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

const RAMP_SALT: &str = "feature.tree_stand.range_ramp";
const GAP_SALT: &str = "feature.tree_stand.gaps";
const MANAGED_SHARE: f64 = 0.85;
/// Largest difference of a gap depth from Java's (blocks): a few ulps of the libm functions, grown by the outline sum.
const GAP_DEPTH_TOLERANCE: f64 = 1e-9;

fn palette() -> TreePalette {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../src/main/generated/data/polishforests/worldgen/feature/tree_stand.json");
    TreePalette::load(&p).unwrap_or_else(|e| panic!("tree palette {}: {e}", p.display()))
}

fn f32_of(w: &str) -> f32 {
    w.parse::<f32>().unwrap_or_else(|_| panic!("bad float {w}"))
}

fn f64_of(w: &str) -> f64 {
    w.parse::<f64>().unwrap_or_else(|_| panic!("bad double {w}"))
}

/// Mismatches of one world, the first ones kept for the message.
struct Errors {
    count: usize,
    shown: Vec<String>,
}

impl Errors {
    fn check(&mut self, ok: bool, what: impl FnOnce() -> String) {
        if !ok {
            self.count += 1;
            if self.shown.len() < 40 {
                self.shown.push(what());
            }
        }
    }
}

fn check(world: &str) {
    let file = format!("stand_{world}.txt");
    let lines = require(&file);
    let palette = palette();

    // The header, the tree list and the replayed functions of the landscape model.
    let mut header = Fields::new(&lines[0]);
    assert_eq!(header.word(), "world");
    let seed = header.l();
    let k = header.f();
    assert_eq!(header.f(), MANAGED_SHARE);
    let present_day = header.b();
    let tatra = header.b();
    let mut samples: HashMap<(i32, i32), i32> = HashMap::new();
    let mut park: HashMap<(u64, u64), bool> = HashMap::new();
    let mut trees = 0;
    let mut chunks: Vec<Vec<&str>> = Vec::new();
    for line in &lines[1..] {
        let mut f = Fields::new(line);
        match f.word() {
            "tree" => {
                let t = f.u();
                assert_eq!(t, trees);
                assert_eq!(palette.trees.get(t).map(String::as_str), Some(f.word()), "tree {t} of the palette");
                assert_eq!(palette.species[t].ordinal(), f.u(), "species of tree {t}");
                trees += 1;
            }
            "sample" => {
                let (x, z) = (f.i(), f.i());
                samples.insert((x, z), f.i());
            }
            "park" => {
                let (x, z) = (f.f(), f.f());
                park.insert((x.to_bits(), z.to_bits()), f.b());
            }
            "chunk" => chunks.push(vec![line.as_str()]),
            _ => chunks.last_mut().expect("chunk data before the first chunk").push(line.as_str()),
        }
    }
    assert_eq!(trees, palette.trees.len(), "tree count of the palette");

    let samples = Arc::new(samples);
    let sampler = {
        let samples = samples.clone();
        move |x: i32, z: i32| -> i32 {
            *samples.get(&(x, z)).unwrap_or_else(|| panic!("forest blend sample ({x}, {z}) not recorded in Java"))
        }
    };
    let blend = Arc::new(ForestBlend::new(seed, k, Box::new(sampler)));
    let mut map = ForestStandMap::with_profiles(seed, k, MANAGED_SHARE, Box::new(blend.stand_profiles()))
        .with_present_day(present_day);
    if tatra {
        let park = Arc::new(park);
        map = map.with_park(Some(Box::new(move |x: f64, z: f64| -> bool {
            *park.get(&(x.to_bits(), z.to_bits())).unwrap_or_else(|| panic!("park point ({x}, {z}) not recorded in Java"))
        })));
    }
    let stands: Arc<ForestStandMap> = Arc::new(map);
    let crowns = CrownTerritories::new(seed, stands.clone() as Arc<dyn StandMap>);
    let mut session = crowns.session();
    let root = Noise::new(seed);
    let ramp_noise = root.derive(RAMP_SALT);
    let gaps = root.derive(GAP_SALT);
    let candidates = Candidates::new(seed);

    let mut e = Errors { count: 0, shown: Vec::new() };
    let (mut planned, mut sites, mut territories, mut fields) = (0usize, 0usize, 0usize, 0usize);
    let mut layers = [0usize; 3];
    let (mut columns, mut exact_gap, mut max_gap_diff) = (0usize, 0usize, 0.0f64);
    for chunk in &chunks {
        let mut head = Fields::new(chunk[0]);
        head.word();
        let (cx, cz) = (head.i(), head.i());
        let _biome = head.u();
        let o = f32_of(head.word());
        let p = f32_of(head.word());
        let part_java = head.f();
        let (min_x, min_z) = (cx * 16, cz * 16);
        let at = format!("{world} chunk {cx} {cz}");
        let block = |key: &str| -> Option<Vec<&str>> {
            chunk.iter().find(|l| l.split_whitespace().next() == Some(key)).map(|l| l.split_whitespace().skip(1).collect())
        };
        let lines_of = |key: &str| -> Vec<Vec<&str>> {
            chunk
                .iter()
                .filter(|l| l.split_whitespace().next() == Some(key))
                .map(|l| l.split_whitespace().skip(1).collect())
                .collect()
        };
        let codes: Vec<i32> = block("codes").unwrap().iter().map(|w| w.parse().unwrap()).collect();
        let depth: Vec<i32> = block("depth").unwrap().iter().map(|w| w.parse().unwrap()).collect();
        let mut meters = [0.0f64; 256];
        if let Some(m) = block("meters") {
            for (i, w) in m.iter().enumerate() {
                meters[i] = f64_of(w);
            }
        }
        assert_eq!((codes.len(), depth.len()), (256, 256));

        // The range ramp and the larch part of TreeStandFeature.
        let ramp = species_ramp::factors_at(o as f64, p as f64, &ramp_noise, (min_x + 8) as f64, (min_z + 8) as f64, k);
        let ramp_java: Vec<f32> = block("ramp").unwrap().iter().map(|w| f32_of(w)).collect();
        e.check(ramp.iter().zip(&ramp_java).all(|(a, b)| a.to_bits() == b.to_bits()), || {
            format!("{at}: ramp {ramp:?}, Java {ramp_java:?}")
        });
        let part = species_ramp::larch(p as f64, ramp_noise.at((min_x + 8) as f64, (min_z + 8) as f64, WAVELENGTH * k));
        e.check(part.to_bits() == part_java.to_bits(), || format!("{at}: larch part {part}, Java {part_java}"));
        let mut top = [0i16; 256];
        for (i, t) in top.iter_mut().enumerate() {
            *t = i as i16;
        }
        let larch = species_ramp::larch_field(part, &top, |y| meters[y as usize], min_x, min_z);

        // The plan.
        let stand = Stand::with_stands(ramp, Some(gaps), k, Some(&*stands as &dyn StandMap), Some(&crowns))
            .with_larch_range(Some(&larch));
        let plan = tree_stand_plan::of(&codes, &depth, &palette.plan, seed, cx, cz, &stand);
        let plan_line = block("plan").unwrap();
        let plan_java: Vec<i32> = plan_line[1..].iter().map(|w| w.parse().unwrap()).collect();
        assert_eq!(plan_line[0].parse::<usize>().unwrap(), plan_java.len());
        e.check(plan == plan_java, || format!("{at}: plan {plan:?}\n  Java {plan_java:?}"));
        planned += plan_java.len();
        for &t in &plan_java {
            layers[tree_stand_plan::layer(t).ordinal()] += 1;
        }

        // The stand map per column.
        let map_java = block("map").unwrap();
        let gap_java = block("gapdepth").unwrap();
        let admix_java = block("admix").unwrap();
        for i in 0..256 {
            let x = min_x + (i as i32 >> 4);
            let z = min_z + (i as i32 & 15);
            let entry = format!(
                "{}:{}:{}:{}",
                stands.age_class(x, z).ordinal(),
                stands.natural(x, z) as i32,
                stands.canopy_gap(x, z) as i32,
                stands.composition(x, z, codes[i]).ordinal()
            );
            e.check(entry == map_java[i], || format!("{at}: map ({x}, {z}) {entry}, Java {}", map_java[i]));
            // The gap depth goes through Math.sin/cos/atan2/exp/log, HotSpot intrinsics whose last bits Rust's libm need
            // not reproduce: the value is compared within GAP_DEPTH_TOLERANCE, and exactly on the sides of the
            // thresholds the planner reads (in a gap above 0, in the gap interior from GAP_INTERIOR).
            let g = stands.gap_depth(x, z);
            let gj = f64_of(gap_java[i]);
            columns += 1;
            if g.to_bits() == gj.to_bits() {
                exact_gap += 1;
            }
            max_gap_diff = max_gap_diff.max((g - gj).abs());
            e.check(
                (g - gj).abs() <= GAP_DEPTH_TOLERANCE
                    && (g > 0.0) == (gj > 0.0)
                    && (g >= tree_stand_plan::GAP_INTERIOR) == (gj >= tree_stand_plan::GAP_INTERIOR),
                || format!("{at}: gap depth ({x}, {z}) {g:?}, Java {gj:?}"),
            );
            let a = stands.admixture_draw(x, z);
            let aj = f64_of(admix_java[i]);
            e.check(a.to_bits() == aj.to_bits(), || format!("{at}: admixture draw ({x}, {z}) {a:?}, Java {aj:?}"));
        }

        // The crown sites of the chunk's kept candidates.
        let mut kept = Vec::new();
        candidates.for_each(min_x, min_z, min_x + 15, min_z + 15, |x, z| kept.push((x, z)));
        let site_java = lines_of("site");
        e.check(kept.len() == site_java.len(), || format!("{at}: {} kept candidates, Java {}", kept.len(), site_java.len()));
        for (&(x, z), w) in kept.iter().zip(&site_java) {
            let s = crowns.site(x, z);
            let mine = format!(
                "{} {} {} {} {} {} {} {} {}",
                s.x,
                s.z,
                s.layer.ordinal(),
                s.age.ordinal(),
                s.natural as i32,
                s.radius.to_bits(),
                s.gap as i32,
                s.weight,
                s.edge_weight
            );
            let java = format!(
                "{} {} {} {} {} {} {} {} {}",
                w[0],
                w[1],
                w[2],
                w[3],
                w[4],
                f32_of(w[5]).to_bits(),
                w[6],
                w[7],
                w[8]
            );
            e.check(mine == java, || format!("{at}: site {mine}, Java {java} (radius as bits)"));
            sites += 1;
        }

        // The surely-treeless checks of the 48×48 window, plain and with the palette's highest chances.
        let highest = palette.plan.highest(&stand);
        let (mut plain, mut fast) = (String::new(), String::new());
        candidates.for_each(min_x - 16, min_z - 16, min_x + 31, min_z + 31, |x, z| {
            plain.push(if palette.plan.surely_treeless(&candidates, x, z, &stand) { '1' } else { '0' });
            fast.push(if palette.plan.surely_treeless_with(&candidates, x, z, &stand, &highest) { '1' } else { '0' });
        });
        let sure_java = block("sure").unwrap();
        let (plain_java, fast_java) = (sure_java.first().copied().unwrap_or(""), sure_java.get(1).copied().unwrap_or(""));
        e.check(plain == plain_java, || format!("{at}: surely treeless {plain}\n  Java {plain_java}"));
        e.check(fast == fast_java, || format!("{at}: surely treeless with Highest {fast}\n  Java {fast_java}"));

        // The crown territories of the kept candidates (one session for all chunks, as in Java).
        let terr_java = lines_of("terr");
        e.check(kept.len() == terr_java.len(), || format!("{at}: {} territories, Java {}", kept.len(), terr_java.len()));
        for (&(x, z), w) in kept.iter().zip(&terr_java) {
            let t = session.territory(x, z, None);
            let mut mine = format!(
                "{} {} {} {} {} {}",
                t.x(),
                t.z(),
                t.layer().ordinal(),
                t.radius().to_bits(),
                t.reach().to_bits(),
                t.edge() as i32
            );
            for dz in -MAX_REACH..=MAX_REACH {
                let mut row = 0i64;
                for dx in -MAX_REACH..=MAX_REACH {
                    if t.contains(t.x() + dx, t.z() + dz) {
                        row |= 1i64 << (dx + MAX_REACH);
                    }
                }
                mine.push_str(&format!(" {row}"));
            }
            let mut java =
                format!("{} {} {} {} {} {}", w[0], w[1], w[2], f32_of(w[3]).to_bits(), f32_of(w[4]).to_bits(), w[5]);
            for r in &w[6..] {
                java.push(' ');
                java.push_str(r);
            }
            e.check(mine == java, || format!("{at}: territory {mine}\n  Java {java} (radius and reach as bits)"));
            territories += 1;
        }

        // The share field of the forest blend (the first chunks only).
        let blend_java = lines_of("blend");
        if !blend_java.is_empty() {
            let mut field = blend.field(cx, cz);
            let mut s = [0.0f32; SHARES];
            for w in &blend_java {
                let (x, z) = (w[0].parse::<i32>().unwrap(), w[1].parse::<i32>().unwrap());
                field.at(x, z, &mut s);
                let java: Vec<f32> = w[2..].iter().map(|v| f32_of(v)).collect();
                assert_eq!(java.len(), SHARES);
                e.check(s.iter().zip(&java).all(|(a, b)| a.to_bits() == b.to_bits()), || {
                    format!("{at}: blend shares at ({x}, {z}) {s:?}\n  Java {java:?}")
                });
                fields += 1;
            }
        }
    }

    println!(
        "stand {world}: {} chunks, {planned} trees (canopy {}, subcanopy {}, regeneration {}), {sites} sites, \
         {territories} territories, {fields} blend columns, {} samples replayed; gap depth \
         bit-exact in {exact_gap} of {columns} columns, largest difference {max_gap_diff:e}",
        chunks.len(),
        layers[0],
        layers[1],
        layers[2],
        samples.len()
    );
    assert!(e.count == 0, "{world}: {} mismatches with Java, first ones:\n{}", e.count, e.shown.join("\n"));
    assert!(planned > 0, "{world}: no trees planned");
}

#[test]
fn stand_gameplay_a() {
    check("gameplay_a");
}

#[test]
fn stand_gameplay_b() {
    check("gameplay_b");
}

#[test]
fn stand_realistic_a() {
    check("realistic_a");
}

#[test]
fn stand_realistic_b() {
    check("realistic_b");
}

#[test]
fn palette_loads() {
    let p = palette();
    assert!(p.plan.layered(), "the generated palette has layered stands");
    assert_eq!(p.trees.len(), p.species.len());
}

/// The loop "seed → tree codes and water depths" of the chunks of a world, computed in Rust.
fn seed_to_codes(world: &str) {
    let lines = require(&format!("stand_{world}.txt"));
    let mut header = Fields::new(&lines[0]);
    assert_eq!(header.word(), "world");
    let seed = header.l();
    let k = header.f();
    header.f();
    let present_day = header.b();
    let scale = if world.starts_with("gameplay") { LandscapeScale::GAMEPLAY } else { LandscapeScale::REALISTIC };
    let model = Arc::new(LandscapeModel::new(seed, scale, 1.0, true));
    let mode = if present_day { Mode::PRESENT_DAY } else { Mode::NATURAL };
    let classifier = Arc::new(HabitatClassifier::with_model(seed, model.clone(), mode));
    let sampler = {
        let (model, classifier) = (model.clone(), classifier.clone());
        move |x: i32, z: i32| -> i32 { classifier.classify(&model.sample(x as f64, z as f64), x as f64, z as f64) }
    };
    let blend = ForestBlend::new(seed, k, Box::new(sampler.clone()));
    let mut chunk_codes: HashMap<(i32, i32), Vec<i32>> = HashMap::new();
    let (mut chunks, mut bad) = (0usize, Vec::new());
    let mut iter = lines.iter().peekable();
    while let Some(line) = iter.next() {
        if !line.starts_with("chunk ") {
            continue;
        }
        let mut f = Fields::new(line);
        f.word();
        let (cx, cz) = (f.i(), f.i());
        let mut java_codes: Vec<i32> = Vec::new();
        let mut java_depth: Vec<i32> = Vec::new();
        while let Some(next) = iter.peek() {
            if next.starts_with("chunk ") {
                break;
            }
            let l = iter.next().unwrap();
            if let Some(rest) = l.strip_prefix("codes ") {
                java_codes = rest.split_whitespace().map(|w| w.parse().unwrap()).collect();
            } else if let Some(rest) = l.strip_prefix("depth ") {
                java_depth = rest.split_whitespace().map(|w| w.parse().unwrap()).collect();
            }
        }
        for dx in -1..=1 {
            for dz in -1..=1 {
                chunk_codes.entry((cx + dx, cz + dz)).or_insert_with(|| {
                    (0..256).map(|i| sampler((cx + dx) * 16 + (i >> 4), (cz + dz) * 16 + (i & 15))).collect()
                });
            }
        }
        let mut around: [Option<&[i32]>; 9] = [None; 9];
        for dx in -1..=1i32 {
            for dz in -1..=1i32 {
                around[((dx + 1) * 3 + dz + 1) as usize] = Some(chunk_codes[&(cx + dx, cz + dz)].as_slice());
            }
        }
        let region = Region::of(cx, cz, &around, k).with_blend(Some(&blend));
        let codes = ecotone::effective(&region, Layer::TREES, seed, ecotone::TREES_SALT, 1);
        let depth: Vec<i32> = (0..256)
            .map(|i| {
                let s = model.sample((cx * 16 + (i >> 4)) as f64, (cz * 16 + (i & 15)) as f64);
                if s.has_water() { 1.max((s.water_level as f64 - s.surface).ceil() as i32) } else { 0 }
            })
            .collect();
        if codes != java_codes {
            let n = codes.iter().zip(&java_codes).filter(|(a, b)| a != b).count();
            bad.push(format!("chunk {cx} {cz}: {n} tree codes differ"));
        }
        if depth != java_depth {
            bad.push(format!("chunk {cx} {cz}: water depths differ"));
        }
        chunks += 1;
    }
    println!("seed to codes {world}: {chunks} chunks, {} chunk code sets sampled", chunk_codes.len());
    assert!(chunks > 0);
    assert!(bad.is_empty(), "{world}: {bad:#?}");
}

#[test]
fn seed_to_codes_gameplay_a() {
    seed_to_codes("gameplay_a");
}

#[test]
fn seed_to_codes_gameplay_b() {
    seed_to_codes("gameplay_b");
}

#[test]
fn seed_to_codes_realistic_a() {
    seed_to_codes("realistic_a");
}

#[test]
fn seed_to_codes_realistic_b() {
    seed_to_codes("realistic_b");
}
