//! `OpenWater`: classifier step 1, columns with water (§2.3, §4.4): sea, lagoon, river or stream, lake or dystrophic
//! lake; reedbed in shallow eutrophic water, submerged and floating-leaved plants in lakes, a floating mat in a
//! dystrophic lake.

use super::association::Association;
use super::calibration as cal;
use super::habitat_biome::HabitatBiome;
use super::habitat_classifier::{result, Column};
use super::waterside_zones::{self, StreamClass};
use super::zone::Zone;
use crate::jmath;
use crate::landscape::{StandingWaterKind, WaterKind};
use crate::noise;

/// Trophic state of standing water.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TrophicState {
    Eutrophic,
    Oligotrophic,
    Dystrophic,
}

pub(crate) fn classify(c: &Column) -> i32 {
    let s = c.s;
    if !s.has_water() {
        return result::NONE;
    }
    let z = s.water_level as f64 - s.surface;
    match s.water_kind {
        WaterKind::SEA => {
            if c.t.coast_d < 0.0 {
                return result::of(Some(HabitatBiome::SEA), Zone::NONE, Association::TYPICAL);
            }
            if z > cal::LAGOON_Z {
                return result::of(
                    Some(HabitatBiome::LAGOON),
                    if z <= cal::LAKE_DEPTH { Zone::SUBMERGED_PLANTS } else { Zone::NONE },
                    Association::TYPICAL,
                );
            }
            result::of(Some(HabitatBiome::REEDBED), Zone::REEDBED, Association::TYPICAL)
        }
        WaterKind::RIVER => result::of(
            Some(if waterside_zones::stream_class(c) == StreamClass::C { HabitatBiome::STREAM } else { HabitatBiome::RIVER }),
            Zone::CHANNEL,
            Association::TYPICAL,
        ),
        WaterKind::LAKE | WaterKind::KETTLE | WaterKind::OXBOW => lake(c, z),
        // Step TT2/TT3: the Tatra tarns are clear, cold lakes without reeds, in their own biome.
        WaterKind::TARN => result::of(Some(HabitatBiome::MOUNTAIN_TARN), Zone::NONE, Association::TYPICAL),
        WaterKind::NONE => result::NONE,
    }
}

fn lake(c: &Column, z: f64) -> i32 {
    let oxbow = c.s.water_kind == WaterKind::OXBOW;
    let trophic = trophic_state(c);
    let biome = if trophic == TrophicState::Dystrophic { HabitatBiome::DYSTROPHIC_LAKE } else { HabitatBiome::LAKE };
    let association = if trophic == TrophicState::Oligotrophic { Association::LOBELIA_LAKE } else { Association::TYPICAL };
    // Distance from the shore into the water (m); s is negative in water.
    let mut water_depth = jmath::max(0.0, -c.w.s);
    if !water_depth.is_finite() {
        water_depth = 0.0;
    }
    if trophic == TrophicState::Dystrophic {
        if water_depth <= jmath::max(1.0, cal::LAKE_FLOATING_MAT_K * c.k * c.jitter()) {
            return result::of(Some(biome), Zone::FLOATING_MAT, association);
        }
        return result::of(Some(biome), if z <= cal::LAKE_DEPTH { Zone::SUBMERGED_PLANTS } else { Zone::NONE }, association);
    }
    // Oxbow lake: reedbed only in a belt by the shore (2–15 m), beyond it floating-leaved plants.
    let near_shore =
        !oxbow || water_depth <= jmath::max(cal::MIN_REEDBED, cal::LAKE_OXBOW_REEDBED_K * c.k) * c.jitter();
    if z <= cal::LAKE_REEDBED_Z && near_shore {
        if trophic == TrophicState::Eutrophic {
            // A biome in water bodies with room for a belt ≥ 12 m; in oxbow lakes the belt is 15 m·k, in small kettle
            // ponds only a zone.
            let radius = c.w.standing_water_radius;
            let band = if oxbow {
                cal::LAKE_OXBOW_REEDBED_K * c.k
            } else if radius.is_nan() || radius >= cal::LAKE_REEDBED_BIOME_RADIUS_K * c.k {
                cal::BIOME_BAND
            } else {
                0.0
            };
            return if band >= cal::BIOME_BAND {
                result::of(Some(HabitatBiome::REEDBED), Zone::REEDBED, association)
            } else {
                result::of(Some(biome), Zone::REEDBED, association)
            };
        }
        // Lobelia lake: reedbed only in patches.
        if c.patch_q(1) > cal::LAKE_LOBELIA_REEDBED {
            return result::of(Some(biome), Zone::REEDBED, association);
        }
    }
    let depth = if oxbow { cal::LAKE_DEPTH_OXBOW } else { cal::LAKE_DEPTH };
    if z > depth {
        return result::of(Some(biome), Zone::NONE, association);
    }
    if z >= cal::LAKE_FLOATING_LEAVED_FROM && z <= cal::LAKE_FLOATING_LEAVED_TO && trophic == TrophicState::Eutrophic {
        let share = if oxbow { cal::LAKE_FLOATING_LEAVED_OXBOW } else { cal::LAKE_FLOATING_LEAVED_LAKE };
        if c.patch_q(2) < share {
            return result::of(Some(biome), Zone::FLOATING_LEAVED_PLANTS, association);
        }
    }
    result::of(Some(biome), if z >= cal::LAKE_SUBMERGED { Zone::SUBMERGED_PLANTS } else { Zone::NONE }, association)
}

/// Trophic state of the nearest standing water: oxbow lakes and waters outside the outwash plain are eutrophic; tunnel
/// valley lakes and kettle ponds on the outwash plain follow the water body hash: dystrophic (< 0.3), oligotrophic
/// (lobelia lakes) or eutrophic.
pub(crate) fn trophic_state(c: &Column) -> TrophicState {
    let r = c.w.standing_water_kind;
    if c.w_outwash_plain <= 0.5 || r != StandingWaterKind::TUNNEL_VALLEY_LAKE && r != StandingWaterKind::KETTLE_POND {
        return TrophicState::Eutrophic;
    }
    // (mix(lakeId ^ 0x7A3E_11C5_2B9DL) >>> 11) * 0x1.0p-53
    let h = ((noise::mix(c.w.lake_id ^ 0x7A3E_11C5_2B9D) as u64) >> 11) as f64 * (1.0 / (1u64 << 53) as f64);
    if h < cal::LAKE_DYSTROPHIC {
        return TrophicState::Dystrophic;
    }
    if h < cal::LAKE_OLIGOTROPHIC { TrophicState::Oligotrophic } else { TrophicState::Eutrophic }
}
