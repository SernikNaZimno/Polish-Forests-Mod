//! `SurfaceBuilder`: the surface plan of a chunk from the landscape model's column samples and the habitat codes
//! (docs/03-m2-biomy.md §7): the model tops and waters, the bank shelf, the micro-relief, the soil profiles (with the
//! subnival turf and the thin loose cover of step K1), the bare Tatra rock and boulders, the diagnostic colors; and the
//! summaries of the columns outside the chunk ([`ColumnCache`]). The Minecraft-free part of the generator's `fill`.

use super::bank_shelf;
use super::chunk_surface::{self as cs, ChunkSurface};
use super::column_cache::ColumnCache;
use super::material::Material;
use super::microrelief;
use super::soil_blocks::{self, Bed};
use super::vertical::{LooseCover, VerticalScale};
use crate::habitat::{Habitat, HabitatBiome, Soil, Zone};
use crate::jmath;
use crate::landscape::{noise_quantile, ColumnSample, Landform, Substrate, WaterKind};
use crate::noise::{self, Noise};
use std::sync::OnceLock;

pub const DEBUG_PROPERTY: &str = "polishforests.debug.habitats";
pub const SOIL_WAVELENGTH: f64 = 7.0;
pub const SOIL_MINOR_WAVELENGTH: f64 = 5.0;
pub const BOULDER_FROM: f64 = 0.72;
pub const BOULDER_WAVELENGTH: f64 = 2.5;
pub const TURF_WAVELENGTH: f64 = 3.0;
pub const TURF_GROUP_WAVELENGTH: f64 = 29.0;
pub const TURF_SHARE_MIN: f64 = 0.02;
pub const TURF_SHARE_MAX: f64 = 0.34;
pub const TURF_SALT: &str = "surface.subnival_turf";
pub const MIN_SOIL: i32 = 1;
pub const THIN_FROM_METERS: f64 = 20.0;
pub const THIN_MIN_COVER: i32 = 4;
pub const THIN_MAX_COVER: i32 = 10;
pub const THIN_MIN_DEPOSIT: i32 = 2;
pub const THIN_WAVELENGTH: f64 = 47.0;
pub const THIN_MINOR_WAVELENGTH: f64 = 13.0;
pub const THIN_WATER_REACH: f64 = 4.0;
const THIN_MINOR_WEIGHT: f64 = 0.3;
pub const BARE_DROP: i32 = 3;
const Y_OFFSET: i32 = 64;
const NO_WATER_CODE: i32 = 0xFFF;
/// Slots of the shared column cache.
pub const CACHE_SIZE: usize = 1 << 18;

fn detail() -> &'static Noise {
    static N: OnceLock<Noise> = OnceLock::new();
    N.get_or_init(|| Noise::new(0x5EED_DE7A_11))
}

fn boulders() -> &'static Noise {
    static N: OnceLock<Noise> = OnceLock::new();
    N.get_or_init(|| Noise::new(0x5EED_B0_1D_E25))
}

/// The landscape model's sampler of the columns outside the chunk.
pub type Sampler<'s> = dyn Fn(i32, i32) -> ColumnSample + 's;

pub struct SurfaceBuilder {
    vertical: VerticalScale,
    cache: ColumnCache,
    cover_in_blocks: bool,
    thin_cover: bool,
    debug: bool,
    soil: Noise,
    micro: Noise,
    thin: Noise,
    turf: Noise,
}

impl SurfaceBuilder {
    pub fn new(seed: i64, vertical: VerticalScale, cover_in_blocks: bool, loose_cover: LooseCover, debug: bool) -> Self {
        let root = Noise::new(seed);
        SurfaceBuilder {
            vertical,
            cache: ColumnCache::new(CACHE_SIZE),
            cover_in_blocks,
            thin_cover: loose_cover == LooseCover::THIN,
            debug,
            soil: root.derive("surface.soil"),
            micro: root.derive("surface.microrelief"),
            thin: root.derive("surface.thin_cover"),
            turf: root.derive(TURF_SALT),
        }
    }

    /// A turf clump of the subnival belt at (x, z).
    pub fn subnival_turf(&self, x: i32, z: i32) -> bool {
        let (x, z) = (x as f64, z as f64);
        let share = TURF_SHARE_MIN
            + (TURF_SHARE_MAX - TURF_SHARE_MIN) * noise_quantile(self.turf.at(x + 3_571.0, z - 2_203.0, TURF_GROUP_WAVELENGTH));
        noise_quantile(self.turf.at(x, z, TURF_WAVELENGTH)) < share
    }

    fn turf_at(&self, code: i32, x: i32, z: i32) -> bool {
        Habitat::biome(code) == HabitatBiome::SUBNIVAL_ROCKS && self.subnival_turf(x, z)
    }

    pub fn loose_cover(&self) -> LooseCover {
        if self.thin_cover { LooseCover::THIN } else { LooseCover::REALISTIC }
    }

    /// Blocks of loose cover of the thin setting at (x, z).
    pub fn thin_cover(&self, x: i32, z: i32) -> i32 {
        let (xf, zf) = (x as f64, z as f64);
        let q = (1.0 - THIN_MINOR_WEIGHT) * noise_quantile(self.thin.at(xf, zf, THIN_WAVELENGTH))
            + THIN_MINOR_WEIGHT * noise_quantile(self.thin.at(xf - 2_741.0, zf + 1_399.0, THIN_MINOR_WAVELENGTH));
        THIN_MAX_COVER.min(THIN_MIN_COVER + (q * (THIN_MAX_COVER - THIN_MIN_COVER + 1) as f64).floor() as i32)
    }

    pub fn debug(&self) -> bool {
        self.debug
    }

    pub fn vertical(&self) -> VerticalScale {
        self.vertical
    }

    fn quantiles(&self, x: i32, z: i32) -> (f64, f64) {
        let (xf, zf) = (x as f64, z as f64);
        (
            noise_quantile(self.soil.at(xf, zf, SOIL_WAVELENGTH)),
            noise_quantile(self.soil.at(xf + 1_013.0, zf - 517.0, SOIL_MINOR_WAVELENGTH)),
        )
    }

    /// The top block of the dry soil of a habitat code at (x, z).
    pub fn soil_top(&self, code: i32, x: i32, z: i32) -> Material {
        let (q1, q2) = self.quantiles(x, z);
        soil_top_of(code, q1, q2, self.turf_at(code, x, z))
    }

    /// The top blocks of two soils at (x, z): `-1` when equal, else `own << 8 | other` (ordinals).
    pub fn soil_tops(&self, own: i32, other: i32, x: i32, z: i32) -> i32 {
        let (q1, q2) = self.quantiles(x, z);
        let a = soil_top_of(own, q1, q2, self.turf_at(own, x, z));
        let b = soil_top_of(other, q1, q2, self.turf_at(other, x, z));
        if a == b { -1 } else { (a.ordinal() as i32) << 8 | b.ordinal() as i32 }
    }

    pub fn top_y(&self, s: &ColumnSample, min_y: i32, max_y: i32) -> i32 {
        jmath::clamp_i(self.vertical.top_block_y(s.surface), min_y + 1, max_y)
    }

    pub fn water_top_y(&self, s: &ColumnSample, max_y: i32) -> i32 {
        if s.has_water() { self.vertical.top_block_y(s.water_level as f64).min(max_y) } else { cs::NO_WATER }
    }

    /// The packed summary of a column: top, water top, water kind, water near.
    pub fn summary(&self, s: &ColumnSample, min_y: i32, max_y: i32) -> i32 {
        let top = self.top_y(s, min_y, max_y);
        let water = self.water_top_y(s, max_y);
        let w = if water > top { water + Y_OFFSET } else { NO_WATER_CODE };
        (top + Y_OFFSET)
            | w << 12
            | (s.water_kind.ordinal() as i32) << 24
            | if bank_shelf::water_may_be_near(s) { 1 << 27 } else { 0 }
    }

    pub fn cached_summary(&self, x: i32, z: i32, outside: &Sampler, min_y: i32, max_y: i32) -> i32 {
        self.cache.summary(x, z, outside, |s| self.summary(s, min_y, max_y))
    }

    /// The cached sample of a column, taken out of the cache.
    pub fn reuse(&self, x: i32, z: i32) -> Option<ColumnSample> {
        self.cache.take_sample(x, z)
    }

    /// The surface plan of the chunk with corner (min_x, min_z): `columns` and `codes` of its 256 columns
    /// (`i = x << 4 | z`), the dimension frame, the deepslate boundary and the sampler of the columns outside.
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        &self,
        columns: &[ColumnSample],
        codes: &[i32],
        min_x: i32,
        min_z: i32,
        min_y: i32,
        max_y: i32,
        deep_rock_y: i32,
        outside: &Sampler,
    ) -> ChunkSurface {
        let mut out = ChunkSurface::new();
        let mut w = Work::new(self, columns, codes, min_x, min_z, min_y, max_y, outside);
        for i in 0..256 {
            let s = &columns[i];
            let wx = min_x + (i >> 4) as i32;
            let wz = min_z + (i & 15) as i32;
            let top = w.model_top[i];
            out.top[i] = top;
            out.model_top[i] = top;
            out.model_water[i] = w.model_water[i];
            out.water_top[i] = w.model_water[i];
            out.rock_top[i] = if self.cover_in_blocks {
                top.min(self.vertical.top_block_y(s.surface - s.cover_depth))
            } else {
                top - s.cover_depth.ceil() as i32
            };
            let h = noise::mix(
                (wx as i64).wrapping_mul(341_873_128_712).wrapping_add((wz as i64).wrapping_mul(132_897_987_541)),
            );
            out.bedrock_top[i] = min_y + ((h as u64) >> 62) as i32;
            out.deep_rock_y[i] = deep_rock_y + (wx.wrapping_mul(31).wrapping_add(wz.wrapping_mul(17)) & 7);
            out.substrate[i] = s.substrate.ordinal() as u8;
            out.rock[i] = Material::tatra_rock(s.terrain.rock);
            out.band_offset[i] = (wx >> 5) - (wz >> 6);
            out.gravel_patch[i] = s.substrate == Substrate::RIVERBED && detail().at(wx as f64, wz as f64, 7.0) > 0.15;
        }
        bank_shelf::apply(&mut w, &mut out);
        microrelief::apply(&mut w, &mut out, &self.micro, min_x, min_z, max_y);
        for i in 0..256 {
            out.rock_top[i] = out.rock_top[i].min(out.top[i] - MIN_SOIL);
        }
        for i in 0..256 {
            let s = &columns[i];
            let code = codes[i];
            let wx = min_x + (i >> 4) as i32;
            let wz = min_z + (i & 15) as i32;
            let flags = out.flags[i];
            let q2 = noise_quantile(self.soil.at(wx as f64 + 1_013.0, wz as f64 - 517.0, SOIL_MINOR_WAVELENGTH));
            let mut profile;
            if (flags & cs::PUDDLE) != 0 || (flags & cs::PUDDLE_MUD) != 0 {
                profile = soil_blocks::bed(Bed::PUDDLE, false, q2, 1.0);
            } else if w.wet(i) {
                let belt = bank_shelf::shore_bed(&w, i);
                if belt {
                    out.flags[i] |= cs::SHORE_BED;
                }
                profile = soil_blocks::bed(bed(s, code), belt, q2, s.water_level as f64 - s.surface);
            } else {
                let q1 = noise_quantile(self.soil.at(wx as f64, wz as f64, SOIL_WAVELENGTH));
                let soil_type = Habitat::soil(code);
                profile = soil_blocks::dry(
                    soil_type,
                    Habitat::zone(code),
                    Habitat::biome(code),
                    q1,
                    q2,
                    self.turf_at(code, wx, wz),
                    s.terrain.low_shore,
                );
                if soil_type == Soil::BOG_PEAT || soil_type == Soil::FEN_PEAT {
                    out.rock_top[i] = out.rock_top[i].min(out.top[i] - soil_blocks::depth(profile));
                }
                if (flags & cs::HUMMOCK) != 0 {
                    profile = soil_blocks::profile(
                        microrelief::hummock(Habitat::biome(code)),
                        soil_blocks::top(profile),
                        1,
                        soil_blocks::layer1(profile),
                        soil_blocks::layer1_depth(profile),
                    );
                }
            }
            if self.thin_cover && s.cover_depth > THIN_FROM_METERS {
                let cover = self.thin_cover(wx, wz).max(soil_blocks::depth(profile) + THIN_MIN_DEPOSIT);
                let rock = (out.top[i] - cover).min(w.lowest_neighbor_top(i, &out) - 1);
                out.rock_top[i] = out.rock_top[i].max(rock);
            }
            if out.rock[i].is_some()
                && !w.wet(i)
                && (flags & (cs::PUDDLE | cs::PUDDLE_MUD)) == 0
                && (bare_rock(Habitat::zone(code), out.top[i] - w.lowest_neighbor_top(i, &out)) || boulder(s, wx, wz))
            {
                out.rock_top[i] = out.top[i];
            }
            if self.debug {
                let zone = Habitat::zone(code);
                let paint = if zone != Zone::NONE {
                    Material::zone_color(zone.ordinal() as i32 - 1)
                } else {
                    Material::biome_color(Habitat::biome(code).ordinal() as i32)
                };
                profile = soil_blocks::profile(
                    paint,
                    soil_blocks::layer1(profile),
                    soil_blocks::layer1_depth(profile),
                    soil_blocks::layer2(profile),
                    soil_blocks::layer2_depth(profile),
                );
                out.rock_top[i] = out.rock_top[i].min(out.top[i] - 1);
            }
            out.profile[i] = profile;
        }
        let r = bank_shelf::RAMP;
        for i in 0..256 {
            let x = (i >> 4) as i32;
            let z = (i & 15) as i32;
            if x < r
                || x > 15 - r
                || z < r
                || z > 15 - r
                || bank_shelf::water_may_be_within(&columns[i], 2.0 * bank_shelf::GUARD_REACH as f64)
            {
                self.cache.publish(min_x + x, min_z + z, self.summary(&columns[i], min_y, max_y));
            }
        }
        out
    }
}

fn soil_top_of(code: i32, q1: f64, q2: f64, turf: bool) -> Material {
    soil_blocks::top(soil_blocks::dry(Habitat::soil(code), Habitat::zone(code), Habitat::biome(code), q1, q2, turf, 1.0))
}

pub fn summary_top(summary: i32) -> i32 {
    (summary & 0xFFF) - Y_OFFSET
}

pub fn summary_water(summary: i32) -> i32 {
    let w = ((summary as u32) >> 12) as i32 & 0xFFF;
    if w == NO_WATER_CODE { cs::NO_WATER } else { w - Y_OFFSET }
}

pub fn summary_kind(summary: i32) -> WaterKind {
    WaterKind::of(((summary as u32) >> 24) as usize & 7)
}

pub fn summary_near(summary: i32) -> bool {
    (summary & 1 << 27) != 0
}

/// A boulder of the Tatra valley floors and moraines.
pub fn boulder(s: &ColumnSample, wx: i32, wz: i32) -> bool {
    let t = &s.terrain;
    ((t.has(Landform::U_VALLEY) && t.has(Landform::MOUNTAIN_VALLEY)) || t.has(Landform::MORAINE))
        && boulders().at(wx as f64, wz as f64, BOULDER_WAVELENGTH) > BOULDER_FROM
}

/// Bare Tatra rock in the zone or on a step of `drop` blocks.
pub fn bare_rock(zone: Zone, drop: i32) -> bool {
    zone == Zone::BARE_ROCK || drop >= BARE_DROP && zone != Zone::SCREE && zone != Zone::SNOW_PATCH
}

fn bed(s: &ColumnSample, code: i32) -> Bed {
    let biome = Habitat::biome(code);
    match s.water_kind {
        WaterKind::RIVER => {
            if biome == HabitatBiome::STREAM {
                Bed::STREAM
            } else {
                Bed::CHANNEL
            }
        }
        WaterKind::SEA => {
            if biome == HabitatBiome::LAGOON {
                Bed::LAGOON
            } else {
                Bed::SEA
            }
        }
        WaterKind::TARN => Bed::STREAM,
        _ => {
            if biome == HabitatBiome::DYSTROPHIC_LAKE {
                Bed::DYSTROPHIC_LAKE
            } else {
                Bed::LAKE
            }
        }
    }
}

const RAMP_EDGE: i32 = 16 + 2 * bank_shelf::RAMP;

/// The working state of one build.
pub(crate) struct Work<'a> {
    builder: &'a SurfaceBuilder,
    pub(crate) columns: &'a [ColumnSample],
    pub(crate) codes: &'a [i32],
    min_x: i32,
    min_z: i32,
    min_y: i32,
    max_y: i32,
    outside: &'a Sampler<'a>,
    pub(crate) model_top: [i32; 256],
    pub(crate) model_water: [i32; 256],
    pub(crate) micro_q: [f64; 256],
    ramp_band: Option<Vec<i32>>,
}

impl<'a> Work<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        builder: &'a SurfaceBuilder,
        columns: &'a [ColumnSample],
        codes: &'a [i32],
        min_x: i32,
        min_z: i32,
        min_y: i32,
        max_y: i32,
        outside: &'a Sampler<'a>,
    ) -> Self {
        let mut w = Work {
            builder,
            columns,
            codes,
            min_x,
            min_z,
            min_y,
            max_y,
            outside,
            model_top: [0; 256],
            model_water: [0; 256],
            micro_q: [0.0; 256],
            ramp_band: None,
        };
        for i in 0..256 {
            w.model_top[i] = builder.top_y(&columns[i], min_y, max_y);
            let water = builder.water_top_y(&columns[i], max_y);
            w.model_water[i] = if water > w.model_top[i] { water } else { cs::NO_WATER };
        }
        w
    }

    pub(crate) fn wet(&self, i: usize) -> bool {
        self.model_water[i] != cs::NO_WATER
    }

    pub(crate) fn neighbor_water(&self, i: usize, dir: i32) -> i32 {
        match Self::neighbor(i, dir) {
            Some(n) => self.model_water[n],
            None => summary_water(self.outside_summary(i, dir)),
        }
    }

    pub(crate) fn neighbor_kind(&self, i: usize, dir: i32) -> WaterKind {
        match Self::neighbor(i, dir) {
            Some(n) => self.columns[n].water_kind,
            None => summary_kind(self.outside_summary(i, dir)),
        }
    }

    pub(crate) fn lowest_neighbor_top(&self, i: usize, out: &ChunkSurface) -> i32 {
        let mut lowest = i32::MAX;
        let by_water = bank_shelf::water_may_be_within(&self.columns[i], THIN_WATER_REACH);
        for dir in 0..4 {
            let t = match Self::neighbor(i, dir) {
                Some(n) => out.top[n],
                None if by_water => {
                    let summary = self.outside_summary(i, dir);
                    let mut t = summary_top(summary);
                    if summary_water(summary) == cs::NO_WATER && summary_near(summary) {
                        t -= bank_shelf::MAX_DROP;
                    }
                    t
                }
                None => 2 * out.top[i] - out.top[Self::neighbor(i, dir ^ 1).expect("opposite neighbor")],
            };
            lowest = lowest.min(t);
        }
        lowest
    }

    pub(crate) fn outside_safe_top(&self, i: usize, dir: i32) -> i32 {
        let summary = self.outside_summary(i, dir);
        if summary_water(summary) != cs::NO_WATER || summary_near(summary) {
            return i32::MIN;
        }
        let x = (i >> 4) as i32 + if dir == 0 { -1 } else if dir == 1 { 1 } else { 0 };
        let z = (i & 15) as i32 + if dir == 2 { -1 } else if dir == 3 { 1 } else { 0 };
        let r = bank_shelf::RAMP;
        for nx in 0.max(x - r)..=15.min(x + r) {
            for nz in 0.max(z - r)..=15.min(z + r) {
                if self.fresh_water((nx << 4 | nz) as usize) != cs::NO_WATER {
                    return i32::MIN;
                }
            }
        }
        summary_top(summary)
    }

    fn fresh_water(&self, n: usize) -> i32 {
        if self.model_water[n] != cs::NO_WATER && self.columns[n].water_kind != WaterKind::SEA {
            self.model_water[n]
        } else {
            cs::NO_WATER
        }
    }

    pub(crate) fn ramp_drop(&mut self, i: usize) -> i32 {
        let x = (i >> 4) as i32;
        let z = (i & 15) as i32;
        let a = self.model_top[i];
        let r = bank_shelf::RAMP;
        let border = x < r || x > 15 - r || z < r || z > 15 - r;
        if border && self.ramp_band.is_none() {
            self.ramp_band = Some(self.compute_ramp_band());
        }
        let band = self.ramp_band.as_deref();
        let mut best = 0;
        for dx in -r..=r {
            let nx = x + dx;
            for dz in -r..=r {
                let nz = z + dz;
                let water = if (0..16).contains(&nx) && (0..16).contains(&nz) {
                    self.fresh_water((nx << 4 | nz) as usize)
                } else {
                    band.expect("ramp band")[((nx + r) * RAMP_EDGE + nz + r) as usize]
                };
                if water != cs::NO_WATER {
                    best = best.max(bank_shelf::water_drop(a - water, dx.abs().max(dz.abs())));
                }
            }
        }
        best
    }

    fn compute_ramp_band(&self) -> Vec<i32> {
        let r = bank_shelf::RAMP;
        let reach: Vec<f64> = self.columns.iter().map(bank_shelf::water_reach).collect();
        let mut band = vec![cs::NO_WATER; (RAMP_EDGE * RAMP_EDGE) as usize];
        for ex in 0..RAMP_EDGE {
            let x = ex - r;
            for ez in 0..RAMP_EDGE {
                let z = ez - r;
                if (0..16).contains(&x) && (0..16).contains(&z) {
                    continue;
                }
                let mut sample = false;
                let mut px = 0.max(x - r);
                while px <= 15.min(x + r) && !sample {
                    let mut pz = 0.max(z - r);
                    while pz <= 15.min(z + r) && !sample {
                        sample = reach[(px << 4 | pz) as usize] <= jmath::hypot((x - px) as f64, (z - pz) as f64);
                        pz += 1;
                    }
                    px += 1;
                }
                if sample {
                    band[(ex * RAMP_EDGE + ez) as usize] = self.far_fresh_water(self.min_x + x, self.min_z + z);
                }
            }
        }
        band
    }

    fn far_fresh_water(&self, x: i32, z: i32) -> i32 {
        let summary = self.builder.cached_summary(x, z, self.outside, self.min_y, self.max_y);
        if summary_kind(summary) != WaterKind::SEA { summary_water(summary) } else { cs::NO_WATER }
    }

    fn outside_summary(&self, i: usize, dir: i32) -> i32 {
        let x = self.min_x + (i >> 4) as i32 + if dir == 0 { -1 } else if dir == 1 { 1 } else { 0 };
        let z = self.min_z + (i & 15) as i32 + if dir == 2 { -1 } else if dir == 3 { 1 } else { 0 };
        self.builder.cached_summary(x, z, self.outside, self.min_y, self.max_y)
    }

    pub(crate) fn guard_field(&self, candidates: &[bool; 256]) -> [i32; 256] {
        let reach = bank_shelf::GUARD_REACH;
        let full = bank_shelf::GUARD_FULL;
        let e = 16 + 2 * reach;
        let eu = e as usize;
        let mut needed = vec![false; eu * eu];
        for (i, &c) in candidates.iter().enumerate() {
            if !c {
                continue;
            }
            let x = (i >> 4) as i32;
            let z = (i & 15) as i32;
            if x.min(15 - x).min(z.min(15 - z)) >= reach {
                continue;
            }
            for dx in -reach..=reach {
                let nx = x + dx;
                let rz = reach - dx.abs();
                for dz in -rz..=rz {
                    let nz = z + dz;
                    if !(0..=15).contains(&nx) || !(0..=15).contains(&nz) {
                        needed[((nx + reach) * e + nz + reach) as usize] = true;
                    }
                }
            }
        }
        let mut f = vec![0i32; eu * eu];
        for ex in 0..e {
            let x = ex - reach;
            for ez in 0..e {
                let z = ez - reach;
                let mut water = cs::NO_WATER;
                if (0..16).contains(&x) && (0..16).contains(&z) {
                    water = self.fresh_water((x << 4 | z) as usize);
                } else if needed[(ex * e + ez) as usize] {
                    let nx = jmath::clamp_i(x, 0, 15);
                    let nz = jmath::clamp_i(z, 0, 15);
                    if bank_shelf::water_may_be_within(
                        &self.columns[(nx << 4 | nz) as usize],
                        jmath::hypot((x - nx) as f64, (z - nz) as f64),
                    ) {
                        water = self.far_fresh_water(self.min_x + x, self.min_z + z);
                    }
                }
                f[(ex * e + ez) as usize] = water;
            }
        }
        let mut m: Vec<Vec<i32>> = Vec::with_capacity((reach - full + 1) as usize);
        let mut g = f;
        for k in 1..=reach {
            let mut next = vec![0i32; eu * eu];
            for ex in k..e - k {
                for ez in k..e - k {
                    let c = (ex * e + ez) as usize;
                    next[c] = g[c].max(g[c - eu].max(g[c + eu])).max(g[c - 1].max(g[c + 1]));
                }
            }
            g = next;
            if k >= full {
                m.push(g.clone());
            }
        }
        let mut out = [0i32; 256];
        for (i, o) in out.iter_mut().enumerate() {
            let c = ((((i >> 4) as i32 + reach) * e) + (i & 15) as i32 + reach) as usize;
            let mut best = cs::NO_WATER;
            for (k, mk) in m.iter().enumerate() {
                let water = mk[c];
                if water != cs::NO_WATER {
                    best = best.max(water.min(self.model_top[i]) - k as i32);
                }
            }
            *o = best;
        }
        out
    }

    pub(crate) fn may_touch_lake(&self, i: usize) -> bool {
        (0..4).any(|dir| {
            Self::neighbor(i, dir).is_some_and(|n| self.wet(n) && self.columns[n].water_kind.is_lake())
        })
    }

    /// The neighbor of column i in direction dir (0: −x, 1: +x, 2: −z, 3: +z) inside the chunk.
    pub(crate) fn neighbor(i: usize, dir: i32) -> Option<usize> {
        let x = i >> 4;
        let z = i & 15;
        match dir {
            0 => (x > 0).then(|| i - 16),
            1 => (x < 15).then(|| i + 16),
            2 => (z > 0).then(|| i - 1),
            _ => (z < 15).then(|| i + 1),
        }
    }
}
