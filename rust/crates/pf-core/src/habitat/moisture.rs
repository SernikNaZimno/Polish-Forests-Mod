//! `Moisture`: site moisture from the depth to groundwater (DGW, §3.3, ecology report §0.2):
//! GW = min(sBar − g_type; L_w + i·r), DGW = clamp(H − GW; 0; 12).

use super::calibration as cal;
use super::habitat_classifier::Column;
use crate::jmath;
use crate::landscape::{Landform, StandingWaterKind, Substrate, NO_WATER};
use crate::noise;

crate::landscape::types::java_enum!(
    /// Site moisture class.
    Moisture { DRY, FRESH, MOIST, BOGGY }
);

impl Moisture {
    /// DGW of a column (m). L_w and r are the water level (+0.3 m) and the distance to water (channel, standing water,
    /// sea) at 1:1 scale (r / k, Z7); i is the water table gradient (flysch, sand at B/BM, till otherwise). Peat gives
    /// 0, a shore on mud ≤ 0.2; perched water on till caps DGW in terrain hollows.
    pub(crate) fn dgw(c: &Column) -> f64 {
        Self::dgw_with(c, false)
    }

    /// DGW for the P_forest blends of the PRESENT_DAY mask (round 2 of the S8 review): the perched water caps grow
    /// continuously with the concavity instead of stepping.
    pub(crate) fn dgw_for_blend(c: &Column) -> f64 {
        Self::dgw_with(c, true)
    }

    fn dgw_with(c: &Column, soft_perched: bool) -> f64 {
        let t = c.t;
        let w = c.w;
        let sub = c.substrate;
        if sub == Substrate::PEAT {
            return 0.0;
        }
        let g = c.w_outwash_plain * cal::G_OUTWASH_PLAIN
            + c.w_coastland * cal::G_COASTLAND
            + c.w_old_glacial_plain * cal::G_OLD_GLACIAL_PLAIN
            + c.w_moraine_plateau * cal::G_MORAINE_PLATEAU
            + c.w_foothills * cal::G_FOOTHILLS
            + c.w_beskids * cal::G_BESKIDS;
        let mut gw = t.s_bar - g;
        let i = if c.w_mountains > 0.5 {
            cal::I_FLYSCH
        } else if c.sandy() {
            cal::I_SAND
        } else {
            cal::I_TILL
        };
        // Watercourses and standing water act in valleys and hollows (terrain incision), always on the floor.
        let penalty = if c.on_valley_floor() {
            0.0
        } else {
            cal::OUTSIDE_VALLEY_PENALTY
                * (1.0 - noise::smoothstep(cal::INCISION_FROM, cal::INCISION_TO, t.raw_surface - c.H))
        };
        if w.stream_order > 0 && w.channel_dist.is_finite() && !w.soft_channel_level.is_nan() {
            // The model floor lies at least 1.2 m above its channel's water level.
            let water_level = jmath::min(w.soft_channel_level, c.H - cal::FLOOR_ABOVE_WATER_LEVEL);
            gw = jmath::min(
                gw,
                water_level + cal::WATER_LEVEL_OFFSET + i * jmath::max(0.0, w.channel_dist) / c.k + penalty,
            );
        }
        // Oxbow lakes are skipped (their rings produced rectangular patches in DGW).
        if w.s.is_finite() && w.shore_level != NO_WATER && w.standing_water_kind != StandingWaterKind::OXBOW_LAKE {
            gw = jmath::min(
                gw,
                w.shore_level as f64 + cal::WATER_LEVEL_OFFSET + i * jmath::max(0.0, w.s) / c.k + penalty,
            );
        }
        // The sea without a range cutoff.
        gw = jmath::min(gw, cal::WATER_LEVEL_OFFSET + i * jmath::max(0.0, t.coast_d) / c.k);
        let mut d = jmath::clamp(c.H - gw, 0.0, cal::DGW_MAX);
        if sub == Substrate::LAKE_MUD {
            d = jmath::min(d, cal::LAKE_MUD_DGW);
        }
        if sub == Substrate::GLACIAL_TILL && !c.on_valley_floor() {
            let concavity = t.raw_surface - t.s_bar;
            if soft_perched {
                let cap = if concavity >= -1.0 {
                    cal::DGW_MAX
                } else if concavity >= -2.0 {
                    noise::lerp(-1.0 - concavity, cal::DGW_MAX, cal::PERCHED_1_DGW)
                } else {
                    noise::lerp(jmath::clamp((-2.0 - concavity) / 1.5, 0.0, 1.0), cal::PERCHED_1_DGW, cal::PERCHED_2_DGW)
                };
                return jmath::min(d, cap);
            }
            if concavity <= cal::PERCHED_2 {
                d = jmath::min(d, cal::PERCHED_2_DGW);
            } else if concavity <= cal::PERCHED_1 {
                d = jmath::min(d, cal::PERCHED_1_DGW);
            }
        }
        d
    }

    /// Moisture class (§3.3): the DGW band 0.5–0.8 between boggy and moist is decided by patch noise with a wavelength
    /// of ALDER_CARR_PATCH_WAVELENGTH m at both scales.
    pub(crate) fn compute(c: &Column) -> Moisture {
        let d = c.dgw();
        if c.substrate == Substrate::PEAT {
            return Moisture::BOGGY;
        }
        if d <= cal::DGW_BOGGY {
            return Moisture::BOGGY;
        }
        if d <= cal::DGW_MOIST {
            let limit = cal::DGW_BOGGY
                + (cal::DGW_MOIST - cal::DGW_BOGGY) * c.patch_q_at(7, cal::ALDER_CARR_PATCH_WAVELENGTH / c.k);
            return if d <= limit { Moisture::BOGGY } else { Moisture::MOIST };
        }
        if d <= cal::DGW_FRESH {
            return Moisture::MOIST;
        }
        if d > cal::DGW_DRY
            && c.substrate == Substrate::SAND
            && (c.t.has(Landform::INLAND_DUNES) || c.t.dune_height >= cal::DRY_DUNE || c.concavity() > cal::DRY_CONVEXITY)
        {
            return Moisture::DRY;
        }
        Moisture::FRESH
    }
}
