//! The mod's blocks in a running world: the block behaviour of [`blocks_behavior`](super::blocks_behavior) over a
//! live server level. The game side (the mod's block parts, `rust/crates/pf-horizon-mod/src/parts.rs`) implements
//! [`LiveLevel`] over the level a hook is given and calls the functions here:
//!
//! - [`random_tick`]: saplings grow into the planner's trees (the content mod turns their random ticks on; the part
//!   takes every one, so the template never grows a vanilla oak), leaves at the decay distance reconnect, bilberries
//!   ripen and drop their fruit with the season;
//! - [`scheduled_tick`]: the quick fall of cut leaves;
//! - [`bonemeal_target`], [`bonemeal_success`], [`perform_bonemeal`]: saplings and bilberries;
//! - [`axe_use`]: the sneaking axe thins a trunk, the axe strips the mod's trunks;
//! - [`pick_berries`]: a hand picks the bilberries.
//!
//! Blocks are named here ([`BlockKey`]: a name and properties), so nothing depends on the game's state ids and the
//! whole behaviour runs in tests over a level kept in a map. The game side turns its states into names through
//! their state strings ([`parse_state`]).

use super::blocks::BlockKey;
use super::blocks_behavior::{bool_property, leaves, plants, sapling, trunk};
use super::decoration::{ObjectWorld, Probe};
use super::random::WorldgenRandom;
use super::season::{self, calendar::SeasonState, random::XoroshiroSource};
use std::borrow::Cow;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

/// `Block.UPDATE_ALL`.
pub const UPDATE_ALL: i32 = 3;
/// `Block.UPDATE_CLIENTS`.
pub const UPDATE_CLIENTS: i32 = 2;

/// A server level as the block behaviour needs it.
pub trait LiveLevel {
    /// The block at a position: `None` outside the build range or the loaded chunks.
    fn block(&self, pos: [i32; 3]) -> Option<Arc<BlockKey>>;
    /// `Level.setBlock(pos, state, flags)`: true when the block changed.
    fn set_block(&mut self, pos: [i32; 3], block: &BlockKey, flags: i32) -> bool;
    /// Whether the block `block` (a name) is in the block tag `tag`.
    fn in_tag(&self, block: &str, tag: &str) -> bool;
    fn seed(&self) -> i64;
    /// The build range: the lowest block Y and the height.
    fn height(&self) -> (i32, i32);
    /// `Level.getRawBrightness(pos, skyDarken)` (the light a sapling grows in).
    fn raw_brightness(&self, pos: [i32; 3]) -> i32;
    /// The time of day counter of the level (the built-in season calendar).
    fn day_time(&self) -> i64;
    /// A client's level (a prediction: nothing is written).
    fn client(&self) -> bool;
    /// Schedules a tick of the block `block` at `pos` in `delay` ticks.
    fn schedule(&mut self, pos: [i32; 3], block: &str, delay: i32) -> bool;
    /// Drops the block's loot and removes it without break effects (the game's own leaf decay).
    fn destroy(&mut self, pos: [i32; 3]) -> bool;
}

/// The block of a state string as the game prints it (`BlockStateParser.serialize`: `name[key=value,...]`, the name
/// alone for a block without properties), which is also what [`BlockKey`]'s `Display` writes. `None` for a text
/// that is not one.
pub fn parse_state(text: &str) -> Option<BlockKey> {
    let (name, properties) = match text.split_once('[') {
        None => (text, ""),
        Some((name, rest)) => (name, rest.strip_suffix(']')?),
    };
    let plain = |part: &str| !part.is_empty() && !part.contains(|c: char| c.is_whitespace() || "[]=,".contains(c));
    if !plain(name) {
        return None;
    }
    let mut key = BlockKey::of(name);
    for pair in properties.split(',').filter(|pair| !pair.is_empty()) {
        let (property, value) = pair.split_once('=')?;
        if !plain(property) || !plain(value) {
            return None;
        }
        key = key.with_owned(Cow::Owned(property.to_owned()), value.to_owned());
    }
    Some(key)
}

/// A block outside the loaded chunks: the behaviour stops (as a world read that fails).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unloaded;

/// [`ObjectWorld`] over a live level: writes with [`UPDATE_ALL`] unless the behaviour names other flags
/// (`write_flags`: the sapling's stage, its removal and the tree it grows).
pub struct LiveWorld<'a, L: LiveLevel + ?Sized> {
    level: &'a mut L,
    flags: i32,
}

impl<'a, L: LiveLevel + ?Sized> LiveWorld<'a, L> {
    pub fn new(level: &'a mut L) -> Self {
        LiveWorld { level, flags: UPDATE_ALL }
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
        let key = self.level.block(pos).ok_or(Unloaded)?;
        if is_air(&key.name) {
            return Ok(Probe { air: true, ..Probe::default() });
        }
        Ok(Probe {
            air: false,
            replaceable_by_trees: self.level.in_tag(&key.name, "minecraft:replaceable_by_trees"),
            leaves: self.level.in_tag(&key.name, "minecraft:leaves"),
        })
    }

    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<BlockKey>, Unloaded> {
        self.level.block(pos).ok_or(Unloaded)
    }

    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, Unloaded> {
        let key = self.level.block(pos).ok_or(Unloaded)?;
        Ok(self.level.in_tag(&key.name, tag))
    }

    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), Unloaded> {
        self.level.set_block(pos, block, self.flags);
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

/// `BlockState.isAir` by name (the three air blocks).
fn is_air(name: &str) -> bool {
    matches!(name, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
}

fn is_berry_shrub(name: &str) -> bool {
    season::fruit::BERRY_BLOCKS.contains(&name)
}

/// The random tick of the block `key` at `pos`: true when it was handled here (the block's own random tick, its
/// template's, is skipped).
pub fn random_tick<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], key: &BlockKey) -> bool {
    let seed = level.seed();
    let light = level.raw_brightness(above(pos));
    let day_time = level.day_time();
    let mut w = LiveWorld::new(level);
    if sapling::sapling_species(&key.name).is_some() {
        let _ = sapling::random_tick(&mut w, pos, light, &mut tick_random(seed, pos));
        return true;
    }
    if leaves::leaves_species(&key.name).is_some() {
        // A leaf that reconnects is ours; one that falls is left to the template's decay (its loot).
        return leaves::decaying(key) && matches!(leaves::random_tick(&mut w, pos), Ok(leaves::LeafOutcome::Reconnected(_)));
    }
    if is_berry_shrub(&key.name) {
        let sub = SeasonState::built_in(day_time).sub_season;
        let berries = bool_property(key, season::fruit::BERRIES);
        if let Some(now) = season::fruit::berry_random_tick(sub, berries, pos[0], pos[1], pos[2], &mut game_random(seed, pos)) {
            w.level.set_block(pos, &key.clone().with(season::fruit::BERRIES, now), UPDATE_CLIENTS);
        }
        return true;
    }
    false
}

/// The scheduled tick of the mod's leaves (`SpeciesLeavesBlock.tick`): the distance update and the quick fall of a
/// leaf cut off from its tree. True when handled.
pub fn scheduled_tick<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], key: &BlockKey) -> bool {
    let seed = level.seed();
    let mut w = LiveWorld::new(level);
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

/// Whether bone meal takes on the block `key` at `pos`: `None` leaves it to the template.
pub fn bonemeal_target<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], key: &BlockKey) -> Option<bool> {
    let client = level.client();
    let day_time = level.day_time();
    // In Java only the saplings, the bilberry and the flower beds (`SeasonalPlantBlock`) take bone meal. Every other
    // block of the mod refuses it here, or its template would act (the bush of the herbs spreads to a neighbour).
    let refused = {
        let ours = key.name.starts_with("polishforests:");
        let flower_bed = key.property("flower_amount").is_some();
        (ours && !flower_bed).then_some(false)
    };
    let mut w = LiveWorld::new(level);
    if let Some(species) = sapling::sapling_species(&key.name) {
        return Some(sapling::bonemeal_target(&mut w, pos, species, !client).unwrap_or(false));
    }
    if is_berry_shrub(&key.name) {
        let sub = SeasonState::built_in(day_time).sub_season;
        return Some(season::fruit::berry_bonemeal_valid(sub, bool_property(key, season::fruit::BERRIES)));
    }
    refused
}

/// Whether the bone meal grows the block this time: `None` for blocks not the mod's growing ones.
pub fn bonemeal_success(seed: i64, pos: [i32; 3], key: &BlockKey) -> Option<bool> {
    if sapling::sapling_species(&key.name).is_some() {
        return Some(sapling::bonemeal_success(&mut tick_random(seed, pos)));
    }
    is_berry_shrub(&key.name).then_some(true)
}

/// The bone meal's effect: a sapling advances (stage, then the tree), a bilberry ripens.
pub fn perform_bonemeal<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3], key: &BlockKey) {
    let seed = level.seed();
    let mut w = LiveWorld::new(level);
    if sapling::sapling_species(&key.name).is_some() {
        let _ = sapling::advance(&mut w, pos, &mut tick_random(seed, pos));
    } else if is_berry_shrub(&key.name) {
        w.level.set_block(pos, &plants::berry_bonemeal(key), UPDATE_CLIENTS);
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
    let Some(key) = level.block(pos) else { return AxeDone::Pass };
    let result = match trunk::sneak_use(facts, &key) {
        trunk::AxeResult::Pass => trunk::strip_use(facts, blocking_intent, &key),
        other => other,
    };
    match result {
        trunk::AxeResult::Pass => AxeDone::Pass,
        trunk::AxeResult::Fail | trunk::AxeResult::Success(None) => AxeDone::Refused,
        trunk::AxeResult::Success(Some(edit)) => {
            if level.set_block(pos, &edit.state, trunk::AXE_FLAGS) {
                AxeDone::Edited(edit.damage)
            } else {
                AxeDone::Refused
            }
        }
    }
}

/// The berries picked from a bilberry by a hand use (`BerryShrubBlock.useWithoutItem`): the shrub loses its fruit;
/// the hook drops `count` bilberries and plays the pick sound at `pitch`. `None` when there is no fruit to pick.
pub fn pick_berries<L: LiveLevel + ?Sized>(level: &mut L, pos: [i32; 3]) -> Option<(i32, f32)> {
    let key = level.block(pos)?;
    if !is_berry_shrub(&key.name) {
        return None;
    }
    let seed = level.seed();
    let pick = plants::berry_pick(&key, Some(&mut game_random(seed, pos)))??;
    level.set_block(pos, &pick.state, UPDATE_CLIENTS);
    Some((pick.count, pick.pitch))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A level kept in a map: air where nothing is set, loaded everywhere within the build range.
    #[derive(Default)]
    struct MapLevel {
        blocks: HashMap<[i32; 3], Arc<BlockKey>>,
        scheduled: Vec<([i32; 3], String, i32)>,
        destroyed: Vec<[i32; 3]>,
        writes: Vec<([i32; 3], i32)>,
        light: i32,
        day_time: i64,
        client: bool,
    }

    impl MapLevel {
        fn put(&mut self, pos: [i32; 3], key: BlockKey) -> Arc<BlockKey> {
            let key = Arc::new(key);
            self.blocks.insert(pos, key.clone());
            key
        }
    }

    impl LiveLevel for MapLevel {
        fn block(&self, pos: [i32; 3]) -> Option<Arc<BlockKey>> {
            if !(-64..320).contains(&pos[1]) {
                return None;
            }
            Some(self.blocks.get(&pos).cloned().unwrap_or_else(|| Arc::new(BlockKey::of("minecraft:air"))))
        }

        fn set_block(&mut self, pos: [i32; 3], block: &BlockKey, flags: i32) -> bool {
            self.writes.push((pos, flags));
            self.blocks.insert(pos, Arc::new(block.clone()));
            true
        }

        fn in_tag(&self, block: &str, tag: &str) -> bool {
            match tag {
                "minecraft:leaves" => block.ends_with("_leaves"),
                "minecraft:logs" => block.ends_with("_log") || block.ends_with("_trunk"),
                _ => false,
            }
        }

        fn seed(&self) -> i64 {
            20_261_223
        }

        fn height(&self) -> (i32, i32) {
            (-64, 384)
        }

        fn raw_brightness(&self, _: [i32; 3]) -> i32 {
            self.light
        }

        fn day_time(&self) -> i64 {
            self.day_time
        }

        fn client(&self) -> bool {
            self.client
        }

        fn schedule(&mut self, pos: [i32; 3], block: &str, delay: i32) -> bool {
            self.scheduled.push((pos, block.to_owned(), delay));
            true
        }

        fn destroy(&mut self, pos: [i32; 3]) -> bool {
            self.destroyed.push(pos);
            self.blocks.remove(&pos).is_some()
        }
    }

    const AT: [i32; 3] = [10, 70, -4];

    #[test]
    fn a_state_string_is_the_block_it_prints() {
        let leaf = BlockKey::of("polishforests:oak_leaves").with("distance", 7).with("persistent", false).with("waterlogged", false);
        assert_eq!(parse_state("polishforests:oak_leaves[distance=7,persistent=false,waterlogged=false]"), Some(leaf.clone()));
        // The properties are kept sorted, so the order of the text does not matter, and the key prints the same text.
        assert_eq!(parse_state("polishforests:oak_leaves[waterlogged=false,distance=7,persistent=false]"), Some(leaf.clone()));
        assert_eq!(parse_state(&leaf.to_string()), Some(leaf));
        assert_eq!(parse_state("minecraft:air"), Some(BlockKey::of("minecraft:air")));
        assert_eq!(parse_state("minecraft:air[]"), Some(BlockKey::of("minecraft:air")));
        for broken in ["", "[a=b]", "minecraft:stone[", "minecraft:stone[a]", "minecraft:stone[a=]", "minecraft:stone[=b]", "a b", "minecraft:stone[a=b]x"] {
            assert_eq!(parse_state(broken), None, "{broken:?}");
        }
    }


    #[test]
    fn a_hand_picks_the_bilberries_once() {
        let mut level = MapLevel::default();
        level.put(AT, BlockKey::of("polishforests:bilberry").with("berries", true));
        let (count, pitch) = pick_berries(&mut level, AT).expect("fruit to pick");
        assert!((1..=2).contains(&count) && (0.8..=1.2).contains(&pitch));
        assert_eq!(level.blocks[&AT].property("berries"), Some("false"));
        assert_eq!(level.writes, vec![(AT, UPDATE_CLIENTS)]);
        assert_eq!(pick_berries(&mut level, AT), None, "no fruit left");
        level.put(AT, BlockKey::of("minecraft:sweet_berry_bush").with("age", 3));
        assert_eq!(pick_berries(&mut level, AT), None, "not the mod's shrub");
    }

    #[test]
    fn bone_meal_takes_only_on_the_growing_blocks() {
        let mut level = MapLevel::default();
        // A herb of the mod copies a vanilla bush: its template's bone meal is refused.
        assert_eq!(bonemeal_target(&mut level, AT, &BlockKey::of("polishforests:butterbur")), Some(false));
        // The flower beds and vanilla's blocks are left to their own behaviour.
        assert_eq!(bonemeal_target(&mut level, AT, &BlockKey::of("polishforests:wood_anemone").with("flower_amount", 2)), None);
        assert_eq!(bonemeal_target(&mut level, AT, &BlockKey::of("minecraft:wheat")), None);
        // A client's prediction never grows a sapling.
        level.client = true;
        assert_eq!(bonemeal_target(&mut level, AT, &BlockKey::of("polishforests:oak_sapling").with("stage", 0)), Some(false));
        assert_eq!(bonemeal_success(1, AT, &BlockKey::of("polishforests:bilberry")), Some(true));
        assert_eq!(bonemeal_success(1, AT, &BlockKey::of("minecraft:wheat")), None);
        assert!(bonemeal_success(1, AT, &BlockKey::of("polishforests:oak_sapling")).is_some());
    }

    #[test]
    fn bone_meal_ripens_a_bilberry() {
        let mut level = MapLevel::default();
        let key = level.put(AT, BlockKey::of("polishforests:bilberry").with("berries", false));
        perform_bonemeal(&mut level, AT, &key);
        assert_eq!(level.blocks[&AT].property("berries"), Some("true"));
    }

    #[test]
    fn the_saplings_and_shrubs_take_every_random_tick() {
        let mut level = MapLevel::default();
        let sapling = level.put(AT, BlockKey::of("polishforests:oak_sapling").with("stage", 0));
        // In the dark nothing grows, and the template's own growth (a vanilla oak) is still skipped.
        assert!(random_tick(&mut level, AT, &sapling));
        assert_eq!(level.blocks[&AT], sapling);
        let shrub = level.put(AT, BlockKey::of("polishforests:bilberry").with("berries", false));
        assert!(random_tick(&mut level, AT, &shrub));
        assert!(!random_tick(&mut level, AT, &BlockKey::of("minecraft:grass_block")));
        // A leaf that does not decay is left alone (its template does nothing with it either).
        let leaf = level.put(AT, BlockKey::of("polishforests:oak_leaves").with("distance", 3).with("persistent", false));
        assert!(!random_tick(&mut level, AT, &leaf));
    }

    #[test]
    fn a_leaf_cut_from_its_tree_falls_on_its_ticks() {
        let mut level = MapLevel::default();
        let leaf = level.put(AT, BlockKey::of("polishforests:oak_leaves").with("distance", 1).with("persistent", false));
        // No wood around: the tick finds the decay distance and asks for the fall tick.
        assert!(scheduled_tick(&mut level, AT, &leaf));
        let now = level.blocks[&AT].clone();
        assert!(leaves::decaying(&now), "{now:?}");
        assert_eq!(level.scheduled.len(), 1);
        assert_eq!(level.scheduled[0].1, "polishforests:oak_leaves");
        // The fall tick: still cut off, so the leaf drops.
        assert!(scheduled_tick(&mut level, AT, &now));
        assert_eq!(level.destroyed, vec![AT]);
        // Not a leaf of the mod: the tick is the block's own.
        assert!(!scheduled_tick(&mut level, AT, &BlockKey::of("minecraft:oak_leaves").with("distance", 7)));
    }
}
