//! The wild boar (Java `entity/wildboar/WildBoar`, `BoarRooting`, `WarnCharge`; step FA3).
//!
//! **Look.** A boar (adult male: dark, tusks), a sow (warmer brown, no tusks shown) or a young one (striped, vanilla's
//! baby scale). Textures `textures/entity/wild_boar/<boar|sow|piglet>.png` ([`variant`]); the tusk bones of a sow and
//! a young one are hidden ([`hidden_bones`]).
//!
//! **Life.** Crepuscular and nocturnal (its profile's schedule): it rests by day in a thicket bed, feeds from the
//! evening through the night. In the habitats of [`ROOTING`] a feeding boar roots ([`RootingTimer`], [`dig`]): once
//! per bout, with [`PATCH_CHANCE`], a patch of [`PATCH_MIN`]-[`PATCH_MAX`] neighbouring grass blocks becomes coarse
//! dirt ([`COARSE_SHARE`]) or rooted dirt, the plants on them removed without drops; in the wet forests of
//! [`WALLOWING`] a rest may be in a wallow by the water where, with [`MUD_CHANCE`], one grass or dirt block becomes mud
//! ([`wallow`]). Every block change needs [`super::spawn::rooting`] (the game rule `polishforests:boar_rooting` and
//! vanilla's `mob_griefing`); with it off the boar still roots and wallows, but nothing changes. The sows and their
//! young live in sounders of 3-8 led by the oldest sow; the adult males live alone ([`herds`]). A sounder flees in
//! single file behind its leader, with a snort that raises a [`AlarmKind::SNORT`] alarm. From March to June a sow with
//! her young near holds her ground ([`BoarState::holds_ground`]): a player within [`WARN_DISTANCE`] blocks gets a
//! warning charge that stops short of him ([`WarnCharge`]); the boar has no attack at all (C6).

use super::alarm::{AlarmKind, ForestAlarm};
use super::flee::Player;
use super::random::FaunaRandom;
use super::routine::LEADER_REACH;
use super::world::{standable, Block, BlockKind, FaunaWorld, Fluid};
use super::{Action, AnimalId, SubSeason, Vec3};
use pf_core::habitat::HabitatBiome;
use pf_core::habitat::HabitatBiome::*;

pub const BOAR: &str = "boar";
pub const SOW: &str = "sow";
pub const PIGLET: &str = "piglet";
pub const TUSKS: &str = "tusk_left,tusk_right";
/// Speed above which a moving boar runs instead of walking (blocks per tick, horizontal).
pub const RUN_SPEED: f64 = 0.12;
/// Distance (blocks) of a player at which a sow that holds her ground charges (instead of the flight distance).
pub const WARN_DISTANCE: f32 = 10.0;
/// Ticks between two warnings of one sow.
pub const WARN_COOLDOWN: i64 = 600;
/// Radius (blocks) within which her young make a sow hold her ground: twice the reach of a group.
pub const YOUNG_NEAR: f64 = 2.0 * LEADER_REACH as f64;
/// The sub-seasons in which a sow with young holds her ground (March to June).
pub const WARN_SEASONS: &[SubSeason] = &[SubSeason::EARLY_SPRING, SubSeason::MID_SPRING, SubSeason::LATE_SPRING, SubSeason::EARLY_SUMMER];
/// Ticks between two snorts with an alarm of one boar.
pub const SNORT_COOLDOWN: i64 = 60;
/// Radius (blocks) and strength of the alarm of a snort: its neighbours flee within about 9 blocks.
pub const SNORT_RADIUS: f64 = 24.0;
pub const SNORT_STRENGTH: f32 = 0.8;
pub const SNORT_SOUND: &str = "polishforests:entity.wild_boar.snort";
pub const GRUNT_SOUND: &str = "polishforests:entity.wild_boar.grunt";
/// Ticks between the contact grunts on average (`getAmbientSoundInterval`).
pub const GRUNT_INTERVAL: i32 = 300;
/// Share of the boars from a spawn egg or a command that are males (the spawners decide the sex of their groups).
pub const EGG_MALE: f32 = 0.3;

// ------------------------------------------------------------------ look

/// The texture variant of a sex and age.
pub fn variant(male: bool, young: bool) -> &'static str {
    if young {
        PIGLET
    } else if male {
        BOAR
    } else {
        SOW
    }
}

/// Every texture variant of the wild boar.
pub fn variants() -> [&'static str; 3] {
    [BOAR, SOW, PIGLET]
}

/// The bones the renderer hides: the tusks of a sow and a young one.
pub fn hidden_bones(male: bool, young: bool) -> &'static str {
    if male && !young { "" } else { TUSKS }
}

/// The look keys of the fauna report (`polishforests.fauna.look.<key>`).
pub fn looks(male: bool, young: bool) -> Vec<&'static str> {
    if young {
        vec!["young"]
    } else if male {
        vec!["boar_male"]
    } else {
        vec!["sow"]
    }
}

/// `WildBoar.animate` with `Display.AUTO`: run or walk while moving, else the animation of the action
/// (`tools/fauna/animations.py`, `boar_animations`).
pub fn animation(moving: bool, horizontal_speed: f64, action: Action) -> &'static str {
    if moving {
        return if horizontal_speed > RUN_SPEED { "move.run" } else { "move.walk" };
    }
    match action {
        Action::EAT => "misc.eat",
        Action::REST => "misc.rest",
        Action::ALERT => "misc.alert",
        Action::ROOT => "misc.root",
        Action::WALLOW => "misc.wallow",
        Action::NONE => "misc.idle",
    }
}

// ------------------------------------------------------------------ the animal

/// The adult male lives alone; the sows, the yearlings and the young live in sounders.
pub fn herds(male: bool, baby: bool) -> bool {
    !male || baby
}

/// The rank in a sounder (the oldest sow leads); a young one ranks below every grown animal.
pub fn seniority(saved: i32, baby: bool) -> i32 {
    if baby { -1 } else { saved }
}

/// Only a grown sow mothers the young.
pub fn can_mother(male: bool, baby: bool) -> bool {
    !baby && !male
}

/// `WildBoar.finalizeSpawn` with the boar's own random: (male, seniority 0-9).
pub fn finalize_spawn(r: &mut dyn FaunaRandom) -> (bool, i32) {
    let male = r.next_float() < EGG_MALE;
    (male, r.next_int(10))
}

/// The role of a spawned group on a boar after `finalize_spawn` (`becomeSolitary`: a male; `becomeHerdLeader`: a sow
/// of rank 10-19, a draw of the boar's random; `becomeMember`/`becomeMother`: a sow; a young one keeps its draws and
/// becomes a baby). Returns (male, seniority).
pub fn apply_role(role: super::spawn::Role, male: bool, seniority: i32, r: &mut dyn FaunaRandom) -> (bool, i32) {
    use super::spawn::Role;
    match role {
        Role::Solitary => (true, seniority),
        Role::Leader => (false, 10 + r.next_int(10)),
        Role::Member => (false, seniority),
        Role::Young { .. } => (male, seniority),
    }
}

/// The state of one boar (not saved but `male` and `seniority`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BoarState {
    pub male: bool,
    pub seniority: i32,
    /// The sub-season of its last calendar tick.
    pub sub_season: Option<SubSeason>,
    /// One of her young within [`YOUNG_NEAR`] (updated every 20 ticks, [`young_near`]).
    pub young_near: bool,
    /// The warning charge runs.
    pub warning: bool,
    pub last_warn: Option<i64>,
}

impl BoarState {
    /// `holdsGround`: a grown sow with her young near, March to June, at least [`WARN_COOLDOWN`] ticks after her last
    /// warning.
    pub fn holds_ground(&self, baby: bool, now: i64) -> bool {
        !self.male
            && !baby
            && self.sub_season.is_some_and(|s| WARN_SEASONS.contains(&s))
            && self.young_near
            && self.last_warn.is_none_or(|t| now - t >= WARN_COOLDOWN)
    }

    /// `fleeDistance`: a sow that holds her ground lets a player come to [`WARN_DISTANCE`] blocks.
    pub fn flee_distance(&self, baby: bool, now: i64, base: f32) -> f32 {
        if self.holds_ground(baby, now) { WARN_DISTANCE.min(base) } else { base }
    }
}

/// `WildBoar.fleesAlone`: nobody flees while warning; a young one whose mother holds her ground or warns stays by her
/// (`mother_holds`); a member of a fleeing sounder follows in single file unless farther than twice the reach from its
/// leader (`leader`: whether the leader flees and the float distance to it).
pub fn flees_alone(warning: bool, baby: bool, mother_holds: bool, leader: Option<(bool, f32)>) -> bool {
    if warning || baby && mother_holds {
        return false;
    }
    leader.is_none_or(|(fleeing, d)| !fleeing || d > 2.0 * LEADER_REACH as f32)
}

/// `WildBoar.motherHolds`: the mother is alive, holds her ground or warns, and is within [`YOUNG_NEAR`].
pub fn mother_holds(mother_alive: bool, holds_or_warns: bool, distance: f32) -> bool {
    mother_alive && holds_or_warns && distance as f64 <= YOUNG_NEAR
}

/// A boar near as [`young_near`] sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoarNear {
    pub pos: Vec3,
    pub baby: bool,
    pub alive: bool,
    pub mother: Option<AnimalId>,
}

/// `WildBoar.youngNear` (every 20 ticks, `(tickCount + id) % 20 == 0`, a grown sow only): one of her young within
/// [`YOUNG_NEAR`] blocks.
pub fn young_near(sow: AnimalId, sow_pos: Vec3, others: &[BoarNear]) -> bool {
    others
        .iter()
        .any(|b| b.baby && b.alive && b.mother == Some(sow) && sow_pos.entity_distance(b.pos) as f64 <= YOUNG_NEAR)
}

/// A snort: its pitch (drawn from the boar's random) and, for a snort with an alarm, the alarm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snort {
    pub volume: f32,
    pub pitch: f32,
    pub alarm: Option<ForestAlarm>,
}

/// The snort timer of one boar.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SnortState {
    pub last_snort: Option<i64>,
}

impl SnortState {
    /// `WildBoar.snort(alarm)`: with `alarm` at most once in [`SNORT_COOLDOWN`] ticks (else nothing at all), the sound
    /// and a [`AlarmKind::SNORT`] alarm of radius [`SNORT_RADIUS`]; without, the sound only (the warning charge).
    pub fn snort(&mut self, alarm: bool, now: i64, baby: bool, pos: Vec3, entity_id: i32, r: &mut dyn FaunaRandom) -> Option<Snort> {
        if alarm && self.last_snort.is_some_and(|t| now - t < SNORT_COOLDOWN) {
            return None;
        }
        let pitch = (if baby { 1.35 } else { 0.95 }) + r.next_float() * 0.1;
        let alarm = alarm.then(|| {
            self.last_snort = Some(now);
            ForestAlarm { source: pos, radius: SNORT_RADIUS, strength: SNORT_STRENGTH, kind: AlarmKind::SNORT, cause: Some(entity_id) }
        });
        Some(Snort { volume: 1.5, pitch, alarm })
    }
}

/// `WildBoar.onFlightStart`: a new flight (not one from another animal's warning) of a grown boar starts with a snort
/// and its alarm; a leader puts its sounder in single file ([`super::herd::form_file`]; the second value).
pub fn on_flight_start(
    snort: &mut SnortState,
    warns: bool,
    baby: bool,
    herd_leader: bool,
    now: i64,
    pos: Vec3,
    entity_id: i32,
    r: &mut dyn FaunaRandom,
) -> (Option<Snort>, bool) {
    let s = if warns && !baby { snort.snort(true, now, baby, pos, entity_id, r) } else { None };
    (s, herd_leader)
}

// ------------------------------------------------------------------ rooting and wallows (BoarRooting)

pub const PATCH_CHANCE: f32 = 0.5;
pub const PATCH_MIN: i32 = 2;
pub const PATCH_MAX: i32 = 4;
pub const COARSE_SHARE: f32 = 0.6;
/// Ticks of a rooting bout before the patch is dug (drawn between these).
pub const DIG_MIN: i32 = 40;
pub const DIG_MAX: i32 = 120;
pub const WALLOW_CHANCE: f32 = 0.4;
pub const WALLOW_RADIUS: i32 = 16;
pub const MUD_CHANCE: f32 = 0.25;
/// The habitats where a feeding boar roots up the ground.
pub const ROOTING: &[HabitatBiome] = &[
    OAK_HORNBEAM_FOREST,
    LOWLAND_BEECH_FOREST,
    MONTANE_BEECH_FOREST,
    UPLAND_FIR_FOREST,
    MIXED_FOREST,
    ASH_ALDER_FOREST,
    ELM_ASH_FOREST,
    WILLOW_POPLAR_FOREST,
];
/// The habitats where a resting boar may go to a wallow.
pub const WALLOWING: &[HabitatBiome] = &[ALDER_CARR, ASH_ALDER_FOREST, ELM_ASH_FOREST, WILLOW_POPLAR_FOREST, GRAY_ALDER_FOREST];

/// `BoarRooting.rootsAt`: whether a boar roots (rather than grazes) in the habitat at its column.
pub fn roots_at(surface: Option<HabitatBiome>) -> bool {
    surface.is_some_and(|b| ROOTING.contains(&b))
}

/// `BoarRooting.wallowsAt`: whether a resting boar may look for a wallow in the habitat at its column.
pub fn wallows_at(surface: Option<HabitatBiome>) -> bool {
    surface.is_some_and(|b| WALLOWING.contains(&b))
}

/// `BoarRooting.uprootable`: the block on a grass block lets a boar root there: air, or a plant or a snow layer without
/// a fluid; never a sapling, leaves or a climber (the hop, a vine on a trunk), never a solid block.
pub fn uprootable(b: &Block) -> bool {
    if b.is_air() {
        return true;
    }
    if b.has_fluid() || b.sapling || b.leaves || b.climbable {
        return false;
    }
    b.replaceable || b.kind == BlockKind::SnowLayer
}

/// `BoarRooting.groundAt`: the grass block a boar can root at a feet position (the block under it, or one block up or
/// down) with an uprootable block above, or `None`.
pub fn ground_at(w: &dyn FaunaWorld, feet: [i32; 3]) -> Option<[i32; 3]> {
    for dy in [0, 1, -1] {
        let g = [feet[0], feet[1] - 1 + dy, feet[2]];
        if w.block(g[0], g[1], g[2]).kind == BlockKind::GrassBlock && uprootable(&w.block(g[0], g[1] + 1, g[2])) {
            return Some(g);
        }
    }
    None
}

/// One block of a rooted patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rooted {
    /// The grass block that becomes `new`.
    pub ground: [i32; 3],
    /// `CoarseDirt` or `RootedDirt`.
    pub new: BlockKind,
    /// The block above is not air: it is destroyed without drops first (a double plant whole).
    pub clear_above: bool,
}

/// What a rooting attempt did (`BoarRooting.dig`).
#[derive(Clone, Debug, PartialEq)]
pub enum DigOutcome {
    /// Not in a habitat of [`ROOTING`].
    NotHere,
    /// The rules are off ([`super::spawn::rooting`]): nothing changes (Java counts it).
    Refused,
    /// Fewer than [`PATCH_MIN`] grass blocks at hand.
    Bare,
    /// The patch, in the order the blocks change.
    Patch(Vec<Rooted>),
}

/// `BoarRooting.dig`: the patch of a rooting bout around the feet (see the module comment), grown from the feet over
/// neighbouring grass blocks (north, east, south, west of the block above each, one block up or down), drawn with the
/// boar's random.
pub fn dig(w: &dyn FaunaWorld, feet: [i32; 3], r: &mut dyn FaunaRandom, rules: bool) -> DigOutcome {
    if !roots_at(super::world::surface(w, feet[0], feet[2])) {
        return DigOutcome::NotHere;
    }
    if !rules {
        return DigOutcome::Refused;
    }
    let want = (PATCH_MIN + r.next_int(PATCH_MAX - PATCH_MIN + 1)) as usize;
    let mut patch: Vec<[i32; 3]> = Vec::new();
    let mut open: Vec<[i32; 3]> = vec![feet];
    while !open.is_empty() && patch.len() < want {
        let at = open.remove(r.next_int(open.len() as i32) as usize);
        let Some(g) = ground_at(w, at) else { continue };
        if patch.contains(&g) {
            continue;
        }
        patch.push(g);
        for [dx, dz] in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
            open.push([g[0] + dx, g[1] + 1, g[2] + dz]);
        }
    }
    if patch.len() < PATCH_MIN as usize {
        return DigOutcome::Bare;
    }
    DigOutcome::Patch(
        patch
            .into_iter()
            .map(|g| {
                let clear_above = !w.block(g[0], g[1] + 1, g[2]).is_air();
                let new = if r.next_float() < COARSE_SHARE { BlockKind::CoarseDirt } else { BlockKind::RootedDirt };
                Rooted { ground: g, new, clear_above }
            })
            .collect(),
    )
}

/// `BoarRooting.waterNext`: a water block next to a ground block (north, east, south, west; at its height or one block
/// up), or `None`.
pub fn water_next(w: &dyn FaunaWorld, ground: [i32; 3]) -> Option<[i32; 3]> {
    for [dx, dz] in [[0, -1], [1, 0], [0, 1], [-1, 0]] {
        for dy in 0..=1 {
            let p = [ground[0] + dx, ground[1] + dy, ground[2] + dz];
            if w.block(p[0], p[1], p[2]).fluid == Fluid::Water {
                return Some(p);
            }
        }
    }
    None
}

/// `BoarRooting.wallowSpot`: a column within [`WALLOW_RADIUS`] blocks where a boar can lie on dry ground next to water
/// (12 tries), or `None`.
pub fn wallow_spot(w: &dyn FaunaWorld, around: [i32; 3], r: &mut dyn FaunaRandom) -> Option<Vec3> {
    for _ in 0..12 {
        let x = around[0] + r.next_int(2 * WALLOW_RADIUS + 1) - WALLOW_RADIUS;
        let z = around[2] + r.next_int(2 * WALLOW_RADIUS + 1) - WALLOW_RADIUS;
        if !w.loaded(x, z) {
            continue;
        }
        let feet = [x, w.ground_y(x, z), z];
        if (feet[1] - around[1]).abs() > 6 || !standable(w, feet) {
            continue;
        }
        if water_next(w, [x, feet[1] - 1, z]).is_some() {
            return Some(Vec3::bottom_center(x, feet[1], z));
        }
    }
    None
}

/// What a wallow did (`BoarRooting.wallow`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WallowOutcome {
    /// No water next to the ground, or the mud chance failed.
    Nothing,
    /// The ground or the block above it does not take mud (a sapling, a climber, a trunk; not grass or dirt).
    Kept,
    /// The rules are off: nothing changes (Java counts it).
    Refused,
    /// The ground block becomes `minecraft:mud` (the plant above destroyed without drops first).
    Mud([i32; 3]),
}

impl WallowOutcome {
    pub fn mud(self) -> Option<[i32; 3]> {
        match self {
            WallowOutcome::Mud(p) => Some(p),
            _ => None,
        }
    }
}

/// `BoarRooting.wallow`: a boar lies down in a wallow at its feet; with [`MUD_CHANCE`] (one draw of the boar's random,
/// only when water is next to the ground) the grass or dirt block under it becomes mud.
pub fn wallow(w: &dyn FaunaWorld, feet: [i32; 3], r: &mut dyn FaunaRandom, rules: bool) -> WallowOutcome {
    let ground = [feet[0], feet[1] - 1, feet[2]];
    if water_next(w, ground).is_none() || r.next_float() >= MUD_CHANCE {
        return WallowOutcome::Nothing;
    }
    let state = w.block(ground[0], ground[1], ground[2]);
    if !uprootable(&w.block(feet[0], feet[1], feet[2])) {
        return WallowOutcome::Kept;
    }
    if !matches!(state.kind, BlockKind::GrassBlock | BlockKind::Dirt | BlockKind::CoarseDirt | BlockKind::RootedDirt) {
        return WallowOutcome::Kept;
    }
    if !rules {
        return WallowOutcome::Refused;
    }
    WallowOutcome::Mud(ground)
}

/// The rooting timer of a boar (`WildBoar.onServerTick`, the fields `rootTimer` and `rootDug`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RootingTimer {
    pub timer: i32,
    pub dug: bool,
}

impl Default for RootingTimer {
    fn default() -> Self {
        RootingTimer { timer: -1, dug: false }
    }
}

impl RootingTimer {
    /// A feeding bout settles: the timer starts anew.
    pub fn reset(&mut self) {
        self.timer = -1;
        self.dug = false;
    }

    /// One server tick of a grown boar with the action `ROOT` (`rooting`): the dig time is drawn
    /// ([`DIG_MIN`]-[`DIG_MAX`]) at the first tick, counted down, and at 0 the patch is dug once with
    /// [`PATCH_CHANCE`]. Returns true when the game side calls [`dig`] now (with the boar's random, right after).
    pub fn tick(&mut self, rooting: bool, baby: bool, r: &mut dyn FaunaRandom) -> bool {
        if !rooting || baby {
            return false;
        }
        if self.timer < 0 && !self.dug {
            self.timer = DIG_MIN + r.next_int(DIG_MAX - DIG_MIN + 1);
        } else if self.timer > 0 {
            self.timer -= 1;
        } else if self.timer == 0 && !self.dug {
            self.dug = true;
            self.timer = -1;
            return r.next_float() < PATCH_CHANCE;
        }
        false
    }
}

// ------------------------------------------------------------------ the warning charge (WarnCharge)

pub const CHARGE_SPEED: f32 = 2.2;
/// How far short of the player the charge aims (blocks).
pub const STOP_SHORT: f64 = 2.5;
/// Distance (blocks) at which the charge stops at the latest.
pub const STOP_AT: f64 = 3.0;
pub const CHARGE_TICKS: i64 = 40;
pub const STAND_TICKS: i64 = 25;

/// `WarnCharge.nearestPlayer`: the nearest player (alive, not a spectator) closer than `within` blocks.
pub fn nearest_player(pos: Vec3, players: &[Player], within: f64) -> Option<usize> {
    let mut best = None;
    let mut best_dist = within;
    for (i, p) in players.iter().enumerate() {
        if p.spectator || !p.alive {
            continue;
        }
        let d = pos.entity_distance(p.pos) as f64;
        if d < best_dist {
            best = Some(i);
            best_dist = d;
        }
    }
    best
}

/// The point the charge aims at: [`STOP_SHORT`] blocks short of the player on the boar's side (the boar's own
/// position when it stands on the player).
pub fn charge_point(boar: Vec3, player: Vec3) -> Vec3 {
    let flat = Vec3::new(boar.x - player.x, 0.0, boar.z - player.z);
    if flat.length_sqr() < 1.0e-6 { boar } else { player.add(flat.normalize().scale(STOP_SHORT)) }
}

/// What the warning charge asks of the game in a tick.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ChargeStep {
    /// Set this walk target (speed [`CHARGE_SPEED`]).
    pub aim: Option<Vec3>,
    /// The charge stops: clear the walk target, stop the navigation, set the action `ALERT` and snort without an alarm.
    pub stand: bool,
    /// Look at the player (while standing).
    pub look_at: Option<Vec3>,
}

/// The warning of a sow with young (`WarnCharge`): she charges at the player with a snort, stops [`STOP_SHORT`] blocks
/// short of him (at [`STOP_AT`] at the latest, after [`CHARGE_TICKS`] at the longest), stands [`STAND_TICKS`] ticks
/// alert and snorting, then flees as usual. No damage. The behaviour runs at most `CHARGE_TICKS + STAND_TICKS + 5`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct WarnCharge {
    /// The entity id of the player warned.
    pub target: Option<i32>,
    pub standing: bool,
    pub phase_end: i64,
}

impl WarnCharge {
    /// `checkExtraStartConditions`: a sow that holds her ground and a player within [`WARN_DISTANCE`].
    pub fn start_target(holds_ground: bool, pos: Vec3, players: &[Player]) -> Option<usize> {
        if !holds_ground { None } else { nearest_player(pos, players, WARN_DISTANCE as f64) }
    }

    /// `start`: the warning begins (the boar's `warning` on, a snort without an alarm) and the first aim.
    pub fn start(&mut self, now: i64, boar: Vec3, player: &Player) -> ChargeStep {
        self.target = Some(player.entity_id);
        self.standing = false;
        self.phase_end = now + CHARGE_TICKS;
        ChargeStep { aim: Some(charge_point(boar, player.pos)), stand: false, look_at: None }
    }

    /// `shouldKeepRunning`: the player still there (alive, not a spectator, in the level), and the stand not over.
    pub fn keep_running(&self, now: i64, player: Option<&Player>) -> bool {
        player.is_some_and(|p| p.alive && !p.spectator) && (!self.standing || now < self.phase_end)
    }

    /// `tick`: while charging, stand at [`STOP_AT`] or when the time is up, else re-aim every 5 ticks; while standing,
    /// look at the player.
    pub fn tick(&mut self, now: i64, boar: Vec3, player: &Player) -> ChargeStep {
        let mut step = ChargeStep::default();
        if !self.standing {
            if boar.entity_distance(player.pos) as f64 <= STOP_AT || now >= self.phase_end {
                self.standing = true;
                self.phase_end = now + STAND_TICKS;
                step.stand = true;
            } else if now % 5 == 0 {
                step.aim = Some(charge_point(boar, player.pos));
            }
        }
        if self.standing {
            step.look_at = Some(player.pos);
        }
        step
    }

    /// `stop`: the warning ends (`warning` off, `last_warn = now`, an `ALERT` action cleared, the walk target cleared).
    pub fn stop(&mut self, state: &mut BoarState, now: i64, action: Action) -> Action {
        state.warning = false;
        state.last_warn = Some(now);
        self.target = None;
        if action == Action::ALERT { Action::NONE } else { action }
    }
}
