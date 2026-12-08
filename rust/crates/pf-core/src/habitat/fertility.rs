//! `Fertility` (§3.3): B coniferous, BM mixed coniferous, LM mixed broadleaved, L broadleaved. Richness r = 1 −
//! sandiness (a uniform quantile) is cut by cumulative thresholds of the shares blended with the type weights; each
//! threshold jitters with its own noise (FERTILITY_JITTER, step H), sampled only near a threshold.

use super::calibration as cal;
use super::habitat_classifier::Column;
use crate::jmath;
use crate::landscape::{Landform, Substrate};
use crate::noise;

crate::landscape::types::java_enum!(
    /// Site fertility.
    Fertility { OLIGOTROPHIC, OLIGO_MESOTROPHIC, MESOTROPHIC, EUTROPHIC }
);

/// Step TT3: the least richness on the Tatra limestone and dolomite.
pub(crate) const TATRA_CALCAREOUS_FROM: f64 = 0.35;
/// Step TT3: the factor of the richness on the Tatra granite and gneiss.
pub(crate) const TATRA_SILICATE_SCALE: f64 = 0.25;

impl Fertility {
    pub(crate) fn compute(c: &Column) -> Fertility {
        Self::compute_with(c, c.t.has(Landform::INLAND_DUNES))
    }

    /// The class of [`Fertility::compute`] as if the column had no INLAND_DUNES landform (for the PRESENT_DAY forest
    /// mask, round 1 of the S8c review).
    pub(crate) fn without_inland_dunes(c: &Column) -> Fertility {
        Self::compute_with(c, false)
    }

    fn compute_with(c: &Column, inland_dunes: bool) -> Fertility {
        let sub = c.substrate;
        // Inland and coastal dunes (on sand): coniferous.
        let sand_substrate = sub == Substrate::SAND || sub == Substrate::BEACH_SAND;
        if inland_dunes || c.t.has(Landform::COASTAL_DUNES) && sand_substrate || sub == Substrate::BEACH_SAND {
            return Fertility::OLIGOTROPHIC;
        }
        // Alluvium on valley floors: L, except for valleys in sandy regions; the threshold jitters (step H).
        if sub == Substrate::ALLUVIUM {
            let sand = c.w_outwash_plain + c.w_coastland;
            let mut limit = cal::ALLUVIUM_ON_SAND;
            if (sand - limit).abs() < cal::ALLUVIUM_ON_SAND_JITTER {
                limit += cal::ALLUVIUM_ON_SAND_JITTER * c.jitter_noise(20, cal::FERTILITY_JITTER_WAVELENGTH);
            }
            if sand < limit {
                return Fertility::EUTROPHIC;
            }
        }
        let r = Self::richness(c);
        let mut cum = 0.0;
        let mut share = Self::share(c, 0) / 100.0;
        for i in 0..3 {
            cum += share;
            let next = Self::share(c, i + 1) / 100.0;
            // The jitter amplitude: at most half of the shares on both sides, so the thresholds stay ordered.
            let a = jmath::min(cal::FERTILITY_JITTER, 0.5 * jmath::min(share, next));
            let mut limit = cum;
            if a > 0.0 && (r - cum).abs() < a {
                limit = cum + a * c.jitter_noise(12 + i as i32, cal::FERTILITY_JITTER_WAVELENGTH);
            }
            if r < limit {
                return Fertility::of(i);
            }
            share = next;
        }
        Fertility::EUTROPHIC
    }

    /// For the P_forest blends of the PRESENT_DAY mask (round 2 of the S8 review): the class across the nearest jittered
    /// richness threshold within ±`band` of r, with its weight (0.5 at the threshold, 0 at the band edge). Returns the
    /// weight of the other class (0 for none) and the other class (Java writes it into `other[0]`).
    pub(crate) fn blend(c: &Column, band: f64) -> (f64, Option<Fertility>) {
        let mut other = None;
        let sub = c.substrate;
        let sand_substrate = sub == Substrate::SAND || sub == Substrate::BEACH_SAND;
        if c.t.has(Landform::COASTAL_DUNES) && sand_substrate || sub == Substrate::BEACH_SAND {
            return (0.0, other);
        }
        if sub == Substrate::ALLUVIUM
            && (if c.t.has(Landform::INLAND_DUNES) { Self::without_inland_dunes(c) } else { c.fertility() })
                == Fertility::EUTROPHIC
        {
            return (0.0, other);
        }
        let r = Self::richness(c);
        let mut cum = 0.0;
        let mut share = Self::share(c, 0) / 100.0;
        let mut best = 0.0;
        for i in 0..3 {
            cum += share;
            let next = Self::share(c, i + 1) / 100.0;
            let a = jmath::min(cal::FERTILITY_JITTER, 0.5 * jmath::min(share, next));
            if share > 0.0 && next > 0.0 && (r - cum).abs() < a + band {
                let limit =
                    if a > 0.0 { cum + a * c.jitter_noise(12 + i as i32, cal::FERTILITY_JITTER_WAVELENGTH) } else { cum };
                let d = r - limit;
                let w = 0.5 * (1.0 - noise::smoothstep(0.0, band, d.abs()));
                if w > best {
                    best = w;
                    other = Some(Fertility::of(if d < 0.0 { i + 1 } else { i }));
                }
            }
            share = next;
        }
        (best, other)
    }

    /// Richness r of the column: 1 − sandiness (0.5 without it). Step TT3: on the Tatra rocks the rock decides
    /// (limestone fertile, granite poor), growing with the Tatra weight from 0.5 to 0.9.
    pub(crate) fn richness(c: &Column) -> f64 {
        let sandiness = c.t.sandiness;
        let mut r = if sandiness.is_nan() { 0.5 } else { 1.0 - sandiness };
        if let Some(rock) = c.t.rock
            && rock.is_tatra_rock()
        {
            let w = noise::smoothstep(0.5, 0.9, c.t.w_tatra);
            let rich = if rock == Substrate::LIMESTONE || rock == Substrate::DOLOMITE {
                TATRA_CALCAREOUS_FROM + (1.0 - TATRA_CALCAREOUS_FROM) * r
            } else {
                TATRA_SILICATE_SCALE * r
            };
            r += w * (rich - r);
        }
        r
    }

    /// Share of class `i` (0 B … 3 L) in %, blended with the type weights. The coastal belt on till gets the moraine
    /// plateau shares.
    fn share(c: &Column, i: usize) -> f64 {
        let coastland =
            if c.substrate == Substrate::GLACIAL_TILL { &cal::FERTILITY_MORAINE_PLATEAU } else { &cal::FERTILITY_COASTLAND };
        c.w_outwash_plain * cal::FERTILITY_OUTWASH_PLAIN[i]
            + c.w_moraine_plateau * cal::FERTILITY_MORAINE_PLATEAU[i]
            + c.w_old_glacial_plain * cal::FERTILITY_OLD_GLACIAL_PLAIN[i]
            + c.w_coastland * coastland[i]
            + c.w_foothills * cal::FERTILITY_FOOTHILLS[i]
            + c.w_beskids * cal::FERTILITY_BESKIDS[i]
    }
}
