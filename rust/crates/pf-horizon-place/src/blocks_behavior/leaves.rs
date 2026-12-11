//! The leaves of the mod's species (Java `SpeciesLeavesBlock`, `MarcescentLeavesBlock`, `TreeFoliage`) and the vanilla
//! `LeavesBlock` rules they build on: the distance 1–7 to the nearest wood through leaves, `persistent` (a leaf a player
//! placed never decays), the decay at distance 7, plus the mod's quick fall of a cut-off leaf (step G1) and the search
//! that checks the stored distance before a leaf falls ([`reach`]).
//!
//! The rules that read the world take an [`ObjectWorld`]; "wood" is a block in
//! `#minecraft:prevents_nearby_leaf_decay` ([`PREVENTS_NEARBY_LEAF_DECAY`], which holds the logs and, through the
//! species' log tags, the mod's trunks and root flares).

use super::super::blocks::BlockKey;
use super::super::decoration::ObjectWorld;
use super::super::random::WorldgenRandom;
use super::super::trees::{has_leaves, marcescent_species};
use super::{bool_property, int_property, own, own_path, Direction};
use pf_core::habitat::Species;
use std::collections::HashSet;

/// `LeavesBlock.DECAY_DISTANCE`.
pub const DECAY_DISTANCE: i32 = 7;
/// `SpeciesLeavesBlock.FALL_MIN` / `FALL_MAX`: the delay of the quick fall of a cut-off leaf, ticks (step G1).
pub const FALL_MIN: i32 = 2;
pub const FALL_MAX: i32 = 40;
/// `FoliageCurve.PHASES`: the values 0–3 of the `phase` property.
pub const PHASES: i32 = 4;
/// `ModBlocks.LEAF_PARTICLES` / `NEEDLE_PARTICLES`: the chance of a falling leaf particle per animate tick
/// (`TintedParticleLeavesBlock`).
pub const LEAF_PARTICLES: f32 = 0.01;
pub const NEEDLE_PARTICLES: f32 = 0.002;
/// The tag of the blocks that keep leaves from decaying.
pub const PREVENTS_NEARBY_LEAF_DECAY: &str = "minecraft:prevents_nearby_leaf_decay";
/// `Block.UPDATE_ALL`: the flags of the distance update and of a reconnected leaf.
pub const UPDATE_ALL: i32 = 3;

// ---------------------------------------------------------------------------------------------------- TreeFoliage

/// The species of a leaf block id (`polishforests:<species>_leaves`), or `None`.
pub fn leaves_species(name: &str) -> Option<Species> {
    let id = own_path(name)?.strip_suffix("_leaves")?;
    Species::ALL.iter().copied().find(|s| s.id() == id && has_leaves(*s))
}

/// `TreeFoliage.leavesId()` as a block id.
pub fn leaves_id(species: Species) -> String {
    own(&format!("{}_leaves", species.id()))
}

/// `TreeFoliage.conifer()` (not `FoliageCurve.conifer`, which leaves out the larch): the Scots pine, the spruce, the fir, the dwarf mountain pine, the stone pine, the larch.
pub fn conifer(species: Species) -> bool {
    matches!(
        species,
        Species::SCOTS_PINE | Species::SPRUCE | Species::FIR | Species::DWARF_MOUNTAIN_PINE | Species::STONE_PINE | Species::LARCH
    )
}

/// `TreeFoliage.evergreen()`: every conifer but the larch.
pub fn evergreen(species: Species) -> bool {
    conifer(species) && species != Species::LARCH
}

/// The falling leaf particle chance the species' leaves are registered with (`ModBlocks.registerContent`); the
/// seasonal chance of the Polska world is [`season::leaves::chance`](super::super::season::leaves::chance).
pub fn particle_chance(species: Species) -> f32 {
    if conifer(species) { NEEDLE_PARTICLES } else { LEAF_PARTICLES }
}

/// `MarcescentLeavesBlock.marcescent(state)`: the leaf keeps its dead leaves (false for a block without the property).
pub fn marcescent(state: &BlockKey) -> bool {
    bool_property(state, "marcescent")
}

// ------------------------------------------------------------------------------------------------ vanilla distance

/// What a neighbour is for the leaf distance (`LeavesBlock.getOptionalDistanceAt`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafNeighbor {
    /// In `#minecraft:prevents_nearby_leaf_decay`: distance 0.
    Wood,
    /// A block with the `distance` property (leaves): its distance.
    Leaf(i32),
    /// Anything else: no distance (counts as 7).
    Other,
}

impl LeafNeighbor {
    /// The neighbour kind of a state; `prevents_decay` whether it is in [`PREVENTS_NEARBY_LEAF_DECAY`].
    pub fn of(k: &BlockKey, prevents_decay: bool) -> LeafNeighbor {
        if prevents_decay {
            return LeafNeighbor::Wood;
        }
        int_property(k, "distance").map_or(LeafNeighbor::Other, LeafNeighbor::Leaf)
    }

    /// `LeavesBlock.getDistanceAt`.
    pub fn distance(self) -> i32 {
        match self {
            LeafNeighbor::Wood => 0,
            LeafNeighbor::Leaf(d) => d,
            LeafNeighbor::Other => DECAY_DISTANCE,
        }
    }
}

/// `LeavesBlock.updateDistance`: one more than the nearest neighbour's distance, at most 7 (the neighbours in the
/// order of `Direction.values()`; Java stops reading at 1).
pub fn updated_distance(neighbors: impl IntoIterator<Item = LeafNeighbor>) -> i32 {
    let mut i = DECAY_DISTANCE;
    for n in neighbors {
        i = i.min(n.distance() + 1);
        if i == 1 {
            break;
        }
    }
    i
}

/// The state with a distance.
pub fn with_distance(state: &BlockKey, distance: i32) -> BlockKey {
    state.clone().with("distance", distance)
}

/// `LeavesBlock.decaying`: not persistent and at the decay distance. Also `isRandomlyTicking`.
pub fn decaying(state: &BlockKey) -> bool {
    !bool_property(state, "persistent") && int_property(state, "distance") == Some(DECAY_DISTANCE)
}

/// `LeavesBlock.updateShape`: whether a neighbour change schedules the distance tick (delay 1): unless the neighbour
/// is wood and this leaf already has distance 1. (A waterlogged leaf also schedules the water tick.)
pub fn update_schedules_tick(state: &BlockKey, neighbor: LeafNeighbor) -> bool {
    let i = neighbor.distance() + 1;
    i != 1 || int_property(state, "distance") != Some(i)
}

/// `LeavesBlock.getStateForPlacement` of the mod's leaves: persistent, waterlogged as the fluid there, the distance of
/// the neighbours; phase 0 (`SpeciesLeavesBlock`) and not marcescent (`MarcescentLeavesBlock`).
pub fn placement_state(species: Species, water: bool, neighbors: impl IntoIterator<Item = LeafNeighbor>) -> BlockKey {
    let k = BlockKey::of(leaves_id(species))
        .with("persistent", true)
        .with("waterlogged", water)
        .with("phase", 0)
        .with("distance", updated_distance(neighbors));
    if marcescent_species(species) { k.with("marcescent", false) } else { k }
}

/// The neighbour kind of the block at `pos` in a world.
pub fn neighbor_at<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<LeafNeighbor, W::Error> {
    let prevents = w.is(pos, PREVENTS_NEARBY_LEAF_DECAY)?;
    let k = w.block(pos)?;
    Ok(LeafNeighbor::of(&k, prevents))
}

/// `LeavesBlock.updateDistance` in a world.
pub fn distance_at<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<i32, W::Error> {
    let mut i = DECAY_DISTANCE;
    for d in Direction::ALL {
        i = i.min(neighbor_at(w, d.relative(pos))?.distance() + 1);
        if i == 1 {
            break;
        }
    }
    Ok(i)
}

// ---------------------------------------------------------------------------------------------- the mod's leaves

/// `SpeciesLeavesBlock.reach`: the distance of the leaf at `start` from the nearest wood through blocks with a leaf
/// distance, 1–6, or [`DECAY_DISTANCE`] when no wood is that near; unlike the vanilla update it does not trust the
/// stored distances. A breadth-first search ring by ring, the neighbours in the order of the directions.
pub fn reach<E>(start: [i32; 3], mut at: impl FnMut([i32; 3]) -> Result<LeafNeighbor, E>) -> Result<i32, E> {
    let mut seen = HashSet::new();
    seen.insert(start);
    let mut ring = vec![start];
    let mut d = 1;
    while d < DECAY_DISTANCE && !ring.is_empty() {
        let mut next = Vec::new();
        for &p in &ring {
            for dir in Direction::ALL {
                let q = dir.relative(p);
                if !seen.insert(q) {
                    continue;
                }
                match at(q)? {
                    LeafNeighbor::Wood => return Ok(d),
                    LeafNeighbor::Leaf(_) => next.push(q),
                    LeafNeighbor::Other => {}
                }
            }
        }
        ring = next;
        d += 1;
    }
    Ok(DECAY_DISTANCE)
}

/// What a tick did to a leaf.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeafOutcome {
    /// Nothing more to do (still connected, persistent, or not a leaf).
    Kept,
    /// The leaf has just reached the decay distance: schedule a tick of the block after this many ticks.
    Rescheduled(i32),
    /// The search found wood nearer than the stored distance: the leaf now has this distance (written).
    Reconnected(i32),
    /// The leaf falls: the hook drops its resources (loot) and removes the block (`removeBlock(pos, false)`).
    Dropped,
}

/// `SpeciesLeavesBlock.fallOrReconnect`: a leaf at the decay distance takes its true distance if wood is within
/// six steps ([`reach`]), else it falls.
pub fn fall_or_reconnect<W: ObjectWorld>(w: &mut W, pos: [i32; 3], state: &BlockKey) -> Result<LeafOutcome, W::Error> {
    let d = reach(pos, |p| neighbor_at(w, p))?;
    if d < DECAY_DISTANCE {
        w.set(pos, &with_distance(state, d))?;
        return Ok(LeafOutcome::Reconnected(d));
    }
    Ok(LeafOutcome::Dropped)
}

/// `SpeciesLeavesBlock.tick` (the scheduled tick): the vanilla distance update (written with [`UPDATE_ALL`]), then the
/// quick fall: a leaf that was at the decay distance before this tick and still is falls or reconnects now; one that
/// has just reached it gets a tick `FALL_MIN + nextInt(FALL_MAX - FALL_MIN + 1)` later.
pub fn scheduled_tick<W: ObjectWorld>(w: &mut W, pos: [i32; 3], random: &mut WorldgenRandom) -> Result<LeafOutcome, W::Error> {
    let state = (*w.block(pos)?).clone();
    if leaves_species(&state.name).is_none() {
        return Ok(LeafOutcome::Kept);
    }
    let now = with_distance(&state, distance_at(w, pos)?);
    w.set(pos, &now)?;
    if !decaying(&now) {
        return Ok(LeafOutcome::Kept);
    }
    if decaying(&state) {
        return fall_or_reconnect(w, pos, &now);
    }
    Ok(LeafOutcome::Rescheduled(FALL_MIN + random.next_int_bound(FALL_MAX - FALL_MIN + 1)))
}

/// `SpeciesLeavesBlock.randomTick`: a decaying leaf falls or reconnects ([`fall_or_reconnect`]); vanilla's random
/// tick does nothing else (it only acts on decaying leaves).
pub fn random_tick<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<LeafOutcome, W::Error> {
    let state = (*w.block(pos)?).clone();
    if leaves_species(&state.name).is_none() || !decaying(&state) {
        return Ok(LeafOutcome::Kept);
    }
    fall_or_reconnect(w, pos, &state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanilla_distance_rules() {
        use LeafNeighbor::*;
        assert_eq!(updated_distance([Other, Leaf(3), Wood, Leaf(1)]), 1);
        assert_eq!(updated_distance([Other, Leaf(3), Leaf(5)]), 4);
        assert_eq!(updated_distance([Other; 6]), 7);
        let leaf = BlockKey::of("polishforests:oak_leaves").with("distance", 7).with("persistent", false);
        assert!(decaying(&leaf));
        assert!(!decaying(&leaf.clone().with("persistent", true)));
        assert!(!update_schedules_tick(&leaf.clone().with("distance", 1), Wood));
        assert!(update_schedules_tick(&leaf, Wood));
        let placed = placement_state(Species::OAK, false, [Wood]);
        assert_eq!(placed.to_string(), "polishforests:oak_leaves[distance=1,marcescent=false,persistent=true,phase=0,waterlogged=false]");
        assert_eq!(leaves_species("polishforests:bird_cherry_leaves"), Some(Species::BIRD_CHERRY));
        assert_eq!(leaves_species("polishforests:hazel_leaves"), None);
        assert!(evergreen(Species::FIR) && !evergreen(Species::LARCH) && conifer(Species::LARCH));
    }
}
