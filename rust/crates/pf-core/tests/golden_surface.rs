//! Golden test of the surface plans (`surface_<world>.txt`, the "surface" section of `GoldenDump`, `SurfaceDump.java`):
//! the vertical mappings of both scales, the subnival turf, the thin loose cover and the soil tops at random points, and
//! for chunks by water, in wet habitats with micro-relief, in the Tatras, on the coast and at random the whole plan of
//! `SurfaceBuilder.build` (tops, waters, flags, cover, 13 materials per column, rock bounds, uniform sections), the soil
//! ecotones (`SoilBlend.tops`) and the column plans of synthetic plant palettes (`ColumnPlan.of`); plus the anthill plan
//! on a synthetic site (`anthill.txt`). Rust samples the landscape model and classifies the columns itself. Everything
//! must match exactly (doubles bit for bit).

mod common;

use common::{require, same, Fields};
use pf_core::habitat::{HabitatBiome, HabitatClassifier, Mode};
use pf_core::landscape::{ColumnSample, LandscapeModel, LandscapeScale};
use pf_core::stand::anthill_plan::{self, Site};
use pf_core::stand::column_plan::{self, Columns, Ground, Medium, Palette, PatchShape, Rule};
use pf_core::stand::ecotone::Region;
use pf_core::stand::HabitatMatch;
use pf_core::surface::chunk_surface::uniform_rock;
use pf_core::surface::vertical::{self, LooseCover, VerticalScale};
use pf_core::surface::{soil_blend, Material, SurfaceBuilder};
use std::sync::Arc;

fn rle<'a>(tokens: impl Iterator<Item = &'a str>) -> Vec<i32> {
    let mut out = Vec::new();
    for t in tokens {
        match t.split_once('*') {
            Some((v, n)) => out.extend(std::iter::repeat_n(v.parse::<i32>().unwrap(), n.parse().unwrap())),
            None => out.push(t.parse().unwrap()),
        }
    }
    out
}

fn ints(line: &str) -> Vec<i32> {
    rle(line.split_whitespace().skip(1))
}

fn ground(m: Material) -> Ground {
    match m {
        Material::GRASS_BLOCK => Ground::GRASS,
        Material::DIRT | Material::COARSE_DIRT | Material::ROOTED_DIRT => Ground::DIRT,
        Material::PODZOL => Ground::PODZOL,
        Material::MUD => Ground::MUD,
        Material::MOSS_BLOCK => Ground::MOSS,
        Material::SAND => Ground::SAND,
        Material::GRAVEL => Ground::GRAVEL,
        Material::CLAY => Ground::CLAY,
        _ => Ground::OTHER,
    }
}

struct Errors(usize, Vec<String>);

impl Errors {
    fn check(&mut self, ok: bool, what: impl FnOnce() -> String) {
        if !ok {
            self.0 += 1;
            if self.1.len() < 30 {
                self.1.push(what());
            }
        }
    }
}

fn check(world: &str, scale: LandscapeScale) {
    let lines = require(&format!("surface_{world}.txt"));
    let mut h = Fields::new(&lines[0]);
    assert_eq!(h.word(), "world");
    let seed = h.l();
    let k = h.f();
    let present_day = h.b();
    let gameplay = h.b();
    let thin = h.b();
    let model = Arc::new(LandscapeModel::new(seed, scale, 1.0, true));
    let classifier = HabitatClassifier::with_model(seed, model.clone(), if present_day { Mode::PRESENT_DAY } else { Mode::NATURAL });
    let vertical = if gameplay { VerticalScale::GAMEPLAY } else { VerticalScale::REAL };
    let builder = SurfaceBuilder::new(seed, vertical, true, if thin { LooseCover::THIN } else { LooseCover::REALISTIC }, false);
    let (min_y, max_y) = (vertical.min_y(), vertical.max_y());
    let sampler = |x: i32, z: i32| model.sample(x as f64, z as f64);
    let classify = |x: i32, z: i32, s: &ColumnSample| classifier.classify(s, x as f64, z as f64);
    let chunk_codes = |cx: i32, cz: i32| -> Vec<i32> {
        (0..256).map(|i| (cx * 16 + (i >> 4), cz * 16 + (i & 15))).map(|(x, z)| classify(x, z, &sampler(x, z))).collect()
    };
    let mut e = Errors(0, Vec::new());
    let (mut verts, mut pts, mut chunks, mut blends, mut placed_n) = (0, 0, 0, 0, 0);
    let mut i = 1;
    while i < lines.len() {
        let line = &lines[i];
        let mut f = Fields::new(line);
        match f.word() {
            "vert" => {
                let m = f.f();
                let blocks = f.f();
                let top = f.i();
                let y = f.i();
                let above = f.f();
                let poland = f.f();
                e.check(
                    same(vertical.blocks_for_meters(m), blocks)
                        && vertical.top_block_y(m) == top
                        && same(vertical.meters_above_sea(y), above)
                        && same(vertical::real_meters_above_sea(y), poland),
                    || {
                        format!(
                            "{world} {line}: mine {} {} {} {}",
                            vertical.blocks_for_meters(m),
                            vertical.top_block_y(m),
                            vertical.meters_above_sea(y),
                            vertical::real_meters_above_sea(y)
                        )
                    },
                );
                verts += 1;
                i += 1;
            }
            "pt" => {
                let (x, z) = (f.i(), f.i());
                let turf = f.b();
                let cover = f.i();
                let code = f.i();
                let top = f.u();
                let mine = classify(x, z, &sampler(x, z));
                e.check(
                    builder.subnival_turf(x, z) == turf
                        && builder.thin_cover(x, z) == cover
                        && mine == code
                        && builder.soil_top(code, x, z) == Material::of(top),
                    || format!("{world} {line}: code {mine}, top {:?}", builder.soil_top(code, x, z)),
                );
                pts += 1;
                i += 1;
            }
            "chunk" => {
                let (cx, cz) = (f.i(), f.i());
                let at = format!("{world} chunk {cx} {cz}");
                let mut block = Vec::new();
                i += 1;
                while i < lines.len() && !lines[i].starts_with("chunk ") {
                    block.push(lines[i].as_str());
                    i += 1;
                }
                let get = |key: &str| block.iter().copied().find(|l| l.split_whitespace().next() == Some(key));
                let columns: Vec<ColumnSample> = (0..256).map(|c| sampler(cx * 16 + (c >> 4), cz * 16 + (c & 15))).collect();
                let codes: Vec<i32> =
                    (0..256).map(|c| classify(cx * 16 + (c >> 4) as i32, cz * 16 + (c & 15) as i32, &columns[c])).collect();
                let s = builder.build(&columns, &codes, cx * 16, cz * 16, min_y, max_y, vertical::DEEP_ROCK_Y, &sampler);
                let per = |g: &dyn Fn(usize) -> i32| (0..256).map(g).collect::<Vec<i32>>();
                let mut cmp = |key: &str, mine: Vec<i32>| {
                    let java = ints(get(key).unwrap_or_else(|| panic!("{at}: no {key}")));
                    e.check(mine == java, || {
                        let n = mine.iter().zip(&java).position(|(a, b)| a != b);
                        format!("{at}: {key} first differs at {n:?}")
                    });
                };
                cmp("top", per(&|c| s.top(c)));
                cmp("water", per(&|c| s.water_top(c)));
                cmp("modeltop", per(&|c| s.model_top(c)));
                cmp("modelwater", per(&|c| s.model_water(c)));
                cmp("flags", per(&|c| s.flags(c)));
                cmp("cover", per(&|c| s.cover_blocks(c)));
                let mut mat = Vec::with_capacity(256 * 13);
                for c in 0..256 {
                    for d in 0..13 {
                        mat.push(s.material(c, s.top(c) + 2 - d).ordinal() as i32);
                    }
                }
                cmp("mat", mat);
                let bounds = s.rock_bounds();
                cmp("bounds", bounds.to_vec());
                cmp("uniform", (0..12).map(|u| uniform_rock(min_y + 16 * u, &bounds).map_or(-1, |m| m.ordinal() as i32)).collect());
                if get("soilblend").is_some() {
                    let around: Vec<Vec<i32>> = (0..9)
                        .map(|n| {
                            let (dx, dz) = (n / 3 - 1, n % 3 - 1);
                            if dx == 0 && dz == 0 { codes.clone() } else { chunk_codes(cx + dx, cz + dz) }
                        })
                        .collect();
                    let mut slices: [Option<&[i32]>; 9] = [None; 9];
                    for (n, a) in around.iter().enumerate() {
                        slices[n] = Some(a.as_slice());
                    }
                    let region = Region::of(cx, cz, &slices, k);
                    cmp("soilblend", soil_blend::tops(&region, seed, &builder, None));
                    blends += 1;
                }
                // The column plan of the synthetic palette.
                let mut rules = Vec::new();
                for l in block.iter().filter(|l| l.starts_with("rule ")) {
                    let parts: Vec<&str> = l["rule ".len()..].split('|').collect();
                    let mut r = Fields::new(parts[0]);
                    let biomes = r.l();
                    let zones = r.i();
                    let medium = Medium::of(r.u());
                    let (min_d, max_d, grounds) = (r.i(), r.i(), r.i());
                    let coverage = r.f();
                    let patch = r.i();
                    let edges = r.i();
                    let shape = PatchShape::of(r.u());
                    let scattered_from = r.u();
                    let index = rle(parts[1].split_whitespace());
                    let weights = rle(parts[2].split_whitespace());
                    let matcher = HabitatMatch { biomes, zones, site_types: 0, associations: 0, soils: 0 };
                    rules.push(Rule::new(
                        matcher, medium, min_d, max_d, grounds, coverage, patch, index, weights, edges, shape, scattered_from,
                    ));
                }
                let side_line = get("side").unwrap_or_else(|| panic!("{at}: no side"));
                let parts: Vec<&str> = side_line.split('|').collect();
                let side: Vec<u8> = rle(parts[0].trim_start_matches("side").split_whitespace()).iter().map(|&v| v as u8).collect();
                let edge: Vec<u8> =
                    rle(parts[1].trim().trim_start_matches("edge").split_whitespace()).iter().map(|&v| v as u8).collect();
                let ground_java = rle(parts[2].trim().trim_start_matches("ground").split_whitespace());
                let ground_mine: Vec<i32> = (0..256).map(|c| ground(s.top_material(c)).ordinal() as i32).collect();
                e.check(ground_mine == ground_java, || format!("{at}: grounds of the top blocks"));
                let depth: Vec<i32> = (0..256).map(|c| if s.wet(c) { s.water_top(c) - s.top(c) } else { 0 }).collect();
                let columns_of =
                    Columns { codes: codes.clone(), water_depth: depth, ground: ground_java, side, edge: Some(edge) };
                let placed_line = get("placed").unwrap_or_else(|| panic!("{at}: no placed"));
                let mut p = Fields::new(placed_line);
                p.word();
                let salt = p.l();
                let java: Vec<i32> = placed_line.split_whitespace().skip(2).map(|w| w.parse().unwrap()).collect();
                let mine = column_plan::of(&columns_of, &Palette::new(rules), seed, cx, cz, salt);
                placed_n += mine.len();
                e.check(mine == java, || format!("{at}: placed\n  mine {mine:?}\n  Java {java:?}"));
                chunks += 1;
            }
            other => panic!("{world}: unexpected line {other}"),
        }
    }
    println!(
        "surface {world}: {verts} vertical mappings, {pts} points, {chunks} chunk plans ({blends} with soil ecotones), \
         {placed_n} plant placements"
    );
    assert!(chunks > 0);
    assert!(e.0 == 0, "{world}: {} mismatches with Java, first ones:\n{}", e.0, e.1.join("\n"));
}

#[test]
fn surface_gameplay_a() {
    check("gameplay_a", LandscapeScale::GAMEPLAY);
}

#[test]
fn surface_realistic_b() {
    check("realistic_b", LandscapeScale::REALISTIC);
}

/// The synthetic site of `SurfaceDump.Site`.
struct Synthetic([i32; 3]);

impl Site for Synthetic {
    fn code(&self, x: i32, z: i32) -> i32 {
        let h = ((x >> 3).wrapping_mul(31).wrapping_add((z >> 3).wrapping_mul(17)).wrapping_add((x >> 5) ^ (z >> 4))).rem_euclid(7);
        if h < 4 {
            self.0[0]
        } else if h < 6 {
            self.0[1]
        } else {
            self.0[2]
        }
    }

    fn gap_depth(&self, x: i32, z: i32) -> f64 {
        ((x.wrapping_mul(7).wrapping_add(z.wrapping_mul(13))).rem_euclid(11) - 8) as f64 / 2.0
    }

    fn light_stand(&self, x: i32, z: i32) -> bool {
        ((x >> 4) + (z >> 4)) & 1 == 0
    }
}

#[test]
fn anthill_plan() {
    let lines = require("anthill.txt");
    let seed = 20_260_927i64; // SEED_A of GoldenDump (gameplay_a)
    let mut h = Fields::new(&lines[0]);
    assert_eq!(h.word(), "codes");
    let codes = [h.i(), h.i(), h.i()];
    assert_eq!(codes, [
        HabitatBiome::FRESH_PINE_FOREST.ordinal() as i32,
        HabitatBiome::MIXED_FOREST.ordinal() as i32,
        HabitatBiome::HAY_MEADOW.ordinal() as i32
    ]);
    let k = h.f();
    let site = Synthetic(codes);
    let mut e = Errors(0, Vec::new());
    let (mut cands, mut sited) = (0, 0);
    for line in &lines[1..] {
        let mut f = Fields::new(line);
        let key = f.word();
        if key == "near" {
            let (ox, oz, radius) = (f.f(), f.f(), f.f());
            let java: Vec<i32> = line.split_whitespace().skip(4).map(|w| w.parse().unwrap()).collect();
            let near = anthill_plan::nearest(seed, &site, k, ox, oz, radius, 3, &|| false).unwrap();
            let mine: Vec<i32> = near.iter().flat_map(|a| [a.x, a.z]).collect();
            e.check(mine == java, || format!("{line}: mine {mine:?}"));
            continue;
        }
        let (i, j) = (f.i(), f.i());
        match key {
            "cand" => {
                let a = anthill_plan::candidate(seed, i, j).expect("candidate");
                let (x, z, size, priority, light) = (f.i(), f.i(), f.u(), f.f(), f.b());
                let layers: Vec<i32> = line.split_whitespace().skip(8).map(|w| w.parse().unwrap()).collect();
                e.check(
                    a.x == x && a.z == z && a.size.ordinal() == size && same(a.priority, priority) && a.light == light
                        && a.layers == layers,
                    || format!("{line}: mine {a:?}"),
                );
                cands += 1;
            }
            "spaced" => {
                let mine = anthill_plan::spaced(seed, i, j).is_some();
                e.check(mine == f.b(), || format!("{line}: mine {mine}"));
            }
            "sited" => {
                let mine = anthill_plan::sited(seed, i, j, &site, k).map(|a| format!("{} {}", a.x, a.z)).unwrap_or("-".into());
                let java = line.split_whitespace().skip(3).collect::<Vec<_>>().join(" ");
                sited += usize::from(mine != "-");
                e.check(mine == java, || format!("{line}: mine {mine}"));
            }
            "tries" => {
                let a = anthill_plan::spaced(seed, i, j).unwrap();
                let mine: Vec<i32> =
                    anthill_plan::sited_tries(seed, i, j, &a, &site, k).iter().flat_map(|p| [p.x, p.z]).collect();
                let java: Vec<i32> = line.split_whitespace().skip(3).map(|w| w.parse().unwrap()).collect();
                e.check(mine == java, || format!("{line}: mine {mine:?}"));
            }
            "why" => {
                let a = anthill_plan::spaced(seed, i, j).unwrap();
                let mine = anthill_plan::why_not(seed, i, j, &a, &site, k).map_or(-1, |r| r.ordinal() as i32);
                e.check(mine == f.i(), || format!("{line}: mine {mine}"));
            }
            other => panic!("unexpected line {other}"),
        }
    }
    println!("anthills: {cands} candidates, {sited} sited");
    assert!(cands > 0);
    assert!(e.0 == 0, "{} mismatches with Java, first ones:\n{}", e.0, e.1.join("\n"));
}
