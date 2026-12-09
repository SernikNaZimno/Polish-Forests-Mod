//! Golden test of the ecotones (`ecotone_<world>.txt`, the "ecotone" section of `GoldenDump`, `EcotoneDump.java`): for
//! chunks of four worlds whose regions have borders (forest edges, waterside zones, forests of the wide blend, an
//! unknown neighbor) the effective codes of every layer with and without the blend, the forest edges with the world's
//! noises and nominal, the provable tree codes of the whole region, the vacancies of the crown territories
//! (`StandVacancies`) and the palette transitions of a transect (`TransectPalettes`); and the table of the ecotone
//! vectors (`ecotone_angles.txt`), which Java computes with HotSpot's `Math.cos/sin` and Rust with fdlibm.
//!
//! The region codes are read from the file; the calls of the blend's sampler, of the Tatra park and the neighbor data of
//! the vacancies are replayed (a call Java never made fails the test). Everything must match bit for bit.

mod common;

use common::{require, Fields};
use pf_core::noise::Noise;
use pf_core::stand::ecotone::{self, Layer, Noises, Region};
use pf_core::stand::forest_blend::ForestBlend;
use pf_core::stand::stand_vacancies::{Neighbors, StandVacancies};
use pf_core::stand::transect_palettes;
use pf_core::stand::tree_stand_plan::{self, Candidates, Stand};
use pf_core::stand::TreePalette;
use pf_core::tree::crown_territories::Vacancies;
use pf_core::tree::{CrownTerritories, ForestStandMap, StandMap};
use pf_core::habitat::HabitatBiome;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Decodes a run-length list (`v` or `v*n` tokens).
fn rle<'a>(tokens: impl Iterator<Item = &'a str>) -> Vec<i32> {
    let mut out = Vec::new();
    for t in tokens {
        match t.split_once('*') {
            Some((v, n)) => {
                let v: i32 = v.parse().unwrap();
                out.extend(std::iter::repeat_n(v, n.parse().unwrap()));
            }
            None => out.push(t.parse().unwrap()),
        }
    }
    out
}

/// The parts of a line split at ` | ` (after the key), each decoded.
fn parts(line: &str) -> Vec<Vec<i32>> {
    let rest = line.split_once(' ').map_or("", |(_, r)| r);
    rest.split('|').map(|p| rle(p.split_whitespace())).collect()
}

fn palette() -> TreePalette {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../src/main/generated/data/polishforests/worldgen/feature/tree_stand.json");
    TreePalette::load(&p).unwrap_or_else(|e| panic!("tree palette {}: {e}", p.display()))
}

#[test]
fn angle_table_equals_hotspot() {
    let lines = require("ecotone_angles.txt");
    let (cos, sin) = ecotone::angle_table();
    let mut diff = Vec::new();
    for line in &lines {
        let mut f = Fields::new(line);
        assert_eq!(f.word(), "angle");
        let i = f.u();
        let c = u64::from_str_radix(f.word(), 16).unwrap();
        let s = u64::from_str_radix(f.word(), 16).unwrap();
        if cos[i].to_bits() != c || sin[i].to_bits() != s {
            diff.push(i);
        }
    }
    assert_eq!(lines.len(), 1024);
    assert!(diff.is_empty(), "angles whose fdlibm cos/sin differ from HotSpot's: {diff:?}");
}

struct Replayed {
    depth: HashMap<(i32, i32), i32>,
    ramp: HashMap<(i32, i32), [f32; 4]>,
}

impl Neighbors for Replayed {
    fn water_depth(&self, x: i32, z: i32) -> i32 {
        *self.depth.get(&(x, z)).unwrap_or_else(|| panic!("neighbor water depth ({x}, {z}) not recorded in Java"))
    }

    fn ramp(&self, chunk_x: i32, chunk_z: i32) -> Option<[f32; 4]> {
        Some(*self.ramp.get(&(chunk_x, chunk_z)).unwrap_or_else(|| panic!("neighbor ramp {chunk_x} {chunk_z} not recorded")))
    }
}

struct Errors {
    count: usize,
    shown: Vec<String>,
}

impl Errors {
    fn check(&mut self, ok: bool, what: impl FnOnce() -> String) {
        if !ok {
            self.count += 1;
            if self.shown.len() < 30 {
                self.shown.push(what());
            }
        }
    }
}

fn same_doubles(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| common::same(*x, *y))
}

fn doubles(part: &str) -> Vec<f64> {
    part.split_whitespace().map(|w| w.parse::<f64>().unwrap()).collect()
}

fn check(world: &str) {
    let lines = require(&format!("ecotone_{world}.txt"));
    let palette = palette();
    let mut header = Fields::new(&lines[0]);
    assert_eq!(header.word(), "world");
    let seed = header.l();
    let k = header.f();
    let present_day = header.b();
    let tatra = header.b();
    let mut samples: HashMap<(i32, i32), i32> = HashMap::new();
    let mut park: HashMap<(u64, u64), bool> = HashMap::new();
    let mut replayed = Replayed { depth: HashMap::new(), ramp: HashMap::new() };
    let mut chunks: Vec<Vec<&str>> = Vec::new();
    let mut transect: Vec<&str> = Vec::new();
    for line in &lines[1..] {
        let mut f = Fields::new(line);
        match f.word() {
            "sample" => {
                let (x, z) = (f.i(), f.i());
                samples.insert((x, z), f.i());
            }
            "park" => {
                let (x, z) = (f.f(), f.f());
                park.insert((x.to_bits(), z.to_bits()), f.b());
            }
            "nd" => {
                let (x, z) = (f.i(), f.i());
                replayed.depth.insert((x, z), f.i());
            }
            "nr" => {
                let (x, z) = (f.i(), f.i());
                let r = [f.word(), f.word(), f.word(), f.word()].map(|w| w.parse::<f32>().unwrap());
                replayed.ramp.insert((x, z), r);
            }
            "transect" | "tw" | "ts" => transect.push(line.as_str()),
            "eco" => chunks.push(vec![line.as_str()]),
            _ => chunks.last_mut().expect("data before the first chunk").push(line.as_str()),
        }
    }
    let samples = Arc::new(samples);
    let sampler = {
        let samples = samples.clone();
        move |x: i32, z: i32| -> i32 {
            *samples.get(&(x, z)).unwrap_or_else(|| panic!("blend sample ({x}, {z}) not recorded in Java"))
        }
    };
    let blend = Arc::new(ForestBlend::new(seed, k, Box::new(sampler.clone())));
    let mut map = ForestStandMap::with_profiles(seed, k, 0.85, Box::new(blend.stand_profiles())).with_present_day(present_day);
    if tatra {
        let park = Arc::new(park);
        map = map.with_park(Some(Box::new(move |x: f64, z: f64| -> bool {
            *park.get(&(x.to_bits(), z.to_bits())).unwrap_or_else(|| panic!("park point ({x}, {z}) not recorded in Java"))
        })));
    }
    let stands: Arc<ForestStandMap> = Arc::new(map);
    let crowns = CrownTerritories::new(seed, stands.clone() as Arc<dyn StandMap>);
    let gaps = Noise::new(seed).derive("feature.tree_stand.gaps");
    let candidates = Candidates::new(seed);
    let noises = Noises::of(seed);

    let mut e = Errors { count: 0, shown: Vec::new() };
    let (mut columns, mut provable_known, mut vac_checked, mut edge_columns) = (0usize, 0usize, 0usize, 0usize);
    for chunk in &chunks {
        let mut head = Fields::new(chunk[0]);
        head.word();
        let (cx, cz) = (head.i(), head.i());
        let at = format!("{world} chunk {cx} {cz}");
        let line = |key: &str| -> &str {
            chunk.iter().find(|l| l.split_whitespace().next() == Some(key)).unwrap_or_else(|| panic!("{at}: no {key}"))
        };
        let region_line = line("region");
        let rest = region_line.split_once(' ').unwrap().1;
        let around: Vec<Option<Vec<i32>>> = rest
            .split('|')
            .filter(|p| !p.trim().is_empty())
            .map(|p| if p.trim() == "-" { None } else { Some(rle(p.split_whitespace())) })
            .collect();
        assert_eq!(around.len(), 9, "{at}: region parts");
        let mut slices: [Option<&[i32]>; 9] = [None; 9];
        for (i, a) in around.iter().enumerate() {
            slices[i] = a.as_deref();
        }
        let region = Region::of(cx, cz, &slices, k).with_blend(Some(&blend));
        let bare = Region::of(cx, cz, &slices, k);
        let cmp = |e: &mut Errors, key: &str, mine: &[i32]| {
            let java = &parts(line(key))[0];
            e.check(mine == java.as_slice(), || format!("{at}: {key}\n  mine {mine:?}\n  Java {java:?}"));
        };
        let trees = ecotone::effective(&region, Layer::TREES, seed, ecotone::TREES_SALT, 1);
        cmp(&mut e, "trees", &trees);
        let mut plants = ecotone::effective(&region, Layer::PLANTS, seed, ecotone::PLANTS_SALT, 1);
        let mut ground = ecotone::effective(&region, Layer::PLANTS, seed, ecotone::GROUND_SALT, ecotone::GROUND_PATCH);
        cmp(&mut e, "plants", &plants);
        cmp(&mut e, "ground", &ground);
        cmp(&mut e, "soil", &ecotone::effective(&region, Layer::SOIL, seed, 0x5011_B1E0, 3));
        cmp(&mut e, "trees0", &ecotone::effective(&bare, Layer::TREES, seed, ecotone::TREES_SALT, 1));
        let edges = ecotone::edges(&region, Some(&noises), &mut plants, &mut ground);
        let edges_java = parts(line("edges"));
        let shrubs: Vec<i32> = edges.shrubs.iter().map(|&b| b as i32).collect();
        let grounds: Vec<i32> = edges.ground.iter().map(|&b| b as i32).collect();
        edge_columns += shrubs.iter().filter(|&&v| v != 0).count() + grounds.iter().filter(|&&v| v != 0).count();
        e.check(shrubs == edges_java[0] && grounds == edges_java[1], || format!("{at}: edges"));
        cmp(&mut e, "shrubcodes", &plants);
        cmp(&mut e, "groundcodes", &ground);
        let (mut p0, mut g0) = (vec![0i32; 256], vec![0i32; 256]);
        let e0 = ecotone::edges(&bare, None, &mut p0, &mut g0);
        let e0_java = parts(line("edges0"));
        let s0: Vec<i32> = e0.shrubs.iter().map(|&b| b as i32).collect();
        let gr0: Vec<i32> = e0.ground.iter().map(|&b| b as i32).collect();
        e.check(s0 == e0_java[0] && gr0 == e0_java[1] && p0 == e0_java[2] && g0 == e0_java[3], || format!("{at}: nominal edges"));
        let provable_java = &parts(line("provable"))[0];
        let mut provable = Vec::with_capacity(48 * 48);
        for x in -16..32 {
            for z in -16..32 {
                provable.push(ecotone::provable_trees(&region, seed, ecotone::TREES_SALT, x, z));
            }
        }
        provable_known += provable.iter().filter(|&&c| c != ecotone::UNKNOWN).count();
        e.check(&provable == provable_java, || format!("{at}: provable trees differ"));
        columns += 256;

        // The vacancies of the crown territories.
        if let Some(r) = chunk.iter().find(|l| l.starts_with("ramp ")) {
            let ramp: Vec<f32> = r.split_whitespace().skip(1).map(|w| w.parse().unwrap()).collect();
            let ramp = [ramp[0], ramp[1], ramp[2], ramp[3]];
            let depth = &parts(line("depth"))[0];
            let stand = Stand::with_stands(ramp, Some(gaps), k, Some(&*stands as &dyn StandMap), Some(&crowns));
            let plan = tree_stand_plan::of(&trees, depth, &palette.plan, seed, cx, cz, &stand);
            let plan_java: Vec<i32> = line("plan").split_whitespace().skip(2).map(|w| w.parse().unwrap()).collect();
            e.check(plan == plan_java, || format!("{at}: plan {plan:?}\n  Java {plan_java:?}"));
            let v = StandVacancies::new(cx, cz, &plan, &region, &palette.plan, stand, &replayed, &candidates, seed);
            let mut sure = String::new();
            let (min_x, min_z) = (cx * 16, cz * 16);
            candidates.for_each(min_x - 16, min_z - 16, min_x + 31, min_z + 31, |x, z| {
                sure.push(if v.surely_vacant(x, z) { '1' } else { '0' })
            });
            let java = line("vac").split_whitespace().nth(1).unwrap_or("");
            e.check(sure == java, || format!("{at}: vacancies {sure}\n  Java {java}"));
            vac_checked += sure.len();
        }
    }

    // The transect.
    if let [t, tw, ts] = transect[..] {
        let mut f = Fields::new(t);
        f.word();
        let (x0, z0, x1, z1) = (f.f(), f.f(), f.f(), f.f());
        let steps = f.u();
        let band = f.f();
        let rank: Vec<i32> = (0..=steps).map(|_| f.i()).collect();
        let sequence = [
            HabitatBiome::FRESH_PINE_FOREST,
            HabitatBiome::MIXED_PINE_FOREST,
            HabitatBiome::MIXED_FOREST,
            HabitatBiome::OAK_HORNBEAM_FOREST,
        ];
        let r = transect_palettes::of(&sampler, Some(&blend), seed, k, &sequence, x0, z0, x1, z1, steps, &rank, band);
        let w: Vec<&str> = tw.split_once(' ').unwrap().1.split('|').collect();
        let s: Vec<&str> = ts.split_once(' ').unwrap().1.split('|').collect();
        e.check(same_doubles(&r.tree_widths, &doubles(w[0])), || format!("{world} transect tree widths {:?}", r.tree_widths));
        e.check(same_doubles(&r.ground_widths, &doubles(w[1])), || format!("{world} transect ground widths {:?}", r.ground_widths));
        e.check(same_doubles(&r.field_widths, &doubles(w[2])), || format!("{world} transect field widths {:?}", r.field_widths));
        e.check(same_doubles(&r.tree_shares, &doubles(s[0])), || format!("{world} transect tree shares"));
        e.check(same_doubles(&r.ground_shares, &doubles(s[1])), || format!("{world} transect ground shares"));
    }
    println!(
        "ecotone {world}: {} chunks, {columns} columns in 5 layers, {edge_columns} edge columns, {provable_known} provable \
         tree codes, {vac_checked} vacancy answers, {} samples replayed",
        chunks.len(),
        samples.len()
    );
    assert!(e.count == 0, "{world}: {} mismatches with Java, first ones:\n{}", e.count, e.shown.join("\n"));
}

#[test]
fn ecotone_gameplay_a() {
    check("gameplay_a");
}

#[test]
fn ecotone_gameplay_b() {
    check("gameplay_b");
}

#[test]
fn ecotone_realistic_a() {
    check("realistic_a");
}

#[test]
fn ecotone_realistic_b() {
    check("realistic_b");
}
