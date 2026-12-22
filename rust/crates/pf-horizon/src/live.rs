//! The mod's blocks in a running world (step R6a-2): the block behaviour of `place::blocks_behavior` over a live
//! server level, for the bundle's hooks (`rust/horizon-bundle/polish_forests/blocks_*.rs`). The hooks implement
//! [`LiveLevel`] over Horizon's level and call the functions here:
//!
//! - [`random_tick`]: saplings grow into the planner's trees (the content mod turns their random ticks on; the hook
//!   takes every one, so the template never grows a vanilla oak), leaves at the decay distance reconnect, bilberries
//!   ripen and drop their fruit with the season;
//! - [`scheduled_tick`]: the quick fall of cut leaves;
//! - [`bonemeal_target`], [`bonemeal_success`], [`perform_bonemeal`]: saplings and bilberries;
//! - [`axe_use`]: the sneaking axe thins a trunk, the axe strips the mod's trunks.

use super::blocks::BlockStates;
use super::hw::registry::{BlockRegistry, BlockStateId};
use super::place::blocks::BlockKey;
use super::place::blocks_behavior::{bool_property, leaves, sapling, trunk};
use super::place::decoration::{ObjectWorld, Probe};
use super::place::random::WorldgenRandom;
use super::place::season::{self, calendar::SeasonState, random::XoroshiroSource};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};

/// `Block.UPDATE_ALL`.
pub const UPDATE_ALL: i32 = 3;
/// `Block.UPDATE_CLIENTS`.
pub const UPDATE_CLIENTS: i32 = 2;

/// A server level as the block behaviour needs it.
pub trait LiveLevel {
    fn registry(&self) -> &'static BlockRegistry;
    /// The block at a position; `None` where the chunk isn't loaded or out of the level.
    fn state(&self, pos: [i32; 3]) -> Option<BlockStateId>;
    /// `Level.setBlock(pos, state, flags)`.
    fn set_state(&mut self, pos: [i32; 3], state: BlockStateId, flags: i32) -> bool;
    /// Whether block `block` (`polishforests:oak_sapling`) is in block tag `tag` (`minecraft:dirt`).
    fn in_tag(&self, block: &str, tag: &str) -> bool;
    fn seed(&self) -> i64;
    /// The lowest block Y and the height of the level.
    fn height(&self) -> (i32, i32);
    /// `Level.getMaxLocalRawBrightness(pos)`: block light, or sky light less the darkening.
    fn raw_brightness(&self, pos: [i32; 3]) -> i32;
    /// `Level.getOverworldClockTime()`.
    fn day_time(&self) -> i64;
    /// `Level.isClientSide`.
    fn client(&self) -> bool;
    /// Schedules a tick of block `block` at `pos` in `delay` ticks.
    fn schedule(&mut self, pos: [i32; 3], block: &str, delay: i32) -> bool;
    /// `Level.destroyBlock(pos, true)`: drops the block's loot and removes it.
    fn destroy(&mut self, pos: [i32; 3]) -> bool;
}

/// The block states of the registry the game holds (one per registry: a new world of another content set rebuilds it).
fn states(registry: &'static BlockRegistry) -> Option<Arc<BlockStates>> {
    static STATES: Mutex<Option<(usize, Arc<BlockStates>)>> = Mutex::new(None);
    let mut s = STATES.lock().unwrap_or_else(|p| p.into_inner());
    let key = registry as *const BlockRegistry as usize;
    if let Some((k, states)) = &*s {
        if *k == key {
            return Some(states.clone());
        }
    }
    let states = Arc::new(BlockStates::new(registry).ok()?);
    *s = Some((key, states.clone()));
    Some(states)
}

/// A block outside the loaded chunks: the behaviour stops (as a world read that fails).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unloaded;

/// [`ObjectWorld`] over a live level: writes with [`UPDATE_ALL`] unless the behaviour names other flags
/// (`write_flags`: the sapling's stage, its removal and the tree it grows).
pub struct LiveWorld<'a, L: LiveLevel + ?Sized> {
    level: &'a mut L,
    blocks: Arc<BlockStates>,
    flags: i32,
}

impl<'a, L: LiveLevel + ?Sized> LiveWorld<'a, L> {
    pub fn new(level: &'a mut L) -> Option<Self> {
        let blocks = states(level.registry())?;
        Some(LiveWorld { level, blocks, flags: UPDATE_ALL })
    }

    fn key(&self, id: BlockStateId) -> Result<Arc<BlockKey>, Unloaded> {
        self.blocks.key(id).map_err(|_| Unloaded)
    }

    fn name(&self, id: BlockStateId) -> Option<&'static str> {
        self.level.registry().state(id).map(|s| s.name.as_str())
    }
}

impl<L: LiveLevel + ?Sized> ObjectWorld for LiveWorld<'_, L> {
    type Error = Unloaded;

    fn seed(&self) -> i64 {
        self.level.seed()
    }

    fn min_y(&self) -> i32 {
        self.level.height().0
    }

    fn max_y(&self) -> i32 {
        let (min, height) = self.level.height();
        min + height - 1
    }

    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Unloaded> {
        let id = self.level.state(pos).ok_or(Unloaded)?;
        if self.blocks.is_air(id) {
            return Ok(Probe { air: true, ..Probe::default() });
        }
        let name = self.name(id).ok_or(Unloaded)?;
        Ok(Probe {
            air: false,
            replaceable_by_trees: self.level.in_tag(name, "minecraft:replaceable_by_trees"),
            leaves: self.level.in_tag(name, "minecraft:leaves"),
        })
    }

    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<BlockKey>, Unloaded> {
        let id = self.level.state(pos).ok_or(Unloaded)?;
        self.key(id)
    }

    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, Unloaded> {
        let id = self.level.state(pos).ok_or(Unloaded)?;
        let name = self.name(id).ok_or(Unloaded)?;
        Ok(self.level.in_tag(name, tag))
    }

    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), Unloaded> {
        let id = self.blocks.resolve(block).map_err(|_| Unloaded)?;
        self.level.set_state(pos, id, self.flags);
        Ok(())
    }

    fn write_flags(&mut self, flags: i32) {
        self.flags = flags;
    }
}

/// The random of a block's tick: vanilla's level random is not ours to draw from, so each tick takes its own stream
/// (seeded by the world seed, the position and a running counter).
fn tick_random(seed: i64, pos: [i32; 3]) -> WorldgenRandom {
    static COUNTER: AtomicI64 = AtomicI64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let h = seed
        ^ (pos[0] as i64).wrapping_mul(3_129_871)
        ^ (pos[2] as i64).wrapping_mul(116_129_781)
        ^ (pos[1] as i64).wrapping_mul(0x5DEE_CE66)
        ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64);
    WorldgenRandom::new(h)
}

fn game_random(seed: i64, pos: [i32; 3]) -> XoroshiroSource {
    let mut r = tick_random(seed, pos);
    XoroshiroSource::new(r.next_long(), r.next_long())
}

fn above(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] + 1, pos[2]]
}

fn is_berry_shrub(name: &str) -> bool {
    season::fruit::BERRY_BLOCKS.contains(&name)
}

/// `native_random_tick`: true when the hook handled the tick (the block's own random tick is skipped).
pub fn random_tick<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], state: BlockStateId) -> bool {
    let seed = level.seed();
    let light = level.raw_brightness(above(pos));
    let day_time = level.day_time();
    let Some(mut w) = LiveWorld::new(level) else { return false };
    let Ok(key) = w.key(state) else { return false };
    if sapling::sapling_species(&key.name).is_some() {
        let _ = sapling::random_tick(&mut w, pos, light, &mut tick_random(seed, pos));
        return true;
    }
    if leaves::leaves_species(&key.name).is_some() {
        // A leaf that reconnects is ours; one that falls is left to the template's decay (its loot).
        return leaves::decaying(&key) && matches!(leaves::random_tick(&mut w, pos), Ok(leaves::LeafOutcome::Reconnected(_)));
    }
    if is_berry_shrub(&key.name) {
        let sub = SeasonState::built_in(day_time).sub_season;
        let berries = bool_property(&key, season::fruit::BERRIES);
        if let Some(now) = season::fruit::berry_random_tick(sub, berries, pos[0], pos[1], pos[2], &mut game_random(seed, pos)) {
            if let Ok(id) = w.blocks.resolve(&(*key).clone().with(season::fruit::BERRIES, now)) {
                w.level.set_state(pos, id, UPDATE_CLIENTS);
            }
        }
        return true;
    }
    false
}

/// `native_tick_block` for the mod's leaves (`SpeciesLeavesBlock.tick`): the distance update and the quick fall of a
/// leaf cut off from its tree. True when handled.
pub fn scheduled_tick<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], state: BlockStateId) -> bool {
    let seed = level.seed();
    let Some(mut w) = LiveWorld::new(level) else { return false };
    let Ok(key) = w.key(state) else { return false };
    if leaves::leaves_species(&key.name).is_none() {
        return false;
    }
    match leaves::scheduled_tick(&mut w, pos, &mut tick_random(seed, pos)) {
        Ok(leaves::LeafOutcome::Rescheduled(delay)) => {
            w.level.schedule(pos, &key.name, delay);
        }
        Ok(leaves::LeafOutcome::Dropped) => {
            w.level.destroy(pos);
        }
        _ => {}
    }
    true
}

/// `native_is_valid_bonemeal_target`: `None` for blocks not the mod's growing ones.
pub fn bonemeal_target<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], state: BlockStateId) -> Option<bool> {
    let client = level.client();
    let day_time = level.day_time();
    // In Java only the saplings, the bilberry and the flower beds (`SeasonalPlantBlock`) take bone meal. Every other
    // block of the mod refuses it here, or its template would act (the bush of the herbs spreads to a neighbour).
    let refused = {
        let s = level.registry().state(state)?;
        let ours = s.name.starts_with("polishforests:");
        let flower_bed = s.properties.contains_key("flower_amount");
        (ours && !flower_bed).then_some(false)
    };
    let Some(mut w) = LiveWorld::new(level) else { return refused };
    let Ok(key) = w.key(state) else { return refused };
    if let Some(species) = sapling::sapling_species(&key.name) {
        return Some(sapling::bonemeal_target(&mut w, pos, species, !client).unwrap_or(false));
    }
    if is_berry_shrub(&key.name) {
        let sub = SeasonState::built_in(day_time).sub_season;
        return Some(season::fruit::berry_bonemeal_valid(sub, bool_property(&key, season::fruit::BERRIES)));
    }
    refused
}

/// `native_is_bonemeal_success`: `None` for blocks not the mod's growing ones.
pub fn bonemeal_success<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], state: BlockStateId) -> Option<bool> {
    let seed = level.seed();
    let blocks = states(level.registry())?;
    let key = blocks.key(state).ok()?;
    if sapling::sapling_species(&key.name).is_some() {
        return Some(sapling::bonemeal_success(&mut tick_random(seed, pos)));
    }
    is_berry_shrub(&key.name).then_some(true)
}

/// `native_perform_bonemeal`: a sapling advances (stage, then the tree), a bilberry ripens.
pub fn perform_bonemeal<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], state: BlockStateId) {
    let seed = level.seed();
    let Some(mut w) = LiveWorld::new(level) else { return };
    let Ok(key) = w.key(state) else { return };
    if sapling::sapling_species(&key.name).is_some() {
        let _ = sapling::advance(&mut w, pos, &mut tick_random(seed, pos));
    } else if is_berry_shrub(&key.name) {
        if let Ok(id) = w.blocks.resolve(&super::place::blocks_behavior::plants::berry_bonemeal(&key)) {
            w.level.set_state(pos, id, UPDATE_CLIENTS);
        }
    }
}

/// What an axe use on a block did, for the hook to finish (the sound, the axe's wear).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxeDone {
    /// Not ours: the use goes on.
    Pass,
    /// Taken without an edit (a radius-1 trunk under the sneaking axe).
    Refused,
    /// The block changed: play [`trunk::AXE_SOUND`] and wear the axe by this much.
    Edited(i32),
}

/// `TrunkAxe.use`, then vanilla's stripping for the mod's trunks (`AxeItem.useOn`); `facts` without `client` (a
/// server's use).
pub fn axe_use<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], facts: &trunk::AxeUse, blocking_intent: bool) -> AxeDone {
    let Some(state) = level.state(pos) else { return AxeDone::Pass };
    let Some(blocks) = states(level.registry()) else { return AxeDone::Pass };
    let Ok(key) = blocks.key(state) else { return AxeDone::Pass };
    let result = match trunk::sneak_use(facts, &key) {
        trunk::AxeResult::Pass => trunk::strip_use(facts, blocking_intent, &key),
        other => other,
    };
    match result {
        trunk::AxeResult::Pass => AxeDone::Pass,
        trunk::AxeResult::Fail | trunk::AxeResult::Success(None) => AxeDone::Refused,
        trunk::AxeResult::Success(Some(edit)) => match blocks.resolve(&edit.state) {
            Ok(id) if level.set_state(pos, id, trunk::AXE_FLAGS) => AxeDone::Edited(edit.damage),
            _ => AxeDone::Refused,
        },
    }
}

/// The berries picked from a bilberry by a hand use (`BerryShrubBlock.useWithoutItem`): the shrub loses its fruit;
/// the hook drops `count` bilberries and plays the pick sound at `pitch`. `None` when there is no fruit to pick.
pub fn pick_berries<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3]) -> Option<(i32, f32)> {
    let state = level.state(pos)?;
    let blocks = states(level.registry())?;
    let key = blocks.key(state).ok()?;
    if !is_berry_shrub(&key.name) {
        return None;
    }
    let seed = level.seed();
    let pick = super::place::blocks_behavior::plants::berry_pick(&key, Some(&mut game_random(seed, pos)))??;
    let id = blocks.resolve(&pick.state).ok()?;
    level.set_state(pos, id, UPDATE_CLIENTS);
    Some((pick.count, pick.pitch))
}
