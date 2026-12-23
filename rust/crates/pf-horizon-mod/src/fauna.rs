//! The animals of the mod in a running world (Java `fauna`; the pure half is `place::fauna`): roe deer, wild boar,
//! red squirrel and Eurasian jay, and the common frog.
//!
//! An animal is a vanilla mob (cow, pig, rabbit, parrot) whose custom name is the animal's tag (`body::Tag`: the
//! species, its traits and its look). Its vanilla goals are taken away, and its mind (`live::FaunaLive`) runs here
//! once per tick of the Overworld, after the level's entities have ticked: it reads a snapshot of the players and
//! the bodies and answers with commands for the bodies ([`apply`]). The spawner and the despawn are the mind's too.
//! The window draws the animal's own model in place of the vanilla one (`fauna_draw`).
//!
//! The animals live in the Overworld of a world that has the mod's habitats ([`Model`]): a "Poland" world, and a
//! vanilla world that holds the mod's biome region, in its habitat biomes. A "Poland" world also gets vanilla's
//! creature packs of a new chunk here ([`vanilla_packs`]): the game places none on a mod generator's terrain. The state lives in [`KEPT`]; no host is
//! called while it is locked, because a write to the game may come back into one of these hooks.
//!
//! What the game's API does not give, and so is not here: a frog's skin (the frog variants are vanilla's own
//! registry), a ground navigation for the parrot's body (a jay's hops on the ground are short flights of the
//! parrot), a path search apart from walking it (`Command::Walk` takes the first place a path starts for), the
//! saddle a dispenser puts on a pig, and the killer bunny a command makes of a rabbit.

use crate::pf_core::habitat::HabitatBiome;
use crate::place::commands::vanilla::habitat_of;
use crate::place::commands::{Msg, Reply};
use crate::place::fauna::alarm::ForestAlarm;
use crate::place::fauna::frog::{self, FrogBody, FrogCommand, FrogLive, FrogPlayer};
use crate::place::fauna::habitat::HabitatModel;
use crate::place::fauna::live::{self, Body, Command, FaunaLive, Hurt, TickInput};
use crate::place::fauna::profile::{MobCategory as Category, Species};
use crate::place::fauna::world::{Aabb, Block, BlockKind, FaunaWorld, Fluid, Log, LogOrientation, SIGHT_RANGE};
use crate::place::fauna::{Vec3, body, carried, flee, packs, report, spawn};
use crate::place::live::parse_state;
use crate::place::season::ambience::JAY_NEAR;
use crate::place::settings::Scale;
use crate::place::vanilla_forests::VanillaForestWorld;
use crate::place::{blocks::BlockKey as Name, customize};
use crate::{regions, running, worlds};
use mod_api::{
    BlockClick, BlockFace, BlockShapeKind, BlockState, BlockUpdateFlags, ChunkLoadEvent, CommandInvocation, Compound, DimensionKey,
    EntityInteractEvent, EntityJoinLevelEvent, EntityLeaveLevelEvent, EntityRef, EntitySizeEvent, EquipmentSlot, Flow, GameRuleValue,
    Heightmap, Host, HostBlockStates, HostSide, Identifier, InteractionResult, LeashHolder, LevelRef, LightLayer, LivingRef,
    LivingConversionPreEvent, LivingDamagePostEvent, LivingDropsEvent, MobCategory, PathType, PlayLevelSoundAtPositionEvent,
    PlayerToggleEntityAgeLockEvent, ServerHost, SoundSource, SpawnReason, StatType, SupportType, Tag, Text, UseItemOnBlockEvent,
    UsePhase,
};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

const OVERWORLD: &str = "minecraft:overworld";
const FROG: &str = "minecraft:frog";
/// A frog's own call, which a common frog replaces with its croak.
const FROG_AMBIENT: &str = "minecraft:entity.frog.ambient";

/// How long a generated chunk counts as fresh (ticks): the frogs of its biome's spawn list join the level in that
/// time.
const FRESH_TICKS: u16 = 1200;
/// How many ticks a frog that joined the level with its chunk is looked at for the chunk to be a fresh one.
const FROG_LOOKS: u8 = 40;
/// Every so many ticks a body's goals are read again (the game gives a mob its goals back when it builds it anew).
const RECHECK: i64 = 20;
/// Every so many ticks the level's mobs are read for a body the join hook did not tell.
const RESCAN: i64 = 100;

// ------------------------------------------------------------------------------------------------------ the state

/// What is kept of one body between two ticks: what the game's API does not tell of a mob, and what was done to it.
#[derive(Clone, Copy)]
struct Carried {
    species: Species,
    /// The vanilla goals are gone and the attributes are the species'.
    owned: bool,
    baby: bool,
    /// `isAgeLocked`: read from the body's saved data once, then kept by `player_toggle_entity_age_lock`.
    age_locked: bool,
    age_lock_read: bool,
    /// Its last blow, stamped with the body's age at the tick that saw it.
    hurt: Option<Hurt>,
    /// `fallDistance` as `carried::fall_distance` counts it, and the height it was counted at.
    fallen: f64,
    last_y: f64,
    /// Its death was told to the minds.
    dead: bool,
}

impl Carried {
    fn new(species: Species) -> Carried {
        Carried {
            species,
            owned: false,
            baby: false,
            age_locked: false,
            age_lock_read: false,
            hurt: None,
            fallen: 0.0,
            last_y: f64::NAN,
            dead: false,
        }
    }
}

/// A blow a body took since the last tick: where it came from and whether it makes an animal panic.
struct Blow {
    id: u32,
    from: Option<[f64; 3]>,
    panics: bool,
}

/// The fauna of the server world open in this process.
#[derive(Default)]
struct Kept {
    /// The minds, with the seed they were made for. Out of here while their tick runs.
    live: Option<(i64, FaunaLive)>,
    frog_spawner: Option<(i64, FrogLive)>,
    /// The bodies of the Overworld by entity id.
    bodies: HashMap<u32, Carried>,
    /// The frogs of the Overworld (every variant: the frog spawner counts them all).
    frogs: HashSet<u32>,
    /// The frogs that joined a moment ago: the looks left ([`FROG_LOOKS`]), and whether the frog is a new one (not
    /// loaded with its chunk).
    new_frogs: Vec<(u32, u8, bool)>,
    /// The chunks generated since the last tick, and those generated a moment ago with the ticks left.
    generated: Vec<[i32; 2]>,
    fresh: Vec<([i32; 2], u16)>,
    /// The creature lists of the biomes asked for vanilla's packs, by biome id.
    pack_lists: HashMap<String, PackList>,
    /// The spawn eggs used since the last tick: the species and the feet position.
    eggs: Vec<(Species, [f64; 3])>,
    blows: Vec<Blow>,
    /// The game time of the last tick.
    ticked: Option<i64>,
}

/// The creature entries of a biome: the entity ids with their entries.
type PackList = Arc<[(String, packs::Entry)]>;

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
/// The text of the mod's config, for the minds made later.
static OPTIONS: Mutex<Option<String>> = Mutex::new(None);

/// Runs `f` on the state. `f` must not call the game.
fn kept<T>(f: impl FnOnce(&mut Kept) -> T) -> T {
    f(KEPT.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(Kept::default))
}

/// Nothing of a server's world outlives it: the game counts its entity ids anew in every world it opens.
pub fn forget() {
    *KEPT.lock().unwrap_or_else(|p| p.into_inner()) = None;
    FACTS.with(|facts| facts.borrow_mut().clear());
}

/// The `forest_fauna` and `boar_rooting` switches of the mod's config (Java's game rules of those names).
pub fn set_options(text: &str) {
    *OPTIONS.lock().unwrap_or_else(|p| p.into_inner()) = Some(text.to_owned());
    kept(|k| {
        if let Some((_, live)) = k.live.as_mut() {
            live.set_options(text);
        }
        if let Some((_, spawner)) = k.frog_spawner.as_mut() {
            spawner.set_options(text);
        }
    });
}

fn options() -> Option<String> {
    OPTIONS.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

fn vec(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0], p[1], p[2])
}

fn arr(p: Vec3) -> [f64; 3] {
    [p.x, p.y, p.z]
}

fn finite(p: Vec3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}

/// The world whose habitats the fauna reads.
enum Model {
    /// A "Poland" Overworld of this seed and scale: the habitats of its plan.
    Poland(i64, Scale),
    /// A vanilla Overworld that holds the mod's biome region: the level's habitat biomes, and the habitats of the
    /// chunks planted in this game.
    Region(Arc<VanillaForestWorld>),
}

impl Model {
    /// The model of the Overworld of the server in this process: `None` with no server here and in a world
    /// without the mod's habitats, which gets no animal of the mod.
    fn open() -> Option<Model> {
        match running::poland() {
            Some((seed, scale)) => Some(Model::Poland(seed, scale)),
            None => regions::region_world().map(Model::Region),
        }
    }

    fn seed(&self) -> i64 {
        match self {
            Model::Poland(seed, _) => *seed,
            Model::Region(world) => world.seed(),
        }
    }

    /// Runs `f` with the habitat model. `f` may call the game (`worlds::with_world`).
    fn with<T>(&self, f: impl FnOnce(&dyn HabitatModel) -> T) -> T {
        match self {
            Model::Poland(seed, scale) => worlds::with_world(*seed, *scale, |world| f(world)),
            Model::Region(world) => f(&**world),
        }
    }
}

/// A boolean game rule of vanilla, on where the game does not know it.
fn rule(host: &dyn Host, level: LevelRef, name: &str) -> bool {
    !matches!(level.game_rule(host, name), Ok(Some(GameRuleValue::Bool(false))))
}

// ----------------------------------------------------------------------------------------------- the level's hooks

/// `entity_join_level`: a body or a frog of the Overworld, fresh or loaded with its chunk. A body loses its vanilla
/// goals here, before its first tick.
///
/// In game: the entity resolves by the event's id and its name reads at the join; a body missed here is found by
/// the tick ([`RESCAN`]).
pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.dimension != OVERWORLD {
        return;
    }
    if event.kind == FROG {
        kept(|k| {
            k.frogs.insert(event.entity);
            if k.new_frogs.len() < 1024 {
                k.new_frogs.push((event.entity, FROG_LOOKS, !event.loaded_from_disk));
            }
        });
        return;
    }
    if !Species::ALL.iter().any(|species| body::base_kind(*species) == event.kind) {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(species) = entity.name(&*host).as_deref().and_then(body::species_of) else {
        return;
    };
    let mut carried = Carried::new(species);
    // In a world of the region the model shows a tick or two into the game: a body that joined before is made
    // the mod's own by the tick.
    carried.owned = Model::open().is_some() && own(host, entity, species, true);
    kept(|k| k.bodies.insert(event.entity, carried));
}

/// `entity_leave_level`: the entity is gone or unloaded.
pub fn left(event: &EntityLeaveLevelEvent<'_>) {
    if event.dimension == OVERWORLD {
        kept(|k| {
            k.bodies.remove(&event.entity);
            k.frogs.remove(&event.entity);
        });
    }
}

/// `chunk_load`: a chunk of the Overworld was just generated. Its animals come at a later tick.
pub fn chunk_loaded(event: &ChunkLoadEvent<'_>) {
    if !event.new || event.dimension != OVERWORLD {
        return;
    }
    kept(|k| {
        if k.generated.len() < 4096 {
            k.generated.push(event.chunk);
        }
        if k.fresh.len() < 4096 {
            k.fresh.push((event.chunk, FRESH_TICKS));
        }
    });
}

/// `living_damage_post`: a blow that got through, kept for the body's mind (the hook is given no host to read the
/// body with: the tick sorts out whose it was).
pub fn damaged(event: &LivingDamagePostEvent<'_>) {
    let Ok(id) = u32::try_from(event.entity) else {
        return;
    };
    let blow = Blow { id, from: event.source.position, panics: carried::panic_cause(event.source.damage_type) };
    kept(|k| {
        if k.bodies.contains_key(&id) && k.blows.len() < 1024 {
            k.blows.push(blow);
        }
    });
}

/// `player_toggle_entity_age_lock`: a player keeps a young one young, or lets it grow again.
pub fn age_lock_toggled(event: &PlayerToggleEntityAgeLockEvent<'_>) {
    kept(|k| {
        if let Some(carried) = k.bodies.get_mut(&event.entity_id) {
            carried.age_locked = event.locked;
            carried.age_lock_read = true;
        }
    });
}

/// `entity_size`: the boxes of the jay and the squirrel in place of the parrot's and the rabbit's (the perches and
/// the routes are planned for them).
///
/// In game: the server moves and collides the mob with the answered box; a client's copy keeps vanilla's.
pub fn size(event: &mut EntitySizeEvent<'_>) {
    let Some((species, baby)) = kept(|k| k.bodies.get(&event.entity.id()).map(|c| (c.species, c.baby))) else {
        return;
    };
    if live::flies(species) || live::climbs(species) {
        let spec = species.entity();
        let scale = if baby { spec.baby_scale } else { 1.0 };
        *event.size = [spec.width * scale, spec.height * scale, spec.eye_height * scale];
    }
}

/// `living_conversion_pre`: the body's own conversion is not the animal's. The wild boar is a pig here, and
/// lightning would turn it into a zombified piglin (Java `WildBoar` is no `Pig`: lightning only burns it).
pub fn conversion(host: &dyn ServerHost, event: &LivingConversionPreEvent<'_>) -> Flow {
    let name = host.entity(event.entity).and_then(|entity| entity.name(host));
    if body::is_ours(name.as_deref()) { Flow::Cancel } else { Flow::Continue }
}

/// `living_drops`: Java ships no loot table for its animals, so the vanilla body's leather, pork, hide or feathers
/// stay away (experience still drops).
pub fn drops(host: &dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let ours = kept(|k| k.bodies.contains_key(&event.entity))
        || host.entity(event.entity).and_then(|entity| entity.name(host)).as_deref().and_then(body::species_of).is_some();
    if ours {
        event.drops.clear();
    }
}

/// `play_level_sound_at_position` on the server: a common frog croaks its own call (Java `FrogSoundMixin` follows
/// the variant; the frog's other sounds stay vanilla's).
///
/// In game: a frog's ambient sound is asked here with the frog's place, and the replaced id reaches the clients.
pub fn sound(host: HostSide, event: &mut PlayLevelSoundAtPositionEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    if event.sound.to_string() != FROG_AMBIENT {
        return;
    }
    let Some(croak) = frog::croak_sound(frog::COMMON_FROG).and_then(|id| Identifier::parse(id).ok()) else {
        return;
    };
    let [x, y, z] = event.position;
    let near = event.level.entities_in(&*host, [x - 0.75, y - 0.75, z - 0.75], [x + 0.75, y + 0.75, z + 0.75]).unwrap_or_default();
    if near.into_iter().any(|entity| frog::is_common(entity.name(&*host).as_deref())) {
        *event.sound = croak;
    }
}

// ----------------------------------------------------------------------------------------------- the player's hand

/// `entity_interact`, on both sides: the items the vanilla body would take do not reach it (no milking, no saddle,
/// no breeding, no taming or poisoning of the jay, no young one out of the body's spawn egg, no name over the
/// animal's tag). A common frog is a vanilla frog a player feeds and breeds; only the name tag is kept from it
/// (its name tells its variant). The click is used up without a swing, as a hand that did nothing.
pub fn interact(host: HostSide, event: &EntityInteractEvent<'_>) -> Option<InteractionResult> {
    let stack = event.stack?;
    let frog = event.kind == FROG;
    if !frog && !Species::ALL.iter().any(|species| body::base_kind(*species) == event.kind) {
        return None;
    }
    let host: &dyn Host = match &host {
        HostSide::Server(host) => &**host,
        HostSide::Client(host) => &**host,
    };
    let name = host.entity(u32::try_from(event.entity).ok()?)?.name(host)?;
    let item = stack.item().id(host);
    let taken = if frog {
        frog::is_common(Some(&name)) && item == "minecraft:name_tag"
    } else {
        body::species_of(&name).is_some_and(|species| carried::taken_item(species, &item))
    };
    taken.then_some(InteractionResult::Consume)
}

/// Whether the click is a spawn egg of the mod that its player may use here.
fn egg_click(host: &dyn Host, click: &BlockClick<'_>) -> Option<Species> {
    let species = body::egg_species(&click.stack?.item().id(host))?;
    // `ItemStack.useOn`: in adventure mode only on a block the item may be placed on, which is not read here; the
    // click then stays the game's.
    (host.player(click.player)?.may_build(host) == Some(true)).then_some(species)
}

/// `use_item_on_block`: a spawn egg of one of the mod's animals used on a block (`SpawnEggItem.useOn`). The eggs
/// are plain items, so their use is here: the place is the clicked block when it has no collision shape, else the
/// block on the clicked face; the animal is the fauna's (its body, its tag and its traits, at the next tick), and
/// the egg is used up outside creative mode. The click is taken even where no animal can come (outside an
/// Overworld with the mod's habitats only the body would come, a silent cow). Not here: an egg on a spawner, on
/// water, in a dispenser.
///
/// In game: a cancel in the `ItemAfterBlock` phase keeps the game's own use of an item named `..._spawn_egg` away
/// on both sides, and `Success` swings the arm.
pub fn use_egg(host: HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    if event.phase != UsePhase::ItemAfterBlock {
        return Flow::Continue;
    }
    let click = event.click;
    let host = match host {
        HostSide::Client(host) => {
            if egg_click(&*host, click).is_none() {
                return Flow::Continue;
            }
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        HostSide::Server(host) => host,
    };
    let Some(species) = egg_click(&*host, click) else {
        return Flow::Continue;
    };
    *event.cancellation_result = InteractionResult::Success;
    let habitats = Model::open().is_some() && click.dimension.key().id() == OVERWORLD;
    let level = host.level(OVERWORLD).filter(|_| habitats);
    let (Some(level), Some(stack), Some(player)) = (level, click.stack, host.player(click.player)) else {
        return Flow::Cancel;
    };
    let empty = level
        .block_state(&*host, click.pos)
        .and_then(|state| level.block_shape(&*host, state, click.pos, BlockShapeKind::Collision))
        .is_some_and(|boxes| boxes.is_empty());
    let face = click.hit.face;
    let p = if empty { click.pos } else { [click.pos[0] + face[0], click.pos[1] + face[1], click.pos[2] + face[2]] };
    kept(|k| {
        if k.eggs.len() < 256 {
            k.eggs.push((species, [f64::from(p[0]) + 0.5, f64::from(p[1]), f64::from(p[2]) + 0.5]));
        }
    });
    let item = stack.item().id(&*host);
    player.award_stat(host, StatType::Used, &item, 1);
    if player.has_infinite_materials(&*host) != Some(true)
        && let Some(living) = host.living(player.entity())
    {
        let _ = living.set_hand_item(host, click.hand, stack.clone().shrink(1));
    }
    Flow::Cancel
}

// ------------------------------------------------------------------------------------------------- the ambience

/// `ForestAmbience.jayNear` for the window of this process: a jay of the last tick near a point. False while the
/// server's tick holds the minds, and with no server in the process.
pub fn jay_near(at: [f64; 3]) -> bool {
    let Ok(guard) = KEPT.try_lock() else {
        return false;
    };
    guard.as_ref().and_then(|k| k.live.as_ref()).is_some_and(|(_, live)| live.jay_near(vec(at), JAY_NEAR))
}

/// `JayMind.answerAmbience`: the nearest jay takes the screech the ambience drew for a running player.
pub fn jay_answers(at: [f64; 3], now: i64, clock: i64) -> bool {
    let Ok(mut guard) = KEPT.try_lock() else {
        return false;
    };
    guard.as_mut().and_then(|k| k.live.as_mut()).is_some_and(|(_, live)| live.answer_ambience(vec(at), JAY_NEAR, now, clock))
}

/// An alarm raised outside the fauna (the screech of the ambience's unseen jay): the animals hear it at their next
/// tick.
pub fn hear(alarm: ForestAlarm) {
    if let Ok(mut guard) = KEPT.try_lock()
        && let Some((_, live)) = guard.as_mut().and_then(|k| k.live.as_mut())
    {
        live.hear(alarm);
    }
}

// --------------------------------------------------------------------------------------------------- the census

fn category(category: Option<MobCategory>) -> Category {
    match category {
        Some(MobCategory::Monster) => Category::MONSTER,
        Some(MobCategory::Creature) => Category::CREATURE,
        Some(MobCategory::Ambient) => Category::AMBIENT,
        Some(MobCategory::Axolotls) => Category::AXOLOTLS,
        Some(MobCategory::UndergroundWaterCreature) => Category::UNDERGROUND_WATER_CREATURE,
        Some(MobCategory::WaterCreature) => Category::WATER_CREATURE,
        Some(MobCategory::WaterAmbient) => Category::WATER_AMBIENT,
        _ => Category::MISC,
    }
}

/// The census usages (`polishforests fauna [radius]`) with their operator level.
pub fn usage() -> Vec<(String, u8)> {
    report::usage()
}

/// `/polishforests fauna [radius]` (Java `FaunaCommand`): the census of the living mobs around the command's
/// place. A mob that carries one of the mod's animals counts as its species with its state and looks, any other
/// as its vanilla type.
pub fn census(host: &dyn ServerHost, invocation: &CommandInvocation, line: &str) -> Vec<Reply> {
    let radius = match report::parse_radius(line) {
        Ok(radius) => radius,
        Err(message) => return vec![Reply::fail(message)],
    };
    let Some(level) = invocation.dimension.id(host).and_then(|dimension| host.level(&dimension)) else {
        return vec![Reply::fail(Msg::key("command.unknown.command"))];
    };
    let at = invocation.position;
    let (r, up) = (f64::from(radius), report::VERTICAL);
    let entities = level.entities_in(host, [at[0] - r, at[1] - up, at[2] - r], [at[0] + r, at[1] + up, at[2] + r]).unwrap_or_default();
    let sub = live::sub_season(level.day_time(host).unwrap_or_else(running::day_time));
    struct Seen {
        id: u32,
        kind: String,
        category: Category,
        name: Option<String>,
        pos: Vec3,
        velocity: Vec3,
        on_ground: bool,
        baby: bool,
    }
    let seen: Vec<Seen> = entities
        .into_iter()
        .filter_map(|entity| {
            host.mob(entity)?;
            let living = host.living(entity)?;
            if living.alive(host) != Some(true) {
                return None;
            }
            Some(Seen {
                id: entity.id(),
                kind: entity.kind(host)?.id(host),
                category: category(entity.classification(host)),
                name: entity.name(host),
                pos: vec(entity.position(host)?),
                velocity: vec(entity.velocity(host).unwrap_or([0.0; 3])),
                on_ground: entity.on_ground(host).unwrap_or(true),
                baby: living.baby(host).unwrap_or(false),
            })
        })
        .collect();
    let (snapshots, forest_fauna) = kept(|k| {
        let live = k.live.as_ref().map(|(_, live)| live);
        let snapshots: Vec<report::EntitySnapshot> = seen
            .iter()
            .map(|m| {
                let ours = m.name.as_deref().and_then(|name| {
                    let mind = live.map_or(report::MindFacts::default(), |live| live.mind_facts(m.id));
                    report::animal_snapshot(m.id, name, m.pos, m.velocity, m.on_ground, m.baby, mind, sub)
                });
                ours.unwrap_or_else(|| {
                    let (namespace, path) = m.kind.split_once(':').unwrap_or(("minecraft", m.kind.as_str()));
                    report::EntitySnapshot {
                        type_key: format!("entity.{namespace}.{path}"),
                        category: m.category,
                        pos: m.pos,
                        alive: true,
                        animal: None,
                    }
                })
            })
            .collect();
        (snapshots, live.map(|live| live.forest_fauna))
    });
    let forest_fauna =
        forest_fauna.unwrap_or_else(|| options().as_deref().map_or(spawn::FOREST_FAUNA.default, customize::forest_fauna));
    let spawning = spawn::spawning(forest_fauna, rule(host, level, "spawn_mobs"));
    report::report(&report::census(&snapshots, vec(at), radius), radius, spawning)
}

// ------------------------------------------------------------------------------------------------------ the tick

/// `level_tick_post` of a server level: one tick of the fauna of an Overworld with the mod's habitats, after the
/// level's entities have ticked. Any other world ends here at once.
///
/// In game: at this hook every mob of the level resolves (`host.mob`), `surface_heights` reads the level, and a
/// write to a mob made here holds until the mob's next tick.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    if level.dimension() != DimensionKey::OVERWORLD {
        return;
    }
    let Some(model) = Model::open() else {
        // No habitats here (or none seen yet): the chunks kept for the animals are let go.
        kept(|k| {
            k.generated.clear();
            k.fresh.retain_mut(|(_, left)| {
                *left -= 1;
                *left > 0
            });
        });
        return;
    };
    let seed = model.seed();
    let (Some(now), Some(clock), Some(height)) = (level.game_time(&*host), level.day_time(&*host), level.height(&*host)) else {
        return;
    };
    // The hook also comes while the world is frozen (`/tick freeze`): the minds wait for the game time to move.
    if kept(|k| k.ticked.replace(now) == Some(now)) {
        return;
    }
    kept(|k| {
        k.fresh.retain_mut(|(_, left)| {
            *left -= 1;
            *left > 0
        })
    });
    let spawn_mobs = rule(&*host, level, "spawn_mobs");
    let players = players(&*host, level);
    mark_frogs(host, level, &model);
    if frog::tick_due(now) {
        frog_round(host, level, &model, &players, clock, spawn_mobs);
    }
    if now.rem_euclid(RESCAN) == 0 {
        find_bodies(&*host, level);
    }
    let bodies = bodies(host, now);
    let input = TickInput {
        now,
        clock,
        seed,
        players,
        bodies,
        spawn_mobs,
        mob_griefing: rule(&*host, level, "mob_griefing"),
        height,
    };
    // The minds are out of the state while they think: their world reads call the game.
    let (mut fauna, generated, eggs) = kept(|k| {
        let fauna = k.live.take().filter(|(of, _)| *of == seed).map(|(_, fauna)| fauna);
        (fauna, std::mem::take(&mut k.generated), std::mem::take(&mut k.eggs))
    });
    let fauna_ref = fauna.get_or_insert_with(|| {
        let mut fauna = FaunaLive::new(seed);
        if let Some(text) = options() {
            fauna.set_options(&text);
        }
        fauna
    });
    // A chunk of the region comes bare and is planted some ticks later (`regions`): its animals come with its
    // forest, when its habitats are kept. Java spawns them at the end of the chunk's generation, forest and all.
    // In game: the trees of the planting's bulk edit, and the heights over them, are the level's by this tick,
    // the one after the edit.
    let generated = match &model {
        Model::Poland(..) => {
            // Java: vanilla's packs come first, the animals of the mod after them.
            if spawn_mobs {
                vanilla_packs(host, level, seed, height, &generated);
            }
            generated
        }
        Model::Region(_) => regions::take_planted(),
    };
    for chunk in generated {
        fauna_ref.chunk_generated(chunk);
    }
    for (species, at) in eggs {
        fauna_ref.egg(species, vec(at));
    }
    let commands = {
        let world = World::new(&*host, level, height.0);
        model.with(|model| fauna_ref.tick(&input, &world, model, &|x, y, z| world.ticking(x, y, z)))
    };
    kept(|k| k.live = fauna.map(|fauna| (seed, fauna)));
    apply(host, level, commands);
}

/// Vanilla's creature packs of the chunks generated a moment ago in a "Poland" world (`packs`; Java
/// `PolandChunkGenerator.spawnOriginalMobs`): the foxes, wolves, rabbits and farm animals of the biome at the
/// chunk's corner, as the game places them on its own terrain. The game's `spawn_mobs` rule alone switches them.
///
/// In game: `biome_spawners` gives a mod biome's creature list as its file has it; `spawn_mob` with
/// `ChunkGeneration` finalizes the animal (a wolf's, a fox's and a rabbit's look by the biome), and the animal
/// stays as one of a natural spawn does; the light of a new chunk is there at the tick after its `chunk_load`.
fn vanilla_packs(host: &mut dyn ServerHost, level: LevelRef, seed: i64, height: (i32, i32), chunks: &[[i32; 2]]) {
    let mut spawns: Vec<(String, packs::Placed)> = Vec::new();
    {
        let host = &*host;
        let world = World::new(host, level, height.0);
        for &chunk in chunks {
            if !packs::drawn(seed, chunk, packs::CREATURE_PROBABILITY) {
                continue;
            }
            let corner = [chunk[0] * 16, height.0 + height.1 - 1, chunk[1] * 16];
            if !world.loaded(corner[0] + 8, corner[2] + 8) {
                continue;
            }
            let Some(list) = level.biome_at(host, corner).and_then(|biome| pack_list(host, level, &biome)) else {
                continue;
            };
            let entries: Vec<packs::Entry> = list.iter().map(|(_, entry)| *entry).collect();
            let ground = |entry: usize, pos: [i32; 3]| {
                let tag = packs::ground_tag(&list[entry].0);
                level.block_state(host, pos).is_some_and(|state| host.block_in_tag(state.block(), tag) == Some(true))
            };
            for placed in packs::chunk_packs(&world, seed, chunk, packs::CREATURE_PROBABILITY, &entries, &ground) {
                spawns.push((list[placed.entry].0.clone(), placed));
            }
        }
    }
    for (kind, placed) in spawns {
        if let Some(entity) = level.spawn_mob(host, &kind, arr(placed.at), SpawnReason::ChunkGeneration) {
            turn(host, entity, placed.yaw);
        }
    }
}

/// The creature list of a biome, kept for the world; `None` when the game gives none.
fn pack_list(host: &dyn ServerHost, level: LevelRef, biome: &str) -> Option<PackList> {
    if let Some(list) = kept(|k| k.pack_lists.get(biome).cloned()) {
        return Some(list);
    }
    let list: PackList = level
        .biome_spawners(host, biome)?
        .into_iter()
        .filter(|spawners| spawners.category == "creature")
        .flat_map(|spawners| spawners.entries)
        .map(|entry| {
            let (width, height) = packs::size(&entry.entity);
            let facts = packs::Entry { weight: entry.weight, min: entry.min, max: entry.max, constant: entry.constant, width, height };
            (entry.entity, facts)
        })
        .collect();
    kept(|k| {
        if k.pack_lists.len() >= 256 {
            k.pack_lists.clear();
        }
        k.pack_lists.insert(biome.to_string(), list.clone());
    });
    Some(list)
}

/// The players of the level as the flight reads them.
fn players(host: &dyn ServerHost, level: LevelRef) -> Vec<flee::Player> {
    const ARMOR: [EquipmentSlot; 4] = [EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet];
    let players = level.online_players(host).unwrap_or_default();
    players
        .into_iter()
        .filter_map(|player| {
            let entity = player.entity();
            let living = host.living(entity);
            // `LivingEntity.getArmorCoverPercentage`: the share of the four armour slots that hold something.
            let worn = living.map_or(0, |living| ARMOR.iter().filter(|slot| living.equipment(host, **slot).is_some()).count());
            Some(flee::Player {
                entity_id: i32::try_from(entity.id()).ok()?,
                pos: vec(entity.position(host)?),
                alive: living.and_then(|living| living.alive(host)).unwrap_or(false),
                spectator: entity.spectator(host).unwrap_or(false),
                sneaking: entity.is_shift_key_down(host).unwrap_or(false),
                sprinting: entity.is_sprinting(host).unwrap_or(false),
                invisible: entity.is_invisible(host).unwrap_or(false),
                armor_cover: worn as f32 / 4.0,
            })
        })
        .collect()
}

/// The mobs of the level whose name is an animal's tag and that the join hook did not tell (a name given by a
/// command, a join that could not read its entity).
fn find_bodies(host: &dyn ServerHost, level: LevelRef) {
    let known: HashSet<u32> = kept(|k| k.bodies.keys().copied().collect());
    let mut found = Vec::new();
    for entity in level.all_entities(host).unwrap_or_default() {
        if known.contains(&entity.id()) || host.mob(entity).is_none() {
            continue;
        }
        if let Some(species) = entity.name(host).as_deref().and_then(body::species_of) {
            found.push((entity.id(), species));
        }
    }
    if !found.is_empty() {
        kept(|k| {
            for (id, species) in found {
                k.bodies.entry(id).or_insert_with(|| Carried::new(species));
            }
        });
    }
}

/// The bodies of the tick, each made the mod's own where it is not. A body that died is listed once more, for its
/// death sound.
fn bodies(host: &mut dyn ServerHost, now: i64) -> Vec<Body> {
    let (known, blows) = kept(|k| (k.bodies.iter().map(|(id, c)| (*id, *c)).collect::<Vec<_>>(), std::mem::take(&mut k.blows)));
    let mut out = Vec::with_capacity(known.len());
    let mut gone = Vec::new();
    let mut seen = Vec::with_capacity(known.len());
    for (id, mut carried) in known {
        // Gone, or a player's name tag made it the vanilla mob again.
        let species = host.entity(id).and_then(|entity| entity.name(&*host)).as_deref().and_then(body::species_of);
        let (Some(entity), Some(species)) = (host.entity(id), species) else {
            gone.push(id);
            continue;
        };
        carried.species = species;
        let (Some(living), Some(mob)) = (host.living(entity), host.mob(entity)) else {
            continue;
        };
        let (Some(name), Some(pos)) = (entity.name(&*host), entity.position(&*host)) else {
            continue;
        };
        let alive = living.alive(&*host).unwrap_or(false);
        if !alive && std::mem::replace(&mut carried.dead, true) {
            continue;
        }
        if alive && (!carried.owned || (now + i64::from(id)).rem_euclid(RECHECK) == 0) {
            carried.owned = own(host, entity, species, !carried.owned);
        }
        carried.baby = living.baby(&*host).unwrap_or(false);
        if carried.baby && !carried.age_lock_read {
            // `AgeLocked` of the saved data: the lock a player set before the body was loaded.
            carried.age_locked = entity.nbt(host).is_some_and(|nbt| matches!(nbt.get(&"AgeLocked".into()), Some(Tag::Byte(1))));
            carried.age_lock_read = true;
        }
        let age = i64::from(entity.tick_count(&*host).unwrap_or(0));
        if let Some(blow) = blows.iter().rev().find(|blow| blow.id == id) {
            carried.hurt = Some(Hurt { stamp: age, from: blow.from.map(vec), panics: blow.panics });
        }
        let on_ground = entity.on_ground(&*host).unwrap_or(true);
        let in_water = entity.is_in_water(&*host).unwrap_or(false);
        carried.fallen = carried::fall_distance(carried.fallen, carried.last_y, pos[1], on_ground, in_water);
        carried.last_y = pos[1];
        out.push(Body {
            id,
            name,
            pos: vec(pos),
            velocity: vec(entity.velocity(&*host).unwrap_or([0.0; 3])),
            on_ground,
            baby: carried.baby,
            alive,
            no_ai: mob.no_ai(&*host).unwrap_or(false),
            age,
            yaw: entity.rotation(&*host).map_or(0.0, |[yaw, _]| yaw),
            in_water,
            on_fire: entity.is_on_fire(&*host).unwrap_or(false),
            path_in_progress: mob.is_done(&*host) == Some(false),
            age_locked: carried.age_locked,
            hurt: carried.hurt,
            fall_distance: carried.fallen,
        });
        seen.push((id, carried));
    }
    kept(|k| {
        for id in gone {
            k.bodies.remove(&id);
        }
        for (id, carried) in seen {
            if let Some(slot) = k.bodies.get_mut(&id) {
                // A lock toggled while the body was read stays as the hook set it.
                let (locked, read) = (slot.age_locked, slot.age_lock_read);
                *slot = carried;
                if read {
                    slot.age_locked = locked;
                    slot.age_lock_read = true;
                }
            }
        }
    });
    out
}

/// Makes a vanilla body the mod's own: no vanilla goal but the floating in water (the mind does the rest, or Java
/// has none of it: no breeding, no following of food, no taming, no garden raids), no path through water, and with
/// `first` the attributes of the species. False while the game does not hand the mob out.
///
/// In game: `goals` lists every vanilla goal of the cow, the pig, the rabbit and the parrot under an id that
/// `remove_goal` takes, and the floating goal's id is `float`.
fn own(host: &mut dyn ServerHost, entity: EntityRef, species: Species, first: bool) -> bool {
    let Some(mob) = host.mob(entity) else {
        return false;
    };
    let (Some(goals), Some(targets)) = (mob.goals(&*host), mob.target_goals(&*host)) else {
        return false;
    };
    let distinct = |entries: Vec<mod_api::MobGoalEntry>, keep: bool| {
        let mut ids: Vec<&'static str> = entries.iter().map(|goal| goal.id).filter(|id| !(keep && carried::kept_goal(id))).collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };
    let (goals, targets) = (distinct(goals, true), distinct(targets, false));
    for id in &goals {
        mob.remove_goal(host, id);
    }
    for id in &targets {
        mob.remove_target_goal(host, id);
    }
    if !goals.is_empty() || !targets.is_empty() {
        // The path of a vanilla goal is dropped with it.
        mob.stop(host);
    }
    if first {
        mob.set_can_float(host, true);
        // `setPathfindingMalus(PathType.WATER, -1)`: no path leads through water.
        mob.set_pathfinding_malus(host, PathType::Water, -1.0);
        attributes(host, entity, species);
    }
    true
}

/// `createAttributes` of the species on its vanilla body. The squirrel's safe fall and step and the jay's flying
/// speed are set where the body's type has the attribute.
fn attributes(host: &mut dyn ServerHost, entity: EntityRef, species: Species) {
    let Some(living) = host.living(entity) else {
        return;
    };
    let a = species.attributes();
    // A body at full health (a new one) gets the health of the species.
    let full = matches!((living.health(&*host), living.max_health(&*host)), (Some(health), Some(max)) if health >= max);
    if set_base(host, living, "minecraft:max_health", a.max_health) && full {
        living.set_health(host, a.max_health as f32);
    }
    set_base(host, living, "minecraft:movement_speed", a.movement_speed);
    set_base(host, living, "minecraft:follow_range", a.follow_range);
    for (id, value) in [
        ("minecraft:safe_fall_distance", a.safe_fall_distance),
        ("minecraft:step_height", a.step_height),
        ("minecraft:flying_speed", a.flying_speed),
    ] {
        if let Some(value) = value {
            set_base(host, living, id, value);
        }
    }
}

/// Sets the base of an attribute the body has, where it differs. True when it was set.
fn set_base(host: &mut dyn ServerHost, living: LivingRef, id: &str, value: f64) -> bool {
    let differs = living.attribute_base(&*host, id).is_some_and(|base| base != value);
    differs && living.set_attribute_base(host, id, value)
}

/// The commands of a tick on the level.
///
/// In game: `summon` reads `CustomName` as a plain string and fires the join hook; `teleport_to` moves a mob so
/// that a client draws the step and not a jump; a velocity set here is the one the mob's next tick moves by.
fn apply(host: &mut dyn ServerHost, level: LevelRef, commands: Vec<Command>) {
    // The bodies whose fall ends with the command (`fallDistance = 0`).
    let mut landed = Vec::new();
    for command in commands {
        match command {
            Command::Spawn { kind, at, yaw, name, baby } => {
                // `/summon` with a compound: no `finalizeSpawn`, a silent body, the tag as its name, a young one an
                // `AgeableMob` of age -24000.
                let mut nbt = Compound::new();
                nbt.insert("CustomName".into(), Tag::String(name.as_str().into()));
                nbt.insert("Silent".into(), Tag::Byte(1));
                nbt.insert("Rotation".into(), Tag::List(vec![Tag::Float(yaw.to_bits()), Tag::Float(0f32.to_bits())]));
                if baby {
                    nbt.insert("Age".into(), Tag::Int(-24000));
                }
                let (Some(id), Some(species)) = (host.summon(OVERWORLD, kind, arr(at), nbt), body::species_of(&name)) else {
                    continue;
                };
                // The body is the mod's before its first tick.
                let owned = host.entity(id).is_some_and(|entity| own(host, entity, species, true));
                kept(|k| {
                    let carried = k.bodies.entry(id).or_insert_with(|| Carried::new(species));
                    carried.owned |= owned;
                    carried.baby = baby;
                });
            }
            Command::Rename { id, name } => {
                if let Some(entity) = host.entity(id) {
                    let _ = entity.set_custom_name(host, Some(Text::literal(name)));
                }
            }
            Command::Walk { id, to, speed, .. } => {
                // `MoveToWalkTarget`: of several places the first a path starts for. The game searches and walks in
                // one call, so a place the path reaches is not told from one it only leads towards.
                if let Some(mob) = host.entity(id).and_then(|entity| host.mob(entity)) {
                    let _ = to.iter().any(|place| finite(*place) && mob.move_to(host, arr(*place), f64::from(speed)));
                }
            }
            Command::Stop { id } => {
                if let Some(mob) = host.entity(id).and_then(|entity| host.mob(entity)) {
                    mob.stop(host);
                }
            }
            Command::Look { id, at } => {
                if let Some(mob) = host.entity(id).and_then(|entity| host.mob(entity)) {
                    mob.look_at(host, arr(at));
                }
            }
            Command::Jump { id } => {
                if let Some(mob) = host.entity(id).and_then(|entity| host.mob(entity)) {
                    mob.jump(host);
                }
            }
            Command::SetAge { id, age } => {
                // `AgeableMob.setAge`: the minds only ask for 0, a young one grown up at once.
                if let Some(mob) = host.entity(id).and_then(|entity| host.mob(entity)) {
                    mob.set_baby(host, age < 0);
                }
            }
            Command::Push { id, velocity } => {
                let Some(entity) = host.entity(id).filter(|_| finite(velocity)) else {
                    continue;
                };
                // The body turns where it is pushed and drops its path, or it would slide sideways against the push.
                if velocity.x != 0.0 || velocity.z != 0.0 {
                    turn(host, entity, (-velocity.x).atan2(velocity.z).to_degrees() as f32);
                    if let Some(mob) = host.mob(entity) {
                        mob.stop(host);
                    }
                }
                entity.push(host, arr(velocity));
            }
            Command::Fly { id, velocity, yaw } => {
                // `setDeltaMovement`: the body's next move, with the game's collisions; no path beside the flight,
                // the body and the head turned the way it flies. Without a velocity the body holds its place (a
                // squirrel on a tree).
                let Some(entity) = host.entity(id).filter(|_| finite(velocity)) else {
                    continue;
                };
                entity.set_velocity(host, arr(velocity));
                entity.reset_fall_distance(host);
                landed.push(id);
                if let Some(mob) = host.mob(entity) {
                    mob.stop(host);
                }
                if let Some(yaw) = yaw {
                    turn(host, entity, yaw);
                }
            }
            Command::Place { id, at } => {
                // `setPos` and `setDeltaMovement(ZERO)`: the end of a flight, and each step of a squirrel on a tree.
                let Some(entity) = host.entity(id).filter(|_| finite(at)) else {
                    continue;
                };
                entity.teleport_to(host, arr(at), None);
                entity.set_velocity(host, [0.0; 3]);
                entity.reset_fall_distance(host);
                landed.push(id);
                if let Some(mob) = host.mob(entity) {
                    mob.stop(host);
                }
            }
            Command::Remove { id } => {
                if let Some(entity) = host.entity(id) {
                    entity.discard(host);
                }
            }
            Command::Sound { id, at, volume, pitch } => {
                level.play_sound(host, id, arr(at), SoundSource::Neutral, volume, pitch);
            }
            Command::SetBlock { at, block } => {
                if let Some(state) = host.block_state_id(block) {
                    let _ = level.set_block(host, at, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
                }
            }
        }
    }
    if !landed.is_empty() {
        kept(|k| {
            for id in landed {
                if let Some(carried) = k.bodies.get_mut(&id) {
                    carried.fallen = 0.0;
                }
            }
        });
    }
}

/// Turns a body and its head to a yaw (degrees), its pitch kept.
fn turn(host: &mut dyn ServerHost, entity: EntityRef, yaw: f32) {
    let pitch = entity.rotation(&*host).map_or(0.0, |[_, pitch]| pitch);
    entity.set_rotation(host, yaw, pitch);
    entity.set_head_yaw(host, yaw);
}

// ------------------------------------------------------------------------------------------------------ the frogs

/// Every frog that appears in a habitat of the common frog is one (Java: the frog variant
/// `polishforests:common_frog`, chosen at `finalizeSpawn`): frogs of tadpoles, spawn eggs and commands, and the
/// frogs of chunk generation (the biome's spawn list). The variant is the frog's name here ([`frog::MARK`]). A frog
/// loaded with its chunk keeps what it is, unless the chunk was generated a moment ago: its frogs come with it.
///
/// In game: `loaded_from_disk` is false for a frog that is new; the frogs a generated chunk comes with join the
/// level within [`FROG_LOOKS`] ticks of the chunk's `chunk_load`; a frog's saved data has `CustomName` only when
/// it is named; `biome_at` is the level's biome at the frog (`level.getBiome`).
fn mark_frogs(host: &mut dyn ServerHost, level: LevelRef, model: &Model) {
    let (pending, fresh) = kept(|k| (std::mem::take(&mut k.new_frogs), k.fresh.iter().map(|(chunk, _)| *chunk).collect::<HashSet<_>>()));
    let mut later = Vec::new();
    for (id, looks, new) in pending {
        let Some(entity) = host.entity(id) else {
            continue;
        };
        let Some(pos) = entity.position(&*host) else {
            continue;
        };
        let (x, z) = (pos[0].floor() as i32, pos[2].floor() as i32);
        if !new && !fresh.contains(&[x >> 4, z >> 4]) {
            if looks > 1 {
                later.push((id, looks - 1, new));
            }
            continue;
        }
        // The habitat of the plan, or, where the model has none, of the level's biome at the frog.
        let habitat = model.with(|model| model.column_biome(x, z)).or_else(|| {
            level.biome_at(&*host, [x, pos[1].floor() as i32, z]).as_deref().and_then(habitat_of)
        });
        if frog::variant_for(habitat).is_none() {
            continue;
        }
        // A frog whose data cannot be read is left as it is.
        let named = entity.nbt(host).is_none_or(|nbt| nbt.contains_key(&"CustomName".into()));
        if !named {
            let _ = entity.set_custom_name(host, Some(Text::literal(frog::MARK)));
        }
    }
    if !later.is_empty() {
        kept(|k| k.new_frogs.extend(later));
    }
}

/// A round of the frog spawner (`FrogSpawner.tick`): the far frogs of the spawner go, then groups come near the
/// players. A spawned frog is a vanilla frog with `finalizeSpawn`, named as the spawner's: the name keeps it with
/// its chunk and out of the game's despawn (Java: `MobPersistenceMixin`).
fn frog_round(host: &mut dyn ServerHost, level: LevelRef, model: &Model, players: &[flee::Player], clock: i64, spawn_mobs: bool) {
    let seed = model.seed();
    let ids: Vec<u32> = kept(|k| k.frogs.iter().copied().collect());
    let frogs: Vec<FrogBody> = ids
        .into_iter()
        .filter_map(|id| {
            let entity = host.entity(id)?;
            if host.living(entity)?.alive(&*host) != Some(true) {
                return None;
            }
            Some(FrogBody {
                id,
                pos: vec(entity.position(&*host)?),
                spawner: frog::of_spawner(entity.name(&*host).as_deref()),
                leashed: !matches!(entity.leash_holder(&*host), None | Some(LeashHolder::Unleashed)),
            })
        })
        .collect();
    let players: Vec<FrogPlayer> = players.iter().map(|p| FrogPlayer { pos: p.pos, spectator: p.spectator }).collect();
    let mut spawner = kept(|k| k.frog_spawner.take().filter(|(of, _)| *of == seed).map(|(_, spawner)| spawner)).unwrap_or_else(|| {
        let mut spawner = FrogLive::new(seed);
        if let Some(text) = options() {
            spawner.set_options(&text);
        }
        spawner
    });
    let commands = {
        let world = World::new(&*host, level, level.height(&*host).map_or(-64, |(min_y, _)| min_y));
        let ticking = |x, y, z| world.ticking(x, y, z);
        model.with(|model| {
            live::with_habitats(&world, model, |w| spawner.round(w, &ticking, &players, &frogs, live::sub_season(clock), spawn_mobs))
        })
    };
    kept(|k| k.frog_spawner = Some((seed, spawner)));
    for command in commands {
        match command {
            FrogCommand::Remove { id } => {
                if let Some(entity) = host.entity(id) {
                    entity.discard(host);
                }
            }
            FrogCommand::Spawn(spawn) => {
                let Some(entity) = level.spawn_mob(host, FROG, arr(spawn.at), SpawnReason::Natural) else {
                    continue;
                };
                turn(host, entity, spawn.yaw);
                let _ = entity.set_custom_name(host, Some(Text::literal(frog::SPAWNER_MARK)));
            }
        }
    }
}

// ----------------------------------------------------------------------------------------------------- the world

/// What the fauna reads of one block state. A state is a block and its ordinal in this process, so the facts hold
/// for every world of the process; the shape is the one the state has where it was first met.
#[derive(Clone)]
struct Facts {
    block: Block,
    /// The boxes of its collision shape, in the block's own space.
    shape: Arc<[[f64; 6]]>,
}

thread_local! {
    static FACTS: RefCell<HashMap<BlockState, Facts>> = RefCell::new(HashMap::new());
}

/// How many states a thread keeps before it starts over.
const STATES_KEPT: usize = 16384;

/// The server level as the fauna reads it, for one tick.
///
/// In game: `surface_heights` answers vanilla's `getHeight` (the first free block above the heightmap's top);
/// `block_shape` gives the boxes in the block's own space, and for a trunk of the mod the shape the game moves its
/// entities against; `brightness` is the stored light, not darkened by the sky.
struct World<'a> {
    host: &'a dyn ServerHost,
    level: LevelRef,
    min_y: i32,
    /// The heights of the columns asked this tick: without the leaves, and with them.
    tops: RefCell<HashMap<(i32, i32), [Option<i32>; 2]>>,
    /// Whether the chunks asked this tick tick their entities.
    ticking: RefCell<HashMap<(i32, i32), bool>>,
}

impl<'a> World<'a> {
    fn new(host: &'a dyn ServerHost, level: LevelRef, min_y: i32) -> World<'a> {
        World { host, level, min_y, tops: RefCell::new(HashMap::new()), ticking: RefCell::new(HashMap::new()) }
    }

    /// `isPositionEntityTicking`, by chunk.
    fn ticking(&self, x: i32, y: i32, z: i32) -> bool {
        *self
            .ticking
            .borrow_mut()
            .entry((x >> 4, z >> 4))
            .or_insert_with(|| self.level.entity_ticking(self.host, [x, y, z]) == Some(true))
    }

    fn top(&self, x: i32, z: i32, leaves: bool) -> Option<i32> {
        let which = usize::from(leaves);
        if let Some(tops) = self.tops.borrow().get(&(x, z)) {
            return tops[which];
        }
        let read = |heightmap| self.host.surface_heights(OVERWORLD, &[(x, z)], heightmap).ok().and_then(|mut all| all.pop()).flatten();
        let tops = [read(Heightmap::MotionBlockingNoLeaves), read(Heightmap::MotionBlocking)];
        let mut all = self.tops.borrow_mut();
        if all.len() > 65536 {
            all.clear();
        }
        all.insert((x, z), tops);
        tops[which]
    }

    /// The facts of the state at a position: `None` outside the loaded chunks and the build range.
    fn facts(&self, pos: [i32; 3]) -> Option<Facts> {
        let state = self.level.block_state(self.host, pos)?;
        if let Some(facts) = FACTS.with(|facts| facts.borrow().get(&state).cloned()) {
            return Some(facts);
        }
        let facts = self.read(state, pos);
        FACTS.with(|all| {
            let mut all = all.borrow_mut();
            if all.len() > STATES_KEPT {
                all.clear();
            }
            all.insert(state, facts.clone());
        });
        Some(facts)
    }

    fn read(&self, state: BlockState, pos: [i32; 3]) -> Facts {
        let host = self.host;
        let name: Option<Name> = host.block_state_string(state).and_then(|text| parse_state(&text));
        let id = name.as_ref().map_or("", |name| name.name.as_str());
        if matches!(id, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air") {
            return Facts { block: Block::AIR, shape: Arc::from([]) };
        }
        let property = |key: &str| name.as_ref().and_then(|name| name.properties.iter().find(|(k, _)| k == key)).map(|(_, v)| v.as_str());
        let in_tag = |tag: &str| host.block_in_tag(state.block(), tag) == Some(true);
        let kind = match id {
            "minecraft:grass_block" => BlockKind::GrassBlock,
            "minecraft:dirt" => BlockKind::Dirt,
            "minecraft:coarse_dirt" => BlockKind::CoarseDirt,
            "minecraft:rooted_dirt" => BlockKind::RootedDirt,
            "minecraft:mud" => BlockKind::Mud,
            "minecraft:snow" => BlockKind::SnowLayer,
            _ => BlockKind::Other,
        };
        let fluid = match host.state_fluid_state(state) {
            Some(fluid) if !fluid.is_empty() => {
                if matches!(fluid.fluid.id(host).as_str(), "minecraft:water" | "minecraft:flowing_water") {
                    Fluid::Water
                } else {
                    Fluid::Other
                }
            }
            _ => Fluid::None,
        };
        let log = in_tag("minecraft:logs").then(|| {
            let orientation = match (property("parent"), property("axis")) {
                (Some("down"), _) => LogOrientation::Upright,
                (Some("up"), _) => LogOrientation::Neither,
                (Some(_), _) => LogOrientation::Lying,
                (None, Some("x" | "z")) => LogOrientation::Lying,
                (None, _) => LogOrientation::Upright,
            };
            Log { radius_px: property("radius").and_then(|radius| radius.parse::<u8>().ok()), orientation }
        });
        let shape: Arc<[[f64; 6]]> = self.level.block_shape(host, state, pos, BlockShapeKind::Collision).unwrap_or_default().into();
        let block = Block {
            kind,
            spawnable_on: in_tag("polishforests:forest_animals_spawnable_on"),
            frogs_spawnable_on: in_tag("minecraft:frogs_spawnable_on"),
            leaves: in_tag("minecraft:leaves"),
            sapling: in_tag("minecraft:saplings"),
            climbable: in_tag("minecraft:climbable"),
            log,
            fluid,
            collision_top: shape.iter().map(|b| b[4]).reduce(f64::max),
            sturdy_top: self.level.block_face_sturdy(host, pos, BlockFace::Up, SupportType::Full) == Some(true),
            replaceable: host.block_states().replaceable(state) == Some(true),
        };
        Facts { block, shape }
    }

    /// The block positions a box touches.
    fn blocks_in(b: &Aabb) -> impl Iterator<Item = [i32; 3]> {
        let (x0, x1) = (b.min.x.floor() as i32, (b.max.x - 1e-7).floor() as i32);
        let (y0, y1) = (b.min.y.floor() as i32, (b.max.y - 1e-7).floor() as i32);
        let (z0, z1) = (b.min.z.floor() as i32, (b.max.z - 1e-7).floor() as i32);
        (x0..=x1).flat_map(move |x| (y0..=y1).flat_map(move |y| (z0..=z1).map(move |z| [x, y, z])))
    }
}

impl FaunaWorld for World<'_> {
    fn loaded(&self, x: i32, z: i32) -> bool {
        // `Level.isLoaded` is false outside the build range: asked at its lowest height.
        self.level.is_loaded(self.host, [x, self.min_y, z])
    }

    fn ground_y(&self, x: i32, z: i32) -> i32 {
        self.top(x, z, false).unwrap_or(self.min_y)
    }

    fn canopy_y(&self, x: i32, z: i32) -> i32 {
        self.top(x, z, true).unwrap_or(self.min_y)
    }

    // `FaunaHabitat.of(level.getBiome(pos))`; a "Poland" world's plan gives the habitats first (`live::with_habitats`).
    fn biome(&self, x: i32, y: i32, z: i32) -> Option<HabitatBiome> {
        habitat_of(&self.level.biome_at(self.host, [x, y, z])?)
    }

    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        self.facts([x, y, z]).map_or(Block::AIR, |facts| facts.block)
    }

    fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32 {
        let light = |layer| self.level.brightness(self.host, layer, [x, y, z]).unwrap_or(0);
        light(LightLayer::Block).max(light(LightLayer::Sky))
    }

    fn box_has_fluid(&self, b: &Aabb) -> bool {
        Self::blocks_in(b).any(|pos| self.facts(pos).is_some_and(|facts| facts.block.has_fluid()))
    }

    // `TreeSpace.collision`, block by block in its order: an unloaded chunk and a fluid block count (a fluid before
    // the leaves are skipped: waterlogged leaves block), then the block's collision shape is met by the box or not.
    fn box_blocked(&self, b: &Aabb, through_leaves: bool) -> bool {
        // `Shapes.joinIsNotEmpty`: the two overlap by more than its epsilon along every axis.
        const E: f64 = 1.0e-7;
        Self::blocks_in(b).any(|pos| {
            if !self.level.is_loaded(self.host, [pos[0], self.min_y, pos[2]]) {
                return true;
            }
            // Outside the build height: void air.
            let Some(facts) = self.facts(pos) else {
                return false;
            };
            if facts.block.has_fluid() {
                return true;
            }
            if through_leaves && facts.block.leaves {
                return false;
            }
            let [x, y, z] = pos.map(f64::from);
            facts.shape.iter().any(|c| {
                c[0] + x < b.max.x - E
                    && c[3] + x > b.min.x + E
                    && c[1] + y < b.max.y - E
                    && c[4] + y > b.min.y + E
                    && c[2] + z < b.max.z - E
                    && c[5] + z > b.min.z + E
            })
        })
    }

    // `LivingEntity.hasLineOfSight`: the game's own ray against the blocks' collision shapes, eye to eye.
    fn sight_clear(&self, from: Vec3, to: Vec3) -> bool {
        to.sub(from).length() <= SIGHT_RANGE && self.level.line_of_sight(self.host, arr(from), arr(to)) == Some(true)
    }
}
