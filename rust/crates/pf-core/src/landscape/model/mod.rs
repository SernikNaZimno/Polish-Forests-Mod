//! `LandscapeModel`: the procedural landscape model of Poland (port of `LandscapeModel.java`).
//!
//! Layers: L0 zone fields, L1 macroregions (warped Voronoi cells with a landscape type), L2 relief of the types blended
//! with softmax weights, L3 waters (river network, tunnel valley lakes, kettle ponds), the coast and the Tatra
//! complexes. Every point is a pure function of the seed; the caches never change a result.
//!
//! The coast lives in `coast.rs`, the tunnel valleys, kettles and lake basins in `waters.rs`.

mod coast;
mod waters;

use super::cache::{ConcMap, DirectCache};
use super::fields::{ChannelReliefField, CoarseTerrainField, PeakField, RegionalField};
use super::quantile::noise_quantile;
use super::rivers::{RiverHit, RiverNetwork};
use super::sample::{ColumnSample, Region, StandingWaterKind, Terrain, Waters, NO_WATER};
use super::scale::LandscapeScale;
use super::tatra_field::{self, Column, TatraField};
use super::tatra_waters::{self, TatraWaters};
use super::types::{Belt, Landform, LandscapeType, Substrate, TatraPart, WaterKind};
use crate::habitat::altitudinal_belts;
use crate::jmath;
use crate::noise::{self, Noise, smoothstep};
use std::sync::Arc;

pub(crate) use coast::{delta_extent, delta_scale_to_fit};
use waters::{TunnelBlock, TunnelGaps, TunnelLake};

/// Mean macroregion size with the slider at 1.0.
pub const BASE_REGION_SIZE: f64 = 64_000.0;
const BLEND_WIDTH: f64 = 5_000.0;
const OFFSETS_3X3: [u8; 9] = [6, 7, 8, 11, 12, 13, 16, 17, 18];
const BLEND_CUTOFF: f64 = 9.0;
const KETTLE_BANK: f64 = 45.0;
const GULLY_MEAN: f64 = 0.52;
/// Inland dunes: the `INLAND_DUNES` landform where the outwash plain dominates and the dune is higher (m).
pub const INLAND_DUNES_HEIGHT: f64 = 4.0;
const SEA_THRESHOLD: f64 = -0.22;

const GM_P: f64 = 0.45;
const GM_MIN_FIELD: f64 = 0.90;
const GM_MIN_WEIGHT: f64 = 0.98;
const GM_SEPARATION: f64 = 2.5;
const GM_SUMMIT_LO: f64 = 1_625.0;
const GM_SUMMIT_HI: f64 = 1_735.0;
const GM_FLOOR_SHARE: f64 = 0.35;
const GM_CORE: f64 = 0.3;
const GM_FILL0: f64 = 0.3;
const GM_FILL1: f64 = 0.9;
const GM_CAP: f64 = 35.0;
const GM_CAP_G: f64 = 0.3;
const GM_REACH2: f64 = 1.0 / 0.7;

pub(crate) const DELTA_HALF: f64 = 2.5;
pub(crate) const DELTA_REACH: f64 = 3.0;
pub(crate) const DELTA_WIDTH_SHARE: f64 = 0.2;
pub(crate) const DELTA_ASPECT: f64 = 1.5;

/// `LandscapeModel.GreatMassif`: a large Beskid massif, its center and target summit (m a.s.l.).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GreatMassif {
    pub x: f64,
    pub z: f64,
    pub target_summit: f64,
}

/// `LandscapeModel.Cell`: a macroregion cell; (cos, sin) is the direction across the mountain range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub cx: i64,
    pub cz: i64,
    pub kind: LandscapeType,
    pub center_x: f64,
    pub center_z: f64,
    pub cos: f64,
    pub sin: f64,
}

/// `LandscapeModel.Blend`: the cells influencing a point (`count` of them) and their weights (sum = 1).
#[derive(Clone, Debug)]
pub struct Blend {
    pub cells: Vec<Arc<Cell>>,
    pub weights: Vec<f64>,
    pub count: usize,
    pub type_weights: [f64; 9],
}

impl Blend {
    pub fn dominant(&self) -> LandscapeType {
        let mut best = 0;
        for i in 1..self.type_weights.len() {
            if self.type_weights[i] > self.type_weights[best] {
                best = i;
            }
        }
        LandscapeType::of(best)
    }

    pub fn weight(&self, t: LandscapeType) -> f64 {
        self.type_weights[t.ordinal()]
    }
}

/// `LandscapeModel.Tatra`: a Tatra massif (middle of the main ridge, anchor, direction across the range towards Podhale).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tatra {
    pub x: f64,
    pub z: f64,
    pub anchor_x: f64,
    pub anchor_z: f64,
    pub cos: f64,
    pub sin: f64,
    pub half_length: f64,
    pub target_summit: f64,
    pub reach: f64,
}

/// `LandscapeModel.TatraTarn`: a tarn of a Tatra massif.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TatraTarn {
    pub x: f64,
    pub z: f64,
    pub level: i32,
    pub outlet: bool,
    pub moraine: bool,
    pub morskie: bool,
    pub across: f64,
    pub along: f64,
    pub id: i64,
    pub joined: bool,
}

/// `LandscapeModel.Description`: the column sample and the landforms recognised at a point (in enum order).
#[derive(Clone, Debug)]
pub struct Description {
    pub sample: ColumnSample,
    pub forms: Vec<Landform>,
}

/// Relief components recorded while computing the height in `sample` (`ReliefParts`).
pub(crate) struct ReliefParts {
    convexity: f64,
    dune_height: f64,
    moraine_ridge_height: f64,
    massif: f64,
    foothills_weight: f64,
    foothills_profile: f64,
    beskids_weight: f64,
    beskids_profile: f64,
    tatra: Option<Column>,
}

impl ReliefParts {
    fn new() -> Self {
        ReliefParts {
            convexity: 0.0,
            dune_height: 0.0,
            moraine_ridge_height: 0.0,
            massif: 0.0,
            foothills_weight: -1.0,
            foothills_profile: f64::NAN,
            beskids_weight: -1.0,
            beskids_profile: f64::NAN,
            tatra: None,
        }
    }

    fn flysch(&mut self, t: LandscapeType, w: f64, profile: f64) {
        if t == LandscapeType::FOOTHILLS {
            if w > self.foothills_weight {
                self.foothills_weight = w;
                self.foothills_profile = profile;
            }
        } else if w > self.beskids_weight {
            self.beskids_weight = w;
            self.beskids_profile = profile;
        }
    }
}

/// Accepted great massif candidate: {x, z, cos, sin, target summit}.
type GmCell = Option<[f64; 5]>;

pub struct LandscapeModel {
    seed: i64,
    scale: LandscapeScale,
    region_scale: f64,
    region_size: f64,
    tau: f64,
    zs: f64,
    meso: f64,
    local: f64,
    mspace: f64,
    #[allow(dead_code)]
    chan: f64,
    tunnel_bank: f64,
    tunnel_sill: f64,
    tunnel_cell: f64,
    zone_mountain: Noise,
    zone_mountain_mask: Noise,
    zone_glacial: Noise,
    warp: Noise,
    region_warp: Noise,
    region_jitter: Noise,
    lowland_base: Noise,
    relief: Noise,
    dunes: Noise,
    moraine: Noise,
    tunnel: Noise,
    kettle: Noise,
    mountain: Noise,
    zone_sea: Noise,
    coast: Noise,
    lagoon_shore: Noise,
    coast_dunes: Noise,
    lagoon_shore_octaves: i32,
    habitat_sandiness: Noise,
    rivers: RiverNetwork,
    tatra: Option<TatraField>,
    tatra_waters: Option<TatraWaters>,
    coarse: CoarseTerrainField,
    peaks: PeakField,
    regional: RegionalField,
    channel_relief: ChannelReliefField,
    cells: DirectCache<Cell>,
    lake_levels: ConcMap<i64, i32>,
    tunnel_lakes: ConcMap<i64, Arc<TunnelLake>>,
    tunnel_gap_grids: ConcMap<i64, Arc<TunnelGaps>>,
    kettle_existence: ConcMap<i64, u8>,
    tunnel_blocks: DirectCache<TunnelBlock>,
    great_massif: Noise,
    great_massif_spacing: f64,
    great_massif_ra: f64,
    great_massif_rc: f64,
    great_massif_reach: f64,
    great_massif_rings: i32,
    great_massif_cells: ConcMap<i64, GmCell>,
    great_massif_eligible_cache: ConcMap<i64, bool>,
}

impl LandscapeModel {
    /// A model with the horizontal `scale`, the region size slider `region_scale` (0.01, 4] and, with `tatra`, the
    /// Tatra complexes (step TT1; without them the model is the one from before TT1).
    pub fn new(seed: i64, scale: LandscapeScale, region_scale: f64, tatra: bool) -> Self {
        assert!(region_scale > 0.01 && region_scale <= 4.0, "regionScale out of range (0.01, 4]: {region_scale}");
        let region_size = scale.region_size * region_scale;
        let tau = jmath::min(BLEND_WIDTH, 0.2 * region_size) / 2.2;
        let zs = region_size / BASE_REGION_SIZE;
        let meso = scale.meso;
        let local = scale.local;
        let mspace = scale.mountain_spacing;
        let root = Noise::new(seed);
        let mut octaves = 1;
        let mut wave = coast::LAGOON_SHORE_WAVE * meso / 2.03;
        while wave >= coast::LAGOON_SHORE_MIN_WAVE * local {
            octaves += 1;
            wave /= 2.03;
        }
        let great_massif_spacing = if scale.is_realistic() { 60_000.0 } else { 4_000.0 };
        let great_massif_ra = 8_000.0 * mspace;
        let tatra_field = if tatra { Some(TatraField::new(&root, scale, zs)) } else { None };
        let base = RiverNetwork::new(root.derive("rivers"), scale, None, true);
        let rivers = if tatra { RiverNetwork::new(root.derive("rivers"), scale, Some(Box::new(base)), false) } else { base };
        LandscapeModel {
            seed,
            scale,
            region_scale,
            region_size,
            tau,
            zs,
            meso,
            local,
            mspace,
            chan: scale.channel,
            tunnel_bank: jmath::max(70.0, 140.0 * local),
            tunnel_sill: 250.0 * local,
            tunnel_cell: 4_500.0 * local,
            zone_mountain: root.derive("zone.mountain"),
            zone_mountain_mask: root.derive("zone.mountain.mask"),
            zone_glacial: root.derive("zone.glacial"),
            warp: root.derive("warp"),
            region_warp: root.derive("region.warp"),
            region_jitter: root.derive("region.jitter"),
            lowland_base: root.derive("lowland.base"),
            relief: root.derive("relief"),
            dunes: root.derive("dunes"),
            moraine: root.derive("moraine"),
            tunnel: root.derive("tunnel"),
            kettle: root.derive("kettle"),
            mountain: root.derive("mountain"),
            zone_sea: root.derive("zone.sea"),
            coast: root.derive("coast"),
            lagoon_shore: root.derive("coast.lagoon.shore"),
            coast_dunes: root.derive("coast.dunes"),
            lagoon_shore_octaves: octaves,
            habitat_sandiness: root.derive("habitat.piask"),
            rivers,
            tatra: tatra_field,
            tatra_waters: if tatra { Some(TatraWaters::new()) } else { None },
            coarse: CoarseTerrainField::new(32.0 * local),
            peaks: PeakField::new(3_000.0 * mspace, 62.5 * mspace, 4),
            regional: RegionalField::new(root.derive("habitat.prowincje"), zs),
            channel_relief: ChannelReliefField::new(64.0 * local),
            cells: DirectCache::new(16_384),
            lake_levels: ConcMap::new(),
            tunnel_lakes: ConcMap::new(),
            tunnel_gap_grids: ConcMap::new(),
            kettle_existence: ConcMap::new(),
            tunnel_blocks: DirectCache::new(256),
            great_massif: root.derive("mountain.great"),
            great_massif_spacing,
            great_massif_ra,
            great_massif_rc: 4_000.0 * mspace,
            great_massif_reach: GM_REACH2.sqrt() * great_massif_ra,
            great_massif_rings: jmath::ceil_int(GM_SEPARATION * great_massif_ra / great_massif_spacing),
            great_massif_cells: ConcMap::new(),
            great_massif_eligible_cache: ConcMap::new(),
        }
    }

    pub fn region_scale(&self) -> f64 {
        self.region_scale
    }

    /// World seed of the model.
    pub fn seed(&self) -> i64 {
        self.seed
    }

    pub fn scale(&self) -> LandscapeScale {
        self.scale
    }

    /// Mean macroregion size in meters.
    pub fn region_size(&self) -> f64 {
        self.region_size
    }

    pub(crate) fn tatra_field(&self) -> Option<&TatraField> {
        self.tatra.as_ref()
    }

    /// Steepness of the ground relative to the soft water level of the nearby channels (m per m), smoothed on a 64 m·k
    /// grid; 0 far from any watercourse.
    pub fn channel_relief_gradient(&self, x: f64, z: f64) -> f64 {
        self.channel_relief.gradient(self, x, z)
    }

    // ------------------------------------------------------------------ L0: zones

    pub(crate) fn mountain_raw(&self, x: f64, z: f64) -> f64 {
        let s = self.zs;
        let wx = x + 60_000.0 * s * self.warp.at(x, z, 250_000.0 * s);
        let wz = z + 60_000.0 * s * self.warp.at(x + 7_777.0, z - 3_333.0, 250_000.0 * s);
        self.zone_mountain.at(wx, wz, 1_100_000.0 * s)
    }

    /// Mountain range field in [0, 1]: 1 on the range axis.
    pub fn mountain_field(&self, x: f64, z: f64) -> f64 {
        let mut ridge = 1.0 - self.mountain_raw(x, z).abs();
        ridge = ridge * ridge * ridge;
        let mask = smoothstep(-0.25, 0.25, self.zone_mountain_mask.at(x, z, 900_000.0 * self.zs));
        let inland = smoothstep(0.10, 0.32, self.sea_field(x, z));
        ridge * mask * inland
    }

    pub(crate) fn mountain_linear(&self, x: f64, z: f64) -> f64 {
        let ridge = 1.0 - self.mountain_raw(x, z).abs();
        let mask = smoothstep(-0.25, 0.25, self.zone_mountain_mask.at(x, z, 900_000.0 * self.zs));
        let inland = smoothstep(0.10, 0.32, self.sea_field(x, z));
        ridge * mask * inland
    }

    /// Land-sea field: negative values are sea.
    pub fn sea_field(&self, x: f64, z: f64) -> f64 {
        self.zone_sea.fbm(x, z, 900_000.0 * self.zs, 3, 0.45) - SEA_THRESHOLD
            + 0.006 * self.zone_sea.at(x + 7_777.0, z - 3_333.0, 45_000.0 * self.zs)
            + 0.0015 * self.zone_sea.at(x - 1_234.0, z + 5_678.0, 9_000.0 * self.zs)
    }

    /// Approximate distance from the shoreline in meters: positive on land, negative at sea.
    pub fn coast_distance(&self, x: f64, z: f64) -> f64 {
        let c = self.sea_field(x, z);
        let e = jmath::max(20.0, 400.0 * self.zs);
        let gx = (self.sea_field(x + e, z) - self.sea_field(x - e, z)) / (2.0 * e);
        let gz = (self.sea_field(x, z + e) - self.sea_field(x, z - e)) / (2.0 * e);
        let g = (gx * gx + gz * gz).sqrt();
        c / jmath::max(g, 1e-12)
    }

    /// Direction away from the sea (radians, x = cos, z = sin); NaN where the field is flat.
    pub fn lee_azimuth(&self, x: f64, z: f64) -> f64 {
        let e = jmath::max(20.0, 400.0 * self.zs);
        let gx = self.sea_field(x + e, z) - self.sea_field(x - e, z);
        let gz = self.sea_field(x, z + e) - self.sea_field(x, z - e);
        if gx.abs() < 1e-15 && gz.abs() < 1e-15 {
            return f64::NAN;
        }
        jmath::atan2(gz, gx)
    }

    /// Glaciation field: positive values are the young-glacial zone.
    pub fn glacial_field(&self, x: f64, z: f64) -> f64 {
        let near_sea = 1.0 - smoothstep(0.0, 0.35, self.sea_field(x, z));
        self.zone_glacial.fbm(x, z, 500_000.0 * self.zs, 2, 0.5) - 1.4 * self.mountain_field(x, z) + 0.05 + 0.8 * near_sea
    }

    /// Regional lowland base level in meters a.s.l.
    pub fn lowland_baseline(&self, x: f64, z: f64) -> f64 {
        130.0 + 55.0 * self.lowland_base.fbm(x, z, 140_000.0 * self.meso, 2, 0.5)
    }

    // ------------------------------------------------------------------ L1: macroregions

    /// Landscape type of a macroregion cell (after the adjacency rules).
    pub fn region_type(&self, cx: i64, cz: i64) -> LandscapeType {
        self.cell(cx, cz).kind
    }

    pub fn cell(&self, cx: i64, cz: i64) -> Arc<Cell> {
        self.cells.get(cx, cz, || self.build_cell(cx, cz))
    }

    fn build_cell(&self, cx: i64, cz: i64) -> Cell {
        let mut kind = self.raw_region_type(cx, cz);
        if kind == LandscapeType::BESKIDS {
            'outer: for dx in -1..=1i64 {
                for dz in -1..=1i64 {
                    if (dx != 0 || dz != 0) && self.raw_region_type(cx + dx, cz + dz).is_lowland() {
                        kind = LandscapeType::FOOTHILLS;
                        break 'outer;
                    }
                }
            }
        }
        let px = self.region_center_x(cx, cz);
        let pz = self.region_center_z(cx, cz);
        let e = jmath::max(50.0, 2_000.0 * self.zs);
        let gx = self.mountain_raw(px + e, pz) - self.mountain_raw(px - e, pz);
        let gz = self.mountain_raw(px, pz + e) - self.mountain_raw(px, pz - e);
        let len = (gx * gx + gz * gz).sqrt();
        let cos = if len > 1e-12 { gx / len } else { 1.0 };
        let sin = if len > 1e-12 { gz / len } else { 0.0 };
        Cell { cx, cz, kind, center_x: px, center_z: pz, cos, sin }
    }

    fn raw_region_type(&self, cx: i64, cz: i64) -> LandscapeType {
        let px = self.region_center_x(cx, cz);
        let pz = self.region_center_z(cx, cz);
        let m = self.mountain_field(px, pz);
        if m >= 0.80 {
            return LandscapeType::BESKIDS;
        }
        if m >= 0.55 {
            return LandscapeType::FOOTHILLS;
        }
        if self.glacial_field(px, pz) > 0.0 {
            return if self.region_jitter.unit(cx, cz, 3) < 0.35 { LandscapeType::OUTWASH_PLAIN } else { LandscapeType::MORAINE_PLATEAU };
        }
        if self.region_jitter.unit(cx, cz, 4) < 0.12 { LandscapeType::OUTWASH_PLAIN } else { LandscapeType::OLD_GLACIAL_PLAIN }
    }

    pub(crate) fn region_center_x(&self, cx: i64, cz: i64) -> f64 {
        (cx as f64 + 0.15 + 0.7 * self.region_jitter.unit(cx, cz, 1)) * self.region_size
    }

    pub(crate) fn region_center_z(&self, cx: i64, cz: i64) -> f64 {
        (cz as f64 + 0.15 + 0.7 * self.region_jitter.unit(cx, cz, 2)) * self.region_size
    }

    /// Cell weights at a point (softmax of the distances to the warped cell centers over a 5 × 5 window).
    pub fn blend(&self, x: f64, z: f64) -> Blend {
        let lx = self.warp_x(x, z);
        let lz = self.warp_z(x, z);
        let rs = self.region_size;
        let gx = jmath::floor_long(lx / rs);
        let gz = jmath::floor_long(lz / rs);
        let mut w = [0.0f64; 25];
        let mut offsets = [0u8; 25];
        offsets[..9].copy_from_slice(&OFFSETS_3X3);
        let mut min = f64::MAX;
        let mut i = 0usize;
        for dx in -1..=1i64 {
            for dz in -1..=1i64 {
                let ddx = lx - self.region_center_x(gx + dx, gz + dz);
                let ddz = lz - self.region_center_z(gx + dx, gz + dz);
                w[i] = (ddx * ddx + ddz * ddz).sqrt();
                min = jmath::min(min, w[i]);
                i += 1;
            }
        }
        let fx = lx / rs - gx as f64;
        let fz = lz / rs - gz as f64;
        let reach = BLEND_CUTOFF * self.tau * (1.0 + 1e-9);
        if rs * jmath::min(jmath::min(1.15 + fx, 2.15 - fx), jmath::min(1.15 + fz, 2.15 - fz)) - min <= reach {
            for dx in -2..=2i32 {
                let bx = ring_bound(dx, fx);
                for dz in -2..=2i32 {
                    if dx.abs() < 2 && dz.abs() < 2 {
                        continue;
                    }
                    let bz = ring_bound(dz, fz);
                    if rs * (bx * bx + bz * bz).sqrt() - min > reach {
                        continue;
                    }
                    let ddx = lx - self.region_center_x(gx + dx as i64, gz + dz as i64);
                    let ddz = lz - self.region_center_z(gx + dx as i64, gz + dz as i64);
                    w[i] = (ddx * ddx + ddz * ddz).sqrt();
                    offsets[i] = ((dx + 2) * 5 + dz + 2) as u8;
                    min = jmath::min(min, w[i]);
                    i += 1;
                }
            }
        }
        let read = i;
        let mut tw = [0.0f64; 9];
        let mut cells = Vec::with_capacity(read);
        let mut weights = Vec::with_capacity(read);
        let mut total = 0.0;
        for i in 0..read {
            let d = (w[i] - min) / self.tau;
            if d < BLEND_CUTOFF {
                let wi = (-d).exp(); // Java Math.exp
                let o = offsets[i] as i64;
                cells.push(self.cell(gx + o / 5 - 2, gz + o % 5 - 2));
                weights.push(wi);
                total += wi;
            }
        }
        let n = cells.len();
        for i in 0..n {
            weights[i] /= total;
            tw[cells[i].kind.ordinal()] += weights[i];
        }
        Blend { cells, weights, count: n, type_weights: tw }
    }

    fn warp_x(&self, x: f64, z: f64) -> f64 {
        x + 0.22 * self.region_size * self.region_warp.fbm(x, z, 0.7 * self.region_size, 2, 0.5)
    }

    fn warp_z(&self, x: f64, z: f64) -> f64 {
        z + 0.22 * self.region_size * self.region_warp.fbm(x + 12_345.0, z - 6_789.0, 0.7 * self.region_size, 2, 0.5)
    }

    /// Total blend weight of the cells of the second ring of the 5 × 5 window (tests).
    pub fn second_ring_weight(&self, x: f64, z: f64) -> f64 {
        let gx = jmath::floor_long(self.warp_x(x, z) / self.region_size);
        let gz = jmath::floor_long(self.warp_z(x, z) / self.region_size);
        let b = self.blend(x, z);
        let mut sum = 0.0;
        for i in 0..b.count {
            let c = &b.cells[i];
            if (c.cx - gx).abs() == 2 || (c.cz - gz).abs() == 2 {
                sum += b.weights[i];
            }
        }
        sum
    }

    /// Landscape type weights at a point (sum = 1).
    pub fn type_weights(&self, x: f64, z: f64) -> [f64; 9] {
        self.blend(x, z).type_weights
    }

    /// `typeWeights(x, z, base)`: with the Tatra complex unless `base`.
    pub(crate) fn type_weights_base(&self, x: f64, z: f64, base: bool) -> [f64; 9] {
        let w = self.type_weights(x, z);
        let c = match (&self.tatra, base) {
            (Some(t), false) => t.column(self, x, z),
            _ => None,
        };
        let Some(c) = c else { return w };
        let mut out = [0.0; 9];
        for i in 0..w.len() {
            out[i] = (1.0 - c.weight) * w[i];
        }
        out[LandscapeType::TATRA.ordinal()] += c.tatra;
        out[LandscapeType::PODHALE.ordinal()] += c.podhale;
        out[LandscapeType::BESKIDS.ordinal()] += c.beskids;
        out
    }

    // ------------------------------------------------------------------ L2: relief

    /// Ground height of a cell without waters (m a.s.l.).
    pub fn cell_elevation(&self, c: &Cell, x: f64, z: f64) -> f64 {
        let gm = if flysch(c.kind) { self.great_massif_at(x, z) } else { None };
        self.cell_elevation_parts(c, x, z, None, 0.0, gm)
    }

    fn great_massif_for(&self, b: &Blend, x: f64, z: f64) -> Option<[f64; 2]> {
        for i in 0..b.count {
            if flysch(b.cells[i].kind) {
                return self.great_massif_at(x, z);
            }
        }
        None
    }

    fn cell_elevation_parts(&self, c: &Cell, x: f64, z: f64, o: Option<&mut ReliefParts>, w: f64, gm: Option<[f64; 2]>) -> f64 {
        match c.kind {
            LandscapeType::OUTWASH_PLAIN => self.lowland_baseline(x, z) + self.outwash_plain_relief(x, z, o, w),
            LandscapeType::MORAINE_PLATEAU => self.lowland_baseline(x, z) + 22.0 + self.moraine_relief(x, z, o, w),
            LandscapeType::OLD_GLACIAL_PLAIN => self.plain_elevation(x, z, o, w),
            LandscapeType::FOOTHILLS => self.foothill_elevation(c, x, z, o, w, gm),
            LandscapeType::BESKIDS => self.mountain_elevation(c, x, z, o, w, gm),
            LandscapeType::COASTLAND | LandscapeType::SEA | LandscapeType::TATRA | LandscapeType::PODHALE => self.lowland_baseline(x, z),
        }
    }

    fn plain_elevation(&self, x: f64, z: f64, o: Option<&mut ReliefParts>, w: f64) -> f64 {
        let fine = 2.0 * self.relief.fbm(x, z, 500.0 * self.local, 2, 0.5);
        if let Some(o) = o {
            o.convexity += w * fine;
        }
        self.lowland_baseline(x, z) - 8.0 + 6.0 * self.relief.fbm(x, z, 3_000.0 * self.local, 3, 0.5) + fine
    }

    fn outwash_plain_relief(&self, x: f64, z: f64, o: Option<&mut ReliefParts>, w: f64) -> f64 {
        let tilt = 12.0 * self.relief.at(x, z, 25_000.0 * self.meso);
        let ripple = 1.5 * self.relief.fbm(x + 311.0, z - 97.0, 400.0 * self.local, 2, 0.5);
        let dune = self.dune_height(x, z);
        if let Some(o) = o {
            o.convexity += w * (ripple + dune);
            o.dune_height = dune;
        }
        tilt + ripple + dune
    }

    /// Dune height of the outwash plain relief (m, before the compression near the sea), 0 outside the dune fields.
    pub fn inland_dune_height(&self, x: f64, z: f64) -> f64 {
        self.dune_height(x, z)
    }

    /// Whether the point lies in an inland dune field.
    pub fn in_dune_field(&self, x: f64, z: f64) -> bool {
        self.dunes.at(x, z, 18_000.0 * self.meso) > 0.15
    }

    fn dune_height(&self, x: f64, z: f64) -> f64 {
        let field = smoothstep(0.15, 0.45, self.dunes.at(x, z, 18_000.0 * self.meso));
        if field <= 0.0 {
            return 0.0;
        }
        let d = self.dunes.ridged(x / 3.0, z, 700.0 * self.local, 2, 0.45);
        field * 22.0 * smoothstep(0.45, 0.95, d)
    }

    fn moraine_relief(&self, x: f64, z: f64, o: Option<&mut ReliefParts>, w: f64) -> f64 {
        let hills = 11.0 * self.relief.fbm(x, z, 1_100.0 * self.local, 4, 0.55);
        let ridge = self.moraine_ridge(x, z);
        if let Some(o) = o {
            o.convexity += w * (hills + ridge);
            o.moraine_ridge_height = ridge;
        }
        hills + ridge
    }

    fn moraine_ridge(&self, x: f64, z: f64) -> f64 {
        let belt = smoothstep(0.10, 0.40, self.moraine.at(x, z, 35_000.0 * self.meso));
        if belt <= 0.0 {
            return 0.0;
        }
        let wx = x + 1_500.0 * self.local * self.moraine.at(x, z, 6_000.0 * self.local);
        let r = self.moraine.ridged(wx, z / 2.5, 4_200.0 * self.local, 3, 0.5);
        belt * 95.0 * r.powf(1.6) // Java Math.pow
    }

    fn flysch_parts(&self, c: &Cell, x: f64, z: f64, spacing: f64) -> [f64; 4] {
        let u = across(c, x, z);
        let v = along(c, x, z);
        let m = &self.mountain;
        let wu = u + 0.35 * spacing * m.fbm(x - 999.0, z, 1.6 * spacing, 2, 0.5);
        let wv = v + 0.35 * spacing * m.fbm(x, z + 999.0, 1.6 * spacing, 2, 0.5);
        let main = valley_profile(m.sample(wu / spacing + 0.5, wv / (3.0 * spacing)), 0.55);
        let cross = valley_profile(m.sample(wu / (1.2 * spacing) - 7.3, wv / (0.45 * spacing)), 0.6);
        let g = 0.2 * spacing;
        let gx = x + 0.5 * g * m.at(x + 111.0, z - 222.0, 0.8 * g);
        let gz = z + 0.5 * g * m.at(x - 333.0, z + 444.0, 0.8 * g);
        let gully = valley_profile(m.sample(gx / g + 3.1, gz / (1.7 * g)), 0.5);
        let domes = 0.75 + 0.25 * m.at(x + 4_321.0, z, 1.8 * spacing);
        [main, cross, gully, domes]
    }

    fn flysch_spacing(&self, t: LandscapeType) -> f64 {
        (if t == LandscapeType::BESKIDS { 5_200.0 } else { 3_200.0 }) * self.mspace
    }

    fn foothill_elevation(&self, c: &Cell, x: f64, z: f64, o: Option<&mut ReliefParts>, w: f64, gm: Option<[f64; 2]>) -> f64 {
        let m = self.mountain_field(x, z);
        let mut floor = 270.0 + 90.0 * smoothstep(0.45, 0.85, m);
        let mut relief = 170.0 + 90.0 * smoothstep(0.5, 0.85, m);
        let rough = 12.0 * self.relief3(x, z, 700.0 * self.local);
        let mut p = self.flysch_parts(c, x, z, 3_200.0 * self.mspace);
        if let Some(gm) = gm {
            let lift = great_massif_lift(gm, floor + relief);
            floor += GM_FLOOR_SHARE * lift;
            relief += (1.0 - GM_FLOOR_SHARE) * lift;
            great_massif_fill(gm[0], &mut p);
        }
        if let Some(o) = o {
            o.convexity += w * flysch_convexity(relief, &p, rough);
            o.flysch(LandscapeType::FOOTHILLS, w, p[0]);
        }
        let h = floor + relief * flysch_relief(&p) + rough;
        match gm {
            None => h,
            Some(gm) => great_massif_ceiling(gm, h),
        }
    }

    fn mountain_elevation(&self, c: &Cell, x: f64, z: f64, o: Option<&mut ReliefParts>, w: f64, gm: Option<[f64; 2]>) -> f64 {
        let m = self.mountain_field(x, z);
        let axis = smoothstep(0.82, 1.0, m);
        let mut floor = 480.0 + 180.0 * axis;
        let mut relief = 520.0 + 380.0 * axis;
        let massif = smoothstep(0.35, 0.8, self.mountain.at(x - 55_555.0, z + 22_222.0, 30_000.0 * self.meso));
        relief += 350.0 * massif;
        let rough = 25.0 * self.relief3(x, z, 900.0 * self.local);
        let mut p = self.flysch_parts(c, x, z, 5_200.0 * self.mspace);
        if let Some(gm) = gm {
            let lift = great_massif_lift(gm, floor + relief);
            floor += GM_FLOOR_SHARE * lift;
            relief += (1.0 - GM_FLOOR_SHARE) * lift;
            great_massif_fill(gm[0], &mut p);
        }
        if let Some(o) = o {
            o.convexity += w * flysch_convexity(relief, &p, rough);
            o.flysch(LandscapeType::BESKIDS, w, p[0]);
            o.massif = match gm {
                None => massif,
                Some(gm) => jmath::max(massif, gm[0]),
            };
        }
        let h = floor + relief * flysch_relief(&p) + rough;
        match gm {
            None => saturate(h),
            Some(gm) => great_massif_ceiling(gm, h),
        }
    }

    // ------------------------------------------------------------------ large massifs (M2-8)

    /// Large massif at a point: {G, target summit}, or `None` outside the reach of every massif.
    pub(crate) fn great_massif_at(&self, x: f64, z: f64) -> Option<[f64; 2]> {
        let sp = self.great_massif_spacing;
        let gi = jmath::floor_long(x / sp);
        let gj = jmath::floor_long(z / sp);
        let margin = self.great_massif_reach - 0.2 * sp;
        let fx = x - gi as f64 * sp;
        let fz = z - gj as f64 * sp;
        let i0 = if fx < margin { gi - 1 } else { gi };
        let i1 = if sp - fx < margin { gi + 1 } else { gi };
        let j0 = if fz < margin { gj - 1 } else { gj };
        let j1 = if sp - fz < margin { gj + 1 } else { gj };
        let mut outline = f64::NAN;
        let mut best: Option<[f64; 2]> = None;
        for i in i0..=i1 {
            for j in j0..=j1 {
                let Some(c) = self.great_massif_cell(i, j) else { continue };
                let mut d2 = self.great_massif_d2(&c, x, z);
                if d2 >= GM_REACH2 {
                    continue;
                }
                if outline.is_nan() {
                    outline = 1.0 + 0.3 * self.great_massif.fbm(x, z, 0.6 * self.great_massif_ra, 2, 0.5);
                }
                d2 *= outline;
                if d2 >= 1.0 {
                    continue;
                }
                let t = 1.0 - d2;
                let g = t * t * t;
                if best.is_none_or(|b| g > b[0]) {
                    best = Some([g, c[4]]);
                }
            }
        }
        best
    }

    fn great_massif_d2(&self, c: &[f64; 5], x: f64, z: f64) -> f64 {
        let dx = x - c[0];
        let dz = z - c[1];
        let across = dx * c[2] + dz * c[3];
        let along = -dx * c[3] + dz * c[2];
        along * along / (self.great_massif_ra * self.great_massif_ra) + across * across / (self.great_massif_rc * self.great_massif_rc)
    }

    pub fn great_massif_ra(&self) -> f64 {
        self.great_massif_ra
    }

    pub(crate) fn great_massif_rc(&self) -> f64 {
        self.great_massif_rc
    }

    /// Strength G of the large massif at a point (0 outside the reach of every massif).
    pub fn great_massif_strength(&self, x: f64, z: f64) -> f64 {
        self.great_massif_at(x, z).map_or(0.0, |g| g[0])
    }

    pub(crate) fn great_massif_core(&self, x: f64, z: f64) -> bool {
        self.great_massif_strength(x, z) > GM_CORE
    }

    pub(crate) fn great_massif_near(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> bool {
        let reach = self.great_massif_reach;
        let sp = self.great_massif_spacing;
        let i0 = jmath::floor_long((min_x - reach) / sp);
        let i1 = jmath::floor_long((max_x + reach) / sp);
        let j0 = jmath::floor_long((min_z - reach) / sp);
        let j1 = jmath::floor_long((max_z + reach) / sp);
        for i in i0..=i1 {
            for j in j0..=j1 {
                if let Some(c) = self.great_massif_cell(i, j)
                    && c[0] > min_x - reach
                    && c[0] < max_x + reach
                    && c[1] > min_z - reach
                    && c[1] < max_z + reach
                {
                    return true;
                }
            }
        }
        false
    }

    /// Accepted candidate of the grid cell (i, j): {x, z, cos, sin, target summit}, after thinning.
    pub(crate) fn great_massif_cell(&self, i: i64, j: i64) -> GmCell {
        if self.great_massif.unit(i, j, 1) >= GM_P {
            return None;
        }
        let key = noise::key(i, j, 7);
        if let Some(c) = self.great_massif_cells.get(&key) {
            return c;
        }
        let mut r = None;
        if self.great_massif_eligible(i, j) {
            let px = self.great_massif_x(i, j);
            let pz = self.great_massif_z(i, j);
            let u = self.great_massif.unit(i, j, 1);
            let separation = GM_SEPARATION * self.great_massif_ra;
            let rings = self.great_massif_rings as i64;
            let mut ok = true;
            let mut di = -rings;
            while di <= rings && ok {
                let mut dj = -rings;
                while dj <= rings && ok {
                    if (di != 0 || dj != 0)
                        && self.great_massif.unit(i + di, j + dj, 1) < u
                        && self.great_massif_eligible(i + di, j + dj)
                    {
                        ok = jmath::hypot(self.great_massif_x(i + di, j + dj) - px, self.great_massif_z(i + di, j + dj) - pz) >= separation;
                    }
                    dj += 1;
                }
                di += 1;
            }
            if ok {
                let e = jmath::max(50.0, 2_000.0 * self.zs);
                let gx = self.mountain_raw(px + e, pz) - self.mountain_raw(px - e, pz);
                let gz = self.mountain_raw(px, pz + e) - self.mountain_raw(px, pz - e);
                let len = (gx * gx + gz * gz).sqrt();
                let cos = if len > 1e-12 { gx / len } else { 1.0 };
                let sin = if len > 1e-12 { gz / len } else { 0.0 };
                let target = GM_SUMMIT_LO + (GM_SUMMIT_HI - GM_SUMMIT_LO) * self.great_massif.unit(i, j, 4);
                r = Some([px, pz, cos, sin, target]);
            }
        }
        self.great_massif_cells.put_limited(key, r, 100_000);
        r
    }

    fn great_massif_x(&self, i: i64, j: i64) -> f64 {
        (i as f64 + 0.2 + 0.6 * self.great_massif.unit(i, j, 2)) * self.great_massif_spacing
    }

    fn great_massif_z(&self, i: i64, j: i64) -> f64 {
        (j as f64 + 0.2 + 0.6 * self.great_massif.unit(i, j, 3)) * self.great_massif_spacing
    }

    fn great_massif_eligible(&self, i: i64, j: i64) -> bool {
        if self.great_massif.unit(i, j, 1) >= GM_P {
            return false;
        }
        let key = noise::key(i, j, 8);
        if let Some(c) = self.great_massif_eligible_cache.get(&key) {
            return c;
        }
        let px = self.great_massif_x(i, j);
        let pz = self.great_massif_z(i, j);
        let ok = self.mountain_field(px, pz) >= GM_MIN_FIELD && self.blend(px, pz).weight(LandscapeType::BESKIDS) >= GM_MIN_WEIGHT;
        self.great_massif_eligible_cache.put_limited(key, ok, 100_000);
        ok
    }

    /// Reach of a large massif from its center (m).
    pub fn great_massif_reach(&self) -> f64 {
        self.great_massif_reach
    }

    /// Large massifs with the center in the box, in the order of grid cells (i, then j).
    pub fn great_massifs(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<GreatMassif> {
        let sp = self.great_massif_spacing;
        let mut out = Vec::new();
        for i in jmath::floor_long(min_x / sp)..=jmath::floor_long(max_x / sp) {
            for j in jmath::floor_long(min_z / sp)..=jmath::floor_long(max_z / sp) {
                if let Some(c) = self.great_massif_cell(i, j)
                    && c[0] >= min_x
                    && c[0] <= max_x
                    && c[1] >= min_z
                    && c[1] <= max_z
                {
                    out.push(GreatMassif { x: c[0], z: c[1], target_summit: c[4] });
                }
            }
        }
        out
    }

    /// Large massif whose center is nearest to the point, or `None` within 200 grid cells.
    pub fn nearest_great_massif(&self, x: f64, z: f64) -> Option<GreatMassif> {
        let sp = self.great_massif_spacing;
        let gi = jmath::floor_long(x / sp);
        let gj = jmath::floor_long(z / sp);
        let mut best: GmCell = None;
        let mut best_d = f64::MAX;
        for ring in 0..=200i64 {
            for i in gi - ring..=gi + ring {
                for j in gj - ring..=gj + ring {
                    if (i - gi).abs().max((j - gj).abs()) != ring {
                        continue;
                    }
                    if let Some(c) = self.great_massif_cell(i, j) {
                        let d = jmath::hypot(c[0] - x, c[1] - z);
                        if d < best_d {
                            best_d = d;
                            best = Some(c);
                        }
                    }
                }
            }
            if best.is_some() && ring as f64 * sp >= best_d {
                break;
            }
        }
        best.map(|c| GreatMassif { x: c[0], z: c[1], target_summit: c[4] })
    }

    fn relief3(&self, x: f64, z: f64, wavelength: f64) -> f64 {
        self.relief.fbm(x, z, wavelength, 3, 0.5)
    }

    // ------------------------------------------------------------------ sampling

    /// Height of the blended cells (without the Tatras).
    fn elevation(&self, b: &Blend, x: f64, z: f64) -> f64 {
        let gm = self.great_massif_for(b, x, z);
        let mut h = 0.0;
        for i in 0..b.count {
            h += b.weights[i] * self.cell_elevation_parts(&b.cells[i], x, z, None, 0.0, gm);
        }
        h
    }

    fn elevation_parts(&self, b: &Blend, x: f64, z: f64, o: &mut ReliefParts) -> f64 {
        let gm = self.great_massif_for(b, x, z);
        let mut h = 0.0;
        for i in 0..b.count {
            h += b.weights[i] * self.cell_elevation_parts(&b.cells[i], x, z, Some(&mut *o), b.weights[i], gm);
        }
        h
    }

    /// The Tatra complex over the terrain `h` after `shapeCoast` (`tatraOver`).
    fn tatra_over(&self, h: f64, x: f64, z: f64, o: Option<&mut ReliefParts>) -> f64 {
        let Some(t) = &self.tatra else { return h };
        let c = t.column(self, x, z);
        let Some(o) = o else {
            return match c {
                None => h,
                Some(c) => c.over(h),
            };
        };
        o.tatra = c;
        let Some(c) = &o.tatra else { return h };
        o.convexity *= 1.0 - c.weight;
        o.massif = jmath::max(o.massif, c.tatra);
        c.over(h)
    }

    /// Regional fields O and P at a point, without a full sample.
    pub fn region(&self, x: f64, z: f64) -> Region {
        self.regional.sample(self, x, z)
    }

    /// Ground height after blending the cells and shaping the coast, still without rivers and lakes.
    pub fn land_elevation(&self, x: f64, z: f64) -> f64 {
        self.tatra_over(self.land_elevation_base(x, z), x, z, None)
    }

    /// `landElevation` without the Tatras.
    pub(crate) fn land_elevation_base(&self, x: f64, z: f64) -> f64 {
        let b = self.blend(x, z);
        self.shape_coast(self.elevation(&b, x, z), self.coast_distance(x, z), x, z, self.cliff_shore(x, z, &b))
    }

    /// The river network at a point as `sample` queries it (for the brooks of the tarns).
    pub(crate) fn river_probe(&self, x: f64, z: f64) -> RiverHit {
        let b = self.blend(x, z);
        let mut parts = ReliefParts::new();
        let raw = self.elevation_parts(&b, x, z, &mut parts);
        let coast_d = self.coast_distance(x, z);
        let cliff = if coast_d < 25_000.0 * self.meso { self.cliff_shore(x, z, &b) } else { 0.0 };
        let mut surface = self.tatra_over(self.shape_coast(raw, coast_d, x, z, cliff), x, z, Some(&mut parts));
        if coast_d >= 0.0 && surface < coast::DELTA_TOP && coast_d < self.lagoon_band() + 2.0 * self.delta_extent_max() {
            surface = self.lagoon_delta(x, z, surface);
        }
        let tc = parts.tatra.as_ref();
        let keep = tc.map_or(1.0, |c| 1.0 - c.weight);
        let lowland = keep
            * (b.weight(LandscapeType::OUTWASH_PLAIN) + b.weight(LandscapeType::MORAINE_PLATEAU) + b.weight(LandscapeType::OLD_GLACIAL_PLAIN));
        let foothills = keep * b.weight(LandscapeType::FOOTHILLS) + tc.map_or(0.0, |c| c.podhale);
        let mountains = keep * b.weight(LandscapeType::BESKIDS) + tc.map_or(0.0, |c| c.tatra + c.beskids);
        self.rivers.query(self, x, z, surface, lowland + keep * b.weight(LandscapeType::COASTLAND), foothills, mountains)
    }

    /// Full column sample: relief, waters, substrate.
    pub fn sample(&self, x: f64, z: f64) -> ColumnSample {
        let b = self.blend(x, z);
        let mut parts = ReliefParts::new();
        let mut raw = self.elevation_parts(&b, x, z, &mut parts);
        let coast_d = self.coast_distance(x, z);
        let cliff = if coast_d < 25_000.0 * self.meso { self.cliff_shore(x, z, &b) } else { 0.0 };
        let mut surface = self.shape_coast(raw, coast_d, x, z, cliff);
        if self.tatra.is_some() {
            let shaped = self.tatra_over(surface, x, z, Some(&mut parts));
            if let Some(t) = &parts.tatra {
                raw = t.over(raw);
            }
            surface = shaped;
        }
        let mut raw_surface = surface;
        let sand_beach =
            if coast_d >= 0.0 && coast_d < 25_000.0 * self.meso { self.sand_beach(x, z, coast_d, cliff) } else { f64::NAN };
        let tc = parts.tatra.clone();
        let tc = tc.as_ref();
        let keep = tc.map_or(1.0, |c| 1.0 - c.weight);
        let mut dominant = match tc {
            None => b.dominant(),
            Some(c) => tatra_dominant(&b, c),
        };
        let lowland = keep
            * (b.weight(LandscapeType::OUTWASH_PLAIN) + b.weight(LandscapeType::MORAINE_PLATEAU) + b.weight(LandscapeType::OLD_GLACIAL_PLAIN));
        let young = keep * (b.weight(LandscapeType::OUTWASH_PLAIN) + b.weight(LandscapeType::MORAINE_PLATEAU));
        let foothills = keep * b.weight(LandscapeType::FOOTHILLS) + tc.map_or(0.0, |c| c.podhale);
        let mountains = keep * b.weight(LandscapeType::BESKIDS) + tc.map_or(0.0, |c| c.tatra + c.beskids);

        let mut substrate = dominant.default_substrate();
        let mut water = NO_WATER;
        let mut kind = WaterKind::NONE;

        if coast_d >= 0.0 && surface < coast::DELTA_TOP && coast_d < self.lagoon_band() + 2.0 * self.delta_extent_max() {
            surface = self.lagoon_delta(x, z, surface);
            raw_surface = surface;
        }
        if coast_d < 0.0 || surface < 0.0 {
            let t = if coast_d < 0.0 { LandscapeType::SEA } else { LandscapeType::COASTLAND };
            let sub = if coast_d < 0.0 && -coast_d > 3_000.0 * self.meso { Substrate::LAKE_MUD } else { Substrate::SAND };
            let terrain = self.terrain(&b, &parts, t, raw, raw_surface, coast_d, cliff, 0, f64::NAN, f64::NAN, 0.0, sand_beach, x, z);
            return ColumnSample {
                surface,
                water_level: 0,
                water_kind: WaterKind::SEA,
                kind: t,
                substrate: if coast_d < 0.0 { sub } else { Substrate::LAKE_MUD },
                cover_depth: 30.0,
                terrain,
                waters: Waters::NONE,
                region: self.regional.sample(self, x, z),
            };
        }
        let mut bare = f64::NAN;
        if coast_d < sand_beach + 400.0 * self.local {
            dominant = LandscapeType::COASTLAND;
            bare = sand_beach + 220.0 * self.local * (0.6 + 0.4 * self.coast.at(x, z, 400.0 * self.local));
            substrate = if surface > 8.0 && cliff >= 0.5 {
                Substrate::GLACIAL_TILL
            } else if coast_d < bare {
                Substrate::BEACH_SAND
            } else {
                Substrate::SAND
            };
        }

        let r = self.rivers.query(self, x, z, surface, lowland + keep * b.weight(LandscapeType::COASTLAND), foothills, mountains);
        surface = r.terrain;
        let in_sink_lake = r.lake_level != NO_WATER && r.lake_shore < 0.0;
        let mut standing_shore = f64::INFINITY;
        let mut standing_level = NO_WATER;
        let mut standing_kind = StandingWaterKind::NONE;
        let mut standing_ombrotrophic = false;
        let mut standing_id: i64 = 0;
        let mut standing_radius = f64::NAN;
        if r.ring_level != NO_WATER && r.ring_shore < standing_shore {
            standing_shore = r.ring_shore;
            standing_level = r.ring_level;
            standing_kind = StandingWaterKind::SINK_LAKE;
            standing_id = r.ring_id;
            standing_radius = r.ring_radius;
        }
        if r.order > 0 && !in_sink_lake && !r.in_channel() && r.oxbow_shore < standing_shore {
            standing_shore = r.oxbow_shore;
            standing_level = r.oxbow_mirror;
            standing_kind = StandingWaterKind::OXBOW_LAKE;
            standing_ombrotrophic = false;
            standing_id = r.oxbow_id;
            standing_radius = r.oxbow_width;
        }
        if r.order > 0 && !in_sink_lake {
            if r.in_floor {
                substrate = if lowland > 0.5 { Substrate::ALLUVIUM } else { Substrate::RIVERBED };
            }
            if !r.in_channel() && surface < r.bank_level {
                surface = r.bank_level;
            }
            if r.in_channel() {
                surface = jmath::min(surface, r.channel_bottom);
                if surface < r.water_level as f64 {
                    water = r.water_level;
                    kind = WaterKind::RIVER;
                    substrate = Substrate::RIVERBED;
                }
            } else if r.oxbow_level != NO_WATER {
                surface = jmath::min(surface, r.oxbow_level as f64 - 0.3 - r.oxbow_depth);
                water = r.oxbow_level;
                kind = WaterKind::OXBOW;
                substrate = Substrate::LAKE_MUD;
            }
        }
        if kind == WaterKind::NONE && r.lake_level != NO_WATER && r.lake_shore < KETTLE_BANK {
            surface = waters::apply_lake(surface, &waters::sink_lake_hit(&r));
            if r.lake_shore < 0.0 && surface < r.lake_level as f64 {
                water = r.lake_level;
                kind = WaterKind::LAKE;
                substrate = Substrate::LAKE_MUD;
            }
        }

        if young > 0.0 && kind == WaterKind::NONE {
            if let Some(lake) = self.tunnel_lake_at(x, z, young, &r) {
                if lake.shore_distance < standing_shore && lake.shore_distance <= jmath::max(self.tunnel_bank, 150.0 * self.local) {
                    standing_shore = lake.shore_distance;
                    standing_level = lake.level;
                    standing_kind = lake.kind;
                    standing_ombrotrophic = lake.ombrotrophic;
                    standing_id = lake.id;
                    standing_radius = lake.radius;
                }
                if lake.shore_distance <= lake.bank {
                    surface = waters::apply_lake(surface, &lake);
                }
                if lake.shore_distance < 0.0 && surface < lake.level as f64 {
                    water = lake.level;
                    kind = WaterKind::LAKE;
                    substrate = Substrate::LAKE_MUD;
                }
            }
        }

        if kind == WaterKind::NONE {
            if let Some(k) = self.kettle_at(x, z) {
                if k.shore_distance < standing_shore {
                    standing_shore = k.shore_distance;
                    standing_level = k.level;
                    standing_kind = k.kind;
                    standing_ombrotrophic = k.ombrotrophic;
                    standing_id = k.id;
                    standing_radius = k.radius;
                }
                let before = surface;
                surface = waters::apply_lake(surface, &k);
                if k.shore_distance < 0.0 && surface < k.level as f64 {
                    if k.peat {
                        surface = jmath::min(k.level as f64 - 0.5, before);
                        substrate = Substrate::PEAT;
                    } else {
                        water = k.level;
                        kind = WaterKind::KETTLE;
                        substrate = Substrate::LAKE_MUD;
                    }
                }
            }
        }

        let th = match (&self.tatra_waters, tc) {
            (Some(tw), Some(c)) => tw.hit(self, c),
            _ => None,
        };
        if let Some(th) = &th {
            if th.in_ring() && kind != WaterKind::NONE {
                water = NO_WATER;
                kind = WaterKind::NONE;
            }
            if kind == WaterKind::NONE {
                let depth = if th.brook_level == NO_WATER {
                    0.0
                } else {
                    tatra_waters::BROOK_DEPTH / self.tatra.as_ref().unwrap().blocks_per_meter(th.brook_level as f64)
                };
                surface = th.surface(surface, depth);
            }
            if th.in_basin() {
                let level = th.tarn.as_ref().unwrap().level;
                if surface < level as f64 {
                    water = level;
                    kind = WaterKind::TARN;
                    substrate = Substrate::RIVERBED;
                }
            } else if kind == WaterKind::NONE && !th.in_ring() && th.brook_channel && surface < th.brook_level as f64 {
                water = th.brook_level;
                kind = WaterKind::RIVER;
                substrate = Substrate::RIVERBED;
            }
            if let Some(tarn) = &th.tarn
                && th.belt_distance < standing_shore
            {
                standing_shore = th.belt_distance;
                standing_level = tarn.level;
                standing_kind = StandingWaterKind::TARN;
                standing_ombrotrophic = false;
                standing_id = tarn.id;
                standing_radius = (tarn.aq * tarn.bu).sqrt();
            }
        }

        let cover = match dominant.belt() {
            Belt::SEA | Belt::LOWLAND => 40.0 + 60.0 * (0.5 + 0.5 * self.relief.at(x, z, 20_000.0 * self.meso)),
            Belt::FOOTHILLS => 3.0 + 4.0 * (0.5 + 0.5 * self.relief.at(x, z, 800.0)),
            Belt::MOUNTAINS => 1.0 + 2.5 * (0.5 + 0.5 * self.relief.at(x, z, 600.0)),
        };

        let waters = if r.order == 0 && standing_kind == StandingWaterKind::NONE {
            Waters::NONE
        } else {
            Waters {
                stream_order: r.order,
                headwaters: r.source,
                channel_dist: r.channel_dist,
                channel_width: r.channel_width,
                channel_level: r.channel_level,
                in_floor: r.in_floor,
                u: r.floor_u,
                floor_half_width: r.floor_half,
                channel_gradient: r.slope,
                convex_bank: r.convex_bank,
                s: standing_shore,
                shore_level: standing_level,
                standing_water_kind: standing_kind,
                ombrotrophic_peat: standing_ombrotrophic,
                lake_id: standing_id,
                standing_water_radius: standing_radius,
                floor_channel_dist: r.floor_channel_dist,
                floor_channel_width: r.floor_channel_width,
                floor_channel_level: r.floor_channel_level,
                floor_channel_gradient: r.floor_channel_gradient,
                soft_channel_level: r.soft_channel_level,
                floor_fine: r.floor_fine,
            }
        };
        let mut landform_bits = self.forms(&r, &parts, dominant, surface, raw_surface, coast_d, sand_beach, water);
        if kind == WaterKind::TARN {
            landform_bits |= Landform::TARN.bit();
        }
        let summit = if mountains > 0.0 && surface >= altitudinal_belts::SUMMIT_FROM { self.peaks.sample(self, x, z) } else { 0.0 };
        let sandiness = self.sandiness(x, z);
        let terrain =
            self.terrain(&b, &parts, dominant, raw, raw_surface, coast_d, cliff, landform_bits, sandiness, bare, summit, sand_beach, x, z);
        ColumnSample {
            surface,
            water_level: water,
            water_kind: kind,
            kind: dominant,
            substrate,
            cover_depth: cover,
            terrain,
            waters,
            region: self.regional.sample(self, x, z),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn forms(
        &self,
        r: &RiverHit,
        parts: &ReliefParts,
        dominant: LandscapeType,
        surface: f64,
        raw_surface: f64,
        coast_d: f64,
        sand_beach: f64,
        water: i32,
    ) -> i32 {
        let mut bits = 0;
        if r.order > 0 && r.source && (r.in_channel() || r.in_floor) {
            bits |= Landform::HEADWATERS.bit();
        }
        let wet = water != NO_WATER && water > jmath::floor_int(surface);
        if dominant == LandscapeType::COASTLAND && coast_d >= 0.0 && !wet {
            let beach = self.beach_width();
            if surface > 8.0 && raw_surface > 8.0 && coast_d < beach + raw_surface / 2.5 + 20.0 * self.local {
                bits |= Landform::CLIFF.bit();
            } else if surface < 3.0 && coast_d < 1.3 * sand_beach {
                bits |= Landform::BEACH.bit();
            } else if surface >= 3.0 && coast_d >= 0.8 * sand_beach && coast_d < sand_beach + 220.0 * self.local {
                bits |= Landform::COASTAL_DUNES.bit();
            }
        }
        if dominant == LandscapeType::OUTWASH_PLAIN && parts.dune_height > INLAND_DUNES_HEIGHT {
            bits |= Landform::INLAND_DUNES.bit();
        }
        if dominant == LandscapeType::MORAINE_PLATEAU && parts.moraine_ridge_height > 25.0 {
            bits |= Landform::END_MORAINE.bit();
        }
        let tatra_profile = parts.tatra.as_ref().map_or(f64::NAN, |c| c.profile);
        if dominant == LandscapeType::FOOTHILLS
            || dominant == LandscapeType::BESKIDS
            || dominant == LandscapeType::TATRA && !tatra_profile.is_nan()
        {
            let p0 = if dominant == LandscapeType::FOOTHILLS {
                parts.foothills_profile
            } else if dominant == LandscapeType::BESKIDS {
                if foreland_rules(parts) { tatra_profile } else { parts.beskids_profile }
            } else {
                tatra_profile
            };
            if p0 > 0.9 {
                bits |= Landform::RIDGE.bit();
            }
            if p0 < 0.15 {
                bits |= Landform::MOUNTAIN_VALLEY.bit();
            }
        }
        if let Some(c) = &parts.tatra
            && c.weight > 0.5
        {
            bits |= c.landforms;
        }
        bits
    }

    #[allow(clippy::too_many_arguments)]
    fn terrain(
        &self,
        b: &Blend,
        parts: &ReliefParts,
        dominant: LandscapeType,
        _raw: f64,
        raw_surface: f64,
        coast_d: f64,
        cliff: f64,
        landform_bits: i32,
        sandiness: f64,
        bare: f64,
        summit: f64,
        sand_beach: f64,
        x: f64,
        z: f64,
    ) -> Terrain {
        let cliff_height = if (landform_bits & Landform::CLIFF.bit()) != 0 { raw_surface } else { 0.0 };
        let coast_band =
            1.0 - smoothstep(self.beach_width() + 400.0 * self.local, self.beach_width() + 2_220.0 * self.local, coast_d);
        let band = 25_000.0 * self.meso;
        let coast_scale = if coast_d >= band { 1.0 } else { 0.12 + 0.88 * smoothstep(0.0, band, coast_d) };
        let low = if coast_d >= 0.0 && coast_d < band { 1.0 - cliff } else { 0.0 };
        let g = self.coarse.sample(self, x, z);
        let mut ridge_profile = match dominant {
            LandscapeType::FOOTHILLS => parts.foothills_profile,
            LandscapeType::BESKIDS => parts.beskids_profile,
            _ => {
                if parts.beskids_weight > parts.foothills_weight { parts.beskids_profile } else { parts.foothills_profile }
            }
        };
        let w = |t: LandscapeType| b.weight(t);
        let Some(tc) = &parts.tatra else {
            return Terrain {
                raw_surface,
                coast_d,
                w_outwash_plain: w(LandscapeType::OUTWASH_PLAIN),
                w_moraine_plateau: w(LandscapeType::MORAINE_PLATEAU),
                w_old_glacial_plain: w(LandscapeType::OLD_GLACIAL_PLAIN),
                w_foothills: w(LandscapeType::FOOTHILLS),
                w_beskids: w(LandscapeType::BESKIDS),
                w_coastland: coast_band,
                landform_bits,
                convexity: parts.convexity * coast_scale,
                dune_height: parts.dune_height * coast_scale,
                ridge_profile,
                massif: parts.massif,
                summit,
                cliff_height,
                low_shore: low,
                bare_sand_width: bare,
                sandiness,
                s_bar: g.s_bar,
                slope: g.slope,
                aspect: g.aspect,
                beach_width: sand_beach,
                w_tatra: 0.0,
                w_podhale: 0.0,
                tatra_part: TatraPart::NONE,
                rock: None,
            };
        };
        let keep = 1.0 - tc.weight;
        if dominant.is_tatra() || ridge_profile.is_nan() || foreland_rules(parts) {
            let p = if tc.profile.is_nan() { ridge_profile } else { tc.profile };
            ridge_profile = if p.is_nan() { 0.5 } else { p };
        }
        let own = tc.weight > 0.5;
        Terrain {
            raw_surface,
            coast_d,
            w_outwash_plain: keep * w(LandscapeType::OUTWASH_PLAIN),
            w_moraine_plateau: keep * w(LandscapeType::MORAINE_PLATEAU),
            w_old_glacial_plain: keep * w(LandscapeType::OLD_GLACIAL_PLAIN),
            w_foothills: keep * w(LandscapeType::FOOTHILLS) + tc.podhale,
            w_beskids: keep * w(LandscapeType::BESKIDS) + tc.tatra + tc.beskids,
            w_coastland: coast_band,
            landform_bits,
            convexity: parts.convexity * coast_scale,
            dune_height: parts.dune_height * coast_scale,
            ridge_profile,
            massif: parts.massif,
            summit,
            cliff_height,
            low_shore: low,
            bare_sand_width: bare,
            sandiness,
            s_bar: g.s_bar,
            slope: g.slope,
            aspect: g.aspect,
            beach_width: sand_beach,
            w_tatra: tc.tatra,
            w_podhale: tc.podhale,
            tatra_part: if own { tc.part } else { TatraPart::NONE },
            rock: if own { tc.rock } else { None },
        }
    }

    fn sandiness(&self, x: f64, z: f64) -> f64 {
        noise_quantile(self.habitat_sandiness.at(x, z, 2_000.0 * self.local))
    }

    /// Quantile of a noise value (`LandscapeModel.noiseQuantile`).
    pub fn noise_quantile(v: f64) -> f64 {
        noise_quantile(v)
    }

    // ------------------------------------------------------------------ landform description

    /// Terrain description at a point: the column sample and the recognised landforms (costs extra samples).
    pub fn describe(&self, x: f64, z: f64) -> Description {
        let s = self.sample(x, z);
        let t = &s.terrain;
        let w = &s.waters;
        let mut f: u64 = 0;
        let mut add = |l: Landform| f |= 1u64 << l.ordinal();
        let kind = s.kind;
        let coast_d = t.coast_d;
        match s.water_kind {
            WaterKind::RIVER => {
                add(if w.stream_order == 1 { Landform::STREAM } else { Landform::RIVER });
                if coast_d < 3_000.0 * self.meso {
                    add(Landform::RIVER_MOUTH);
                }
            }
            WaterKind::LAKE => add(Landform::TUNNEL_VALLEY_LAKE),
            WaterKind::KETTLE => add(Landform::KETTLE_POND),
            WaterKind::OXBOW => add(Landform::OXBOW_LAKE),
            WaterKind::SEA => {
                if coast_d >= 0.0 {
                    add(Landform::LAGOON);
                }
            }
            _ => {}
        }
        for &l in Landform::FROM_SAMPLE {
            if t.has(l) {
                add(l);
            }
        }
        if s.substrate == Substrate::PEAT {
            add(Landform::KETTLE_BOG);
        }
        if s.substrate == Substrate::ALLUVIUM {
            add(Landform::VALLEY_FLOOR);
        }
        if w.stream_order > 0 && !s.has_water() && !w.in_floor && s.surface < t.raw_surface - 2.0 {
            add(Landform::VALLEY_SLOPE);
        }
        let young = t.w_outwash_plain + t.w_moraine_plateau;
        if young > 0.05
            && let Some(tc) = self.tunnel_channel(x, z, young)
            && tc[1] < tc[2]
        {
            add(Landform::TUNNEL_VALLEY);
        }
        if kind.is_tatra() {
            if let Some(c) = self.tatra.as_ref().and_then(|t| t.column(self, x, z)) {
                if c.pass {
                    add(Landform::MOUNTAIN_PASS);
                }
                if !c.profile.is_nan()
                    && c.profile > 0.75
                    && self.is_local_maximum(x, z, s.surface, 0.06 * tatra_field::VALLEY_SPACING * self.mspace)
                {
                    add(Landform::SUMMIT);
                }
                if s.kind == LandscapeType::TATRA {
                    add(if altitudinal_belts::is_upper_montane(s.surface) { Landform::UPPER_MONTANE } else { Landform::LOWER_MONTANE });
                }
            }
        } else if kind == LandscapeType::FOOTHILLS || kind == LandscapeType::BESKIDS {
            let b = self.blend(x, z);
            let mut cell: Option<&Arc<Cell>> = None;
            let mut best = -1.0;
            for i in 0..b.count {
                if b.cells[i].kind == kind && b.weights[i] > best {
                    best = b.weights[i];
                    cell = Some(&b.cells[i]);
                }
            }
            let spacing = self.flysch_spacing(kind);
            // Java throws a NullPointerException when no cell of the type is in the blend (the COASTLAND override never
            // gives a flysch type, so this does not happen).
            let cell = cell.expect("flysch cell in the blend");
            let mut p = self.flysch_parts(cell, x, z, spacing);
            if let Some(gm) = self.great_massif_at(x, z) {
                great_massif_fill(gm[0], &mut p);
            }
            if p[0] > 0.8 && p[1] < 0.3 {
                add(Landform::MOUNTAIN_PASS);
            }
            if p[0] > 0.75 && self.is_local_maximum(x, z, s.surface, 0.06 * spacing) {
                add(Landform::SUMMIT);
            }
            if kind == LandscapeType::BESKIDS {
                add(if altitudinal_belts::is_upper_montane(s.surface) { Landform::UPPER_MONTANE } else { Landform::LOWER_MONTANE });
            }
        }
        let forms = Landform::ALL.iter().copied().filter(|l| f & (1u64 << l.ordinal()) != 0).collect();
        Description { sample: s, forms }
    }

    // ------------------------------------------------------------------ Tatras (step TT1)

    /// Whether the model has the Tatras.
    pub fn has_tatra(&self) -> bool {
        self.tatra.is_some()
    }

    /// Tatra massifs with the middle of the main ridge in the box (empty without the Tatras).
    pub fn tatras(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Tatra> {
        let Some(t) = &self.tatra else { return Vec::new() };
        t.massifs(self, min_x, min_z, max_x, max_z)
            .iter()
            .map(|m| Tatra {
                x: m.x,
                z: m.z,
                anchor_x: m.anchor_x,
                anchor_z: m.anchor_z,
                cos: m.cos,
                sin: m.sin,
                half_length: m.half_length,
                target_summit: m.summit,
                reach: m.reach,
            })
            .collect()
    }

    /// Largest distance from the middle of the main ridge at which a Tatra complex changes the terrain (m).
    pub fn tatra_reach(&self) -> f64 {
        self.tatra.as_ref().map_or(0.0, |t| t.max_reach())
    }

    /// Grid spacing of the Tatra candidates (m); 0 without the Tatras.
    pub fn tatra_spacing(&self) -> f64 {
        self.tatra.as_ref().map_or(0.0, |t| t.spacing())
    }

    /// Whether the reach of any Tatra complex can intersect the box.
    pub fn tatra_near(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> bool {
        self.tatra.as_ref().is_some_and(|t| t.near(self, min_x, min_z, max_x, max_z))
    }

    fn tatra_column(&self, x: f64, z: f64) -> Option<Column> {
        self.tatra.as_ref().and_then(|t| t.column(self, x, z))
    }

    /// Part of the Tatra complex at a point where the complex outweighs the old terrain.
    pub fn tatra_part(&self, x: f64, z: f64) -> TatraPart {
        match self.tatra_column(x, z) {
            Some(c) if c.weight > 0.5 => c.part,
            _ => TatraPart::NONE,
        }
    }

    pub(crate) fn tatra_massif_share(&self, x: f64, z: f64) -> f64 {
        self.tatra_column(x, z).map_or(0.0, |c| c.massif_share)
    }

    /// Whether a point lies in the Tatra National Park (the massif proper).
    pub fn tatra_park(&self, x: f64, z: f64) -> bool {
        self.tatra_massif_share(x, z) > 0.5
    }

    pub(crate) fn tatra_weight(&self, x: f64, z: f64) -> f64 {
        self.tatra_column(x, z).map_or(0.0, |c| c.weight)
    }

    /// The tarns of the Tatra massifs with the middle of the main ridge in the box.
    pub fn tatra_tarns(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<TatraTarn> {
        let (Some(t), Some(tw)) = (&self.tatra, &self.tatra_waters) else { return Vec::new() };
        let mut out = Vec::new();
        for m in t.massifs(self, min_x, min_z, max_x, max_z) {
            for tarn in tw.tarns(self, &m) {
                out.push(TatraTarn {
                    x: tarn.x,
                    z: tarn.z,
                    level: tarn.level,
                    outlet: tarn.outlet(),
                    moraine: tarn.moraine,
                    morskie: tarn.morskie,
                    across: tarn.aq,
                    along: tarn.bu,
                    id: tarn.id,
                    joined: tarn.outlet() && tarn.brook.as_ref().is_some_and(|b| b.joined),
                });
            }
        }
        out
    }

    /// Strength of the sharp relief of a Tatra massif at a point 0–1.
    pub fn tatra_sharp(&self, x: f64, z: f64) -> f64 {
        match self.tatra_column(x, z) {
            Some(c) if c.weight > 0.5 => c.sharp,
            _ => 0.0,
        }
    }

    /// Whether a point lies on the bedrock of a Tatra massif.
    pub fn tatra_rock(&self, x: f64, z: f64) -> bool {
        self.tatra_column(x, z).is_some_and(|c| c.weight > 0.5 && c.rock.is_some())
    }

    /// The karst of the Tatra limestone and dolomite at a point, 0–1.
    pub fn karst(&self, x: f64, z: f64) -> f64 {
        match (&self.tatra, self.tatra_column(x, z)) {
            (Some(t), Some(c)) => t.karst(self, &c, x, z),
            _ => 0.0,
        }
    }

    /// Blocks per meter of the vertical scale at the height `h` (m) of the Tatras.
    pub fn tatra_blocks_per_meter(&self, h: f64) -> f64 {
        TatraField::blocks_per_meter_static(self.scale, h)
    }

    /// The fine relief of the Tatra column: {spike, scree, moraine, gully, sharp}.
    pub fn tatra_fine(&self, x: f64, z: f64) -> [f64; 5] {
        self.tatra_column(x, z).map_or([0.0; 5], |c| [c.spike, c.scree, c.moraine, c.gully, c.sharp])
    }

    pub(crate) fn river_core(&self, x: f64, z: f64, base: bool) -> bool {
        if self.great_massif_core(x, z) {
            return true;
        }
        if base || self.tatra.is_none() {
            return false;
        }
        self.tatra_column(x, z).is_some_and(|c| c.core > tatra_field::CORE)
    }

    pub(crate) fn river_core_near(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64, base: bool) -> bool {
        self.great_massif_near(min_x, min_z, max_x, max_z) || !base && self.tatra_near(min_x, min_z, max_x, max_z)
    }

    pub(crate) fn river_core_strength(&self, x: f64, z: f64, base: bool) -> f64 {
        let g = self.great_massif_strength(x, z);
        if base || self.tatra.is_none() {
            return g;
        }
        self.tatra_column(x, z).map_or(g, |c| jmath::max(g, c.core))
    }

    fn is_local_maximum(&self, x: f64, z: f64, h: f64, r: f64) -> bool {
        for ring in 1..=2 {
            let rr = r * ring as f64 / 2.0;
            let n = if ring == 1 { 8 } else { 16 };
            for i in 0..n {
                let a = i as f64 * (2.0 * std::f64::consts::PI / n as f64);
                // Java Math.cos / Math.sin
                if self.land_elevation(x + rr * a.cos(), z + rr * a.sin()) >= h {
                    return false;
                }
            }
        }
        true
    }
}

fn foreland_rules(parts: &ReliefParts) -> bool {
    parts.tatra.as_ref().is_some_and(|tc| tc.beskids > 0.5 && !tc.profile.is_nan())
}

fn tatra_dominant(b: &Blend, tc: &Column) -> LandscapeType {
    let keep = 1.0 - tc.weight;
    let mut best = LandscapeType::ALL[0];
    let mut bw = -1.0;
    for &t in LandscapeType::ALL {
        let w = if t == LandscapeType::TATRA {
            tc.tatra
        } else if t == LandscapeType::PODHALE {
            tc.podhale
        } else {
            keep * b.weight(t) + if t == LandscapeType::BESKIDS { tc.beskids } else { 0.0 }
        };
        if w > bw {
            bw = w;
            best = t;
        }
    }
    best
}

fn ring_bound(d: i32, f: f64) -> f64 {
    if d < 0 {
        jmath::max(0.0, f - d as f64 - 0.85)
    } else if d > 0 {
        jmath::max(0.0, d as f64 + 0.15 - f)
    } else {
        jmath::max(0.0, jmath::max(f - 0.85, 0.15 - f))
    }
}

fn flysch(t: LandscapeType) -> bool {
    t == LandscapeType::FOOTHILLS || t == LandscapeType::BESKIDS
}

fn across(c: &Cell, x: f64, z: f64) -> f64 {
    x * c.cos + z * c.sin
}

fn along(c: &Cell, x: f64, z: f64) -> f64 {
    -x * c.sin + z * c.cos
}

fn valley_profile(n: f64, width: f64) -> f64 {
    (1.3 * n.abs() / width).tanh() / 0.96 // Java Math.tanh
}

fn flysch_relief(p: &[f64; 4]) -> f64 {
    p[0] * (0.45 + 0.55 * p[1]) * (0.8 + 0.2 * p[2]) * p[3]
}

fn flysch_convexity(relief: f64, p: &[f64; 4], rough: f64) -> f64 {
    relief * p[0] * (0.45 + 0.55 * p[1]) * 0.2 * (p[2] - GULLY_MEAN) * p[3] + rough
}

fn saturate(h: f64) -> f64 {
    if h > 1_500.0 { 1_500.0 + 250.0 * ((h - 1_500.0) / 250.0).tanh() } else { h } // Java Math.tanh
}

fn great_massif_lift(gm: [f64; 2], envelope: f64) -> f64 {
    let strength = gm[0];
    let lift = gm[1] + GM_CAP - envelope;
    strength * (if lift >= 0.0 { lift } else { lift * smoothstep(GM_FILL0, GM_FILL1, strength) })
}

fn great_massif_fill(strength: f64, p: &mut [f64; 4]) {
    let fill = smoothstep(GM_FILL0, GM_FILL1, strength);
    p[0] += fill * (1.0 - p[0]);
    p[1] += fill * (1.0 - p[1]);
    p[3] += strength * (1.0 - p[3]);
}

fn great_massif_ceiling(gm: [f64; 2], h: f64) -> f64 {
    let mut saturated = saturate(h);
    let cap_weight = smoothstep(0.0, GM_CAP_G, gm[0]);
    if cap_weight > 0.0 {
        let knee = gm[1] - GM_CAP;
        let capped = if h <= knee { h } else { knee + GM_CAP * ((h - knee) / GM_CAP).tanh() }; // Java Math.tanh
        saturated += cap_weight * (capped - saturated);
    }
    saturated
}

impl crate::habitat::habitat_classifier::ReliefSource for LandscapeModel {
    fn seed(&self) -> i64 {
        self.seed
    }

    fn scale(&self) -> LandscapeScale {
        self.scale
    }

    fn channel_relief_gradient(&self, x: f64, z: f64) -> f64 {
        LandscapeModel::channel_relief_gradient(self, x, z)
    }

    fn in_dune_field(&self, x: f64, z: f64) -> bool {
        LandscapeModel::in_dune_field(self, x, z)
    }

    fn inland_dune_height(&self, x: f64, z: f64) -> f64 {
        LandscapeModel::inland_dune_height(self, x, z)
    }
}
