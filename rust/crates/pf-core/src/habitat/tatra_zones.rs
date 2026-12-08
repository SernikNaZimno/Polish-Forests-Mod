//! `TatraZones` (step TT2): the surface zones of the Tatra rocks, before the belts: SNOW_PATCH in north-facing gullies
//! and cirques above about SNOW_FROM m, SCREE on scree cones, BARE_ROCK on pinnacles, walls steeper than about
//! BARE_SLOPE° in blocks and patches of the summit ridges above about BARE_FROM m. Every threshold jitters (Z10).

use super::habitat_classifier::{result, Column};
use super::zone::Zone;
use crate::jmath;
use crate::landscape::Landform;

pub(crate) const SNOW_FROM: f64 = 1_700.0;
pub(crate) const SNOW_JITTER: f64 = 60.0;
/// Aspect within this many degrees of north (the downslope direction).
pub(crate) const SNOW_ASPECT: f64 = 50.0;
pub(crate) const BARE_SLOPE: f64 = 48.0;
pub(crate) const BARE_FROM: f64 = 2_250.0;

pub(crate) fn classify(c: &Column) -> i32 {
    let tatra_rock = c.t.rock.is_some_and(|r| r.is_tatra_rock());
    if !tatra_rock || c.t.w_tatra < 0.5 {
        return result::NONE;
    }
    let f = c.t.landform_bits;
    let e = c.t.aspect;
    let north = !e.is_nan() && (e < SNOW_ASPECT || e > 360.0 - SNOW_ASPECT);
    let hollow = (f & (Landform::GULLY.bit() | Landform::CIRQUE.bit())) != 0;
    if north && hollow && c.H > SNOW_FROM + SNOW_JITTER * c.jitter_noise(41, 120.0) {
        let share = 0.35 + 0.45 * smooth(SNOW_FROM, SNOW_FROM + 400.0, c.H);
        if c.patch_q_at(42, 45.0) < share {
            return result::of_zone(Zone::SNOW_PATCH);
        }
    }
    if (f & Landform::SCREE.bit()) != 0 {
        return result::of_zone(Zone::SCREE);
    }
    if (f & Landform::PINNACLE.bit()) != 0
        || c.block_slope() > BARE_SLOPE + 6.0 * c.jitter_noise(43, 90.0)
        || c.H > BARE_FROM + 80.0 * c.jitter_noise(44, 200.0) && c.patch_q_at(45, 50.0) < 0.6
    {
        return result::of_zone(Zone::BARE_ROCK);
    }
    result::NONE
}

fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = jmath::clamp((v - a) / (b - a), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
