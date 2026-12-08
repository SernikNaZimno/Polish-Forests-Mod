//! `ForestCover`: forest mask of the PRESENT_DAY mode, "present-day Poland" (ecology report §6, docs/03-m2-biomy.md
//! §3.4 step 6, §4.5, calibrated in step S8). A column of a forest biome stays forest where the quantile of the smooth
//! noise F is lower than the column's P_forest. F has three octaves, a fine edge noise and (step S8c) two edge octaves
//! in blocks; its quantile comes from a table of its own distribution, so it is uniform on [0, 1].
//!
//! Round 2 of the S8 review: P_forest of dry land is one function of continuous coordinates ([`ForestCover::dry_land`]).
//! Step S8c (M2-20 d2, Z10): the transition widths come from the steepness of the ground, including the model's
//! `channel_relief_gradient`. Outside forest the non-forest biome follows the site (§2.2, column D).

use std::sync::{Arc, OnceLock};

use super::altitudinal_belts;
use super::calibration as cal;
use super::fertility::Fertility;
use super::forest_site_type::ForestSiteType;
use super::habitat_biome::HabitatBiome;
use super::habitat_classifier::{Column, ReliefSource};
use super::moisture::Moisture;
use crate::jmath;
use crate::landscape::{noise_quantile, Landform, Substrate};
use crate::noise::{self, Noise};

const CDF_BINS: usize = 512;

/// `LandscapeModel.INLAND_DUNES_HEIGHT`: the dune height (m) at which the model gives the INLAND_DUNES landform.
const INLAND_DUNES_HEIGHT: f64 = 4.0;

#[derive(Clone)]
pub(crate) struct ForestCover {
    noise: Noise,
    fine: Noise,
    woodlots: Noise,
    /// Noise of the context and of the open land (round 1 of the S8 review): layers by coordinate offsets.
    context: Noise,
    /// Edge octaves of F (step S8c): the short one, and the middle one shifted in coordinates.
    edge_fine: Noise,
    k: f64,
    /// Model of the samples; `None` for the scale-only constructor (NATURAL mode only, which never asks the mask).
    model: Option<Arc<dyn ReliefSource>>,
}

/// F before the quantile table: the three octaves and the edge noises, in [−1, 1].
fn raw(noise: &Noise, fine: &Noise, woodlots: &Noise, edge_fine: &Noise, x: f64, z: f64, k: f64) -> f64 {
    let v = noise.at(x, z, cal::F_WAVELENGTH * k)
        + cal::F_FINE * fine.at(x, z, cal::F_FINE_WAVELENGTH * k)
        + cal::F_WOODLOT * woodlots.at(x, z, cal::F_WOODLOT_WAVELENGTH * k)
        + cal::F_EDGE * noise.at(x + 5_151.0, z - 919.0, cal::F_EDGE_WAVELENGTH * k)
        + cal::F_EDGE_FINE * edge_fine.at(x, z, cal::F_EDGE_FINE_WAVELENGTH)
        + cal::F_EDGE_MID * edge_fine.at(x + 7_919.0, z - 3_301.0, cal::F_EDGE_MID_WAVELENGTH);
    v / (1.0 + cal::F_FINE + cal::F_WOODLOT + cal::F_EDGE + cal::F_EDGE_FINE + cal::F_EDGE_MID)
}

/// Table of the distribution of [`raw`] from a grid of 512 × 512 points for a fixed seed (the distribution depends only
/// on the ratios of the wavelengths and weights).
fn cdf() -> &'static [f64; CDF_BINS + 1] {
    static T: OnceLock<[f64; CDF_BINS + 1]> = OnceLock::new();
    T.get_or_init(|| {
        let root = Noise::new(0x7A57_F0E5);
        let a = root.derive("cdf.a");
        let b = root.derive("cdf.b");
        let w = root.derive("cdf.w");
        let e = root.derive("cdf.e");
        let mut hist = [0i64; CDF_BINS];
        let mut total: i64 = 0;
        let step = 0.1713 * cal::F_WAVELENGTH;
        for i in 0..512 {
            for j in 0..512 {
                let v = raw(&a, &b, &w, &e, i as f64 * step + 37.3, j as f64 * step * 0.917 - 11.9, 1.0);
                let bin = jmath::clamp_long(jmath::floor_long((v + 1.0) * 0.5 * CDF_BINS as f64), 0, CDF_BINS as i32 - 1);
                hist[bin as usize] += 1;
                total += 1;
            }
        }
        let mut cdf = [0.0; CDF_BINS + 1];
        let mut acc: i64 = 0;
        for i in 0..CDF_BINS {
            acc += hist[i];
            cdf[i + 1] = acc as f64 / total as f64;
        }
        cdf
    })
}

/// Quantile of a value of [`raw`] from the table.
pub(crate) fn quantile(v: f64) -> f64 {
    let t = cdf();
    let f = jmath::clamp((v + 1.0) * 0.5 * CDF_BINS as f64, 0.0, CDF_BINS as f64);
    let i = (CDF_BINS as i32 - 1).min(f as i32) as usize;
    t[i] + (t[i + 1] - t[i]) * (f - i as f64)
}

/// `P_LOWEST`, `P_HIGHEST`: least and greatest P_forest of every forest biome except the dwarf pine scrub (always 1)
/// and the gray alder forest, from every value a path of `forest_probability` can end at, widened by 10⁻⁹.
pub(crate) fn p_bounds() -> (f64, f64) {
    static B: OnceLock<(f64, f64)> = OnceLock::new();
    *B.get_or_init(|| (bound(false) - 1e-9, bound(true) + 1e-9))
}

/// Least or greatest of the values that P_forest blends between (a new path must add its values here).
fn bound(greatest: bool) -> f64 {
    let s = cal::P_SAND_OUTSIDE_OUTWASH;
    let values = [
        cal::P_WILLOW_POPLAR,
        cal::P_ELM_ASH,
        cal::P_ASH_ALDER,
        cal::P_ALDER_CARR,
        cal::P_COASTAL_PINE,
        cal::P_MONTANE_SPRUCE,
        cal::P_MONTANE_BEECH,
        cal::P_MOUNTAIN_FLOOR,
        cal::P_FOOTHILLS,
        cal::P_STEEP,
        cal::P_FLOOR_MARGIN,
        cal::P_FLOOR_MARGIN_POOR,
        cal::P_DRY_CONIFEROUS,
        s * cal::P_DRY_CONIFEROUS,
        cal::P_FRESH_CONIFEROUS,
        s * cal::P_FRESH_CONIFEROUS,
        cal::P_MOIST_CONIFEROUS,
        s * cal::P_MOIST_CONIFEROUS,
        cal::P_FRESH_MIXED_CONIFEROUS,
        s * cal::P_FRESH_MIXED_CONIFEROUS,
        cal::P_FRESH_MIXED_BROADLEAVED,
        cal::P_MOIST_MIXED_BROADLEAVED,
        cal::P_FRESH_BROADLEAVED,
        cal::P_MOIST_BROADLEAVED,
        cal::P_TATRA_PARK,
        cal::P_TATRA_PARK_FLOOR,
    ];
    let mut b = values[0];
    for v in values {
        b = if greatest { jmath::max(b, v) } else { jmath::min(b, v) };
    }
    b
}

impl ForestCover {
    pub(crate) fn new(
        noise: Noise,
        fine: Noise,
        woodlots: Noise,
        context: Noise,
        edge_fine: Noise,
        k: f64,
        model: Option<Arc<dyn ReliefSource>>,
    ) -> ForestCover {
        ForestCover { noise, fine, woodlots, context, edge_fine, k, model }
    }

    fn model(&self) -> &dyn ReliefSource {
        self.model.as_deref().expect("the PRESENT_DAY forest mask needs the landscape model")
    }

    /// Quantile of F at the point, uniform on [0, 1].
    pub(crate) fn f(&self, x: f64, z: f64) -> f64 {
        quantile(raw(&self.noise, &self.fine, &self.woodlots, &self.edge_fine, x, z, self.k))
    }

    /// Context noise in [−1, 1] at the given wavelength (m·k); `layer` separates independent decisions.
    fn context(&self, c: &Column, layer: i32, wavelength: f64) -> f64 {
        self.context.at(c.x + 1_499.0 * layer as f64, c.z - 2_311.0 * layer as f64, wavelength * self.k)
    }

    /// Whether the quantile `q` lies below the threshold `t`, jittered as the fertility thresholds of step H (Z9).
    fn below(&self, c: &Column, q: f64, mut t: f64, layer: i32) -> bool {
        let a = jmath::min(cal::FERTILITY_JITTER, 0.5 * jmath::min(t, 1.0 - t));
        if a > 0.0 && (q - t).abs() < a {
            t += a * self.context(c, layer, cal::FERTILITY_JITTER_WAVELENGTH);
        }
        q < t
    }

    /// Whether a column of a forest biome stays forested in the PRESENT_DAY mode: F below P_forest. F comes first, and
    /// P_forest only when F lies between the bounds (M2-27 b); the result is the same.
    pub(crate) fn is_forested(&self, c: &Column, biome: HabitatBiome, site_type: ForestSiteType) -> bool {
        if biome == HabitatBiome::DWARF_PINE_SCRUB {
            return true;
        }
        if biome == HabitatBiome::GRAY_ALDER_FOREST {
            let p = Self::gray_alder(c);
            return p >= 1.0 || p > 0.0 && self.f(c.x, c.z) < p;
        }
        let f = self.f(c.x, c.z);
        let (p_lowest, p_highest) = p_bounds();
        if f < p_lowest {
            return true;
        }
        if f >= p_highest {
            return false;
        }
        f < self.forest_probability(c, biome, site_type)
    }

    /// P_forest of the column (§4.5, ecology report §6.3). `site_type` is kept for the callers; P_forest no longer reads
    /// it (round 2 of the S8 review).
    pub(crate) fn forest_probability(&self, c: &Column, biome: HabitatBiome, _site_type: ForestSiteType) -> f64 {
        match biome {
            HabitatBiome::DWARF_PINE_SCRUB => 1.0,
            HabitatBiome::COASTAL_PINE_FOREST => self.floor_margin(c, cal::P_COASTAL_PINE, 0.0),
            // Off the valley floor a riparian forest takes the P_forest of dry land there (round 2).
            HabitatBiome::WILLOW_POPLAR_FOREST => {
                if c.on_valley_floor() {
                    cal::P_WILLOW_POPLAR
                } else {
                    self.dry_land(c)
                }
            }
            HabitatBiome::ELM_ASH_FOREST => {
                if c.on_valley_floor() {
                    cal::P_ELM_ASH
                } else {
                    self.dry_land(c)
                }
            }
            HabitatBiome::ASH_ALDER_FOREST => {
                if c.on_valley_floor() {
                    cal::P_ASH_ALDER
                } else {
                    self.dry_land(c)
                }
            }
            HabitatBiome::ALDER_CARR => self.alder_carr(c),
            HabitatBiome::GRAY_ALDER_FOREST => Self::gray_alder(c),
            HabitatBiome::MONTANE_BEECH_FOREST | HabitatBiome::UPLAND_FIR_FOREST | HabitatBiome::MONTANE_SPRUCE_FOREST => {
                if c.on_valley_floor() {
                    Self::park(c, cal::P_MOUNTAIN_FLOOR, cal::P_TATRA_PARK_FLOOR)
                } else {
                    Self::park(c, self.dry_land(c), cal::P_TATRA_PARK)
                }
            }
            _ => self.dry_land(c),
        }
    }

    /// Step TT3: the Tatra massif is a national park: P_forest P_TATRA_PARK (valley floors P_TATRA_PARK_FLOOR), blended
    /// in by the Tatra weight on the massif rock (0 at 0.5, full at 0.9).
    fn park(c: &Column, p: f64, target: f64) -> f64 {
        match c.t.rock {
            Some(rock) if rock.is_tatra_rock() => {}
            _ => return p,
        }
        let w = noise::smoothstep(0.5, 0.9, c.t.w_tatra);
        if w <= 0.0 { p } else { noise::lerp(w, p, target) }
    }

    /// The rise (m) of the ground over `run` m (blocks, the same in both scales).
    fn rise(&self, c: &Column, run: f64) -> f64 {
        self.gradient(c) * run
    }

    /// Steepness of the column for the widths of the transitions, at most P_SIDE_MAX_GRADIENT: the coarse slope, and on
    /// a valley side the larger of the height above the floor margin over the distance beyond the floor edge and the
    /// model's `channel_relief_gradient` (step S8c). Cached in the column.
    fn gradient(&self, c: &Column) -> f64 {
        let mut g = c.rise_gradient.get();
        if !g.is_nan() {
            return g;
        }
        g = jmath::to_radians(jmath::min(c.t.slope, 60.0)).tan();
        if c.w.stream_order > 0 && !c.w.soft_channel_level.is_nan() && c.w.channel_dist.is_finite() && !c.on_valley_floor() {
            let above = c.H - c.w.soft_channel_level - cal::FLOOR_H;
            let half = if c.w.floor_half_width.is_nan() { 0.0 } else { c.w.floor_half_width };
            let beyond = jmath::max(c.w.channel_dist - half, cal::P_SIDE_MIN_RUN_K * self.k);
            if above > 0.0 {
                g = jmath::max(g, above / beyond);
            }
            let relief = self.model().channel_relief_gradient(c.x, c.z);
            if relief > g {
                g = relief;
            }
        }
        g = jmath::min(g, cal::P_SIDE_MAX_GRADIENT);
        c.rise_gradient.set(g);
        g
    }

    /// Spatial jitter of a transition: ±(`base` + the rise over P_EDGE_SHIFT_K m), noise layer.
    fn shift(&self, c: &Column, base: f64, layer: i32) -> f64 {
        (base + self.rise(c, cal::P_EDGE_SHIFT_K)) * self.context(c, layer, cal::P_EDGE_SHIFT_WAVELENGTH)
    }

    /// P_forest of dry land: the zonal P_forest blended across the fertility and moisture thresholds, the mountains by
    /// altitude, the slope, dune and valley side context and the floor margin.
    fn dry_land(&self, c: &Column) -> f64 {
        // The mask takes the class without the inland dune landform and blends towards the coniferous one by the dune
        // weight (round 1 of the S8c review).
        let own = if c.t.has(Landform::INLAND_DUNES) { Fertility::without_inland_dunes(c) } else { c.fertility() };
        let (w_other, other) = Fertility::blend(c, cal::P_FERTILITY_BAND);
        let d = self.jittered_dgw(c);
        let dune_height = self.shifted_dune_height(c);
        let dune = Self::inland_dune(c, dune_height);
        let mut p = self.zonal(c, own, d, dune);
        let mut fertile = if own == Fertility::MESOTROPHIC || own == Fertility::EUTROPHIC { 1.0 } else { 0.0 };
        if w_other > 0.0 {
            let other = other.expect("a positive blend weight has the other class");
            p = noise::lerp(w_other, p, self.zonal(c, other, d, dune));
            fertile = noise::lerp(
                w_other,
                fertile,
                if other == Fertility::MESOTROPHIC || other == Fertility::EUTROPHIC { 1.0 } else { 0.0 },
            );
        }
        if dune > 0.0 {
            p = noise::lerp(dune, p, self.zonal(c, Fertility::OLIGOTROPHIC, d, dune));
            fertile = noise::lerp(dune, fertile, 0.0);
        }
        let wm = noise::smoothstep(cal::P_MOUNTAIN_W_FROM, cal::P_MOUNTAIN_W_TO, c.w_mountains);
        if wm > 0.0 {
            p = noise::lerp(wm, p, self.mountain(c));
        }
        self.floor_margin(c, self.with_context(c, p, fertile, dune_height), fertile)
    }

    /// Dune height of the outwash plain (m) read at a point moved by up to ±P_INLAND_DUNE_SHIFT_K m·k on each axis
    /// (context layers 15 and 16); 0 outside the outwash plain (weight ≤ 0.35) and the dune fields.
    fn shifted_dune_height(&self, c: &Column) -> f64 {
        if c.w_outwash_plain <= 0.35 || !self.model().in_dune_field(c.x, c.z) {
            return 0.0;
        }
        let shift = cal::P_INLAND_DUNE_SHIFT_K * self.k;
        self.model().inland_dune_height(
            c.x + shift * self.context(c, 15, cal::P_EDGE_SHIFT_WAVELENGTH),
            c.z + shift * self.context(c, 16, cal::P_EDGE_SHIFT_WAVELENGTH),
        )
    }

    /// Weight 0–1 of the inland dunes: a smoothstep of the moved dune height over INLAND_DUNES_HEIGHT ±
    /// P_INLAND_DUNE_BAND, times the outwash plain weight.
    fn inland_dune(c: &Column, dune_height: f64) -> f64 {
        if dune_height <= 0.0 {
            return 0.0;
        }
        noise::smoothstep(0.35, 0.65, c.w_outwash_plain)
            * noise::smoothstep(
                INLAND_DUNES_HEIGHT - cal::P_INLAND_DUNE_BAND,
                INLAND_DUNES_HEIGHT + cal::P_INLAND_DUNE_BAND,
                dune_height,
            )
    }

    /// Weight 0–1 of the dry site on poor sand at the jittered DGW `d` (Moisture::DRY as a product of smoothsteps).
    fn dry(&self, c: &Column, d: f64, dune: f64) -> f64 {
        if c.substrate != Substrate::SAND {
            return 0.0;
        }
        let band = cal::P_DGW_BAND + self.rise(c, cal::P_EDGE_WIDTH_K);
        let wet = noise::smoothstep(cal::DGW_DRY - band, cal::DGW_DRY + band, d);
        if wet <= 0.0 {
            return 0.0;
        }
        let form = jmath::max(
            dune,
            jmath::max(
                noise::smoothstep(cal::DRY_DUNE - cal::P_DRY_DUNE_BAND, cal::DRY_DUNE + cal::P_DRY_DUNE_BAND, c.t.dune_height),
                noise::smoothstep(
                    cal::DRY_CONVEXITY - cal::P_DRY_CONVEXITY_BAND,
                    cal::DRY_CONVEXITY + cal::P_DRY_CONVEXITY_BAND,
                    c.concavity(),
                ),
            ),
        );
        wet * form
    }

    /// Zonal P_forest of the fertility `t` at the jittered DGW `d`: fresh and moist site types blended over DGW_FRESH ±
    /// the band; fertile moist side down to the alder carr; sands and foothills factors.
    fn zonal(&self, c: &Column, t: Fertility, d: f64, dune: f64) -> f64 {
        let fresh = if t == Fertility::OLIGOTROPHIC {
            noise::lerp(self.dry(c, d, dune), cal::P_FRESH_CONIFEROUS, cal::P_DRY_CONIFEROUS)
        } else {
            Self::table(ForestSiteType::zonal(t, Moisture::FRESH))
        };
        let moist = Self::table(ForestSiteType::zonal(t, Moisture::MOIST));
        let band = cal::P_DGW_BAND + self.rise(c, cal::P_EDGE_WIDTH_K);
        let w = noise::smoothstep(cal::DGW_FRESH - band, cal::DGW_FRESH + band, d);
        let poor = t == Fertility::OLIGOTROPHIC || t == Fertility::OLIGO_MESOTROPHIC;
        let mut p = noise::lerp(w, if poor { moist } else { self.moist_side(c, d, moist) }, fresh);
        if poor {
            // Sands: large forest complexes on the outwash plain, partly farmed sand patches elsewhere.
            p *= noise::lerp(jmath::clamp(c.w_outwash_plain, 0.0, 1.0), cal::P_SAND_OUTSIDE_OUTWASH, 1.0);
        }
        // Foothills: farmland on the gentle slopes and floors, forest on the steep slopes (context).
        noise::lerp(jmath::clamp(c.w_foothills, 0.0, 1.0), p, jmath::min(p, cal::P_FOOTHILLS))
    }

    /// P_forest on the moist side of a fertile zonal site: from the alder carr at P_CARR_DGW_FROM to `moist` at
    /// P_CARR_DGW_TO, widened by the rise over P_EDGE_WIDTH_K m.
    fn moist_side(&self, c: &Column, d: f64, moist: f64) -> f64 {
        let wide = self.rise(c, cal::P_EDGE_WIDTH_K);
        noise::lerp(
            noise::smoothstep(cal::P_CARR_DGW_FROM - wide, cal::P_CARR_DGW_TO + wide, d),
            cal::P_ALDER_CARR,
            moist,
        )
    }

    /// P_forest of a dry, fresh or moist zonal site type.
    ///
    /// # Panics
    /// For any other site type (Java `IllegalArgumentException`).
    fn table(site_type: ForestSiteType) -> f64 {
        match site_type {
            ForestSiteType::DRY_CONIFEROUS => cal::P_DRY_CONIFEROUS,
            ForestSiteType::FRESH_CONIFEROUS => cal::P_FRESH_CONIFEROUS,
            ForestSiteType::MOIST_CONIFEROUS | ForestSiteType::MOIST_MIXED_CONIFEROUS => cal::P_MOIST_CONIFEROUS,
            ForestSiteType::FRESH_MIXED_CONIFEROUS => cal::P_FRESH_MIXED_CONIFEROUS,
            ForestSiteType::FRESH_MIXED_BROADLEAVED => cal::P_FRESH_MIXED_BROADLEAVED,
            ForestSiteType::MOIST_MIXED_BROADLEAVED => cal::P_MOIST_MIXED_BROADLEAVED,
            ForestSiteType::FRESH_BROADLEAVED => cal::P_FRESH_BROADLEAVED,
            ForestSiteType::MOIST_BROADLEAVED => cal::P_MOIST_BROADLEAVED,
            _ => panic!("not a zonal dry, fresh or moist site type: {}", site_type.name()),
        }
    }

    /// P_forest in the mountains: from P_FOOTHILLS below P_MOUNTAIN_H_FROM m to P_MONTANE_BEECH at P_MOUNTAIN_H_TO m
    /// and P_MONTANE_SPRUCE above the upper montane belt, the altitude jittered by ±P_MOUNTAIN_H_JITTER m (layer 13).
    fn mountain(&self, c: &Column) -> f64 {
        let h = c.H + cal::P_MOUNTAIN_H_JITTER * self.context(c, 13, cal::P_EDGE_SHIFT_WAVELENGTH);
        let p = noise::lerp(
            noise::smoothstep(cal::P_MOUNTAIN_H_FROM, cal::P_MOUNTAIN_H_TO, h),
            cal::P_FOOTHILLS,
            cal::P_MONTANE_BEECH,
        );
        noise::lerp(
            noise::smoothstep(altitudinal_belts::UPPER_MONTANE - 100.0, altitudinal_belts::UPPER_MONTANE + 100.0, h),
            p,
            cal::P_MONTANE_SPRUCE,
        )
    }

    /// DGW for the blends (Moisture::dgw_for_blend) jittered by ±(P_DGW_JITTER + the rise over P_EDGE_SHIFT_K m), layer 1.
    fn jittered_dgw(&self, c: &Column) -> f64 {
        Moisture::dgw_for_blend(c) + self.shift(c, cal::P_DGW_JITTER, 1)
    }

    /// Alder carr: P_ALDER_CARR on peat; on mineral ground the P_forest of dry land.
    fn alder_carr(&self, c: &Column) -> f64 {
        if c.substrate == Substrate::PEAT {
            return cal::P_ALDER_CARR;
        }
        self.dry_land(c)
    }

    /// Context of a dry-land site: steep slopes, valley sides, end moraines and inland dunes move P_forest towards
    /// P_STEEP by the steepness 0–1; the valley side grows with the incision and is broken into stretches by noise.
    fn with_context(&self, c: &Column, p: f64, fertile: f64, dune_height: f64) -> f64 {
        let gameplay = c.classifier.gameplay;
        let mut steep = noise::smoothstep(
            if gameplay { cal::P_SLOPE_FROM_GAMEPLAY } else { cal::P_SLOPE_FROM },
            if gameplay { cal::P_SLOPE_TO_GAMEPLAY } else { cal::P_SLOPE_TO },
            c.slope,
        );
        if c.t.has(Landform::END_MORAINE) {
            steep = jmath::max(steep, cal::P_MORAINE_DUNE);
        }
        // Inland dunes by the dune height, read at the moved point.
        let dunes = noise::smoothstep(cal::P_DUNE_FROM, cal::P_DUNE_TO, dune_height)
            * noise::smoothstep(0.35, 0.65, c.w_outwash_plain);
        steep = jmath::max(steep, dunes * cal::P_MORAINE_DUNE);
        if fertile > 0.0 && c.w.stream_order > 0 && !c.on_valley_floor() && !c.s.has_water() {
            let wide = self.rise(c, cal::P_EDGE_WIDTH_K);
            let incision = c.t.raw_surface - c.H + self.shift(c, cal::P_VALLEY_INCISION_JITTER, 2);
            let side =
                noise::smoothstep(cal::P_VALLEY_INCISION_FROM - wide, cal::P_VALLEY_INCISION_TO + wide, incision);
            if side > 0.0 {
                let q = noise_quantile(self.context(c, 3, cal::P_VALLEY_SIDE_BREAK_WAVELENGTH));
                let stretch = noise::smoothstep(
                    1.0 - cal::P_VALLEY_SIDE_STRETCHES - cal::P_VALLEY_SIDE_BREAK_BLEND,
                    1.0 - cal::P_VALLEY_SIDE_STRETCHES + cal::P_VALLEY_SIDE_BREAK_BLEND,
                    q,
                );
                steep = jmath::max(
                    steep,
                    fertile * side * stretch * (if gameplay { cal::P_VALLEY_SIDE_GAMEPLAY } else { cal::P_VALLEY_SIDE }),
                );
            }
        }
        if p < cal::P_STEEP { p + (cal::P_STEEP - p) * steep } else { p }
    }

    /// Floor margin: above the floor of a valley with a watercourse, dry land P_forest rises from P_FLOOR_MARGIN
    /// (fertile) or P_FLOOR_MARGIN_POOR (poor) to its own value, the start moved up the side (layer 14); only in a valley.
    fn floor_margin(&self, c: &Column, p: f64, fertile: f64) -> f64 {
        let target = noise::lerp(fertile, cal::P_FLOOR_MARGIN_POOR, cal::P_FLOOR_MARGIN);
        if c.w.stream_order <= 0 || c.w.soft_channel_level.is_nan() || p <= target {
            return p;
        }
        let valley = noise::smoothstep(
            cal::P_FLOOR_MARGIN_INCISION_FROM,
            cal::P_FLOOR_MARGIN_INCISION_TO,
            c.t.raw_surface - c.H,
        );
        if valley <= 0.0 {
            return p;
        }
        // The shift only moves the margin up the side (0 to its amplitude), so the ramp always starts at the floor.
        let up = (cal::P_FLOOR_MARGIN_JITTER + self.rise(c, cal::P_FLOOR_MARGIN_SHIFT_K))
            * 0.5
            * (1.0 + self.context(c, 14, cal::P_EDGE_SHIFT_WAVELENGTH));
        let above = c.H - c.w.soft_channel_level - cal::FLOOR_H - up;
        let w = noise::smoothstep(0.0, cal::P_FLOOR_MARGIN_H + self.rise(c, cal::P_FLOOR_MARGIN_WIDTH_K), above);
        noise::lerp(valley * (1.0 - w), p, target)
    }

    /// Gray alder forest (§4.5): the strip by the stream always stays; beyond it P_forest falls to P_GRAY_ALDER over
    /// D_GRAY_ALDER_RAMP strip widths, and towards meadows on wide floors low down.
    fn gray_alder(c: &Column) -> f64 {
        let w = if c.w.channel_width.is_nan() { 0.0 } else { c.w.channel_width };
        let strip = jmath::clamp(
            cal::D_GRAY_ALDER_STRIP_W * w,
            cal::D_GRAY_ALDER_STRIP_MIN_K * c.k,
            cal::D_GRAY_ALDER_STRIP_MAX_K * c.k,
        ) * c.jitter();
        let dist = jmath::max(0.0, c.w.channel_dist);
        if dist <= strip {
            return 1.0;
        }
        let half = if c.w.floor_half_width.is_nan() { 0.0 } else { c.w.floor_half_width };
        let meadow = noise::smoothstep(0.35, 0.65, half / (cal::D_STREAM_MEADOW_FLOOR_K * c.k))
            * (1.0 - noise::smoothstep(cal::D_STREAM_MEADOW_H - 50.0, cal::D_STREAM_MEADOW_H + 50.0, c.H));
        let beyond = noise::lerp(meadow, cal::P_GRAY_ALDER, 0.0);
        noise::lerp(noise::smoothstep(strip, strip * (1.0 + cal::D_GRAY_ALDER_RAMP), dist), 1.0, beyond)
    }

    /// Non-forest biome for an unforested site (§2.2, column D); the variant thresholds jitter (round 1 of the S8 review).
    pub(crate) fn non_forest(&self, c: &Column, biome: HabitatBiome, site_type: ForestSiteType) -> HabitatBiome {
        let q = c.variant(3);
        match biome {
            HabitatBiome::WILLOW_POPLAR_FOREST | HabitatBiome::ASH_ALDER_FOREST | HabitatBiome::GRAY_ALDER_FOREST => {
                return HabitatBiome::WET_MEADOW;
            }
            HabitatBiome::ELM_ASH_FOREST => {
                return if self.below(c, q, cal::D_RIPARIAN_MEADOW, 4) {
                    HabitatBiome::WET_MEADOW
                } else {
                    HabitatBiome::ARABLE_LAND
                };
            }
            HabitatBiome::ALDER_CARR => {
                return if self.below(c, q, cal::D_ALDER_CARR_MEADOW, 5) { HabitatBiome::WET_MEADOW } else { HabitatBiome::FEN };
            }
            HabitatBiome::COASTAL_PINE_FOREST => return HabitatBiome::GRAY_DUNE,
            HabitatBiome::MONTANE_BEECH_FOREST | HabitatBiome::MONTANE_SPRUCE_FOREST | HabitatBiome::UPLAND_FIR_FOREST => {
                return HabitatBiome::HAY_MEADOW;
            }
            _ => {}
        }
        match site_type {
            ForestSiteType::DRY_CONIFEROUS => HabitatBiome::HEATH,
            ForestSiteType::FRESH_CONIFEROUS => {
                if self.below(c, q, cal::D_PINE_ARABLE, 6) {
                    HabitatBiome::ARABLE_LAND
                } else {
                    HabitatBiome::HEATH
                }
            }
            ForestSiteType::MOIST_CONIFEROUS | ForestSiteType::MOIST_MIXED_CONIFEROUS => {
                if self.below(c, q, cal::D_PINE_ARABLE, 6) {
                    HabitatBiome::WET_MEADOW
                } else {
                    HabitatBiome::ARABLE_LAND
                }
            }
            ForestSiteType::BOGGY_CONIFEROUS | ForestSiteType::BOGGY_MIXED_CONIFEROUS => HabitatBiome::RAISED_BOG,
            ForestSiteType::MOIST_BROADLEAVED
            | ForestSiteType::MOIST_MIXED_BROADLEAVED
            | ForestSiteType::BOGGY_MIXED_BROADLEAVED
            | ForestSiteType::ALDER_SWAMP => {
                if self.below(c, q, cal::D_MOIST_MEADOW, 10) {
                    HabitatBiome::WET_MEADOW
                } else {
                    HabitatBiome::ARABLE_LAND
                }
            }
            _ => {
                if self.arable(c) {
                    HabitatBiome::ARABLE_LAND
                } else {
                    HabitatBiome::HAY_MEADOW
                }
            }
        }
    }

    /// Arable land rather than hay meadow on an unforested fertile site: the parcel noise, with fewer fields on slopes.
    fn arable(&self, c: &Column) -> bool {
        let limit = (if c.classifier.gameplay { cal::D_ARABLE_SLOPE_GAMEPLAY } else { cal::D_ARABLE_SLOPE })
            + cal::D_ARABLE_SLOPE_JITTER * self.context(c, 7, cal::D_ARABLE_SLOPE_JITTER_WAVELENGTH);
        self.below(
            c,
            noise_quantile(self.context(c, 8, cal::D_PARCEL_WAVELENGTH)),
            if c.slope < limit { cal::D_ARABLE } else { cal::D_ARABLE_STEEP },
            9,
        )
    }
}
