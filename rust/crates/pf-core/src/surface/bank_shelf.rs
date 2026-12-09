//! `BankShelf`: the bank shelf and the shore belt of the bed (docs/03-m2-biomy.md §7.2, §7.6): the ramp of the dry
//! columns down to fresh model water, the guard against spilling water, the shore flags. See the Java class comment.

use super::chunk_surface::{self as cs, ChunkSurface};
use super::surface_builder::Work;
use crate::habitat::{Habitat, Zone};
use crate::landscape::{ColumnSample, StandingWaterKind, WaterKind, Waters, NO_WATER};

pub const MAX_DROP: i32 = 3;
pub const LAKE_SHORE_WIDTH: f64 = 2.0;
pub const SHORE_BED_WIDTH: i32 = 2;
pub const GUARD_FULL: i32 = 9;
pub const GUARD_REACH: i32 = GUARD_FULL + MAX_DROP - 1;
pub const RAMP: i32 = MAX_DROP;
pub const FADE: i32 = 2 * MAX_DROP;
pub const NEAR_FIELD: f64 = 10.0;

/// Zones of the shore columns.
pub fn shelf_zone(code: i32) -> bool {
    matches!(Habitat::zone(code), Zone::POINT_BAR | Zone::TALL_HERBS | Zone::SHORE_REEDBED | Zone::WILLOW_SCRUB)
}

fn standing(w: &Waters) -> bool {
    match w.standing_water_kind {
        StandingWaterKind::TUNNEL_VALLEY_LAKE
        | StandingWaterKind::SINK_LAKE
        | StandingWaterKind::KETTLE_POND
        | StandingWaterKind::OXBOW_LAKE
        | StandingWaterKind::TARN => w.shore_level != NO_WATER,
        _ => false,
    }
}

/// The column lies on the first blocks of the shore of a lake, kettle pond or oxbow lake.
pub fn lake_shore(s: &ColumnSample) -> bool {
    let w = &s.waters;
    standing(w) && w.s > 0.0 && w.s <= LAKE_SHORE_WIDTH
}

/// The drop one water column allows a dry column h blocks above it at Chebyshev distance k.
pub fn water_drop(h: i32, k: i32) -> i32 {
    h.min(MAX_DROP).min(FADE - h) + 1 - k
}

/// The distance from which the fields of a sample allow water.
pub fn water_reach(s: &ColumnSample) -> f64 {
    let w = &s.waters;
    crate::jmath::min(w.channel_dist, standing_water_dist(w)) - 2.0
}

pub fn water_may_be_near(s: &ColumnSample) -> bool {
    water_may_be_within(s, NEAR_FIELD - 2.0)
}

fn standing_water_dist(w: &Waters) -> f64 {
    if w.standing_water_kind == StandingWaterKind::KETTLE_BOG || w.shore_level == NO_WATER { f64::INFINITY } else { w.s }
}

pub fn water_may_be_within(s: &ColumnSample, d: f64) -> bool {
    water_reach(s) <= d
}

/// Lowers the dry columns near water (fills `top`, the flags SHELF and SHORE).
pub(crate) fn apply(w: &mut Work, out: &mut ChunkSurface) {
    let mut lowered = [0i32; 256];
    let mut candidates = [false; 256];
    let mut any = false;
    for i in 0..256 {
        if w.wet(i) {
            continue;
        }
        let s = &w.columns[i];
        let a = out.top[i];
        let drop = w.ramp_drop(i);
        let shore_zone = shelf_zone(w.codes[i]) || lake_shore(s);
        if drop == 0 && !shore_zone && !w.may_touch_lake(i) {
            continue;
        }
        let mut adjacent = cs::NO_WATER;
        let mut sea = false;
        let mut touches_lake = false;
        for dir in 0..4 {
            let water = w.neighbor_water(i, dir);
            if water != cs::NO_WATER {
                adjacent = adjacent.max(water);
                let kind = w.neighbor_kind(i, dir);
                sea |= kind == WaterKind::SEA;
                touches_lake |= kind.is_lake();
            }
        }
        if adjacent != cs::NO_WATER && (shore_zone || touches_lake) {
            out.flags[i] |= cs::SHORE;
        }
        if drop == 0 || sea || adjacent >= a {
            continue;
        }
        lowered[i] = (a - drop).max(adjacent);
        candidates[i] = true;
        any = true;
    }
    if !any {
        return;
    }
    let guard = w.guard_field(&candidates);
    for i in 0..256 {
        if !candidates[i] {
            continue;
        }
        let a = out.top[i];
        let t = a.min(lowered[i].max(guard[i]));
        if t < a {
            out.top[i] = t;
            out.flags[i] |= cs::SHELF;
        }
    }
}

/// The shore belt of the bed.
pub(crate) fn shore_bed(w: &Work, i: usize) -> bool {
    let s = &w.columns[i];
    let kind = s.water_kind;
    if kind != WaterKind::RIVER && !kind.is_lake() {
        return false;
    }
    let x = (i >> 4) as i32;
    let z = (i & 15) as i32;
    let r = SHORE_BED_WIDTH;
    for dx in -r..=r {
        let nx = x + dx;
        if !(0..=15).contains(&nx) {
            continue;
        }
        for dz in -r..=r {
            let nz = z + dz;
            if (0..=15).contains(&nz) && !w.wet((nx << 4 | nz) as usize) {
                return true;
            }
        }
    }
    if x >= r && x <= 15 - r && z >= r && z <= 15 - r {
        return false;
    }
    if kind == WaterKind::RIVER {
        return -s.waters.channel_dist <= r as f64;
    }
    -s.waters.s <= r as f64
}
