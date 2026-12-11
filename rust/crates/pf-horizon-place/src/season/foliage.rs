//! The foliage color curves of the species (Java `FoliageCurve`, step V7, decision B6 (a)): the color of a leaf at a
//! color step, computed from the raw foliage color of the biome blend (the biome color without a seasonal overlay).
//!
//! A broadleaf curve is a cyclic list of keys (position in color steps from 1 March, a target color and the weight of
//! the target over the biome color); between two keys the two blended colors are interpolated linearly. Each tree shifts
//! its curve by its phase (the `phase` 0-3 of the leaf block): −1, −1/3, +1/3 or +1 step. Conifers blend their needle
//! color into a winter color (Dec-Feb, ramps over Nov and Mar) and ignore the phase. A broadleaf crown shows bare twigs
//! in its leafless window, from the middle of its last curve segment to just before the leaf-out key; the marcescent
//! leaves of oak, hornbeam and beech keep a dry brown curve instead.
//!
//! The constants and the arithmetic are Java's (`Math.round` of doubles, the same order of operations), so the tints
//! equal the mod's bit for bit (golden test `tests/season.rs`).

use super::calendar::{first_step, SubSeason, STEPS, STEPS_PER_SUB_SEASON};
use pf_core::habitat::Species;
use std::sync::OnceLock;

/// The phases of the leaf blocks (`FoliageCurve.PHASES`).
pub const PHASES: i32 = 4;
/// Shift of a tree's curve per phase, in color steps (`PHASE_STEP`).
const PHASE_STEP: f64 = 2.0 / 3.0;
/// `CONIFER_WINTER_DARKENING`.
pub const CONIFER_WINTER_DARKENING: f64 = 0.12;
/// Weight of the summer cast of a broadleaf species over the biome color (`CAST_WEIGHT`).
pub const CAST_WEIGHT: f64 = 0.5;
/// Weight of the winter color (twig haze or marcescent brown) over the biome color (`WINTER_WEIGHT`).
const WINTER_WEIGHT: f64 = 0.9;
/// The default foliage color of vanilla (item colors and the tint without a level, `DEFAULT_FOLIAGE`).
pub const DEFAULT_FOLIAGE: u32 = 0x48B518;
/// How long before the leaf-out key the crown shows leaves again, in color steps (`BUD_BURST_LEAD`).
pub const BUD_BURST_LEAD: f64 = 0.1;

/// A key of a curve (`FoliageCurve.Key`): at `at` color steps from 1 March, the blend of `target` over the biome by
/// `weight`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub at: f64,
    pub target: u32,
    pub weight: f64,
}

/// The leafless window of a broadleaf species (`FoliageCurve.Leafless`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leafless {
    leaf_fall: f64,
    bud_burst: f64,
    autumn: f64,
    bare: f64,
    twigs: u32,
}

/// The needles of a conifer (`FoliageCurve.Needles`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Needles {
    summer: u32,
    winter: u32,
}

struct Tables {
    curves: Vec<Option<Vec<Key>>>,
    marcescent: Vec<Option<Vec<Key>>>,
    conifers: Vec<Option<Needles>>,
    leafless: Vec<Option<Leafless>>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(build)
}

fn build() -> Tables {
    use Species::*;
    let n = Species::ALL.len();
    let mut t = Tables { curves: vec![None; n], marcescent: vec![None; n], conifers: vec![None; n], leafless: vec![None; n] };
    let mut conifer = |s: Species, summer: u32, winter: u32| t.conifers[s.ordinal()] = Some(Needles { summer, winter });
    conifer(SCOTS_PINE, 0x7C996D, 0x8A9670);
    conifer(SPRUCE, 0x619961, darken(0x619961, CONIFER_WINTER_DARKENING));
    conifer(FIR, 0x4F8758, darken(0x4F8758, CONIFER_WINTER_DARKENING));
    conifer(DWARF_MOUNTAIN_PINE, 0x3E6E4A, darken(0x46704A, CONIFER_WINTER_DARKENING));
    conifer(STONE_PINE, 0x4A7A68, darken(0x4A7A68, CONIFER_WINTER_DARKENING));
    // Leaf-out, young, summer cast, autumn keys (position, target, weight; weight 0 = summer), bare at, twig haze, twig
    // tint, marcescent brown (0: none). The values and their order are Java's static block.
    let mut b = |s, leaf_out, young, cast, autumn: &[f64], bare, haze, twigs, marc| {
        broadleaf(&mut t, s, leaf_out, young, cast, autumn, bare, haze, twigs, marc)
    };
    b(BIRCH, 4.8, 0xBCDC62, 0xB8C049, &[20.0, 0.0, 0.0, 22.0, 0xE2C23A as f64, 0.85, 23.6, 0xE2C23A as f64, 0.85], 24.2,
        0xB58B8F, 0xD3B0B3, 0);
    b(LINDEN, 5.9, 0xB0D45C, 0x2AA28F, &[20.0, 0.0, 0.0, 22.0, 0xD8B43C as f64, 0.85, 23.1, 0xD8B43C as f64, 0.85], 23.6,
        0xAA8377, 0xC8A79D, 0);
    b(NORWAY_MAPLE, 5.2, 0xB4D65A, 0x36B356,
        &[20.6, 0.0, 0.0, 22.0, 0xE0B030 as f64, 0.8, 23.0, 0xE3902A as f64, 0.9, 23.9, 0xE3902A as f64, 0.9], 24.4, 0x9D8E80,
        0xBEB1A5, 0);
    b(ASH, 6.8, 0xB0D45C, 0x9FA453, &[21.0, 0.0, 0.0, 22.3, 0xA8B84A as f64, 0.55], 23.0, 0x9C9C91, 0xBFBFB6, 0);
    b(HORNBEAM, 5.0, 0xB0D45C, 0x6D926E, &[21.0, 0.0, 0.0, 22.6, 0xD2B03A as f64, 0.8, 24.2, 0x946630 as f64, 0.9], 25.6,
        0x959084, 0xB7B3A9, 0xC0A07B);
    b(BEECH, 5.7, 0xA8D850, 0x7AB344,
        &[20.8, 0.0, 0.0, 22.0, 0xD8A53A as f64, 0.8, 23.1, 0xC0702C as f64, 0.85, 24.4, 0x8E5A2C as f64, 0.9], 25.6, 0xA1897E,
        0xC1ACA3, 0xD6A478);
    b(OAK, 6.1, 0xC2C86A, 0x60773C, &[22.0, 0.0, 0.0, 23.6, 0xB89238 as f64, 0.75, 25.1, 0x8C6A30 as f64, 0.85], 26.6,
        0x9A8577, 0xBAA89C, 0xBF976F);
    b(BLACK_ALDER, 5.6, 0xA8CC58, 0x30704A, &[23.0, 0.0, 0.0, 24.2, 0x5E7A3A as f64, 0.4], 24.8, 0x8E6E5E, 0xA88C80, 0);
    b(ELM, 6.0, 0xB4D45A, 0x4E8A44, &[21.0, 0.0, 0.0, 22.4, 0xD8BC3A as f64, 0.85, 23.4, 0xC8A034 as f64, 0.85], 24.0,
        0x9A8A7E, 0xBBAFA4, 0);
    b(BIRD_CHERRY, 4.0, 0xB8DA62, 0x46962E, &[19.6, 0.0, 0.0, 21.0, 0xD8B83A as f64, 0.8, 22.2, 0xC9783A as f64, 0.8], 23.2,
        0x9E8A80, 0xC4B4AA, 0);
    b(SYCAMORE_MAPLE, 5.5, 0xACD25C, 0x2A9060, &[20.4, 0.0, 0.0, 21.8, 0xC8AE3E as f64, 0.8, 22.9, 0xA27A34 as f64, 0.85],
        23.6, 0x948A7E, 0xB4ABA0, 0);
    b(WHITE_WILLOW, 4.6, 0xC0DA74, 0x93B09A, &[22.4, 0.0, 0.0, 23.8, 0xC8C048 as f64, 0.7], 24.6, 0x9C9A8E, 0xBEBCB2, 0);
    b(POPLAR, 5.3, 0xB6D45E, 0x2A5A20, &[21.0, 0.0, 0.0, 22.4, 0xE0C23A as f64, 0.85, 23.2, 0xD8A836 as f64, 0.85], 23.8,
        0x9A9286, 0xBBB4A9, 0);
    b(OSIER, 4.4, 0xBCD86E, 0x5A7C70, &[22.0, 0.0, 0.0, 23.4, 0xC8B840 as f64, 0.75], 24.2, 0xA49680, 0xC2B6A0, 0);
    b(GRAY_ALDER, 5.0, 0xA8CA62, 0x404A40, &[22.6, 0.0, 0.0, 23.8, 0x6A7A44 as f64, 0.4], 24.4, 0x968A86, 0xB6ACA8, 0);
    b(ROWAN, 4.5, 0xB4D864, 0x36AE22, &[19.6, 0.0, 0.0, 20.8, 0xD8A03A as f64, 0.8, 21.8, 0xC8502E as f64, 0.85], 22.6,
        0x968276, 0xB8A69C, 0);
    b(LARCH, 5.9, 0xC2E070, 0x94D08C, &[20.6, 0.0, 0.0, 21.6, 0xE2B83A as f64, 0.85, 22.8, 0xD49A30 as f64, 0.9], 23.6,
        0xB0A088, 0xD0C6B4, 0);
    t
}

/// `FoliageCurve.broadleaf`: the curve ending in the twig haze `haze`, the tint of its bare twigs `twigs` and, when
/// `marcescent` is not 0, the curve of its marcescent leaves.
#[allow(clippy::too_many_arguments)]
fn broadleaf(
    t: &mut Tables,
    s: Species,
    leaf_out: f64,
    young: u32,
    cast: u32,
    autumn: &[f64],
    bare: f64,
    haze: u32,
    twigs: u32,
    marcescent: u32,
) {
    t.curves[s.ordinal()] = Some(curve(s, leaf_out, young, cast, autumn, bare, haze));
    let last_key = autumn[autumn.len() - 3];
    t.leafless[s.ordinal()] = Some(Leafless {
        leaf_fall: (last_key + bare) / 2.0,
        bud_burst: leaf_out - BUD_BURST_LEAD,
        autumn: autumn[0],
        bare,
        twigs,
    });
    if marcescent != 0 {
        t.marcescent[s.ordinal()] = Some(curve(s, leaf_out, young, cast, autumn, bare, marcescent));
    }
}

/// `FoliageCurve.curve`.
fn curve(s: Species, leaf_out: f64, young: u32, cast: u32, autumn: &[f64], bare: f64, winter: u32) -> Vec<Key> {
    let mut k = vec![
        Key { at: leaf_out - 0.4, target: winter, weight: WINTER_WEIGHT },
        Key { at: leaf_out, target: young, weight: 0.65 },
        Key { at: leaf_out + 2.0, target: young, weight: 0.35 },
        Key { at: leaf_out + 4.5, target: cast, weight: CAST_WEIGHT },
    ];
    for a in autumn.chunks(3) {
        let summer = a[2] == 0.0;
        k.push(Key {
            at: a[0],
            target: if summer { cast } else { a[1] as i32 as u32 },
            weight: if summer { CAST_WEIGHT } else { a[2] },
        });
    }
    k.push(Key { at: bare, target: winter, weight: WINTER_WEIGHT });
    for i in 1..k.len() {
        assert!(k[i].at > k[i - 1].at, "keys of {} out of order at {}", s.name(), k[i].at);
    }
    k
}

/// `FoliageCurve.species()`: the species with a curve (the leaf blocks of the mod), in ordinal order.
pub fn species() -> Vec<Species> {
    let t = tables();
    Species::ALL.iter().copied().filter(|s| t.curves[s.ordinal()].is_some() || t.conifers[s.ordinal()].is_some()).collect()
}

/// `FoliageCurve.conifer`: an evergreen needle curve.
pub fn conifer(s: Species) -> bool {
    tables().conifers[s.ordinal()].is_some()
}

/// `FoliageCurve.marcescent`: the species can keep its dead leaves over the winter (oak, hornbeam, beech).
pub fn marcescent(s: Species) -> bool {
    tables().marcescent[s.ordinal()].is_some()
}

/// Whether a species has a color curve (a broadleaf curve or needles); [`color`] answers `None` for the others.
pub fn has_curve(s: Species) -> bool {
    let t = tables();
    t.curves[s.ordinal()].is_some() || t.conifers[s.ordinal()].is_some()
}

/// The keys of a broadleaf curve (`dry_leaves`: the marcescent curve where the species has one), `None` for conifers
/// and species without a curve.
pub fn keys(s: Species, dry_leaves: bool) -> Option<&'static [Key]> {
    let t = tables();
    let m = if dry_leaves { t.marcescent[s.ordinal()].as_deref() } else { None };
    m.or(t.curves[s.ordinal()].as_deref())
}

/// `FoliageCurve.leafless`: whether the crown shows bare twigs instead of leaves at a color step and phase, for leaves
/// that are not marcescent (`dry_leaves` false). Conifers and marcescent leaves are never leafless.
pub fn leafless(species: Species, step: i32, phase: i32, dry_leaves: bool) -> bool {
    !dry_leaves && leafless_at(species, position(step, phase))
}

/// `FoliageCurve.leaflessAt`: whether a broadleaf species is in its leafless window at a curve position.
pub fn leafless_at(species: Species, at: f64) -> bool {
    let Some(w) = tables().leafless[species.ordinal()] else {
        return false;
    };
    let x = cyclic(at);
    if w.leaf_fall <= w.bud_burst {
        x >= w.leaf_fall && x < w.bud_burst
    } else {
        x >= w.leaf_fall || x < w.bud_burst
    }
}

fn window(species: Species) -> Option<Leafless> {
    tables().leafless[species.ordinal()]
}

/// `FoliageCurve.leafFall`: the start of the leaf fall (curve position), NaN for a conifer.
pub fn leaf_fall(species: Species) -> f64 {
    window(species).map_or(f64::NAN, |w| w.leaf_fall)
}

/// `FoliageCurve.budBurst`: the end of the leafless window, NaN for a conifer.
pub fn bud_burst(species: Species) -> f64 {
    window(species).map_or(f64::NAN, |w| w.bud_burst)
}

/// `FoliageCurve.bare`: the end of the leaf fall (the bare key of the curve), NaN for a conifer.
pub fn bare(species: Species) -> f64 {
    window(species).map_or(f64::NAN, |w| w.bare)
}

/// `FoliageCurve.autumnStart`: the first autumn key (the end of the summer color), NaN for a conifer.
pub fn autumn_start(species: Species) -> f64 {
    window(species).map_or(f64::NAN, |w| w.autumn)
}

/// `FoliageCurve.twigs`: the color of the bare twigs over a raw biome foliage color (tint index 1 of the leaf block);
/// for a conifer its winter needles. `None` for a species without a curve (Java throws).
pub fn twigs(species: Species, raw: u32) -> Option<u32> {
    match window(species) {
        Some(w) => Some(lerp(raw & 0xFFFFFF, w.twigs, WINTER_WEIGHT)),
        None => color_at(species, first_step(SubSeason::MID_WINTER) as f64 + 1.5, false, raw),
    }
}

/// `FoliageCurve.cyclic`: a curve position in [0, 36).
pub fn cyclic(at: f64) -> f64 {
    ((at % STEPS as f64) + STEPS as f64) % STEPS as f64
}

/// `FoliageCurve.position`: the position of a tree's leaf on its curve at a color step, the middle of the step shifted by
/// the phase.
pub fn position(step: i32, phase: i32) -> f64 {
    step.rem_euclid(STEPS) as f64 + 0.5 + (phase as f64 - (PHASES - 1) as f64 / 2.0) * PHASE_STEP
}

/// `FoliageCurve.color`: the color (RGB) of a species' leaf at a color step and phase over a raw biome foliage color;
/// `dry_leaves` picks the marcescent curve where the species has one. `None` for a species without a curve (Java throws).
pub fn color(species: Species, step: i32, phase: i32, dry_leaves: bool, raw: u32) -> Option<u32> {
    let at = if conifer(species) { step.rem_euclid(STEPS) as f64 + 0.5 } else { position(step, phase) };
    color_at(species, at, dry_leaves, raw)
}

/// `FoliageCurve.summer`: the summer color (the middle of MID_SUMMER, mean phase), the item color.
pub fn summer(species: Species, raw: u32) -> Option<u32> {
    color_at(species, first_step(SubSeason::MID_SUMMER) as f64 + 1.5, false, raw)
}

/// `FoliageCurve.colorAt`: the color at a curve position (color steps from 1 March, cyclic).
pub fn color_at(species: Species, at: f64, dry_leaves: bool, raw: u32) -> Option<u32> {
    let raw = raw & 0xFFFFFF;
    let x = ((at % STEPS as f64) + STEPS as f64) % STEPS as f64;
    if let Some(n) = tables().conifers[species.ordinal()] {
        return Some(lerp(n.summer, n.winter, coniferous_winter(x)));
    }
    Some(curve_color(keys(species, dry_leaves)?, x, raw))
}

/// The color of a cyclic key list at a position (the interpolation of `FoliageCurve.colorAt` and `GroundPhases.color`).
pub(super) fn curve_color(keys: &[Key], x: f64, raw: u32) -> u32 {
    let n = keys.len();
    let mut next = 0;
    while next < n && keys[next].at <= x {
        next += 1;
    }
    let b = keys[next % n];
    let a = keys[(next + n - 1) % n];
    let mut span = b.at - a.at;
    let mut from = x - a.at;
    if span <= 0.0 {
        span += STEPS as f64;
    }
    if from < 0.0 {
        from += STEPS as f64;
    }
    let f = pf_core::jmath::clamp(from / span, 0.0, 1.0);
    lerp(lerp(raw, a.target, a.weight), lerp(raw, b.target, b.weight), f)
}

/// `FoliageCurve.winter`: the share of the winter color of conifers at a curve position, 1 in Dec-Feb, ramps over Nov
/// and Mar.
pub fn coniferous_winter(x: f64) -> f64 {
    let dec = first_step(SubSeason::EARLY_WINTER) as f64;
    let nov = first_step(SubSeason::LATE_AUTUMN) as f64;
    if x >= dec {
        return 1.0;
    }
    if x >= nov {
        return (x - nov) / (dec - nov);
    }
    if x < STEPS_PER_SUB_SEASON as f64 {
        return 1.0 - x / STEPS_PER_SUB_SEASON as f64;
    }
    0.0
}

fn round(x: f64) -> i32 {
    pf_core::jmath::round(x) as i32
}

/// `FoliageCurve.darken`.
pub fn darken(rgb: u32, by: f64) -> u32 {
    let k = 1.0 - by;
    let r = round(((rgb >> 16) & 255) as f64 * k);
    let g = round(((rgb >> 8) & 255) as f64 * k);
    let b = round((rgb & 255) as f64 * k);
    ((r << 16) | (g << 8) | b) as u32
}

/// `FoliageCurve.lerp`: per channel, rounded with `Math.round`.
pub fn lerp(a: u32, b: u32, f: f64) -> u32 {
    let (a, b) = (a as i32, b as i32);
    let ch = |s: u32| {
        let x = (a >> s) & 255;
        let y = (b >> s) & 255;
        round(x as f64 + (y - x) as f64 * f)
    };
    ((ch(16) << 16) | (ch(8) << 8) | ch(0)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_leaf_species_has_a_curve() {
        assert_eq!(species().len(), 22, "5 conifers and 17 broadleaf curves");
        assert!(conifer(Species::FIR) && !conifer(Species::LARCH));
        assert_eq!(species().iter().filter(|s| marcescent(**s)).count(), 3);
        assert!(keys(Species::OAK, true).unwrap()[0].target != keys(Species::OAK, false).unwrap()[0].target);
        assert_eq!(keys(Species::BIRCH, true), keys(Species::BIRCH, false));
        assert!(!has_curve(Species::HAZEL) && color(Species::HAZEL, 0, 0, false, 0).is_none());
        assert!(bud_burst(Species::SPRUCE).is_nan());
    }

    #[test]
    fn phases_shift_by_two_thirds_of_a_step() {
        assert_eq!(position(0, 0), 0.5 - 1.0);
        assert_eq!(position(-1, 3), 35.5 + 1.0);
        assert_eq!(cyclic(-0.5), 35.5);
        assert_eq!(darken(0x619961, CONIFER_WINTER_DARKENING), 0x558755);
        assert_eq!(lerp(0x000000, 0xFFFFFF, 0.5), 0x808080);
    }
}
