//! `Coast`: classifier step 2, the coastal belt cD < B + D + 2000k (§5.2, ecology report §4): beach, dunes, crowberry
//! pine forest, cliff and lagoon hinterland. Dune and cliff shores are told apart by `terrain.low_shore` (D5, step
//! K5b), not by the landform. Valley floors and shores of standing water are left to the waterside zones.

use super::association::Association;
use super::calibration as cal;
use super::habitat_biome::HabitatBiome;
use super::habitat_classifier::{result, Column};
use super::zone::Zone;
use crate::jmath;
use crate::landscape::{Landform, Substrate};

pub(crate) fn classify(c: &Column) -> i32 {
    let t = c.t;
    let k = c.k;
    let c_d = t.coast_d;
    // K8b2: the beach width of the column; B·k without a coast sample.
    let b = c.beach_width();
    let d = cal::DUNES_D * k;
    // The crowberry pine forest boundary (2000 m·k) jitters with the variant noise; the belt ends beyond its farthest
    // position.
    let is_pine_forest = cal::COASTAL_PINE_K * k;
    if c_d < 0.0 || c_d >= jmath::max(b + d + is_pine_forest, is_pine_forest * (1.0 + cal::COASTAL_PINE_JITTER)) {
        return result::NONE;
    }
    let sub = c.substrate;
    let dune_shore = c.is_dune_shore();
    // Cliff (high shore only): a face of bare till and a top with scrub in the plateau biome; beyond it windswept forest.
    let raw = t.raw_surface;
    if !dune_shore && t.has(Landform::CLIFF) {
        return result::of_zone(Zone::CLIFF_FACE);
    }
    if !dune_shore && sub == Substrate::GLACIAL_TILL && raw > cal::CLIFF_H && c.H > cal::CLIFF_H {
        let edge = b + raw / 2.5 + cal::CLIFF_TOP_K * k;
        if c_d < edge + cal::CLIFF_TOP_K * k {
            return result::of_zone(Zone::CLIFF_TOP);
        }
        if c_d < edge + cal::CLIFF_WINDSWEPT_FOREST_K * k {
            return result::of(None, Zone::NONE, Association::WINDSWEPT);
        }
        return result::NONE;
    }
    if c_d < b {
        let z = if raw > cal::SHINGLE_BEACH_RAW { Association::SHINGLE } else { Association::TYPICAL };
        let s = if c_d >= cal::STRANDLINE_B * b { Zone::STRANDLINE } else { Zone::NONE };
        return result::of(Some(HabitatBiome::BEACH), s, z);
    }
    if sub == Substrate::BEACH_SAND {
        let s = if c_d < b + cal::EMBRYO_DUNE_K * k { Zone::EMBRYO_DUNE } else { Zone::NONE };
        return result::of(Some(HabitatBiome::WHITE_DUNE), s, Association::TYPICAL);
    }
    // Valley floors and shores of standing water near the sea: waterside zones; on a dune shore the dunes run across
    // the valley floors except at the river mouth (step H, D5).
    let floor = c.on_valley_floor();
    if floor && !c.dune_over_floor() || c.w.s < cal::LAKE_ALDER_CARR_K * k {
        return result::NONE;
    }
    if sub != Substrate::SAND {
        return result::NONE;
    }
    // Lagoon hinterland: a low shore behind the dunes (sea level 0 m, h = H − 1), only on a dune shore and not on a
    // valley floor under the dunes.
    let h = c.H - 1.0;
    if dune_shore && c_d >= b + d && !floor {
        if h <= cal::LAGOON_PEAT_H {
            return result::of(Some(HabitatBiome::FEN), Zone::NONE, Association::TYPICAL);
        }
        if h <= cal::LAGOON_ALDER_CARR_H {
            return result::of(Some(HabitatBiome::ALDER_CARR), Zone::NONE, Association::SPIT);
        }
    }
    if c_d < c.dune_belt_end() {
        return result::of(Some(HabitatBiome::GRAY_DUNE), Zone::NONE, Association::TYPICAL);
    }
    let range = is_pine_forest * (1.0 + cal::COASTAL_PINE_JITTER * (2.0 * c.variant(4) - 1.0));
    if c.H >= cal::COASTAL_PINE_H || c_d >= range {
        return result::NONE;
    }
    if c.dgw() <= cal::DGW_BOGGY {
        return result::of(Some(HabitatBiome::BOG_WOODLAND), Zone::NONE, Association::SPIT);
    }
    let z = if c_d < b + d + cal::WINDSWEPT_PINE_K * k { Association::STUNTED } else { Association::TYPICAL };
    result::of(Some(HabitatBiome::COASTAL_PINE_FOREST), Zone::NONE, z)
}
