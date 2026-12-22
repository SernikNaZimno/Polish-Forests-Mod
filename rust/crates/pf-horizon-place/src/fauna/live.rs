//! The fauna of a "Poland" or "Default + Polish Forests" overworld in a running Horizon world (stage R7-2, R8b-2;
//! docs/rust-horizon/02-adapter.md sections 26 and 28): the game side gives a snapshot of the tick (the players, the
//! mod's animals with their bodies, the world queries of [`FaunaWorld`]) and applies the returned [`Command`]s (spawn a
//! body, rename it, push it, remove it, play a sound, set a block). Nothing here holds a game type: the native bundle
//! keeps one [`FaunaLive`] for the world.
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
//! - `DailyRoutine` reduced to its bouts: the action of the bout drawn from the species' schedule at the time of day
//!   (feeding, resting, moving; the boar roots in its rooting habitats); the vanilla body walks on its own;
//! - `playerNear`/`watchful`: a player near makes a deer or a boar stand alert;
//! - `FleeFromPlayers`, `ForestAlarm`: a player within the flight distance, or an alarm heard at the flight intensity,
//!   starts a flight: the body is pushed away from the threat each tick (Horizon has no path target for a mod), and
//!   the start barks (roe deer), snorts (boar) or screeches (jay) and raises the alarm others hear; running players
//!   raise theirs every 10 ticks;
//! - the voices: the boar's grunt and the jay's call (vanilla's ambient sound timer with the species' interval);
//! - `BoarRooting.dig`: a grown boar rooting digs its patch (coarse and rooted dirt) when the rules allow;
//! - `ForestAmbience.jayNear` and `JayMind.answerAmbience` (FA6): the forest ambience asks whether a jay lives near a
//!   player ([`FaunaLive::jay_near`]) and hands its screech to the nearest jay ([`FaunaLive::answer_ambience`]), which
//!   screeches with its alarm at the next tick; the ambience's own screech raises its alarm here ([`FaunaLive::hear`]).
//!
//! The habitats come from a [`HabitatModel`]: the plan of a "Poland" world, the kept chunk habitats and the level's
//! biomes of a "Default + Polish Forests" world.
//!
//! Left to the vanilla body or not done (see section 26): pathfinding of the flight and of the routine (thickets,
//! rest places, home range), herds and file formation, the squirrel's tree mode, the jay's flight routes and acorn
//! caching, the wallows, the warning charge of the sow, the frog spawner.

use super::alarm::{self, AnimalAlarm, ForestAlarm, Listener};
use super::body::{self, Tag, Traits};
use super::flee::{self, Player};
use super::habitat::HabitatModel;
use super::profile::{Activity, Period, Species};
use super::random::{FaunaRandom, JavaRandom};
use super::spawn::{self, Role, SpawnedGroup, SpawnerEnv};
use super::world::{Aabb, Block, BlockKind, FaunaWorld};
use super::{jay, rhythm, roe_deer, squirrel, wild_boar, Action, SubSeason, Vec3};
use super::super::season::calendar::SeasonState;
use pf_core::habitat::HabitatBiome;
use std::cell::RefCell;
use std::collections::HashMap;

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
}

/// What the game side does for the fauna.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// Spawn the vanilla mob `kind` with the name, turned to `yaw`, a young one when `baby`; silent.
    Spawn { kind: &'static str, at: Vec3, yaw: f32, name: String, baby: bool },
    /// Give the mob a new name (its look changed).
    Rename { id: u32, name: String },
    /// Add to the mob's velocity (blocks per tick).
    Push { id: u32, velocity: Vec3 },
    /// Take the mob away without a death (a wanderer that despawns).
    Remove { id: u32 },
    /// Play a sound of the mod's (category neutral) at a point for the players near.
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

/// The mind of one animal between ticks (Java: the fields of `PolishAnimal` that are not saved).
#[derive(Clone, Debug)]
struct Mind {
    tag: Tag,
    random: JavaRandom,
    alarm: AnimalAlarm,
    flight: Option<Flight>,
    bout: Activity,
    bout_until: i64,
    bark: roe_deer::BarkState,
    snort: wild_boar::SnortState,
    rooting: wild_boar::RootingTimer,
    /// Vanilla's `ambientSoundTime`.
    ambient: i32,
    alert: bool,
    /// The body's position and whether it fled at the last tick (the ambience and the census read them).
    pos: Vec3,
    fleeing: bool,
    /// The jay's screech timers (`JayMind.nextScreech`, `lastScreech`; -1 before the first).
    next_screech: i64,
    last_screech: i64,
    /// The pitch of a screech of the ambience handed to this jay, made at the next tick.
    answer: Option<f32>,
    /// The jay watches (alert) after a screech until then (`Goal.WATCH`).
    watch_until: i64,
}

/// Ticks of a bout of the reduced daily routine (drawn between these).
pub const BOUT_MIN: i64 = 300;
pub const BOUT_MAX: i64 = 900;
/// Chunks of the spawn at generation handled per tick.
pub const CHUNKS_PER_TICK: usize = 8;
/// Ticks between two despawn checks.
pub const DESPAWN_CHECK: i64 = 20;
/// The push of a fleeing body each tick on the ground (blocks per tick): the friction of the ground (0.546 a tick)
/// brings it to about twice this speed.
pub fn flight_push(species: Species) -> f64 {
    match species {
        Species::RoeDeer => 0.16,
        Species::WildBoar => 0.14,
        Species::RedSquirrel => 0.12,
        Species::EurasianJay => 0.10,
    }
}

/// The speed a fleeing jay holds in the air (blocks per tick), the push that holds it against the air's drag, and how
/// high above the ground it climbs.
pub const JAY_FLIGHT_SPEED: f64 = 0.33;
pub const JAY_AIR_PUSH: f64 = 0.03;
pub const JAY_FLIGHT_HEIGHT: f64 = 6.0;

/// The fauna of one world.
pub struct FaunaLive {
    random: JavaRandom,
    minds: HashMap<u32, Mind>,
    chunks: Vec<[i32; 2]>,
    /// Alarms raised outside the fauna (the forest ambience's screech), heard at the next tick.
    heard: Vec<ForestAlarm>,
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
            t.male = wild_boar::apply_role(role, male, seniority, r).0 && !mother;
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
            forest_fauna: spawn::FOREST_FAUNA.default,
            boar_rooting: spawn::BOAR_ROOTING.default,
        }
    }

    /// The config switches (`config/polishforests-common.toml`).
    pub fn set_options(&mut self, text: &str) {
        self.forest_fauna = super::super::customize::forest_fauna(text);
        self.boar_rooting = super::super::customize::boar_rooting(text);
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

    /// `ForestAmbience.jayNear`: a jay of the last tick within `radius` blocks (horizontal, 64 up and down) of `at`.
    pub fn jay_near(&self, at: Vec3, radius: f64) -> bool {
        self.minds.values().any(|m| m.tag.species == Species::EurasianJay && near(m.pos, at, radius))
    }

    /// `JayMind.answerAmbience`: the screech the forest ambience drew for a running player at `at` goes to the nearest
    /// jay of the last tick within `radius` blocks (horizontal) that may screech (its cooldown over, not roosting at the
    /// world clock `clock`); it screeches with its alarm at the next tick. True when a jay lives there: also when one
    /// of them screeched in the last [`jay::SCREECH_COOLDOWN`] ticks (it already warned the forest) or all roost. False
    /// without a jay (the ambience screeches itself).
    pub fn answer_ambience(&mut self, at: Vec3, radius: f64, now: i64, clock: i64) -> bool {
        let day_time = rhythm::time_of_day(clock);
        let mut any = false;
        let mut best: Option<(u32, f64)> = None;
        for (&id, m) in &self.minds {
            if m.tag.species != Species::EurasianJay || !near(m.pos, at, radius) {
                continue;
            }
            any = true;
            if m.last_screech >= 0 && now - m.last_screech < jay::SCREECH_COOLDOWN {
                return true;
            }
            let d = m.pos.distance_sqr(at);
            let can = now >= m.next_screech && !rhythm::roosting(m.bout, day_time);
            if can && best.is_none_or(|(b, bd)| d < bd || d == bd && id < b) {
                best = Some((id, d));
            }
        }
        if let Some(m) = best.and_then(|(id, _)| self.minds.get_mut(&id)) {
            m.next_screech = now + jay::SCREECH_COOLDOWN + i64::from(m.random.next_int((jay::SCREECH_COOLDOWN_MAX - jay::SCREECH_COOLDOWN + 1) as i32));
            m.last_screech = now;
            m.answer = Some(0.94 + m.random.next_float() * 0.12);
        }
        any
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
        let mut seen = Vec::with_capacity(input.bodies.len());
        for b in &input.bodies {
            let Some(tag) = Tag::parse(&b.name) else { continue };
            seen.push(b.id);
            let interval = ambient_interval(tag.species);
            let m = self.minds.entry(b.id).or_insert_with(|| Mind {
                tag,
                random: JavaRandom::new(input.seed ^ i64::from(b.id).wrapping_mul(0x2545_F491_4F6C_DD1D)),
                alarm: AnimalAlarm::default(),
                flight: None,
                bout: Activity::MOVE,
                bout_until: 0,
                bark: Default::default(),
                snort: Default::default(),
                rooting: Default::default(),
                ambient: -interval,
                alert: false,
                pos: b.pos,
                fleeing: false,
                next_screech: 0,
                last_screech: -1,
                answer: None,
                watch_until: 0,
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

        // The minds.
        let mut alarms: Vec<ForestAlarm> = Vec::new();
        if alarm::player_alarm_due(now) {
            alarms.extend(input.players.iter().filter_map(alarm::running_player_alarm));
        }
        let rules = spawn::rooting(self.boar_rooting, input.mob_griefing);
        let day_time = rhythm::time_of_day(input.clock);
        for b in &input.bodies {
            let Some(m) = self.minds.get_mut(&b.id) else { continue };
            think(m, b, input, &w, sub, day_time, rules, &mut alarms, &mut out);
            // A screech of the ambience handed to this jay (`JayMind.screech`).
            if let Some(pitch) = m.answer.take() {
                answer(m, b, pitch, now, &mut alarms, &mut out);
            }
        }
        alarms.append(&mut self.heard);
        // The alarms raised this tick reach the animals that hear them (`ForestAlarm.raise`).
        if !alarms.is_empty() {
            let listeners: Vec<Listener> = input.bodies.iter().map(|b| Listener { entity_id: b.id as i32, pos: b.pos, alive: true }).collect();
            for a in &alarms {
                for (i, d) in alarm::hearers(a, &listeners) {
                    if let Some(m) = self.minds.get_mut(&input.bodies[i].id) {
                        m.alarm.hear(m.tag.species, false, a, d, now);
                    }
                }
            }
        }
        out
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

/// One tick of an animal's mind.
#[allow(clippy::too_many_arguments)]
fn think(
    m: &mut Mind,
    b: &Body,
    input: &TickInput,
    w: &dyn FaunaWorld,
    sub: SubSeason,
    day_time: i64,
    rules: bool,
    alarms: &mut Vec<ForestAlarm>,
    out: &mut Vec<Command>,
) {
    let now = input.now;
    let species = m.tag.species;
    let profile = species.profile();
    let params = flee::params(species);
    let flee_of = |p: &Player| flee::flee_distance(profile, p);

    // The flight.
    if let Some(f) = m.flight {
        let player = f.player.and_then(|e| input.players.iter().find(|p| p.entity_id == e));
        let d = player.map_or(0.0, |p| flee_of(p));
        let running = now - f.started < flee::MAX_TICKS && flee::flee_keep_running(true, &f.start, now, b.pos, player, d, params.beyond.max(4.0));
        if running {
            let from = player.map_or(f.from, |p| p.pos);
            m.flight = Some(Flight { from, ..f });
            m.alarm.mark_fleeing(flee::FLEE_MARK, now);
            push_away(b, species, from, w, out);
        } else {
            m.flight = None;
        }
    } else {
        let threat = flee::nearest_threat(b.pos, &input.players, &flee_of);
        if let Some(start) = flee::flee_start(true, threat, &m.alarm, now) {
            let (from, player) = match start.from {
                flee::FleeFrom::Player(i) => (input.players[i].pos, Some(input.players[i].entity_id)),
                flee::FleeFrom::Alarm(s) => (s, None),
            };
            if start.alarm_until.is_some() {
                m.alarm.clear_alarm();
            }
            m.flight = Some(Flight { start, player, from, started: now });
            let first = m.alarm.mark_fleeing(flee::FLEE_MARK, now);
            if first {
                flight_start(m, b, start.warns, now, alarms, out);
            }
            push_away(b, species, from, w, out);
        }
    }
    let fleeing = m.alarm.is_fleeing(now);
    m.fleeing = fleeing;

    // The reduced daily routine: a bout drawn from the schedule of the hour.
    if now >= m.bout_until {
        let r = rhythm::rhythm(species, day_time, Some(sub));
        m.bout = Period::new(r.from_tick, r.feed, r.rest, r.move_).pick(m.random.next_float());
        m.bout_until = now + BOUT_MIN + i64::from(m.random.next_int((BOUT_MAX - BOUT_MIN + 1) as i32));
        m.rooting.reset();
    }
    // `watchful`: a deer or a boar stands and watches a player near, or after a weaker alarm.
    let near = params.alert_beyond > 0.0 && flee::player_near(b.pos, &input.players, &flee_of, params.alert_beyond, fleeing);
    m.alert = !fleeing && flee::watchful(&m.alarm, now, near) && params.alert_beyond > 0.0;
    let feet = b.pos.block();
    let action = if fleeing {
        Action::NONE
    } else if m.alert || now < m.watch_until {
        Action::ALERT
    } else {
        match m.bout {
            Activity::FEED if species == Species::WildBoar && !b.baby && wild_boar::roots_at(super::world::surface(w, feet[0], feet[2])) => Action::ROOT,
            Activity::FEED => Action::EAT,
            Activity::REST => Action::REST,
            Activity::MOVE => Action::NONE,
        }
    };

    // The boar's rooting (`WildBoar.onServerTick`, `BoarRooting.dig`).
    if species == Species::WildBoar && m.rooting.tick(action == Action::ROOT && b.on_ground, b.baby, &mut m.random) {
        if let wild_boar::DigOutcome::Patch(patch) = wild_boar::dig(w, feet, &mut m.random, rules) {
            for r in patch {
                if r.clear_above {
                    out.push(Command::SetBlock { at: [r.ground[0], r.ground[1] + 1, r.ground[2]], block: "minecraft:air" });
                }
                let block = if r.new == BlockKind::CoarseDirt { "minecraft:coarse_dirt" } else { "minecraft:rooted_dirt" };
                out.push(Command::SetBlock { at: r.ground, block });
            }
        }
    }

    // The voices (vanilla's ambient sound timer).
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

    // The look: renamed when it changed.
    let flared = species == Species::RoeDeer && m.alarm.flared(now);
    m.tag.look = body::look(species, m.tag.traits, b.baby, sub, action, flared);
    let name = m.tag.name();
    if name != b.name {
        out.push(Command::Rename { id: b.id, name });
    }
}

/// The start of a flight: the bark, the snort or the screech, and its alarm.
fn flight_start(m: &mut Mind, b: &Body, warns: bool, now: i64, alarms: &mut Vec<ForestAlarm>, out: &mut Vec<Command>) {
    let id = b.id as i32;
    match m.tag.species {
        Species::RoeDeer => {
            if let Some(bark) = m.bark.on_flight_start(warns, b.baby, now, b.pos, id, &mut m.random) {
                out.push(Command::Sound { id: roe_deer::BARK_SOUND, at: b.pos, volume: bark.volume, pitch: bark.pitch });
                alarms.push(bark.alarm);
            }
        }
        Species::WildBoar => {
            let (snort, _) = wild_boar::on_flight_start(&mut m.snort, warns, b.baby, false, now, b.pos, id, &mut m.random);
            if let Some(s) = snort {
                out.push(Command::Sound { id: wild_boar::SNORT_SOUND, at: b.pos, volume: s.volume, pitch: s.pitch });
                alarms.extend(s.alarm);
            }
        }
        Species::EurasianJay if warns => {
            // The screech's cooldown for the ambience's handoff, without a draw (the flight's screech is the port's).
            m.last_screech = now;
            m.next_screech = m.next_screech.max(now + jay::SCREECH_COOLDOWN);
            let pitch = 0.94 + m.random.next_float() * 0.12;
            out.push(Command::Sound { id: jay::SCREECH_SOUND, at: b.pos, volume: 3.0, pitch });
            let eye = b.pos.add(Vec3::new(0.0, f64::from(Species::EurasianJay.entity().eye_height), 0.0));
            alarms.push(ForestAlarm { source: eye, radius: jay::ALARM_RADIUS, strength: jay::ALARM_STRENGTH, kind: alarm::AlarmKind::JAY_BIRD, cause: Some(id) });
        }
        _ => {}
    }
}

/// Whether `p` lies within `radius` blocks (horizontal) of `at` and 64 blocks up or down (`FaunaSpawner.near`).
fn near(p: Vec3, at: Vec3, radius: f64) -> bool {
    (p.y - at.y).abs() <= 64.0 && (p.x - at.x).powi(2) + (p.z - at.z).powi(2) <= radius * radius
}

/// Ticks a jay watches after a screech (`JayMind.WATCH_TICKS`).
pub const WATCH_TICKS: i64 = 60;

/// `JayMind.screech` of a screech handed by the ambience: the sound at the eyes, the `JAY_BIRD` alarm, then it watches
/// (unless it flees).
fn answer(m: &mut Mind, b: &Body, pitch: f32, now: i64, alarms: &mut Vec<ForestAlarm>, out: &mut Vec<Command>) {
    let eye = b.pos.add(Vec3::new(0.0, f64::from(Species::EurasianJay.entity().eye_height), 0.0));
    out.push(Command::Sound { id: jay::SCREECH_SOUND, at: eye, volume: 3.0, pitch });
    alarms.push(ForestAlarm { source: eye, radius: jay::ALARM_RADIUS, strength: jay::ALARM_STRENGTH, kind: alarm::AlarmKind::JAY_BIRD, cause: Some(b.id as i32) });
    if !m.fleeing {
        m.watch_until = now + WATCH_TICKS;
    }
}

/// The push of a fleeing body away from `from`: along the ground (a hop when it stands stuck), the jay up and away.
fn push_away(b: &Body, species: Species, from: Vec3, w: &dyn FaunaWorld, out: &mut Vec<Command>) {
    let away = Vec3::new(b.pos.x - from.x, 0.0, b.pos.z - from.z).normalize();
    let away = if away == Vec3::ZERO { Vec3::new(1.0, 0.0, 0.0) } else { away };
    let push = flight_push(species);
    if species == Species::EurasianJay {
        // In the air only the drag slows a body (0.91 a tick, the ground's friction is 0.546), so a push every tick
        // would add up to five times the speed: the small push holds the flight speed, and none is given above it.
        let horizontal = if b.on_ground {
            push
        } else if b.velocity.horizontal_length() < JAY_FLIGHT_SPEED {
            JAY_AIR_PUSH
        } else {
            0.0
        };
        // It climbs to a few blocks above the ground, then only holds its height against gravity.
        let above = b.pos.y - f64::from(w.ground_y(b.pos.x.floor() as i32, b.pos.z.floor() as i32));
        let up = if above < JAY_FLIGHT_HEIGHT {
            if b.velocity.y < 0.2 { 0.12 } else { 0.0 }
        } else if b.velocity.y < 0.0 {
            0.08
        } else {
            0.0
        };
        if horizontal > 0.0 || up > 0.0 {
            out.push(Command::Push { id: b.id, velocity: Vec3::new(away.x * horizontal, up, away.z * horizontal) });
        }
        return;
    }
    if !b.on_ground {
        return;
    }
    // Stuck against a step: a jump (vanilla's jump power 0.42).
    let up = if b.velocity.horizontal_length() < push * 0.5 && b.velocity.y.abs() < 0.01 { 0.42 } else { 0.0 };
    out.push(Command::Push { id: b.id, velocity: Vec3::new(away.x * push, up, away.z * push) });
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::habitat::plan_biome;
    use super::super::super::settings::PolandSettings;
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

    fn world() -> Arc<PolandWorld> {
        static W: OnceLock<Arc<PolandWorld>> = OnceLock::new();
        W.get_or_init(|| Arc::new(PolandWorld::new(12345, PolandSettings::PRESET))).clone()
    }

    fn player(id: i32, x: f64, z: f64, sprinting: bool) -> Player {
        Player { entity_id: id, pos: Vec3::new(x, 65.0, z), alive: true, spectator: false, sneaking: false, sprinting, invisible: false, armor_cover: 0.0 }
    }

    fn deer(id: u32, x: f64, z: f64) -> Body {
        let name = Tag {
            species: Species::RoeDeer,
            traits: Traits::default(),
            look: body::look(Species::RoeDeer, Traits::default(), false, sub_season(0), Action::NONE, false),
        }
        .name();
        Body { id, name, pos: Vec3::new(x, 65.0, z), velocity: Vec3::ZERO, on_ground: true, baby: false }
    }

    fn input(now: i64, players: Vec<Player>, bodies: Vec<Body>) -> TickInput {
        TickInput { now, clock: 6000, seed: 12345, players, bodies, spawn_mobs: true, mob_griefing: true, height: (-64, 384) }
    }

    #[test]
    fn a_player_close_by_makes_a_deer_flee_and_bark() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let i = input(1, vec![player(7, 3.0, 0.0, false)], vec![deer(42, 0.0, 0.0)]);
        let out = live.tick(&i, &Flat, &*w, &|_, _, _| true);
        let push = out.iter().find_map(|c| match c {
            Command::Push { id: 42, velocity } => Some(*velocity),
            _ => None,
        });
        let v = push.expect("a push");
        assert!(v.x < 0.0 && v.z.abs() < 1e-9, "away from the player: {v:?}");
        assert!(out.iter().any(|c| matches!(c, Command::Sound { id: roe_deer::BARK_SOUND, .. })), "{out:?}");
        // The flared rump patch shows in the name.
        assert!(out.iter().any(|c| matches!(c, Command::Rename { id: 42, name } if name.contains("_flared"))), "{out:?}");
    }

    #[test]
    fn a_far_player_leaves_it_alone_and_a_wanderer_far_from_everyone_despawns() {
        let w = world();
        let mut live = FaunaLive::new(1);
        let i = input(20, vec![player(7, 60.0, 0.0, false)], vec![deer(42, 0.0, 0.0)]);
        let out = live.tick(&i, &Flat, &*w, &|_, _, _| true);
        assert!(!out.iter().any(|c| matches!(c, Command::Push { .. } | Command::Remove { .. })), "{out:?}");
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
        let bodies = vec![deer(1, 0.0, 0.0), deer(2, -8.0, 0.0)];
        // A sneaking player: the roe deer's flight distance is its fleeMin, 20 blocks.
        let mut p = player(7, 15.0, 0.0, false);
        p.sneaking = true;
        let out = live.tick(&input(1, vec![p], bodies.clone()), &Flat, &*w, &|_, _, _| true);
        assert!(out.iter().any(|c| matches!(c, Command::Push { id: 1, .. })));
        assert!(!out.iter().any(|c| matches!(c, Command::Push { id: 2, .. })), "deer 2 is beyond the player's reach");
        let out = live.tick(&input(2, vec![p], bodies), &Flat, &*w, &|_, _, _| true);
        assert!(out.iter().any(|c| matches!(c, Command::Push { id: 2, .. })), "deer 2 heard the bark: {out:?}");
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
        let traits = Traits::default();
        let look = body::look(Species::EurasianJay, traits, false, sub_season(0), Action::NONE, false);
        Body { id, name: Tag { species: Species::EurasianJay, traits, look }.name(), pos: Vec3::new(x, 65.0, z), velocity: Vec3::ZERO, on_ground: true, baby: false }
    }

    #[test]
    fn a_fleeing_jay_holds_its_speed_and_its_height() {
        let from = Vec3::new(-5.0, 65.0, 0.0);
        let pushes = |b: &Body| {
            let mut out = Vec::new();
            push_away(b, Species::EurasianJay, from, &Flat, &mut out);
            out.iter().map(|c| match c { Command::Push { velocity, .. } => *velocity, c => panic!("{c:?}") }).collect::<Vec<_>>()
        };
        // On the ground: the full push and the take-off.
        let mut b = jay(7, 0.0, 0.0);
        b.pos.y = 65.0;
        b.on_ground = true;
        b.velocity = Vec3::ZERO;
        assert_eq!(pushes(&b), vec![Vec3::new(flight_push(Species::EurasianJay), 0.12, 0.0)]);
        // Low in the air and slow: the small push, still climbing.
        b.on_ground = false;
        b.pos.y = 67.0;
        b.velocity = Vec3::new(0.1, 0.0, 0.0);
        assert_eq!(pushes(&b), vec![Vec3::new(JAY_AIR_PUSH, 0.12, 0.0)]);
        // At its height and its speed: nothing while it does not sink, then only what holds it up.
        b.pos.y = 65.0 + JAY_FLIGHT_HEIGHT + 1.0;
        b.velocity = Vec3::new(JAY_FLIGHT_SPEED + 0.05, 0.0, 0.0);
        assert!(pushes(&b).is_empty());
        b.velocity = Vec3::new(JAY_FLIGHT_SPEED + 0.05, -0.05, 0.0);
        assert_eq!(pushes(&b), vec![Vec3::new(0.0, 0.08, 0.0)]);
        // The air's drag (0.91 a tick) against the small push settles at the flight speed, not at five times it.
        let mut speed: f64 = 0.0;
        for _ in 0..200 {
            if speed < JAY_FLIGHT_SPEED {
                speed += JAY_AIR_PUSH;
            }
            speed *= 0.91;
        }
        assert!(speed < JAY_FLIGHT_SPEED + JAY_AIR_PUSH && speed > 0.2, "{speed}");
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
        assert!(out.iter().any(|c| matches!(c, Command::Push { id: 42, .. })), "{out:?}");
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
        let mut pushed = false;
        for t in 2..=3 {
            let out = live.tick(&input(t, vec![], bodies.clone()), &Flat, &*w, &|_, _, _| true);
            pushed |= out.iter().any(|c| matches!(c, Command::Push { id: 42, velocity } if velocity.x < 0.0));
        }
        assert!(pushed, "the deer flees from the screech");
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
        use super::super::super::vanilla_forests::{self as vf, Column, VanillaChunk, VanillaForestWorld};
        let code = vf::code(HabitatBiome::OAK_HORNBEAM_FOREST).unwrap();
        let land = vf::foreign_code(vf::Foreign::Land);
        let world = VanillaForestWorld::new(12345, 63, Arc::new(move |_, _| code), Box::new(|b, _| b));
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
    fn traits_follow_the_roles() {
        let mut r = JavaRandom::new(5);
        for _ in 0..50 {
            let mother = traits_of(Species::RoeDeer, Role::Leader, true, false, None, &mut r);
            assert!(!mother.male);
            let kid = traits_of(Species::RoeDeer, Role::Young { mother: 0 }, false, false, None, &mut r);
            assert!(!kid.male);
            assert!(traits_of(Species::WildBoar, Role::Solitary, false, false, None, &mut r).male);
            assert!(!traits_of(Species::WildBoar, Role::Leader, false, false, None, &mut r).male);
        }
    }
}
