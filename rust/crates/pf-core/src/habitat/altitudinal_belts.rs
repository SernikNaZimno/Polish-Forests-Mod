//! `AltitudinalBelts`: vegetation belts of the Beskids and the Foothills (§5.1, after Babia Gora), the only place with
//! belt elevations.
//!
//! ```text
//! dT                = 40·noise(λ 150k)                                    // m
//! aspectOffset      = slope ≥ 5° ? 50·cos(aspect − 180°) : 0              // S slope +50 m, N slope −50 m
//! lowerMontaneLimit = 550  + aspectOffset + dT
//! upperMontaneLimit = 1150 + aspectOffset + dT
//! timberline        = 1390 + aspectOffset − 60·[RIDGE and slope < 15°] + dT
//! alpineThreshold   = 1650 + aspectOffset + dT
//! largeMassif       = summit within 3 km·mspace > 1470 m (E12)
//! ```
//!
//! Step TT3: the elevations are a [`BeltProfile`]; a column of a Tatra complex blends BESKIDS with TATRA by its Tatra
//! share s = smoothstep(0.3, 0.9, wTatra), with mosaics on the montane (±30·s m) and subnival (±50·s m) borders; from
//! s ≥ 0.5 the large massif condition no longer applies; on the Tatra rock the associations follow the rock.

use super::association::Association;
use super::belt_profile::BeltProfile;
use super::fertility::Fertility;
use super::habitat_biome::HabitatBiome;
use super::habitat_classifier::{self, result, Column};
use super::moisture::Moisture;
use super::zone::Zone;
use crate::landscape::{noise_quantile, Landform, Substrate};
use crate::noise;

/// Nominal belt elevations (m a.s.l.), before the aspect and noise correction.
pub const LOWER_MONTANE: f64 = 550.0;
pub const UPPER_MONTANE: f64 = 1_150.0;
pub const TIMBERLINE: f64 = 1_390.0;
pub const ALPINE_THRESHOLD: f64 = 1_650.0;
/// Highest summit within 3 km·mspace from which a massif has dwarf pine and alpine grassland (E12).
pub const LARGE_MASSIF: f64 = 1_470.0;
/// Threshold shift by aspect (m) and amplitude of the transition noise (m, wavelength 150 m·k).
pub const ASPECT: f64 = 50.0;
/// Aspect applies from this slope (°); below it the terrain is flat.
pub const ASPECT_MIN_SLOPE: f64 = 5.0;
pub const TEMPERATURE_NOISE: f64 = 40.0;
pub const NOISE_WAVELENGTH: f64 = 150.0;
/// Lowering of the timberline on wind-exposed ridges (m) at slopes below 15°.
pub const WINDY_RIDGE: f64 = 60.0;
/// Belt of stunted spruces below the timberline (m): its mean depth.
pub const BORDER_BAND: f64 = 60.0;
/// Ramp of the stunted spruces below the timberline (m, step S8b, rule Z10).
pub const TIMBERLINE_RAMP: f64 = 2.0 * BORDER_BAND;
/// Single stunted spruces above the timberline (m, step S8b).
pub const TIMBERLINE_ABOVE: f64 = 40.0;
/// Wavelength of the noise of the stunted spruce patches (m·k).
pub(crate) const TIMBERLINE_PATCHES: f64 = 40.0;
/// Mosaic of the dwarf pine scrub and the spruce forest at the timberline (m).
pub const KRUMMHOLZ_RAMP: f64 = 40.0;
/// The same mosaic of the alpine grassland and the dwarf pine scrub around the alpine threshold (m).
pub const ALPINE_RAMP: f64 = 50.0;
/// Wavelength of the mosaic noise (m·k, Z9).
pub(crate) const MOSAIC_WAVELENGTH: f64 = 40.0;
/// Largest possible lowering of a threshold (aspect and noise), used to skip the noise low down.
pub const MAX_LOWERING: f64 = ASPECT + TEMPERATURE_NOISE;
/// Lowest elevation at which a large massif changes anything; the model computes `terrain.summit` only from here.
pub const SUMMIT_FROM: f64 = TIMBERLINE - MAX_LOWERING - WINDY_RIDGE - TIMBERLINE_RAMP;
/// Wind-exposed ridge: slope below (°).
pub(crate) const WINDY_RIDGE_SLOPE: f64 = 15.0;
/// Above this elevation in the lower montane belt, N slopes have Abieti-Piceetum (m).
pub(crate) const ABIETI_N: f64 = 900.0;
/// Inversion: valley floors above this elevation with a floor half-width > 30 m·k (m).
pub(crate) const ABIETI_FLOOR: f64 = 700.0;
pub(crate) const ABIETI_FLOOR_K: f64 = 30.0;
/// Foothills: Carpathian beech forest on N slopes above (m).
pub(crate) const FOOTHILLS_BEECH: f64 = 450.0;
/// Oak-hornbeam forest in the foothills on L sites below (m).
pub(crate) const FOOTHILLS_OAK_HORNBEAM: f64 = 400.0;
/// Sycamore ravine forest: slope above (°) on N–E slopes, in the lower part of the slope.
pub(crate) const SYCAMORE_RAVINE_SLOPE: f64 = 30.0;
/// Tall herbs in gullies of the upper montane belt: flysch profile below.
pub(crate) const GULLY_RIDGE: f64 = 0.15;
/// Sycamore ravine forest in the lower part of the slope: flysch profile below.
pub(crate) const SYCAMORE_RAVINE_RIDGE: f64 = 0.5;
/// Sycamore ravine forest on slopes from N to E: aspect at most (°).
pub(crate) const SYCAMORE_RAVINE_ASPECT: f64 = 90.0;

/// Tatra weight from which the belts start to follow the Tatra profile, and the weight of the full profile.
pub(crate) const TATRA_FROM: f64 = 0.3;
pub(crate) const TATRA_TO: f64 = 0.9;

/// Step TT4: depth (m) below the timberline from which the spruce-stone pine forest grows on granite and gneiss.
pub(crate) const STONE_PINE_BELOW: f64 = 125.0;
/// Step TT4: half-width (m) of the stone pine mosaics (Z10).
pub(crate) const STONE_PINE_RAMP: f64 = 40.0;
/// Step TT4: height (m) over the timberline up to which the dwarf pine on granite and gneiss has single stone pines.
pub(crate) const STONE_PINE_ABOVE: f64 = 150.0;
/// Step TT4: least `Column::aspect()` of a larch slope: within 60° of south.
pub(crate) const LARCH_ASPECT: f64 = 0.5;
/// Step TT4: share of the sunny slopes in larch patches, and the patch wavelength (m·k).
pub(crate) const LARCH_SHARE: f64 = 0.45;
pub(crate) const LARCH_PATCHES: f64 = 120.0;

/// Step TT3: snowbeds in north-facing hollows: aspect within this many degrees of north.
pub(crate) const SNOWBED_ASPECT: f64 = 60.0;
/// Step TT3: concavity (m) below which a column is a hollow of a snowbed.
pub(crate) const SNOWBED_CONCAVITY: f64 = 4.0;
/// Step TT3: share of the north-facing hollows in snowbed patches.
pub(crate) const SNOWBED_SHARE: f64 = 0.55;
/// Step TT3: slope (°, in blocks) from which the alpine grassland is a rock grassland (± 5°).
pub(crate) const ROCK_GRASSLAND_SLOPE: f64 = 36.0;

crate::landscape::types::java_enum!(
    /// Belts of a column for the commands (step TT3).
    Belt {
        // Outside the mountain belt.
        NONE,
        FOOTHILLS,
        LOWER_MONTANE,
        UPPER_MONTANE,
        SUBALPINE,
        ALPINE,
        SUBNIVAL,
    }
);

impl Belt {
    /// Lower-case constant name.
    pub fn id(self) -> String {
        self.name().to_ascii_lowercase()
    }
}

/// Nominal upper montane belt (no correction): terrain description, commands, M1 biome source.
pub fn is_upper_montane(meters: f64) -> bool {
    meters >= UPPER_MONTANE
}

/// Threshold shift: aspect and noise (m).
pub(crate) fn correction(c: &Column) -> f64 {
    let d_t = TEMPERATURE_NOISE * c.classifier.belts.at(c.x, c.z, NOISE_WAVELENGTH * c.k);
    ASPECT * c.aspect() + d_t
}

/// Upper limit of the lower montane belt in a column (m), with aspect and noise.
pub(crate) fn upper_montane_limit(c: &Column) -> f64 {
    UPPER_MONTANE + correction(c)
}

/// Large massif: a summit within 3 km·mspace above LARGE_MASSIF (E12).
pub(crate) fn large_massif(c: &Column) -> bool {
    c.t.summit > LARGE_MASSIF
}

/// Step TT3: the Tatra weight smoothed to the share of the TATRA profile: 0 up to TATRA_FROM, 1 from TATRA_TO.
pub(crate) fn tatra_share(c: &Column) -> f64 {
    let w = c.t.w_tatra;
    if w <= TATRA_FROM { 0.0 } else { noise::smoothstep(TATRA_FROM, TATRA_TO, w) }
}

/// Classifier step 4: belts in the mountain belt (wFoothills + wBeskids > 0.5); `result::NONE` outside it and low
/// down. Step TT3: the thresholds blend the BESKIDS and TATRA profiles by [`tatra_share`].
pub(crate) fn classify(c: &Column) -> i32 {
    if c.w_mountains <= 0.5 {
        return result::NONE;
    }
    let h = c.H;
    let corr = correction(c);
    let s = tatra_share(c);
    let tatra = BeltProfile::TATRA;
    let rock: Option<Substrate> = if s > 0.0 { c.t.rock } else { None };
    let tatra_rock = rock.is_some_and(|r| r.is_tatra_rock());
    let large = large_massif(c) || s >= 0.5;
    let on_ridge = c.t.has(Landform::RIDGE);
    if s > 0.0 {
        let subnival = BeltProfile::blend(BeltProfile::NO_SUBNIVAL, tatra.subnival_threshold, s) + corr;
        let ramp = BeltProfile::blend(0.0, tatra.subnival_ramp, s);
        if above(c, h, subnival, ramp, 1) {
            return result::of(Some(HabitatBiome::SUBNIVAL_ROCKS), Zone::NONE, Association::TYPICAL);
        }
    }
    let alpine = BeltProfile::blend(ALPINE_THRESHOLD, tatra.alpine_threshold, s) + corr;
    if large
        && h >= alpine - ALPINE_RAMP
        && (h >= alpine + ALPINE_RAMP || mosaic(c, true) < 0.5 + (h - alpine) / (2.0 * ALPINE_RAMP))
    {
        return result::of(
            Some(HabitatBiome::ALPINE_GRASSLAND),
            Zone::NONE,
            if tatra_rock { alpine_association(c, rock) } else { Association::TYPICAL },
        );
    }
    let limit = BeltProfile::blend(TIMBERLINE, tatra.timberline, s) + corr
        - (if on_ridge && c.slope < WINDY_RIDGE_SLOPE { WINDY_RIDGE } else { 0.0 });
    if large
        && h >= limit - KRUMMHOLZ_RAMP
        && (h >= limit + KRUMMHOLZ_RAMP || mosaic(c, false) < 0.5 + (h - limit) / (2.0 * KRUMMHOLZ_RAMP))
    {
        // Stunted spruces among the dwarf pines: all of them at the lowest patches, half at the timberline, none at
        // TIMBERLINE_ABOVE over it.
        let s0 = if h < limit + TIMBERLINE_ABOVE && timberline_patch(c) > 0.5 + 0.5 * (h - limit) / TIMBERLINE_ABOVE {
            Zone::TIMBERLINE
        } else {
            Zone::NONE
        };
        // Step TT4: the lower part of the dwarf pine on granite and gneiss has single stone pines (layer 7 mosaic).
        let z = if tatra_rock && crystalline(rock) && !above(c, h, limit + STONE_PINE_ABOVE, STONE_PINE_RAMP, 7) {
            Association::PINO_CEMBRAE_PICEETUM
        } else {
            Association::TYPICAL
        };
        return result::of(Some(HabitatBiome::DWARF_PINE_SCRUB), s0, z);
    }
    let upper = BeltProfile::blend(UPPER_MONTANE, tatra.upper_montane, s) + corr;
    if above(c, h, upper, BeltProfile::blend(0.0, tatra.montane_ramp, s), 2) {
        let s0 = if large && h >= limit - TIMBERLINE_RAMP && timberline_patch(c) > (limit - h) / TIMBERLINE_RAMP {
            Zone::TIMBERLINE
        } else {
            Zone::NONE
        };
        let z = if tatra_rock {
            // Step TT3: gullies tall herbs, limestone Polysticho-Piceetum. Step TT4: on granite and gneiss the
            // spruce-stone pine forest in the upper part of the belt, below it the larch on the sunny slopes.
            if c.t.has(Landform::GULLY) {
                Association::GULLY_TALL_HERBS
            } else if rock == Some(Substrate::LIMESTONE) || rock == Some(Substrate::DOLOMITE) {
                Association::POLYSTICHO_PICEETUM
            } else if !crystalline(rock) {
                Association::TYPICAL
            } else if stone_pine(c, h, limit) {
                Association::PINO_CEMBRAE_PICEETUM
            } else if larch_slope(c) {
                Association::LARCH_SLOPE
            } else {
                Association::TYPICAL
            }
        } else {
            let p0 = c.t.ridge_profile;
            if !p0.is_nan() && p0 < GULLY_RIDGE { Association::GULLY_TALL_HERBS } else { Association::TYPICAL }
        };
        return result::of(Some(HabitatBiome::MONTANE_SPRUCE_FOREST), s0, z);
    }
    let t = c.fertility();
    let poor = t == Fertility::OLIGOTROPHIC || t == Fertility::OLIGO_MESOTROPHIC;
    let aspect_offset = c.aspect();
    if h >= BeltProfile::blend(LOWER_MONTANE, tatra.lower_montane, s) + corr {
        if tatra_rock {
            // Step TT4: the fir-spruce forest of the granite and gneiss with larch on the sunny slopes.
            if crystalline(rock) && larch_slope(c) {
                return result::of(Some(HabitatBiome::MONTANE_SPRUCE_FOREST), Zone::NONE, Association::LARCH_SLOPE);
            }
            return tatra_forest(rock, poor);
        }
        let abieti = on_ridge && poor
            || aspect_offset < 0.0 && h > ABIETI_N
            || c.on_valley_floor() && h > ABIETI_FLOOR && c.w.floor_half_width > ABIETI_FLOOR_K * c.k;
        if abieti {
            return result::of(Some(HabitatBiome::MONTANE_SPRUCE_FOREST), Zone::NONE, Association::ABIETI_PICEETUM);
        }
        return result::of(Some(HabitatBiome::MONTANE_BEECH_FOREST), Zone::NONE, beech_association(c, poor));
    }
    if c.w_foothills > c.w_beskids && aspect_offset < 0.0 && h > FOOTHILLS_BEECH {
        return result::of(Some(HabitatBiome::MONTANE_BEECH_FOREST), Zone::NONE, beech_association(c, poor));
    }
    if t == Fertility::EUTROPHIC && h < FOOTHILLS_OAK_HORNBEAM {
        return result::of(Some(HabitatBiome::OAK_HORNBEAM_FOREST), Zone::NONE, Association::TYPICAL);
    }
    if habitat_classifier::fir_forest(c, t) && c.moisture() != Moisture::BOGGY {
        return result::of(Some(HabitatBiome::UPLAND_FIR_FOREST), Zone::NONE, Association::TYPICAL);
    }
    result::NONE
}

/// Whether the column at elevation `h` lies in the belt above the border `limit` (m, corrected): with a ramp of 0 the
/// contour itself (the Beskids), else a mosaic of the Tatra mosaic noise (`layer` separates the borders; step TT3).
pub(crate) fn above(c: &Column, h: f64, limit: f64, ramp: f64, layer: i32) -> bool {
    if ramp <= 0.0 {
        return h >= limit;
    }
    h >= limit - ramp && (h >= limit + ramp || tatra_mosaic(c, layer) < 0.5 + (h - limit) / (2.0 * ramp))
}

/// Step TT3: the lower montane belt of the Tatras by the rock: on limestone and dolomite the Carpathian beech forest
/// with fir (acidophilous on poor sites), on granite and gneiss the fir-spruce forest (Abieti-Piceetum).
pub(crate) fn tatra_forest(rock: Option<Substrate>, poor: bool) -> i32 {
    if rock == Some(Substrate::LIMESTONE) || rock == Some(Substrate::DOLOMITE) {
        return result::of(
            Some(HabitatBiome::MONTANE_BEECH_FOREST),
            Zone::NONE,
            if poor { Association::ACIDOPHILOUS } else { Association::TYPICAL },
        );
    }
    result::of(Some(HabitatBiome::MONTANE_SPRUCE_FOREST), Zone::NONE, Association::ABIETI_PICEETUM)
}

/// Step TT4: the crystalline rocks of the Tatras, granite and gneiss.
pub(crate) fn crystalline(rock: Option<Substrate>) -> bool {
    rock == Some(Substrate::GRANITE) || rock == Some(Substrate::CRYSTALLINE)
}

/// Step TT4: whether a column of the upper montane belt lies in the spruce-stone pine forest: from STONE_PINE_BELOW m
/// below the timberline up, the border a mosaic of the Tatra noise (layer 5) STONE_PINE_RAMP m to each side.
pub(crate) fn stone_pine(c: &Column, h: f64, limit: f64) -> bool {
    let from = limit - STONE_PINE_BELOW;
    h >= from - STONE_PINE_RAMP
        && (h >= from + STONE_PINE_RAMP || tatra_mosaic(c, 5) < 0.5 + (h - from) / (2.0 * STONE_PINE_RAMP))
}

/// Step TT4: whether a column of the Tatra regiel lies in a larch patch: a sunny slope and a patch of the Tatra noise
/// (layer 6, LARCH_PATCHES m·k) with the share LARCH_SHARE.
pub(crate) fn larch_slope(c: &Column) -> bool {
    c.aspect() > LARCH_ASPECT && tatra_patch(c, 6, LARCH_PATCHES) < LARCH_SHARE
}

/// Step TT3: the alpine grassland of the Tatras by the site: snowbeds in north-facing hollows, rock grasslands on
/// steep slopes and pinnacles, elsewhere the silicate or calcareous grassland of the rock.
pub(crate) fn alpine_association(c: &Column, rock: Option<Substrate>) -> Association {
    let e = c.t.aspect;
    let north = !e.is_nan() && (e < SNOWBED_ASPECT || e > 360.0 - SNOWBED_ASPECT);
    let hollow = (c.t.landform_bits & (Landform::CIRQUE.bit() | Landform::GULLY.bit())) != 0
        || c.concavity() < -SNOWBED_CONCAVITY;
    if north && hollow && tatra_patch(c, 3, 40.0) < SNOWBED_SHARE {
        return Association::SNOWBED;
    }
    if c.t.has(Landform::PINNACLE) || c.block_slope() > ROCK_GRASSLAND_SLOPE + 5.0 * tatra_noise(c, 4, 60.0) {
        return Association::ROCK_GRASSLAND;
    }
    if rock == Some(Substrate::LIMESTONE) || rock == Some(Substrate::DOLOMITE) {
        Association::ALPINE_CALCAREOUS
    } else {
        Association::ALPINE_SILICATE
    }
}

/// Step TT3: uniform value 0–1 of the Tatra mosaic noise at the column (wavelength MOSAIC_WAVELENGTH m·k).
pub(crate) fn tatra_mosaic(c: &Column, layer: i32) -> f64 {
    tatra_patch(c, layer, MOSAIC_WAVELENGTH)
}

/// Step TT3: quantile 0–1 of the Tatra noise (`habitat.tatra.mosaic`) at the wavelength (m·k), by layer.
pub(crate) fn tatra_patch(c: &Column, layer: i32, wavelength: f64) -> f64 {
    noise_quantile(tatra_noise(c, layer, wavelength))
}

/// Step TT3: the Tatra noise in [−1, 1] at the wavelength (m·k), by layer.
pub(crate) fn tatra_noise(c: &Column, layer: i32, wavelength: f64) -> f64 {
    c.classifier.tatra.at(c.x + 1_259.0 * layer as f64, c.z - 2_087.0 * layer as f64, wavelength * c.k)
}

/// Step TT3: the belt of the column by the thresholds of its profile with the aspect and noise correction (the middle
/// of each mosaic; the dwarf pine and the alpine grassland of the Beskids only on a large massif).
pub(crate) fn belt(c: &Column) -> Belt {
    if c.w_mountains <= 0.5 {
        return Belt::NONE;
    }
    let h = c.H;
    let corr = correction(c);
    let s = tatra_share(c);
    let b = BeltProfile::TATRA;
    let large = large_massif(c) || s >= 0.5;
    if h >= BeltProfile::blend(BeltProfile::NO_SUBNIVAL, b.subnival_threshold, s) + corr {
        return Belt::SUBNIVAL;
    }
    if large && h >= BeltProfile::blend(ALPINE_THRESHOLD, b.alpine_threshold, s) + corr {
        return Belt::ALPINE;
    }
    if large && h >= BeltProfile::blend(TIMBERLINE, b.timberline, s) + corr {
        return Belt::SUBALPINE;
    }
    if h >= BeltProfile::blend(UPPER_MONTANE, b.upper_montane, s) + corr {
        return Belt::UPPER_MONTANE;
    }
    if h >= BeltProfile::blend(LOWER_MONTANE, b.lower_montane, s) + corr { Belt::LOWER_MONTANE } else { Belt::FOOTHILLS }
}

/// Step TT3: the profile of the column (`beskids`, `tatra`, or `blend` on the foot of the Tatras).
pub(crate) fn profile(c: &Column) -> &'static str {
    let s = tatra_share(c);
    if s <= 0.0 {
        BeltProfile::BESKIDS.id
    } else if s >= 1.0 {
        BeltProfile::TATRA.id
    } else {
        "blend"
    }
}

/// Uniform value 0–1 of the patch noise of the stunted spruces at the column (step S8b).
pub(crate) fn timberline_patch(c: &Column) -> f64 {
    noise_quantile(c.classifier.timberline.at(c.x, c.z, TIMBERLINE_PATCHES * c.k))
}

/// Uniform value 0–1 of the mosaic noise at the column; the alpine border reads it at shifted coordinates.
pub(crate) fn mosaic(c: &Column, alpine: bool) -> f64 {
    let dx = if alpine { 911.0 } else { 0.0 };
    let dz = if alpine { -1_733.0 } else { 0.0 };
    noise_quantile(c.classifier.timberline_mosaic.at(c.x + dx, c.z + dz, MOSAIC_WAVELENGTH * c.k))
}

/// Sycamore ravine forest on steep N–E slopes in the lower part of the slope, acidophilous form on poor sites.
fn beech_association(c: &Column, poor: bool) -> Association {
    let e = c.t.aspect;
    let p0 = c.t.ridge_profile;
    if c.slope > SYCAMORE_RAVINE_SLOPE
        && !e.is_nan()
        && e <= SYCAMORE_RAVINE_ASPECT
        && !p0.is_nan()
        && p0 < SYCAMORE_RAVINE_RIDGE
    {
        return Association::SYCAMORE_RAVINE_FOREST;
    }
    if poor { Association::ACIDOPHILOUS } else { Association::TYPICAL }
}
