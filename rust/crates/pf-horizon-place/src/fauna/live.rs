//! The fauna of a "Poland" or "Default + Polish Forests" overworld in a running Horizon world (stages R7-2, R8b-2,
//! R7-3a, R7-3b, R7-3c; docs/rust-horizon/02-adapter.md sections 26, 28, 30, 32 and 34): the game side gives a
//! snapshot of the tick (the players, the mod's animals with their bodies, the world queries of [`FaunaWorld`]) and
//! applies the returned [`Command`]s (spawn a body, rename it, walk it to a place, stop it, turn its head, fly it by
//! a velocity, put it at a place, remove it, play a sound, set a block). Nothing here holds a game type: the native
//! bundle keeps one [`FaunaLive`] for the world.
//!
//! What runs, by Java entry point:
//!
//! - `FaunaSpawner.spawnAtGeneration`: the chunks the game reports as new ([`FaunaLive::chunk_generated`]) get their
//!   groups at the next ticks ([`super::spawn::spawn_at_generation`] over the chunk's habitats), animals that never
//!   despawn;
//! - `FaunaSpawner.tick`: every [`super::spawn::INTERVAL`] ticks the spawner round around the players
//!   ([`super::spawn::spawner_round`]), wanderers;
//! - `PolishAnimal.checkDespawn`: a wanderer beyond [`super::spawn::DESPAWN_DISTANCE`] blocks of every player goes;
//! - the roles and traits of a spawned group (`finalizeSpawn`, `becomeMother`, `becomeSolitary`, ...);
//! - the voices: the boar's grunt and the jay's call (vanilla's ambient sound timer with the species' interval);
//! - `ForestAmbience.jayNear` and `JayMind.answerAmbience` (FA6): the forest ambience asks whether a jay lives near a
//!   player ([`FaunaLive::jay_near`]) and hands its screech to the nearest jay ([`FaunaLive::answer_ambience`]), which
//!   screeches with its alarm at its next tick ([`jay::JayMind::screech`]); the ambience's own screech raises its
//!   alarm here ([`FaunaLive::hear`]).
//!
//! **The ground animals** (roe deer, wild boar; R7-3a) are driven by their own minds, the behaviours of their
//! SmartBrainLib brain in its order ([`think_ground`]); the body only walks the paths it is given
//! ([`Command::Walk`], the brain's `WALK_TARGET` and `MoveToWalkTarget`):
//!
//! - `LeaveWater`: an animal in water walks to the nearest dry place;
//! - `Panic`: a hurt animal runs (SmartBrainLib's `Panic`: [`flee::panic_target`]) and counts as fleeing;
//! - `WarnCharge`: the sow with her young near charges at a player and stops short of him
//!   ([`wild_boar::WarnCharge`]);
//! - `FollowHerd`: a boar walks back to its sounder, and follows it in single file while its leader flees
//!   ([`herd::follow_target`]);
//! - `FleeFromPlayers`, `ForestAlarm`: a player within the flight distance, or an alarm heard at the flight
//!   intensity, starts a flight by legs of [`flee::LEG`] blocks ([`flee::leg_targets`]), re-aimed every second; its
//!   start barks (roe deer) or snorts (boar) and raises the alarm others hear; running players raise theirs every 10
//!   ticks;
//! - `Idle` while `watchful` (a player near, a weaker alarm): it stands alert;
//! - `DailyRoutine`: bouts of feeding, resting and moving ([`routine::DailyRoutine`]) with their walks: a thicket or
//!   a wallow for a rest, the home range, the leader's bout and place for a member of a group;
//! - `PolishAnimal.serverTick`: every [`rhythm::SLOW_INTERVAL`] ticks the calendar (a young one out of its season
//!   grows up) and the groups ([`herd::update_herd`]); the boar's rooting ([`wild_boar::dig`]) and `youngNear`;
//! - the hurt and death sounds (vanilla's generic ones: the bodies are silent).
//!
//! **The Eurasian jay** (R7-3b) is driven by its own mind too ([`think_jay`]: Java `EurasianJay.onServerTick` with
//! its `JayFlight` and `JayMind`, and the three behaviours of its brain):
//!
//! - `JayFlight.tick`: while a route is flown, each tick the velocity straight at the next waypoint
//!   ([`JayFlight::tick`]); the body moves by it in its next tick with the game's collisions and nothing else
//!   ([`Command::Fly`]: no gravity, no drag, as Java's `travel` while a route is active) and turns to it; at the end
//!   of the route it is put on its landing spot ([`Command::Place`]) and the mind is told (`landed`). A flight that
//!   makes no progress ends where it is and the body drops;
//! - `JayMind.tick` every [`jay::THINK`] ticks ([`jay::JayMind`] over the body of [`JayOf`]): the flight from a
//!   player within its flight distance, from an alarm or from a blow, to a perch or a ground spot on the far side;
//!   the bouts of its day (a rest on a perch, feeding on a perch or by hops on the ground, moving between perches
//!   within its home range); in autumn in the forests with oaks an acorn picked from the ground, carried in the bill
//!   and hidden some blocks away (no block changes, as in Java); the screech with its alarm at a running player it
//!   sees ([`FaunaWorld::sight_clear`]);
//! - the hops on the ground are walks of the game's navigation ([`Command::Walk`], the brain's `MoveToWalkTarget`),
//!   and `LeaveWater` walks it out of water;
//! - the hurt and death sounds (vanilla's generic ones at the jay's volume), a blow starts a flight (`hurt`).
//!
//! **The red squirrel** (R7-3c) is driven by its own mind as well ([`think_squirrel`]: Java
//! `RedSquirrel.onServerTick` with its `TreeMotion` and `SquirrelMind`, and `LeaveWater` of its brain):
//!
//! - `TreeMotion.tick`: in the tree mode the body is not the physics' (Java: `noPhysics`, an empty `travel`): each
//!   tick the motion says where it is ([`TreeMotion::tick`]: a run on the bark, a climb, a descent head first, a
//!   leap between trunks, clinging), and the body is put there and kept at rest ([`Command::Place`] then a
//!   [`Command::Fly`] of no velocity with its yaw), through the leaves of the crowns. The tree mode ends on a free
//!   place, where the game's physics takes the body back; a squirrel that falls beside a trunk catches it
//!   (`tryCatch`), one inside leaves on the ground mode takes the trunk next to it or gets out (`rescue`);
//! - `SquirrelMind.tick` every [`squirrel::THINK`] ticks ([`squirrel::SquirrelMind`] over the body of
//!   [`SquirrelOf`]): the flight from a player within its flight distance, from an alarm or from a blow up the
//!   nearest trunk, round to its far side or over to the next crown, or away on the ground where no tree is near;
//!   the bouts of its day (feeding on the ground between stops and on lying logs, feeding and resting in a crown,
//!   moving by leaps along the crowns), up a tree and down again;
//! - the walks on the ground are paths of the game's navigation ([`Command::Walk`]), which the rabbit body hops
//!   along; `LeaveWater` walks it out of water;
//! - the hurt and death sounds (vanilla's generic ones), a blow starts a flight (`hurt`).
//!
//! The habitats come from a [`HabitatModel`]: the plan of a "Poland" world, the kept chunk habitats and the level's
//! biomes of a "Default + Polish Forests" world.
//!
//! Not done (see sections 30, 32 and 34): the ground animals' stepping off leaves (`stepOffLeaves`).

use super::alarm::{self, AnimalAlarm, ForestAlarm, Listener};
use super::body::{self, Tag, Traits};
use super::flee::{self, Player};
use super::habitat::HabitatModel;
use super::herd::{self, HerdAnimal};
use super::jay_flight::{FlightStep, JayFlight};
use super::profile::{Activity, Species};
use super::random::{FaunaRandom, JavaRandom};
use super::report::{JayFacts, MindFacts, SquirrelFacts};
use super::routine::{self, DailyRoutine};
use super::spawn::{self, Role, SpawnedGroup, SpawnerEnv};
use super::tree_motion::{TreeBody, TreeMotion, TreeStep};
use super::world::{self, Aabb, Block, BlockKind, FaunaWorld};
use super::{jay, rhythm, roe_deer, squirrel, wild_boar, Action, AnimalId, SubSeason, Vec3};
use super::super::season::calendar::SeasonState;
use pf_core::habitat::HabitatBiome;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// The last damage of a body (`LivingEntity.getLastDamageSource`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hurt {
    /// The body's age (ticks) when it was hurt: another stamp is another blow.
    pub stamp: i64,
    /// Where the damage came from (`DamageSource.getSourcePosition`), if it has a place.
    pub from: Option<Vec3>,
    /// The damage is one of `#minecraft:panic_causes`.
    pub panics: bool,
}

/// A body of the mod's animals as the game sees it this tick.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// The mob's id (`native_spawn_mob`, `native_mobs`).
    pub id: u32,
    pub name: String,
    pub pos: Vec3,
    pub velocity: Vec3,
    pub on_ground: bool,
    pub baby: bool,
    /// False for a body that died this tick: it is listed once, for its death sound, and has no mind any more.
    pub alive: bool,
    /// `isNoAi`: the body does not move and its mind does not run.
    pub no_ai: bool,
    /// `tickCount`: the ticks the body has lived since it was loaded.
    pub age: i64,
    /// The body's yaw (degrees).
    pub yaw: f32,
    /// `isInWater`.
    pub in_water: bool,
    /// `isOnFire`.
    pub on_fire: bool,
    /// `getNavigation().isInProgress()`: it walks a path.
    pub path_in_progress: bool,
    /// `isAgeLocked`: a player keeps this young one from growing up.
    pub age_locked: bool,
    /// Its last damage, if the game still knows it.
    pub hurt: Option<Hurt>,
    /// `fallDistance`: the blocks it has fallen since it last stood on something.
    pub fall_distance: f64,
}

impl Body {
    /// A living body that stands on the ground at `pos`, nothing else known about it.
    pub fn at(id: u32, name: String, pos: Vec3) -> Body {
        Body {
            id,
            name,
            pos,
            velocity: Vec3::ZERO,
            on_ground: true,
            baby: false,
            alive: true,
            no_ai: false,
            age: 0,
            yaw: 0.0,
            in_water: false,
            on_fire: false,
            path_in_progress: false,
            age_locked: false,
            hurt: None,
            fall_distance: 0.0,
        }
    }
}

/// What the game side does for the fauna.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Spawn the vanilla mob `kind` with the name, turned to `yaw`, a young one when `baby`; silent.
    Spawn { kind: &'static str, at: Vec3, yaw: f32, name: String, baby: bool },
    /// Give the mob a new name (its look changed).
    Rename { id: u32, name: String },
    /// Walk by a path (the brain's `WALK_TARGET` taken by `MoveToWalkTarget`): to the first place of `to` that a path
    /// reaches, else to the first one a path leads towards; `speed` is the speed modifier of the navigation, `reach`
    /// how close (blocks, Manhattan) is close enough. Without a path the mob keeps what it was doing.
    Walk { id: u32, to: Vec<Vec3>, speed: f32, reach: i32 },
    /// Drop the path the mob walks (`getNavigation().stop()`).
    Stop { id: u32 },
    /// Turn the head to a point (`getLookControl().setLookAt`); given again each tick while it lasts.
    Look { id: u32, at: Vec3 },
    /// Jump at the next tick (`getJumpControl().jump()`). The ground animals never ask for it (the navigation jumps
    /// up steps on its own); it is here for the minds of the next stages.
    Jump { id: u32 },
    /// `AgeableMob.setAge`: 0 makes a young one grow up at once.
    SetAge { id: u32, age: i32 },
    /// Add to the mob's velocity (blocks per tick): an impulse, not a way to walk. No mind asks for it since the
    /// squirrel has its own (R7-3c).
    Push { id: u32, velocity: Vec3 },
    /// Fly by its own motion: the mob's velocity becomes `velocity` (blocks per tick; set, not added), so its next
    /// tick moves it by exactly that with the game's collisions; whatever the game does to the velocity after the
    /// move (gravity, drag) is replaced by the next `Fly`. It drops its path, and with `yaw` its body and its head
    /// turn there (degrees). Given each tick while the flight lasts; without a new one the mob falls as the game
    /// lets it. With no velocity it holds the mob where it is for a tick (the squirrel's tree mode, after a
    /// `Place`): a mob at rest when its tick moves it does not sink.
    Fly { id: u32, velocity: Vec3, yaw: Option<f32> },
    /// Put the mob at a place (`setPos`) at rest (its velocity zero), whatever stands there: the end of a flight, and
    /// every tick of the squirrel's tree mode (the leaves of a crown do not stop it, as Java's `noPhysics`).
    Place { id: u32, at: Vec3 },
    /// Take the mob away without a death (a wanderer that despawns).
    Remove { id: u32 },
    /// Play a sound (category neutral) at a point for the players near.
    Sound { id: &'static str, at: Vec3, volume: f32, pitch: f32 },
    /// Set a block (`minecraft:coarse_dirt`, `minecraft:air`) with neighbour updates.
    SetBlock { at: [i32; 3], block: &'static str },
}

/// The game's state of the tick.
#[derive(Clone, Debug, PartialEq)]
pub struct TickInput {
    /// Game time and world clock (ticks).
    pub now: i64,
    pub clock: i64,
    /// The level's seed: the fauna only runs in the "Poland" overworld of the same seed.
    pub seed: i64,
    pub players: Vec<Player>,
    pub bodies: Vec<Body>,
    /// Vanilla's game rules `spawn_mobs` and `mob_griefing`.
    pub spawn_mobs: bool,
    pub mob_griefing: bool,
    /// The level's build range (lowest y, height), for the habitats of a chunk.
    pub height: (i32, i32),
}

/// The flight of one animal (`FleeFromPlayers`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    start: flee::FleeStart,
    /// The entity id of the player it flees from (the index of the snapshot changes from tick to tick).
    player: Option<i32>,
    from: Vec3,
    started: i64,
}

/// Which behaviour set the walk target last (Java: whose `WalkTarget` the memory holds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Walker {
    Nobody,
    LeaveWater,
    Panic,
    Charge,
    Follow,
    Flee,
    Routine,
}

/// `FollowHerd` while it runs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Follow {
    /// The animal followed (its leader, or the one ahead in the file).
    target: u32,
    /// The behaviour's time is up after this game time (SmartBrainLib's default of 60 ticks).
    until: i64,
    speed: f32,
    reach: i32,
}

/// The mind of a ground animal (roe deer, wild boar) between ticks: the fields of `PolishAnimal` and `WildBoar` that
/// are not saved, and the state of the behaviours of its brain.
#[derive(Clone, Debug)]
struct Ground {
    /// `PolishAnimal.home`: where it was first seen, or where it left its group.
    home: Option<Vec3>,
    /// `PolishAnimal.action()`.
    action: Action,
    /// `PolishAnimal.bout()`: the activity of the running bout of the daily routine.
    bout: Option<Activity>,
    routine: DailyRoutine,
    routine_on: bool,
    /// The routine's time is up after this game time (`runFor(REST_MAX + WALK_TICKS)`).
    routine_until: i64,
    /// `Idle` with the action `ALERT` runs until after this game time.
    idle_until: Option<i64>,
    /// `Panic` runs while the body's age is below this.
    panic_until: Option<i64>,
    /// `LeaveWater` may start again at this game time (its cooldown).
    leave_water_at: i64,
    /// The group: the leader's and the mother's mob ids (not saved: a loaded world forms its groups anew).
    herd_leader: Option<u32>,
    mother: Option<u32>,
    herd_size: i32,
    /// `PolishAnimal.fileAhead`: the animal ahead in the single file of a fleeing sounder.
    file_ahead: Option<u32>,
    follow: Option<Follow>,
    boar: wild_boar::BoarState,
    /// `WarnCharge` while it runs, and the game time after which its time is up.
    charge: Option<(wild_boar::WarnCharge, i64)>,
    /// The stamp of the last damage the mind has seen.
    seen_hurt: Option<i64>,
    /// The single place of the last walk sent (`MoveToWalkTarget.lastTargetPos`) and who asked for it.
    walk_to: Option<Vec3>,
    walk_by: Walker,
    /// The tick of the last `Walk` sent, and the tick until which none is sent after one that found no path.
    walk_sent: Option<i64>,
    no_path_until: i64,
    /// It walked a path at the last tick (the census's state).
    walking: bool,
}

impl Ground {
    fn new() -> Ground {
        Ground {
            home: None,
            action: Action::NONE,
            bout: None,
            routine: DailyRoutine::default(),
            routine_on: false,
            routine_until: 0,
            idle_until: None,
            panic_until: None,
            leave_water_at: 0,
            herd_leader: None,
            mother: None,
            herd_size: 1,
            file_ahead: None,
            follow: None,
            boar: wild_boar::BoarState::default(),
            charge: None,
            seen_hurt: None,
            walk_to: None,
            walk_by: Walker::Nobody,
            walk_sent: None,
            no_path_until: 0,
            walking: false,
        }
    }
}

/// The mind of one animal between ticks (Java: the fields of `PolishAnimal` that are not saved).
#[derive(Clone, Debug)]
struct Mind {
    tag: Tag,
    random: JavaRandom,
    alarm: AnimalAlarm,
    flight: Option<Flight>,
    /// `PolishAnimal.bout()` of a jay or a squirrel: the activity of the bout its mind runs.
    bout: Activity,
    bark: roe_deer::BarkState,
    snort: wild_boar::SnortState,
    rooting: wild_boar::RootingTimer,
    /// Vanilla's `ambientSoundTime`.
    ambient: i32,
    /// The body's position and whether it fled at the last tick (the ambience and the census read them).
    pos: Vec3,
    fleeing: bool,
    /// The state of a roe deer or a wild boar.
    ground: Ground,
    /// The state of a Eurasian jay.
    jay: Jay,
    /// The state of a red squirrel.
    squirrel: Squirrel,
}

/// The mind of a Eurasian jay between ticks: its `JayMind` and `JayFlight`, and the fields of `EurasianJay` and
/// `PolishAnimal` they use. Nothing of it is saved (Java saves nothing of the jay either): a loaded jay starts a new
/// bout where it is, one saved in the air drops first.
#[derive(Clone, Debug)]
struct Jay {
    mind: jay::JayMind,
    flight: JayFlight,
    /// `PolishAnimal.home`: where it was first seen.
    home: Option<Vec3>,
    /// `PolishAnimal.action()`.
    action: Action,
    /// `EurasianJay.carrying()`: an acorn in its bill.
    carrying: bool,
    /// `LeaveWater` may start again at this game time (its cooldown).
    leave_water_at: i64,
    /// The stamp of the last damage the mind has seen.
    seen_hurt: Option<i64>,
    /// A screech of the forest ambience handed to this jay ([`FaunaLive::answer_ambience`]), made at its next tick.
    answer: bool,
    /// The place of the last walk sent (`MoveToWalkTarget.lastTargetPos`).
    walk_to: Option<Vec3>,
    /// It walked a path at the last tick (the census's state).
    walking: bool,
}

impl Jay {
    /// The mind of a jay just seen; `seen_hurt` is the stamp of a blow from before (not a new one).
    fn new(seen_hurt: Option<i64>) -> Jay {
        Jay {
            mind: jay::JayMind::default(),
            flight: JayFlight::default(),
            home: None,
            action: Action::NONE,
            carrying: false,
            leave_water_at: 0,
            seen_hurt,
            answer: false,
            walk_to: None,
            walking: false,
        }
    }
}

/// The mind of a red squirrel between ticks: its `SquirrelMind` and `TreeMotion`, and the fields of `RedSquirrel` and
/// `PolishAnimal` they use. Nothing of it is saved (Java saves only the morph): a loaded squirrel starts a new bout
/// where it is, and one saved on a trunk falls and catches it again (`tryCatch`).
#[derive(Clone, Debug)]
struct Squirrel {
    mind: squirrel::SquirrelMind,
    motion: TreeMotion,
    /// `PolishAnimal.home`: where it was first seen.
    home: Option<Vec3>,
    /// `PolishAnimal.action()`.
    action: Action,
    /// Where the tree mode keeps the body and the yaw it is turned to (`None` on the ground): what the motion set
    /// last, whatever the game did to the body since (Java: `noPhysics` and an empty `travel`, so a blow or a push
    /// moves nothing on the bark).
    held: Option<(Vec3, f32)>,
    /// `LeaveWater` may start again at this game time (its cooldown).
    leave_water_at: i64,
    /// The stamp of the last damage the mind has seen.
    seen_hurt: Option<i64>,
    /// The place of the last walk sent (`MoveToWalkTarget.lastTargetPos`).
    walk_to: Option<Vec3>,
    /// It walked a path at the last tick (the census's state).
    walking: bool,
}

impl Squirrel {
    /// The mind of a squirrel just seen; `seen_hurt` is the stamp of a blow from before (not a new one).
    fn new(seen_hurt: Option<i64>) -> Squirrel {
        Squirrel {
            mind: squirrel::SquirrelMind::default(),
            motion: TreeMotion::default(),
            home: None,
            action: Action::NONE,
            held: None,
            leave_water_at: 0,
            seen_hurt,
            walk_to: None,
            walking: false,
        }
    }
}

/// Whether the species is driven by its own mind through the game's navigation (R7-3a): the roe deer and the wild
/// boar.
pub fn ground(species: Species) -> bool {
    matches!(species, Species::RoeDeer | Species::WildBoar)
}

/// Whether the species flies by its own mind (R7-3b): the Eurasian jay, which hops by the game's navigation on the
/// ground and moves by the velocity of its own flight in the air.
pub fn flies(species: Species) -> bool {
    species == Species::EurasianJay
}

/// Whether the species climbs by its own mind (R7-3c): the red squirrel, which walks by the game's navigation on the
/// ground and is put where its own tree mode says on the trunks and between them.
pub fn climbs(species: Species) -> bool {
    species == Species::RedSquirrel
}

/// `LivingEntity.getSoundVolume` of a species: the volume of its hurt, death and ambient sounds.
pub fn sound_volume(species: Species) -> f32 {
    if species == Species::EurasianJay { jay::CALL_VOLUME } else { 1.0 }
}

/// Another ground animal as a mind sees it: its body of this tick with the mind's state of the last one (Java reads
/// the other entity live, in the level's entity order).
#[derive(Clone, Copy, Debug)]
struct Peer {
    species: Species,
    pos: Vec3,
    fleeing: bool,
    bout: Option<Activity>,
    /// A sow that warns or holds her ground (`WildBoar.motherHolds`).
    holds: bool,
}

/// Vanilla's generic hurt and death sounds (`LivingEntity.getHurtSound`, `getDeathSound`: the mod's animals have
/// none of their own).
pub const HURT_SOUND: &str = "minecraft:entity.generic.hurt";
pub const DEATH_SOUND: &str = "minecraft:entity.generic.death";
/// Ticks the game remembers the last damage (`LivingEntity.getLastDamageSource`, the `HURT_BY` memory).
pub const HURT_MEMORY: i64 = 40;
/// Ticks a panic marks the animal fleeing (`whenStarting(markFleeing(100))`), and the range its length is drawn
/// from (SmartBrainLib `Panic`: `nextInt(100, 120)`).
pub const PANIC_MARK: i64 = 100;
pub const PANIC_MIN: i64 = 100;
pub const PANIC_SPREAD: i32 = 20;
/// Ticks `FollowHerd` runs before it starts anew (SmartBrainLib's default runtime of a behaviour).
pub const FOLLOW_TICKS: i64 = 60;
/// Ticks of the alert stand (`Idle.runFor(30 + nextInt(40))`).
pub const IDLE_MIN: i64 = 30;
pub const IDLE_SPREAD: i32 = 40;
/// The eye height of a player (blocks), where a warning sow looks.
pub const PLAYER_EYE: f64 = 1.62;

/// Chunks of the spawn at generation handled per tick.
pub const CHUNKS_PER_TICK: usize = 8;
/// Ticks between two despawn checks.
pub const DESPAWN_CHECK: i64 = 20;
/// Ticks without a new `Walk` after one that found no path.
pub const NO_PATH_HOLD: i64 = 10;

/// The fauna of one world.
pub struct FaunaLive {
    random: JavaRandom,
    minds: HashMap<u32, Mind>,
    chunks: Vec<[i32; 2]>,
    /// Alarms raised outside the fauna (the forest ambience's screech), heard at the next tick.
    heard: Vec<ForestAlarm>,
    /// The animals of the spawn eggs used since the last tick: the species and the feet position.
    eggs: Vec<(Species, Vec3)>,
    /// The config switches (Java's game rules `polishforests:forest_fauna` and `polishforests:boar_rooting`).
    pub forest_fauna: bool,
    pub boar_rooting: bool,
}

impl Default for FaunaLive {
    fn default() -> Self {
        FaunaLive::new(0)
    }
}

/// The world queries with the habitats of the model (`FaunaHabitat.of`: a "Poland" world's plan biome of the column,
/// else the level's biome).
struct Habitats<'a> {
    w: &'a dyn FaunaWorld,
    model: &'a dyn HabitatModel,
    cache: RefCell<HashMap<(i32, i32), HabitatBiome>>,
}

/// The world queries with the habitats of a model for another user of them (the frog spawner).
pub fn with_habitats<R>(w: &dyn FaunaWorld, model: &dyn HabitatModel, f: impl FnOnce(&dyn FaunaWorld) -> R) -> R {
    f(&Habitats { w, model, cache: RefCell::new(HashMap::new()) })
}

impl FaunaWorld for Habitats<'_> {
    fn loaded(&self, x: i32, z: i32) -> bool {
        self.w.loaded(x, z)
    }
    fn ground_y(&self, x: i32, z: i32) -> i32 {
        self.w.ground_y(x, z)
    }
    fn canopy_y(&self, x: i32, z: i32) -> i32 {
        self.w.canopy_y(x, z)
    }
    fn biome(&self, x: i32, y: i32, z: i32) -> Option<HabitatBiome> {
        let mut cache = self.cache.borrow_mut();
        if let Some(&b) = cache.get(&(x, z)) {
            return Some(b);
        }
        match self.model.column_biome(x, z) {
            Some(b) => {
                if cache.len() > 4096 {
                    cache.clear();
                }
                cache.insert((x, z), b);
                Some(b)
            }
            None => self.w.biome(x, y, z),
        }
    }
    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        self.w.block(x, y, z)
    }
    fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32 {
        self.w.raw_brightness(x, y, z)
    }
    fn box_has_fluid(&self, b: &Aabb) -> bool {
        self.w.box_has_fluid(b)
    }
    fn box_blocked(&self, b: &Aabb, through_leaves: bool) -> bool {
        self.w.box_blocked(b, through_leaves)
    }
    fn sight_clear(&self, from: Vec3, to: Vec3) -> bool {
        self.w.sight_clear(from, to)
    }
}

struct Env<'a> {
    ticking: &'a dyn Fn(i32, i32, i32) -> bool,
    animals: Vec<(Species, Vec3, bool)>,
}

impl SpawnerEnv for Env<'_> {
    fn entity_ticking(&self, x: i32, y: i32, z: i32) -> bool {
        (self.ticking)(x, y, z)
    }
    fn wanderers(&self, species: Species) -> usize {
        self.animals.iter().filter(|(s, _, generation)| *s == species && !generation).count()
    }
    fn count_near(&self, species: Species, at: Vec3, radius: f64) -> usize {
        self.animals
            .iter()
            .filter(|(s, p, _)| *s == species && (p.y - at.y).abs() <= 64.0 && (p.x - at.x).powi(2) + (p.z - at.z).powi(2) <= radius * radius)
            .count()
    }
}

/// The sub-season of the built-in calendar at a world clock time (the seasons of R6b).
pub fn sub_season(clock: i64) -> SubSeason {
    SubSeason::by_ordinal(SeasonState::built_in(clock).sub_season.ordinal() as i32)
}

/// The traits of a spawned animal (Java `finalizeSpawn` and the role of its group), drawn from `r`.
pub fn traits_of(species: Species, role: Role, mother: bool, generation: bool, habitat: Option<HabitatBiome>, r: &mut dyn FaunaRandom) -> Traits {
    let mut t = Traits { generation, ..Default::default() };
    match species {
        Species::RoeDeer => {
            let buck = roe_deer::finalize_spawn(r);
            t.male = roe_deer::apply_role(mother, buck) && !matches!(role, Role::Young { .. });
            t.early_shedder = r.next_boolean();
        }
        Species::WildBoar => {
            let (male, seniority) = wild_boar::finalize_spawn(r);
            let (male, seniority) = wild_boar::apply_role(role, male, seniority, r);
            t.male = male && !mother;
            t.seniority = seniority.clamp(0, 19) as u8;
        }
        Species::RedSquirrel => {
            let (dark, cone) = squirrel::finalize_spawn(r, habitat);
            t.dark = dark;
            t.cone = cone;
        }
        Species::EurasianJay => {}
    }
    t
}

/// The traits of an animal out of a spawn egg: the draws of Java's `finalizeSpawn` without the role of a group. It
/// stays like the animals of the spawn at generation (only the wanderers of the fauna spawner despawn), which the tag
/// writes with the same letter.
pub fn egg_traits(species: Species, habitat: Option<HabitatBiome>, r: &mut dyn FaunaRandom) -> Traits {
    let mut t = Traits { generation: true, ..Default::default() };
    match species {
        Species::RoeDeer => {
            t.male = roe_deer::finalize_spawn(r);
            t.early_shedder = r.next_boolean();
        }
        Species::WildBoar => {
            let (male, seniority) = wild_boar::finalize_spawn(r);
            t.male = male;
            t.seniority = seniority.clamp(0, 19) as u8;
        }
        Species::RedSquirrel => {
            let (dark, cone) = squirrel::finalize_spawn(r, habitat);
            t.dark = dark;
            t.cone = cone;
        }
        Species::EurasianJay => {}
    }
    t
}

impl FaunaLive {
    pub fn new(seed: i64) -> FaunaLive {
        FaunaLive {
            random: JavaRandom::new(seed ^ 0x5A4E_FA07_11FE_0001),
            minds: HashMap::new(),
            chunks: Vec::new(),
            heard: Vec::new(),
            eggs: Vec::new(),
            forest_fauna: spawn::FOREST_FAUNA.default,
            boar_rooting: spawn::BOAR_ROOTING.default,
        }
    }

    /// The config switches (`config/polishforests-common.toml`).
    pub fn set_options(&mut self, text: &str) {
        self.forest_fauna = super::super::customize::forest_fauna(text);
        self.boar_rooting = super::super::customize::boar_rooting(text);
    }

    /// A spawn egg of the mod was used: its animal comes at the next tick, whatever the fauna switch and vanilla's
    /// `spawn_mobs` say (they rule the natural spawns only).
    pub fn egg(&mut self, species: Species, at: Vec3) {
        if self.eggs.len() < 256 {
            self.eggs.push((species, at));
        }
    }

    /// A chunk of the overworld was just generated (`native_chunk_load` with `new`): its groups come at a later tick,
    /// when its saved entities and light are there.
    pub fn chunk_generated(&mut self, chunk: [i32; 2]) {
        if self.chunks.len() < 4096 && !self.chunks.contains(&chunk) {
            self.chunks.push(chunk);
        }
    }

    /// The number of minds kept (the animals seen in the last tick).
    pub fn animals(&self) -> usize {
        self.minds.len()
    }

    /// Whether the animal fled at the last tick (the census's state).
    pub fn fleeing(&self, id: u32) -> bool {
        self.minds.get(&id).is_some_and(|m| m.fleeing)
    }

    /// What the census reads of an animal's mind: whether it fled and walked a path at the last tick, the leader of
    /// its group, of a jay its flight, its acorn and its perch, and of a squirrel the kind of the leg of its tree
    /// mode. Nothing for a mob without a mind.
    pub fn mind_facts(&self, id: u32) -> MindFacts {
        self.minds.get(&id).map_or(MindFacts::default(), |m| {
            if flies(m.tag.species) {
                let flying = m.jay.flight.active();
                let jay = Some(JayFacts { flying, carrying: m.jay.carrying, perched: m.jay.mind.perched(flying) });
                MindFacts { fleeing: m.fleeing, walking: m.jay.walking, herd: None, jay, squirrel: None }
            } else if climbs(m.tag.species) {
                let squirrel = Some(SquirrelFacts { kind: m.squirrel.motion.kind() });
                MindFacts { fleeing: m.fleeing, walking: m.squirrel.walking, herd: None, jay: None, squirrel }
            } else {
                MindFacts { fleeing: m.fleeing, walking: m.ground.walking, herd: m.ground.herd_leader, jay: None, squirrel: None }
            }
        })
    }

    /// `ForestAmbience.jayNear`: a jay of the last tick within `radius` blocks (horizontal, 64 up and down) of `at`.
    pub fn jay_near(&self, at: Vec3, radius: f64) -> bool {
        self.minds.values().any(|m| m.tag.species == Species::EurasianJay && near(m.pos, at, radius))
    }

    /// `JayMind.answerAmbience`: the screech the forest ambience drew for a running player at `at` goes to the nearest
    /// jay of the last tick within `radius` blocks (horizontal) that may screech (its cooldown over, not roosting at the
    /// world clock `clock`); it screeches with its alarm at its next tick. True when a jay lives there: also when one
    /// of them screeched in the last [`jay::SCREECH_COOLDOWN`] ticks (it already warned the forest) or all roost. False
    /// without a jay (the ambience screeches itself). Java looks at the jays in the level's entity order; here in the
    /// order of their mob ids.
    pub fn answer_ambience(&mut self, at: Vec3, radius: f64, now: i64, clock: i64) -> bool {
        let day_time = rhythm::time_of_day(clock);
        let mut ids: Vec<u32> = self.minds.iter().filter(|(_, m)| flies(m.tag.species)).map(|(&id, _)| id).collect();
        ids.sort_unstable();
        let jays: Vec<jay::JayNear> = ids
            .iter()
            .map(|id| {
                let m = &self.minds[id];
                // A screech handed over and not made yet counts as made.
                let last_screech = if m.jay.answer { Some(now) } else { m.jay.mind.last_screech };
                jay::JayNear { pos: m.pos, alive: true, last_screech, can_screech: m.jay.mind.can_screech(now, day_time) }
            })
            .collect();
        match jay::answer_ambience(&jays, at, radius, now) {
            jay::AmbienceAnswer::NoJay => false,
            jay::AmbienceAnswer::Silent => true,
            jay::AmbienceAnswer::Screech(i) => {
                if let Some(m) = self.minds.get_mut(&ids[i]) {
                    m.jay.answer = true;
                }
                true
            }
        }
    }

    /// An alarm raised outside the fauna (the screech of the forest ambience, `ForestAlarm.raise`): the animals that
    /// hear it react at the next tick.
    pub fn hear(&mut self, alarm: ForestAlarm) {
        if self.heard.len() < 64 {
            self.heard.push(alarm);
        }
    }

    /// One tick of the overworld (`END_LEVEL_TICK`): the commands for the game side.
    pub fn tick(&mut self, input: &TickInput, w: &dyn FaunaWorld, model: &dyn HabitatModel, ticking: &dyn Fn(i32, i32, i32) -> bool) -> Vec<Command> {
        let mut out = Vec::new();
        if input.seed != model.seed() {
            self.chunks.clear();
            self.heard.clear();
            return out;
        }
        let w = Habitats { w, model, cache: RefCell::new(HashMap::new()) };
        let sub = sub_season(input.clock);
        let now = input.now;
        let spawning = spawn::spawning(self.forest_fauna, input.spawn_mobs);

        // The minds of the bodies of this tick (a body new to the map, after a load, gets a fresh mind).
        let mut seen = HashSet::with_capacity(input.bodies.len());
        for b in &input.bodies {
            let Some(tag) = Tag::parse(&b.name) else { continue };
            let (species, traits) = (tag.species, tag.traits);
            if !b.alive {
                // It died this tick: its death sound (the body is silent), and no mind any more.
                let pitch = voice_pitch(&mut self.random, b.baby);
                out.push(Command::Sound { id: DEATH_SOUND, at: b.pos, volume: sound_volume(species), pitch });
                continue;
            }
            seen.insert(b.id);
            // A mind is one animal's: a mob id that carries another animal now gets a fresh mind (the game counts
            // its ids anew in every world it opens), or the old mind would give the body its own name.
            if self.minds.get(&b.id).is_some_and(|m| m.tag.species != species || m.tag.traits != traits) {
                self.minds.remove(&b.id);
            }
            let interval = ambient_interval(species);
            let m = self.minds.entry(b.id).or_insert_with(|| {
                let mut ground = Ground::new();
                // A blow from before the mind was made is not a new one.
                ground.seen_hurt = b.hurt.map(|h| h.stamp);
                // The boar's calendar of `finalizeSpawn` (a loaded one learns the sub-season at once here, in Java at
                // its first calendar tick).
                ground.boar = wild_boar::BoarState { male: traits.male, seniority: i32::from(traits.seniority), sub_season: Some(sub), ..Default::default() };
                Mind {
                    tag,
                    random: JavaRandom::new(input.seed ^ i64::from(b.id).wrapping_mul(0x2545_F491_4F6C_DD1D)),
                    alarm: AnimalAlarm::default(),
                    flight: None,
                    bout: Activity::MOVE,
                    bark: Default::default(),
                    snort: Default::default(),
                    rooting: Default::default(),
                    ambient: -interval,
                    pos: b.pos,
                    fleeing: false,
                    ground,
                    jay: Jay::new(b.hurt.map(|h| h.stamp)),
                    squirrel: Squirrel::new(b.hurt.map(|h| h.stamp)),
                }
            });
            m.pos = b.pos;
        }
        self.minds.retain(|id, _| seen.contains(id));

        // The despawn of the wanderers.
        if now % DESPAWN_CHECK == 0 {
            for b in &input.bodies {
                let Some(m) = self.minds.get(&b.id) else { continue };
                let nearest = input.players.iter().filter(|p| !p.spectator).map(|p| p.pos.distance_sqr(b.pos)).fold(f64::MAX, f64::min);
                if !input.players.is_empty() && spawn::remove_when_far_away(!m.tag.traits.generation, nearest, false, false, false) {
                    out.push(Command::Remove { id: b.id });
                }
            }
        }

        // The spawn at generation of the chunks reported as new.
        let todo: Vec<[i32; 2]> = self.chunks.drain(..self.chunks.len().min(CHUNKS_PER_TICK)).collect();
        if spawning {
            for [cx, cz] in todo {
                if !w.loaded(cx * 16 + 8, cz * 16 + 8) {
                    continue;
                }
                let Some(h) = model.chunk_habitats(cx, cz, input.height.0, input.height.0 + input.height.1) else { continue };
                let groups = spawn::spawn_at_generation(&w, &h, model.seed(), sub, true);
                self.spawn_groups(&groups, &w, sub, &mut out);
            }
        }

        // The fauna spawner.
        if spawning && spawn::spawner_due(now) {
            let players: Vec<Vec3> = input.players.iter().filter(|p| !p.spectator && p.alive).map(|p| p.pos).collect();
            let env = Env {
                ticking,
                animals: input
                    .bodies
                    .iter()
                    .filter_map(|b| self.minds.get(&b.id).map(|m| (m.tag.species, b.pos, m.tag.traits.generation)))
                    .collect(),
            };
            let groups = spawn::spawner_round(&w, &env, &players, sub, &mut self.random);
            self.spawn_groups(&groups, &w, sub, &mut out);
        }

        // The animals of the spawn eggs: grown, turned at random (`EntityType.spawn`), with the draws of
        // `finalizeSpawn` alone.
        for (species, at) in std::mem::take(&mut self.eggs) {
            let habitat = super::world::surface(&w, at.x.floor() as i32, at.z.floor() as i32);
            let traits = egg_traits(species, habitat, &mut self.random);
            let yaw = self.random.next_float() * 360.0 - 180.0;
            let look = body::look(species, traits, false, sub, Action::NONE, false);
            let name = Tag { species, traits, look }.name();
            out.push(Command::Spawn { kind: body::base_kind(species), at, yaw, name, baby: false });
        }

        // A body outside the entity ticking range does not tick in the game (its age and its navigation stand still):
        // its mind waits with it, as the entity of Java does.
        let waiting: HashSet<u32> = input
            .bodies
            .iter()
            .filter(|b| {
                let [x, y, z] = b.pos.block();
                b.no_ai || !ticking(x, y, z)
            })
            .map(|b| b.id)
            .collect();

        // `PolishAnimal.serverTick` of the ground animals: the calendar and the groups, the sow's young.
        self.slow_tick(Species::RoeDeer, input, &waiting, sub, &mut out);
        self.slow_tick(Species::WildBoar, input, &waiting, sub, &mut out);
        self.young_near(input, &waiting);

        // The minds.
        let mut alarms: Vec<ForestAlarm> = Vec::new();
        if alarm::player_alarm_due(now) {
            alarms.extend(input.players.iter().filter_map(alarm::running_player_alarm));
        }
        let rules = spawn::rooting(self.boar_rooting, input.mob_griefing);
        let day_time = rhythm::time_of_day(input.clock);
        let peers: HashMap<u32, Peer> = input
            .bodies
            .iter()
            .filter_map(|b| {
                let m = self.minds.get(&b.id)?;
                let g = &m.ground;
                ground(m.tag.species).then(|| {
                    let holds = g.boar.warning || g.boar.holds_ground(b.baby, now);
                    (b.id, Peer { species: m.tag.species, pos: b.pos, fleeing: m.alarm.is_fleeing(now), bout: g.bout, holds })
                })
            })
            .collect();
        let cx = Cx { input, w: &w, sub, day_time, rules, peers: &peers };
        let mut files: Vec<u32> = Vec::new();
        for b in &input.bodies {
            let Some(m) = self.minds.get_mut(&b.id) else { continue };
            // An animal without AI stands as it is (`serverTick` and the brain do not run), and so does one outside
            // the entity ticking range.
            if b.no_ai || waiting.contains(&b.id) {
                continue;
            }
            match m.tag.species {
                Species::RoeDeer | Species::WildBoar => think_ground(m, b, &cx, &mut alarms, &mut files, &mut out),
                Species::EurasianJay => think_jay(m, b, &cx, &mut alarms, &mut out),
                Species::RedSquirrel => think_squirrel(m, b, &cx, &mut out),
            }
        }
        // `PolishAnimal.formFile`: the sounders whose leader started a flight line up behind it.
        for leader in files {
            self.form_file(leader, &input.bodies);
        }
        alarms.append(&mut self.heard);
        // The alarms raised this tick reach the animals that hear them (`ForestAlarm.raise`).
        if !alarms.is_empty() {
            let listeners: Vec<Listener> = input.bodies.iter().map(|b| Listener { entity_id: b.id as i32, pos: b.pos, alive: b.alive }).collect();
            for a in &alarms {
                for (i, d) in alarm::hearers(a, &listeners) {
                    let b = &input.bodies[i];
                    if let Some(m) = self.minds.get_mut(&b.id) {
                        m.alarm.hear(m.tag.species, b.no_ai, a, d, now);
                    }
                }
            }
        }
        out
    }

    /// The animals of a ground species as the group update sees them (`getEntities` of the type, alive).
    fn herd_animals(&self, species: Species, bodies: &[Body]) -> Vec<HerdAnimal> {
        let boar = species == Species::WildBoar;
        bodies
            .iter()
            .filter_map(|b| {
                let m = self.minds.get(&b.id).filter(|m| m.tag.species == species)?;
                let (t, g) = (m.tag.traits, &m.ground);
                Some(HerdAnimal {
                    id: animal_id(b.id),
                    pos: b.pos,
                    alive: true,
                    baby: b.baby,
                    no_ai: b.no_ai,
                    herds: !boar || wild_boar::herds(t.male, b.baby),
                    seniority: if boar { wild_boar::seniority(i32::from(t.seniority), b.baby) } else { 0 },
                    can_mother: if boar { wild_boar::can_mother(t.male, b.baby) } else { roe_deer::can_mother(t.male, b.baby) },
                    herd_leader: g.herd_leader.map(animal_id),
                    mother: g.mother.map(animal_id),
                    herd_size: g.herd_size,
                    home: g.home,
                })
            })
            .collect()
    }

    /// `PolishAnimal.serverTick`'s slow part for the animals of a ground species whose turn it is (every
    /// [`rhythm::SLOW_INTERVAL`] ticks, spread by mob id): `calendar` (a young one out of its season grows up, the
    /// boar learns the sub-season) and `updateHerd` ([`herd::update_herd`]; it also changes the others it joins,
    /// leads or hands over).
    fn slow_tick(&mut self, species: Species, input: &TickInput, waiting: &HashSet<u32>, sub: SubSeason, out: &mut Vec<Command>) {
        let mut animals: Option<Vec<HerdAnimal>> = None;
        for b in &input.bodies {
            if waiting.contains(&b.id) || !rhythm::calendar_due(input.now, b.id as i32) {
                continue;
            }
            let Some(m) = self.minds.get_mut(&b.id).filter(|m| m.tag.species == species) else { continue };
            if rhythm::out_of_season_young(species, sub, b.baby, b.age_locked) {
                out.push(Command::SetAge { id: b.id, age: 0 });
            }
            m.ground.boar.sub_season = Some(sub);
            let list = match &mut animals {
                Some(list) => list,
                None => animals.insert(self.herd_animals(species, &input.bodies)),
            };
            if let Some(i) = list.iter().position(|a| a.id == animal_id(b.id)) {
                herd::update_herd(species, list, i, sub);
            }
        }
        for a in animals.into_iter().flatten() {
            if let Some(m) = self.minds.get_mut(&mob_id(a.id)) {
                let g = &mut m.ground;
                g.herd_leader = a.herd_leader.map(mob_id);
                g.mother = a.mother.map(mob_id);
                g.herd_size = a.herd_size;
                g.home = a.home;
            }
        }
    }

    /// `WildBoar.youngNear` (every 20 ticks of a boar's age, spread by mob id): whether one of a grown sow's young is
    /// within [`wild_boar::YOUNG_NEAR`] blocks.
    fn young_near(&mut self, input: &TickInput, waiting: &HashSet<u32>) {
        let mut boars: Option<Vec<wild_boar::BoarNear>> = None;
        for b in &input.bodies {
            if waiting.contains(&b.id) || (b.age + i64::from(b.id)) % 20 != 0 {
                continue;
            }
            if self.minds.get(&b.id).is_none_or(|m| m.tag.species != Species::WildBoar) {
                continue;
            }
            let others = match &boars {
                Some(list) => list,
                None => boars.insert(
                    input
                        .bodies
                        .iter()
                        .filter_map(|o| {
                            let m = self.minds.get(&o.id).filter(|m| m.tag.species == Species::WildBoar)?;
                            Some(wild_boar::BoarNear { pos: o.pos, baby: o.baby, alive: true, mother: m.ground.mother.map(animal_id) })
                        })
                        .collect(),
                ),
            };
            let near = wild_boar::young_near(animal_id(b.id), b.pos, others);
            if let Some(m) = self.minds.get_mut(&b.id) {
                m.ground.boar.young_near = !m.tag.traits.male && !b.baby && near;
            }
        }
    }

    /// `PolishAnimal.formFile` of a leader: its group in single file behind it ([`herd::form_file`]).
    fn form_file(&mut self, leader: u32, bodies: &[Body]) {
        let Some(species) = self.minds.get(&leader).map(|m| m.tag.species) else { return };
        let animals = self.herd_animals(species, bodies);
        let Some(i) = animals.iter().position(|a| a.id == animal_id(leader)) else { return };
        for (member, ahead) in herd::form_file(species, &animals, i) {
            if let Some(m) = self.minds.get_mut(&mob_id(member)) {
                m.ground.file_ahead = Some(mob_id(ahead));
            }
        }
    }

    fn spawn_groups(&mut self, groups: &[SpawnedGroup], w: &dyn FaunaWorld, sub: SubSeason, out: &mut Vec<Command>) {
        for g in groups {
            for m in &g.plan.members {
                let habitat = super::world::surface(w, m.at.x.floor() as i32, m.at.z.floor() as i32);
                let traits = traits_of(g.species, m.role, m.mother, g.generation, habitat, &mut self.random);
                let baby = matches!(m.role, Role::Young { .. });
                let look = body::look(g.species, traits, baby, sub, Action::NONE, false);
                let name = Tag { species: g.species, traits, look }.name();
                out.push(Command::Spawn { kind: body::base_kind(g.species), at: m.at, yaw: m.yaw, name, baby });
            }
        }
    }
}

/// The ambient sound interval of a species (`getAmbientSoundInterval`; 0 for one without its own voice).
fn ambient_interval(species: Species) -> i32 {
    match species {
        Species::WildBoar => wild_boar::GRUNT_INTERVAL,
        Species::EurasianJay => jay::CALL_INTERVAL,
        Species::RoeDeer | Species::RedSquirrel => 0,
    }
}

/// `LivingEntity.getVoicePitch`.
fn voice_pitch(r: &mut dyn FaunaRandom, baby: bool) -> f32 {
    (r.next_float() - r.next_float()) * 0.2 + if baby { 1.5 } else { 1.0 }
}

/// The voices (vanilla's ambient sound timer): the boar's grunt, the jay's call.
fn voice(m: &mut Mind, b: &Body, day_time: i64, fleeing: bool, out: &mut Vec<Command>) {
    let species = m.tag.species;
    let interval = ambient_interval(species);
    if interval > 0 && !fleeing {
        let roll = m.random.next_int(1000);
        let t = m.ambient;
        m.ambient += 1;
        if roll < t {
            m.ambient = -interval;
            let pitch = voice_pitch(&mut m.random, b.baby);
            match species {
                Species::WildBoar => out.push(Command::Sound { id: wild_boar::GRUNT_SOUND, at: b.pos, volume: 1.0, pitch }),
                Species::EurasianJay if !rhythm::roosting(m.bout, day_time) => {
                    out.push(Command::Sound { id: jay::SCREECH_SOUND, at: b.pos, volume: jay::CALL_VOLUME, pitch })
                }
                _ => {}
            }
        }
    }
}

/// What a mind reads of the tick.
struct Cx<'a> {
    input: &'a TickInput,
    w: &'a dyn FaunaWorld,
    sub: SubSeason,
    day_time: i64,
    /// [`spawn::rooting`] of the level.
    rules: bool,
    peers: &'a HashMap<u32, Peer>,
}

/// A walk a behaviour asks for (`WalkTarget`).
struct Want {
    to: Vec<Vec3>,
    speed: f32,
    reach: i32,
    by: Walker,
}

impl Want {
    fn one(to: Vec3, speed: f32, reach: i32, by: Walker) -> Option<Want> {
        Some(Want { to: vec![to], speed, reach, by })
    }
}

/// A mob id as the group functions name an animal (Java: its UUID; the order of the ids stands in for the UUIDs').
fn animal_id(id: u32) -> AnimalId {
    AnimalId(0, i64::from(id))
}

fn mob_id(a: AnimalId) -> u32 {
    a.1 as u32
}

/// `BlockPos.distSqr` of the blocks of two points.
fn block_distance_sqr(a: Vec3, b: Vec3) -> i64 {
    let (a, b) = (a.block(), b.block());
    (0..3).map(|i| i64::from(a[i] - b[i]).pow(2)).sum()
}

/// `markFleeing(ticks, warns)` of a ground animal: it counts as fleeing for the ticks, its action is cleared, and a
/// new flight starts with the species' warning (`onFlightStart`); the leader of a sounder is noted in `files`.
#[allow(clippy::too_many_arguments)]
fn mark_fleeing(m: &mut Mind, b: &Body, ticks: i64, warns: bool, now: i64, alarms: &mut Vec<ForestAlarm>, files: &mut Vec<u32>, out: &mut Vec<Command>) {
    m.ground.action = Action::NONE;
    if m.alarm.mark_fleeing(ticks, now) && flight_start(m, b, warns, now, alarms, out) {
        files.push(b.id);
    }
}

/// `WildBoar.snort(false)`: the snort of the warning charge, without an alarm.
fn snort(m: &mut Mind, b: &Body, now: i64, out: &mut Vec<Command>) {
    if let Some(s) = m.snort.snort(false, now, b.baby, b.pos, b.id as i32, &mut m.random) {
        out.push(Command::Sound { id: wild_boar::SNORT_SOUND, at: b.pos, volume: s.volume, pitch: s.pitch });
    }
}

/// `DailyRoutine.settle`: the action of the bout where the animal stands (`PolishAnimal.settle`); the boar's wallow
/// may turn the ground under it to mud (`BoarRooting.wallow`).
fn settle(m: &mut Mind, b: &Body, cx: &Cx, out: &mut Vec<Command>) {
    let (activity, wallow) = m.ground.routine.settling();
    let s = routine::settle(m.tag.species, activity, wallow, cx.w, b.pos.block(), &mut m.random, cx.rules);
    m.ground.action = s.action;
    if s.reset_rooting {
        m.rooting.reset();
    }
    if let Some(mud) = s.mud {
        let above = [mud[0], mud[1] + 1, mud[2]];
        if !cx.w.block(above[0], above[1], above[2]).is_air() {
            out.push(Command::SetBlock { at: above, block: "minecraft:air" });
        }
        out.push(Command::SetBlock { at: mud, block: "minecraft:mud" });
    }
}

/// One tick of the mind of a roe deer or a wild boar: the behaviours of its SmartBrainLib brain in their order (the
/// core ones `LeaveWater`, `Panic`, `WarnCharge`, `FollowHerd`, `FleeFromPlayers`, then the idle ones: `Idle` while
/// watchful, else `DailyRoutine`), each started when it may and stopped when it must; the walk target the last of
/// them set goes to the body (`MoveToWalkTarget`). Then the boar's rooting, the voice and the look.
fn think_ground(m: &mut Mind, b: &Body, cx: &Cx, alarms: &mut Vec<ForestAlarm>, files: &mut Vec<u32>, out: &mut Vec<Command>) {
    let now = cx.input.now;
    let w = cx.w;
    let players = &cx.input.players;
    let species = m.tag.species;
    let profile = species.profile();
    let params = flee::params(species);
    let boar = species == Species::WildBoar;
    // `serverTick`: the home is where it was first seen.
    if m.ground.home.is_none() {
        m.ground.home = Some(b.pos);
    }

    // A new blow: the hurt sound (the body is silent).
    if let Some(h) = b.hurt.filter(|h| m.ground.seen_hurt != Some(h.stamp)) {
        m.ground.seen_hurt = Some(h.stamp);
        let pitch = voice_pitch(&mut m.random, b.baby);
        out.push(Command::Sound { id: HURT_SOUND, at: b.pos, volume: 1.0, pitch });
    }

    // `leader()`: the leader of its group, alive and loaded.
    let leader = m.ground.herd_leader.and_then(|l| cx.peers.get(&l).filter(|p| p.species == species).map(|p| (l, *p)));
    let leader_info = leader.map(|(_, p)| (p.fleeing, b.pos.entity_distance(p.pos)));

    // The walk target of this tick (the last behaviour to set it wins), whether the navigation stops first, and
    // where the head turns.
    let mut walk: Option<Want> = None;
    let mut stop = false;
    let mut look: Option<Vec3> = None;

    // `LeaveWater`: one tick, then its cooldown.
    if b.in_water && !m.alarm.is_fleeing(now) && now >= m.ground.leave_water_at {
        m.ground.leave_water_at = now + 1 + i64::from(world::LEAVE_WATER_COOLDOWN);
        if let Some(p) = world::leave_water_target(w, b.pos.block()) {
            walk = Want::one(Vec3::bottom_center(p[0], p[1], p[2]), params.leave_water_speed, 0, Walker::LeaveWater);
        }
    }

    // `Panic` (SmartBrainLib): a blow of a kind that makes animals panic, while the game remembers it.
    if let Some(until) = m.ground.panic_until {
        if b.age < until {
            if !b.path_in_progress {
                if let Some(t) = flee::panic_target(w, b.pos, b.hurt.and_then(|h| h.from), b.on_fire, &mut m.random) {
                    walk = Want::one(t, params.panic_speed, 1, Walker::Panic);
                }
            }
        } else {
            m.ground.panic_until = None;
        }
    } else if let Some(h) = b.hurt.filter(|h| h.panics && b.age - h.stamp <= HURT_MEMORY) {
        if let Some(t) = flee::panic_target(w, b.pos, h.from, b.on_fire, &mut m.random) {
            mark_fleeing(m, b, PANIC_MARK, true, now, alarms, files, out);
            walk = Want::one(t, params.panic_speed, 0, Walker::Panic);
            m.ground.panic_until = Some(b.age + PANIC_MIN + i64::from(m.random.next_int(PANIC_SPREAD)));
        }
    }

    // `WarnCharge`: the sow that holds her ground.
    if boar {
        if let Some((mut charge, until)) = m.ground.charge.take() {
            let player = charge.target.and_then(|e| players.iter().find(|p| p.entity_id == e));
            match player {
                Some(p) if now <= until && charge.keep_running(now, Some(p)) => {
                    let step = charge.tick(now, b.pos, p);
                    if step.stand {
                        walk = None;
                        stop = true;
                        m.ground.action = Action::ALERT;
                        snort(m, b, now, out);
                    } else if let Some(aim) = step.aim {
                        walk = Want::one(aim, wild_boar::CHARGE_SPEED, 0, Walker::Charge);
                    }
                    if let Some(at) = step.look_at {
                        look = Some(at.add(Vec3::new(0.0, PLAYER_EYE, 0.0)));
                    }
                    m.ground.charge = Some((charge, until));
                }
                _ => {
                    // `stop`: the warning is over; the walk target is cleared.
                    m.ground.action = charge.stop(&mut m.ground.boar, now, m.ground.action);
                    walk = None;
                    stop = true;
                }
            }
        } else if let Some(i) = wild_boar::WarnCharge::start_target(m.ground.boar.holds_ground(b.baby, now), b.pos, players) {
            let mut charge = wild_boar::WarnCharge::default();
            m.ground.boar.warning = true;
            let step = charge.start(now, b.pos, &players[i]);
            snort(m, b, now, out);
            if let Some(aim) = step.aim {
                walk = Want::one(aim, wild_boar::CHARGE_SPEED, 0, Walker::Charge);
            }
            m.ground.charge = Some((charge, now + wild_boar::CHARGE_TICKS + wild_boar::STAND_TICKS + 5));
        }
    }

    // `FollowHerd` (the boar; not while it warns): back to a leader too far away, or in single file behind the
    // animal ahead while the leader flees.
    if boar {
        let fleeing = m.alarm.is_fleeing(now);
        let warning = m.ground.boar.warning;
        let in_file = herd::in_file(leader.map(|(_, p)| p.fleeing));
        let ahead = m
            .ground
            .file_ahead
            .and_then(|a| cx.peers.get(&a).filter(|p| p.species == species).map(|p| (animal_id(a), b.pos.entity_distance(p.pos))));
        let follow_leader = leader.map(|(l, p)| herd::FollowLeader { id: animal_id(l), fleeing: p.fleeing });
        let target = herd::follow_target(animal_id(b.id), b.no_ai, follow_leader, ahead, fleeing).map(mob_id);
        let (speed, close, start) = herd::follow_params(in_file);
        let place = |t: u32| cx.peers.get(&t).map(|p| p.pos);
        let eye = Vec3::new(0.0, f64::from(species.entity().eye_height), 0.0);
        if let Some(f) = m.ground.follow {
            match place(f.target) {
                Some(at) if !warning && now <= f.until && target == Some(f.target) && b.pos.distance_sqr(at) >= f64::from(close * close) => {
                    if in_file {
                        mark_fleeing(m, b, herd::FILE_FLEE_MARK, false, now, alarms, files, out);
                    }
                    // The walk target follows the animal (`MoveToWalkTarget` takes a new path when it moved on).
                    if walk.is_none() && b.path_in_progress && m.ground.walk_by == Walker::Follow {
                        walk = Want::one(at, f.speed, f.reach, Walker::Follow);
                    }
                    look = Some(at.add(eye));
                }
                _ => {
                    // `stop`: its own walk target is cleared.
                    m.ground.follow = None;
                    if walk.is_none() && m.ground.walk_by == Walker::Follow {
                        stop = true;
                    }
                }
            }
        } else if !warning {
            if let Some((t, at)) = target.and_then(|t| place(t).map(|at| (t, at))) {
                if b.pos.distance_sqr(at) >= f64::from(start * start) {
                    let reach = close.ceil() as i32;
                    m.ground.follow = Some(Follow { target: t, until: now + FOLLOW_TICKS, speed, reach });
                    walk = Want::one(at, speed, reach, Walker::Follow);
                    look = Some(at.add(eye));
                    if in_file {
                        mark_fleeing(m, b, herd::FILE_FLEE_MARK, false, now, alarms, files, out);
                    }
                }
            }
        }
    }

    // `FleeFromPlayers`: from a player within the flight distance, or from the source of an alarm.
    let boar_state = m.ground.boar;
    let flee_of = |p: &Player| {
        let d = flee::flee_distance(profile, p);
        if boar { boar_state.flee_distance(b.baby, now, d) } else { d }
    };
    let mother_holds = boar
        && b.baby
        && m.ground.mother.and_then(|mother| cx.peers.get(&mother)).is_some_and(|p| wild_boar::mother_holds(true, p.holds, b.pos.entity_distance(p.pos)));
    let flees_alone = !boar || wild_boar::flees_alone(boar_state.warning, b.baby, mother_holds, leader_info);
    // `runAway`: a new leg away from this place, and whether the flight warns.
    let mut leg: Option<(Vec3, bool)> = None;
    if let Some(f) = m.flight {
        let player = f.player.and_then(|e| players.iter().find(|p| p.entity_id == e));
        let d = player.map_or(0.0, &flee_of);
        if now - f.started < flee::MAX_TICKS && flee::flee_keep_running(flees_alone, &f.start, now, b.pos, player, d, params.beyond) {
            let from = player.map_or(f.from, |p| p.pos);
            m.flight = Some(Flight { from, ..f });
            if flee::reaim(b.path_in_progress, b.age as i32) {
                leg = Some((from, f.start.warns));
            }
        } else {
            m.flight = None;
        }
    } else {
        let threat = flee::nearest_threat(b.pos, players, &flee_of);
        if let Some(start) = flee::flee_start(flees_alone, threat, &m.alarm, now) {
            let (from, player) = match start.from {
                flee::FleeFrom::Player(i) => (players[i].pos, Some(players[i].entity_id)),
                flee::FleeFrom::Alarm(s) => (s, None),
            };
            if start.alarm_until.is_some() {
                m.alarm.clear_alarm();
            }
            m.flight = Some(Flight { start, player, from, started: now });
            leg = Some((from, start.warns));
        }
    }
    if let Some((from, warns)) = leg {
        let legs = flee::leg_targets(w, b.pos, from, &mut m.random);
        if !legs.is_empty() {
            walk = Some(Want { to: legs, speed: params.speed, reach: 0, by: Walker::Flee });
        }
        mark_fleeing(m, b, flee::FLEE_MARK, warns, now, alarms, files, out);
    }

    // The idle behaviours, the first that applies: `Idle` (alert) while watchful, else the daily routine.
    let fleeing = m.alarm.is_fleeing(now);
    let near = flee::player_near(b.pos, players, &flee_of, params.alert_beyond, fleeing || boar_state.warning);
    let watchful = flee::watchful(&m.alarm, now, near);
    let interrupted = watchful || boar && herd::wants_to_follow(leader_info);
    if let Some(until) = m.ground.idle_until {
        if now > until {
            m.ground.idle_until = None;
            m.ground.action = Action::NONE;
        }
    } else if m.ground.routine_on {
        let leader_distance = leader_info.map(|(_, d)| d);
        if now <= m.ground.routine_until && m.ground.routine.should_keep_running(profile, fleeing, interrupted, now, cx.day_time, leader_distance) {
            // `tick`: arrived at the place of the bout, or stuck on the way (the walk target of the bout's first tick
            // is gone by now: the body walks its path or has none).
            if m.ground.routine.tick(now, b.pos, b.path_in_progress, false) {
                walk = None;
                stop = true;
                settle(m, b, cx, out);
            }
        } else {
            m.ground.action = DailyRoutine::stop(m.ground.action);
            m.ground.bout = None;
            m.ground.routine_on = false;
        }
    } else if watchful {
        m.ground.idle_until = Some(now + IDLE_MIN + i64::from(m.random.next_int(IDLE_SPREAD)));
        m.ground.action = Action::ALERT;
    } else if DailyRoutine::can_start(fleeing, interrupted) {
        let input = routine::RoutineInput {
            species,
            pos: b.pos,
            home: m.ground.home.unwrap_or(b.pos),
            game_time: now,
            time_of_day: cx.day_time,
            leader: leader.map(|(_, p)| routine::Leader { pos: p.pos, bout: p.bout }),
        };
        let start = m.ground.routine.start(&input, w, &mut m.random);
        m.ground.action = Action::NONE;
        m.ground.bout = Some(start.activity);
        m.ground.routine_on = true;
        m.ground.routine_until = now + i64::from(routine::REST_MAX) + routine::WALK_TICKS;
        match start.walk {
            Some(walk_to) => walk = Want::one(walk_to.target, walk_to.speed, 1, Walker::Routine),
            None => settle(m, b, cx, out),
        }
    }

    // The boar's rooting (`WildBoar.onServerTick`, `BoarRooting.dig`).
    if boar && m.rooting.tick(m.ground.action == Action::ROOT, b.baby, &mut m.random) {
        if let wild_boar::DigOutcome::Patch(patch) = wild_boar::dig(w, b.pos.block(), &mut m.random, cx.rules) {
            for r in patch {
                if r.clear_above {
                    out.push(Command::SetBlock { at: [r.ground[0], r.ground[1] + 1, r.ground[2]], block: "minecraft:air" });
                }
                let block = if r.new == BlockKind::CoarseDirt { "minecraft:coarse_dirt" } else { "minecraft:rooted_dirt" };
                out.push(Command::SetBlock { at: r.ground, block });
            }
        }
    }

    let fleeing = m.alarm.is_fleeing(now);
    m.fleeing = fleeing;
    m.ground.walking = b.path_in_progress;
    voice(m, b, cx.day_time, fleeing, out);

    // The body: stop, walk, look.
    if stop {
        out.push(Command::Stop { id: b.id });
        m.ground.walk_to = None;
        m.ground.walk_by = Walker::Nobody;
    }
    // A walk sent in the last tick that left no path in progress found none (a penned animal, the edge of the loaded
    // chunks): the next one waits, or a cornered animal would have the game search three paths in every tick. Java's
    // `FleeFromPlayers` does search in every tick there; the wait is ours, for the cost.
    if m.ground.walk_sent == Some(now - 1) && !b.path_in_progress {
        m.ground.no_path_until = now + NO_PATH_HOLD;
    }
    if let Some(want) = walk.filter(|_| now >= m.ground.no_path_until) {
        let single = if want.to.len() == 1 { Some(want.to[0]) } else { None };
        // `MoveToWalkTarget.tick`: while it walks, a new target within two blocks of the last one changes nothing.
        let kept = !stop && b.path_in_progress && single.zip(m.ground.walk_to).is_some_and(|(a, last)| block_distance_sqr(a, last) <= 4);
        m.ground.walk_by = want.by;
        if !kept {
            m.ground.walk_to = single;
            m.ground.walk_sent = Some(now);
            out.push(Command::Walk { id: b.id, to: want.to, speed: want.speed, reach: want.reach });
        }
    }
    if let Some(at) = look {
        out.push(Command::Look { id: b.id, at });
    }

    // The look: renamed when it changed (the roe deer's rump patch flares while it is alarmed).
    let flared = species == Species::RoeDeer && m.alarm.flared(now);
    m.tag.look = body::look(species, m.tag.traits, b.baby, cx.sub, m.ground.action, flared);
    let name = m.tag.name();
    if name != b.name {
        out.push(Command::Rename { id: b.id, name });
    }
}

/// The start of a flight (`onFlightStart`): the bark or the snort, and its alarm. True when the animal is a boar that
/// leads its sounder: the sounder then lines up behind it (`formFile`).
fn flight_start(m: &mut Mind, b: &Body, warns: bool, now: i64, alarms: &mut Vec<ForestAlarm>, out: &mut Vec<Command>) -> bool {
    let id = b.id as i32;
    match m.tag.species {
        Species::RoeDeer => {
            if let Some(bark) = m.bark.on_flight_start(warns, b.baby, now, b.pos, id, &mut m.random) {
                out.push(Command::Sound { id: roe_deer::BARK_SOUND, at: b.pos, volume: bark.volume, pitch: bark.pitch });
                alarms.push(bark.alarm);
            }
        }
        Species::WildBoar => {
            let leads = m.ground.herd_leader.is_none();
            let (snort, file) = wild_boar::on_flight_start(&mut m.snort, warns, b.baby, leads, now, b.pos, id, &mut m.random);
            if let Some(s) = snort {
                out.push(Command::Sound { id: wild_boar::SNORT_SOUND, at: b.pos, volume: s.volume, pitch: s.pitch });
                alarms.extend(s.alarm);
            }
            return file;
        }
        // The squirrel and the jay have no warning at the start of a flight.
        Species::RedSquirrel | Species::EurasianJay => {}
    }
    false
}

/// Whether `p` lies within `radius` blocks (horizontal) of `at` and 64 blocks up or down (`FaunaSpawner.near`).
fn near(p: Vec3, at: Vec3, radius: f64) -> bool {
    (p.y - at.y).abs() <= 64.0 && (p.x - at.x).powi(2) + (p.z - at.z).powi(2) <= radius * radius
}

// ------------------------------------------------------------------ the Eurasian jay

/// The body of a jay as its mind sees it in a tick ([`jay::JayBody`]): the snapshot of the game, the state the mind
/// keeps between ticks, and what the tick asks of the game's navigation.
struct JayOf<'a> {
    b: &'a Body,
    cx: &'a Cx<'a>,
    alarm: &'a mut AnimalAlarm,
    flight: &'a mut JayFlight,
    action: &'a mut Action,
    carrying: &'a mut bool,
    bout: &'a mut Activity,
    home: Vec3,
    /// Where the body is after this tick's landing, and its velocity (the snapshot's otherwise).
    pos: Vec3,
    velocity: Vec3,
    /// The walk target set in this tick, and whether the navigation stops first.
    walk: Option<Want>,
    stop: bool,
}

impl JayOf<'_> {
    fn eye(&self) -> Vec3 {
        self.pos.add(Vec3::new(0.0, f64::from(Species::EurasianJay.entity().eye_height), 0.0))
    }
}

impl jay::JayBody for JayOf<'_> {
    fn entity_id(&self) -> i32 {
        self.b.id as i32
    }
    fn pos(&self) -> Vec3 {
        self.pos
    }
    fn eye_pos(&self) -> Vec3 {
        self.eye()
    }
    fn home(&self) -> Vec3 {
        self.home
    }
    fn time_of_day(&self) -> i64 {
        self.cx.day_time
    }
    fn sub_season(&self) -> Option<SubSeason> {
        Some(self.cx.sub)
    }
    fn on_ground(&self) -> bool {
        self.b.on_ground
    }
    fn in_water(&self) -> bool {
        self.b.in_water
    }
    fn nearest_threat(&self) -> Option<Vec3> {
        let players = &self.cx.input.players;
        let profile = Species::EurasianJay.profile();
        flee::nearest_threat(self.pos, players, &|p| flee::flee_distance(profile, p)).map(|i| players[i].pos)
    }
    fn sees_runner(&self) -> bool {
        let eye = self.eye();
        jay::sees_runner(self.pos, &self.cx.input.players, &|p| self.cx.w.sight_clear(eye, p.pos.add(Vec3::new(0.0, PLAYER_EYE, 0.0))))
    }
    fn alarm(&mut self) -> &mut AnimalAlarm {
        self.alarm
    }
    fn action(&self) -> Action {
        *self.action
    }
    fn set_action(&mut self, a: Action) {
        *self.action = a;
    }
    fn set_bout(&mut self, a: Activity) {
        *self.bout = a;
    }
    fn carrying(&self) -> bool {
        *self.carrying
    }
    fn set_carrying(&mut self, c: bool) {
        *self.carrying = c;
    }
    fn path_in_progress(&self) -> bool {
        self.b.path_in_progress
    }
    fn stop_navigation(&mut self) {
        self.stop = true;
        self.walk = None;
    }
    fn set_walk_target(&mut self, target: Vec3, speed: f32, close_enough: i32) {
        self.walk = Want::one(target, speed, close_enough, Walker::Routine);
    }
    fn flight_active(&self) -> bool {
        self.flight.active()
    }
    fn fly_to(&mut self, target: Vec3, landing: jay::Landing, speed: f64, r: &mut dyn FaunaRandom) -> bool {
        if !self.flight.fly_to(self.cx.w, self.pos, self.velocity, target, landing, speed, self.cx.input.now, r) {
            return false;
        }
        // `flyTo`: `getNavigation().stop()`.
        self.stop_navigation();
        true
    }
}

/// One tick of the mind of a Eurasian jay (R7-3b; Java `EurasianJay`): a new blow (`hurtServer`), `LeaveWater` of its
/// brain, then `onServerTick`: the tick of its flight ([`JayFlight::tick`]) and of its mind ([`jay::JayMind::tick`]),
/// before it a screech the forest ambience handed to it. Then its voice, what the navigation is asked, and its look.
fn think_jay(m: &mut Mind, b: &Body, cx: &Cx, alarms: &mut Vec<ForestAlarm>, out: &mut Vec<Command>) {
    let now = cx.input.now;
    let w = cx.w;
    let species = m.tag.species;
    // `serverTick`: the home is where it was first seen.
    let home = *m.jay.home.get_or_insert(b.pos);

    // A new blow: the hurt sound (the body is silent), and the flight from it (`JayMind.hurt`).
    if let Some(h) = b.hurt.filter(|h| m.jay.seen_hurt != Some(h.stamp)) {
        m.jay.seen_hurt = Some(h.stamp);
        let pitch = voice_pitch(&mut m.random, b.baby);
        out.push(Command::Sound { id: HURT_SOUND, at: b.pos, volume: sound_volume(species), pitch });
        m.jay.mind.hurt(h.from, b.pos, now, &mut m.random);
    }

    // `LeaveWater`: one tick, then its cooldown; a flying jay is not the navigation's.
    let mut walk: Option<Want> = None;
    if b.in_water && !m.jay.flight.active() && !m.alarm.is_fleeing(now) && now >= m.jay.leave_water_at {
        m.jay.leave_water_at = now + 1 + i64::from(world::LEAVE_WATER_COOLDOWN);
        if let Some(p) = world::leave_water_target(w, b.pos.block()) {
            walk = Want::one(Vec3::bottom_center(p[0], p[1], p[2]), flee::params(species).leave_water_speed, 0, Walker::LeaveWater);
        }
    }

    // `JayFlight.tick`: the velocity of the next move, or the landing.
    let (mut pos, mut velocity) = (b.pos, b.velocity);
    let mut landed = None;
    match m.jay.flight.tick(w, b.pos, b.yaw, now) {
        // On the ground, or a flight that ended in the air: the body is the game's.
        FlightStep::Ground | FlightStep::Stalled => {}
        FlightStep::Fly { velocity: v, yaw } => {
            out.push(Command::Fly { id: b.id, velocity: v, yaw });
            velocity = v;
        }
        FlightStep::Landed { at, landing } => {
            match at {
                Some(at) => {
                    out.push(Command::Place { id: b.id, at });
                    pos = at;
                }
                None => out.push(Command::Fly { id: b.id, velocity: Vec3::ZERO, yaw: None }),
            }
            velocity = Vec3::ZERO;
            landed = Some(landing);
        }
    }

    // The mind over the body of this tick.
    let answer = std::mem::take(&mut m.jay.answer);
    let (walk, stop) = {
        let Mind { random, alarm, bout, jay: state, .. } = &mut *m;
        let Jay { mind, flight, action, carrying, .. } = state;
        let mut j = JayOf { b, cx, alarm, flight, action, carrying, bout, home, pos, velocity, walk, stop: false };
        if let Some(landing) = landed {
            mind.landed(landing, now, &mut j);
        }
        // `answerAmbience`: the screech of the forest ambience; then `tick` with the jay's own screech at a runner.
        let handed = answer.then(|| mind.screech(now, &mut j, random));
        let own = mind.tick(now, &mut j, w, random);
        for s in handed.into_iter().chain(own) {
            out.push(Command::Sound { id: jay::SCREECH_SOUND, at: s.alarm.source, volume: s.volume, pitch: s.pitch });
            alarms.push(s.alarm);
        }
        (j.walk, j.stop)
    };

    let fleeing = m.alarm.is_fleeing(now);
    m.fleeing = fleeing;
    m.jay.walking = b.path_in_progress;
    voice(m, b, cx.day_time, fleeing, out);

    // The body: stop, walk.
    if stop {
        out.push(Command::Stop { id: b.id });
        m.jay.walk_to = None;
    }
    if let Some(want) = walk {
        // `MoveToWalkTarget.tick`: while it walks, a new target within two blocks of the last one changes nothing.
        let to = want.to[0];
        let kept = !stop && b.path_in_progress && m.jay.walk_to.is_some_and(|last| block_distance_sqr(to, last) <= 4);
        if !kept {
            m.jay.walk_to = Some(to);
            out.push(Command::Walk { id: b.id, to: want.to, speed: want.speed, reach: want.reach });
        }
    }

    // The look: renamed when it changed (the action, the acorn in its bill).
    let mut look = body::look(species, m.tag.traits, b.baby, cx.sub, m.jay.action, false);
    look.hidden = jay::hidden_bones(m.jay.carrying).to_owned();
    m.tag.look = look;
    let name = m.tag.name();
    if name != b.name {
        out.push(Command::Rename { id: b.id, name });
    }
}

// ------------------------------------------------------------------ the red squirrel

/// The body of a squirrel as its mind sees it in a tick ([`squirrel::SquirrelBody`]): the snapshot of the game, the
/// state the mind keeps between ticks, its tree motion with the body that motion moves, and what the tick asks of
/// the game's navigation.
struct SquirrelOf<'a> {
    b: &'a Body,
    cx: &'a Cx<'a>,
    alarm: &'a mut AnimalAlarm,
    motion: &'a mut TreeMotion,
    action: &'a mut Action,
    bout: &'a mut Activity,
    /// `RedSquirrel.cone` (the trait of its tag).
    cone: &'a mut bool,
    home: Vec3,
    /// The body of this tick as the tree motion left it.
    body: TreeBody,
    /// The walk target set in this tick, and whether the navigation stops first.
    walk: Option<Want>,
    stop: bool,
}

impl SquirrelOf<'_> {
    /// `TreeMotion.enter`: a move that began the tree mode stopped the navigation and cleared its walk target.
    fn entered(&mut self) {
        if std::mem::take(&mut self.body.entered) {
            self.stop = true;
            self.walk = None;
        }
    }
}

impl squirrel::SquirrelBody for SquirrelOf<'_> {
    fn entity_id(&self) -> i32 {
        self.b.id as i32
    }
    fn pos(&self) -> Vec3 {
        self.body.pos
    }
    fn home(&self) -> Vec3 {
        self.home
    }
    fn time_of_day(&self) -> i64 {
        self.cx.day_time
    }
    fn sub_season(&self) -> Option<SubSeason> {
        Some(self.cx.sub)
    }
    fn nearest_threat(&self) -> Option<Vec3> {
        let players = &self.cx.input.players;
        let profile = Species::RedSquirrel.profile();
        flee::nearest_threat(self.body.pos, players, &|p| flee::flee_distance(profile, p)).map(|i| players[i].pos)
    }
    fn alarm(&mut self) -> &mut AnimalAlarm {
        self.alarm
    }
    fn action(&self) -> Action {
        *self.action
    }
    fn set_action(&mut self, a: Action) {
        *self.action = a;
    }
    fn set_bout(&mut self, a: Activity) {
        *self.bout = a;
    }
    fn set_cone(&mut self, cone: bool) {
        *self.cone = cone;
    }
    fn path_in_progress(&self) -> bool {
        // A path the tree mode stopped in this tick is gone.
        self.b.path_in_progress && !self.stop
    }
    fn set_walk_target(&mut self, target: Vec3, speed: f32, close_enough: i32) {
        self.walk = Want::one(target, speed, close_enough, Walker::Routine);
    }
    fn pos_away(&mut self, from: Vec3, horizontal: i32, vertical: i32, r: &mut dyn FaunaRandom) -> Option<Vec3> {
        flee::land_pos_away(self.cx.w, self.body.pos, horizontal, vertical, from, r)
    }
    fn motion_active(&self) -> bool {
        self.motion.active()
    }
    fn motion_busy(&self) -> bool {
        self.motion.busy()
    }
    fn trunk(&self) -> Option<squirrel::Trunk> {
        self.motion.trunk()
    }
    fn side(&self) -> squirrel::Side {
        self.motion.side()
    }
    fn height_on_trunk(&self) -> f64 {
        self.motion.height_on_trunk(&self.body)
    }
    fn climb(&mut self, to_y: f64, speed: f64) -> f64 {
        self.motion.climb(self.cx.w, &self.body, to_y, speed)
    }
    fn switch_side(&mut self, to: squirrel::Side) -> bool {
        self.motion.switch_side(self.cx.w, &self.body, to)
    }
    fn leap(&mut self, to: squirrel::Trunk) -> bool {
        self.motion.leap(self.cx.w, &self.body, to)
    }
    fn grab(&mut self, radius: i32) -> bool {
        let took = self.motion.grab(self.cx.w, &mut self.body, radius);
        self.entered();
        took
    }
    fn hop_onto(&mut self, top: Vec3) -> bool {
        let hops = self.motion.hop_onto(self.cx.w, &mut self.body, top);
        self.entered();
        hops
    }
    fn attach(&mut self, t: squirrel::Trunk, side: squirrel::Side) -> bool {
        let took = self.motion.attach(self.cx.w, &mut self.body, t, side);
        self.entered();
        took
    }
    fn descend(&mut self, speed: f64) -> bool {
        self.motion.descend(self.cx.w, &self.body, speed)
    }
    fn jump_down(&mut self) -> bool {
        self.motion.jump_down(self.cx.w, &self.body)
    }
    fn drop_off(&mut self) {
        self.motion.drop(self.cx.w, &mut self.body);
    }
}

/// One tick of the mind of a red squirrel (R7-3c; Java `RedSquirrel`): a new blow (`hurtServer`), the calendar of
/// `PolishAnimal.serverTick`, `LeaveWater` of its brain, then `onServerTick`: a trunk caught in a fall or a rescue
/// out of the leaves, the tick of its tree mode ([`TreeMotion::tick`]) and of its mind
/// ([`squirrel::SquirrelMind::tick`]). Then what the navigation is asked, where the tree mode keeps the body, and
/// its look.
fn think_squirrel(m: &mut Mind, b: &Body, cx: &Cx, out: &mut Vec<Command>) {
    let now = cx.input.now;
    let w = cx.w;
    let species = m.tag.species;
    // `serverTick`: the home is where it was first seen.
    let home = *m.squirrel.home.get_or_insert(b.pos);
    // In the tree mode the body is where the motion put it last and turned as it turned it, whatever the game did
    // to it since (a blow's knockback, a push, its weight).
    let (pos, yaw) = m.squirrel.held.filter(|_| m.squirrel.motion.active()).unwrap_or((b.pos, b.yaw));

    // A new blow: the hurt sound (the body is silent), and the flight from it (`SquirrelMind.hurt`).
    if let Some(h) = b.hurt.filter(|h| m.squirrel.seen_hurt != Some(h.stamp)) {
        m.squirrel.seen_hurt = Some(h.stamp);
        let pitch = voice_pitch(&mut m.random, b.baby);
        out.push(Command::Sound { id: HURT_SOUND, at: pos, volume: sound_volume(species), pitch });
        m.squirrel.mind.hurt(h.from, pos, now, &mut m.random);
    }

    // `PolishAnimal.serverTick`, the calendar: a young one out of its season grows up (the squirrel has no season
    // of young and no group).
    if rhythm::calendar_due(now, b.id as i32) && rhythm::out_of_season_young(species, cx.sub, b.baby, b.age_locked) {
        out.push(Command::SetAge { id: b.id, age: 0 });
    }

    // `LeaveWater`: one tick, then its cooldown; a squirrel on a trunk is not the navigation's.
    let mut walk: Option<Want> = None;
    if b.in_water && !m.squirrel.motion.active() && !m.alarm.is_fleeing(now) && now >= m.squirrel.leave_water_at {
        m.squirrel.leave_water_at = now + 1 + i64::from(world::LEAVE_WATER_COOLDOWN);
        if let Some(p) = world::leave_water_target(w, b.pos.block()) {
            walk = Want::one(Vec3::bottom_center(p[0], p[1], p[2]), flee::params(species).leave_water_speed, 0, Walker::LeaveWater);
        }
    }

    // `onServerTick`: the tree motion, then the mind over the body of this tick.
    let (width, height) = species.size(b.baby);
    let mut body = TreeBody { pos, yaw, on_ground: b.on_ground, fall_distance: b.fall_distance, age: b.age, id: b.id as i32, width, height, placed: false, entered: false };
    let (walk, stop, body) = {
        let Mind { tag, random, alarm, bout, squirrel: state, .. } = &mut *m;
        let Squirrel { mind, motion, action, .. } = state;
        // A fall beside a trunk is caught; else, every `RESCUE_CHECK` ticks, a body inside leaves on the ground
        // mode (after a load, a fall) takes the trunk next to it or gets out.
        if !motion.active() && !motion.try_catch(w, &mut body) && (b.age + i64::from(b.id)).rem_euclid(i64::from(squirrel::RESCUE_CHECK)) == 0 {
            motion.rescue(w, &mut body);
        }
        motion.tick(w, &mut body);
        let mut s = SquirrelOf { b, cx, alarm, motion, action, bout, cone: &mut tag.traits.cone, home, body, walk, stop: false };
        s.entered();
        mind.tick(now, &mut s, w, random);
        (s.walk, s.stop, s.body)
    };

    m.fleeing = m.alarm.is_fleeing(now);
    m.squirrel.walking = b.path_in_progress;

    // The body: stop, walk.
    if stop {
        out.push(Command::Stop { id: b.id });
        m.squirrel.walk_to = None;
    }
    if let Some(want) = walk {
        // `MoveToWalkTarget.tick`: while it walks, a new target within two blocks of the last one changes nothing.
        let to = want.to[0];
        let kept = !stop && b.path_in_progress && m.squirrel.walk_to.is_some_and(|last| block_distance_sqr(to, last) <= 4);
        if !kept {
            m.squirrel.walk_to = Some(to);
            out.push(Command::Walk { id: b.id, to: want.to, speed: want.speed, reach: want.reach });
        }
    }
    // The tree mode: the body put where the motion has it and kept at rest there, each tick (the game's own tick
    // moves a body by its velocity and only then lets its weight change that, so a body at rest stays). Its end: the
    // body put on its free place once, the game's physics takes over.
    match m.squirrel.motion.step(&body) {
        TreeStep::Ground => m.squirrel.held = None,
        TreeStep::Release { at } => {
            out.push(Command::Place { id: b.id, at });
            m.squirrel.held = None;
        }
        TreeStep::Hold { at, yaw } => {
            out.push(Command::Place { id: b.id, at });
            out.push(Command::Fly { id: b.id, velocity: Vec3::ZERO, yaw: Some(yaw) });
            m.squirrel.held = Some((at, yaw));
        }
    }

    // The look: renamed when it changed (the action, the food it holds, the kind of the leg of its tree mode).
    let mut look = body::look(species, m.tag.traits, b.baby, cx.sub, m.squirrel.action, false);
    look.motion = m.squirrel.motion.kind();
    m.tag.look = look;
    let name = m.tag.name();
    if name != b.name {
        out.push(Command::Rename { id: b.id, name });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::habitat::plan_biome;
    use super::super::jay_flight;
    use super::super::{report, State};
    use super::super::super::settings::PolandSettings;
    use super::super::super::vanilla_forests::{self as vf, VanillaForestWorld};
    use super::super::super::world::PolandWorld;
    use std::sync::{Arc, OnceLock};

    /// Flat grass at y 64 (the ground of the mod's animals), daylight, everything loaded.
    struct Flat;

    impl FaunaWorld for Flat {
        fn loaded(&self, _: i32, _: i32) -> bool {
            true
        }
        fn ground_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn canopy_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            None
        }
        fn block(&self, _: i32, y: i32, _: i32) -> Block {
            if y == 64 {
                Block { kind: BlockKind::GrassBlock, spawnable_on: true, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR }
            } else if y < 64 {
                Block { kind: BlockKind::Dirt, spawnable_on: true, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR }
            } else {
                Block::AIR
            }
        }
        fn raw_brightness(&self, _: i32, _: i32, _: i32) -> i32 {
            15
        }
        fn box_has_fluid(&self, _: &Aabb) -> bool {
            false
        }
        fn box_blocked(&self, b: &Aabb, _: bool) -> bool {
            b.min.y < 65.0
        }
    }

    /// The flat ground of [`Flat`] in a habitat biome of the level, with water in the columns of `water` (the ground
    /// block and below) and shrubs (two blocks of leaves on the ground) in the columns of `shrubs`.
    struct Land {
        biome: HabitatBiome,
        water: fn(i32, i32) -> bool,
        shrubs: fn(i32, i32) -> bool,
    }

    impl Land {
        fn of(biome: HabitatBiome) -> Land {
            Land { biome, water: |_, _| false, shrubs: |_, _| false }
        }
    }

    impl FaunaWorld for Land {
        fn loaded(&self, _: i32, _: i32) -> bool {
            true
        }
        fn ground_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn canopy_y(&self, x: i32, z: i32) -> i32 {
            if (self.shrubs)(x, z) { 67 } else { 65 }
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            Some(self.biome)
        }
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            if y <= 64 && y > 60 && (self.water)(x, z) {
                Block { kind: BlockKind::Other, fluid: world::Fluid::Water, ..Block::AIR }
            } else if (65..67).contains(&y) && (self.shrubs)(x, z) {
                Block { kind: BlockKind::Other, leaves: true, collision_top: Some(1.0), replaceable: false, ..Block::AIR }
            } else {
                Flat.block(x, y, z)
            }
        }
        fn raw_brightness(&self, _: i32, _: i32, _: i32) -> i32 {
            15
        }
        fn box_has_fluid(&self, _: &Aabb) -> bool {
            false
        }
        fn box_blocked(&self, b: &Aabb, _: bool) -> bool {
            b.min.y < 65.0
        }
    }

    fn world() -> Arc<PolandWorld> {
        static W: OnceLock<Arc<PolandWorld>> = OnceLock::new();
        W.get_or_init(|| Arc::new(PolandWorld::new(12345, PolandSettings::PRESET))).clone()
    }

    /// The model of a "Default + Polish Forests" world: the habitats are the biomes of the level ([`Land`]).
    fn level_model() -> VanillaForestWorld {
        let code = vf::code(HabitatBiome::OAK_HORNBEAM_FOREST).unwrap();
        VanillaForestWorld::new(12345, 63, Arc::new(move |_, _| code), Box::new(|b, _| b))
    }

    fn player(id: i32, x: f64, z: f64, sprinting: bool) -> Player {
        Player { entity_id: id, pos: Vec3::new(x, 65.0, z), alive: true, spectator: false, sneaking: false, sprinting, invisible: false, armor_cover: 0.0 }
    }

    fn animal(species: Species, traits: Traits, baby: bool, id: u32, x: f64, z: f64) -> Body {
        let name = Tag { species, traits, look: body::look(species, traits, baby, sub_season(0), Action::NONE, false) }.name();
        Body { baby, ..Body::at(id, name, Vec3::new(x, 65.0, z)) }
    }

    fn deer(id: u32, x: f64, z: f64) -> Body {
        animal(Species::RoeDeer, Traits::default(), false, id, x, z)
    }

    /// A grown boar: a male, or a sow of a rank.
    fn boar(id: u32, x: f64, z: f64, male: bool, seniority: u8) -> Body {
        animal(Species::WildBoar, Traits { male, seniority, ..Default::default() }, false, id, x, z)
    }

    fn input(now: i64, players: Vec<Player>, bodies: Vec<Body>) -> TickInput {
        TickInput { now, clock: 6000, seed: 12345, players, bodies, spawn_mobs: true, mob_griefing: true, height: (-64, 384) }
    }

    /// The first world clock time at a time of day in a sub-season.
    fn clock_at(sub: SubSeason, day_time: i64) -> i64 {
        (0..4000).map(|d| d * 24000 + day_time).find(|&c| sub_season(c) == sub).expect("a day of the sub-season")
    }

    /// The places of a walk of an animal at a speed modifier, if the tick asked for one.
    fn walk_of(out: &[Command], who: u32, at_speed: f32) -> Option<&Vec<Vec3>> {
        out.iter().find_map(|c| match c {
            Command::Walk { id, to, speed, .. } if *id == who && *speed == at_speed => Some(to),
            _ => None,
        })
    }

    fn action_of(b: &Body) -> Action {
        Tag::parse(&b.name).expect("ours").look.action
    }

    /// A stand-in for the game side: the bodies, the paths they walk (straight to the place, a tenth of a block a
    /// tick times the speed modifier), the velocities they fly by (no collisions: the routes are planned free) and
    /// the game time. A body that flew and is not told to fly on drops until something is under it.
    struct Sim {
        live: FaunaLive,
        bodies: Vec<Body>,
        paths: HashMap<u32, (Vec3, f32, i32)>,
        /// The velocity of the next move of a flying body (`Command::Fly`).
        flights: HashMap<u32, Vec3>,
        /// The bodies off the ground.
        air: HashSet<u32>,
        now: i64,
        clock: i64,
        /// The blocks set so far.
        blocks: Vec<([i32; 3], &'static str)>,
    }

    impl Sim {
        fn new(clock: i64, bodies: Vec<Body>) -> Sim {
            Sim { live: FaunaLive::new(1), bodies, paths: HashMap::new(), flights: HashMap::new(), air: HashSet::new(), now: 0, clock, blocks: Vec::new() }
        }

        fn body(&mut self, id: u32) -> &mut Body {
            self.bodies.iter_mut().find(|b| b.id == id).expect("the body")
        }

        fn at(&self, id: u32) -> Vec3 {
            self.bodies.iter().find(|b| b.id == id).expect("the body").pos
        }

        /// The leader of the animal's group (itself when it leads).
        fn herd(&self, id: u32) -> u32 {
            self.live.mind_facts(id).herd.unwrap_or(id)
        }

        /// Ticks with the animals held where they stand (the walks of the routine would take them apart): the time
        /// of a calendar tick of each, for the groups to form.
        fn gather(&mut self, w: &dyn FaunaWorld, model: &dyn HabitatModel, ticks: usize) {
            for _ in 0..ticks {
                let at: Vec<Vec3> = self.bodies.iter().map(|b| b.pos).collect();
                self.step(w, model, vec![]);
                self.paths.clear();
                for (b, at) in self.bodies.iter_mut().zip(at) {
                    b.pos = at;
                }
            }
        }

        /// One tick: the bodies move along their paths, the minds think, their commands are applied.
        fn step(&mut self, w: &dyn FaunaWorld, model: &dyn HabitatModel, players: Vec<Player>) -> Vec<Command> {
            self.now += 1;
            self.clock += 1;
            for b in &mut self.bodies {
                b.age += 1;
                b.velocity = Vec3::ZERO;
                if let Some(v) = self.flights.remove(&b.id) {
                    b.pos = b.pos.add(v);
                    b.velocity = v;
                    b.on_ground = false;
                    self.air.insert(b.id);
                } else if self.air.contains(&b.id) {
                    let under = |at: Vec3| w.box_blocked(&Aabb::at_feet(at.add(Vec3::new(0.0, -0.02, 0.0)), 0.4, 0.3), false);
                    let mut fell = 0.0;
                    while fell < 0.5 && !under(b.pos) {
                        b.pos.y -= 0.01;
                        fell += 0.01;
                    }
                    b.on_ground = under(b.pos);
                    if b.on_ground {
                        self.air.remove(&b.id);
                    }
                }
                if let Some(&(to, speed, reach)) = self.paths.get(&b.id) {
                    let d = Vec3::new(to.x - b.pos.x, 0.0, to.z - b.pos.z);
                    let step = 0.1 * f64::from(speed);
                    if d.length() <= step.max(f64::from(reach)) {
                        if reach == 0 {
                            b.pos = Vec3::new(to.x, b.pos.y, to.z);
                        }
                        self.paths.remove(&b.id);
                    } else {
                        b.velocity = d.normalize().scale(step);
                        b.pos = b.pos.add(b.velocity);
                    }
                }
                b.path_in_progress = self.paths.contains_key(&b.id);
            }
            let input = TickInput { now: self.now, clock: self.clock, seed: 12345, players, bodies: self.bodies.clone(), spawn_mobs: false, mob_griefing: true, height: (-64, 384) };
            let out = self.live.tick(&input, w, model, &|_, _, _| true);
            for c in &out {
                match c {
                    Command::Walk { id, to, speed, reach } => {
                        self.paths.insert(*id, (to[0], *speed, *reach));
                    }
                    Command::Stop { id } => {
                        self.paths.remove(id);
                    }
                    Command::Fly { id, velocity, yaw } => {
                        self.paths.remove(id);
                        self.flights.insert(*id, *velocity);
                        if let Some(yaw) = yaw {
                            self.body(*id).yaw = *yaw;
                        }
                    }
                    Command::Place { id, at } => {
                        self.flights.remove(id);
                        self.air.insert(*id);
                        let b = self.body(*id);
                        b.pos = *at;
                        b.velocity = Vec3::ZERO;
                    }
                    Command::Rename { id, name } => self.body(*id).name = name.clone(),
                    Command::SetAge { id, age } => self.body(*id).baby = *age < 0,
                    Command::Remove { id } => self.bodies.retain(|b| b.id != *id),
                    Command::SetBlock { at, block } => self.blocks.push((*at, *block)),
                    _ => {}
                }
            }
            out
        }
    }

    #[test]
    fn a_player_close_by_makes_a_deer_flee_and_bark() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let i = input(1, vec![player(7, 3.0, 0.0, false)], vec![deer(42, 0.0, 0.0)]);
        let out = live.tick(&i, &Flat, &*w, &|_, _, _| true);
        // A leg of the flight: places away from the player, at the flight's speed, to be reached exactly.
        let legs = out.iter().find_map(|c| match c {
            Command::Walk { id: 42, to, speed, reach: 0 } if *speed == flee::params(Species::RoeDeer).speed => Some(to),
            _ => None,
        });
        let legs = legs.expect("a walk");
        assert!(!legs.is_empty() && legs.iter().all(|p| p.x < 1.0), "away from the player: {legs:?}");
        assert!(!out.iter().any(|c| matches!(c, Command::Push { .. })), "{out:?}");
        assert!(out.iter().any(|c| matches!(c, Command::Sound { id: roe_deer::BARK_SOUND, .. })), "{out:?}");
        // The flared rump patch shows in the name.
        assert!(out.iter().any(|c| matches!(c, Command::Rename { id: 42, name } if name.contains("_flared"))), "{out:?}");
        assert!(live.fleeing(42));
    }

    #[test]
    fn a_far_player_leaves_it_alone_and_a_wanderer_far_from_everyone_despawns() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let i = input(20, vec![player(7, 60.0, 0.0, false)], vec![deer(42, 0.0, 0.0)]);
        let out = live.tick(&i, &Flat, &*w, &|_, _, _| true);
        assert!(!out.iter().any(|c| matches!(c, Command::Push { .. } | Command::Remove { .. })), "{out:?}");
        assert!(walk_of(&out, 42, flee::params(Species::RoeDeer).speed).is_none() && !live.fleeing(42), "{out:?}");
        let i = input(40, vec![player(7, 200.0, 0.0, false)], vec![deer(42, 0.0, 0.0)]);
        let out = live.tick(&i, &Flat, &*w, &|_, _, _| true);
        assert!(out.contains(&Command::Remove { id: 42 }), "{out:?}");
        // One of the spawn at generation stays.
        let mut d = deer(43, 0.0, 0.0);
        d.name = d.name.replacen("||", "|g|", 1);
        assert!(Tag::parse(&d.name).unwrap().traits.generation, "{}", d.name);
        let out = live.tick(&input(60, vec![player(7, 200.0, 0.0, false)], vec![d]), &Flat, &*w, &|_, _, _| true);
        assert!(!out.contains(&Command::Remove { id: 43 }), "{out:?}");
    }

    #[test]
    fn a_bark_makes_the_neighbours_flee_on_the_next_tick() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let run = flee::params(Species::RoeDeer).speed;
        let bodies = vec![deer(1, 0.0, 0.0), deer(2, -8.0, 0.0)];
        // A sneaking player: the roe deer's flight distance is its fleeMin, 20 blocks.
        let mut p = player(7, 15.0, 0.0, false);
        p.sneaking = true;
        let out = live.tick(&input(1, vec![p], bodies.clone()), &Flat, &*w, &|_, _, _| true);
        assert!(walk_of(&out, 1, run).is_some());
        assert!(walk_of(&out, 2, run).is_none(), "deer 2 is beyond the player's reach");
        // It stands alert instead: the player is within its flight distance plus ten blocks.
        assert!(out.iter().any(|c| matches!(c, Command::Rename { id: 2, name } if name.ends_with("|ALERT"))), "{out:?}");
        let out = live.tick(&input(2, vec![p], bodies), &Flat, &*w, &|_, _, _| true);
        assert!(walk_of(&out, 2, run).is_some(), "deer 2 heard the bark: {out:?}");
    }

    #[test]
    fn spawned_groups_are_named_bodies_and_the_switch_stops_them() {
        let w = world();
        let mut live = FaunaLive::new(3);
        let mut found = false;
        // The forest chunks of the preset world have animals at generation (the flat stand-in ground takes any column).
        let mut forest = Vec::new();
        'search: for gx in -40..40 {
            for gz in -40..40 {
                let (x, z) = (gx * 96 + 8, gz * 96 + 8);
                if Species::EurasianJay.profile().weight(Some(plan_biome(&w, x, z))) >= 0.5 {
                    forest.push([x >> 4, z >> 4]);
                    if forest.len() == 40 {
                        break 'search;
                    }
                }
            }
        }
        assert!(forest.len() >= 10, "forest chunks: {}", forest.len());
        for &c in &forest {
            live.chunk_generated(c);
        }
        for t in 1..10 {
            for c in live.tick(&input(t, vec![], vec![]), &Flat, &*w, &|_, _, _| true) {
                if let Command::Spawn { kind, name, baby, .. } = c {
                    let tag = Tag::parse(&name).expect(&name);
                    assert_eq!(kind, body::base_kind(tag.species));
                    assert!(tag.traits.generation);
                    if baby {
                        assert!(matches!(tag.species, Species::RoeDeer | Species::WildBoar), "{name}");
                    }
                    // Only a boar has a rank; the leader of a sounder is a sow of rank 10 and more.
                    assert!(tag.traits.seniority == 0 || tag.species == Species::WildBoar, "{name}");
                    assert!(tag.traits.seniority < 10 || !tag.traits.male, "{name}");
                    found = true;
                }
            }
        }
        assert!(found, "no animal in {} forest chunks", forest.len());
        live.set_options("forest_fauna = false");
        for cx in 0..40 {
            live.chunk_generated([cx, 1]);
        }
        let out = live.tick(&input(11, vec![], vec![]), &Flat, &*w, &|_, _, _| true);
        assert!(!out.iter().any(|c| matches!(c, Command::Spawn { .. })));
        // Another world's seed: nothing at all.
        let mut i = input(12, vec![player(7, 3.0, 0.0, false)], vec![deer(42, 0.0, 0.0)]);
        i.seed = 1;
        assert!(live.tick(&i, &Flat, &*w, &|_, _, _| true).is_empty());
    }

    fn jay(id: u32, x: f64, z: f64) -> Body {
        animal(Species::EurasianJay, Traits::default(), false, id, x, z)
    }

    fn squirrel(id: u32, x: f64, z: f64) -> Body {
        animal(Species::RedSquirrel, Traits::default(), false, id, x, z)
    }

    /// A forest on the flat ground of [`Flat`], in the oak-hornbeam biome: a closed canopy of leaves at y 75 to 77,
    /// and under it a tuft of leaves at y 70 in every third column each way (a perch under the crown).
    struct Wood;

    impl Wood {
        fn tuft(x: i32, z: i32) -> bool {
            x.rem_euclid(3) == 0 && z.rem_euclid(3) == 0
        }
    }

    impl FaunaWorld for Wood {
        fn loaded(&self, _: i32, _: i32) -> bool {
            true
        }
        fn ground_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn canopy_y(&self, _: i32, _: i32) -> i32 {
            78
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            Some(HabitatBiome::OAK_HORNBEAM_FOREST)
        }
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            if (75..=77).contains(&y) || y == 70 && Wood::tuft(x, z) {
                Block { kind: BlockKind::Other, leaves: true, collision_top: Some(1.0), replaceable: false, ..Block::AIR }
            } else {
                Flat.block(x, y, z)
            }
        }
        fn raw_brightness(&self, _: i32, _: i32, _: i32) -> i32 {
            15
        }
        fn box_has_fluid(&self, _: &Aabb) -> bool {
            false
        }
        fn box_blocked(&self, b: &Aabb, _: bool) -> bool {
            let cells = |lo: f64, hi: f64| lo.floor() as i32..=(hi - 1.0e-7).floor() as i32;
            cells(b.min.x, b.max.x).any(|x| {
                cells(b.min.y, b.max.y)
                    .any(|y| cells(b.min.z, b.max.z).any(|z| self.block(x, y, z).collision_top.is_some_and(|top| f64::from(y) + top > b.min.y)))
            })
        }
    }

    // -------------------------------------------------------------- the red squirrel

    /// A stand of trees on the flat ground of [`Flat`], in a habitat biome: upright logs ten blocks tall (y 65 to 74)
    /// in the columns of `trunks`, a closed crown of leaves at y 72 to 76 around and over them, and stone at the
    /// places of `stones`. The collisions are those of whole blocks, the leaves left out where the squirrel's tree
    /// mode asks so.
    struct Stand {
        biome: HabitatBiome,
        trunks: fn(i32, i32) -> bool,
        stones: fn(i32, i32, i32) -> bool,
    }

    impl Stand {
        fn of(trunks: fn(i32, i32) -> bool) -> Stand {
            Stand { biome: HabitatBiome::OAK_HORNBEAM_FOREST, trunks, stones: |_, _, _| false }
        }
    }

    impl FaunaWorld for Stand {
        fn loaded(&self, _: i32, _: i32) -> bool {
            true
        }
        fn ground_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn canopy_y(&self, _: i32, _: i32) -> i32 {
            77
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            Some(self.biome)
        }
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            let solid = Block { kind: BlockKind::Other, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR };
            if (65..=74).contains(&y) && (self.trunks)(x, z) {
                Block { log: Some(world::Log { radius_px: None, orientation: world::LogOrientation::Upright }), ..solid }
            } else if y >= 65 && (self.stones)(x, y, z) {
                solid
            } else if (72..=76).contains(&y) {
                Block { leaves: true, sturdy_top: false, ..solid }
            } else {
                Flat.block(x, y, z)
            }
        }
        fn raw_brightness(&self, _: i32, _: i32, _: i32) -> i32 {
            15
        }
        fn box_has_fluid(&self, _: &Aabb) -> bool {
            false
        }
        fn box_blocked(&self, b: &Aabb, through_leaves: bool) -> bool {
            let cells = |lo: f64, hi: f64| lo.floor() as i32..=(hi - 1.0e-7).floor() as i32;
            cells(b.min.x, b.max.x).any(|x| {
                cells(b.min.y, b.max.y).any(|y| {
                    cells(b.min.z, b.max.z).any(|z| {
                        let block = self.block(x, y, z);
                        !(through_leaves && block.leaves) && block.collision_top.is_some_and(|top| f64::from(y) + top > b.min.y)
                    })
                })
            })
        }
    }

    /// The kind of the leg of a squirrel's tree mode, as the census reads it.
    fn leg(sim: &Sim, id: u32) -> squirrel::MotionKind {
        sim.live.mind_facts(id).squirrel.expect("a squirrel's mind").kind
    }

    /// One tick of a squirrel's life in a stand, with what the tree mode must keep: while it lasts the body is put
    /// at its place and held there in every tick, never pushed, never walked, and never moved by more than a leap's
    /// step; the place is clear of every block but the leaves.
    fn squirrel_step(sim: &mut Sim, w: &Stand, model: &dyn HabitatModel, id: u32, players: Vec<Player>) -> Vec<Command> {
        let before = sim.at(id);
        let was = leg(sim, id);
        let out = sim.step(w, model, players);
        let kind = leg(sim, id);
        assert!(!out.iter().any(|c| matches!(c, Command::Push { .. })), "{out:?}");
        let placed = out.iter().find_map(|c| match c {
            Command::Place { id: i, at } if *i == id => Some(*at),
            _ => None,
        });
        let held = out.iter().any(|c| matches!(c, Command::Fly { id: i, velocity, yaw: Some(_) } if *i == id && *velocity == Vec3::ZERO));
        if kind != squirrel::MotionKind::GROUND {
            let at = placed.unwrap_or_else(|| panic!("in the tree without a place: {out:?}"));
            assert!(held, "not held: {out:?}");
            assert!(!out.iter().any(|c| matches!(c, Command::Walk { id: i, .. } if *i == id)), "{out:?}");
            assert!(squirrel::clear(w, &Aabb::at_feet(at, 0.4, 0.45)), "inside a block at {at:?}");
            if was != squirrel::MotionKind::GROUND {
                assert!(at.distance_to(before) < 0.6, "a jump from {before:?} to {at:?}");
            }
            assert_eq!(sim.at(id), at);
        } else {
            assert!(!held, "held on the ground: {out:?}");
        }
        // The name carries the kind for the clients.
        let name = &sim.bodies.iter().find(|b| b.id == id).unwrap().name;
        assert_eq!(Tag::parse(name).unwrap().look.motion, kind, "{name}");
        out
    }

    #[test]
    fn a_squirrel_flees_up_a_trunk_and_around_it_away_from_a_player() {
        let model = level_model();
        // A trunk two blocks east of the squirrel, with a stone against its west side three blocks up (a branch).
        let w = Stand { stones: |x, y, z| (x, y, z) == (2, 68, 0), ..Stand::of(|x, z| (x, z) == (3, 0)) };
        let mut sim = Sim::new(6000, vec![squirrel(9, 1.5, 0.5)]);
        // Its first tick alone: it may take the trunk beside it at once, for its bout.
        let first = sim.step(&w, &model, vec![]);
        // A player runs up from the west and stays (within the flight distance of the squirrel wherever it climbs).
        let threat = || vec![player(7, -0.5, 0.5, true)];
        let (mut climbed, mut fled, mut east, mut run) = (false, false, false, false);
        let mut stops = first.iter().filter(|c| matches!(c, Command::Stop { id: 9 })).count();
        let mut states = HashSet::new();
        for t in 0..400 {
            let out = squirrel_step(&mut sim, &w, &model, 9, threat());
            let at = sim.at(9);
            let kind = leg(&sim, 9);
            stops += out.iter().filter(|c| matches!(c, Command::Stop { id: 9 })).count();
            climbed |= kind == squirrel::MotionKind::CLIMB;
            run |= kind == squirrel::MotionKind::RUN && at.y > 66.0;
            fled |= sim.live.fleeing(9);
            east |= at.x > 4.0;
            let b = &sim.bodies[0];
            let state = report::animal_snapshot(9, &b.name, b.pos, b.velocity, b.on_ground, false, sim.live.mind_facts(9), sub_season(6000)).unwrap().animal.unwrap().state;
            states.insert(state);
            // It never comes down while the player stands there.
            assert!(!climbed || kind != squirrel::MotionKind::GROUND, "tick {t}: back on the ground at {at:?}");
        }
        // Up the side it reached the trunk by as far as the branch lets it, round the trunk to the far side, and up
        // there to a safe height, where it watches.
        assert!(climbed && fled && run && east, "climbed {climbed}, fled {fled}, ran round {run}, east {east}");
        assert_eq!(stops, 1, "the navigation stops once, when the tree mode begins");
        let at = sim.at(9);
        assert!(at.y - 65.0 >= squirrel::SAFE_HEIGHT && at.x > 4.0, "{at:?}");
        assert_eq!((leg(&sim, 9), action_of(&sim.bodies[0])), (squirrel::MotionKind::CLING, Action::ALERT));
        assert!(states.contains(&State::CLIMBING) && states.contains(&State::FLEEING) && states.contains(&State::ALERT), "{states:?}");
        // The clients play the climb, frozen while it clings.
        let tag = Tag::parse(&sim.bodies[0].name).unwrap();
        assert_eq!(body::tag_animation(&tag, 0.0, false, Vec3::ZERO), "move.climb");
        assert!(body::animation_frozen(&tag));
    }

    #[test]
    fn a_squirrel_leaps_to_another_tree_when_the_threat_comes_close() {
        let model = level_model();
        // Two trunks three blocks apart.
        let w = Stand::of(|x, z| (x, z) == (3, 0) || (x, z) == (7, 0));
        let mut sim = Sim::new(6000, vec![squirrel(9, 1.5, 0.5)]);
        sim.step(&w, &model, vec![]);
        // A player on the ground to the west: up the first trunk to a safe height.
        for _ in 0..200 {
            squirrel_step(&mut sim, &w, &model, 9, vec![player(7, -0.5, 0.5, true)]);
        }
        let low = sim.at(9);
        assert!(low.x < 3.0 && low.y - 65.0 >= squirrel::SAFE_HEIGHT && action_of(&sim.bodies[0]) == Action::ALERT, "{low:?}");
        // The threat comes close, as high as the crown (a player on a scaffold west of the trunk): higher up the
        // trunk, round to its far side, and when that is not far enough over to the next crown.
        let close = Player { pos: Vec3::new(0.5, 73.0, 0.5), ..player(7, 0.5, 0.5, false) };
        let (mut leapt, mut higher) = (false, false);
        for _ in 0..600 {
            squirrel_step(&mut sim, &w, &model, 9, vec![close]);
            higher |= sim.at(9).y > low.y + 0.9;
            if leg(&sim, 9) == squirrel::MotionKind::LEAP {
                leapt = true;
            } else if leapt {
                break;
            }
        }
        assert!(higher && leapt, "higher {higher}, leapt {leapt}");
        // It landed on the side of the second trunk that faced it, in its crown.
        let at = sim.at(9);
        assert!((at.x - (7.5 - 0.72)).abs() < 1e-6 && (at.z - 0.5).abs() < 1e-6 && at.y > 70.0, "{at:?}");
        assert_eq!(leg(&sim, 9), squirrel::MotionKind::CLING);
    }

    #[test]
    fn a_squirrel_feeds_on_the_ground_climbs_a_tree_and_comes_down() {
        let model = level_model();
        // A few trunks around its home; a summer morning, nobody near.
        let w = Stand::of(|x, z| x.rem_euclid(6) == 3 && z.rem_euclid(6) == 0 && x.abs() < 20 && z.abs() < 20);
        let mut sim = Sim::new(clock_at(SubSeason::MID_SUMMER, 500), vec![squirrel(9, 0.5, 0.5)]);
        sim.step(&w, &model, vec![]);
        let home = sim.at(9);
        let mut kinds = HashSet::new();
        let (mut ground_meals, mut forage_walks, mut tree_walks, mut ascents, mut descents, mut far) = (0, 0, 0, 0, 0, 0.0_f64);
        let mut last = squirrel::MotionKind::GROUND;
        let mut rested_high = false;
        for _ in 0..12000 {
            let out = squirrel_step(&mut sim, &w, &model, 9, vec![]);
            let kind = leg(&sim, 9);
            let action = action_of(&sim.bodies[0]);
            kinds.insert(format!("{kind:?}"));
            ground_meals += usize::from(kind == squirrel::MotionKind::GROUND && action == Action::EAT);
            forage_walks += out.iter().filter(|c| matches!(c, Command::Walk { id: 9, speed, .. } if *speed == 1.3)).count();
            tree_walks += out.iter().filter(|c| matches!(c, Command::Walk { id: 9, speed, reach: 1, .. } if *speed == 1.2)).count();
            ascents += usize::from(last == squirrel::MotionKind::GROUND && kind != squirrel::MotionKind::GROUND);
            descents += usize::from(last != squirrel::MotionKind::GROUND && kind == squirrel::MotionKind::GROUND);
            rested_high |= kind == squirrel::MotionKind::CLING && action == Action::REST && sim.at(9).y > 68.0;
            far = far.max(sim.at(9).horizontal(home));
            assert!(!sim.live.fleeing(9));
            // A descent ends on the ground, nowhere else.
            if last == squirrel::MotionKind::DESCEND && kind == squirrel::MotionKind::GROUND {
                assert!(sim.at(9).y < 65.2, "left in the air at {:?}", sim.at(9));
            }
            last = kind;
        }
        assert!(ground_meals > 100 && forage_walks >= 1, "ticks eating on the ground {ground_meals}, hops between stops {forage_walks}");
        assert!(tree_walks >= 1 && ascents >= 2 && descents >= 2, "walks to a tree {tree_walks}, up {ascents}, down {descents}");
        for kind in ["GROUND", "RUN", "CLIMB", "DESCEND", "CLING"] {
            assert!(kinds.contains(kind), "never {kind}: {kinds:?}");
        }
        assert!(rested_high, "no rest in a crown");
        assert!(far <= f64::from(Species::RedSquirrel.profile().home_range) + 12.0, "{far} blocks from home");
    }

    #[test]
    fn a_squirrel_moves_along_the_crowns_by_leaps() {
        let model = level_model();
        let w = Stand::of(|x, z| x.rem_euclid(4) == 3 && z == 0 && x.abs() < 20);
        let mut sim = Sim::new(clock_at(SubSeason::MID_SUMMER, 500), vec![squirrel(9, 1.5, 0.5)]);
        let mut trunks = HashSet::new();
        let mut leaps = 0;
        let mut last = squirrel::MotionKind::GROUND;
        sim.step(&w, &model, vec![]);
        for _ in 0..24000 {
            squirrel_step(&mut sim, &w, &model, 9, vec![]);
            let kind = leg(&sim, 9);
            leaps += usize::from(kind == squirrel::MotionKind::LEAP && last != squirrel::MotionKind::LEAP && sim.at(9).y > 68.0);
            if kind == squirrel::MotionKind::CLING {
                trunks.insert(sim.live.minds[&9].squirrel.motion.trunk().map(|t| t.x));
            }
            last = kind;
        }
        assert!(leaps >= 1 && trunks.len() >= 2, "leaps {leaps}, trunks {trunks:?}");
    }

    #[test]
    fn a_blow_makes_a_squirrel_cry_and_flee_and_its_death_has_its_sound() {
        let model = level_model();
        let w = Stand::of(|x, z| (x, z) == (3, 0));
        let mut sim = Sim::new(6000, vec![squirrel(9, -1.5, 0.5)]);
        sim.step(&w, &model, vec![]);
        // It may be on its way to the trunk already (a walk that is kept: `MoveToWalkTarget` takes no new path to
        // the same place).
        let walking = sim.paths.contains_key(&9);
        // A blow from the west.
        let age = sim.body(9).age;
        sim.body(9).hurt = Some(Hurt { stamp: age, from: Some(Vec3::new(-4.5, 65.0, 0.5)), panics: true });
        let cries = |out: &[Command]| out.iter().filter(|c| matches!(c, Command::Sound { id: HURT_SOUND, volume, .. } if *volume == 1.0)).count();
        let out = squirrel_step(&mut sim, &w, &model, 9, vec![]);
        assert_eq!(cries(&out), 1, "{out:?}");
        // It runs to the trunk at the flight's speed and up it, and is not cried about again.
        let (mut ran, mut fled, mut top) = (false, false, 65.0_f64);
        for t in 0..200 {
            let out = squirrel_step(&mut sim, &w, &model, 9, vec![]);
            assert_eq!(cries(&out), 0, "tick {t}: {out:?}");
            ran |= out.iter().any(|c| matches!(c, Command::Walk { id: 9, speed, reach: 1, .. } if *speed == 2.2));
            fled |= sim.live.fleeing(9);
            top = top.max(sim.at(9).y);
        }
        assert!((ran || walking) && fled && top - 65.0 >= squirrel::SAFE_HEIGHT, "ran {ran}, fled {fled}, up to {top}");
        // Its death: vanilla's sound, and its mind is gone.
        sim.body(9).alive = false;
        let out = sim.step(&w, &model, vec![]);
        assert_eq!(out.iter().filter(|c| matches!(c, Command::Sound { id: DEATH_SOUND, volume, .. } if *volume == 1.0)).count(), 1, "{out:?}");
        assert_eq!(sim.live.animals(), 0);
    }

    #[test]
    fn a_squirrel_with_no_tree_near_runs_away_on_the_ground() {
        let model = level_model();
        let land = Land::of(HabitatBiome::OAK_HORNBEAM_FOREST);
        let mut sim = Sim::new(6000, vec![squirrel(9, 0.5, 0.5)]);
        sim.step(&land, &model, vec![]);
        let mut away = None;
        for t in 0..60 {
            let out = sim.step(&land, &model, vec![player(7, 3.5, 0.5, false)]);
            assert!(!out.iter().any(|c| matches!(c, Command::Push { .. } | Command::Fly { .. } | Command::Place { .. })), "tick {t}: {out:?}");
            away = away.or(out.iter().find_map(|c| match c {
                Command::Walk { id: 9, to, speed, reach: 0 } if *speed == 2.0 => Some(to[0]),
                _ => None,
            }));
        }
        let away = away.expect("a walk away");
        assert!(away.x < 0.5, "away from the player: {away:?}");
        assert!(sim.live.fleeing(9) && sim.at(9).x < 0.0 && leg(&sim, 9) == squirrel::MotionKind::GROUND);
    }

    #[test]
    fn a_squirrel_in_the_air_beside_a_trunk_catches_it_and_one_in_the_leaves_gets_out() {
        let model = level_model();
        let w = Stand::of(|x, z| (x, z) == (3, 0));
        // Loaded from a save on a trunk: the tree mode is not saved, so it falls, and catches the trunk again.
        let mut live = FaunaLive::new(1);
        let mut b = squirrel(9, 2.7, 0.5);
        b.pos.y = 69.3;
        b.on_ground = false;
        let out = live.tick(&input(1, vec![], vec![b.clone()]), &w, &model, &|_, _, _| true);
        assert!(!out.iter().any(|c| matches!(c, Command::Place { .. } | Command::Fly { .. })), "not yet: {out:?}");
        b.pos.y = 67.6;
        b.fall_distance = 1.7;
        b.age = 1;
        let out = live.tick(&input(2, vec![], vec![b.clone()]), &w, &model, &|_, _, _| true);
        let at = Vec3::new(3.5 - 0.72, 67.6, 0.5);
        assert!(out.iter().any(|c| matches!(c, Command::Place { id: 9, at: p } if p.distance_to(at) < 1e-9)), "{out:?}");
        assert!(out.contains(&Command::Fly { id: 9, velocity: Vec3::ZERO, yaw: Some(squirrel::climb_yaw(squirrel::Side::WEST)) }), "{out:?}");
        assert!(out.contains(&Command::Stop { id: 9 }), "{out:?}");
        assert_eq!(live.mind_facts(9).squirrel.unwrap().kind, squirrel::MotionKind::CLING);
        // A blow knocks the body off the bark for a tick: it is put back where it clung.
        b.pos = Vec3::new(2.3, 67.5, 0.9);
        b.age = 2;
        let out = live.tick(&input(3, vec![], vec![b.clone()]), &w, &model, &|_, _, _| true);
        assert!(out.iter().any(|c| matches!(c, Command::Place { id: 9, at: p } if p.distance_to(at) < 1e-9)), "{out:?}");

        // Inside the leaves of a crown on the ground mode, far from any trunk: out onto a free place.
        let mut live = FaunaLive::new(1);
        let mut b = squirrel(4, 12.5, 12.5);
        b.pos.y = 75.5;
        b.on_ground = false;
        let mut placed = None;
        for t in 1..=10 {
            b.age = t;
            let out = live.tick(&input(t, vec![], vec![b.clone()]), &w, &model, &|_, _, _| true);
            placed = placed.or(out.iter().find_map(|c| match c {
                Command::Place { id: 4, at } => Some(*at),
                _ => None,
            }));
            assert!(!out.iter().any(|c| matches!(c, Command::Fly { .. })), "{out:?}");
        }
        // The top of the crown is its free place.
        assert_eq!(placed, Some(Vec3::new(12.5, 77.0, 12.5)));
    }

    #[test]
    fn a_squirrel_in_water_walks_out_of_it() {
        let model = level_model();
        let land = Land { water: |x, _| x >= 0, ..Land::of(HabitatBiome::OAK_HORNBEAM_FOREST) };
        let mut live = FaunaLive::new(1);
        let mut b = squirrel(9, 0.5, 0.5);
        b.in_water = true;
        let out = live.tick(&input(1, vec![], vec![b.clone()]), &land, &model, &|_, _, _| true);
        let to = walk_of(&out, 9, flee::params(Species::RedSquirrel).leave_water_speed).expect("a walk out of the water");
        assert_eq!(to[0], Vec3::new(-0.5, 65.0, 0.5));
        // Its cooldown: not again at once.
        let out = live.tick(&input(2, vec![], vec![b]), &land, &model, &|_, _, _| true);
        assert!(walk_of(&out, 9, flee::params(Species::RedSquirrel).leave_water_speed).is_none(), "{out:?}");
    }

    /// What stands under a jay's feet in the [`Wood`]: the leaves of a perch, or the ground.
    fn under(at: Vec3) -> Block {
        let [x, y, z] = at.add(Vec3::new(0.0, -0.5, 0.0)).block();
        Wood.block(x, y, z)
    }

    fn jay_facts(sim: &Sim, id: u32) -> JayFacts {
        sim.live.mind_facts(id).jay.expect("a jay's mind")
    }

    fn screeches(out: &[Command]) -> Vec<Vec3> {
        out.iter()
            .filter_map(|c| match c {
                Command::Sound { id: jay::SCREECH_SOUND, at, volume, .. } if *volume == 3.0 => Some(*at),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_jay_flees_through_the_air_under_the_crowns() {
        let model = level_model();
        let mut sim = Sim::new(6000, vec![jay(5, 0.5, 0.5)]);
        // A walking player six blocks east: within the jay's flight distance of 11 blocks.
        let threat = player(7, 6.5, 0.5, false);
        let start = sim.at(5);
        let (mut flown, mut top, mut landed) = (0, 0.0_f64, None);
        for t in 1..=300 {
            let out = sim.step(&Wood, &model, vec![threat]);
            assert!(!out.iter().any(|c| matches!(c, Command::Push { .. } | Command::Walk { .. })), "tick {t}: {out:?}");
            for c in &out {
                match c {
                    Command::Fly { id: 5, velocity, yaw } => {
                        flown += 1;
                        top = top.max(velocity.length());
                        // It turns its body the way it flies.
                        assert!(yaw.is_some() || velocity.horizontal_length() < 1.0e-3, "tick {t}: {c:?}");
                        assert!(sim.live.fleeing(5) && jay_facts(&sim, 5).flying, "tick {t}");
                    }
                    Command::Place { id: 5, at } => landed = Some(*at),
                    _ => {}
                }
            }
            if landed.is_some() {
                break;
            }
        }
        let at = landed.expect("it lands");
        // The first flight is decided at its first think tick (game time 5), the body moves from the tick after.
        assert!(flown >= 10, "{flown} ticks of flight");
        // At the flight's speed, never faster; away from the player, 10 to 22 blocks (to the middle of a block).
        assert!(top > jay::CRUISE_SPEED && top <= jay::FLEE_SPEED + 1.0e-9, "{top}");
        let d = at.horizontal(start);
        assert!(at.x < start.x && (9.0..23.5).contains(&d), "{at:?}");
        // On the leaves of a perch or on the ground, a little above it; then it watches.
        let on = under(at);
        assert!(on.leaves && at.y == 71.0 + jay_flight::LANDING_LIFT || on.kind == BlockKind::GrassBlock && at.y == 65.0 + jay_flight::LANDING_LIFT, "{at:?}");
        assert!(!jay_facts(&sim, 5).flying && jay_facts(&sim, 5).perched == on.leaves);
        assert_eq!(action_of(sim.body(5)), Action::ALERT);
        // It settles on the spot and stays there while it watches.
        for _ in 0..20 {
            sim.step(&Wood, &model, vec![threat]);
        }
        assert!(sim.body(5).on_ground && sim.at(5).distance_to(at) < 0.05, "{:?}", sim.at(5));
    }

    #[test]
    fn a_jay_in_the_open_has_no_way_to_fly_and_watches() {
        // No crowns to fly under: the jay of Java plans no route there, and stands alert (the deer beside it runs).
        let w = world();
        let mut sim = Sim::new(6000, vec![jay(5, 0.5, 0.5), deer(6, 0.5, 2.5)]);
        let mut ran = false;
        for t in 1..=40 {
            let out = sim.step(&Flat, &*w, vec![player(7, 3.5, 0.5, false)]);
            assert!(!out.iter().any(|c| matches!(c, Command::Push { .. } | Command::Fly { .. } | Command::Place { .. } | Command::Walk { id: 5, .. })), "tick {t}: {out:?}");
            ran |= walk_of(&out, 6, flee::params(Species::RoeDeer).speed).is_some();
        }
        assert!(ran);
        assert_eq!(action_of(sim.body(5)), Action::ALERT);
        assert!(sim.live.fleeing(5) && !jay_facts(&sim, 5).flying);
    }

    #[test]
    fn a_jay_spends_its_day_on_perches_and_on_the_ground() {
        let model = level_model();
        // From 6:00: bouts of feeding, moving and a little rest.
        let mut sim = Sim::new(0, vec![jay(5, 0.5, 0.5)]);
        let home = sim.at(5);
        let (mut flights, mut perches, mut grounds, mut hops, mut glides) = (0, 0, 0, 0, 0);
        let mut seen: HashSet<(bool, Action)> = HashSet::new();
        let mut was_flying = false;
        for t in 1..=9000 {
            let out = sim.step(&Wood, &model, vec![]);
            let facts = jay_facts(&sim, 5);
            flights += usize::from(facts.flying && !was_flying);
            was_flying = facts.flying;
            for c in &out {
                match c {
                    Command::Fly { id: 5, velocity, .. } => {
                        // Never faster than its cruise, and under the canopy.
                        assert!(velocity.length() <= jay::CRUISE_SPEED + 1.0e-9, "tick {t}: {c:?}");
                        glides += usize::from(jay::glides(*velocity, jay_flight::GLIDE_SLOPE));
                    }
                    Command::Place { id: 5, at } => {
                        if under(*at).leaves {
                            perches += 1;
                            assert!(facts.perched, "tick {t}");
                        } else {
                            grounds += 1;
                            assert!(!facts.perched, "tick {t}");
                        }
                    }
                    // The hops on the ground: walks of the navigation at its own speed, to the very place.
                    Command::Walk { id: 5, to, speed, reach } => {
                        assert!(*speed == 1.0 && *reach == 0 && to.len() == 1 && !facts.flying && !facts.perched, "tick {t}: {c:?}");
                        hops += 1;
                    }
                    Command::Push { .. } | Command::SetBlock { .. } => panic!("tick {t}: {c:?}"),
                    _ => {}
                }
            }
            let at = sim.at(5);
            assert!((65.0..77.7).contains(&at.y), "tick {t}: {at:?}");
            if !facts.flying {
                seen.insert((facts.perched, action_of(sim.body(5))));
            }
            // Out of spring: it carries no acorn.
            assert!(!facts.carrying && Tag::parse(&sim.body(5).name).unwrap().look.hidden == jay::ACORN, "tick {t}");
        }
        assert!(flights >= 6 && perches >= 3 && grounds >= 1 && hops >= 3 && glides >= 1, "{flights} flights, {perches} perches, {grounds} grounds, {hops} hops, {glides} glides");
        // It feeds on the ground and on a perch, and rests on a perch.
        for state in [(false, Action::EAT), (true, Action::EAT), (true, Action::REST), (true, Action::NONE)] {
            assert!(seen.contains(&state), "{state:?} of {seen:?}");
        }
        // It keeps to its home range (48 blocks; a flight beyond it turns back).
        assert!(sim.at(5).horizontal(home) < 48.0 + 24.0, "{:?}", sim.at(5));
    }

    #[test]
    fn a_jay_hides_acorns_in_autumn() {
        let model = level_model();
        let mut sim = Sim::new(clock_at(SubSeason::MID_AUTUMN, 0), vec![jay(5, 0.5, 0.5)]);
        let (mut picked, mut carried, mut hiding) = (None, 0, 0);
        let mut hidden_at = None;
        for t in 1..=9000 {
            let out = sim.step(&Wood, &model, vec![]);
            assert!(!out.iter().any(|c| matches!(c, Command::SetBlock { .. })), "tick {t}: {out:?}");
            let facts = jay_facts(&sim, 5);
            // The acorn shows in its bill exactly while it carries one.
            let shown = Tag::parse(&sim.body(5).name).unwrap().look.hidden.is_empty();
            assert_eq!(shown, facts.carrying, "tick {t}");
            if facts.carrying {
                picked.get_or_insert(sim.at(5));
                carried += usize::from(facts.flying);
                hiding += usize::from(!facts.flying && action_of(sim.body(5)) == Action::EAT);
            } else if picked.is_some() {
                hidden_at = Some(sim.at(5));
                break;
            }
        }
        let (picked, hidden_at) = (picked.expect("it picks an acorn"), hidden_at.expect("it hides it"));
        // Picked from the ground, flown 8 to 24 blocks away, pushed into the ground there for three seconds.
        assert!(picked.y < 65.1 && hidden_at.y < 65.1, "{picked:?} {hidden_at:?}");
        assert!((7.0..25.5).contains(&picked.horizontal(hidden_at)), "{picked:?} {hidden_at:?}");
        assert!(carried >= 10 && (50..=jay::CACHE_TICKS as usize + jay::THINK as usize).contains(&hiding), "{carried} {hiding}");
        assert_eq!(sim.live.minds[&5].jay.mind.caches, 1);
        // In winter no acorn is picked.
        let mut sim = Sim::new(clock_at(SubSeason::MID_WINTER, 0), vec![jay(5, 0.5, 0.5)]);
        for t in 1..=4000 {
            sim.step(&Wood, &model, vec![]);
            assert!(!jay_facts(&sim, 5).carrying, "tick {t}");
        }
    }

    #[test]
    fn a_jay_screeches_at_a_runner_it_sees() {
        let model = level_model();
        // A sprinting player 20 blocks east: beyond the flight distance (16), within the jay's sight (24).
        let runner = player(7, 20.5, 0.5, true);
        let mut sim = Sim::new(6000, vec![jay(5, 0.5, 0.5), boar(42, -12.5, 0.5, true, 0)]);
        let mut heard = Vec::new();
        let mut fled = None;
        for t in 1..=150 {
            let out = sim.step(&Flat, &model, vec![runner]);
            for at in screeches(&out) {
                heard.push((t, at));
            }
            if fled.is_none() && sim.live.fleeing(42) {
                fled = Some(t);
            }
        }
        // One screech, at its first think tick, from its eyes; the next one only after its cooldown.
        assert_eq!(heard, vec![(5, Vec3::new(0.5, 65.25, 0.5))]);
        // The boar 13 blocks behind the jay flees at the next tick: the runner himself is too far from it (33 blocks:
        // beyond its flight distance, and his own alarm only makes it stand alert there).
        assert_eq!(fled, Some(6));
        // The jay watches for three seconds, then goes on with its day.
        let mut sim = Sim::new(6000, vec![jay(5, 0.5, 0.5)]);
        for _ in 1..=5 {
            sim.step(&Flat, &model, vec![runner]);
        }
        assert_eq!(action_of(sim.body(5)), Action::ALERT);
        assert!(!sim.live.fleeing(5));
        for _ in 0..80 {
            sim.step(&Flat, &model, vec![runner]);
        }
        assert_ne!(action_of(sim.body(5)), Action::ALERT);
        // Behind a hedge (two blocks of leaves) it does not see the runner: no screech.
        let hedge = Land { shrubs: |x, _| x == 10, ..Land::of(HabitatBiome::OAK_HORNBEAM_FOREST) };
        let mut sim = Sim::new(6000, vec![jay(5, 0.5, 0.5)]);
        for t in 1..=60 {
            let out = sim.step(&hedge, &model, vec![runner]);
            assert!(screeches(&out).is_empty(), "tick {t}: {out:?}");
        }
        // At night on its roost it keeps quiet.
        let mut sim = Sim::new(18_000, vec![jay(5, 0.5, 0.5)]);
        sim.live.tick(&input(1, vec![], sim.bodies.clone()), &Flat, &model, &|_, _, _| true);
        sim.live.minds.get_mut(&5).unwrap().jay.mind.bout = Activity::REST;
        for t in 1..=60 {
            let out = sim.step(&Flat, &model, vec![runner]);
            assert!(screeches(&out).is_empty() || sim.live.minds[&5].jay.mind.bout != Activity::REST, "tick {t}: {out:?}");
        }
    }

    #[test]
    fn a_blow_makes_a_jay_cry_and_fly_and_its_death_has_its_sound() {
        let model = level_model();
        let mut sim = Sim::new(6000, vec![jay(5, 0.5, 0.5)]);
        sim.step(&Wood, &model, vec![]);
        // A blow from the east.
        let age = sim.body(5).age;
        sim.body(5).hurt = Some(Hurt { stamp: age, from: Some(Vec3::new(3.5, 65.0, 0.5)), panics: true });
        let start = sim.at(5);
        let cries = |out: &[Command]| out.iter().filter(|c| matches!(c, Command::Sound { id: HURT_SOUND, volume, .. } if *volume == jay::CALL_VOLUME)).count();
        let out = sim.step(&Wood, &model, vec![]);
        assert_eq!(cries(&out), 1, "{out:?}");
        // It flies away from the blow at its next think ticks, at the flight's speed, and is not cried about again.
        let mut landed = None;
        let mut top = 0.0_f64;
        for t in 0..200 {
            let out = sim.step(&Wood, &model, vec![]);
            assert_eq!(cries(&out), 0, "tick {t}: {out:?}");
            for c in &out {
                match c {
                    Command::Fly { id: 5, velocity, .. } => top = top.max(velocity.length()),
                    Command::Place { id: 5, at } => landed = Some(*at),
                    _ => {}
                }
            }
            if landed.is_some() {
                break;
            }
        }
        let at = landed.expect("it flies off and lands");
        assert!(at.x < start.x && at.horizontal(start) > 9.0 && top > jay::CRUISE_SPEED, "{at:?} at {top}");
        // Its death: vanilla's sound at the jay's volume, and its mind is gone.
        sim.body(5).alive = false;
        let out = sim.step(&Wood, &model, vec![]);
        assert_eq!(out.iter().filter(|c| matches!(c, Command::Sound { id: DEATH_SOUND, volume, .. } if *volume == jay::CALL_VOLUME)).count(), 1, "{out:?}");
        assert_eq!(sim.live.animals(), 0);
    }

    #[test]
    fn a_jay_in_water_walks_out_of_it() {
        // Water east of x = 0; no crowns, so it cannot fly out.
        let land = Land { water: |x, _| x >= 0, ..Land::of(HabitatBiome::OAK_HORNBEAM_FOREST) };
        let model = level_model();
        let mut live = FaunaLive::new(1);
        let mut j = jay(5, 3.5, 0.5);
        j.in_water = true;
        j.on_ground = false;
        let speed = flee::params(Species::EurasianJay).leave_water_speed;
        let out = live.tick(&input(1, vec![], vec![j.clone()]), &land, &model, &|_, _, _| true);
        assert_eq!(walk_of(&out, 5, speed), Some(&vec![Vec3::bottom_center(-1, 65, 0)]), "{out:?}");
        for t in 2..=41 {
            j.age += 1;
            let out = live.tick(&input(t, vec![], vec![j.clone()]), &land, &model, &|_, _, _| true);
            assert!(walk_of(&out, 5, speed).is_none(), "tick {t}: {out:?}");
        }
        let out = live.tick(&input(42, vec![], vec![j.clone()]), &land, &model, &|_, _, _| true);
        assert!(walk_of(&out, 5, speed).is_some(), "{out:?}");
    }

    #[test]
    fn a_flight_that_makes_no_way_ends_and_the_jay_drops() {
        let model = level_model();
        let mut sim = Sim::new(6000, vec![jay(5, 0.5, 0.5)]);
        let threat = player(7, 6.5, 0.5, false);
        // It takes off; then something the plan did not see holds the body where it is.
        let mut held = None;
        for _ in 0..60 {
            sim.step(&Wood, &model, vec![threat]);
            if jay_facts(&sim, 5).flying && sim.at(5).distance_to(Vec3::new(0.5, 65.0, 0.5)) > 2.0 {
                held = Some(sim.at(5));
                break;
            }
        }
        let held = held.expect("it takes off");
        let mut stalled = None;
        for t in 1..=jay_flight::STALL_TICKS + 5 {
            sim.flights.clear();
            sim.body(5).pos = held;
            let out = sim.step(&Wood, &model, vec![]);
            if !jay_facts(&sim, 5).flying {
                // The flight is over without a landing: nothing more is asked of the body.
                assert!(!out.iter().any(|c| matches!(c, Command::Fly { .. } | Command::Place { .. })), "tick {t}: {out:?}");
                stalled = Some(t);
                break;
            }
        }
        assert!(stalled.is_some_and(|t| t >= jay_flight::STALL_TICKS), "{stalled:?}");
    }

    #[test]
    fn the_nearest_jay_takes_the_screech_of_the_ambience() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let bodies = vec![jay(5, 30.0, 0.0), jay(6, 10.0, 0.0), deer(42, 20.0, 0.0)];
        live.tick(&input(1, vec![], bodies.clone()), &Flat, &*w, &|_, _, _| true);
        let player = Vec3::new(0.0, 65.0, 0.0);
        assert!(live.jay_near(player, ambience_jay_near()));
        assert!(!live.jay_near(Vec3::new(500.0, 65.0, 0.0), ambience_jay_near()));
        assert!(!live.answer_ambience(Vec3::new(500.0, 65.0, 0.0), ambience_jay_near(), 1, 6000), "no jay there");
        assert!(live.answer_ambience(player, ambience_jay_near(), 1, 6000));
        let out = live.tick(&input(2, vec![], bodies.clone()), &Flat, &*w, &|_, _, _| true);
        let screeches: Vec<&Command> = out.iter().filter(|c| matches!(c, Command::Sound { id: jay::SCREECH_SOUND, volume, .. } if *volume == 3.0)).collect();
        assert_eq!(screeches.len(), 1, "{out:?}");
        let Command::Sound { at, .. } = screeches[0] else { unreachable!() };
        assert_eq!(at.x, 10.0, "the nearest jay screeches");
        // It screeched just before: the next screech of the ambience is taken, but nobody screeches.
        assert!(live.answer_ambience(player, ambience_jay_near(), 3, 6000));
        let out = live.tick(&input(3, vec![], bodies.clone()), &Flat, &*w, &|_, _, _| true);
        assert!(!out.iter().any(|c| matches!(c, Command::Sound { id: jay::SCREECH_SOUND, volume, .. } if *volume == 3.0)), "{out:?}");
        // The deer heard the jay's alarm (10 blocks away) and flees; the jay watches.
        assert!(walk_of(&out, 42, flee::params(Species::RoeDeer).speed).is_some(), "{out:?}");
        assert!(out.iter().any(|c| matches!(c, Command::Rename { id: 6, name } if name.ends_with("|ALERT"))), "{out:?}");
        assert!(live.fleeing(42) && !live.fleeing(5));
    }

    fn ambience_jay_near() -> f64 {
        super::super::super::season::ambience::JAY_NEAR
    }

    #[test]
    fn the_alarm_of_the_ambience_reaches_the_animals() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let bodies = vec![deer(42, 0.0, 0.0)];
        live.tick(&input(1, vec![], bodies.clone()), &Flat, &*w, &|_, _, _| true);
        live.hear(ForestAlarm { source: Vec3::new(6.0, 66.5, 0.0), radius: 32.0, strength: 1.0, kind: alarm::AlarmKind::JAY, cause: None });
        let mut fled = false;
        for t in 2..=3 {
            let out = live.tick(&input(t, vec![], bodies.clone()), &Flat, &*w, &|_, _, _| true);
            fled |= walk_of(&out, 42, flee::params(Species::RoeDeer).speed).is_some_and(|to| to.iter().all(|p| p.x < 1.0));
        }
        assert!(fled, "the deer flees from the screech");
    }

    /// The level of a "Default + Polish Forests" world: the flat ground in an oak-hornbeam forest biome.
    struct Forested;

    impl FaunaWorld for Forested {
        fn loaded(&self, x: i32, z: i32) -> bool {
            Flat.loaded(x, z)
        }
        fn ground_y(&self, x: i32, z: i32) -> i32 {
            Flat.ground_y(x, z)
        }
        fn canopy_y(&self, x: i32, z: i32) -> i32 {
            Flat.canopy_y(x, z)
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            Some(HabitatBiome::OAK_HORNBEAM_FOREST)
        }
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            Flat.block(x, y, z)
        }
        fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32 {
            Flat.raw_brightness(x, y, z)
        }
        fn box_has_fluid(&self, b: &Aabb) -> bool {
            Flat.box_has_fluid(b)
        }
        fn box_blocked(&self, b: &Aabb, l: bool) -> bool {
            Flat.box_blocked(b, l)
        }
    }

    #[test]
    fn a_default_world_spawns_from_its_kept_chunk_habitats() {
        use super::super::super::vanilla_forests::{Column, VanillaChunk};
        let code = vf::code(HabitatBiome::OAK_HORNBEAM_FOREST).unwrap();
        let land = vf::foreign_code(vf::Foreign::Land);
        let world = level_model();
        let column = |code| Column { top: 64, surface: 64, surface_water: false, code, open: None, soil: true, snow_block: false };
        for cx in 0..40 {
            let code = if cx < 20 { code } else { land };
            let h = vf::chunk_habitats(cx, 0, &[column(code); 256], world.copses(), None);
            world.keep(VanillaChunk { habitats: Arc::new(h), bases: [0.7; 256] });
        }
        let spawns = |live: &mut FaunaLive, chunks: std::ops::Range<i32>| {
            for cx in chunks {
                live.chunk_generated([cx, 0]);
            }
            let mut n = 0;
            for t in 1..10 {
                n += live.tick(&input(t, vec![], vec![]), &Forested, &world, &|_, _, _| true).iter().filter(|c| matches!(c, Command::Spawn { .. })).count();
            }
            n
        };
        assert!(spawns(&mut FaunaLive::new(3), 0..20) > 0, "no animal in 20 forest chunks");
        // The foreign columns are blocked: no animal on them, and none in a chunk the world did not keep.
        assert_eq!(spawns(&mut FaunaLive::new(3), 20..40), 0);
        assert_eq!(spawns(&mut FaunaLive::new(3), 100..120), 0);
        // The level's biome is the habitat.
        let h = Habitats { w: &Forested, model: &world, cache: RefCell::new(HashMap::new()) };
        assert_eq!(h.biome(0, 65, 0), Some(HabitatBiome::OAK_HORNBEAM_FOREST));
    }

    #[test]
    fn a_spawn_egg_gives_a_grown_animal_that_stays() {
        let w = world();
        let mut live = FaunaLive::new(w.seed());
        live.set_options("forest_fauna = false");
        for (item, species) in [
            ("polishforests:roe_deer_spawn_egg", Species::RoeDeer),
            ("polishforests:wild_boar_spawn_egg", Species::WildBoar),
            ("polishforests:red_squirrel_spawn_egg", Species::RedSquirrel),
            ("polishforests:eurasian_jay_spawn_egg", Species::EurasianJay),
        ] {
            assert_eq!(body::egg_species(item), Some(species));
            live.egg(species, Vec3::new(8.5, 65.0, 8.5));
        }
        assert_eq!(body::egg_species("minecraft:cow_spawn_egg"), None);
        assert_eq!(body::egg_species("polishforests:roe_deer"), None);
        // The switch of the natural spawns does not stop an egg.
        let out = live.tick(&input(1, vec![], vec![]), &Flat, &*w, &|_, _, _| true);
        let spawned: Vec<_> = out
            .iter()
            .filter_map(|c| match c {
                Command::Spawn { kind, at, yaw, name, baby } => Some((*kind, *at, *yaw, Tag::parse(name).expect(name), *baby)),
                _ => None,
            })
            .collect();
        assert_eq!(spawned.len(), 4);
        for (kind, at, yaw, tag, baby) in &spawned {
            assert_eq!(*kind, body::base_kind(tag.species));
            assert_eq!(*at, Vec3::new(8.5, 65.0, 8.5));
            assert!((-180.0..180.0).contains(yaw), "{yaw}");
            assert!(tag.traits.generation && !baby);
            assert!(tag.traits.seniority < 10, "{:?}", tag.traits);
        }
        // Once: the next tick spawns nothing more.
        let out = live.tick(&input(2, vec![], vec![]), &Flat, &*w, &|_, _, _| true);
        assert!(!out.iter().any(|c| matches!(c, Command::Spawn { .. })));
    }

    #[test]
    fn traits_follow_the_roles() {
        let mut r = JavaRandom::new(5);
        for _ in 0..50 {
            let mother = traits_of(Species::RoeDeer, Role::Leader, true, false, None, &mut r);
            assert!(!mother.male && mother.seniority == 0);
            let kid = traits_of(Species::RoeDeer, Role::Young { mother: 0 }, false, false, None, &mut r);
            assert!(!kid.male);
            assert!(traits_of(Species::WildBoar, Role::Solitary, false, false, None, &mut r).male);
            let leader = traits_of(Species::WildBoar, Role::Leader, false, false, None, &mut r);
            assert!(!leader.male && (10..20).contains(&leader.seniority), "{leader:?}");
            assert!(traits_of(Species::WildBoar, Role::Member, false, false, None, &mut r).seniority < 10);
        }
    }

    #[test]
    fn a_flight_is_a_path_reaimed_every_second_until_the_player_is_far() {
        let w = world();
        let mut sim = Sim::new(6000, vec![deer(42, 0.5, 0.5)]);
        let run = flee::params(Species::RoeDeer).speed;
        let p = player(7, 3.5, 0.5, false);
        let mut legs = 0;
        let mut pushed = false;
        for _ in 0..80 {
            let out = sim.step(&Flat, &*w, vec![p]);
            legs += usize::from(walk_of(&out, 42, run).is_some());
            pushed |= out.iter().any(|c| matches!(c, Command::Push { .. }));
        }
        // The first leg and a new aim every 20 ticks of the body's age (or as soon as a leg is walked out).
        assert!(legs >= 4, "{legs} legs in 80 ticks");
        assert!(!pushed, "a ground animal is not pushed");
        assert!(sim.live.fleeing(42) && sim.live.mind_facts(42).walking);
        // It runs until the player is beyond its flight distance and 16 blocks more, then calms down.
        for _ in 0..600 {
            sim.step(&Flat, &*w, vec![p]);
        }
        let d = sim.at(42).distance_sqr(p.pos).sqrt();
        let flee = f64::from(flee::flee_distance(Species::RoeDeer.profile(), &p));
        assert!(d > flee + 16.0, "{d} blocks from the player, flight distance {flee}");
        assert!(!sim.live.fleeing(42));
    }

    #[test]
    fn a_mind_is_not_kept_for_another_animal_under_its_id() {
        let w = world();
        let mut live = FaunaLive::new(w.seed());
        let mut i = input(1, vec![], vec![deer(5, 0.5, 0.5)]);
        i.seed = w.seed();
        live.tick(&i, &Flat, &*w, &|_, _, _| true);
        // The game counts its ids anew in a world opened again: id 5 is a boar now. It keeps its name.
        for t in 2..40 {
            let mut i = input(t, vec![], vec![boar(5, 0.5, 0.5, true, 3)]);
            i.seed = w.seed();
            let out = live.tick(&i, &Flat, &*w, &|_, _, _| true);
            assert!(!out.iter().any(|c| matches!(c, Command::Rename { name, .. } if !name.starts_with("polishforests:wild_boar|m3|"))), "{out:?}");
        }
    }

    #[test]
    fn a_walk_that_finds_no_path_is_not_asked_again_at_once() {
        let w = world();
        let mut live = FaunaLive::new(w.seed());
        let run = flee::params(Species::RoeDeer).speed;
        let mut walks = Vec::new();
        // A penned deer beside a player: no walk ever becomes a path.
        for t in 1..=40 {
            let body = Body { age: t, ..deer(42, 0.5, 0.5) };
            let mut i = input(t, vec![player(7, 3.5, 0.5, false)], vec![body]);
            i.seed = w.seed();
            let out = live.tick(&i, &Flat, &*w, &|_, _, _| true);
            if walk_of(&out, 42, run).is_some() {
                walks.push(t);
            }
        }
        assert!(walks.len() >= 2, "{walks:?}");
        assert!(walks.windows(2).all(|p| p[1] - p[0] > NO_PATH_HOLD), "{walks:?}");
    }

    #[test]
    fn a_blow_makes_it_cry_and_panic_and_death_has_its_sound() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let hurt_sounds = |out: &[Command]| out.iter().filter(|c| matches!(c, Command::Sound { id: HURT_SOUND, .. })).count();
        let mut d = deer(42, 0.5, 0.5);
        d.age = 500;
        live.tick(&input(1, vec![], vec![d.clone()]), &Flat, &*w, &|_, _, _| true);
        // A blow from the east, of a kind animals panic at.
        d.age = 501;
        d.hurt = Some(Hurt { stamp: 501, from: Some(Vec3::new(4.5, 65.0, 0.5)), panics: true });
        let out = live.tick(&input(2, vec![], vec![d.clone()]), &Flat, &*w, &|_, _, _| true);
        assert_eq!(hurt_sounds(&out), 1, "{out:?}");
        let panic = flee::params(Species::RoeDeer).panic_speed;
        assert!(out.iter().any(|c| matches!(c, Command::Walk { id: 42, speed, reach: 0, .. } if *speed == panic)), "{out:?}");
        // The panic starts a flight: the bark, the flared rump.
        assert!(out.iter().any(|c| matches!(c, Command::Sound { id: roe_deer::BARK_SOUND, .. })), "{out:?}");
        assert!(live.fleeing(42));
        // The same blow is not cried about again; when the path is walked out, the panic takes the next place (to
        // within a block of it), for 100 to 120 ticks.
        d.age = 502;
        d.path_in_progress = true;
        let out = live.tick(&input(3, vec![], vec![d.clone()]), &Flat, &*w, &|_, _, _| true);
        assert_eq!(hurt_sounds(&out), 0, "{out:?}");
        assert!(!out.iter().any(|c| matches!(c, Command::Walk { .. })), "{out:?}");
        d.age = 503;
        d.path_in_progress = false;
        let out = live.tick(&input(4, vec![], vec![d.clone()]), &Flat, &*w, &|_, _, _| true);
        assert!(out.iter().any(|c| matches!(c, Command::Walk { id: 42, speed, reach: 1, .. } if *speed == panic)), "{out:?}");
        d.age = 501 + 121;
        let out = live.tick(&input(5, vec![], vec![d.clone()]), &Flat, &*w, &|_, _, _| true);
        assert!(!out.iter().any(|c| matches!(c, Command::Walk { speed, .. } if *speed == panic)), "{out:?}");

        // A blow that is no cause of panic (a fall): the cry alone.
        let mut e = deer(43, 40.5, 0.5);
        e.age = 10;
        live.tick(&input(6, vec![], vec![e.clone()]), &Flat, &*w, &|_, _, _| true);
        e.hurt = Some(Hurt { stamp: 11, from: None, panics: false });
        e.age = 11;
        let out = live.tick(&input(7, vec![], vec![e.clone()]), &Flat, &*w, &|_, _, _| true);
        assert_eq!(hurt_sounds(&out), 1, "{out:?}");
        assert!(!live.fleeing(43), "{out:?}");

        // The tick it dies: the death sound, and its mind is gone.
        e.alive = false;
        let out = live.tick(&input(8, vec![], vec![e.clone()]), &Flat, &*w, &|_, _, _| true);
        assert_eq!(out.iter().filter(|c| matches!(c, Command::Sound { id: DEATH_SOUND, .. })).count(), 1, "{out:?}");
        assert_eq!(live.mind_facts(43), MindFacts::default());
        // A body the game loads with an old blow does not cry.
        let mut f = deer(44, 80.5, 0.5);
        f.age = 30;
        f.hurt = Some(Hurt { stamp: 5, from: None, panics: false });
        let out = live.tick(&input(9, vec![], vec![f]), &Flat, &*w, &|_, _, _| true);
        assert_eq!(hurt_sounds(&out), 0, "{out:?}");
    }

    #[test]
    fn the_daily_routine_feeds_rests_and_walks() {
        let w = world();
        // Noon of the roe deer: a feeding bout among the rest.
        let mut sim = Sim::new(5000, vec![deer(42, 0.5, 0.5)]);
        let (mut eat, mut rest, mut walks, mut pushes) = (0, 0, 0, 0);
        let mut far: f64 = 0.0;
        for _ in 0..1900 {
            let out = sim.step(&Flat, &*w, vec![]);
            // A walk of the routine: one place, at a walk, to within a block.
            walks += out.iter().filter(|c| matches!(c, Command::Walk { id: 42, to, speed, reach: 1 } if to.len() == 1 && *speed == 1.0)).count();
            pushes += out.iter().filter(|c| matches!(c, Command::Push { .. })).count();
            match action_of(&sim.bodies[0]) {
                Action::EAT => eat += 1,
                Action::REST => rest += 1,
                _ => {}
            }
            far = far.max(sim.at(42).horizontal(Vec3::new(0.5, 65.0, 0.5)));
        }
        assert!(eat > 100 && rest > 100, "ticks eating {eat}, resting {rest}");
        assert!(walks >= 1, "no walk of the routine");
        assert_eq!(pushes, 0);
        assert!(!sim.live.fleeing(42));
        // It stays within its home range.
        assert!(far <= f64::from(Species::RoeDeer.profile().home_range), "{far} blocks from home");
    }

    #[test]
    fn a_rest_is_in_a_thicket() {
        // Shrubs (leaves from the ground up) in every second column of a clump to the north-east.
        let land = Land { shrubs: |x, z| (6..=12).contains(&x) && (6..=12).contains(&z) && (x + z) % 2 == 0, ..Land::of(HabitatBiome::OAK_HORNBEAM_FOREST) };
        let model = level_model();
        // Late morning: the roe deer rests.
        let (mut rested, mut hidden) = (0, 0);
        for id in 1..=6 {
            let mut sim = Sim::new(3000, vec![deer(id, 0.5, 0.5)]);
            for _ in 0..600 {
                sim.step(&land, &model, vec![]);
                if action_of(&sim.bodies[0]) == Action::REST {
                    break;
                }
            }
            if action_of(&sim.bodies[0]) != Action::REST {
                continue;
            }
            rested += 1;
            let at = sim.at(id).block();
            if world::thicket_score(&land, at) >= world::THICKET_MIN_SCORE {
                // It lies where the shrubs are, between them, not on them.
                hidden += 1;
                assert!(!(land.shrubs)(at[0], at[2]), "deer {id} rests in a shrub at {at:?}");
            }
            // Else none of its 16 looks around found the thicket: it lies down where it stands.
        }
        assert!(rested >= 3 && hidden >= 2, "{rested} of 6 deer rest, {hidden} in the thicket");
    }

    #[test]
    fn an_animal_in_water_walks_to_the_shore() {
        // Water east of x = 0.
        let land = Land { water: |x, _| x >= 0, ..Land::of(HabitatBiome::OAK_HORNBEAM_FOREST) };
        let model = level_model();
        let mut live = FaunaLive::new(1);
        let mut d = deer(42, 3.5, 0.5);
        d.in_water = true;
        d.on_ground = false;
        let speed = flee::params(Species::RoeDeer).leave_water_speed;
        let out = live.tick(&input(1, vec![], vec![d.clone()]), &land, &model, &|_, _, _| true);
        let to = out.iter().find_map(|c| match c {
            Command::Walk { id: 42, to, speed: s, reach: 0 } if *s == speed => Some(to[0]),
            _ => None,
        });
        assert_eq!(to, Some(Vec3::bottom_center(-1, 65, 0)), "{out:?}");
        // The search rests 40 ticks.
        let again = |out: &[Command]| out.iter().any(|c| matches!(c, Command::Walk { speed: s, reach: 0, .. } if *s == speed));
        for t in 2..=41 {
            d.age += 1;
            let out = live.tick(&input(t, vec![], vec![d.clone()]), &land, &model, &|_, _, _| true);
            assert!(!again(&out), "tick {t}: {out:?}");
        }
        let out = live.tick(&input(42, vec![], vec![d.clone()]), &land, &model, &|_, _, _| true);
        assert!(again(&out), "{out:?}");
    }

    #[test]
    fn boars_form_a_sounder_that_follows_its_oldest_sow() {
        let w = world();
        // Three sows close together, the oldest in the middle, and a male beside them.
        let mut sim = Sim::new(clock_at(SubSeason::MID_SUMMER, 12000), vec![boar(1, 0.5, 0.5, false, 3), boar(2, 3.5, 0.5, false, 14), boar(3, 0.5, 3.5, false, 5), boar(4, 3.5, 3.5, true, 0)]);
        sim.gather(&Flat, &*w, 220);
        assert_eq!([sim.herd(1), sim.herd(2), sim.herd(3)], [2, 2, 2], "the sows follow the oldest one");
        assert_eq!(sim.herd(4), 4, "a grown male lives alone");
        // The census counts the sounder as one group.
        let snapshot = |sim: &Sim, id: u32| {
            let b = sim.bodies.iter().find(|b| b.id == id).unwrap();
            super::super::report::animal_snapshot(id, &b.name, b.pos, b.velocity, true, false, sim.live.mind_facts(id), SubSeason::MID_SUMMER).unwrap().animal.unwrap()
        };
        assert_eq!(snapshot(&sim, 1).herd_id, snapshot(&sim, 2).herd_id);
        assert_ne!(snapshot(&sim, 4).herd_id, snapshot(&sim, 2).herd_id);

        // The leader is 30 blocks away now: the members walk back to her (to within 6 blocks), looking at her; the
        // male does not care.
        let leader = sim.at(2);
        sim.body(2).pos = leader.add(Vec3::new(30.0, 0.0, 0.0));
        sim.paths.remove(&2);
        let mut followed = [false; 5];
        let mut looked = false;
        for _ in 0..3 {
            for c in sim.step(&Flat, &*w, vec![]) {
                match c {
                    Command::Walk { id, speed, reach: 6, .. } if speed == herd::LEADER_SPEED => followed[id as usize] = true,
                    Command::Look { id: 1 | 3, .. } => looked = true,
                    _ => {}
                }
            }
        }
        assert_eq!(followed, [false, true, false, true, false]);
        assert!(looked);
        for _ in 0..400 {
            sim.step(&Flat, &*w, vec![]);
        }
        for id in [1, 3] {
            let d = sim.at(id).distance_sqr(sim.at(2)).sqrt();
            assert!(d <= f64::from(routine::LEADER_REACH), "sow {id} is {d} blocks from the leader");
        }
    }

    #[test]
    fn a_sounder_flees_in_single_file_behind_its_leader() {
        let w = world();
        let mut sim = Sim::new(clock_at(SubSeason::MID_SUMMER, 12000), vec![boar(1, 0.5, 0.5, false, 14), boar(2, -3.5, 0.5, false, 5), boar(3, -3.5, 3.5, false, 3)]);
        sim.gather(&Flat, &*w, 220);
        assert_eq!([sim.herd(1), sim.herd(2), sim.herd(3)], [1, 1, 1]);
        // A sneaking player comes within 12 blocks of the leader only.
        let leader = sim.at(1);
        let mut p = player(7, leader.x + 10.0, leader.z, false);
        p.sneaking = true;
        let run = flee::params(Species::WildBoar).speed;
        let out = sim.step(&Flat, &*w, vec![p]);
        // The leader flees and snorts.
        assert!(out.iter().any(|c| matches!(c, Command::Walk { id: 1, speed, reach: 0, .. } if *speed == run)), "{out:?}");
        assert!(out.iter().any(|c| matches!(c, Command::Sound { id: wild_boar::SNORT_SOUND, .. })), "{out:?}");
        // The members run behind: the higher rank behind the leader, the lower behind that one, each to within two
        // blocks of the animal ahead; neither takes a flight of its own.
        let mut ahead = [None; 4];
        let mut own = false;
        for _ in 0..30 {
            for c in sim.step(&Flat, &*w, vec![p]) {
                match c {
                    Command::Walk { id: id @ (2 | 3), to, speed, reach: 2 } if speed == herd::FILE_SPEED => {
                        let nearest = [1u32, 2, 3].into_iter().filter(|&o| o != id).min_by(|&a, &b| to[0].distance_sqr(sim.at(a)).total_cmp(&to[0].distance_sqr(sim.at(b))));
                        ahead[id as usize].get_or_insert(nearest.unwrap());
                    }
                    Command::Walk { id: 2 | 3, reach: 0, .. } => own = true,
                    _ => {}
                }
            }
        }
        assert_eq!((ahead[2], ahead[3]), (Some(1), Some(2)), "the file");
        assert!(!own, "a member fled on its own");
        assert!(sim.live.fleeing(2) && sim.live.fleeing(3), "the file counts as fleeing");
    }

    #[test]
    fn roe_deer_form_groups_too() {
        let w = world();
        // Summer: two deer within 8 blocks join, a third 30 blocks away stays alone.
        let mut sim = Sim::new(clock_at(SubSeason::MID_SUMMER, 6000), vec![deer(1, 0.5, 0.5), deer(2, 4.5, 0.5), deer(3, 30.5, 0.5)]);
        // A kid beside the second one takes a mother.
        sim.bodies.push(animal(Species::RoeDeer, Traits::default(), true, 4, 5.5, 1.5));
        sim.gather(&Flat, &*w, 120);
        assert_eq!(sim.herd(1), sim.herd(2), "the two near deer are one group");
        assert_eq!(sim.herd(3), 3);
        assert_eq!(sim.herd(4), sim.herd(2), "the kid is in the group of its mother");
    }

    #[test]
    fn a_boar_wallows_in_the_wet_forest() {
        // An alder carr with ditches: water in every third column, so all the dry ground lies next to water.
        let land = Land { water: |x, _| x.rem_euclid(3) == 0, ..Land::of(HabitatBiome::ALDER_CARR) };
        let model = level_model();
        // Grown males (each on its own), in the morning: the day's rest begins. Twenty of them: a wallow turns to mud one
        // time in four.
        let boars: Vec<Body> = (1..=20).map(|i| boar(i, f64::from(i) * 60.0 + 1.5, 3.5, true, 0)).collect();
        let mut sim = Sim::new(2000, boars);
        let mut wallowed = [false; 21];
        for _ in 0..6000 {
            sim.step(&land, &model, vec![]);
            for b in &sim.bodies {
                if action_of(b) == Action::WALLOW {
                    wallowed[b.id as usize] = true;
                }
            }
        }
        assert!(wallowed.iter().filter(|&&w| w).count() >= 2, "{wallowed:?}");
        // Some of the wallows turned to mud: ground blocks beside the water (a boar that lies down a step short of the
        // water, or one whose walk to a wallow was cut short and that rests elsewhere later, wallows without mud).
        let mud: Vec<[i32; 3]> = sim.blocks.iter().filter(|(_, b)| *b == "minecraft:mud").map(|(at, _)| *at).collect();
        assert!(!mud.is_empty(), "no mud; blocks set: {:?}", sim.blocks);
        for at in mud {
            assert_eq!(at[1], 64);
            assert!(wild_boar::water_next(&land, at).is_some(), "{at:?}");
        }
    }

    #[test]
    fn a_sow_with_young_warns_before_she_flees() {
        let w = world();
        // Spring: a sow and her piglet.
        let piglet = animal(Species::WildBoar, Traits::default(), true, 2, 1.5, 1.5);
        let mut sim = Sim::new(clock_at(SubSeason::MID_SPRING, 12000), vec![boar(1, 0.5, 0.5, false, 12), piglet]);
        sim.gather(&Flat, &*w, 220);
        assert_eq!(sim.herd(2), 1, "the piglet follows its mother");
        // A walking player at 15 blocks: she lets him come (her flight distance is 10 blocks now, not 21).
        let sow = sim.at(1);
        let mut p = player(7, sow.x + 15.0, sow.z, false);
        for _ in 0..5 {
            sim.step(&Flat, &*w, vec![p]);
        }
        assert!(!sim.live.fleeing(1) && !sim.live.fleeing(2));
        // At 8 blocks she charges: a snort, a run towards him.
        let sow = sim.at(1);
        p.pos = Vec3::new(sow.x + 8.0, 65.0, sow.z);
        let out = sim.step(&Flat, &*w, vec![p]);
        let aim = out.iter().find_map(|c| match c {
            Command::Walk { id: 1, to, speed, reach: 0 } if *speed == wild_boar::CHARGE_SPEED => Some(to[0]),
            _ => None,
        });
        let aim = aim.unwrap_or_else(|| panic!("no charge: {out:?}"));
        assert!(aim.distance_sqr(p.pos) < sow.distance_sqr(p.pos) && aim.distance_sqr(p.pos) > 4.0, "aim {aim:?}");
        assert!(out.iter().any(|c| matches!(c, Command::Sound { id: wild_boar::SNORT_SOUND, .. })), "{out:?}");
        // She stops short of him and stands alert, looking at him; nobody flees meanwhile.
        let (mut stood, mut looked, mut fled) = (false, false, false);
        for _ in 0..45 {
            let out = sim.step(&Flat, &*w, vec![p]);
            stood |= out.contains(&Command::Stop { id: 1 }) && action_of(&sim.bodies[0]) == Action::ALERT;
            looked |= out.iter().any(|c| matches!(c, Command::Look { id: 1, .. }));
            fled |= sim.live.fleeing(1) || sim.live.fleeing(2);
            if stood && looked {
                break;
            }
        }
        assert!(stood && looked && !fled, "stood {stood}, looked {looked}, fled {fled}");
        let d = sim.at(1).distance_sqr(p.pos).sqrt();
        assert!((2.0..=6.0).contains(&d), "she stands {d} blocks from the player");
        // Then she flees as usual, the piglet behind her.
        let run = flee::params(Species::WildBoar).speed;
        let (mut sow_fled, mut piglet_followed) = (false, false);
        for _ in 0..60 {
            let out = sim.step(&Flat, &*w, vec![p]);
            sow_fled |= out.iter().any(|c| matches!(c, Command::Walk { id: 1, speed, reach: 0, to } if *speed == run && to[0].x < sim.at(1).x + 1.0));
            piglet_followed |= out.iter().any(|c| matches!(c, Command::Walk { id: 2, speed, reach: 2, .. } if *speed == herd::FILE_SPEED));
        }
        assert!(sow_fled && piglet_followed, "sow fled {sow_fled}, piglet followed {piglet_followed}");
        assert!(sim.live.fleeing(1) && sim.live.fleeing(2));
    }

    #[test]
    fn a_young_one_out_of_its_season_grows_up() {
        let w = world();
        let fawn = |id, locked| Body { age_locked: locked, ..animal(Species::RoeDeer, Traits::default(), true, id, f64::from(id) * 50.0, 0.5) };
        let grown = |sim: &Sim, id: u32| !sim.bodies.iter().find(|b| b.id == id).unwrap().baby;
        // Mid winter: no young roe deer; one whose age is locked stays young.
        let mut sim = Sim::new(clock_at(SubSeason::MID_WINTER, 6000), vec![fawn(1, false), fawn(2, true)]);
        let mut orders = 0;
        for _ in 0..100 {
            orders += sim.step(&Flat, &*w, vec![]).iter().filter(|c| matches!(c, Command::SetAge { age: 0, .. })).count();
        }
        assert_eq!(orders, 1);
        assert!(grown(&sim, 1) && !grown(&sim, 2));
        // Mid summer: the fawns stay fawns.
        let mut sim = Sim::new(clock_at(SubSeason::MID_SUMMER, 6000), vec![fawn(1, false)]);
        for _ in 0..200 {
            sim.step(&Flat, &*w, vec![]);
        }
        assert!(!grown(&sim, 1));
    }

    #[test]
    fn a_ground_animal_outside_the_ticking_range_waits() {
        let w = world();
        let mut live = FaunaLive::new(1);
        // The range ends at x = 100: the deer, the squirrel and the jay beyond it do not move in the game, so their
        // minds do nothing; those within the range live.
        let ticking = |x: i32, _: i32, _: i32| x < 100;
        let bodies = vec![deer(1, 0.5, 0.5), deer(2, 200.5, 0.5), squirrel(3, 200.5, 4.5), jay(4, 200.5, 2.5), jay(5, 0.5, 4.5), squirrel(6, 0.5, 8.5)];
        let mut seen = [false; 7];
        for t in 1..=300 {
            for c in live.tick(&input(t, vec![player(7, 203.5, 0.5, true)], bodies.clone()), &Flat, &*w, &ticking) {
                match c {
                    Command::Walk { id, .. }
                    | Command::Stop { id }
                    | Command::Rename { id, .. }
                    | Command::Push { id, .. }
                    | Command::SetAge { id, .. }
                    | Command::Fly { id, .. }
                    | Command::Place { id, .. } => seen[id as usize] = true,
                    Command::Sound { at, .. } => assert!(at.x < 100.0, "{at:?}"),
                    _ => {}
                }
            }
        }
        assert_eq!(seen, [false, true, false, false, false, true, true]);
        assert!(!live.fleeing(2) && !live.fleeing(3) && !live.fleeing(4));
    }

    #[test]
    fn an_animal_without_ai_is_left_alone() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let mut d = deer(42, 0.5, 0.5);
        d.no_ai = true;
        d.hurt = Some(Hurt { stamp: 0, from: None, panics: true });
        let mut j = jay(43, 0.5, 2.5);
        j.no_ai = true;
        // A squirrel without AI in the air beside nothing: it neither catches a trunk nor flees.
        let mut s = squirrel(44, 0.5, 4.5);
        s.no_ai = true;
        s.on_ground = false;
        s.fall_distance = 3.0;
        for t in 1..=120 {
            d.age = t;
            d.hurt = Some(Hurt { stamp: t, from: None, panics: true });
            j.age = t;
            j.hurt = d.hurt;
            s.age = t;
            s.hurt = d.hurt;
            let out = live.tick(&input(t, vec![player(7, 3.5, 0.5, true)], vec![d.clone(), j.clone(), s.clone()]), &Flat, &*w, &|_, _, _| true);
            assert!(out.is_empty(), "tick {t}: {out:?}");
        }
    }
}
