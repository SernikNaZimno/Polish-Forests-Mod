//! The saplings of the mod (Java `SpeciesSaplingBlock`, `SaplingSize`, the sapling features of `ModWorldgen` /
//! `ModTrees`): a vanilla sapling with two stages (`stage` 0–1), a random tick at light 9 with a chance of 1 in 7, bone
//! meal with a chance of 0.45, that grows a tree of a drawn size (small 25, medium 55, large 20) with room checked
//! first and smaller sizes as the fallback.
//!
//! The tree a size grows ([`SaplingTree`], the configured features `polishforests:sapling/<species>[/medium|/large]`):
//! a canopy tree of the tree planner (`ProceduralTreeFeature`) for the 19 tree species, the creeping shrub planner for
//! the dwarf mountain pine (`CreepingShrubFeature`, sizes 0.5, 0.8, 1.2), a vanilla-shaped shrub for the bird cherry and
//! the osier (`FastTreeFeature`, their configurations embedded from the generated data). The blocks are written by the
//! worldgen writers ([`trees::write_tree`], [`shrubs::place_shrub`]) through [`ObjectWorld`], which the game hook
//! implements over the live level (writing with the generation's flags 19, `UPDATE_KNOWN_SHAPE`, as Java's features
//! do).

use super::super::blocks::{shape, BlockKey};
use super::super::decoration::{tags, DecorationStats, ObjectWorld};
use super::super::random::WorldgenRandom;
use super::super::shrubs::{self, ShrubConfig};
use super::super::trees::{self, has_leaves};
use super::{int_property, own, own_path};
use pf_core::habitat::Species;
use pf_core::jmath;
use pf_core::tree::creeping_shrub_plan::{self, ShrubRequest, UNKNOWN};
use pf_core::tree::{tree_shape_plan, AgeClass, CrownLayer, SpeciesShape, TreeRequest, TreeSize, TreeVoxels};
use std::cell::RefCell;

/// Vanilla `SaplingBlock.randomTick`: the least raw brightness above the sapling for growth.
pub const GROWTH_LIGHT: i32 = 9;
/// Vanilla `SaplingBlock.randomTick`: one random tick in this many advances the sapling.
pub const GROWTH_CHANCE: i32 = 7;
/// Vanilla `SaplingBlock.isBonemealSuccess`: `nextFloat() < 0.45`.
pub const BONEMEAL_CHANCE: f64 = 0.45;
/// Vanilla `SaplingBlock.advanceTree`: the flags of the stage change (`UPDATE_INVISIBLE`).
pub const STAGE_FLAGS: i32 = 4;
/// `SpeciesSaplingBlock.REMOVE_FLAGS` / `RESET_FLAGS`: removing the sapling before the tree and putting it back.
pub const REMOVE_FLAGS: i32 = 818;
pub const RESET_FLAGS: i32 = 260;
/// The flags the tree features write with (`ProceduralTreeFeature.FLAGS`).
pub const TREE_FLAGS: i32 = 19;
/// `Block.UPDATE_ALL`: the flags of every other write of a running world.
pub const UPDATE_ALL: i32 = 3;
/// `ModTrees.DWARF_PINE_SAPLING`: the creeping shrub's size factor of each sapling size.
pub const DWARF_PINE_SIZES: [f32; 3] = [0.5, 0.8, 1.2];
/// `CreepingShrubFeature.REACH`: how far a column's ground is searched up and down from the base.
pub const CREEPING_REACH: i32 = 3;

/// `SaplingSize`: the size of the tree a sapling grows into (never stored: the order is the fallback order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SaplingSize {
    /// The pole stage (the tree of the saplings since step V7, feature `sapling/<species>`).
    Small,
    /// A young mature tree halfway between the pole stage and the large tree (`…/medium`).
    Medium,
    /// A mature open-grown tree of at most [`SaplingSize::LARGE_HEIGHT`] blocks (`…/large`).
    Large,
}

impl SaplingSize {
    pub const ALL: [SaplingSize; 3] = [SaplingSize::Small, SaplingSize::Medium, SaplingSize::Large];
    /// Largest height of a large tree before the planner's spread of ±10%, blocks.
    pub const LARGE_HEIGHT: i32 = 23;
    /// Least diameter at breast height of a medium tree before the planner's spread, cm.
    pub const MEDIUM_DBH: i32 = 24;
    /// Least diameter at breast height of a large tree before the planner's spread, cm.
    pub const LARGE_DBH: i32 = 28;
    /// Largest pole-stage height of a small tree, blocks (step F5).
    pub const SMALL_HEIGHT: i32 = 16;
    /// Least height of a large tree above the small tree's pole stage, blocks (step F6).
    pub const LARGE_GAIN: i32 = 6;
    /// The sum of the weights.
    pub const TOTAL: i32 = 100;

    pub fn ordinal(self) -> usize {
        self as usize
    }

    /// `age()`: the age class of the planner's tree.
    pub fn age(self) -> AgeClass {
        if self == SaplingSize::Small { AgeClass::POLE_STAGE } else { AgeClass::MATURE }
    }

    /// `weight()`: 25, 55, 20.
    pub fn weight(self) -> i32 {
        [25, 55, 20][self as usize]
    }

    /// `share()`.
    pub fn share(self) -> f64 {
        self.weight() as f64 / Self::TOTAL as f64
    }

    /// `smaller()`: the next smaller size, `None` for the smallest.
    pub fn smaller(self) -> Option<SaplingSize> {
        (self as usize).checked_sub(1).map(|i| Self::ALL[i])
    }

    fn suffix(self) -> &'static str {
        ["", "medium", "large"][self as usize]
    }

    /// `featurePath(speciesId)`: `sapling/<id>` or `sapling/<id>/<size>`.
    pub fn feature_path(self, species_id: &str) -> String {
        if self.suffix().is_empty() {
            format!("sapling/{species_id}")
        } else {
            format!("sapling/{species_id}/{}", self.suffix())
        }
    }

    /// `factors(species)`: the size factors of the planner's tree, rounded to hundredths, with Java's float and double
    /// steps (`TreeSize.ONE` for a species without a planner shape).
    pub fn factors(self, species: Species) -> TreeSize {
        let Some(shape) = SpeciesShape::of(species) else {
            return TreeSize::ONE;
        };
        let pole_f = shape.height.pole;
        // Math.min(float, int) is the float minimum.
        let pole = pole_f.min(Self::SMALL_HEIGHT as f32) as f64;
        if self == SaplingSize::Small {
            if pole >= pole_f as f64 {
                return TreeSize::ONE;
            }
            let h = round(pole / pole_f as f64);
            return TreeSize::new(h, 1.0, h);
        }
        let mature = shape.height.mature as f64;
        let large = mature.max(pole + Self::LARGE_GAIN as f64).min(Self::LARGE_HEIGHT as f64);
        let height = if self == SaplingSize::Large { large } else { (pole + large) / 2.0 };
        let h = round(height / mature);
        let least = f64::from(if self == SaplingSize::Large { Self::LARGE_DBH } else { Self::MEDIUM_DBH });
        // h * dbh.mature is a float product.
        let dbh = round(((h * shape.dbh.mature) as f64).max(least) / shape.dbh.mature as f64);
        TreeSize::new(h, dbh, h)
    }

    /// `draw(random)`: a size by the weights, `nextInt(100)`.
    pub fn draw(random: &mut WorldgenRandom) -> SaplingSize {
        let mut u = random.next_int_bound(Self::TOTAL);
        for s in Self::ALL {
            u -= s.weight();
            if u < 0 {
                return s;
            }
        }
        SaplingSize::Large
    }

    /// `choose(drawn, room)`: the drawn size when its tree has room, else the next smaller one that has; `None` when
    /// none has.
    pub fn choose<E>(drawn: SaplingSize, mut room: impl FnMut(SaplingSize) -> Result<bool, E>) -> Result<Option<SaplingSize>, E> {
        let mut s = Some(drawn);
        while let Some(z) = s {
            if room(z)? {
                return Ok(Some(z));
            }
            s = z.smaller();
        }
        Ok(None)
    }
}

/// `SaplingSize.round`: `Math.round(f * 100) / 100F`.
fn round(f: f64) -> f32 {
    jmath::round(f * 100.0) as f32 / 100.0
}

/// The species of a sapling block id (`polishforests:<species>_sapling`, `TreeFoliage.saplingId()`), or `None`.
pub fn sapling_species(name: &str) -> Option<Species> {
    let id = own_path(name)?.strip_suffix("_sapling")?;
    Species::ALL.iter().copied().find(|s| s.id() == id && has_leaves(*s))
}

/// `TreeFoliage.saplingId()` as a block id.
pub fn sapling_id(species: Species) -> String {
    own(&format!("{}_sapling", species.id()))
}

/// The configured feature a size of a sapling grows.
#[derive(Clone, Debug)]
pub enum SaplingTree {
    /// `polishforests:procedural_tree`: a canopy tree of the planner of the size's age class and factors.
    Procedural { species: Species, age: AgeClass, size: TreeSize },
    /// `polishforests:creeping_shrub` (the dwarf mountain pine).
    Creeping { species: Species, size: f32 },
    /// `polishforests:tree` (`FastTreeFeature`, the bird cherry and the osier).
    Shrub(ShrubConfig),
}

const BIRD_CHERRY: [&str; 3] = [
    include_str!("../../../../../src/main/generated/data/polishforests/worldgen/feature/sapling/bird_cherry.json"),
    include_str!("../../../../../src/main/generated/data/polishforests/worldgen/feature/sapling/bird_cherry/medium.json"),
    include_str!("../../../../../src/main/generated/data/polishforests/worldgen/feature/sapling/bird_cherry/large.json"),
];
const OSIER: [&str; 3] = [
    include_str!("../../../../../src/main/generated/data/polishforests/worldgen/feature/sapling/osier.json"),
    include_str!("../../../../../src/main/generated/data/polishforests/worldgen/feature/sapling/osier/medium.json"),
    include_str!("../../../../../src/main/generated/data/polishforests/worldgen/feature/sapling/osier/large.json"),
];

/// The tree of a size of the species' sapling (`SpeciesSaplingBlock.feature(level, size)`); `None` for a species
/// without a sapling (Java: a missing key, no room).
pub fn sapling_tree(species: Species, size: SaplingSize) -> Option<SaplingTree> {
    if !has_leaves(species) {
        return None;
    }
    let i = size.ordinal();
    match species {
        Species::DWARF_MOUNTAIN_PINE => Some(SaplingTree::Creeping { species, size: DWARF_PINE_SIZES[i] }),
        Species::BIRD_CHERRY => ShrubConfig::from_json(BIRD_CHERRY[i]).ok().map(SaplingTree::Shrub),
        Species::OSIER => ShrubConfig::from_json(OSIER[i]).ok().map(SaplingTree::Shrub),
        _ if SpeciesShape::supported(species) => {
            Some(SaplingTree::Procedural { species, age: size.age(), size: size.factors(species) })
        }
        _ => None,
    }
}

/// `ProceduralTreeFeature.plan`: the planner's lone, open-grown canopy tree with its trunk base at `origin` (a pure
/// function of the seed, the position and the configuration).
pub fn plan(seed: i64, species: Species, age: AgeClass, size: TreeSize, origin: [i32; 3]) -> TreeVoxels {
    tree_shape_plan::plan(&TreeRequest::new(species, CrownLayer::CANOPY, age, seed, origin[0], origin[1], origin[2]).with_size(size))
}

/// `ProceduralTreeFeature.woodFits`: every wood block below `max_y` (exclusive) and `free`, the block at `origin`
/// (the sapling) excepted.
pub fn wood_fits<E>(
    v: &TreeVoxels,
    origin: [i32; 3],
    max_y: i32,
    mut free: impl FnMut([i32; 3]) -> Result<bool, E>,
) -> Result<bool, E> {
    for i in 0..v.wood_count() {
        let pos = [v.x() + v.wood_x(i), v.y() + v.wood_y(i), v.z() + v.wood_z(i)];
        if pos == origin {
            continue;
        }
        if pos[1] >= max_y || !free(pos)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Air or a block trees replace (`ProceduralTreeFeature.replaceable`, `CreepingShrubFeature.free`).
fn free<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<bool, W::Error> {
    let p = w.probe(pos)?;
    Ok(p.air || p.replaceable_by_trees)
}

fn below(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] - 1, pos[2]]
}

/// `ProceduralTreeFeature.fits`: ground below and every wood block of the planned tree inside the build height on air
/// or a block trees replace; the block at `origin` counts as free. Leaves need no room.
pub fn fits<W: ObjectWorld>(w: &mut W, species: Species, age: AgeClass, size: TreeSize, origin: [i32; 3]) -> Result<bool, W::Error> {
    if origin[1] <= w.min_y() || !shrubs::ground(w, below(origin))? {
        return Ok(false);
    }
    let v = plan(w.seed(), species, age, size, origin);
    let max_y = w.max_y();
    wood_fits(&v, origin, max_y, |p| free(w, p))
}

/// `SpeciesSaplingBlock.hasRoom(level, pos, size)`: the planner's check for a procedural tree, always true for the
/// other feature types (vanilla behaviour), false without a feature.
pub fn has_room<W: ObjectWorld>(w: &mut W, pos: [i32; 3], species: Species, size: SaplingSize) -> Result<bool, W::Error> {
    match sapling_tree(species, size) {
        None => Ok(false),
        Some(SaplingTree::Procedural { species, age, size }) => fits(w, species, age, size, pos),
        Some(_) => Ok(true),
    }
}

/// The ground of a column of the creeping shrub in a world (`CreepingShrubFeature.plan(level, origin)`): the free
/// height relative to the base, searched from `REACH` above down to `REACH` below, `UNKNOWN` on leaves, logs, fluid or
/// a top that is not sturdy.
fn creeping_ground<W: ObjectWorld>(w: &mut W, x: i32, oy: i32, z: i32) -> Result<i32, W::Error> {
    for dy in (-CREEPING_REACH..=CREEPING_REACH).rev() {
        let pos = [x, oy + dy - 1, z];
        let p = w.probe(pos)?;
        if p.air || p.replaceable_by_trees && !p.leaves {
            continue;
        }
        let k = w.block(pos)?;
        if p.leaves || w.is(pos, tags::LOGS)? || !shape::fluid_empty(&k) || !shape::sturdy_up(&k) {
            return Ok(UNKNOWN);
        }
        return Ok(dy);
    }
    Ok(UNKNOWN)
}

/// `Feature.place` of a sapling's tree at `origin` (the sapling already removed): whether it grew.
///
/// - Procedural (`ProceduralTreeFeature.place`): the base free with ground below, the planned tree written
///   ([`trees::write_tree`]); farmland below turns into dirt.
/// - Creeping (`CreepingShrubFeature.place` outside generation): the shrub on the ground of the world.
/// - Shrub (`FastTreeFeature.place`): [`shrubs::place_shrub`] with the growth's random source.
pub fn place<W: ObjectWorld>(w: &mut W, tree: &SaplingTree, origin: [i32; 3], random: &mut WorldgenRandom) -> Result<bool, W::Error> {
    let below = below(origin);
    match tree {
        SaplingTree::Procedural { species, age, size } => {
            if origin[1] <= w.min_y() || !free(w, origin)? || !shrubs::ground(w, below)? {
                return Ok(false);
            }
            let v = plan(w.seed(), *species, *age, *size, origin);
            let (wood, _) = trees::write_tree(w, &v, *species, CrownLayer::CANOPY, *age)?;
            if wood == 0 {
                return Ok(false);
            }
            if w.block(below)?.is("minecraft:farmland") {
                w.set(below, &BlockKey::of("minecraft:dirt"))?;
            }
            Ok(true)
        }
        SaplingTree::Creeping { species, size } => {
            if origin[1] <= w.min_y() || !free(w, origin)? || !shrubs::ground(w, below)? {
                return Ok(false);
            }
            let seed = w.seed();
            let v = {
                let cell = RefCell::new(&mut *w);
                let error = RefCell::new(None);
                let ground = |dx: i32, dz: i32| -> i32 {
                    if error.borrow().is_some() {
                        return UNKNOWN;
                    }
                    let mut world = cell.borrow_mut();
                    match creeping_ground(&mut **world, origin[0] + dx, origin[1], origin[2] + dz) {
                        Ok(g) => g,
                        Err(e) => {
                            *error.borrow_mut() = Some(e);
                            UNKNOWN
                        }
                    }
                };
                let v = creeping_shrub_plan::plan(&ShrubRequest {
                    seed,
                    x: origin[0],
                    y: origin[1],
                    z: origin[2],
                    size: *size,
                    ground: &ground,
                });
                if let Some(e) = error.into_inner() {
                    return Err(e);
                }
                v
            };
            let (wood, _) = trees::write_tree(w, &v, *species, CrownLayer::REGENERATION, AgeClass::MATURE)?;
            Ok(wood > 0)
        }
        SaplingTree::Shrub(config) => shrubs::place_shrub(w, config, random, origin, &mut DecorationStats::default()),
    }
}

/// `SpeciesSaplingBlock.grow`: grows the tree of the drawn size at `pos`, or the next smaller size that has room. For
/// each try the sapling is removed ([`REMOVE_FLAGS`]; a sapling holds no fluid, so air) and the tree placed; when the
/// feature fails the sapling `state` is put back ([`RESET_FLAGS`]): a procedural tree then stays a sapling (a smaller
/// one would fail alike), the other features try the next smaller size with room. Returns the size grown, or `None`
/// when the sapling stays a sapling.
pub fn grow<W: ObjectWorld>(
    w: &mut W,
    pos: [i32; 3],
    state: &BlockKey,
    species: Species,
    random: &mut WorldgenRandom,
    drawn: SaplingSize,
) -> Result<Option<SaplingSize>, W::Error> {
    let grown = grow_flagged(w, pos, state, species, random, drawn);
    w.write_flags(UPDATE_ALL);
    grown
}

/// [`grow`] with the flags of each write; the caller puts [`UPDATE_ALL`] back.
fn grow_flagged<W: ObjectWorld>(
    w: &mut W,
    pos: [i32; 3],
    state: &BlockKey,
    species: Species,
    random: &mut WorldgenRandom,
    drawn: SaplingSize,
) -> Result<Option<SaplingSize>, W::Error> {
    let mut s = SaplingSize::choose(drawn, |z| has_room(w, pos, species, z))?;
    while let Some(size) = s {
        let Some(tree) = sapling_tree(species, size) else {
            return Ok(None);
        };
        w.write_flags(REMOVE_FLAGS);
        w.set(pos, &BlockKey::of("minecraft:air"))?;
        // The tree's blocks know their shapes (`KNOWN_SHAPE`): no neighbour of a new leaf recomputes its distance.
        w.write_flags(TREE_FLAGS);
        if place(w, &tree, pos, random)? {
            return Ok(Some(size));
        }
        w.write_flags(RESET_FLAGS);
        w.set(pos, state)?;
        if matches!(tree, SaplingTree::Procedural { .. }) {
            return Ok(None);
        }
        s = match size.smaller() {
            None => None,
            Some(smaller) => SaplingSize::choose(smaller, |z| has_room(w, pos, species, z))?,
        };
    }
    Ok(None)
}

/// What [`advance`] did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Advance {
    /// Stage 0 became stage 1 (written with [`STAGE_FLAGS`]).
    Staged,
    /// The sapling grew into a tree of this size.
    Grew(SaplingSize),
    /// Stage 1, but no size had room or the feature failed: the sapling stays.
    Stayed,
    /// Not one of the mod's saplings.
    NotASapling,
}

/// `SpeciesSaplingBlock.advanceTree`: stage 0 goes to stage 1; stage 1 draws the size ([`SaplingSize::draw`]) and
/// grows ([`grow`]).
pub fn advance<W: ObjectWorld>(w: &mut W, pos: [i32; 3], random: &mut WorldgenRandom) -> Result<Advance, W::Error> {
    let state = (*w.block(pos)?).clone();
    let Some(species) = sapling_species(&state.name) else {
        return Ok(Advance::NotASapling);
    };
    if int_property(&state, "stage").unwrap_or(0) == 0 {
        w.write_flags(STAGE_FLAGS);
        let staged = w.set(pos, &state.with("stage", 1));
        w.write_flags(UPDATE_ALL);
        staged?;
        return Ok(Advance::Staged);
    }
    let drawn = SaplingSize::draw(random);
    Ok(match grow(w, pos, &state, species, random, drawn)? {
        Some(s) => Advance::Grew(s),
        None => Advance::Stayed,
    })
}

/// Vanilla `SaplingBlock.randomTick`: with the raw brightness above at least [`GROWTH_LIGHT`] and `nextInt(7) == 0`
/// (drawn only in the light) the sapling advances; `None` when it does not.
pub fn random_tick<W: ObjectWorld>(
    w: &mut W,
    pos: [i32; 3],
    light_above: i32,
    random: &mut WorldgenRandom,
) -> Result<Option<Advance>, W::Error> {
    if light_above >= GROWTH_LIGHT && random.next_int_bound(GROWTH_CHANCE) == 0 {
        return advance(w, pos, random).map(Some);
    }
    Ok(None)
}

/// `SpeciesSaplingBlock.isValidBonemealTarget`: vanilla's (always) and, on the server only, room for the small tree
/// (on the client the answer is false).
pub fn bonemeal_target<W: ObjectWorld>(w: &mut W, pos: [i32; 3], species: Species, server: bool) -> Result<bool, W::Error> {
    if !server {
        return Ok(false);
    }
    has_room(w, pos, species, SaplingSize::Small)
}

/// Vanilla `SaplingBlock.isBonemealSuccess`: `level.random.nextFloat() < 0.45`. On success the bone meal performs
/// [`advance`].
pub fn bonemeal_success(random: &mut WorldgenRandom) -> bool {
    (random.next_float() as f64) < BONEMEAL_CHANCE
}

/// The sapling's survival (vanilla `VegetationBlock`): the block below in `#minecraft:supports_vegetation`.
pub fn survives<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<bool, W::Error> {
    w.is(below(pos), tags::SUPPORTS_VEGETATION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_their_order() {
        assert_eq!(SaplingSize::ALL.iter().map(|s| s.weight()).sum::<i32>(), SaplingSize::TOTAL);
        assert_eq!(SaplingSize::Large.smaller(), Some(SaplingSize::Medium));
        assert_eq!(SaplingSize::Small.smaller(), None);
        assert_eq!(SaplingSize::Medium.feature_path("oak"), "sapling/oak/medium");
        assert_eq!(SaplingSize::Small.feature_path("oak"), "sapling/oak");
        let none: Result<_, ()> = SaplingSize::choose(SaplingSize::Small, |s| Ok(s != SaplingSize::Small));
        assert_eq!(none, Ok(None));
        let medium: Result<_, ()> = SaplingSize::choose(SaplingSize::Large, |s| Ok(s != SaplingSize::Large));
        assert_eq!(medium, Ok(Some(SaplingSize::Medium)));
    }

    #[test]
    fn every_sapling_has_a_tree_of_each_size() {
        for &s in Species::ALL {
            for z in SaplingSize::ALL {
                assert_eq!(sapling_tree(s, z).is_some(), has_leaves(s), "{} {z:?}", s.id());
            }
        }
        assert_eq!(sapling_species("polishforests:oak_sapling"), Some(Species::OAK));
        assert_eq!(sapling_species("minecraft:oak_sapling"), None);
    }
}
