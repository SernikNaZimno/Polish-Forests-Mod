//! Golden test of the habitat classifier: column samples of the Java landscape model and their habitat codes
//! (`habitat_<scale>_<seed>.txt`). Stage R1 checks the NATURAL mode; the PRESENT_DAY mode needs the landscape model
//! (stage R2), so its codes are only read here.

mod common;

use common::{read_sample, require, same, Fields};
use pf_core::habitat::{Habitat, HabitatClassifier, Mode};
use pf_core::landscape::{ColumnSample, LandscapeScale};

pub struct Row {
    pub x: f64,
    pub z: f64,
    pub sample: ColumnSample,
    pub natural: i32,
    pub present_day: i32,
    pub dgw: f64,
}

fn rows(name: &str) -> Vec<Row> {
    require(name)
        .iter()
        .map(|line| {
            let mut f = Fields::new(line);
            let (x, z) = (f.f(), f.f());
            let sample = read_sample(&mut f);
            Row { x, z, sample, natural: f.i(), present_day: f.i(), dgw: f.f() }
        })
        .collect()
}

fn check(name: &str, seed: i64, scale: LandscapeScale) {
    let rows = rows(name);
    assert!(rows.len() > 500, "{name}: {} rows", rows.len());
    let c = HabitatClassifier::new(seed, scale, Mode::NATURAL);
    let mut bad = Vec::new();
    let mut biomes = std::collections::BTreeSet::new();
    for r in &rows {
        let code = c.classify(&r.sample, r.x, r.z);
        biomes.insert(Habitat::biome(r.natural).name());
        if code != r.natural {
            bad.push(format!(
                "({}, {}): rust {:?} != java {:?}",
                r.x,
                r.z,
                Habitat::of(code),
                Habitat::of(r.natural)
            ));
        }
        let d = c.dgw(&r.sample, r.x, r.z);
        if !same(d, r.dgw) {
            bad.push(format!("({}, {}): dgw {d} != {}", r.x, r.z, r.dgw));
        }
    }
    eprintln!("{name}: {} columns, {} biomes: {biomes:?}", rows.len(), biomes.len());
    assert!(bad.is_empty(), "{name}: {} of {} differ, first: {:#?}", bad.len(), rows.len(), &bad[..bad.len().min(8)]);
}

const SEED_A: i64 = 20260927;
const SEED_B: i64 = -7_316_550_294_015_845_337;

#[test]
fn gameplay_a() {
    check("habitat_gameplay_a.txt", SEED_A, LandscapeScale::GAMEPLAY);
}

#[test]
fn gameplay_b() {
    check("habitat_gameplay_b.txt", SEED_B, LandscapeScale::GAMEPLAY);
}

#[test]
fn realistic_a() {
    check("habitat_realistic_a.txt", SEED_A, LandscapeScale::REALISTIC);
}

#[test]
fn realistic_b() {
    check("habitat_realistic_b.txt", SEED_B, LandscapeScale::REALISTIC);
}
