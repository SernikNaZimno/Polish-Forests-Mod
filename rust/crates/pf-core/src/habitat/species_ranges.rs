//! `SpeciesRanges` (§9, ecology report §5.1): species ranges as hard thresholds on the regional fields O (oceanicity)
//! and P (mountain influence) at the level of the biome and the habitat flags.

use super::altitudinal_belts;
use super::association::Association;
use super::calibration as cal;
use super::fertility::Fertility;
use super::forest_site_type::ForestSiteType;
use super::habitat_classifier::Column;
use super::species::Species;

/// Beech: O ≥ 0.40 or P ≥ 0.40 (no elevation or site conditions).
pub fn beech(o: f64, p: f64) -> bool {
    o >= cal::BEECH_O || p >= cal::BEECH_P
}

/// Beech on a site: within range, H up to the upper limit of the lower montane belt, not on Bs, Bb, Ol or Lł.
pub fn beech_on_site(o: f64, p: f64, h: f64, upper_montane_limit: f64, site_type: ForestSiteType) -> bool {
    beech(o, p)
        && h < upper_montane_limit
        && site_type != ForestSiteType::DRY_CONIFEROUS
        && site_type != ForestSiteType::BOGGY_CONIFEROUS
        && site_type != ForestSiteType::ALDER_SWAMP
        && site_type != ForestSiteType::RIPARIAN
}

/// Fir: P ≥ 0.50, H ≤ 1250 m, not on Bs, Bb, Ol (`site_type` `None`: no site condition).
pub fn fir(p: f64, h: f64, site_type: Option<ForestSiteType>) -> bool {
    p >= cal::FIR_P
        && h <= cal::FIR_H
        && match site_type {
            None => true,
            Some(s) => {
                s != ForestSiteType::DRY_CONIFEROUS && s != ForestSiteType::BOGGY_CONIFEROUS && s != ForestSiteType::ALDER_SWAMP
            }
        }
}

/// Native spruce: O < 0.30 or P ≥ 0.50.
pub fn spruce(o: f64, p: f64) -> bool {
    o < cal::SPRUCE_O || p >= cal::SPRUCE_P
}

/// Hornbeam: H ≤ 600 m (≤ 700 m on S slopes, `aspect` > 0), only on L and LM sites.
pub fn hornbeam(h: f64, aspect: f64, t: Fertility) -> bool {
    let max = if aspect > 0.0 { cal::HORNBEAM_H_S } else { cal::HORNBEAM_H };
    h <= max && (t == Fertility::EUTROPHIC || t == Fertility::MESOTROPHIC)
}

/// Gray alder: P ≥ 0.50 or O < 0.30.
pub fn gray_alder(o: f64, p: f64) -> bool {
    p >= cal::GRAY_ALDER_P || o < cal::GRAY_ALDER_O
}

/// Sessile oak: O ≥ 0.35 or P ≥ 0.40; H ≤ 600 m.
pub fn sessile_oak(o: f64, p: f64, h: f64) -> bool {
    (o >= cal::SESSILE_OAK_O || p >= cal::SESSILE_OAK_P) && h <= cal::SESSILE_OAK_H
}

/// Larch: 0.50 ≤ P < 0.80 and H 250–650 m.
pub fn larch(p: f64, h: f64) -> bool {
    p >= cal::LARCH_P_FROM && p < cal::LARCH_P_TO && h >= cal::LARCH_H_FROM && h <= cal::LARCH_H_TO
}

/// Step TT4: the species of the Tatras only (the Swiss stone pine).
pub const TATRA_ONLY: &[Species] = &[Species::STONE_PINE];
/// Step TT4: the associations of the stone pine and the larch, given only on the Tatra granite and gneiss.
pub const TATRA_ASSOCIATIONS: &[Association] = &[Association::PINO_CEMBRAE_PICEETUM, Association::LARCH_SLOPE];

/// Step TT4: whether a species grows only in the Tatras.
pub fn tatra_only(species: Species) -> bool {
    TATRA_ONLY.contains(&species)
}

/// Ivy: O ≥ 0.45 or P ≥ 0.50.
pub fn ivy(o: f64, p: f64) -> bool {
    o >= cal::IVY_O || p >= cal::IVY_P
}

/// Yew: O ≥ 0.6 or P ≥ 0.6.
pub fn yew(o: f64, p: f64) -> bool {
    o >= cal::YEW_O || p >= cal::YEW_P
}

/// BEECH, FIR, SPRUCE and HORNBEAM flags of the habitat code for a column and its site type.
pub(crate) fn flags(c: &Column, site_type: ForestSiteType) -> i32 {
    let mut f = 0;
    // The montane belt limit evaluates noise only up high (below about 1060 m it cannot be crossed).
    let belt = if c.H < altitudinal_belts::UPPER_MONTANE - altitudinal_belts::MAX_LOWERING {
        f64::INFINITY
    } else {
        altitudinal_belts::upper_montane_limit(c)
    };
    if beech_on_site(c.O, c.P, c.H, belt, site_type) {
        f |= Species::FLAG_BEECH;
    }
    if fir(c.P, c.H, Some(site_type)) {
        f |= Species::FLAG_FIR;
    }
    if spruce(c.O, c.P) {
        f |= Species::FLAG_SPRUCE;
    }
    if hornbeam(c.H, c.aspect(), c.fertility()) {
        f |= Species::FLAG_HORNBEAM;
    }
    f
}
