//! `TreeStandPlan`: the tree stand plan of one chunk (docs/03 §8.2, §8.5, §9; step V9 of docs/04): a pure function of the
//! habitat codes, the water depths, the palette, the world seed, the chunk position and the stand conditions.
//!
//! Candidate trunks form one world pattern: one candidate per [`CELL`] × [`CELL`] cell, kept by sequential inhibition
//! at [`MIN_SPACING`] in the order of hash marks. A kept candidate takes the first palette rule matching its column's
//! code and becomes a tree by the rule's chance (thinning of sparse stands, the gap noise) or, for a rule with
//! [`Layers`], by its stand's chance against its rank value, with a species from the list of its crown layer.

use super::habitat_match::HabitatMatch;
use crate::habitat::Habitat;
use crate::memo::{MemoLongTable, MemoTable};
use crate::noise::{self, Noise};
use crate::tree::crown_territories::CrownTerritories;
use crate::tree::stand_composition::StandComposition;
use crate::tree::stand_map::{AgeClass, CrownLayer, StandMap};
use crate::jmath;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};

/// Salt of the tree stand layer in the dispatcher seed and in the candidate pattern.
pub const SALT: i64 = 0x7EE5_7A9D;
/// Size of the candidate cells in blocks.
pub const CELL: i32 = 2;
/// Smallest distance between two trunks in blocks.
pub const MIN_SPACING: i32 = 3;
/// Mean number of kept candidates per chunk.
pub const DENSITY: f64 = 16.65;
/// Wavelength of the gap noise in meters at the realistic scale (times k).
pub const GAP_WAVELENGTH: f64 = 60.0;
/// Gap noise level above which a candidate is in a gap.
pub const GAP_THRESHOLD: f64 = 0.455;
/// Share of the area in gaps at [`GAP_THRESHOLD`].
pub const GAP_SHARE: f64 = 0.075;

/// Step DR0 (M3-20): the ceilings of the highest chances of the rules of a palette.
pub const M2_CHANCE_CEILING: f64 = 0.48048048048048053;
pub const M2_GAPS_CHANCE_CEILING: f64 = 0.5194383572761951;
pub const LAYERED_GAP_CHANCE_CEILING: f64 = 0.8999999761581421;
pub const MANAGED_CHANCE_CEILING: [f64; 3] = [0.949999988079071, 0.8500000238418579, 0.7799999713897705];
pub const NATURAL_CHANCE_CEILING: [f64; 3] = [1.0, 1.0, 1.0];

/// Least depth (blocks) inside a canopy gap of a candidate that takes the gap regeneration.
pub const GAP_INTERIOR: f64 = 7.0;
/// Share of the hard-core disk of [`MIN_SPACING`] blocks taken out of the exclusion area of the thinning.
pub const THINNING_CORE: f64 = 0.7;
/// Radius of the neighborhood of a rank value, blocks.
pub const RANK_RADIUS: i32 = 6;

const CELLS: i32 = 16 / CELL;
const DRAW_SALT: i64 = 0x5DEE_CE66_DA11;
const RANK_SALT: i64 = 0x2A9C_15E7_0B3D;
const MIN_SPACING_SQ: i32 = MIN_SPACING * MIN_SPACING;
const ADMIXTURE_SALT: i64 = 0x3C6E_F372_FE94;
const ADMIXTURE_PICK_SALT: i64 = 0x1F83_D9AB_5BE0;
const TREE_MASK: i32 = 0x3FFF;
const LAYER_SHIFT: i32 = 14;
const H1: i64 = 0x9E37_79B9_7F4A_7C15u64 as i64;
const H2: i64 = 0xC2B2_AE3D_27D4_EB4Fu64 as i64;

/// The ceiling of a layered rule's chance under the conditions.
pub fn layered_ceiling(natural: bool, age: AgeClass, gap: bool) -> f64 {
    if gap {
        return LAYERED_GAP_CHANCE_CEILING;
    }
    let c = if natural { NATURAL_CHANCE_CEILING } else { MANAGED_CHANCE_CEILING };
    if age.ordinal() < c.len() { c[age.ordinal()] } else { 0.0 }
}

/// The highest of all ceilings of the layered rules.
pub fn layered_ceiling_any() -> f64 {
    let mut h = LAYERED_GAP_CHANCE_CEILING;
    for c in MANAGED_CHANCE_CEILING {
        h = jmath::max(h, c);
    }
    for c in NATURAL_CHANCE_CEILING {
        h = jmath::max(h, c);
    }
    h
}

/// A palette rule resolved for planning: the condition, the trees per chunk and the candidate trees (indices into the
/// palette's tree list) with their weights, range flag masks, alternatives (-1: none) with their flag masks, and the
/// deepest water each tree may stand in.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub matcher: HabitatMatch,
    pub trees_per_chunk: f32,
    pub trees: Vec<i32>,
    pub weights: Vec<i32>,
    pub flags: Vec<i32>,
    pub alternatives: Vec<i32>,
    pub alternative_flags: Vec<i32>,
    pub max_water_depth: Vec<i32>,
    pub layers: Option<Box<Layers>>,
}

impl Rule {
    /// A rule; panics when the arrays differ in length (Java: IllegalArgumentException).
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        matcher: HabitatMatch,
        trees_per_chunk: f32,
        trees: Vec<i32>,
        weights: Vec<i32>,
        flags: Vec<i32>,
        alternatives: Vec<i32>,
        alternative_flags: Vec<i32>,
        max_water_depth: Vec<i32>,
    ) -> Rule {
        let n = trees.len();
        assert!(
            weights.len() == n
                && flags.len() == n
                && alternatives.len() == n
                && alternative_flags.len() == n
                && max_water_depth.len() == n,
            "rule arrays differ in length"
        );
        Rule { matcher, trees_per_chunk, trees, weights, flags, alternatives, alternative_flags, max_water_depth, layers: None }
    }

    /// A rule of dry trees without alternatives.
    pub fn of(matcher: HabitatMatch, trees_per_chunk: f32, trees: Vec<i32>, weights: Vec<i32>, flags: Vec<i32>) -> Rule {
        let n = trees.len();
        Rule::new(matcher, trees_per_chunk, trees, weights, flags, vec![-1; n], vec![0; n], vec![0; n])
    }

    /// The same rule with a layered stand.
    pub fn with_layers(mut self, layers: Layers) -> Rule {
        self.layers = Some(Box::new(layers));
        self
    }

    /// Smallest distance between two trunks of this rule.
    pub fn spacing(&self) -> f64 {
        spacing(self.trees_per_chunk as f64)
    }
}

/// The layered stand of a rule (step V9): the species lists of the layers and the chances by stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    pub managed_canopy: Option<Rule>,
    pub subcanopy: Rule,
    pub regeneration: Rule,
    pub gap_regeneration: Rule,
    pub managed: [f64; 3],
    pub natural: [f64; 3],
    pub gap: f64,
    pub subcanopy_factor: f64,
    /// Step DR1: the canopies of the composition types by ordinal (`None` entries: basic), or `None`.
    pub compositions: Option<Vec<Option<Rule>>>,
    pub admixture: Option<Admixture>,
}

impl Layers {
    /// Layers without composition types and admixture; panics on a subcanopy factor outside [0, 1].
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        managed_canopy: Option<Rule>,
        subcanopy: Rule,
        regeneration: Rule,
        gap_regeneration: Rule,
        managed: [f64; 3],
        natural: [f64; 3],
        gap: f64,
        subcanopy_factor: f64,
    ) -> Layers {
        assert!((0.0..=1.0).contains(&subcanopy_factor), "subcanopy factor {subcanopy_factor}");
        Layers {
            managed_canopy,
            subcanopy,
            regeneration,
            gap_regeneration,
            managed,
            natural,
            gap,
            subcanopy_factor,
            compositions: None,
            admixture: None,
        }
    }

    /// Step DR1: the same layers with the canopies of the composition types and an admixture.
    pub fn with(mut self, compositions: Option<Vec<Option<Rule>>>, admixture: Option<Admixture>) -> Layers {
        if let Some(c) = &compositions {
            assert_eq!(c.len(), StandComposition::ALL.len(), "one canopy per composition type");
        }
        self.compositions = compositions;
        self.admixture = admixture;
        self
    }

    /// Step DR1: the canopy of the managed stands of a composition type, or `None` for the basic canopy.
    pub fn composition(&self, kind: StandComposition) -> Option<&Rule> {
        match &self.compositions {
            Some(c) if kind != StandComposition::BASIC => c[kind.ordinal()].as_ref(),
            _ => None,
        }
    }

    /// Chance of a candidate of a stand (or in a canopy gap) to grow a tree.
    pub fn chance(&self, natural: bool, age: AgeClass, gap: bool) -> f64 {
        if gap {
            self.gap
        } else if natural {
            self.natural[age.ordinal()]
        } else {
            self.managed[age.ordinal()]
        }
    }

    /// Highest chance of any candidate.
    pub fn highest(&self) -> f64 {
        let mut h = self.gap;
        for a in 0..3 {
            h = jmath::max(h, jmath::max(self.managed[a], self.natural[a]));
        }
        h
    }
}

/// Step DR1: an admixture of the canopy of the basic stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Admixture {
    pub trees: Rule,
    pub managed: f64,
    pub natural: f64,
    pub larch_range: bool,
}

impl Admixture {
    /// An admixture; panics on shares outside [0, 1].
    pub fn new(trees: Rule, managed: f64, natural: f64, larch_range: bool) -> Admixture {
        assert!((0.0..=1.0).contains(&managed) && (0.0..=1.0).contains(&natural), "admixture shares {managed}, {natural}");
        Admixture { trees, managed, natural, larch_range }
    }
}

/// Step DR1: a factor in [0, 1] by world column (the range of the larch).
pub trait RangeField: Send + Sync {
    fn at(&self, x: i32, z: i32) -> f64;
}

/// Rules in order: the first rule that matches a column applies; a column without a rule gets no tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub rules: Vec<Rule>,
}

/// The highest chances of the rules of a palette under the conditions of a chunk ([`Palette::highest`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Highest {
    pub m2: f64,
    pub any_layered: bool,
    pub layered_any: f64,
    pub layered: [f64; 12],
}

impl Highest {
    fn index(natural: bool, age: AgeClass, gap: bool) -> usize {
        ((natural as usize) * AgeClass::ALL.len() + age.ordinal()) * 2 + gap as usize
    }
}

impl Palette {
    pub fn new(rules: Vec<Rule>) -> Palette {
        Palette { rules }
    }

    /// Index of the first rule matching the habitat code, or -1.
    pub fn rule_for(&self, code: i32) -> i32 {
        for (r, rule) in self.rules.iter().enumerate() {
            if rule.matcher.matches(code) {
                return r as i32;
            }
        }
        -1
    }

    /// Highest chance of any rule.
    pub fn highest_chance(&self, gaps: bool) -> f64 {
        let mut highest = 0.0;
        for rule in &self.rules {
            highest = jmath::max(
                highest,
                match &rule.layers {
                    Some(l) => l.highest(),
                    None => chance(rule.trees_per_chunk as f64, gaps),
                },
            );
        }
        highest
    }

    /// Whether the kept candidate at world column (x, z) surely grows no tree under any rule, whatever its code.
    pub fn surely_treeless(&self, candidates: &Candidates, x: i32, z: i32, stand: &Stand) -> bool {
        let mut m2 = if stand.gaps.is_some() { M2_GAPS_CHANCE_CEILING } else { M2_CHANCE_CEILING };
        let mut layered = 0.0;
        let mut any_layered = false;
        let mut site: Option<StandSite> = None;
        for rule in &self.rules {
            match &rule.layers {
                None => m2 = jmath::max(m2, chance(rule.trees_per_chunk as f64, stand.gaps.is_some())),
                Some(l) => {
                    any_layered = true;
                    if stand.crowns.is_none() {
                        layered = jmath::max(layered, jmath::max(l.highest(), layered_ceiling_any()));
                    } else {
                        let s = *site.get_or_insert_with(|| stand.site(x, z));
                        layered = jmath::max(
                            layered,
                            jmath::max(l.chance(s.natural, s.age, s.gap), layered_ceiling(s.natural, s.age, s.gap)),
                        );
                    }
                }
            }
        }
        let m2_none = stand.gap(x, z) || candidates.draw(x, z) >= m2;
        m2_none && (!any_layered || candidates.rank(x, z) >= layered)
    }

    /// [`Palette::surely_treeless`] with the highest chances computed once for the conditions of a chunk.
    pub fn surely_treeless_with(&self, candidates: &Candidates, x: i32, z: i32, stand: &Stand, highest: &Highest) -> bool {
        let m2_none = stand.gap(x, z) || candidates.draw(x, z) >= highest.m2;
        if !m2_none {
            return false;
        }
        if !highest.any_layered {
            return true;
        }
        let layered = if stand.crowns.is_none() {
            highest.layered_any
        } else {
            let s = stand.site(x, z);
            highest.layered[Highest::index(s.natural, s.age, s.gap)]
        };
        candidates.rank(x, z) >= layered
    }

    /// The highest chances of the rules under the conditions `stand` (whether it has gaps).
    pub fn highest(&self, stand: &Stand) -> Highest {
        let gaps = stand.gaps.is_some();
        let mut h = Highest {
            m2: if gaps { M2_GAPS_CHANCE_CEILING } else { M2_CHANCE_CEILING },
            any_layered: false,
            layered_any: layered_ceiling_any(),
            layered: [0.0; 12],
        };
        for natural in [false, true] {
            for &age in AgeClass::ALL {
                for gap in [false, true] {
                    h.layered[Highest::index(natural, age, gap)] = layered_ceiling(natural, age, gap);
                }
            }
        }
        for rule in &self.rules {
            match &rule.layers {
                None => h.m2 = jmath::max(h.m2, chance(rule.trees_per_chunk as f64, gaps)),
                Some(l) => {
                    h.any_layered = true;
                    h.layered_any = jmath::max(h.layered_any, l.highest());
                    for natural in [false, true] {
                        for &age in AgeClass::ALL {
                            for gap in [false, true] {
                                let i = Highest::index(natural, age, gap);
                                h.layered[i] = jmath::max(h.layered[i], l.chance(natural, age, gap));
                            }
                        }
                    }
                }
            }
        }
        h
    }

    /// Whether any rule has a layered stand.
    pub fn layered(&self) -> bool {
        self.rules.iter().any(|r| r.layers.is_some())
    }

    /// Trees per chunk of the rule matching the habitat code (0 without a rule).
    pub fn trees_per_chunk(&self, code: i32) -> f32 {
        let r = self.rule_for(code);
        if r < 0 { 0.0 } else { self.rules[r as usize].trees_per_chunk }
    }
}

/// Conditions of the chunk: the range ramp factor of each flag bit, the gap noise (`None`: no gaps) and its scale, the
/// stand map, the crown territories and the range of the larch.
#[derive(Clone, Copy)]
pub struct Stand<'a> {
    /// Factor of the species with flag bit 0–3 (beech, fir, spruce, hornbeam).
    pub ramp: [f32; 4],
    pub gaps: Option<Noise>,
    /// Horizontal scale of the gap noise (k of the landscape scale).
    pub gap_scale: f64,
    pub map: Option<&'a dyn StandMap>,
    pub crowns: Option<&'a CrownTerritories>,
    pub larch_range: Option<&'a dyn RangeField>,
}

impl<'a> Stand<'a> {
    /// Full weights everywhere and no gaps.
    pub const PLAIN: Stand<'static> =
        Stand { ramp: [1.0; 4], gaps: None, gap_scale: 1.0, map: None, crowns: None, larch_range: None };

    /// Conditions without the stand map (the M2 stand).
    pub fn new(ramp: [f32; 4], gaps: Option<Noise>, gap_scale: f64) -> Self {
        Stand { ramp, gaps, gap_scale, map: None, crowns: None, larch_range: None }
    }

    /// Conditions with the stand map and the crown territories.
    pub fn with_stands(
        ramp: [f32; 4],
        gaps: Option<Noise>,
        gap_scale: f64,
        map: Option<&'a dyn StandMap>,
        crowns: Option<&'a CrownTerritories>,
    ) -> Self {
        Stand { ramp, gaps, gap_scale, map, crowns, larch_range: None }
    }

    /// The same conditions with the range ramp of another chunk.
    pub fn with_ramp(&self, ramp: [f32; 4]) -> Self {
        Stand { ramp, ..*self }
    }

    /// Step DR1: the same conditions with the range factor of the larch by column.
    pub fn with_larch_range(&self, larch_range: Option<&'a dyn RangeField>) -> Self {
        Stand { larch_range, ..*self }
    }

    /// Step DR1: the range factor of the larch at a world column (0 without the field).
    fn larch(&self, x: i32, z: i32) -> f64 {
        self.larch_range.map_or(0.0, |f| f.at(x, z))
    }

    fn gap(&self, x: i32, z: i32) -> bool {
        self.gaps.is_some_and(|g| g.at(x as f64, z as f64, GAP_WAVELENGTH * self.gap_scale) > GAP_THRESHOLD)
    }

    /// The stand facts of a candidate column (requires the crown territories).
    fn site(&self, x: i32, z: i32) -> StandSite {
        let crowns = self.crowns.expect("stand facts need the crown territories");
        let s = crowns.site(x, z);
        StandSite {
            layer: s.layer,
            age: s.age,
            natural: s.natural,
            gap: s.gap,
            gap_depth: if s.gap { crowns.stands().gap_depth(x, z) } else { 0.0 },
        }
    }
}

/// Layer, age class, natural flag and canopy gap (with its depth) of a candidate.
#[derive(Clone, Copy, Debug)]
struct StandSite {
    layer: CrownLayer,
    age: AgeClass,
    natural: bool,
    gap: bool,
    gap_depth: f64,
}

/// Column (`x * 16 + z`) of a packed tree of [`of`].
pub fn column(packed: i32) -> i32 {
    ((packed as u32) >> 16) as i32
}

/// Tree index of a packed tree of [`of`].
pub fn tree(packed: i32) -> i32 {
    packed & TREE_MASK
}

/// Crown layer of a packed tree of [`of`] (the canopy without the crown territories).
pub fn layer(packed: i32) -> CrownLayer {
    CrownLayer::of((((packed as u32) >> LAYER_SHIFT) & 3) as usize)
}

/// Smallest distance between trunks for n trees per chunk: c/2 with c = 16 / ⌈√n⌉, at least [`MIN_SPACING`].
pub fn spacing(n: f64) -> f64 {
    let c = 16.0 / jmath::max(n, 1e-9).sqrt().ceil();
    jmath::max(MIN_SPACING as f64, c / 2.0)
}

/// Potential trees per chunk before the thinning of sparse stands, so that n remain.
pub fn potential(n: f64) -> f64 {
    let d = spacing(n);
    if d <= MIN_SPACING as f64 || n <= 0.0 {
        return n;
    }
    let a = PI * (d * d - THINNING_CORE * MIN_SPACING as f64 * MIN_SPACING as f64) / 256.0;
    -(1.0 - jmath::min(n * a, 0.95)).ln() / a
}

/// Chance of a kept candidate to become a tree under a rule of n trees per chunk, before the thinning and the gaps.
pub fn chance(trees_per_chunk: f64, gaps: bool) -> f64 {
    let boost = 1.0 / (DENSITY * if gaps { 1.0 - GAP_SHARE } else { 1.0 });
    potential(trees_per_chunk) * boost
}

/// Seed of a dispatcher layer in a chunk: (world seed, chunk, layer salt).
pub fn seed(world_seed: i64, chunk_x: i32, chunk_z: i32, salt: i64) -> i64 {
    noise::mix(
        world_seed
            ^ noise::mix((chunk_x as i64).wrapping_mul(H1).wrapping_add((chunk_z as i64).wrapping_mul(H2)).wrapping_add(salt)),
    )
}

/// Trees of the chunk, each packed as `column << 16 | layer << 14 | tree` (the layer only with the crown territories),
/// where column is `x * 16 + z` and tree the index into the palette's tree list.
pub fn of(codes: &[i32], water_depth: &[i32], palette: &Palette, world_seed: i64, chunk_x: i32, chunk_z: i32, stand: &Stand) -> Vec<i32> {
    let mut any = false;
    let mut last = 0;
    let mut last_known = false;
    for &code in codes {
        if !last_known || code != last {
            last = code;
            last_known = true;
            if palette.trees_per_chunk(code) > 0.0 {
                any = true;
                break;
            }
        }
    }
    if !any {
        return Vec::new();
    }
    let pattern = Pattern::new(world_seed);
    let mut out = Vec::with_capacity((CELLS * CELLS) as usize);
    for i in 0..CELLS {
        for j in 0..CELLS {
            let gx = chunk_x.wrapping_mul(CELLS).wrapping_add(i);
            let gz = chunk_z.wrapping_mul(CELLS).wrapping_add(j);
            if !pattern.kept(gx, gz) {
                continue;
            }
            let h = pattern.hash(gx, gz);
            let lx = i * CELL + offset_x(h);
            let lz = j * CELL + offset_z(h);
            let column = lx << 4 | lz;
            let code = codes[column as usize];
            let tree = decide(
                &pattern,
                gx,
                gz,
                h,
                chunk_x.wrapping_mul(16).wrapping_add(lx),
                chunk_z.wrapping_mul(16).wrapping_add(lz),
                code,
                water_depth[column as usize],
                palette,
                stand,
            );
            if tree >= 0 {
                out.push(column << 16 | tree);
            }
        }
    }
    out
}

/// The tree of a kept candidate under its habitat code: the layer and tree index packed as in [`of`] (without the
/// column), or -1 for none.
#[allow(clippy::too_many_arguments)]
fn decide(pattern: &Pattern, gx: i32, gz: i32, h: i64, x: i32, z: i32, code: i32, depth: i32, palette: &Palette, stand: &Stand) -> i32 {
    let r = palette.rule_for(code);
    if r < 0 {
        return -1;
    }
    let rule = &palette.rules[r as usize];
    let h2 = noise::mix(h ^ DRAW_SALT);
    let site = stand.crowns.map(|_| stand.site(x, z));
    let mut list = rule;
    match &rule.layers {
        None => {
            let chance = chance(rule.trees_per_chunk as f64, stand.gaps.is_some());
            if unit(h2) >= chance {
                return -1;
            }
            let spacing = rule.spacing();
            if spacing > MIN_SPACING as f64 && pattern.thinned(gx, gz, h, spacing, chance) {
                return -1;
            }
            if stand.gap(x, z) {
                return -1;
            }
        }
        Some(layers) => {
            let natural = match site {
                Some(s) => s.natural,
                None => stand.map.is_some_and(|m| m.natural(x, z)),
            };
            let age = match (site, stand.map) {
                (Some(s), _) => s.age,
                (None, Some(m)) => m.age_class(x, z),
                (None, None) => AgeClass::MATURE,
            };
            let gap = site.is_some_and(|s| s.gap);
            let layer = site.map_or(CrownLayer::CANOPY, |s| s.layer);
            let mut chance = layers.chance(natural, age, gap);
            if layer == CrownLayer::SUBCANOPY && layers.subcanopy_factor != 1.0 {
                chance *= layers.subcanopy_factor;
            }
            if pattern.rank(gx, gz, h) >= chance {
                return -1;
            }
            let mut composed = None;
            if layer == CrownLayer::CANOPY && !natural && layers.compositions.is_some() {
                if let Some(m) = stand.map {
                    composed = layers.composition(m.composition(x, z, code));
                }
            }
            list = match layer {
                CrownLayer::CANOPY => match composed {
                    Some(c) => c,
                    None => match &layers.managed_canopy {
                        Some(m) if !natural => m,
                        _ => rule,
                    },
                },
                CrownLayer::SUBCANOPY => &layers.subcanopy,
                CrownLayer::REGENERATION => {
                    if gap && site.is_some_and(|s| s.gap_depth >= GAP_INTERIOR) {
                        &layers.gap_regeneration
                    } else {
                        &layers.regeneration
                    }
                }
            };
            if layer == CrownLayer::CANOPY && composed.is_none() {
                if let Some(a) = &layers.admixture {
                    let flags = Habitat::flags(code);
                    let mut tree = pick_tree(list, flags, depth, &stand.ramp, unit(noise::mix(h2)));
                    if tree < 0 {
                        return -1;
                    }
                    tree = admixture(a, tree, natural, h2, x, z, flags, depth, stand);
                    return pack(site, tree);
                }
            }
        }
    }
    let tree = pick_tree(list, Habitat::flags(code), depth, &stand.ramp, unit(noise::mix(h2)));
    if tree < 0 {
        return -1;
    }
    pack(site, tree)
}

fn pack(site: Option<StandSite>, tree: i32) -> i32 {
    match site {
        None => tree,
        Some(s) => (s.layer.ordinal() as i32) << LAYER_SHIFT | tree,
    }
}

/// Step DR1: the tree of a canopy candidate of the basic canopy with the admixture.
#[allow(clippy::too_many_arguments)]
fn admixture(a: &Admixture, tree: i32, natural: bool, h2: i64, x: i32, z: i32, flags: i32, depth: i32, stand: &Stand) -> i32 {
    let share = if natural { a.natural * if a.larch_range { stand.larch(x, z) } else { 1.0 } } else { a.managed };
    if share <= 0.0 {
        return tree;
    }
    let draw = stand.map.map_or(0.5, |m| m.admixture_draw(x, z));
    if unit(noise::mix(h2 ^ ADMIXTURE_SALT)) >= share * (1.0 + draw) / 2.0 {
        return tree;
    }
    let t = pick_tree(&a.trees, flags, depth, &stand.ramp, unit(noise::mix(h2 ^ ADMIXTURE_PICK_SALT)));
    if t >= 0 { t } else { tree }
}

/// Kept candidates of the chunk (local columns `x * 16 + z`): the pattern before biome thinning (tests).
pub fn kept_candidates(world_seed: i64, chunk_x: i32, chunk_z: i32) -> Vec<i32> {
    let pattern = Pattern::new(world_seed);
    let mut out = Vec::new();
    for i in 0..CELLS {
        for j in 0..CELLS {
            let gx = chunk_x * CELLS + i;
            let gz = chunk_z * CELLS + j;
            if pattern.kept(gx, gz) {
                let h = pattern.hash(gx, gz);
                out.push((i * CELL + offset_x(h)) << 4 | (j * CELL + offset_z(h)));
            }
        }
    }
    out
}

/// Read-only view of the world's candidate pattern: the kept candidates of an area in world block coordinates, before
/// any habitat, palette or gap rule; a pure function of the world seed (kept states memoized in a shared table).
#[derive(Clone)]
pub struct Candidates {
    pattern: Pattern,
}

/// Cells of a side of a tile of [`Candidates::kept_mask`].
pub const TILE: i32 = CELLS;
const MAX_MASKS: usize = 4096;

impl Candidates {
    pub fn new(world_seed: i64) -> Self {
        Candidates { pattern: Pattern::new(world_seed) }
    }

    /// Calls the visitor for every kept candidate whose column lies in [minX, maxX] × [minZ, maxZ] (inclusive), in the
    /// order of the cells (x major).
    pub fn for_each(&self, min_x: i32, min_z: i32, max_x: i32, max_z: i32, mut visitor: impl FnMut(i32, i32)) {
        let p = &self.pattern;
        for gx in min_x.div_euclid(CELL)..=max_x.div_euclid(CELL) {
            for gz in min_z.div_euclid(CELL)..=max_z.div_euclid(CELL) {
                if !p.kept(gx, gz) {
                    continue;
                }
                let h = p.hash(gx, gz);
                let x = gx * CELL + offset_x(h);
                let z = gz * CELL + offset_z(h);
                if x >= min_x && x <= max_x && z >= min_z && z <= max_z {
                    visitor(x, z);
                }
            }
        }
    }

    /// The kept states of the cells of tile (tileX, tileZ): bit `i * TILE + j` for cell (tileX · TILE + i, tileZ · TILE + j).
    pub fn kept_mask(&self, tile_x: i32, tile_z: i32) -> i64 {
        let mut mask = 0i64;
        for i in 0..TILE {
            for j in 0..TILE {
                if self.pattern.kept(tile_x * TILE + i, tile_z * TILE + j) {
                    mask |= 1i64 << (i * TILE + j);
                }
            }
        }
        mask
    }

    /// [`Candidates::for_each`] with the kept states from a memo of tile masks owned by one thread.
    pub fn for_each_masked(
        &self,
        min_x: i32,
        min_z: i32,
        max_x: i32,
        max_z: i32,
        mut visitor: impl FnMut(i32, i32),
        masks: &mut HashMap<i64, i64>,
    ) {
        let p = &self.pattern;
        let mut tile_key = 0i64;
        let mut mask = 0i64;
        let mut any = false;
        for gx in min_x.div_euclid(CELL)..=max_x.div_euclid(CELL) {
            let tx = gx.div_euclid(TILE);
            let i = gx - tx * TILE;
            for gz in min_z.div_euclid(CELL)..=max_z.div_euclid(CELL) {
                let tz = gz.div_euclid(TILE);
                let key = (tx as i64) << 32 | (tz as i64 & 0xFFFF_FFFF);
                if !any || key != tile_key {
                    let m = match masks.get(&key) {
                        Some(&m) => m,
                        None => {
                            if masks.len() >= MAX_MASKS {
                                masks.clear();
                            }
                            let m = self.kept_mask(tx, tz);
                            masks.insert(key, m);
                            m
                        }
                    };
                    mask = m;
                    tile_key = key;
                    any = true;
                }
                if ((mask as u64) >> (i * TILE + gz - tz * TILE)) & 1 == 0 {
                    continue;
                }
                let h = p.hash(gx, gz);
                let x = gx * CELL + offset_x(h);
                let z = gz * CELL + offset_z(h);
                if x >= min_x && x <= max_x && z >= min_z && z <= max_z {
                    visitor(x, z);
                }
            }
        }
    }

    /// The chance draw in [0, 1) of the candidate of the cell holding column (x, z).
    pub fn draw(&self, x: i32, z: i32) -> f64 {
        let h = self.pattern.hash(x.div_euclid(CELL), z.div_euclid(CELL));
        unit(noise::mix(h ^ DRAW_SALT))
    }

    /// The rank value in [0, 1) of the kept candidate at column (x, z).
    pub fn rank(&self, x: i32, z: i32) -> f64 {
        let (gx, gz) = (x.div_euclid(CELL), z.div_euclid(CELL));
        self.pattern.rank(gx, gz, self.pattern.hash(gx, gz))
    }

    /// [`Candidates::rank`] without the memo (tests).
    pub fn rank_uncached(&self, x: i32, z: i32) -> f64 {
        let (gx, gz) = (x.div_euclid(CELL), z.div_euclid(CELL));
        self.pattern.rank_uncached(gx, gz, self.pattern.hash(gx, gz))
    }

    /// Whether the kept candidate at column (x, z) surely gets no tree under every rule whose chance is at most `chance`.
    pub fn treeless(&self, x: i32, z: i32, chance: f64, stand: &Stand) -> bool {
        self.draw(x, z) >= chance || stand.gap(x, z)
    }

    /// The tree of the kept candidate at world column (x, z) under the habitat code and the water depth of its column,
    /// with the conditions of its chunk: packed as in [`of`] (without the column), or -1.
    pub fn decide(&self, x: i32, z: i32, code: i32, depth: i32, palette: &Palette, stand: &Stand) -> i32 {
        let (gx, gz) = (x.div_euclid(CELL), z.div_euclid(CELL));
        decide(&self.pattern, gx, gz, self.pattern.hash(gx, gz), x, z, code, depth, palette, stand)
    }

    /// Whether the column (x, z) holds a kept candidate.
    pub fn kept(&self, x: i32, z: i32) -> bool {
        let (gx, gz) = (x.div_euclid(CELL), z.div_euclid(CELL));
        let h = self.pattern.hash(gx, gz);
        gx * CELL + offset_x(h) == x && gz * CELL + offset_z(h) == z && self.pattern.kept(gx, gz)
    }
}

fn offset_x(h: i64) -> i32 {
    (h & (CELL as i64 - 1)) as i32
}

fn offset_z(h: i64) -> i32 {
    (((h as u64) >> 8) & (CELL as u64 - 1)) as i32
}

/// Uniform value in [0, 1) from the high 53 bits of a hash.
pub fn unit(h: i64) -> f64 {
    ((h as u64) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// A memoized rank value of the candidate of cell (gx, gz) with hash h.
#[derive(Clone, Copy)]
struct RankEntry {
    gx: i32,
    gz: i32,
    h: i64,
    rank: f64,
}

/// Memo of the kept states (and the rank values) of the candidate pattern of one world seed, shared by the threads.
struct KeptTable {
    world_seed: i64,
    slots: MemoLongTable,
    ranks: MemoTable<RankEntry>,
}

const KEPT_BITS: u32 = 18;
const COORD_BITS: i32 = 26;
const COORD_MASK: i64 = (1i64 << COORD_BITS) - 1;
const RANK_BITS: u32 = 16;

static LAST_TABLE: Mutex<Option<Arc<KeptTable>>> = Mutex::new(None);

impl KeptTable {
    /// The table of a world seed (the last one asked for is kept; another seed gets a new table).
    fn of(world_seed: i64) -> Arc<KeptTable> {
        let mut last = LAST_TABLE.lock().unwrap_or_else(|e| e.into_inner());
        match &*last {
            Some(t) if t.world_seed == world_seed => t.clone(),
            _ => {
                let t = Arc::new(KeptTable {
                    world_seed,
                    slots: MemoLongTable::new(KEPT_BITS),
                    ranks: MemoTable::new(RANK_BITS),
                });
                *last = Some(t.clone());
                t
            }
        }
    }

    fn fits(g: i32) -> bool {
        g >= -(1 << (COORD_BITS - 1)) && g < 1 << (COORD_BITS - 1)
    }

    fn cell(gx: i32, gz: i32) -> i64 {
        (gx as i64 & COORD_MASK) << 38 | (gz as i64 & COORD_MASK) << 12
    }

    fn hash(gx: i32, gz: i32) -> i64 {
        noise::mix((gx as i64).wrapping_mul(H1).wrapping_add((gz as i64).wrapping_mul(H2)))
    }

    /// The memoized state of a cell: 1 kept, 0 not, -1 unknown.
    fn get(&self, gx: i32, gz: i32) -> i32 {
        if !Self::fits(gx) || !Self::fits(gz) {
            return -1;
        }
        let e = self.slots.find(Self::hash(gx, gz), Self::cell(gx, gz), !0xFFF);
        if e == 0 {
            return -1;
        }
        ((e as u64 >> 1) & 1) as i32
    }

    fn put(&self, gx: i32, gz: i32, kept: bool) {
        if Self::fits(gx) && Self::fits(gz) {
            self.slots.put(Self::hash(gx, gz), Self::cell(gx, gz) | if kept { 2 } else { 0 } | 1);
        }
    }

    fn rank_hash(gx: i32, gz: i32) -> i64 {
        noise::mix((gx as i64).wrapping_mul(H2).wrapping_add((gz as i64).wrapping_mul(H1)))
    }
}

/// The world's candidate pattern: candidate of cell (gx, gz) and its mark from a hash of (world seed, cell).
#[derive(Clone)]
struct Pattern {
    seed: i64,
    table: Arc<KeptTable>,
}

impl Pattern {
    fn new(world_seed: i64) -> Self {
        Pattern { seed: world_seed ^ SALT, table: KeptTable::of(world_seed) }
    }

    fn hash(&self, gx: i32, gz: i32) -> i64 {
        noise::mix(self.seed ^ noise::mix((gx as i64).wrapping_mul(H1).wrapping_add((gz as i64).wrapping_mul(H2))))
    }

    fn kept(&self, gx: i32, gz: i32) -> bool {
        let known = self.table.get(gx, gz);
        if known >= 0 {
            return known == 1;
        }
        let h = self.hash(gx, gz);
        let x = gx * CELL + offset_x(h);
        let z = gz * CELL + offset_z(h);
        let mut result = true;
        // With cells of 2 blocks and a spacing of 3, only the 8 neighboring cells can hold a closer candidate.
        let mut di = -1;
        while di <= 1 && result {
            for dj in -1..=1 {
                if di == 0 && dj == 0 {
                    continue;
                }
                let hn = self.hash(gx + di, gz + dj);
                let dx = (gx + di) * CELL + offset_x(hn) - x;
                let dz = (gz + dj) * CELL + offset_z(hn) - z;
                if dx * dx + dz * dz < MIN_SPACING_SQ && lower(hn, gx + di, gz + dj, h, gx, gz) && self.kept(gx + di, gz + dj) {
                    result = false;
                    break;
                }
            }
            di += 1;
        }
        self.table.put(gx, gz, result);
        result
    }

    /// Whether the candidate of cell (gx, gz) with hash h gives way in a sparse stand.
    fn thinned(&self, gx: i32, gz: i32, h: i64, spacing: f64, chance: f64) -> bool {
        let x = gx * CELL + offset_x(h);
        let z = gz * CELL + offset_z(h);
        let reach = (spacing / CELL as f64).ceil() as i32 + 1;
        let limit = spacing * spacing;
        for di in -reach..=reach {
            for dj in -reach..=reach {
                if di == 0 && dj == 0 {
                    continue;
                }
                let hn = self.hash(gx + di, gz + dj);
                let dx = (gx + di) * CELL + offset_x(hn) - x;
                let dz = (gz + dj) * CELL + offset_z(hn) - z;
                if ((dx * dx + dz * dz) as f64) < limit
                    && lower(hn, gx + di, gz + dj, h, gx, gz)
                    && unit(noise::mix(hn ^ DRAW_SALT)) < chance
                    && self.kept(gx + di, gz + dj)
                {
                    return true;
                }
            }
        }
        false
    }

    /// Rank value of the candidate of cell (gx, gz) with hash h (memoized).
    fn rank(&self, gx: i32, gz: i32, h: i64) -> f64 {
        let hash = KeptTable::rank_hash(gx, gz);
        if let Some(e) = self.table.ranks.find(hash, |e| e.gx == gx && e.gz == gz && e.h == h) {
            return e.rank;
        }
        let r = self.rank_uncached(gx, gz, h);
        self.table.ranks.put(hash, RankEntry { gx, gz, h, rank: r });
        r
    }

    /// (k + u) / n: n counts the candidate and the kept candidates within [`RANK_RADIUS`], k those with a lower draw.
    fn rank_uncached(&self, gx: i32, gz: i32, h: i64) -> f64 {
        let x = gx * CELL + offset_x(h);
        let z = gz * CELL + offset_z(h);
        let d = unit(noise::mix(h ^ DRAW_SALT));
        let reach = RANK_RADIUS / CELL + 1;
        let mut n = 1;
        let mut lower_count = 0;
        for di in -reach..=reach {
            for dj in -reach..=reach {
                if di == 0 && dj == 0 {
                    continue;
                }
                let hn = self.hash(gx + di, gz + dj);
                let dx = (gx + di) * CELL + offset_x(hn) - x;
                let dz = (gz + dj) * CELL + offset_z(hn) - z;
                if dx * dx + dz * dz > RANK_RADIUS * RANK_RADIUS || !self.kept(gx + di, gz + dj) {
                    continue;
                }
                n += 1;
                let dn = unit(noise::mix(hn ^ DRAW_SALT));
                if dn < d || dn == d && lower(hn, gx + di, gz + dj, h, gx, gz) {
                    lower_count += 1;
                }
            }
        }
        (lower_count as f64 + unit(noise::mix(h ^ RANK_SALT))) / n as f64
    }
}

/// Whether mark a (cell a) is lower than mark b (cell b); ties broken by the cell.
fn lower(a: i64, ax: i32, az: i32, b: i64, bx: i32, bz: i32) -> bool {
    match (a as u64).cmp(&(b as u64)) {
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Greater => false,
        std::cmp::Ordering::Equal => {
            if ax != bx { ax < bx } else { az < bz }
        }
    }
}

/// Tree by weight among the entries of the rule within their range and water depth, or -1.
fn pick_tree(rule: &Rule, range_flags: i32, depth: i32, ramp: &[f32; 4], pick: f64) -> i32 {
    let trees = &rule.trees;
    let mut total = 0.0;
    for i in 0..trees.len() {
        if depth <= rule.max_water_depth[i] {
            total += own(rule, i, range_flags, ramp) + alternative(rule, i, range_flags, ramp);
        }
    }
    if total <= 0.0 {
        return -1;
    }
    let mut target = pick * total;
    for i in 0..trees.len() {
        if depth > rule.max_water_depth[i] {
            continue;
        }
        target -= own(rule, i, range_flags, ramp);
        if target < 0.0 {
            return trees[i];
        }
        target -= alternative(rule, i, range_flags, ramp);
        if target < 0.0 {
            return rule.alternatives[i];
        }
    }
    -1
}

/// Weight of entry i's own species: its weight times its range ramp, 0 out of range.
fn own(rule: &Rule, i: usize, range_flags: i32, ramp: &[f32; 4]) -> f64 {
    rule.weights[i] as f64 * factor(rule.flags[i], range_flags, ramp)
}

/// Weight of entry i's alternative species: the rest of the entry's weight times the alternative's ramp.
fn alternative(rule: &Rule, i: usize, range_flags: i32, ramp: &[f32; 4]) -> f64 {
    if rule.alternatives[i] < 0 {
        return 0.0;
    }
    let rest = 1.0 - factor(rule.flags[i], range_flags, ramp);
    if rest <= 0.0 { 0.0 } else { rule.weights[i] as f64 * rest * factor(rule.alternative_flags[i], range_flags, ramp) }
}

/// Range factor of a species: 1 without a flag, 0 out of range, else the ramp of its flag bit.
fn factor(flag: i32, range_flags: i32, ramp: &[f32; 4]) -> f64 {
    if flag == 0 {
        return 1.0;
    }
    if range_flags & flag == 0 {
        return 0.0;
    }
    ramp[flag.trailing_zeros() as usize] as f64
}
