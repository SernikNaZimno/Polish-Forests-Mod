//! `ColumnSample`: the result of sampling the landscape model in one column. Field meanings are documented in the
//! Java record (`ColumnSample.java`); NaN means "not applicable", +inf in distances "out of range".

use super::types::{Landform, LandscapeType, Substrate, TatraPart, WaterKind};


pub const NO_WATER: i32 = i32::MIN;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnSample {
    pub surface: f64,
    pub water_level: i32,
    pub water_kind: WaterKind,
    pub kind: LandscapeType,
    pub substrate: Substrate,
    pub cover_depth: f64,
    pub terrain: Terrain,
    pub waters: Waters,
    pub region: Region,
}

impl ColumnSample {
    pub fn has_water(&self) -> bool {
        self.water_level != NO_WATER && self.water_level > self.surface_meters()
    }

    /// Height of the top face of the highest ground block, in whole meters.
    pub fn surface_meters(&self) -> i32 {
        self.surface.floor() as i32
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Terrain {
    pub raw_surface: f64,
    pub coast_d: f64,
    pub w_outwash_plain: f64,
    pub w_moraine_plateau: f64,
    pub w_old_glacial_plain: f64,
    pub w_foothills: f64,
    pub w_beskids: f64,
    pub w_coastland: f64,
    pub landform_bits: i32,
    pub convexity: f64,
    pub dune_height: f64,
    pub ridge_profile: f64,
    pub massif: f64,
    pub summit: f64,
    pub cliff_height: f64,
    pub low_shore: f64,
    pub bare_sand_width: f64,
    pub sandiness: f64,
    pub s_bar: f64,
    pub slope: f64,
    pub aspect: f64,
    pub beach_width: f64,
    pub w_tatra: f64,
    pub w_podhale: f64,
    pub tatra_part: TatraPart,
    /// Solid Tatra rock under the cover, `None` for the stone of the rest of the world.
    pub rock: Option<Substrate>,
}

impl Terrain {
    #[inline]
    pub fn has(&self, landform: Landform) -> bool {
        (self.landform_bits & landform.bit()) != 0
    }
}


crate::landscape::types::java_enum!(
    /// Kind of the standing water nearest to the column.
    StandingWaterKind { NONE, TUNNEL_VALLEY_LAKE, SINK_LAKE, KETTLE_POND, KETTLE_BOG, OXBOW_LAKE, TARN }
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Waters {
    pub stream_order: i32,
    pub headwaters: bool,
    pub channel_dist: f64,
    pub channel_width: f64,
    pub channel_level: f64,
    pub in_floor: bool,
    pub u: f64,
    pub floor_half_width: f64,
    pub channel_gradient: f64,
    pub convex_bank: bool,
    pub s: f64,
    pub shore_level: i32,
    pub standing_water_kind: StandingWaterKind,
    pub ombrotrophic_peat: bool,
    pub lake_id: i64,
    pub standing_water_radius: f64,
    pub floor_channel_dist: f64,
    pub floor_channel_width: f64,
    pub floor_channel_level: f64,
    pub floor_channel_gradient: f64,
    pub soft_channel_level: f64,
    pub floor_fine: f64,
}

impl Waters {
    /// No watercourses and no standing water.
    pub const NONE: Waters = Waters {
        stream_order: 0,
        headwaters: false,
        channel_dist: f64::INFINITY,
        channel_width: f64::NAN,
        channel_level: f64::NAN,
        in_floor: false,
        u: f64::NAN,
        floor_half_width: f64::NAN,
        channel_gradient: f64::NAN,
        convex_bank: false,
        s: f64::INFINITY,
        shore_level: NO_WATER,
        standing_water_kind: StandingWaterKind::NONE,
        ombrotrophic_peat: false,
        lake_id: 0,
        standing_water_radius: f64::NAN,
        floor_channel_dist: f64::INFINITY,
        floor_channel_width: f64::NAN,
        floor_channel_level: f64::NAN,
        floor_channel_gradient: f64::NAN,
        soft_channel_level: f64::NAN,
        floor_fine: 0.0,
    };
}

/// Regional fields: oceanicity O and mountain influence P.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region {
    pub oceanicity: f64,
    pub mountain_influence: f64,
}

