//! Golden terrain of the Java mod's own tests, recomputed with the Rust model: the SHA-256 hashes of
//! `src/test/resources/golden_terrain_m2.txt` (GoldenTerrainTest: worlds without the Tatras, both scales, both seeds and
//! the region slider 0.5) and `golden_terrain_tatra.txt` (GoldenTatraTest: patches in the Tatra massifs). A hash covers
//! surface and cover depth (rounded to 1e-6 m), water level, water kind, type, substrate and the top block Y in both
//! vertical mappings (and the Tatra part and rock for the Tatra file), so a match means the patch is equal to Java's up
//! to 1e-6 m.
//!
//! The files are read from the mod's test resources (read only); the test is skipped when they are missing.
//!
//! The test takes 1–6 minutes, so it runs only with `PF_SLOW_TESTS=1` (otherwise it prints a skip note and passes).

use pf_core::landscape::{ColumnSample, LandscapeModel, LandscapeScale, LandscapeType, NO_WATER};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn resource(name: &str) -> Option<String> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/test/resources").join(name);
    std::fs::read_to_string(p).ok()
}

struct Patch {
    name: String,
    n: i64,
    x: i64,
    z: i64,
    step: i64,
    hash: String,
}

struct Set {
    scale: LandscapeScale,
    seed: i64,
    region_scale: f64,
    patches: Vec<Patch>,
}

fn read(text: &str) -> Vec<Set> {
    let mut sets: Vec<Set> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let t: Vec<&str> = line.split_whitespace().collect();
        match t[0] {
            "set" => sets.push(Set {
                scale: if t[1] == "realistic" { LandscapeScale::REALISTIC } else { LandscapeScale::GAMEPLAY },
                seed: t[2].parse().unwrap(),
                region_scale: if t.len() > 3 { t[3].parse().unwrap() } else { 1.0 },
                patches: Vec::new(),
            }),
            "patch" => sets.last_mut().unwrap().patches.push(Patch {
                name: t[1].to_owned(),
                n: t[2].parse().unwrap(),
                x: t[3].parse().unwrap(),
                z: t[4].parse().unwrap(),
                step: t[5].parse().unwrap(),
                hash: t[6].to_owned(),
            }),
            _ => {}
        }
    }
    sets
}

/// `PolandDimension.blocksForMeters` (the realistic vertical mapping).
fn real_blocks_for_meters(meters: f64) -> f64 {
    const KNEE: f64 = 1_200.0;
    const SOFTNESS: f64 = 80.0;
    const COMPRESSION: f64 = 1.7626;
    let softplus = |x: f64| if x > 30.0 { x } else { x.exp().ln_1p() };
    if meters <= KNEE - 4.0 * SOFTNESS {
        return meters;
    }
    let x = (meters - KNEE) / SOFTNESS;
    meters - (1.0 - 1.0 / COMPRESSION) * SOFTNESS * (softplus(x) - softplus(-4.0))
}

/// `VerticalScale.GAMEPLAY.blocksForMeters`.
fn gameplay_blocks_for_meters(meters: f64) -> f64 {
    const A: f64 = 1.89;
    const P: f64 = 0.742;
    let m = meters.abs();
    let b = if m < 1.0 { A * m } else { A * m.powf(P) };
    b.copysign(meters)
}

fn top_block_y(blocks: f64) -> i32 {
    (63.0 + blocks).floor() as i32 - 1
}

fn m1_type_name(t: LandscapeType) -> &'static str {
    match t {
        LandscapeType::OUTWASH_PLAIN => "SANDR",
        LandscapeType::MORAINE_PLATEAU => "WYSOCZYZNA_MORENOWA",
        LandscapeType::OLD_GLACIAL_PLAIN => "ROWNINA_STAROGLACJALNA",
        LandscapeType::FOOTHILLS => "POGORZE",
        LandscapeType::BESKIDS => "BESKIDY",
        LandscapeType::COASTLAND => "POBRZEZE",
        LandscapeType::SEA => "MORZE",
        t => t.name(),
    }
}

/// `GoldenTerrainTest.fieldBytes` (+ `GoldenTatraTest`'s Tatra part and rock).
fn field_bytes(s: &ColumnSample, tatra: bool) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&pf_core::jmath::round(s.surface * 1e6).to_be_bytes());
    out.extend_from_slice(&(s.water_level as i64).to_be_bytes());
    out.extend_from_slice(format!("{};", s.water_kind.name()).as_bytes());
    out.extend_from_slice(format!("{};", m1_type_name(s.kind)).as_bytes());
    out.extend_from_slice(format!("{};", s.substrate.name()).as_bytes());
    out.extend_from_slice(&pf_core::jmath::round(s.cover_depth * 1e6).to_be_bytes());
    let wet = s.water_level != NO_WATER && s.water_level > s.surface.floor() as i32;
    let w = s.water_level as f64;
    for y in [
        top_block_y(real_blocks_for_meters(s.surface)),
        if wet { top_block_y(real_blocks_for_meters(w)) } else { i32::MIN },
        top_block_y(gameplay_blocks_for_meters(s.surface)),
        if wet { top_block_y(gameplay_blocks_for_meters(w)) } else { i32::MIN },
    ] {
        out.extend_from_slice(&y.to_be_bytes());
    }
    if tatra {
        out.extend_from_slice(format!("{};", s.terrain.tatra_part.name()).as_bytes());
        out.extend_from_slice(format!("{};", s.terrain.rock.map_or("null", |r| r.name())).as_bytes());
    }
    out
}

fn check(file: &str, tatra: bool) {
    let Some(text) = resource(file) else {
        eprintln!("{file} not found in src/test/resources: skipped");
        return;
    };
    let mut bad = Vec::new();
    let mut total = 0;
    for set in read(&text) {
        let model = LandscapeModel::new(set.seed, set.scale, set.region_scale, tatra);
        for p in &set.patches {
            let mut h = Sha256::new();
            for k in 0..p.n * p.n {
                let x = p.x + (k % p.n - p.n / 2) * p.step;
                let z = p.z + (k / p.n - p.n / 2) * p.step;
                h.update(field_bytes(&model.sample(x as f64, z as f64), tatra));
            }
            total += 1;
            let got: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
            if got != p.hash {
                bad.push(format!("{} {} {} / {}", set.scale.id, set.seed, set.region_scale, p.name));
            }
        }
    }
    eprintln!("{file}: {} of {total} patches equal", total - bad.len());
    assert!(bad.is_empty(), "{file}: patches differ: {bad:#?}");
}

/// Whether the slow tests are switched on (`PF_SLOW_TESTS=1`); prints a skip note otherwise.
fn slow(test: &str) -> bool {
    let on = std::env::var("PF_SLOW_TESTS").is_ok_and(|v| v == "1");
    if !on {
        eprintln!("{test}: skipped (1-6 minutes); set PF_SLOW_TESTS=1 to run it");
    }
    on
}

#[test]
fn m2_terrain_without_tatras() {
    if slow("m2_terrain_without_tatras") {
        check("golden_terrain_m2.txt", false);
    }
}

#[test]
fn tatra_terrain() {
    if slow("tatra_terrain") {
        check("golden_terrain_tatra.txt", true);
    }
}
