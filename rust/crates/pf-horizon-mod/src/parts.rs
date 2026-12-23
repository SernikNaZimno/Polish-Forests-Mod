//! The mod's blocks in a running world: one block part on every block of the mod, which gives the pure behaviour
//! of `place::live` the level each hook comes with.
//!
//! - random ticks: saplings grow into the planner's trees, leaves reconnect, bilberries ripen with the season;
//! - scheduled ticks: the quick fall of leaves cut off from their tree;
//! - bone meal: saplings and bilberries take it, every other block of the mod refuses it (its vanilla template
//!   would act in its place);
//! - the axe: it strips the mod's trunks, and thins one a radius a use while the player sneaks;
//! - an empty hand picks the bilberries.
//!
//! The pure code names blocks (`place::blocks::BlockKey`, here [`Name`]) and the game hands out states; the two are
//! matched through the state's text (`name[property=value,...]`), once per state and thread.
//!
//! What only a running game can confirm is marked "In game:" where the code relies on it.

use crate::blocks;
use crate::place::blocks::{self as names, BlockKey as Name};
use crate::place::blocks_behavior::{plants, trunk};
use crate::place::live::{self, AxeDone, LiveLevel};
use crate::place::season::fruit;
use crate::running;
use mod_api::{
    BlockClick, BlockKey, BlockPart, BlockPos, BlockRenderVisibilityEvent, BlockState, BlockUpdateFlags, ClientHost, EquipmentSlot, Flow, Hand, HostSide, Identifier,
    InteractionResult, IsBonemealSuccessEvent, IsValidBonemealTargetEvent, ItemStack, LevelHost, LevelRandomHost, LevelRef,
    LevelSide, LevelWriteHost, LightLayer, PerformBonemealEvent, PlayerRef, RandomTickEvent, Registrar, RightClickBlockEvent,
    ServerHost, SoundSource, TickBlockEvent, TriState, UseItemOnEvent, UseWithoutItemEvent,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Attaches the behaviour to every block of the mod (`blocks::request` has asked for their keys).
pub fn register(registrar: &mut dyn Registrar) {
    for name in names::own_names() {
        if let Some(key) = blocks::requested(name) {
            registrar.block_part(key, Behaviour);
        }
    }
}

// ------------------------------------------------------------------------------------------------ names and states

/// The names and states this thread has matched. A state is a block and its ordinal in this process, so a match
/// holds for every world of the process.
#[derive(Default)]
struct Matched {
    names: HashMap<BlockState, Option<Arc<Name>>>,
    states: HashMap<Name, Option<BlockState>>,
    blocks: HashMap<String, Option<BlockKey>>,
}

thread_local! {
    static MATCHED: RefCell<Matched> = RefCell::new(Matched::default());
}

/// How many states a thread keeps before it starts over.
const STATES_KEPT: usize = 16384;

/// The name of a state; `text` prints the state as the block state parser does.
pub(crate) fn name_of(state: BlockState, text: impl FnOnce(BlockState) -> Option<String>) -> Option<Arc<Name>> {
    MATCHED.with(|cell| {
        let mut matched = cell.borrow_mut();
        if let Some(name) = matched.names.get(&state) {
            return name.clone();
        }
        if matched.names.len() > STATES_KEPT {
            matched.names.clear();
        }
        let name = text(state).and_then(|text| live::parse_state(&text)).map(Arc::new);
        if let Some(name) = &name {
            matched.blocks.insert(name.name.clone(), Some(state.block()));
        }
        matched.names.insert(state, name.clone());
        name
    })
}

/// The state of a name; `parse` reads a state's text (properties left out take the block's defaults).
pub(crate) fn state_of(name: &Name, parse: impl FnOnce(&str) -> Option<BlockState>) -> Option<BlockState> {
    MATCHED.with(|cell| {
        let mut matched = cell.borrow_mut();
        if let Some(state) = matched.states.get(name) {
            return *state;
        }
        if matched.states.len() > STATES_KEPT {
            matched.states.clear();
        }
        let state = parse(&name.to_string());
        matched.states.insert(name.clone(), state);
        state
    })
}

/// The key of a block by its name (a block whose state was named before is known without parsing).
pub(crate) fn block_of(block: &str, parse: impl FnOnce(&str) -> Option<BlockState>) -> Option<BlockKey> {
    MATCHED.with(|cell| {
        let mut matched = cell.borrow_mut();
        if let Some(key) = matched.blocks.get(block) {
            return *key;
        }
        let key = parse(block).map(BlockState::block);
        matched.blocks.insert(block.to_owned(), key);
        key
    })
}

/// Vanilla's `Block.UPDATE_*` bits as the API's flags. `UPDATE_IMMEDIATE` (8, a hint for the client's renderer)
/// has no flag and is left out.
fn flags(bits: i32) -> BlockUpdateFlags {
    const KNOWN: [(i32, BlockUpdateFlags); 9] = [
        (1, BlockUpdateFlags::NEIGHBORS),
        (2, BlockUpdateFlags::CLIENTS),
        (4, BlockUpdateFlags::INVISIBLE),
        (16, BlockUpdateFlags::KNOWN_SHAPE),
        (32, BlockUpdateFlags::SUPPRESS_DROPS),
        (64, BlockUpdateFlags::MOVE_BY_PISTON),
        (128, BlockUpdateFlags::SKIP_SHAPE_UPDATE_ON_WIRE),
        (256, BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS),
        (512, BlockUpdateFlags::SKIP_ON_PLACE),
    ];
    KNOWN.iter().filter(|(bit, _)| bits & bit != 0).fold(BlockUpdateFlags::NONE, |all, (_, flag)| all | *flag)
}

fn at(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

fn center(pos: [i32; 3]) -> [f64; 3] {
    [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5]
}

// ------------------------------------------------------------------------------------------- the level of a hook

/// The block at a position of a hook's level. The level reads air outside the loaded chunks and the build range,
/// which the behaviour must tell from real air (a tree does not grow into an unloaded chunk).
fn block_in<L: LevelHost + ?Sized>(level: &L, pos: [i32; 3]) -> Option<Arc<Name>> {
    if !level.is_loaded(pos) {
        return None;
    }
    let state = level.block_state(pos)?;
    name_of(state, |state| level.state_string(state))
}

fn in_tag_in<L: LevelHost + ?Sized>(level: &L, block: &str, tag: &str) -> bool {
    block_of(block, |text| level.block_state_id(text)).and_then(|key| level.block_in_tag(key, tag)).unwrap_or(false)
}

/// The level of a server tick or of a bone meal use: everything the behaviour does.
struct Ticking<'a> {
    level: &'a mut dyn LevelWriteHost,
    dimension: &'static str,
}

impl LiveLevel for Ticking<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<Arc<Name>> {
        block_in(&*self.level, pos)
    }

    fn set_block(&mut self, pos: [i32; 3], block: &Name, bits: i32) -> bool {
        let level = &mut *self.level;
        state_of(block, |text| level.block_state_id(text)).is_some_and(|state| level.set_block(pos, state, flags(bits)))
    }

    fn in_tag(&self, block: &str, tag: &str) -> bool {
        in_tag_in(&*self.level, block, tag)
    }

    fn seed(&self) -> i64 {
        running::seed()
    }

    fn height(&self) -> (i32, i32) {
        (self.level.min_y(), self.level.height())
    }

    fn raw_brightness(&self, pos: [i32; 3]) -> i32 {
        self.level.raw_brightness(pos, running::sky_darken(self.dimension))
    }

    fn day_time(&self) -> i64 {
        running::day_time()
    }

    fn client(&self) -> bool {
        false
    }

    fn schedule(&mut self, pos: [i32; 3], block: &str, delay: i32) -> bool {
        let level = &mut *self.level;
        block_of(block, |text| level.block_state_id(text)).is_some_and(|key| level.schedule_block_tick(pos, key, delay))
    }

    // A tick's level has no call that drops a block's loot, so the fall is finished after the level's tick
    // ([`finish_falls`]), where a host is at hand.
    fn destroy(&mut self, pos: [i32; 3]) -> bool {
        if !self.level.is_loaded(pos) {
            return false;
        }
        let Some(state) = self.level.block_state(pos) else {
            return false;
        };
        let fall = Fall { dimension: self.dimension, pos, state, level_ticks_left: FALL_KEPT };
        FALLS.lock().unwrap_or_else(|p| p.into_inner()).push(fall);
        true
    }
}

/// A level that may only be read (the question whether bone meal takes): the writes do nothing.
struct Reading<'a> {
    level: &'a dyn LevelHost,
    dimension: &'static str,
    client: bool,
}

impl LiveLevel for Reading<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<Arc<Name>> {
        block_in(self.level, pos)
    }

    fn set_block(&mut self, _: [i32; 3], _: &Name, _: i32) -> bool {
        false
    }

    fn in_tag(&self, block: &str, tag: &str) -> bool {
        in_tag_in(self.level, block, tag)
    }

    fn seed(&self) -> i64 {
        running::seed()
    }

    fn height(&self) -> (i32, i32) {
        (self.level.min_y(), self.level.height())
    }

    fn raw_brightness(&self, pos: [i32; 3]) -> i32 {
        self.level.raw_brightness(pos, running::sky_darken(self.dimension))
    }

    // A client predicts with its own clock (it may play on a server of another process).
    fn day_time(&self) -> i64 {
        if self.client { running::client_day_time() } else { running::day_time() }
    }

    fn client(&self) -> bool {
        self.client
    }

    fn schedule(&mut self, _: [i32; 3], _: &str, _: i32) -> bool {
        false
    }

    fn destroy(&mut self, _: [i32; 3]) -> bool {
        false
    }
}

/// The level of a player's click on the server: the block the axe edits or the berries are picked from.
struct Clicked<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    dimension: &'static str,
}

impl LiveLevel for Clicked<'_> {
    fn block(&self, pos: [i32; 3]) -> Option<Arc<Name>> {
        if !self.level.is_loaded(self.host, pos) {
            return None;
        }
        let state = self.level.block_state(self.host, pos)?;
        name_of(state, |state| self.host.block_state_string(state))
    }

    fn set_block(&mut self, pos: [i32; 3], block: &Name, bits: i32) -> bool {
        let Some(state) = state_of(block, |text| self.host.block_state_id(text)) else {
            return false;
        };
        self.level.set_block(self.host, pos, state, flags(bits)).unwrap_or(false)
    }

    fn in_tag(&self, block: &str, tag: &str) -> bool {
        block_of(block, |text| self.host.block_state_id(text)).and_then(|key| self.host.block_in_tag(key, tag)).unwrap_or(false)
    }

    fn seed(&self) -> i64 {
        running::seed()
    }

    fn height(&self) -> (i32, i32) {
        self.level.height(self.host).unwrap_or((0, 0))
    }

    fn raw_brightness(&self, pos: [i32; 3]) -> i32 {
        let light = |layer| self.level.brightness(self.host, layer, pos).unwrap_or(0);
        light(LightLayer::Block).max(light(LightLayer::Sky) - running::sky_darken(self.dimension))
    }

    fn day_time(&self) -> i64 {
        running::day_time()
    }

    fn client(&self) -> bool {
        false
    }

    // A click neither schedules a tick nor fells a leaf.
    fn schedule(&mut self, _: [i32; 3], _: &str, _: i32) -> bool {
        false
    }

    fn destroy(&mut self, _: [i32; 3]) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------------------------------- leaf fall

/// A leaf whose scheduled tick found it cut off from its tree: it drops its loot and goes, without the particles
/// and the sound of a broken block (`Block.dropResources` and `Level.removeBlock`, as vanilla's leaf decay).
struct Fall {
    dimension: &'static str,
    pos: [i32; 3],
    state: BlockState,
    /// The ticks of other levels this fall still waits through for its own level's.
    level_ticks_left: u8,
}

/// A fall waits this many ticks of other levels for its own level's tick to end, then it is given up (the leaf
/// stays a decaying leaf, which the template's random tick removes).
const FALL_KEPT: u8 = 8;

static FALLS: Mutex<Vec<Fall>> = Mutex::new(Vec::new());

/// Finishes the falls of the level whose tick has ended.
///
/// In game: `level_tick_post` follows the level's block ticks within the same server tick; `block_drops` with no
/// tool rolls the leaf's loot table; `pop_resource` spawns nothing while the `block_drops` game rule is off.
pub fn finish_falls(host: &mut dyn ServerHost, level: LevelRef, dimension: &str) {
    let due: Vec<Fall> = {
        let mut falls = FALLS.lock().unwrap_or_else(|p| p.into_inner());
        if falls.is_empty() {
            return;
        }
        let (due, mut waiting): (Vec<Fall>, Vec<Fall>) = falls.drain(..).partition(|fall| fall.dimension == dimension);
        waiting.retain_mut(|fall| {
            fall.level_ticks_left = fall.level_ticks_left.saturating_sub(1);
            fall.level_ticks_left > 0
        });
        *falls = waiting;
        due
    };
    for fall in due {
        // Only the leaf the tick saw: a block placed or changed since is not this fall's.
        if level.block_state(host, fall.pos) != Some(fall.state) {
            continue;
        }
        if let Ok(Some(drops)) = level.block_drops(host, fall.pos, None, None) {
            for stack in drops {
                let _ = level.pop_resource(host, fall.pos, stack);
            }
        }
        level.remove_block(host, fall.pos, false);
    }
}

/// No fall of a closed world is finished in the next one.
pub fn forget() {
    FALLS.lock().unwrap_or_else(|p| p.into_inner()).clear();
}

// ------------------------------------------------------------------------------------------------------ the axe

/// The player and item facts of an axe use on the server: `None` when the click is not an axe's.
fn axe_facts(host: &dyn ServerHost, click: &BlockClick<'_>) -> Option<(PlayerRef, trunk::AxeUse)> {
    let stack = click.stack?;
    let axes = host.tags().key(&Identifier::parse("minecraft:axes").ok()?)?;
    if host.tags().is_in_tag(stack.item(), axes) != Some(true) {
        return None;
    }
    let player = host.player(click.player)?;
    let facts = trunk::AxeUse {
        spectator: player.is_spectator(host).unwrap_or(false),
        sneaking: player.is_secondary_use_active(host).unwrap_or(false),
        axe: true,
        may_build: player.may_build(host).unwrap_or(false),
        // The adventure mode's `can_place_on` of the stack is not read: without `may_build` the axe does nothing.
        can_place_on: false,
        client: false,
    };
    Some((player, facts))
}

/// Vanilla's `playerHasBlockingItemUseIntent`: the main hand's use with a shield in the other and no sneaking
/// raises the shield, it does not strip.
fn blocking_intent(host: &dyn ServerHost, click: &BlockClick<'_>, player: PlayerRef, sneaking: bool) -> bool {
    if sneaking || click.hand != Hand::Main {
        return false;
    }
    let off_hand = host.living(player.entity()).and_then(|living| living.hand_item(host, Hand::Off));
    off_hand.is_some_and(|stack| stack.item().id(host) == "minecraft:shield")
}

/// `right_click_block` on the server. The game skips a block's own use while the player sneaks with something in
/// hand, and the sneaking axe is what thins a trunk (Java `TrunkAxe`, a callback ahead of the block and the item):
/// the click is told to use the block all the same, and the part's [`BlockPart::use_item_on`] does the rest.
///
/// In game: `use_block = True` makes a sneaking player's click reach the block part's `use_item_on`.
pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let click = event.click;
    let Some((_, facts)) = axe_facts(&*host, click) else {
        return;
    };
    if !facts.sneaking {
        return;
    }
    let Some(level) = host.level(click.dimension.key().id()) else {
        return;
    };
    let Some(state) = level.block_state(&*host, click.pos) else {
        return;
    };
    let Some(name) = name_of(state, |state| host.block_state_string(state)) else {
        return;
    };
    if trunk::sneak_use(&facts, &name) != trunk::AxeResult::Pass {
        *event.use_block = TriState::True;
    }
}

// ----------------------------------------------------------------------------------------------------- the part

/// The behaviour of the mod's blocks.
struct Behaviour;

fn taken(handled: bool) -> Flow {
    if handled { Flow::Cancel } else { Flow::Continue }
}

#[mod_api::horizon_part]
impl BlockPart for Behaviour {
    fn block_render_visibility(&self, host: &dyn ClientHost, event: &mut BlockRenderVisibilityEvent) {
        crate::seasons::render_visibility(host, event);
    }

    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let Some(name) = name_of(event.state, |state| level.state_string(state)) else {
            return Flow::Continue;
        };
        let mut live = Ticking { level, dimension: event.dimension.key().id() };
        taken(live::random_tick(&mut live, at(event.pos), &name))
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let Some(name) = name_of(event.state, |state| level.state_string(state)) else {
            return Flow::Continue;
        };
        let mut live = Ticking { level, dimension: event.dimension.key().id() };
        taken(live::scheduled_tick(&mut live, at(event.pos), &name))
    }

    fn is_valid_bonemeal_target(&self, level: LevelSide, event: &mut IsValidBonemealTargetEvent) -> Option<bool> {
        let (level, client) = match level {
            LevelSide::Server(level) => (level, false),
            LevelSide::Client(level) => (level, true),
        };
        let name = name_of(event.state, |state| level.state_string(state))?;
        let mut live = Reading { level, dimension: event.dimension.key().id(), client };
        live::bonemeal_target(&mut live, at(event.pos), &name)
    }

    fn is_bonemeal_success(&self, level: &mut dyn LevelRandomHost, event: &mut IsBonemealSuccessEvent) {
        let Some(name) = name_of(event.state, |state| level.state_string(state)) else {
            return;
        };
        if let Some(success) = live::bonemeal_success(running::seed(), at(event.pos), &name) {
            event.success = success;
        }
    }

    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        let Some(name) = name_of(event.state, |state| level.state_string(state)) else {
            return;
        };
        let mut live = Ticking { level, dimension: event.dimension.key().id() };
        live::perform_bonemeal(&mut live, at(event.pos), &name);
    }

    /// The axe on a trunk of the mod: thinning under a sneaking player, else stripping.
    ///
    /// In game: `SuccessServer` swings the arm on the clicking client (the hook runs on the server only, so the
    /// client predicts nothing); `hurt_and_break` wears the axe as vanilla's does.
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        let click = event.click;
        let (player, facts) = axe_facts(&*host, click)?;
        let blocking = blocking_intent(&*host, click, player, facts.sneaking);
        let dimension = click.dimension.key().id();
        let level = host.level(dimension)?;
        match live::axe_use(&mut Clicked { host: &mut *host, level, dimension }, click.pos, &facts, blocking) {
            AxeDone::Pass => None,
            AxeDone::Refused => Some(InteractionResult::Fail),
            AxeDone::Edited(damage) => {
                level.play_sound(host, trunk::AXE_SOUND, center(click.pos), SoundSource::Blocks, 1.0, 1.0);
                if player.has_infinite_materials(&*host) != Some(true)
                    && let Some(living) = host.living(player.entity())
                {
                    let slot = if click.hand == Hand::Off { EquipmentSlot::OffHand } else { EquipmentSlot::MainHand };
                    living.hurt_and_break(host, slot, damage.max(0));
                }
                Some(InteractionResult::SuccessServer)
            }
        }
    }

    /// An empty hand on a bilberry with fruit picks one or two bilberries (Java `BerryShrubBlock.useWithoutItem`).
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let click = event.click;
        let name = name_of(event.state, |state| host.block_state_string(state))?;
        if !fruit::BERRY_BLOCKS.contains(&name.name.as_str()) {
            return None;
        }
        if host.player(click.player)?.is_spectator(&*host) == Some(true) {
            return None;
        }
        let dimension = click.dimension.key().id();
        let level = host.level(dimension)?;
        let (count, pitch) = live::pick_berries(&mut Clicked { host: &mut *host, level, dimension }, click.pos)?;
        level.play_sound(host, plants::PICK_SOUND, center(click.pos), SoundSource::Blocks, 1.0, pitch);
        let berries = Identifier::parse(plants::BILBERRIES).ok().and_then(|id| host.item_key(&id));
        if let Some(stack) = berries.and_then(|item| ItemStack::new(item, count.max(1) as u32)) {
            let _ = level.pop_resource(host, click.pos, stack);
        }
        Some(InteractionResult::SuccessServer)
    }
}
