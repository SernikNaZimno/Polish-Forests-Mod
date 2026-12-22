//! The Eurasian jay (Java `entity/jay/EurasianJay`, `JayMind`, `JayGeometry`, `JaySpace`; step FA6).
//!
//! **Look.** One texture ([`VARIANT`]); the acorn in its bill (bone [`ACORN`]) shows only while it carries one to hide.
//! Drawn at [`MODEL_SCALE`]. No fall damage.
//!
//! **Life** ([`JayMind`]): diurnal ([`super::rhythm::JAY_DAY`]); bouts of feeding (on the ground, [`GROUND_FEED`] of
//! them, or gleaning on a perch), resting on a perch and moving to another perch [`MOVE_MIN`]-[`MOVE_MAX`] blocks
//! away. In the autumn ([`caching_season`]) in the oak forests ([`acorn_forest`]) [`CACHE_SHARE`] of its feeding bouts
//! pick up an acorn, fly [`CACHE_MIN`]-[`CACHE_MAX`] blocks and hide it in the ground (no block changes). A running
//! player it sees within [`ALARM_RANGE`] blocks makes it screech ([`JayMind::screech`]) with a
//! [`super::alarm::AlarmKind::JAY_BIRD`] alarm the deer and the boars hear. It flies from a threat to a perch
//! [`FLEE_MIN`]-[`FLEE_MAX`] blocks away on the far side, then watches.
//!
//! **Flight geometry.** The cruise band under the canopy ([`cruise_low`], [`cruise_high`]), the canopy ceiling of a
//! planned leg ([`planned_under`], [`above_share`]), the sweep points ([`sweep_points`]), the steering ([`steer`]),
//! the perches ([`perch`], [`perches_near`]) and their approach points ([`approach`]) are pure; the flight itself
//! (`JayFlight`: its route, its legs and the landing) is [`super::jay_flight`], which the body's
//! [`JayBody::fly_to`] starts.

use super::alarm::{AlarmKind, AnimalAlarm, ForestAlarm};
use super::flee::Player;
use super::profile::{Activity, Species};
use super::random::{next_int_between, FaunaRandom};
use super::spawn::place;
use super::world::{surface, Aabb, FaunaWorld};
use super::{Action, State, SubSeason, Vec3};
use pf_core::fdlibm;
use pf_core::habitat::HabitatBiome;
use pf_core::habitat::HabitatBiome::*;
use pf_core::jmath::{self, floor_int};

pub const VARIANT: &str = "adult";
pub const ACORN: &str = "food_acorn";
/// Speed above which a jay on the ground hops (blocks per tick, horizontal).
pub const HOP_SPEED: f64 = 0.02;
/// Ticks between its own calls on average (`getAmbientSoundInterval`; the screech without an alarm, volume 1.6).
pub const CALL_INTERVAL: i32 = 1600;
pub const CALL_VOLUME: f32 = 1.6;
pub const SCREECH_SOUND: &str = "polishforests:ambient.forest.jay";
/// The render scale of the model (`EurasianJayRenderer.MODEL_SCALE`; shadow radius 0.15).
pub const MODEL_SCALE: f32 = 0.25;
/// Cruise and flight speed (blocks per tick, `JayFlight`).
pub const CRUISE_SPEED: f64 = 0.30;
pub const FLEE_SPEED: f64 = 0.42;

// ------------------------------------------------------------------ look

/// Every texture variant of the jay.
pub fn variants() -> [&'static str; 1] {
    [VARIANT]
}

/// The bones the renderer hides: the acorn unless it carries one.
pub fn hidden_bones(carrying: bool) -> &'static str {
    if carrying { "" } else { ACORN }
}

/// The kind of its motion (`JayFlight.Kind`, synchronized for the animation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FlightKind {
    GROUND,
    FLY,
    GLIDE,
}

/// Where a flight ends (`JayFlight.Landing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Landing {
    GROUND,
    BRANCH,
    LEAVES,
    AIR,
}

/// `EurasianJay.state`: flying (or fleeing) in the air, caching with an acorn, perched on a perch without an action,
/// else the common state.
pub fn state(flight: FlightKind, fleeing: bool, carrying: bool, perched: bool, moving: bool, action: Action) -> State {
    if flight != FlightKind::GROUND {
        return if fleeing { State::FLEEING } else { State::FLYING };
    }
    if carrying && action == Action::EAT {
        return State::CACHING;
    }
    if perched && action == Action::NONE {
        return State::PERCHED;
    }
    State::of(moving, fleeing, action)
}

/// `EurasianJay.animate` with `Display.AUTO`.
pub fn animation(flight: FlightKind, moving: bool, horizontal_speed: f64, action: Action) -> &'static str {
    match flight {
        FlightKind::FLY => "move.fly",
        FlightKind::GLIDE => "move.glide",
        FlightKind::GROUND if moving && horizontal_speed > HOP_SPEED => "move.hop",
        FlightKind::GROUND => match action {
            Action::EAT => "misc.eat",
            Action::REST => "misc.rest",
            Action::ALERT => "misc.alert",
            _ => "misc.idle",
        },
    }
}

/// The sub-seasons in which jays hide acorns (September to November).
pub fn caching_season(s: Option<SubSeason>) -> bool {
    matches!(s, Some(SubSeason::EARLY_AUTUMN | SubSeason::MID_AUTUMN | SubSeason::LATE_AUTUMN))
}

/// The forests with oaks whose acorns the jay hides.
pub fn acorn_forest(b: Option<HabitatBiome>) -> bool {
    matches!(b, Some(OAK_HORNBEAM_FOREST | MIXED_FOREST | MIXED_PINE_FOREST | ELM_ASH_FOREST))
}

// ------------------------------------------------------------------ geometry (JayGeometry)

pub const LOCAL_RADIUS: i32 = 4;
pub const LOCAL_STEP: i32 = 2;
pub const CLEARANCE: f64 = 1.5;
pub const UNDER_CANOPY: f64 = 0.8;
pub const CRUISE_ABOVE_GROUND: f64 = 12.0;
pub const MIN_CANOPY: f64 = 4.0;
pub const SWEEP_STEP: f64 = 0.25;
pub const BAND_STEP: f64 = 2.0;
pub const CEILING_MARGIN: f64 = 0.3;
pub const PLAN_STEP: f64 = 1.0;
pub const ABOVE_SHARE: f64 = 0.1;

/// Whether a column has a cruise band: a canopy high enough to fly under with the clearance above the ground.
pub fn has_band(ground: f64, local_canopy: f64, height: f32) -> bool {
    local_canopy - ground >= MIN_CANOPY && local_canopy - UNDER_CANOPY - height as f64 >= ground + CLEARANCE
}

/// The lowest feet height of the cruise band over a column (NaN without a band).
pub fn cruise_low(ground: f64, local_canopy: f64, height: f32) -> f64 {
    if has_band(ground, local_canopy, height) { ground + CLEARANCE } else { f64::NAN }
}

/// The highest feet height of the cruise band over a column (NaN without a band).
pub fn cruise_high(ground: f64, local_canopy: f64, height: f32) -> f64 {
    if !has_band(ground, local_canopy, height) {
        return f64::NAN;
    }
    jmath::min(local_canopy - UNDER_CANOPY - height as f64, ground + CRUISE_ABOVE_GROUND)
}

/// Whether feet at `y` are in the band of a column (false without a band).
pub fn in_band(y: f64, ground: f64, local_canopy: f64, height: f32) -> bool {
    has_band(ground, local_canopy, height)
        && y >= cruise_low(ground, local_canopy, height) - 1.0e-6
        && y <= cruise_high(ground, local_canopy, height) + 1.0e-6
}

/// Whether a flight sample is under the canopy: the top of the hitbox below the local canopy top.
pub fn under_canopy(feet_y: f64, height: f32, local_canopy: f64) -> bool {
    feet_y + height as f64 <= local_canopy
}

/// Whether a point of a planned flight lies under the canopy ceiling.
pub fn planned_under(feet_y: f64, height: f32, local_canopy: f64) -> bool {
    feet_y + height as f64 + CEILING_MARGIN <= local_canopy + 1.0e-6
}

/// The number of collision checks of a segment (both ends included).
pub fn sweep_points(length: f64) -> i32 {
    1.max((length / SWEEP_STEP).ceil() as i32) + 1
}

/// The point `k` of `n` sweep points of the segment from a to b.
pub fn sweep_point(a: Vec3, b: Vec3, k: i32, n: i32) -> Vec3 {
    let t = if n <= 1 { 1.0 } else { k as f64 / (n - 1) as f64 };
    a.lerp(b, t)
}

/// The velocity of one tick of the flight towards a waypoint (speed changing by at most `accel` per tick).
pub fn steer(from: Vec3, to: Vec3, current_speed: f64, speed: f64, accel: f64) -> Vec3 {
    let d = to.sub(from);
    let len = d.length();
    if len < 1.0e-6 {
        return Vec3::new(0.0, 0.0, 0.0);
    }
    let s = jmath::max(current_speed - accel, jmath::min(current_speed + accel, speed));
    let s = jmath::min(jmath::max(0.05, s), len);
    d.scale(s / len)
}

/// Whether the flight glides on a leg: a descent steeper than `glide_slope`.
pub fn glides(velocity: Vec3, glide_slope: f64) -> bool {
    let h = velocity.horizontal_length();
    velocity.y < 0.0 && h > 1.0e-6 && -velocity.y / h >= glide_slope
}

/// The yaw (Minecraft degrees) of a horizontal direction.
pub fn yaw_of(dx: f64, dz: f64) -> f32 {
    (jmath::atan2(dz, dx) * (180.0 / std::f64::consts::PI)) as f32 - 90.0
}

// ------------------------------------------------------------------ the forest around it (JaySpace)

pub const PERCH_ABOVE_GROUND: i32 = 2;
pub const PERCH_COVER: f64 = 2.0;
pub const APPROACH_SIDE: f64 = 1.25;
pub const APPROACH_RISE: f64 = 0.35;
pub const APPROACH_DROP: f64 = 1.5;
pub const MAX_SCAN: i32 = 40;

/// The local canopy top around a point: the highest canopy top of the loaded columns on the lattice around it.
pub fn local_canopy(w: &dyn FaunaWorld, x: f64, z: f64) -> i32 {
    let cx = floor_int(x);
    let cz = floor_int(z);
    let mut best = i32::MIN;
    let mut dx = -LOCAL_RADIUS;
    while dx <= LOCAL_RADIUS {
        let mut dz = -LOCAL_RADIUS;
        while dz <= LOCAL_RADIUS {
            let (px, pz) = (cx + dx, cz + dz);
            if w.loaded(px, pz) {
                best = best.max(w.canopy_y(px, pz));
            }
            dz += LOCAL_STEP;
        }
        dx += LOCAL_STEP;
    }
    if best == i32::MIN { w.canopy_y(cx, cz) } else { best }
}

/// Whether the hitbox fits at a point (no collision at all, no fluid, a loaded chunk).
pub fn free(w: &dyn FaunaWorld, feet: Vec3, width: f32, height: f32) -> bool {
    !w.box_blocked(&Aabb::at_feet(feet, width, height), false)
}

/// Whether the hitbox fits at every inner sweep point of the segment from a to b.
pub fn segment_clear(w: &dyn FaunaWorld, a: Vec3, b: Vec3, width: f32, height: f32) -> bool {
    let n = sweep_points(a.distance_to(b));
    (1..n).all(|k| free(w, sweep_point(a, b, k, n), width, height))
}

/// The share of the points of a segment over the canopy ceiling of their place.
pub fn above_share(w: &dyn FaunaWorld, a: Vec3, b: Vec3, height: f32) -> f64 {
    let n = 1.max((a.distance_to(b) / PLAN_STEP).ceil() as i32);
    let above = (1..=n)
        .filter(|&k| {
            let p = a.lerp(b, k as f64 / n as f64);
            !planned_under(p.y, height, local_canopy(w, p.x, p.z) as f64)
        })
        .count();
    above as f64 / n as f64
}

/// Whether feet at a point are in the cruise band of its column.
pub fn in_band_at(w: &dyn FaunaWorld, p: Vec3, height: f32) -> bool {
    let g = w.ground_y(floor_int(p.x), floor_int(p.z));
    in_band(p.y, g as f64, local_canopy(w, p.x, p.z) as f64, height)
}

/// A random feet height in the cruise band of a column (the lower half more often), or NaN without a band.
pub fn cruise_height(w: &dyn FaunaWorld, x: f64, z: f64, height: f32, r: &mut dyn FaunaRandom) -> f64 {
    let g = w.ground_y(floor_int(x), floor_int(z)) as f64;
    let c = local_canopy(w, x, z) as f64;
    let lo = cruise_low(g, c, height);
    let hi = cruise_high(g, c, height);
    if lo.is_nan() || hi < lo {
        return f64::NAN;
    }
    let f = r.next_float() as f64;
    lo + (hi - lo) * f * (0.4 + 0.6 * f)
}

/// A perch: the feet on top of the block, a branch (a log) rather than leaves, under a crown rather than on its edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Perch {
    pub feet: Vec3,
    pub branch: bool,
    pub under_crown: bool,
}

impl Perch {
    pub fn landing(&self) -> Landing {
        if self.branch { Landing::BRANCH } else { Landing::LEAVES }
    }
}

/// `JaySpace.perch`: the perch of a column, scanning down from the local canopy top: the highest one under a crown
/// first, else the highest on the edge of a crown with cover; only perches with a free approach count.
pub fn perch(w: &dyn FaunaWorld, x: i32, z: i32, width: f32, height: f32, r: &mut dyn FaunaRandom) -> Option<Perch> {
    if !w.loaded(x, z) {
        return None;
    }
    let g = w.ground_y(x, z);
    let top = w.canopy_y(x, z);
    let local = local_canopy(w, x as f64 + 0.5, z as f64 + 0.5);
    let start = local.min(g + MAX_SCAN);
    let mut edge: Option<Perch> = None;
    let mut y = start;
    while y >= g + PERCH_ABOVE_GROUND - 1 {
        let b = w.block(x, y, z);
        let cur = y;
        y -= 1;
        if !b.leaves && b.log.is_none() {
            continue;
        }
        let Some(shape_top) = b.collision_top else { continue };
        let feet_y = cur as f64 + shape_top;
        if feet_y < (g + PERCH_ABOVE_GROUND) as f64 {
            break;
        }
        let under = top as f64 > feet_y + 1.0;
        if !under && (edge.is_some() || (local as f64) < feet_y + PERCH_COVER) {
            continue;
        }
        let feet = Vec3::new(x as f64 + 0.5, feet_y, z as f64 + 0.5);
        if !free(w, feet, width, height) || approach(w, feet, false, width, height, r).is_none() {
            continue;
        }
        if under {
            return Some(Perch { feet, branch: !b.leaves, under_crown: true });
        }
        edge = Some(Perch { feet, branch: !b.leaves, under_crown: false });
    }
    edge
}

/// `JaySpace.approach`: the point from which the last short leg lands on a perch (to a side and up, the sides in a
/// random order) or a ground spot (straight above), or `None`.
pub fn approach(w: &dyn FaunaWorld, spot: Vec3, ground: bool, width: f32, height: f32, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    let ok = |a: Vec3| free(w, a, width, height) && segment_clear(w, a, spot, width, height);
    if ground {
        let a = spot.add(Vec3::new(0.0, APPROACH_DROP, 0.0));
        return ok(a).then_some(a);
    }
    let first = r.next_int(8);
    for i in 0..8 {
        let angle = ((first + i) % 8) as f64 * std::f64::consts::PI / 4.0;
        let a = spot.add(Vec3::new(fdlibm::cos(angle) * APPROACH_SIDE, APPROACH_RISE, fdlibm::sin(angle) * APPROACH_SIDE));
        if ok(a) {
            return Some(a);
        }
    }
    None
}

/// The direction of a draw in a ring: any (one draw), or on the far side from `away` (two draws, the first unused).
fn ring_angle(at: Vec3, away: Option<Vec3>, r: &mut dyn FaunaRandom) -> f64 {
    let mut angle = r.next_double() * std::f64::consts::PI * 2.0;
    if let Some(a) = away {
        angle = jmath::atan2(at.z - a.z, at.x - a.x) + (r.next_double() - 0.5) * std::f64::consts::PI * 0.9;
    }
    angle
}

/// `JaySpace.perchesNear`: up to `limit` perches in a ring `min`-`max` blocks around a point from `tries` random
/// columns (on the far side from `away` when given), those under a crown first.
#[allow(clippy::too_many_arguments)]
pub fn perches_near(
    w: &dyn FaunaWorld,
    at: Vec3,
    min: i32,
    max: i32,
    tries: i32,
    limit: usize,
    width: f32,
    height: f32,
    r: &mut dyn FaunaRandom,
    away: Option<Vec3>,
) -> Vec<Perch> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < tries && out.len() < limit {
        let angle = ring_angle(at, away, r);
        let d = min as f64 + r.next_double() * (max - min) as f64;
        let x = floor_int(at.x + fdlibm::cos(angle) * d);
        let z = floor_int(at.z + fdlibm::sin(angle) * d);
        if let Some(p) = perch(w, x, z, width, height, r) {
            out.push(p);
        }
        i += 1;
    }
    out.sort_by_key(|p| !p.under_crown);
    out
}

// ------------------------------------------------------------------ the alarm

pub const ALARM_RANGE: f32 = 24.0;
pub const ALARM_RADIUS: f64 = 32.0;
pub const ALARM_STRENGTH: f32 = 1.0;
pub const SCREECH_COOLDOWN: i64 = 200;
pub const SCREECH_COOLDOWN_MAX: i64 = 400;

/// `watchForRunners`: a running player (sprinting, visible: [`super::alarm::running_threat`]) within [`ALARM_RANGE`]
/// that the jay sees (`sees`: `hasLineOfSight`).
pub fn sees_runner(jay: Vec3, players: &[Player], sees: &dyn Fn(&Player) -> bool) -> bool {
    players.iter().any(|p| super::alarm::running_threat(p) && p.pos.entity_distance(jay) <= ALARM_RANGE && sees(p))
}

/// A jay near the player for [`answer_ambience`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JayNear {
    pub pos: Vec3,
    pub alive: bool,
    pub last_screech: Option<i64>,
    pub can_screech: bool,
}

/// What the ambience's screech for a running player becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbienceAnswer {
    /// No jay within the radius: the ambience screeches itself.
    NoJay,
    /// A jay screeched in the last [`SCREECH_COOLDOWN`] ticks, or all roost or wait: no screech at all.
    Silent,
    /// The jay at this index screeches ([`JayMind::screech`]).
    Screech(usize),
}

/// `JayMind.answerAmbience`: the screech the ambience draws for a running player at `at` is handed to the nearest jay
/// within `radius` blocks (horizontal) that may screech.
pub fn answer_ambience(jays: &[JayNear], at: Vec3, radius: f64, now: i64) -> AmbienceAnswer {
    let r2 = radius * radius;
    let near: Vec<usize> = (0..jays.len())
        .filter(|&i| {
            let (dx, dz) = (jays[i].pos.x - at.x, jays[i].pos.z - at.z);
            jays[i].alive && dx * dx + dz * dz <= r2 && (jays[i].pos.y - at.y).abs() <= 64.0
        })
        .collect();
    if near.is_empty() {
        return AmbienceAnswer::NoJay;
    }
    let mut best = None;
    let mut best_d = f64::MAX;
    for i in near {
        let j = &jays[i];
        if j.last_screech.is_some_and(|t| now - t < SCREECH_COOLDOWN) {
            return AmbienceAnswer::Silent;
        }
        let d = j.pos.distance_sqr(at);
        if j.can_screech && d < best_d {
            best = Some(i);
            best_d = d;
        }
    }
    best.map_or(AmbienceAnswer::Silent, AmbienceAnswer::Screech)
}

/// A screech: the sound (its pitch a draw of the jay's random) and its alarm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screech {
    pub volume: f32,
    pub pitch: f32,
    pub alarm: ForestAlarm,
}

// ------------------------------------------------------------------ the mind (JayMind)

pub const THINK: i64 = 10;
pub const BOUT_MIN: i32 = 200;
pub const BOUT_MAX: i32 = 700;
pub const GROUND_FEED: f32 = 0.55;
pub const CACHE_SHARE: f32 = 0.6;
pub const MOVE_MIN: i32 = 8;
pub const MOVE_MAX: i32 = 24;
pub const PERCH_MIN: i32 = 3;
pub const PERCH_MAX: i32 = 14;
pub const CACHE_MIN: i32 = 8;
pub const CACHE_MAX: i32 = 24;
pub const CACHE_TICKS: i64 = 60;
pub const PICK_TICKS: i64 = 40;
pub const FLEE_MIN: i32 = 10;
pub const FLEE_MAX: i32 = 22;
pub const WATCH_TICKS: i64 = 60;
pub const PERCH_TRIES: i32 = 10;

/// The jay's body: its entity state, its walk on the ground and its flight (`JayFlight`: [`super::jay_flight`]), as
/// the game side gives them to the mind ([`super::live`]).
pub trait JayBody {
    fn entity_id(&self) -> i32;
    fn pos(&self) -> Vec3;
    fn eye_pos(&self) -> Vec3;
    fn home(&self) -> Vec3;
    fn time_of_day(&self) -> i64;
    fn sub_season(&self) -> Option<SubSeason>;
    fn on_ground(&self) -> bool;
    fn in_water(&self) -> bool;
    /// The position of the nearest player within its flight distance.
    fn nearest_threat(&self) -> Option<Vec3>;
    /// A running player it sees ([`sees_runner`]).
    fn sees_runner(&self) -> bool;
    fn alarm(&mut self) -> &mut AnimalAlarm;
    fn action(&self) -> Action;
    fn set_action(&mut self, a: Action);
    fn set_bout(&mut self, a: Activity);
    fn carrying(&self) -> bool;
    fn set_carrying(&mut self, c: bool);
    fn path_in_progress(&self) -> bool;
    fn stop_navigation(&mut self);
    fn set_walk_target(&mut self, target: Vec3, speed: f32, close_enough: i32);
    fn flight_active(&self) -> bool;
    /// `JayFlight.flyTo`: plans a route and starts it (drawing from the jay's random); false without a route. The
    /// flight calls [`JayMind::landed`] at its end.
    fn fly_to(&mut self, target: Vec3, landing: Landing, speed: f64, r: &mut dyn FaunaRandom) -> bool;
}

/// The goal of the jay's mind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Goal {
    IDLE,
    FORAGE,
    PICK,
    CARRY,
    HIDE,
    PERCHED,
    FLYING,
    WATCH,
}

/// What the Eurasian jay does (`JayMind`; see the module comment).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JayMind {
    pub goal: Goal,
    pub bout: Activity,
    pub bout_end: i64,
    pub goal_until: i64,
    pub next_stop: i64,
    pub next_screech: i64,
    pub last_screech: Option<i64>,
    pub perched: bool,
    pub fleeing: bool,
    pub threat: Option<Vec3>,
    pub threat_until: i64,
    pub pick_after_landing: bool,
    /// Acorns hidden (`CACHES`).
    pub caches: u32,
}

impl Default for JayMind {
    fn default() -> Self {
        JayMind {
            goal: Goal::IDLE,
            bout: Activity::MOVE,
            bout_end: 0,
            goal_until: 0,
            next_stop: 0,
            next_screech: 0,
            last_screech: None,
            perched: false,
            fleeing: false,
            threat: None,
            threat_until: 0,
            pick_after_landing: false,
            caches: 0,
        }
    }
}

struct Ctx<'a> {
    w: &'a dyn FaunaWorld,
    j: &'a mut dyn JayBody,
    r: &'a mut dyn FaunaRandom,
    now: i64,
}

fn size() -> (f32, f32) {
    Species::EurasianJay.size(false)
}

impl JayMind {
    /// Whether it sits on a perch after a landing there (and is not flying).
    pub fn perched(&self, flight_active: bool) -> bool {
        self.perched && !flight_active
    }

    /// `hurt`: a flight from `from` (or from a point drawn around it).
    pub fn hurt(&mut self, from: Option<Vec3>, pos: Vec3, now: i64, r: &mut dyn FaunaRandom) {
        self.threat = Some(from.unwrap_or_else(|| {
            let gx = r.next_gaussian();
            let gz = r.next_gaussian();
            pos.add(Vec3::new(gx, 0.0, gz))
        }));
        self.threat_until = now + 60;
    }

    /// `landed`: called by the flight at the end of a route.
    pub fn landed(&mut self, landing: Landing, now: i64, j: &mut dyn JayBody) {
        self.perched = matches!(landing, Landing::BRANCH | Landing::LEAVES);
        if self.pick_after_landing {
            self.pick_after_landing = false;
            if !self.perched && self.goal == Goal::FLYING && !self.fleeing {
                self.pick(now, j);
                return;
            }
        }
        match self.goal {
            Goal::CARRY => {
                self.goal = Goal::HIDE;
                self.goal_until = now + CACHE_TICKS;
                j.set_action(Action::EAT);
            }
            Goal::FLYING => {
                if self.fleeing {
                    self.goal = Goal::WATCH;
                    self.goal_until = now + WATCH_TICKS;
                    j.set_action(Action::ALERT);
                } else if self.perched {
                    self.goal = Goal::PERCHED;
                    j.set_action(match self.bout {
                        Activity::REST => Action::REST,
                        Activity::FEED => Action::EAT,
                        Activity::MOVE => Action::NONE,
                    });
                } else {
                    self.goal = if self.bout == Activity::FEED { Goal::FORAGE } else { Goal::IDLE };
                    self.next_stop = now;
                }
            }
            _ => {}
        }
    }

    /// `tick`: one server tick; returns the screech of this tick, if any (the game plays it and raises its alarm).
    pub fn tick(&mut self, now: i64, j: &mut dyn JayBody, w: &dyn FaunaWorld, r: &mut dyn FaunaRandom) -> Option<Screech> {
        let mut c = Ctx { w, j, r, now };
        if c.j.flight_active() {
            self.perched = false;
        }
        if (now + c.j.entity_id() as i64).rem_euclid(THINK) != 0 {
            return None;
        }
        let screech = if self.can_screech(now, c.j.time_of_day()) && c.j.sees_runner() { Some(self.screech(now, c.j, c.r)) } else { None };
        if let Some(danger) = self.danger(&mut c) {
            self.flee(&mut c, danger);
            return screech;
        }
        if self.fleeing && !c.j.alarm().is_fleeing(now) {
            self.fleeing = false;
        }
        if c.j.flight_active() {
            return screech;
        }
        if c.j.in_water() {
            self.to_perch(&mut c, PERCH_MIN, PERCH_MAX);
            return screech;
        }
        match self.goal {
            Goal::IDLE | Goal::FLYING => self.decide(&mut c),
            Goal::FORAGE => self.forage(&mut c),
            Goal::PICK => {
                if now >= self.goal_until {
                    self.carry(&mut c);
                }
            }
            Goal::CARRY => self.goal = Goal::IDLE,
            Goal::HIDE => {
                if now >= self.goal_until {
                    self.caches += 1;
                    c.j.set_carrying(false);
                    c.j.set_action(Action::NONE);
                    self.goal = Goal::IDLE;
                }
            }
            Goal::PERCHED => {
                if now >= self.bout_end || !c.j.on_ground() && !self.perched {
                    c.j.set_action(Action::NONE);
                    self.goal = Goal::IDLE;
                }
            }
            Goal::WATCH => {
                if now >= self.goal_until {
                    c.j.set_action(Action::NONE);
                    self.goal = if self.perched { Goal::PERCHED } else { Goal::IDLE };
                }
            }
        }
        screech
    }

    /// `canScreech`: the cooldown over and not on its night roost (a rest bout in a period whose main activity is rest).
    pub fn can_screech(&self, now: i64, time_of_day: i64) -> bool {
        now >= self.next_screech
            && !(self.bout == Activity::REST && Species::EurasianJay.profile().period(time_of_day).main() == Activity::REST)
    }

    /// `screech`: the next screech time drawn, the sound and a [`AlarmKind::JAY_BIRD`] alarm from its eyes; it then
    /// watches unless flying.
    pub fn screech(&mut self, now: i64, j: &mut dyn JayBody, r: &mut dyn FaunaRandom) -> Screech {
        self.next_screech = now + SCREECH_COOLDOWN + r.next_int((SCREECH_COOLDOWN_MAX - SCREECH_COOLDOWN + 1) as i32) as i64;
        self.last_screech = Some(now);
        let pitch = 0.94 + r.next_float() * 0.12;
        let alarm = ForestAlarm {
            source: j.eye_pos(),
            radius: ALARM_RADIUS,
            strength: ALARM_STRENGTH,
            kind: AlarmKind::JAY_BIRD,
            cause: Some(j.entity_id()),
        };
        if !j.flight_active() && self.goal != Goal::WATCH {
            j.set_action(Action::ALERT);
            self.goal = Goal::WATCH;
            self.goal_until = now + WATCH_TICKS;
        }
        Screech { volume: 3.0, pitch, alarm }
    }

    fn danger(&mut self, c: &mut Ctx) -> Option<Vec3> {
        if let Some(p) = c.j.nearest_threat() {
            return Some(p);
        }
        let now = c.now;
        if let Some(a) = c.j.alarm().alarm_source(now) {
            c.j.alarm().clear_alarm();
            self.threat = Some(a);
            self.threat_until = now + 60;
        }
        if now < self.threat_until { self.threat } else { None }
    }

    fn flee(&mut self, c: &mut Ctx, from: Vec3) {
        if c.j.flight_active() && self.fleeing {
            return;
        }
        self.fleeing = true;
        let now = c.now;
        c.j.alarm().mark_fleeing(80, now);
        c.j.set_action(Action::NONE);
        if c.j.carrying() {
            c.j.set_carrying(false);
        }
        let (w, h) = size();
        let pos = c.j.pos();
        for p in perches_near(c.w, pos, FLEE_MIN, FLEE_MAX, PERCH_TRIES, 3, w, h, c.r, Some(from)) {
            if c.j.fly_to(p.feet, p.landing(), FLEE_SPEED, c.r) {
                self.goal = Goal::FLYING;
                return;
            }
        }
        if let Some(spot) = self.ground_spot(c, Some(from), FLEE_MIN, FLEE_MAX) {
            if c.j.fly_to(spot, Landing::GROUND, FLEE_SPEED, c.r) {
                self.goal = Goal::FLYING;
                return;
            }
        }
        c.j.set_action(Action::ALERT);
        self.goal = Goal::WATCH;
        self.goal_until = now + WATCH_TICKS;
    }

    fn new_bout(&mut self, c: &mut Ctx) {
        self.bout = Species::EurasianJay.profile().period(c.j.time_of_day()).pick(c.r.next_float());
        self.bout_end = c.now + next_int_between(c.r, BOUT_MIN, BOUT_MAX) as i64;
        c.j.set_bout(self.bout);
    }

    fn decide(&mut self, c: &mut Ctx) {
        self.new_bout(c);
        c.j.set_action(Action::NONE);
        match self.bout {
            Activity::REST => {
                if self.perched {
                    self.goal = Goal::PERCHED;
                    c.j.set_action(Action::REST);
                } else {
                    self.to_perch(c, PERCH_MIN, PERCH_MAX);
                }
            }
            Activity::FEED => {
                let [x, _, z] = c.j.pos().block();
                if caching_season(c.j.sub_season()) && acorn_forest(surface(c.w, x, z)) && c.r.next_float() < CACHE_SHARE {
                    self.start_cache(c);
                } else if c.r.next_float() < GROUND_FEED {
                    self.to_ground(c);
                } else if self.perched {
                    self.goal = Goal::PERCHED;
                    c.j.set_action(Action::EAT);
                } else {
                    self.to_perch(c, PERCH_MIN, PERCH_MAX);
                }
            }
            Activity::MOVE => self.to_perch(c, MOVE_MIN, MOVE_MAX),
        }
    }

    fn to_perch(&mut self, c: &mut Ctx, min: i32, max: i32) {
        let away = home_away(c.j.pos(), c.j.home());
        let (w, h) = size();
        let pos = c.j.pos();
        for p in perches_near(c.w, pos, min, max, PERCH_TRIES, 3, w, h, c.r, away) {
            if c.j.fly_to(p.feet, p.landing(), CRUISE_SPEED, c.r) {
                self.goal = Goal::FLYING;
                return;
            }
        }
        self.goal = if c.j.on_ground() && !self.perched { Goal::FORAGE } else { Goal::PERCHED };
        self.next_stop = c.now;
    }

    fn to_ground(&mut self, c: &mut Ctx) {
        if !self.perched && c.j.on_ground() {
            self.goal = Goal::FORAGE;
            self.next_stop = c.now;
            return;
        }
        if let Some(spot) = self.ground_spot(c, None, 2, 10) {
            if c.j.fly_to(spot, Landing::GROUND, CRUISE_SPEED, c.r) {
                self.goal = Goal::FLYING;
                return;
            }
        }
        self.goal = Goal::PERCHED;
        c.j.set_action(Action::EAT);
    }

    fn forage(&mut self, c: &mut Ctx) {
        let now = c.now;
        if now >= self.bout_end {
            c.j.set_action(Action::NONE);
            self.goal = Goal::IDLE;
            return;
        }
        if now < self.next_stop {
            return;
        }
        if c.j.action() == Action::EAT {
            c.j.set_action(Action::NONE);
            if let Some(to) = self.ground_spot(c, None, 2, 5) {
                c.j.set_walk_target(to, 1.0, 0);
            }
            self.next_stop = now + 40;
        } else if !c.j.path_in_progress() || now > self.next_stop + 60 {
            c.j.stop_navigation();
            c.j.set_action(Action::EAT);
            self.next_stop = now + 40 + c.r.next_int(80) as i64;
        }
    }

    fn start_cache(&mut self, c: &mut Ctx) {
        if self.perched || !c.j.on_ground() {
            if let Some(spot) = self.ground_spot(c, None, 2, 10) {
                if c.j.fly_to(spot, Landing::GROUND, CRUISE_SPEED, c.r) {
                    self.goal = Goal::FLYING;
                    self.pick_after_landing = true;
                    return;
                }
            }
            self.to_ground(c);
            return;
        }
        self.pick(c.now, c.j);
    }

    fn pick(&mut self, now: i64, j: &mut dyn JayBody) {
        self.goal = Goal::PICK;
        self.goal_until = now + PICK_TICKS;
        j.stop_navigation();
        j.set_action(Action::EAT);
    }

    fn carry(&mut self, c: &mut Ctx) {
        c.j.set_carrying(true);
        c.j.set_action(Action::NONE);
        if let Some(spot) = self.ground_spot(c, None, CACHE_MIN, CACHE_MAX) {
            if c.j.fly_to(spot, Landing::GROUND, CRUISE_SPEED, c.r) {
                self.goal = Goal::CARRY;
                return;
            }
        }
        self.goal = Goal::HIDE;
        self.goal_until = c.now + CACHE_TICKS;
        c.j.set_action(Action::EAT);
    }

    /// `groundSpot`: a spot on the ground where the jay can stand ([`place`]), `min`-`max` blocks away, on the far side
    /// from `away` when given, within 16 blocks of its height (6 tries).
    fn ground_spot(&self, c: &mut Ctx, away: Option<Vec3>, min: i32, max: i32) -> Option<Vec3> {
        ground_spot(c.w, c.j.pos(), away, min, max, c.r)
    }
}

/// `JayMind.groundSpot` (see [`JayMind`]).
pub fn ground_spot(w: &dyn FaunaWorld, here: Vec3, away: Option<Vec3>, min: i32, max: i32, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    for _ in 0..6 {
        let angle = ring_angle(here, away, r);
        let d = min as f64 + r.next_double() * (max - min) as f64;
        let x = floor_int(here.x + fdlibm::cos(angle) * d);
        let z = floor_int(here.z + fdlibm::sin(angle) * d);
        if let Some(at) = place(w, Species::EurasianJay, x, z) {
            if (at.y - here.y).abs() < 16.0 {
                return Some(at);
            }
        }
    }
    None
}

/// `homeAway`: beyond its home range the point opposite its home (the perches are drawn on the far side of it).
pub fn home_away(here: Vec3, home: Vec3) -> Option<Vec3> {
    let dx = here.x - home.x;
    let dz = here.z - home.z;
    let range = Species::EurasianJay.profile().home_range as f64;
    if dx * dx + dz * dz <= range * range { None } else { Some(Vec3::new(here.x + dx, here.y, here.z + dz)) }
}
