//! The forest fauna of the mod (Java `pl.polishforests.entity`, steps FA1-FA6 and the 1.0 frogs), the pure part: who
//! may appear where and in what groups, the daily and seasonal rhythm, the decisions of the animals' minds, their
//! attributes and looks, the block changes of the wild boar, and the `/polishforests fauna` report. No game types: the
//! game side answers a few world queries ([`world::FaunaWorld`]), supplies snapshots of the players and the animals,
//! applies the returned actions (walk targets, block changes, sounds, alarms) and drives the moves that need
//! collision and pathfinding (the ground navigation; the squirrel's tree mode and the jay's flight are planned here
//! over the collision queries of [`world::FaunaWorld`], and the game moves the body as they say).
//!
//! Java's random draws are kept in order wherever they decide an outcome: every decision that draws takes a
//! [`random::FaunaRandom`] (the entity's own random, `level.getRandom()` or the generation random of
//! [`spawn::generation_random`], as in Java), and the world queries a draw depends on are asked between the draws, as
//! Java asks them.
//!
//! | module | Java |
//! |---|---|
//! | [`profile`] | `AnimalProfile`, the `PROFILE`s and `createAttributes` of the species, `ModEntities` |
//! | [`rhythm`] | the schedules, `RedSquirrel.schedule`, the coats, the winter groups, the young, the seasons of the warning and of the caching |
//! | [`world`] | the block reads of `Thicket`, `LeaveWater`, `FaunaSpawner.check`, `TreeSpace`, `JaySpace` |
//! | [`habitat`] | `FaunaHabitat` |
//! | [`spawn`] | `FaunaSpawner`, `FaunaRules`, the despawn of `PolishAnimal` |
//! | [`frog`] | `FrogSpawner`, `FrogSoundMixin`, the `common_frog` variant |
//! | [`alarm`] | `ForestAlarm`, `PolishAnimal.hearAlarm` and the flight timers |
//! | [`flee`] | `FleeFromPlayers`, `PolishAnimal.fleeDistance`/`nearestThreat`, the `watchful` checks |
//! | [`routine`] | `DailyRoutine`, `PolishAnimal.settle`/`restTarget`, `walkTargetOk` |
//! | [`herd`] | the groups of `PolishAnimal` (`updateHerd`, `adoptMother`, `formFile`), `FollowHerd` |
//! | [`roe_deer`] | `RoeDeer` (look, antlers, bark) |
//! | [`wild_boar`] | `WildBoar`, `BoarRooting`, `WarnCharge` |
//! | [`squirrel`] | `RedSquirrel`, `SquirrelMind`, `TreeGeometry`, `TreeSpace` |
//! | [`jay`] | `EurasianJay`, `JayMind`, `JayGeometry`, `JaySpace` |
//! | [`jay_flight`] | `JayFlight` (the planning of a route, the steering, the landing) |
//! | [`tree_motion`] | `TreeMotion` (the squirrel's tree mode: the legs on the bark and between the trunks) |
//! | [`report`] | `command/FaunaCommand` |
//! | [`geo`] | GeckoLib's model, animation and renderer (`PolishAnimalRenderer`), for Horizon's draw helpers (R7-2) |
//! | [`body`] | the vanilla mob that carries each species in Horizon and the name that tags it (R7-2) |
//! | [`live`] | the game side of the spawners, the despawn and the minds in a running Horizon world (R7-2) |
//! | [`carried`] | what the game side works out for a body where Horizon's mod API tells less than the mind reads (R9) |
//!
//! # What the game side does (Java entry point → Rust function)
//!
//! **Entity registration.**
//! - `ModEntities.registerContent` (types, sizes, categories, tracking, no loot, spawn eggs) → [`profile::EntitySpec`]
//!   ([`profile::Species::entity`]); `ModEntities.savedFields` → [`profile::EntitySpec::saved_fields`].
//! - `FabricDefaultAttributeRegistry.register(…, X.createAttributes())` → [`profile::Species::attributes`].
//! - `ModEntities.fauna()` (the spawn order) → [`profile::Species::ALL`].
//! - `PolishAnimal.finalizeSpawn` and the species' overrides → [`roe_deer::finalize_spawn`],
//!   [`wild_boar::finalize_spawn`], [`squirrel::finalize_spawn`]; the roles of a spawned group
//!   ([`spawn::Role`]) → [`wild_boar::apply_role`], [`roe_deer::apply_role`].
//!
//! **Models and animations** (GeckoLib; not ported, the game side renders):
//! - `PolishAnimalRenderer.addRenderData` (texture variant, hidden bones) → [`roe_deer::variant`],
//!   [`roe_deer::hidden_bones`], [`wild_boar::variant`], [`wild_boar::hidden_bones`], [`squirrel::variant`],
//!   [`squirrel::hidden_bones`], [`jay::VARIANT`], [`jay::hidden_bones`]; every texture: `X::variants()` →
//!   `variants()` of each species module.
//! - `RedSquirrelRenderer`/`EurasianJayRenderer.withScale` → [`squirrel::MODEL_SCALE`], [`jay::MODEL_SCALE`].
//! - `X.animate` (the animation of the action and the movement) → [`roe_deer::animation`], [`wild_boar::animation`],
//!   [`squirrel::animation`], [`jay::animation`] (names of `tools/fauna/animations.py`).
//!
//! **AI goals and pathfinding** (SmartBrainLib behaviours; the moves stay in the game):
//! - `FleeFromPlayers.checkExtraStartConditions`/`shouldKeepRunning`/`tick` → [`flee::flee_start`],
//!   [`flee::flee_keep_running`], [`flee::reaim`]; the leg target (`LandRandomPos.getPosAway`, a path) stays in the game.
//! - `Panic.whenStarting(markFleeing(100))`, `HurtBySensor` → [`alarm::AnimalAlarm::mark_fleeing`].
//! - `Idle.startCondition(watchful)` → [`flee::watchful`].
//! - `DailyRoutine.start`/`tick`/`shouldKeepRunning`/`stop` → [`routine::DailyRoutine`]; `PolishAnimal.settle` →
//!   [`routine::settle`].
//! - `FollowHerd` → [`herd::follow_target`], [`herd::follow_params`], [`herd::wants_to_follow`].
//! - `PolishAnimal.updateHerd` (every 100 ticks) → [`herd::update_herd`]; `formFile` → [`herd::form_file`].
//! - `LeaveWater.start` → [`world::leave_water_target`].
//! - `WarnCharge` → [`wild_boar::WarnCharge`].
//! - `SquirrelMind.tick`/`hurt` → [`squirrel::SquirrelMind`] over [`squirrel::SquirrelBody`] (the moves of
//!   `TreeMotion`: climb, leap, attach, descend, jump down, drop, grab, hop onto a log; the ground walk target);
//!   `TreeMotion.tick`/`tryCatch`/`rescue` and its plans → [`tree_motion::TreeMotion`] (the game puts the body where
//!   each tick says, [`tree_motion::TreeStep`]).
//! - `JayMind.tick`/`landed`/`hurt`/`screech` → [`jay::JayMind`] over [`jay::JayBody`]; `JayFlight.flyTo`/`tick`/`stop`
//!   → [`jay_flight::JayFlight`] (the game moves the body by the velocity of each tick).
//! - `ForestGroundNavigation` (no node on leaves), `PolishAnimal.stepOffLeaves`/`jumpFromGround`,
//!   `JayFlight.move` stay in the game ([`world::Block::leaves`] is the test they use).
//!
//! **Sounds.**
//! - `RoeDeer.onFlightStart` (bark, `polishforests:entity.roe_deer.bark`) → [`roe_deer::BarkState::on_flight_start`].
//! - `WildBoar.snort`/`onFlightStart` (`entity.wild_boar.snort`) → [`wild_boar::SnortState`];
//!   `WildBoar.getAmbientSound` (`entity.wild_boar.grunt`, every 300 ticks) → [`wild_boar::GRUNT_INTERVAL`].
//! - `JayMind.screech` (`ambient.forest.jay`) → [`jay::JayMind::screech`]; `EurasianJay.getAmbientSound` →
//!   [`jay::CALL_INTERVAL`]; `ForestAmbience` → [`jay::answer_ambience`].
//! - `FrogSoundMixin.getAmbientSound` → [`frog::croak_sound`].
//!
//! **Spawn hooks.**
//! - `FaunaSpawner.tick` (`END_LEVEL_TICK`) → [`spawn::spawner_due`], [`spawn::spawner_round`].
//! - `FaunaSpawner.spawnAtGeneration` (`PolandChunkGenerator.spawnOriginalMobs`) → [`spawn::spawn_at_generation`].
//! - `FrogSpawner.tick` → [`frog::tick_due`], [`frog::frogs_to_remove`], [`frog::spawn_round`];
//!   `PersistentEntitySectionManagerMixin` → [`frog::drops_on_unload`]; the frog variant (`frog_variant` data, biome
//!   tag `spawns_common_frog`) → [`frog::variant_for`].
//! - `PolishAnimal.requiresCustomPersistence`/`removeWhenFarAway`/`checkDespawn` → [`spawn::remove_when_far_away`].
//! - `ForestAlarm.tick` (running players) → [`alarm::player_alarm_due`], [`alarm::running_player_alarm`];
//!   `ForestAlarm.raise` → [`alarm::hearers`] and [`alarm::AnimalAlarm::hear`].
//!
//! **Game rules.** `FaunaRules.register` → [`spawn::FOREST_FAUNA`], [`spawn::BOAR_ROOTING`]; `FaunaRules.spawning`
//! → [`spawn::spawning`]; `FaunaRules.rooting` → [`spawn::rooting`].
//!
//! **Block changes** (only from a living boar, never at generation):
//! - `WildBoar.onServerTick` (the rooting timer) → [`wild_boar::RootingTimer::tick`]; `BoarRooting.dig` →
//!   [`wild_boar::dig`] (grass → coarse or rooted dirt, the plant above removed without drops).
//! - `WildBoar.settle` with a wallow → [`wild_boar::wallow`] (grass or dirt next to water → mud).
//!
//! **Command.** `FaunaCommand.node`/`run`/`census` → [`report::usage`], [`report::parse_radius`],
//! [`report::census`], [`report::report`].

pub mod alarm;
pub mod body;
pub mod carried;
pub mod flee;
pub mod frog;
pub mod geo;
pub mod habitat;
pub mod herd;
pub mod jay;
pub mod jay_flight;
pub mod live;
pub mod packs;
pub mod profile;
pub mod random;
pub mod report;
pub mod rhythm;
pub mod roe_deer;
pub mod routine;
pub mod spawn;
pub mod squirrel;
pub mod tree_motion;
pub mod wild_boar;
pub mod world;

pub use profile::{Activity, AnimalProfile, Period, Range, Species};
pub use random::FaunaRandom;
pub use world::{Aabb, Block, FaunaWorld};

/// The twelve sub-seasons (Java `pl.polishforests.season.SubSeason`, the order of Serene Seasons; March first). The
/// season source is the game's (Serene Seasons or the built-in calendar): the game side passes the current one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
pub enum SubSeason {
    EARLY_SPRING,
    MID_SPRING,
    LATE_SPRING,
    EARLY_SUMMER,
    MID_SUMMER,
    LATE_SUMMER,
    EARLY_AUTUMN,
    MID_AUTUMN,
    LATE_AUTUMN,
    EARLY_WINTER,
    MID_WINTER,
    LATE_WINTER,
}

impl SubSeason {
    pub const ALL: [SubSeason; 12] = [
        SubSeason::EARLY_SPRING,
        SubSeason::MID_SPRING,
        SubSeason::LATE_SPRING,
        SubSeason::EARLY_SUMMER,
        SubSeason::MID_SUMMER,
        SubSeason::LATE_SUMMER,
        SubSeason::EARLY_AUTUMN,
        SubSeason::MID_AUTUMN,
        SubSeason::LATE_AUTUMN,
        SubSeason::EARLY_WINTER,
        SubSeason::MID_WINTER,
        SubSeason::LATE_WINTER,
    ];

    pub fn ordinal(self) -> usize {
        self as usize
    }

    /// `SubSeason.byOrdinal` (wraps around).
    pub fn by_ordinal(i: i32) -> SubSeason {
        SubSeason::ALL[i.rem_euclid(12) as usize]
    }

    /// The month of the Polish calendar (1 = January): March for `EARLY_SPRING`.
    pub fn month(self) -> u32 {
        (self as u32 + 2) % 12 + 1
    }
}

/// What a standing animal does (Java `PolishAnimal.Action`, synchronized to the client for the animation and read by
/// the fauna report). New actions only at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
pub enum Action {
    NONE,
    EAT,
    REST,
    ALERT,
    ROOT,
    WALLOW,
}

/// The state the fauna report shows (Java `PolishAnimal.State`; the report lists the states in this order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
pub enum State {
    FLEEING,
    MOVING,
    GRAZING,
    RESTING,
    ALERT,
    IDLE,
    ROOTING,
    WALLOWING,
    CLIMBING,
    IN_TREE,
    FLYING,
    PERCHED,
    CACHING,
}

impl State {
    pub const ALL: [State; 13] = [
        State::FLEEING,
        State::MOVING,
        State::GRAZING,
        State::RESTING,
        State::ALERT,
        State::IDLE,
        State::ROOTING,
        State::WALLOWING,
        State::CLIMBING,
        State::IN_TREE,
        State::FLYING,
        State::PERCHED,
        State::CACHING,
    ];

    /// `State.id()`: the lower-case name (`polishforests.fauna.state.<id>`).
    pub fn id(self) -> &'static str {
        match self {
            State::FLEEING => "fleeing",
            State::MOVING => "moving",
            State::GRAZING => "grazing",
            State::RESTING => "resting",
            State::ALERT => "alert",
            State::IDLE => "idle",
            State::ROOTING => "rooting",
            State::WALLOWING => "wallowing",
            State::CLIMBING => "climbing",
            State::IN_TREE => "in_tree",
            State::FLYING => "flying",
            State::PERCHED => "perched",
            State::CACHING => "caching",
        }
    }

    /// `PolishAnimal.state()`: moving (fleeing while its flight runs) when it moves (horizontal speed² above 1e-4 or
    /// a path in progress), else the state of its action.
    pub fn of(moving: bool, fleeing: bool, action: Action) -> State {
        if moving {
            return if fleeing { State::FLEEING } else { State::MOVING };
        }
        match action {
            Action::EAT => State::GRAZING,
            Action::REST => State::RESTING,
            Action::ALERT => State::ALERT,
            Action::NONE => State::IDLE,
            Action::ROOT => State::ROOTING,
            Action::WALLOW => State::WALLOWING,
        }
    }
}

/// An entity's UUID as Java compares it (`UUID.compareTo`: the most significant half first, both as signed longs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AnimalId(pub i64, pub i64);

/// A point or a vector (Java `Vec3`; blocks).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

    pub const fn new(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }

    /// `Vec3.atBottomCenterOf`.
    pub fn bottom_center(x: i32, y: i32, z: i32) -> Vec3 {
        Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5)
    }

    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, f: f64) -> Vec3 {
        Vec3::new(self.x * f, self.y * f, self.z * f)
    }

    pub fn length_sqr(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    pub fn length(self) -> f64 {
        self.length_sqr().sqrt()
    }

    /// `Vec3.normalize` (zero for a vector shorter than 1e-5).
    pub fn normalize(self) -> Vec3 {
        let l = self.length();
        if l < 1.0e-5 { Vec3::ZERO } else { Vec3::new(self.x / l, self.y / l, self.z / l) }
    }

    pub fn lerp(self, o: Vec3, t: f64) -> Vec3 {
        Vec3::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t, self.z + (o.z - self.z) * t)
    }

    /// `Vec3.distanceTo` (double).
    pub fn distance_to(self, o: Vec3) -> f64 {
        self.sub(o).length()
    }

    pub fn distance_sqr(self, o: Vec3) -> f64 {
        self.sub(o).length_sqr()
    }

    /// The horizontal distance of two points (`TreeGeometry.horizontal`).
    pub fn horizontal(self, o: Vec3) -> f64 {
        let dx = o.x - self.x;
        let dz = o.z - self.z;
        (dx * dx + dz * dz).sqrt()
    }

    pub fn horizontal_length(self) -> f64 {
        (self.x * self.x + self.z * self.z).sqrt()
    }

    /// `Entity.distanceTo(Entity)`: Java computes it in floats (`(float) (x - o.x)` …, `Mth.sqrt`).
    pub fn entity_distance(self, o: Vec3) -> f32 {
        let dx = (self.x - o.x) as f32;
        let dy = (self.y - o.y) as f32;
        let dz = (self.z - o.z) as f32;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    /// The block containing the point (`BlockPos.containing`).
    pub fn block(self) -> [i32; 3] {
        [self.x.floor() as i32, self.y.floor() as i32, self.z.floor() as i32]
    }
}
