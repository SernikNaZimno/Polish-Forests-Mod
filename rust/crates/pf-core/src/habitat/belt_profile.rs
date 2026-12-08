//! `BeltProfile` (step TT3): the nominal altitudinal belt elevations of a mountain range (m a.s.l., before the aspect
//! and noise correction of `AltitudinalBelts`), the mosaic widths on the borders and the rules of the range. A column
//! blends BESKIDS and TATRA by its Tatra share (`altitudinal_belts::tatra_share`).

use super::altitudinal_belts;

/// Belt profile of a mountain range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeltProfile {
    /// Name of the profile (commands, reports).
    pub id: &'static str,
    /// Lower limit of the lower montane belt (m).
    pub lower_montane: f64,
    /// Lower limit of the upper montane belt (m).
    pub upper_montane: f64,
    /// Timberline: the lower limit of the dwarf pine scrub (m).
    pub timberline: f64,
    /// Lower limit of the alpine grassland (m).
    pub alpine_threshold: f64,
    /// Lower limit of the subnival belt (m); [`BeltProfile::NO_SUBNIVAL`] without one.
    pub subnival_threshold: f64,
    /// Half width of the mosaic on the lower/upper montane border (m; 0: the contour only, as in the Beskids).
    pub montane_ramp: f64,
    /// Half width of the mosaic on the alpine/subnival border (m).
    pub subnival_ramp: f64,
    /// Whether the dwarf pine scrub and the alpine grassland need a large massif (E12).
    pub large_massif_only: bool,
}

impl BeltProfile {
    /// A subnival threshold out of reach of every relief of the world (the Beskids reach about 1725 m).
    pub const NO_SUBNIVAL: f64 = 9_000.0;

    /// The belts of the Beskids (the constants of `AltitudinalBelts` before step TT3).
    pub const BESKIDS: BeltProfile = BeltProfile {
        id: "beskids",
        lower_montane: altitudinal_belts::LOWER_MONTANE,
        upper_montane: altitudinal_belts::UPPER_MONTANE,
        timberline: altitudinal_belts::TIMBERLINE,
        alpine_threshold: altitudinal_belts::ALPINE_THRESHOLD,
        subnival_threshold: Self::NO_SUBNIVAL,
        montane_ramp: 0.0,
        subnival_ramp: 0.0,
        large_massif_only: true,
    };

    /// The belts of the Tatras (TT-f): 700 / 1225 / 1525 / 1800 / 2275 m, mosaics of 30 m and 50 m, no large massif
    /// condition.
    pub const TATRA: BeltProfile = BeltProfile {
        id: "tatra",
        lower_montane: 700.0,
        upper_montane: 1_225.0,
        timberline: 1_525.0,
        alpine_threshold: 1_800.0,
        subnival_threshold: 2_275.0,
        montane_ramp: 30.0,
        subnival_ramp: 50.0,
        large_massif_only: false,
    };

    /// Validating constructor (Java's compact constructor).
    ///
    /// # Panics
    /// When the belts are not in order or a ramp is negative (Java `IllegalArgumentException`).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &'static str,
        lower_montane: f64,
        upper_montane: f64,
        timberline: f64,
        alpine_threshold: f64,
        subnival_threshold: f64,
        montane_ramp: f64,
        subnival_ramp: f64,
        large_massif_only: bool,
    ) -> BeltProfile {
        if !(lower_montane < upper_montane
            && upper_montane < timberline
            && timberline < alpine_threshold
            && alpine_threshold < subnival_threshold)
            || montane_ramp < 0.0
            || subnival_ramp < 0.0
        {
            panic!("belts of the profile {id} not in order");
        }
        BeltProfile {
            id,
            lower_montane,
            upper_montane,
            timberline,
            alpine_threshold,
            subnival_threshold,
            montane_ramp,
            subnival_ramp,
            large_massif_only,
        }
    }

    /// The value of a threshold between the profile values `a` and `b` at share `s` of `b`.
    pub fn blend(a: f64, b: f64, s: f64) -> f64 {
        if s <= 0.0 {
            a
        } else if s >= 1.0 {
            b
        } else {
            a + (b - a) * s
        }
    }
}
