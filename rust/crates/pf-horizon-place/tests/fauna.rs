//! The pure fauna logic (`pf_horizon_place::fauna`): the spawn rules on the real habitat codes of a "Poland" world
//! (gameplay scale, a fixed seed), the rhythm tables, the flight decisions, the boar's rooting and wallows on a small
//! block world, the groups, the minds' geometry and the `fauna` report with its translation keys.

use pf_core::habitat::HabitatBiome::{self, *};
use pf_horizon_place::commands::{Msg, Reply, GOLD, GREEN};
use pf_horizon_place::fauna::alarm::{self, AlarmKind, AnimalAlarm, ForestAlarm, Listener};
use pf_horizon_place::fauna::flee::{self, FleeFrom, Player};
use pf_horizon_place::fauna::herd::{self, FollowLeader, HerdAnimal};
use pf_horizon_place::fauna::habitat::{chunk_biome, column_weights, plan_biome, weight};
use pf_horizon_place::fauna::profile::MobCategory;
use pf_horizon_place::fauna::random::JavaRandom;
use pf_horizon_place::fauna::report::{self, EntitySnapshot, ModAnimal};
use pf_horizon_place::fauna::rhythm::{self, SQUIRREL_SUMMER, SQUIRREL_WINTER};
use pf_horizon_place::fauna::roe_deer::{self, Antlers};
use pf_horizon_place::fauna::routine::{self, DailyRoutine, RoutineInput};
use pf_horizon_place::fauna::spawn::{self, Reason, Role};
use pf_horizon_place::fauna::world::{BlockKind, Fluid, Log, LogOrientation};
use pf_horizon_place::fauna::wild_boar::{self, BoarState, DigOutcome, RootingTimer, SnortState, WallowOutcome, WarnCharge};
use pf_horizon_place::fauna::{
    frog, jay, squirrel, Aabb, Action, Activity, AnimalId, Block, FaunaRandom, FaunaWorld, Species, State, SubSeason, Vec3,
};
use pf_horizon_place::habitats::ChunkHabitats;
use pf_horizon_place::settings::PolandSettings;
use pf_horizon_place::world::PolandWorld;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

const SEED: i64 = 20_261_209;

fn world() -> &'static PolandWorld {
    static WORLD: OnceLock<PolandWorld> = OnceLock::new();
    WORLD.get_or_init(|| PolandWorld::new(SEED, PolandSettings::PRESET_GAMEPLAY))
}

fn lang() -> &'static serde_json::Map<String, serde_json::Value> {
    static LANG: OnceLock<serde_json::Map<String, serde_json::Value>> = OnceLock::new();
    LANG.get_or_init(|| {
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/main/generated/assets/polishforests/lang/en_us.json");
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        serde_json::from_str::<serde_json::Value>(&text).unwrap().as_object().unwrap().clone()
    })
}

// ------------------------------------------------------------------ a small block world

const GROUND: i32 = 64;

fn grass() -> Block {
    Block {
        kind: BlockKind::GrassBlock,
        spawnable_on: true,
        collision_top: Some(1.0),
        sturdy_top: true,
        replaceable: false,
        ..Block::AIR
    }
}

fn water() -> Block {
    Block { kind: BlockKind::Other, fluid: Fluid::Water, ..Block::AIR }
}

fn log(orientation: LogOrientation) -> Block {
    Block {
        kind: BlockKind::Other,
        log: Some(Log { radius_px: None, orientation }),
        collision_top: Some(1.0),
        sturdy_top: true,
        replaceable: false,
        ..Block::AIR
    }
}

fn leaves() -> Block {
    Block { kind: BlockKind::Other, leaves: true, collision_top: Some(1.0), replaceable: false, ..Block::AIR }
}

fn sapling() -> Block {
    Block { kind: BlockKind::Other, sapling: true, ..Block::AIR }
}

/// Grass at y 63 (feet at 64) everywhere, light 15, the biome of a function, blocks set on top.
struct Mock {
    biome: Box<dyn Fn(i32, i32) -> Option<HabitatBiome>>,
    blocks: HashMap<[i32; 3], Block>,
    light: i32,
}

impl Mock {
    fn new(biome: impl Fn(i32, i32) -> Option<HabitatBiome> + 'static) -> Mock {
        Mock { biome: Box::new(biome), blocks: HashMap::new(), light: 15 }
    }

    fn of(b: HabitatBiome) -> Mock {
        Mock::new(move |_, _| Some(b))
    }

    fn set(&mut self, p: [i32; 3], b: Block) {
        self.blocks.insert(p, b);
    }

    fn top(&self, x: i32, z: i32, with_leaves: bool) -> i32 {
        for y in (GROUND - 8..GROUND + 48).rev() {
            let b = self.block(x, y, z);
            if (b.collision_top.is_some() || b.has_fluid()) && (with_leaves || !b.leaves) {
                return y + 1;
            }
        }
        GROUND
    }
}

impl FaunaWorld for Mock {
    fn loaded(&self, _x: i32, _z: i32) -> bool {
        true
    }
    fn ground_y(&self, x: i32, z: i32) -> i32 {
        self.top(x, z, false)
    }
    fn canopy_y(&self, x: i32, z: i32) -> i32 {
        self.top(x, z, true)
    }
    fn biome(&self, x: i32, _y: i32, z: i32) -> Option<HabitatBiome> {
        (self.biome)(x, z)
    }
    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        if let Some(b) = self.blocks.get(&[x, y, z]) {
            return *b;
        }
        if y == GROUND - 1 {
            grass()
        } else if y < GROUND - 1 {
            Block { kind: BlockKind::Dirt, ..grass() }
        } else {
            Block::AIR
        }
    }
    fn raw_brightness(&self, _x: i32, _y: i32, _z: i32) -> i32 {
        self.light
    }
    fn box_has_fluid(&self, b: &Aabb) -> bool {
        cells(b).any(|[x, y, z]| self.block(x, y, z).has_fluid())
    }
    fn box_blocked(&self, b: &Aabb, through_leaves: bool) -> bool {
        cells(b).any(|[x, y, z]| {
            let k = self.block(x, y, z);
            k.has_fluid() || k.collision_top.is_some_and(|t| y as f64 + t > b.min.y + 1.0e-7) && !(through_leaves && k.leaves)
        })
    }
}

fn cells(b: &Aabb) -> impl Iterator<Item = [i32; 3]> {
    let (x0, x1) = (b.min.x.floor() as i32, (b.max.x - 1.0e-7).floor() as i32);
    let (y0, y1) = (b.min.y.floor() as i32, (b.max.y - 1.0e-7).floor() as i32);
    let (z0, z1) = (b.min.z.floor() as i32, (b.max.z - 1.0e-7).floor() as i32);
    (x0..=x1).flat_map(move |x| (y0..=y1).flat_map(move |y| (z0..=z1).map(move |z| [x, y, z])))
}

/// A random that always draws the same values (`next_int` clamped into its bound).
struct Fixed {
    f: f32,
    i: i32,
    b: bool,
}

impl FaunaRandom for Fixed {
    fn next_int(&mut self, bound: i32) -> i32 {
        self.i.min(bound - 1)
    }
    fn next_long(&mut self) -> i64 {
        0
    }
    fn next_float(&mut self) -> f32 {
        self.f
    }
    fn next_double(&mut self) -> f64 {
        self.f as f64
    }
    fn next_boolean(&mut self) -> bool {
        self.b
    }
    fn next_gaussian(&mut self) -> f64 {
        0.0
    }
}

fn fixed(f: f32) -> Fixed {
    Fixed { f, i: 0, b: false }
}

fn player(x: f64, z: f64) -> Player {
    Player {
        entity_id: 1,
        pos: Vec3::new(x, GROUND as f64, z),
        alive: true,
        spectator: false,
        sneaking: false,
        sprinting: false,
        invisible: false,
        armor_cover: 0.0,
    }
}

fn at(x: f64, z: f64) -> Vec3 {
    Vec3::new(x, GROUND as f64, z)
}

// ------------------------------------------------------------------ profiles and attributes

#[test]
fn profiles_are_valid_and_attributes_match_java() {
    for s in Species::ALL {
        s.profile().validate().unwrap_or_else(|e| panic!("{}: {e}", s.id()));
        assert_eq!(Species::by_id(s.id()), Some(s));
        assert_eq!(s.entity().path, s.id());
        for p in s.profile().schedule.iter().chain(SQUIRREL_WINTER) {
            let sum = p.share(Activity::FEED) + p.share(Activity::REST) + p.share(Activity::MOVE);
            assert!((sum - 1.0).abs() < 1e-5);
        }
    }
    let a = |s: Species| s.attributes();
    assert_eq!((a(Species::RoeDeer).max_health, a(Species::RoeDeer).movement_speed), (10.0, 0.25));
    assert_eq!((a(Species::WildBoar).max_health, a(Species::WildBoar).movement_speed), (20.0, 0.25));
    assert_eq!((a(Species::RedSquirrel).max_health, a(Species::RedSquirrel).movement_speed), (4.0, 0.3));
    assert_eq!((a(Species::EurasianJay).max_health, a(Species::EurasianJay).movement_speed), (5.0, 0.22));
    assert_eq!(a(Species::RedSquirrel).safe_fall_distance, Some(squirrel::HARMLESS_FALL));
    assert!(a(Species::EurasianJay).no_fall_damage);
    assert_eq!(a(Species::RoeDeer).follow_range, 40.0);
}

// ------------------------------------------------------------------ spawn rules on the real habitat codes

/// A column of the world plan whose habitat biome is `b` (a coarse scan of the plan).
fn find_column(b: HabitatBiome) -> (i32, i32) {
    static FOUND: OnceLock<std::sync::Mutex<HashMap<HabitatBiome, (i32, i32)>>> = OnceLock::new();
    let found = FOUND.get_or_init(Default::default);
    if let Some(p) = found.lock().unwrap().get(&b) {
        return *p;
    }
    for r in 0..40 {
        for i in -r..=r {
            for (x, z) in [(i, -r), (i, r), (-r, i), (r, i)] {
                let (x, z) = (x * 512 + 8, z * 512 + 8);
                if plan_biome(world(), x, z) == b {
                    found.lock().unwrap().insert(b, (x, z));
                    return (x, z);
                }
            }
        }
    }
    panic!("no {b:?} column in the scan");
}

/// The habitats of a chunk of the world and a block world whose biome is the chunk's codes (the plan outside it).
fn chunk_world(x: i32, z: i32) -> (Arc<ChunkHabitats>, Mock) {
    let (cx, cz) = (x >> 4, z >> 4);
    let h = world().habitats(cx, cz, -64, 320);
    let h2 = h.clone();
    let mock = Mock::new(move |x, z| {
        if x >> 4 == h2.chunk_x && z >> 4 == h2.chunk_z {
            Some(chunk_biome(&h2, x - h2.min_x(), z - h2.min_z()))
        } else {
            Some(plan_biome(world(), x, z))
        }
    });
    (h, mock)
}

#[test]
fn habitat_weights_on_real_codes() {
    let (x, z) = find_column(OAK_HORNBEAM_FOREST);
    let w = Mock::new(|x, z| Some(plan_biome(world(), x, z)));
    assert_eq!(weight(&w, Species::RoeDeer.profile(), x, z), 1.0);
    assert!(weight(&w, Species::WildBoar.profile(), x, z) > 0.0);
    assert!(wild_boar::roots_at(Some(OAK_HORNBEAM_FOREST)));
    assert!(jay::acorn_forest(Some(OAK_HORNBEAM_FOREST)));
    assert!(!squirrel::cone_forest(Some(OAK_HORNBEAM_FOREST)));

    let (h, _) = chunk_world(x, z);
    let cw = column_weights(&h, Species::RoeDeer.profile());
    for i in 0..256 {
        let b = chunk_biome(&h, (i >> 4) as i32, (i & 15) as i32);
        let base = Species::RoeDeer.profile().weight(Some(b));
        assert!(cw[i] == base || base == 0.0 && cw[i] == Species::RoeDeer.profile().edge_weight, "{b:?} {}", cw[i]);
    }
    assert!(cw.iter().any(|&v| v > 0.0));
}

#[test]
fn generation_spawns_follow_the_codes() {
    let (x, z) = find_column(OAK_HORNBEAM_FOREST);
    let (h, w) = chunk_world(x, z);
    let sub = SubSeason::MID_SUMMER;
    assert!(spawn::spawn_at_generation(&w, &h, SEED, sub, false).is_empty());
    let mut groups = 0;
    for seed in 0..800i64 {
        let a = spawn::spawn_at_generation(&w, &h, seed, sub, true);
        assert_eq!(a, spawn::spawn_at_generation(&w, &h, seed, sub, true), "deterministic per seed");
        for g in &a {
            groups += 1;
            let profile = g.species.profile();
            let weights = column_weights(&h, profile);
            let first = g.plan.members[0].at.block();
            let i = ChunkHabitats::index(first[0] - h.min_x(), first[2] - h.min_z());
            assert!(weights[i] > 0.0, "{:?} placed in a column of weight 0", g.species);
            assert!(g.plan.members.len() as i32 <= profile.group(sub).max);
            assert!(g.generation);
            for m in &g.plan.members {
                let [mx, my, mz] = m.at.block();
                assert_eq!(my, GROUND);
                assert!(mx >> 4 == h.chunk_x && mz >> 4 == h.chunk_z, "members stay in the chunk");
                if let Role::Young { mother } = m.role {
                    assert!(g.plan.members[mother].mother);
                }
            }
            assert_eq!(g.plan.solo, g.plan.members[0].role == Role::Solitary);
        }
    }
    assert!(groups > 0, "an oak-hornbeam chunk spawns something over 800 seeds");
}

#[test]
fn spawn_check_reasons() {
    let mut w = Mock::of(OAK_HORNBEAM_FOREST);
    let (wd, ht) = Species::RoeDeer.size(false);
    assert_eq!(spawn::check(&w, wd, ht, 0, 0, false).reason, Reason::PLACED);
    assert_eq!(spawn::place(&w, Species::RoeDeer, 0, 0), Some(Vec3::new(0.5, 64.0, 0.5)));
    w.set([1, 63, 0], water());
    assert_eq!(spawn::check(&w, wd, ht, 1, 0, false).reason, Reason::WATER);
    w.set([2, 63, 0], Block { kind: BlockKind::Other, spawnable_on: false, ..grass() });
    assert_eq!(spawn::check(&w, wd, ht, 2, 0, false).reason, Reason::GROUND);
    w.set([3, 64, 0], leaves());
    assert_eq!(spawn::check(&w, wd, ht, 3, 0, false).reason, Reason::BLOCKED);
    w.light = 4;
    assert_eq!(spawn::check(&w, wd, ht, 0, 0, false).reason, Reason::DARK);
    assert!(spawn::spawning(true, true) && !spawn::spawning(false, true) && !spawn::spawning(true, false));
    assert!(spawn::rooting(true, true) && !spawn::rooting(true, false));
    assert!(spawn::spawner_due(293) && !spawn::spawner_due(300));
    assert!(spawn::remove_when_far_away(true, 129.0 * 129.0, false, false, false));
    assert!(!spawn::remove_when_far_away(false, 1.0e9, false, false, false));
}

#[test]
fn frog_rules() {
    assert!(frog::active(SubSeason::MID_SPRING));
    assert!(!frog::active(SubSeason::MID_WINTER));
    assert!(frog::tick_due(400 - 131) && !frog::tick_due(0));
    let mut w = Mock::of(ALDER_CARR);
    assert!(!frog::near_water(&w, 0, 0));
    w.set([3, 63, 0], water());
    assert!(!frog::near_water(&w, 0, 0), "2, 4 or 6 blocks away only");
    w.set([4, 63, 4], water());
    assert!(frog::near_water(&w, 0, 0));
    assert_eq!(frog::weight(&w, 0, 0), frog::habitat_weight(Some(ALDER_CARR)));
}

// ------------------------------------------------------------------ rhythm

#[test]
fn rhythm_tables() {
    use SubSeason::*;
    assert_eq!(rhythm::schedule(Species::RedSquirrel, Some(MID_WINTER)), SQUIRREL_WINTER);
    assert_eq!(rhythm::schedule(Species::RedSquirrel, Some(MID_SUMMER)), SQUIRREL_SUMMER);
    assert_eq!(rhythm::schedule(Species::RedSquirrel, None), SQUIRREL_SUMMER);
    // The roe deer feeds at dawn and rests in the late morning.
    let dawn = rhythm::rhythm(Species::RoeDeer, 0, None);
    assert_eq!((dawn.period, dawn.main), (0, Activity::FEED));
    let late = rhythm::rhythm(Species::RoeDeer, 3_000, None);
    assert_eq!(late.main, Activity::REST);
    assert_eq!(rhythm::rhythm(Species::RoeDeer, 23_000, None).from_tick, 22_000);
    // The jay roosts in the evening, not by day.
    assert!(rhythm::roosting(Activity::REST, 13_000));
    assert!(!rhythm::roosting(Activity::REST, 1_000));
    assert_eq!(rhythm::time_of_day(-1), 23_999);
    for sub in SubSeason::ALL {
        let deer = rhythm::seasonal(Species::RoeDeer, sub);
        assert_eq!(deer.winter_groups, deer.group.max == 6, "{sub:?}");
        let boar = rhythm::seasonal(Species::WildBoar, sub);
        assert_eq!(boar.sow_warns, matches!(sub, EARLY_SPRING | MID_SPRING | LATE_SPRING | EARLY_SUMMER));
        let jay_s = rhythm::seasonal(Species::EurasianJay, sub);
        assert_eq!(jay_s.caching, matches!(sub, EARLY_AUTUMN | MID_AUTUMN | LATE_AUTUMN));
    }
    assert!(rhythm::seasonal(Species::RoeDeer, MID_WINTER).winter_coat);
    assert!(!rhythm::seasonal(Species::RoeDeer, MID_SUMMER).winter_coat);
    assert!(rhythm::out_of_season_young(Species::RoeDeer, MID_WINTER, true, false));
    assert!(!rhythm::out_of_season_young(Species::RoeDeer, MID_WINTER, true, true));
    assert!(rhythm::calendar_due(95, 5));
}

#[test]
fn roe_deer_antlers_and_looks() {
    use SubSeason::*;
    let shedder = (0..64).find(|&i| roe_deer::early_shedder(i)).unwrap();
    let late = (0..64).find(|&i| !roe_deer::early_shedder(i)).unwrap();
    assert_eq!(roe_deer::antlers(MID_SUMMER, true, false, late), Antlers::HARD);
    assert_eq!(roe_deer::antlers(MID_AUTUMN, true, false, shedder), Antlers::CAST);
    assert_eq!(roe_deer::antlers(MID_AUTUMN, true, false, late), Antlers::HARD);
    assert_eq!(roe_deer::antlers(LATE_AUTUMN, true, false, late), Antlers::CAST);
    assert_eq!(roe_deer::antlers(MID_WINTER, true, false, late), Antlers::VELVET);
    assert_eq!(roe_deer::antlers(MID_SUMMER, false, false, late), Antlers::NONE);
    assert_eq!(roe_deer::antlers(MID_SUMMER, true, true, late), Antlers::NONE);
    assert_eq!(roe_deer::variant(false, true, true, Antlers::HARD, true), "buck_winter_hard_flared");
    assert_eq!(roe_deer::variant(false, false, false, Antlers::NONE, false), "doe_summer");
    assert_eq!(roe_deer::variant(true, true, true, Antlers::HARD, true), "kid");
    assert_eq!(roe_deer::variants().len(), 11);
    assert_eq!(roe_deer::hidden_bones(true, false, Antlers::VELVET), "");
    assert_eq!(roe_deer::hidden_bones(true, false, Antlers::CAST), roe_deer::ANTLER_BONES);
    assert_eq!(roe_deer::looks(false, true, false, Antlers::HARD), vec!["summer_coat", "antlers_hard"]);
    assert_eq!(roe_deer::animation(true, 0.2, Action::NONE), "move.run");
    assert_eq!(roe_deer::animation(false, 0.0, Action::ROOT), "misc.eat");
}

// ------------------------------------------------------------------ flight

#[test]
fn flee_distances_and_threats() {
    let deer = Species::RoeDeer.profile();
    let mut p = player(0.0, 0.0);
    assert_eq!(flee::flee_distance(deer, &p), 30.0);
    p.sneaking = true;
    assert_eq!(flee::flee_distance(deer, &p), 20.0);
    p.sneaking = false;
    p.sprinting = true;
    assert_eq!(flee::flee_distance(deer, &p), 40.0);
    p.invisible = true;
    p.armor_cover = 0.0;
    assert!((flee::flee_distance(deer, &p) - 40.0 * 0.7 * 0.1).abs() < 1e-5);
    p.spectator = true;
    assert_eq!(flee::flee_distance(deer, &p), 0.0);

    let me = at(0.0, 0.0);
    let players = [player(35.0, 0.0), player(25.0, 0.0), Player { spectator: true, ..player(1.0, 0.0) }];
    let fd = |p: &Player| flee::flee_distance(deer, p);
    assert_eq!(flee::nearest_threat(me, &players, &fd), Some(1));
    assert!(flee::player_near(me, &players[..1], &fd, 10.0, false));
    assert!(!flee::player_near(me, &players[..1], &fd, 10.0, true));
    assert!(!flee::player_near(at(100.0, 0.0), &players[..1], &fd, 10.0, false));

    // A flight from a player warns; from a bark it does not.
    let mut alarm = AnimalAlarm::default();
    let s = flee::flee_start(true, Some(1), &alarm, 100).unwrap();
    assert_eq!((s.from, s.warns, s.alarm_until), (FleeFrom::Player(1), true, None));
    assert!(flee::flee_start(false, Some(1), &alarm, 100).is_none());
    assert!(flee::flee_start(true, None, &alarm, 100).is_none());
    let bark = ForestAlarm::new(at(5.0, 0.0), 32.0, 0.8, AlarmKind::BARK, Some(7)).unwrap();
    assert!((bark.flight_reach() - 12.0).abs() < 1e-9);
    alarm.hear(Species::RoeDeer, false, &bark, 5.0, 100);
    let s = flee::flee_start(true, None, &alarm, 110).unwrap();
    assert_eq!((s.from, s.warns, s.alarm_until), (FleeFrom::Alarm(at(5.0, 0.0)), false, Some(210)));
    assert!(flee::flee_keep_running(true, &s, 209, me, None, 30.0, 16.0));
    assert!(!flee::flee_keep_running(true, &s, 210, me, None, 30.0, 16.0));
    let s = flee::flee_start(true, Some(0), &alarm, 110).unwrap();
    assert!(flee::flee_keep_running(true, &s, 300, me, Some(&player(45.0, 0.0)), 30.0, 16.0));
    assert!(!flee::flee_keep_running(true, &s, 300, me, Some(&player(47.0, 0.0)), 30.0, 16.0));
    assert!(!flee::flee_keep_running(true, &s, 300, me, None, 30.0, 16.0));
    assert!(flee::reaim(false, 3) && flee::reaim(true, 40) && !flee::reaim(true, 41));

    // A weak alarm makes it stand alert; the jay ignores a running player's alarm.
    let mut a = AnimalAlarm::default();
    a.hear(Species::RoeDeer, false, &bark, 20.0, 100);
    assert!(a.is_alerted(150) && a.alarm_source(150).is_none() && flee::watchful(&a, 150, false));
    let runner = Player { sprinting: true, ..player(0.0, 0.0) };
    let run_alarm = alarm::running_player_alarm(&runner).unwrap();
    let mut j = AnimalAlarm::default();
    j.hear(Species::EurasianJay, false, &run_alarm, 1.0, 0);
    assert!(j.alarm_source(1).is_none());
    assert!(a.mark_fleeing(40, 200) && !a.mark_fleeing(40, 210));
    let heard = alarm::hearers(&bark, &[
        Listener { entity_id: 7, pos: at(5.0, 0.0), alive: true },
        Listener { entity_id: 8, pos: at(10.0, 0.0), alive: true },
        Listener { entity_id: 9, pos: at(60.0, 0.0), alive: true },
    ]);
    assert_eq!(heard.iter().map(|h| h.0).collect::<Vec<_>>(), vec![1]);
}

#[test]
fn boar_warning_and_flight() {
    let mut sow = BoarState { male: false, seniority: 3, sub_season: Some(SubSeason::MID_SPRING), young_near: true, ..Default::default() };
    assert!(sow.holds_ground(false, 1000));
    assert_eq!(sow.flee_distance(false, 1000, 21.0), 10.0);
    sow.sub_season = Some(SubSeason::MID_SUMMER);
    assert!(!sow.holds_ground(false, 1000));
    sow.sub_season = Some(SubSeason::MID_SPRING);
    sow.last_warn = Some(800);
    assert!(!sow.holds_ground(false, 1000));
    assert!(sow.holds_ground(false, 1400));

    let players = [player(6.0, 0.0)];
    let me = at(0.0, 0.0);
    let i = WarnCharge::start_target(true, me, &players).unwrap();
    let mut charge = WarnCharge::default();
    let step = charge.start(100, me, &players[i]);
    assert_eq!(step.aim, Some(at(3.5, 0.0)));
    assert!(charge.keep_running(110, Some(&players[0])));
    let step = charge.tick(141, at(1.0, 0.0), &players[0]);
    assert!(step.stand && charge.standing && step.look_at.is_some());
    assert!(charge.keep_running(160, Some(&players[0])) && !charge.keep_running(166, Some(&players[0])));
    assert_eq!(charge.stop(&mut sow, 166, Action::ALERT), Action::NONE);
    assert_eq!(sow.last_warn, Some(166));
    assert!(!sow.warning);

    assert!(!wild_boar::flees_alone(true, false, false, None));
    assert!(!wild_boar::flees_alone(false, true, true, None));
    assert!(!wild_boar::flees_alone(false, false, false, Some((true, 10.0))));
    assert!(wild_boar::flees_alone(false, false, false, Some((true, 40.0))));
    assert!(wild_boar::flees_alone(false, false, false, Some((false, 10.0))));

    let mut snort = SnortState::default();
    let mut r = fixed(0.5);
    let (s, file) = wild_boar::on_flight_start(&mut snort, true, false, true, 100, me, 3, &mut r);
    let s = s.unwrap();
    assert_eq!(s.alarm.unwrap().kind, AlarmKind::SNORT);
    assert!((s.pitch - 1.0).abs() < 1e-6 && file);
    assert!(snort.snort(true, 150, false, me, 3, &mut r).is_none());
    assert!(snort.snort(false, 150, false, me, 3, &mut r).unwrap().alarm.is_none());
    assert!(snort.snort(true, 160, false, me, 3, &mut r).is_some());
    assert_eq!(wild_boar::variant(true, false), "boar");
    assert_eq!(wild_boar::hidden_bones(false, false), wild_boar::TUSKS);
    assert_eq!(wild_boar::animation(false, 0.0, Action::WALLOW), "misc.wallow");
    assert!(wild_boar::herds(false, false) && !wild_boar::herds(true, false) && wild_boar::herds(true, true));

    let mut bark = roe_deer::BarkState::default();
    assert!(bark.on_flight_start(true, false, 100, me, 1, &mut r).is_some());
    assert!(bark.on_flight_start(true, false, 150, me, 1, &mut r).is_none());
    assert!(bark.on_flight_start(false, false, 300, me, 1, &mut r).is_none());
}

// ------------------------------------------------------------------ rooting and wallows

#[test]
fn rooting_timer_transitions() {
    let mut t = RootingTimer::default();
    let mut lucky = fixed(0.1);
    assert!(!t.tick(false, false, &mut lucky));
    assert!(!t.tick(true, true, &mut lucky));
    assert_eq!(t.timer, -1);
    assert!(!t.tick(true, false, &mut lucky));
    assert_eq!(t.timer, wild_boar::DIG_MIN);
    for _ in 0..wild_boar::DIG_MIN {
        assert!(!t.tick(true, false, &mut lucky));
    }
    assert_eq!(t.timer, 0);
    assert!(t.tick(true, false, &mut lucky), "dig at 0 with the patch chance");
    assert_eq!((t.timer, t.dug), (-1, true));
    for _ in 0..200 {
        assert!(!t.tick(true, false, &mut lucky), "once per bout");
    }
    t.reset();
    let mut unlucky = fixed(0.9);
    let mut n = 0;
    while !t.dug {
        assert!(!t.tick(true, false, &mut unlucky));
        n += 1;
    }
    assert_eq!(n, wild_boar::DIG_MIN + 2, "draw, count down from 40, then the failed chance");
}

#[test]
fn rooting_digs_a_patch_of_grass() {
    let w = Mock::of(OAK_HORNBEAM_FOREST);
    let feet = [0, GROUND, 0];
    for seed in 0..50 {
        let mut r = JavaRandom::new(seed);
        let DigOutcome::Patch(patch) = wild_boar::dig(&w, feet, &mut r, true) else { panic!("seed {seed}") };
        assert!((2..=4).contains(&patch.len()));
        for (i, p) in patch.iter().enumerate() {
            assert_eq!(p.ground[1], GROUND - 1);
            assert!(matches!(p.new, BlockKind::CoarseDirt | BlockKind::RootedDirt));
            assert!(!p.clear_above);
            assert!(patch[..i].iter().all(|q| q.ground != p.ground));
            if i > 0 {
                let near = patch[..i].iter().any(|q| (q.ground[0] - p.ground[0]).abs() + (q.ground[2] - p.ground[2]).abs() == 1);
                assert!(near, "the patch grows over neighbours");
            }
        }
    }
    assert_eq!(wild_boar::dig(&w, feet, &mut fixed(0.1), false), DigOutcome::Refused);
    assert_eq!(wild_boar::dig(&Mock::of(DRY_PINE_FOREST), feet, &mut fixed(0.1), true), DigOutcome::NotHere);
    // A sapling or water around: no patch of two.
    let mut w = Mock::of(OAK_HORNBEAM_FOREST);
    w.set([0, GROUND, 0], sapling());
    assert_eq!(wild_boar::dig(&w, feet, &mut fixed(0.1), true), DigOutcome::Bare);
    // A plant on the grass is cleared first.
    let mut w = Mock::of(OAK_HORNBEAM_FOREST);
    w.set([0, GROUND, 0], Block { kind: BlockKind::Other, replaceable: true, ..Block::AIR });
    let DigOutcome::Patch(p) = wild_boar::dig(&w, feet, &mut fixed(0.1), true) else { panic!() };
    assert!(p[0].clear_above && p[0].ground == [0, GROUND - 1, 0]);
    assert!(wild_boar::uprootable(&Block { kind: BlockKind::SnowLayer, replaceable: false, collision_top: Some(0.125), ..Block::AIR }));
    assert!(!wild_boar::uprootable(&leaves()));
}

#[test]
fn wallows_turn_ground_to_mud() {
    let mut w = Mock::of(ALDER_CARR);
    let feet = [0, GROUND, 0];
    assert_eq!(wild_boar::wallow(&w, feet, &mut fixed(0.1), true), WallowOutcome::Nothing);
    w.set([1, GROUND - 1, 0], water());
    assert_eq!(wild_boar::wallow(&w, feet, &mut fixed(0.1), true), WallowOutcome::Mud([0, GROUND - 1, 0]));
    assert_eq!(wild_boar::wallow(&w, feet, &mut fixed(0.3), true), WallowOutcome::Nothing);
    assert_eq!(wild_boar::wallow(&w, feet, &mut fixed(0.1), false), WallowOutcome::Refused);
    w.set([0, GROUND, 0], sapling());
    assert_eq!(wild_boar::wallow(&w, feet, &mut fixed(0.1), true), WallowOutcome::Kept);
    assert!(wild_boar::wallows_at(Some(ALDER_CARR)) && !wild_boar::wallows_at(Some(OAK_HORNBEAM_FOREST)));

    let mut w = Mock::of(ALDER_CARR);
    w.set([1, GROUND - 1, 0], water());
    let spot = wild_boar::wallow_spot(&w, feet, &mut Fixed { f: 0.5, i: 16, b: false }).unwrap();
    assert_eq!(spot, Vec3::bottom_center(0, GROUND, 0));
    // The settle of a boar: rooting where it may, a wallow from the rest target.
    let s = routine::settle(Species::WildBoar, Activity::REST, true, &w, feet, &mut fixed(0.1), true);
    assert_eq!((s.action, s.mud), (Action::WALLOW, Some([0, GROUND - 1, 0])));
    let s = routine::settle(Species::WildBoar, Activity::FEED, false, &Mock::of(OAK_HORNBEAM_FOREST), feet, &mut fixed(0.1), true);
    assert_eq!((s.action, s.reset_rooting), (Action::ROOT, true));
    let s = routine::settle(Species::WildBoar, Activity::FEED, false, &w, feet, &mut fixed(0.1), true);
    assert_eq!(s.action, Action::EAT);
    assert_eq!(routine::settle(Species::RoeDeer, Activity::REST, true, &w, feet, &mut fixed(0.1), true).action, Action::REST);
}

// ------------------------------------------------------------------ routine and groups

#[test]
fn daily_routine_bouts() {
    let w = Mock::of(OAK_HORNBEAM_FOREST);
    let input = RoutineInput {
        species: Species::RoeDeer,
        pos: at(0.5, 0.5),
        home: at(0.5, 0.5),
        game_time: 1000,
        time_of_day: 0,
        leader: None,
    };
    let mut d = DailyRoutine::default();
    let start = d.start(&input, &w, &mut fixed(0.1));
    assert_eq!((start.activity, start.walk, start.settle_now), (Activity::FEED, None, true));
    assert_eq!(d.end_tick, 1000 + routine::FEED_MIN as i64);
    let profile = Species::RoeDeer.profile();
    assert!(d.should_keep_running(profile, false, false, 1100, 100, None));
    assert!(!d.should_keep_running(profile, true, false, 1100, 100, None));
    assert!(!d.should_keep_running(profile, false, false, 1100, 3_000, None), "the period changed");
    assert!(!d.should_keep_running(profile, false, false, 1100, 100, Some(17.0)), "lost its leader");
    assert_eq!(DailyRoutine::stop(Action::EAT), Action::NONE);
    assert_eq!(DailyRoutine::stop(Action::ALERT), Action::ALERT);
    // With the walk: a feeding stop a few blocks away (the first column of the draws).
    let mut d = DailyRoutine::default();
    let start = d.start(&input, &w, &mut Fixed { f: 0.1, i: 0, b: true });
    let walk = start.walk.unwrap();
    assert_eq!(walk.target, Vec3::bottom_center(-6, GROUND, -6));
    assert_eq!(d.end_tick, 1000 + 300 + 200);
    assert!(!d.tick(1100, at(0.0, 0.0), true, true));
    assert!(d.tick(1100, Vec3::bottom_center(-6, GROUND, -6), true, true));
    // A walk never ends in water nor on leaves.
    let mut wet = Mock::of(OAK_HORNBEAM_FOREST);
    wet.set([3, GROUND, 3], water());
    assert!(!routine::walk_target_ok(&wet, profile, [0, 0], Vec3::bottom_center(3, GROUND, 3)));
    assert!(routine::walk_target_ok(&wet, profile, [0, 0], Vec3::bottom_center(4, GROUND, 4)));
}

fn deer(id: i64, x: f64) -> HerdAnimal {
    HerdAnimal {
        id: AnimalId(0, id),
        pos: at(x, 0.0),
        alive: true,
        baby: false,
        no_ai: false,
        herds: true,
        seniority: 0,
        can_mother: true,
        herd_leader: None,
        mother: None,
        herd_size: 1,
        home: None,
    }
}

#[test]
fn groups_merge_in_winter_and_file_by_rank() {
    let mut a = [deer(1, 0.0), deer(2, 10.0)];
    herd::update_herd(Species::RoeDeer, &mut a, 1, SubSeason::MID_SUMMER);
    assert_eq!(a[1].herd_leader, None, "groups 10 blocks apart stay apart in summer");
    herd::update_herd(Species::RoeDeer, &mut a, 0, SubSeason::MID_WINTER);
    assert_eq!(a[0].herd_leader, None, "the smaller id leads");
    herd::update_herd(Species::RoeDeer, &mut a, 1, SubSeason::MID_WINTER);
    assert_eq!(a[1].herd_leader, Some(AnimalId(0, 1)));
    assert_eq!((a[0].herd_size, a[1].herd_size), (2, 2));

    // A lost leader: the member leaves and stays home.
    a[0].pos = at(200.0, 0.0);
    herd::update_herd(Species::RoeDeer, &mut a, 1, SubSeason::MID_WINTER);
    assert_eq!(a[1].herd_leader, None);
    assert_eq!(a[1].home, Some(at(10.0, 0.0)));

    // A young one finds a mother; a leader of a lower rank hands the lead over.
    let mut b = [deer(1, 0.0), HerdAnimal { baby: true, can_mother: false, ..deer(5, 3.0) }];
    herd::update_herd(Species::RoeDeer, &mut b, 1, SubSeason::MID_SUMMER);
    assert_eq!(b[1].mother, Some(AnimalId(0, 1)));
    assert_eq!(b[1].herd_leader, Some(AnimalId(0, 1)));

    let sow = |id: i64, x: f64, s: i32| HerdAnimal { seniority: s, herd_leader: Some(AnimalId(0, 1)), ..deer(id, x) };
    let mut s = [
        HerdAnimal { seniority: 12, ..deer(1, 0.0) },
        sow(2, 1.0, 5),
        sow(3, 2.0, 8),
        HerdAnimal { baby: true, seniority: -1, ..sow(4, 3.0, 0) },
    ];
    let file = herd::form_file(Species::WildBoar, &s, 0);
    let id = |n| AnimalId(0, n);
    assert_eq!(file, vec![(id(3), id(1)), (id(2), id(3)), (id(4), id(2))]);
    s[2].seniority = 20;
    herd::update_herd(Species::WildBoar, &mut s, 0, SubSeason::MID_SUMMER);
    assert_eq!(s[0].herd_leader, Some(id(3)));
    assert_eq!(s[2].herd_leader, None);
    assert_eq!(s[1].herd_leader, Some(id(3)));

    let leader = FollowLeader { id: id(1), fleeing: true };
    assert_eq!(herd::follow_target(id(2), false, Some(leader), Some((id(3), 5.0)), false), Some(id(3)));
    assert_eq!(herd::follow_target(id(2), false, Some(leader), Some((id(3), 40.0)), false), Some(id(1)));
    assert_eq!(herd::follow_target(id(2), false, Some(FollowLeader { fleeing: false, ..leader }), None, true), None);
    assert!(herd::wants_to_follow(Some((false, 17.0))) && !herd::wants_to_follow(Some((false, 15.0))));
    assert_eq!(herd::follow_params(true), (2.3, 1.5, 2.5));
}

// ------------------------------------------------------------------ the squirrel and the jay

#[test]
fn squirrel_trunks_and_geometry() {
    let mut w = Mock::of(MIXED_FOREST);
    for y in GROUND..GROUND + 7 {
        w.set([3, y, 0], log(LogOrientation::Upright));
        w.set([6, y, 0], log(LogOrientation::Upright));
    }
    w.set([0, GROUND + 1, 9], log(LogOrientation::Upright));
    let trunks = squirrel::trunks_near(&w, 0, GROUND, 0, 12, 6);
    assert_eq!(trunks[0], squirrel::Trunk { x: 3, z: 0, base_y: GROUND, top_y: GROUND + 6 });
    assert_eq!(trunks.len(), 1, "the scan stops one ring after the first trunk");
    let leaps = squirrel::leap_targets(&w, &trunks[0], GROUND as f64 + 4.0, 8);
    assert_eq!(leaps, vec![squirrel::Trunk { x: 6, z: 0, base_y: GROUND, top_y: GROUND + 6 }]);
    let c = squirrel::cling_point(&w, &trunks[0], squirrel::Side::WEST, GROUND as f64 + 2.0, 0.4);
    assert!((c.x - (3.5 - 0.72)).abs() < 1e-9 && c.z == 0.5);
    assert_eq!(squirrel::side_towards(3, 0, 0.0, 0.5), squirrel::Side::WEST);
    assert_eq!(squirrel::leap_ticks(1.0), 6);
    assert_eq!(squirrel::leap_ticks(3.0), 10);
    assert!(squirrel::leapable(3.0, -2.0) && !squirrel::leapable(4.5, 0.0) && !squirrel::leapable(2.0, 1.5));
    assert_eq!(squirrel::climb_yaw(squirrel::Side::SOUTH).abs(), 180.0);
    assert_eq!(squirrel::climb_yaw(squirrel::Side::WEST), -90.0);
    assert_eq!(squirrel::variant(true, false), "dark_summer");
    assert_eq!(squirrel::hidden_bones(false, true, true), "tuft_left,tuft_right,food_nut");
    assert_eq!(squirrel::hidden_bones(true, false, true), "food_cone,food_nut");
    assert_eq!(squirrel::finalize_spawn(&mut fixed(0.3), Some(MONTANE_SPRUCE_FOREST)), (true, true));
    assert_eq!(squirrel::finalize_spawn(&mut fixed(0.3), Some(OAK_HORNBEAM_FOREST)), (false, false));
    assert_eq!(squirrel::state(squirrel::MotionKind::CLING, false, false, Action::NONE), State::IN_TREE);
    assert_eq!(squirrel::animation(squirrel::MotionKind::LEAP, true, 0.3, Action::NONE), "move.jump");
    let mut lw = Mock::of(MIXED_FOREST);
    lw.set([2, GROUND, 2], log(LogOrientation::Lying));
    let top = squirrel::lying_log_near(&lw, [0, GROUND, 0], 5, 0.4, 0.4, &mut Fixed { f: 0.0, i: 7, b: false });
    assert_eq!(top, Some(Vec3::new(2.5, GROUND as f64 + 1.01, 2.5)));
}

#[test]
fn jay_alarm_geometry_and_perches() {
    let jays = [
        jay::JayNear { pos: at(10.0, 0.0), alive: true, last_screech: None, can_screech: true },
        jay::JayNear { pos: at(5.0, 0.0), alive: true, last_screech: None, can_screech: false },
        jay::JayNear { pos: at(8.0, 0.0), alive: true, last_screech: None, can_screech: true },
    ];
    assert_eq!(jay::answer_ambience(&jays, at(0.0, 0.0), 24.0, 1000), jay::AmbienceAnswer::Screech(2));
    assert_eq!(jay::answer_ambience(&jays, at(100.0, 0.0), 24.0, 1000), jay::AmbienceAnswer::NoJay);
    let mut recent = jays;
    recent[0].last_screech = Some(900);
    assert_eq!(jay::answer_ambience(&recent, at(0.0, 0.0), 24.0, 1000), jay::AmbienceAnswer::Silent);
    let mind = jay::JayMind { bout: Activity::REST, ..Default::default() };
    assert!(!mind.can_screech(0, 13_000) && mind.can_screech(0, 1_000));
    assert!(jay::sees_runner(at(0.0, 0.0), &[Player { sprinting: true, ..player(20.0, 0.0) }], &|_| true));
    assert!(!jay::sees_runner(at(0.0, 0.0), &[Player { sprinting: true, ..player(20.0, 0.0) }], &|_| false));
    assert!(!jay::sees_runner(at(0.0, 0.0), &[player(20.0, 0.0)], &|_| true));

    assert!(jay::has_band(64.0, 80.0, 0.3));
    assert_eq!(jay::cruise_low(64.0, 80.0, 0.3), 65.5);
    assert!((jay::cruise_high(64.0, 80.0, 0.3) - 76.0).abs() < 1e-9);
    assert!(jay::cruise_low(64.0, 66.0, 0.3).is_nan());
    assert_eq!(jay::sweep_points(1.0), 5);
    assert!(jay::glides(Vec3::new(1.0, -0.5, 0.0), 0.25) && !jay::glides(Vec3::new(1.0, 0.1, 0.0), 0.25));
    assert_eq!(jay::yaw_of(0.0, 1.0), 0.0);
    assert!(jay::caching_season(Some(SubSeason::MID_AUTUMN)) && !jay::caching_season(None));
    assert_eq!(jay::state(jay::FlightKind::GROUND, false, true, false, false, Action::EAT), State::CACHING);
    assert_eq!(jay::state(jay::FlightKind::GLIDE, true, false, false, true, Action::NONE), State::FLEEING);
    assert_eq!(jay::hidden_bones(false), jay::ACORN);

    // A crown: a trunk to y 70, leaves from 69 to 72 around it; a lower leaf block at 66 under the crown.
    let mut w = Mock::of(OAK_HORNBEAM_FOREST);
    for y in GROUND..GROUND + 7 {
        w.set([0, y, 0], log(LogOrientation::Upright));
    }
    for dx in -2..=2 {
        for dz in -2..=2 {
            for y in GROUND + 5..GROUND + 9 {
                if dx != 0 || dz != 0 {
                    w.set([dx, y, dz], leaves());
                }
            }
        }
    }
    w.set([1, GROUND + 2, 0], leaves());
    let p = jay::perch(&w, 1, 0, 0.4, 0.3, &mut fixed(0.0)).unwrap();
    assert_eq!(p, jay::Perch { feet: Vec3::new(1.5, GROUND as f64 + 3.0, 0.5), branch: false, under_crown: true });
    assert_eq!(jay::local_canopy(&w, 0.5, 0.5), GROUND + 9);
    assert!(jay::perch(&w, 10, 10, 0.4, 0.3, &mut fixed(0.0)).is_none(), "no perch in an open column");
    let g = jay::ground_spot(&w, at(0.5, 0.5), Some(at(-5.0, 0.5)), 3, 5, &mut fixed(0.5)).unwrap();
    assert!(g.x > 0.5, "on the far side from the threat");
    assert_eq!(jay::home_away(at(0.0, 0.0), at(0.0, 0.0)), None);
}

// ------------------------------------------------------------------ the fauna report

fn snapshot(key: &str, category: MobCategory, x: f64, animal: Option<ModAnimal>) -> EntitySnapshot {
    EntitySnapshot { type_key: key.to_owned(), category, pos: at(x, 0.0), alive: true, animal }
}

fn deer_snap(x: f64, state: State, herd: i64) -> EntitySnapshot {
    let looks = vec!["summer_coat".to_owned()];
    snapshot("entity.polishforests.roe_deer", MobCategory::CREATURE, x, Some(ModAnimal { state, herd_id: AnimalId(0, herd), looks }))
}

fn keys_of(replies: &[Reply]) -> Vec<String> {
    replies.iter().flat_map(|r| r.msg.keys().into_iter().map(str::to_owned)).collect()
}

#[test]
fn fauna_report_and_keys() {
    for k in report::keys() {
        assert!(lang().contains_key(&k), "{k} is not in en_us.json");
    }
    assert_eq!(report::parse_radius("/polishforests fauna"), Ok(64));
    assert_eq!(report::parse_radius("polishforests fauna 100"), Ok(100));
    assert!(matches!(report::parse_radius("polishforests fauna 0"), Err(Msg::Translate { key, .. }) if key == "argument.integer.low"));
    assert!(matches!(report::parse_radius("polishforests fauna 257"), Err(Msg::Translate { key, .. }) if key == "argument.integer.big"));
    assert!(report::parse_radius("polishforests fauna x").is_err());
    assert!(report::usage().iter().all(|u| u.1 == 2));

    let boar_look = vec!["sow".to_owned()];
    let mobs = vec![
        snapshot("entity.minecraft.cow", MobCategory::CREATURE, 3.0, None),
        deer_snap(1.0, State::FLEEING, 1),
        snapshot("entity.minecraft.zombie", MobCategory::MONSTER, 2.0, None),
        deer_snap(2.0, State::GRAZING, 1),
        deer_snap(4.0, State::GRAZING, 9),
        snapshot(
            "entity.polishforests.wild_boar",
            MobCategory::CREATURE,
            5.0,
            Some(ModAnimal { state: State::RESTING, herd_id: AnimalId(0, 3), looks: boar_look }),
        ),
        deer_snap(500.0, State::GRAZING, 1),
    ];
    let c = report::census(&mobs, at(0.0, 0.0), 64);
    assert_eq!(c.total, 5);
    let keys: Vec<&str> = c.lines.iter().map(|l| l.type_key.as_str()).collect();
    assert_eq!(keys, vec!["entity.polishforests.roe_deer", "entity.polishforests.wild_boar", "entity.minecraft.cow"]);
    let deer_line = &c.lines[0];
    assert_eq!(deer_line.count, 3);
    let states: Vec<State> = deer_line.states.iter().map(|s| s.0).collect();
    assert_eq!(states, State::ALL.iter().copied().filter(|s| states.contains(s)).collect::<Vec<_>>(), "in State order");
    assert_eq!(deer_line.group_sizes(), vec![2, 1]);

    let replies = report::report(&c, 64, false);
    assert_eq!(replies.len(), 1 + 2 * 2 + 1 + 1);
    assert_eq!(replies[0].msg, Msg::tr("polishforests.command.fauna", vec![Msg::lit("64"), Msg::lit("5")]).colored(GOLD));
    assert!(matches!(&replies[1].msg, Msg::Colored(_, c) if *c == GREEN));
    assert!(matches!(&replies[2].msg, Msg::Colored(m, 0x00AA00)
        if matches!(&**m, Msg::Translate { args, .. } if args[1] == Msg::lit("2, 1"))));
    for k in keys_of(&replies) {
        assert!(lang().contains_key(&k) || k.starts_with("entity.minecraft."), "{k} is not in en_us.json");
    }
    let empty = report::report(&report::census(&[], at(0.0, 0.0), 10), 10, true);
    assert_eq!(empty.len(), 1);
    assert_eq!(keys_of(&empty), vec!["polishforests.command.fauna_none"]);
}

/// An alder carr with a pond 4 blocks east of every eighth column: the lattice of the frog spawner is wet all over.
fn frog_carr() -> Mock {
    let mut w = Mock::of(ALDER_CARR);
    for x in (-64..=64).step_by(8) {
        for z in (-64..=64).step_by(8) {
            w.set([x + 4, GROUND - 1, z], water());
        }
    }
    w
}

#[test]
fn the_frog_spawner_fills_a_wet_forest_and_clears_far_frogs() {
    use frog::{FrogBody, FrogCommand, FrogLive, FrogPlayer};
    let w = frog_carr();
    let player = FrogPlayer { pos: Vec3::new(0.5, GROUND as f64, 0.5), spectator: false };
    let mut live = FrogLive::new(7);
    let mut frogs: Vec<FrogBody> = Vec::new();
    let mut next = 1;
    for _ in 0..40 {
        for c in live.round(&w, &|_, _, _| true, &[player], &frogs, SubSeason::MID_SPRING, true) {
            match c {
                FrogCommand::Spawn(s) => {
                    let d = ((s.at.x - 0.5).powi(2) + (s.at.z - 0.5).powi(2)).sqrt();
                    assert!((frog::SPAWN_MIN as f64 - 3.0..=frog::SPAWN_MAX as f64 + 3.0).contains(&d), "{d} blocks away");
                    assert_eq!(s.at.y, GROUND as f64);
                    frogs.push(FrogBody { id: next, pos: s.at, spawner: true, leashed: false });
                    next += 1;
                }
                FrogCommand::Remove { .. } => panic!("no frog is far"),
            }
        }
    }
    // The target of a wet hectare is the cap near a player, and it is kept.
    assert_eq!(frogs.len(), frog::MAX_NEAR as usize);
    // Frogs of any variant count; a spectator, the winter and the switches bring none.
    let wild: Vec<FrogBody> = frogs.iter().map(|f| FrogBody { spawner: false, ..*f }).collect();
    assert!(live.round(&w, &|_, _, _| true, &[player], &wild, SubSeason::MID_SPRING, true).is_empty());
    let ghost = FrogPlayer { spectator: true, ..player };
    assert!(live.round(&w, &|_, _, _| true, &[ghost], &[], SubSeason::MID_SPRING, true).is_empty());
    assert!(live.round(&w, &|_, _, _| true, &[player], &[], SubSeason::MID_WINTER, true).is_empty());
    assert!(live.round(&w, &|_, _, _| true, &[player], &[], SubSeason::MID_SPRING, false).is_empty());
    assert!(live.round(&w, &|_, _, _| false, &[player], &[], SubSeason::MID_SPRING, true).is_empty());
    live.set_options("forest_fauna = false\n");
    assert!(live.round(&w, &|_, _, _| true, &[player], &[], SubSeason::MID_SPRING, true).is_empty());
    // Far from every player (a spectator counts) the frogs of the spawner go, also in winter; the others stay.
    let far = Vec3::new(300.5, GROUND as f64, 0.5);
    let loaded = [
        FrogBody { id: 1, pos: far, spawner: true, leashed: false },
        FrogBody { id: 2, pos: far, spawner: false, leashed: false },
        FrogBody { id: 3, pos: far, spawner: true, leashed: true },
        FrogBody { id: 4, pos: Vec3::new(20.5, GROUND as f64, 0.5), spawner: true, leashed: false },
    ];
    assert_eq!(live.round(&w, &|_, _, _| true, &[ghost], &loaded, SubSeason::MID_WINTER, true), vec![FrogCommand::Remove { id: 1 }]);
    assert!(live.round(&w, &|_, _, _| true, &[], &loaded, SubSeason::MID_SPRING, true).is_empty());
}

#[test]
fn a_common_frog_is_told_by_its_name_and_croaks_by_its_own_clock() {
    assert!(frog::is_common(Some(frog::MARK)) && frog::is_common(Some(frog::SPAWNER_MARK)));
    assert!(!frog::is_common(Some("Kermit")) && !frog::is_common(None));
    assert!(frog::of_spawner(Some(frog::SPAWNER_MARK)) && !frog::of_spawner(Some(frog::MARK)));
    // The name is one of the mod's (hidden, not a player's to change) and no animal with a mind.
    assert!(pf_horizon_place::fauna::body::is_ours(Some(frog::MARK)));
    assert_eq!(pf_horizon_place::fauna::body::species_of(frog::MARK), None);
    // `Mob.baseTick`: the roll against the clock, the interval after a call.
    let after_a_tick = frog::HELD_CLOCK + 1;
    assert!(frog::ticked(after_a_tick) && !frog::ticked(frog::HELD_CLOCK));
    let mut own = 0;
    assert!(!frog::croak_due(&mut own, after_a_tick, 0));
    assert!(frog::croak_due(&mut own, after_a_tick, 0));
    assert_eq!(own, -frog::AMBIENT_INTERVAL);
    let calls = (0..2000).filter(|_| frog::croak_due(&mut own, after_a_tick, 500)).count();
    assert_eq!(calls, 2000 / (frog::AMBIENT_INTERVAL as usize + 502));
    // A blow sets the clock back.
    let mut own = 900;
    assert!(!frog::croak_due(&mut own, -frog::AMBIENT_INTERVAL, 0));
    assert_eq!(own, -frog::AMBIENT_INTERVAL + 1);
}
