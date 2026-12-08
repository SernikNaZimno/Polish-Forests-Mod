//! Golden test of the landscape model (stage R2): `LandscapeModel::sample` against the column samples dumped from the
//! Java model (`habitat_<scale>_<seed>.txt`, worlds with the Tatras), field by field, and the PRESENT_DAY habitat codes
//! of the classifier on the Rust model.
//!
//! Discrete fields (water level, kinds, type, substrate, landform bits, Tatra part, rock, stream order, flags, shore
//! level, lake id) and the habitat codes must be equal. Continuous fields must be bit-equal or within `REL_TOL`: Java's
//! `Math.exp/sin/cos/tanh/pow` are HotSpot intrinsics, not StrictMath, and may differ from Rust's libm in the last bit
//! (`Math.hypot`, `Math.atan2` are StrictMath and ported exactly in `jmath`). Sources of the differences seen: the
//! region blend weights `Math.exp(-d)` (LandscapeModel.java:1094), the valley profile `Math.tanh`
//! (LandscapeModel.java:1337, :1435, :1469), `Math.pow` (:1316, :3671), the coast `Math.sin/exp` (:500, :532, :922,
//! :924), the river soft maximum and meanders (`Math.exp/sin/cos` in RiverNetwork.java and MeanderField.java) and
//! the Tatra fields (TatraField.java, TatraWaters.java). Measured worst relative difference: 1.8e-12 (channel distance,
//! realistic A); 98-100 % of the values per field are bit-equal.
//!
//! `PF_GOLDEN_LIMIT=n` checks only the first n rows of each file (quick runs); `PF_GOLDEN_VERBOSE=1` prints every
//! differing field.

mod common;

use common::{read_sample, require, Fields};
use pf_core::habitat::{HabitatClassifier, Mode};
use pf_core::landscape::{ColumnSample, LandscapeModel, LandscapeScale};
use std::collections::BTreeMap;
use std::sync::Arc;

const SEED_A: i64 = 20260927;
const SEED_B: i64 = -7_316_550_294_015_845_337;

/// Relative tolerance of the continuous fields that pass through Java's `Math.sin/cos/exp/pow/tanh` intrinsics (which
/// may differ from the platform libm in the last bit): see the module documentation of `landscape::model`.
const REL_TOL: f64 = 1e-9;

#[derive(Default)]
struct Stats {
    exact: usize,
    close: usize,
    bad: usize,
    /// Largest relative difference among the close values.
    worst: f64,
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn close(a: f64, b: f64) -> bool {
    same(a, b) || (a - b).abs() <= REL_TOL * a.abs().max(b.abs()).max(1.0)
}

/// (name, rust, java) of the continuous fields.
fn doubles(s: &ColumnSample) -> Vec<(&'static str, f64)> {
    let t = &s.terrain;
    let w = &s.waters;
    vec![
        ("surface", s.surface),
        ("coverDepth", s.cover_depth),
        ("rawSurface", t.raw_surface),
        ("coastD", t.coast_d),
        ("wOutwashPlain", t.w_outwash_plain),
        ("wMorainePlateau", t.w_moraine_plateau),
        ("wOldGlacialPlain", t.w_old_glacial_plain),
        ("wFoothills", t.w_foothills),
        ("wBeskids", t.w_beskids),
        ("wCoastland", t.w_coastland),
        ("convexity", t.convexity),
        ("duneHeight", t.dune_height),
        ("ridgeProfile", t.ridge_profile),
        ("massif", t.massif),
        ("summit", t.summit),
        ("cliffHeight", t.cliff_height),
        ("lowShore", t.low_shore),
        ("bareSandWidth", t.bare_sand_width),
        ("sandiness", t.sandiness),
        ("sBar", t.s_bar),
        ("slope", t.slope),
        ("aspect", t.aspect),
        ("beachWidth", t.beach_width),
        ("wTatra", t.w_tatra),
        ("wPodhale", t.w_podhale),
        ("channelDist", w.channel_dist),
        ("channelWidth", w.channel_width),
        ("channelLevel", w.channel_level),
        ("u", w.u),
        ("floorHalfWidth", w.floor_half_width),
        ("channelGradient", w.channel_gradient),
        ("s", w.s),
        ("standingWaterRadius", w.standing_water_radius),
        ("floorChannelDist", w.floor_channel_dist),
        ("floorChannelWidth", w.floor_channel_width),
        ("floorChannelLevel", w.floor_channel_level),
        ("floorChannelGradient", w.floor_channel_gradient),
        ("softChannelLevel", w.soft_channel_level),
        ("floorFine", w.floor_fine),
        ("oceanicity", s.region.oceanicity),
        ("mountainInfluence", s.region.mountain_influence),
    ]
}

/// The discrete fields as integers.
fn discrete(s: &ColumnSample) -> Vec<(&'static str, i64)> {
    let t = &s.terrain;
    let w = &s.waters;
    vec![
        ("waterLevel", s.water_level as i64),
        ("waterKind", s.water_kind.ordinal() as i64),
        ("type", s.kind.ordinal() as i64),
        ("substrate", s.substrate.ordinal() as i64),
        ("landformBits", t.landform_bits as i64),
        ("tatraPart", t.tatra_part.ordinal() as i64),
        ("rock", t.rock.map_or(-1, |r| r.ordinal() as i64)),
        ("streamOrder", w.stream_order as i64),
        ("headwaters", w.headwaters as i64),
        ("inFloor", w.in_floor as i64),
        ("convexBank", w.convex_bank as i64),
        ("shoreLevel", w.shore_level as i64),
        ("standingWaterKind", w.standing_water_kind.ordinal() as i64),
        ("ombrotrophicPeat", w.ombrotrophic_peat as i64),
        ("lakeId", w.lake_id),
    ]
}

fn limit() -> usize {
    std::env::var("PF_GOLDEN_LIMIT").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX)
}

fn check(name: &str, seed: i64, scale: LandscapeScale) {
    let verbose = std::env::var("PF_GOLDEN_VERBOSE").is_ok();
    let model = Arc::new(LandscapeModel::new(seed, scale, 1.0, true));
    let present = HabitatClassifier::with_model(seed, model.clone(), Mode::PRESENT_DAY);
    let mut stats: BTreeMap<&'static str, Stats> = BTreeMap::new();
    let mut discrete_bad = Vec::new();
    let mut code_bad = Vec::new();
    let lines = require(name);
    let n = lines.len().min(limit());
    for line in &lines[..n] {
        let mut f = Fields::new(line);
        let (x, z) = (f.f(), f.f());
        let java = read_sample(&mut f);
        let _natural = f.i();
        let present_java = f.i();
        let rust = model.sample(x, z);
        for ((name, r), (_, j)) in doubles(&rust).into_iter().zip(doubles(&java)) {
            let s = stats.entry(name).or_default();
            if same(r, j) {
                s.exact += 1;
            } else if close(r, j) {
                s.close += 1;
                s.worst = s.worst.max((r - j).abs() / r.abs().max(j.abs()).max(1.0));
            } else {
                s.bad += 1;
                if verbose {
                    eprintln!("{name} ({x}, {z}): {name} rust {r} java {j}");
                }
            }
        }
        for ((field, r), (_, j)) in discrete(&rust).into_iter().zip(discrete(&java)) {
            if r != j {
                discrete_bad.push(format!("({x}, {z}) {field}: rust {r} java {j}"));
            }
        }
        let code = present.classify(&rust, x, z);
        if code != present_java {
            code_bad.push(format!("({x}, {z}): present-day rust {code} java {present_java}"));
        }
    }
    eprintln!("{name}: {n} columns");
    for (field, s) in &stats {
        if s.close > 0 || s.bad > 0 {
            eprintln!("  {field:>22}: exact {} close {} (worst {:.1e}) bad {}", s.exact, s.close, s.worst, s.bad);
        }
    }
    let bad: usize = stats.values().map(|s| s.bad).sum();
    eprintln!("  continuous fields beyond tolerance: {bad}; discrete mismatches: {}; present-day codes: {}", discrete_bad.len(), code_bad.len());
    for d in discrete_bad.iter().take(20) {
        eprintln!("  {d}");
    }
    for d in code_bad.iter().take(10) {
        eprintln!("  {d}");
    }
    assert!(bad == 0 && discrete_bad.is_empty() && code_bad.is_empty(), "{name}: the Rust model differs from Java");
}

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
