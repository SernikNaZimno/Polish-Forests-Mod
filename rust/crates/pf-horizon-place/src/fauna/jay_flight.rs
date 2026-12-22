//! The flight of the Eurasian jay under the crowns (Java `entity/jay/JayFlight`; step FA6): its own flight mode in
//! place of a flying path navigation.
//!
//! **Planning** ([`JayFlight::fly_to`], [`plan`]): a route of straight legs to the target. The direct leg first; when
//! it does not fit, the route goes through the point the jay leaves its perch by ([`departure`]) and the approach
//! point of the target ([`jay::approach`]), and when these two do not see each other, through up to [`MID_TRIES`]
//! waypoints in the cruise band ([`jay::cruise_height`]) around the middle of the way. A leg fits when the hitbox is
//! free at every sweep point ([`jay::segment_clear`]: no block, the leaves included) and at most
//! [`jay::ABOVE_SHARE`] of its points lie over the canopy ceiling ([`jay::above_share`]).
//!
//! **Flying** ([`JayFlight::tick`]): each tick the velocity straight at the next waypoint ([`jay::steer`]: the speed
//! changes by at most [`ACCEL`] a tick), which the game moves the body by with its collisions, and the yaw the body
//! turns to (at most [`TURN`] degrees a tick). At the end of the route it lands ([`FlightStep::Landed`]). A flight
//! that makes no progress for [`STALL_TICKS`] ticks, or one longer than [`MAX_TICKS`] that stops making progress,
//! ends where it is and the jay drops to what is under it.
//!
//! The random draws are Java's, in its order: the departure side, the approach side, then two draws and the cruise
//! height of each waypoint tried.

use super::jay::{self, FlightKind, Landing};
use super::profile::Species;
use super::random::FaunaRandom;
use super::world::FaunaWorld;
use super::Vec3;
use pf_core::fdlibm;
use pf_core::jmath::floor_int;

/// Most change of the speed per tick (blocks per tick).
pub const ACCEL: f64 = 0.05;
/// Waypoints tried around the middle of a blocked direct way.
pub const MID_TRIES: i32 = 8;
/// The departure point from a perch: to the side and up (blocks).
pub const DEPARTURE_SIDE: f64 = 1.25;
pub const DEPARTURE_RISE: f64 = 0.3;
/// Horizontal spread (blocks) of those waypoints.
pub const MID_SPREAD: f64 = 4.0;
/// Distance (blocks) at which a waypoint counts as reached.
pub const REACHED: f64 = 0.15;
/// Ticks without progress after which a flight ends.
pub const STALL_TICKS: i32 = 30;
/// Longest flight before it ends wherever it is (ticks).
pub const MAX_TICKS: i64 = 400;
/// Drop per horizontal block from which a leg is a glide.
pub const GLIDE_SLOPE: f64 = 0.25;
/// Most turn of the body per tick in the air (degrees).
pub const TURN: f32 = 30.0;
/// How far above the landing spot the body is put (blocks): it settles on it by its own weight.
pub const LANDING_LIFT: f64 = 0.01;

fn size() -> (f32, f32) {
    Species::EurasianJay.size(false)
}

/// Whether a straight leg fits: under the canopy ceiling for all but [`jay::ABOVE_SHARE`] of it, and the hitbox free
/// along it.
fn fits(w: &dyn FaunaWorld, a: Vec3, b: Vec3, width: f32, height: f32) -> bool {
    jay::above_share(w, a, b, height) <= jay::ABOVE_SHARE && jay::segment_clear(w, a, b, width, height)
}

/// `JayFlight.departure`: the point a jay on a perch leaves it by, [`DEPARTURE_SIDE`] blocks to a free side (the
/// sides in a random order) and a little up, the hitbox free on the short leg there; `None` on the ground (it rises
/// straight from there, no draw) or when no side is free.
pub fn departure(w: &dyn FaunaWorld, from: Vec3, width: f32, height: f32, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    if from.y < w.ground_y(floor_int(from.x), floor_int(from.z)) as f64 + 1.0 {
        return None;
    }
    let first = r.next_int(8);
    for i in 0..8 {
        let angle = ((first + i) % 8) as f64 * std::f64::consts::PI / 4.0;
        let p = from.add(Vec3::new(fdlibm::cos(angle) * DEPARTURE_SIDE, DEPARTURE_RISE, fdlibm::sin(angle) * DEPARTURE_SIDE));
        if jay::free(w, p, width, height) && jay::segment_clear(w, from, p, width, height) {
            return Some(p);
        }
    }
    None
}

/// The waypoints of a route: the departure point, the middle waypoint and the approach point when given, then the
/// target.
fn route(start: Option<Vec3>, mid: Option<Vec3>, end: Option<Vec3>, to: Vec3) -> Vec<Vec3> {
    [start, mid, end].into_iter().flatten().chain([to]).collect()
}

/// `JayFlight.plan`: the legs of a route from `from` to `to` (the waypoints, the target last), or `None` (see the
/// module comment).
pub fn plan(w: &dyn FaunaWorld, from: Vec3, to: Vec3, to_ground: bool, width: f32, height: f32, r: &mut dyn FaunaRandom) -> Option<Vec<Vec3>> {
    if fits(w, from, to, width, height) {
        return Some(vec![to]);
    }
    let start = departure(w, from, width, height, r);
    let end = jay::approach(w, to, to_ground, width, height, r);
    let a = start.unwrap_or(from);
    let b = end.unwrap_or(to);
    if start.is_some() || end.is_some() {
        if fits(w, a, b, width, height) {
            return Some(route(start, None, end, to));
        }
        if start.is_some() && fits(w, from, b, width, height) {
            return Some(route(None, None, end, to));
        }
        if end.is_some() && fits(w, a, to, width, height) {
            return Some(route(start, None, None, to));
        }
    }
    let mid = a.lerp(b, 0.5);
    for _ in 0..MID_TRIES {
        let x = mid.x + (r.next_double() * 2.0 - 1.0) * MID_SPREAD;
        let z = mid.z + (r.next_double() * 2.0 - 1.0) * MID_SPREAD;
        let y = jay::cruise_height(w, x, z, height, r);
        if y.is_nan() {
            continue;
        }
        let p = Vec3::new(x, y, z);
        if jay::free(w, p, width, height) && fits(w, a, p, width, height) && fits(w, p, b, width, height) {
            return Some(route(start, Some(p), end, to));
        }
    }
    None
}

/// `Mth.wrapDegrees`.
fn wrap_degrees(angle: f32) -> f32 {
    let mut a = angle % 360.0;
    if a >= 180.0 {
        a -= 360.0;
    }
    if a < -180.0 {
        a += 360.0;
    }
    a
}

/// `Mth.approachDegrees`: `current` turned towards `target` by at most `step` degrees, the short way round.
pub fn approach_degrees(current: f32, target: f32, step: f32) -> f32 {
    let goal = current + wrap_degrees(target - current);
    let step = step.abs();
    if current < goal { (current + step).clamp(current, goal) } else { (current - step).clamp(goal, current) }
}

/// What a tick of the flight asks of the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlightStep {
    /// No flight: the body is the game's.
    Ground,
    /// The velocity the body moves by in its next tick (with collisions, no gravity) and the yaw it turns to (its
    /// body and its head too; `None`: it keeps its own).
    Fly { velocity: Vec3, yaw: Option<f32> },
    /// The end of the route: the body stops; it is put at `at` (a little above the spot) when its hitbox fits there.
    Landed { at: Option<Vec3>, landing: Landing },
    /// The flight ended where the jay is (no progress, or too long): it drops to what is under it.
    Stalled,
}

/// The flight of one jay between ticks (`JayFlight`). Not saved: a jay saved in the air drops when loaded.
#[derive(Clone, Debug, PartialEq)]
pub struct JayFlight {
    /// The waypoints left, the next one first; empty on the ground.
    route: Vec<Vec3>,
    landing: Landing,
    speed: f64,
    target_speed: f64,
    started: i64,
    best_dist: f64,
    stall: i32,
    end: Option<Vec3>,
    kind: FlightKind,
}

impl Default for JayFlight {
    fn default() -> Self {
        JayFlight {
            route: Vec::new(),
            landing: Landing::GROUND,
            speed: 0.0,
            target_speed: jay::CRUISE_SPEED,
            started: 0,
            best_dist: f64::MAX,
            stall: 0,
            end: None,
            kind: FlightKind::GROUND,
        }
    }
}

impl JayFlight {
    /// Whether it is in the air on a route.
    pub fn active(&self) -> bool {
        !self.route.is_empty()
    }

    /// Where the current route ends, or `None` on the ground.
    pub fn end(&self) -> Option<Vec3> {
        if self.active() { self.end } else { None }
    }

    pub fn landing(&self) -> Landing {
        self.landing
    }

    /// The kind of its motion (Java synchronizes it for the animation).
    pub fn kind(&self) -> FlightKind {
        self.kind
    }

    /// The waypoints left, the next one first.
    pub fn route(&self) -> &[Vec3] {
        &self.route
    }

    /// `flyTo`: plans a flight from `from` to `target` (the feet there) and starts it; false (nothing changes) when
    /// no route fits. `velocity` is the body's velocity now: the flight starts at least at half its speed.
    #[allow(clippy::too_many_arguments)]
    pub fn fly_to(
        &mut self,
        w: &dyn FaunaWorld,
        from: Vec3,
        velocity: Vec3,
        target: Vec3,
        landing: Landing,
        speed: f64,
        now: i64,
        r: &mut dyn FaunaRandom,
    ) -> bool {
        let (width, height) = size();
        if !jay::free(w, target, width, height) {
            return false;
        }
        let Some(legs) = plan(w, from, target, landing == Landing::GROUND, width, height, r) else { return false };
        self.route = legs;
        self.landing = landing;
        self.target_speed = speed;
        self.end = Some(target);
        self.speed = (speed * 0.5).max(velocity.length());
        self.started = now;
        self.best_dist = f64::MAX;
        self.stall = 0;
        self.kind = FlightKind::FLY;
        true
    }

    /// `stop`: ends the flight where the jay is (it drops to what is under it).
    pub fn stop(&mut self) {
        self.route.clear();
        self.end = None;
        self.speed = 0.0;
        self.kind = FlightKind::GROUND;
    }

    /// `tick`: one tick of the flight of a body at `here` turned to `yaw`.
    pub fn tick(&mut self, w: &dyn FaunaWorld, here: Vec3, yaw: f32, now: i64) -> FlightStep {
        if self.route.is_empty() {
            return FlightStep::Ground;
        }
        let mut wp = self.route[0];
        let mut dist = here.distance_to(wp);
        if dist <= REACHED {
            self.route.remove(0);
            if self.route.is_empty() {
                return self.land(w, wp);
            }
            wp = self.route[0];
            self.best_dist = f64::MAX;
            dist = here.distance_to(wp);
        }
        if dist < self.best_dist - 0.02 {
            self.best_dist = dist;
            self.stall = 0;
        } else {
            self.stall += 1;
            if self.stall > STALL_TICKS || now - self.started > MAX_TICKS {
                self.stop();
                return FlightStep::Stalled;
            }
        }
        let v = jay::steer(here, wp, self.speed, self.target_speed, ACCEL);
        self.speed = v.length();
        let turned = (v.x * v.x + v.z * v.z > 1.0e-6).then(|| approach_degrees(yaw, jay::yaw_of(v.x, v.z), TURN));
        self.kind = if jay::glides(v, GLIDE_SLOPE) && self.speed > jay::CRUISE_SPEED * 0.6 { FlightKind::GLIDE } else { FlightKind::FLY };
        FlightStep::Fly { velocity: v, yaw: turned }
    }

    /// `land`: the end of the route at `at`.
    fn land(&mut self, w: &dyn FaunaWorld, at: Vec3) -> FlightStep {
        let (width, height) = size();
        let put = jay::free(w, at, width, height).then(|| at.add(Vec3::new(0.0, LANDING_LIFT, 0.0)));
        let landing = self.landing;
        self.stop();
        FlightStep::Landed { at: put, landing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::random::JavaRandom;
    use super::super::world::{Aabb, Block, BlockKind};
    use pf_core::habitat::HabitatBiome;

    /// Flat ground at y 64 under a closed canopy of leaves at y 73 to 75; a wall of leaves from the ground up to the
    /// canopy in the columns of `wall`.
    struct Canopy {
        wall: fn(i32, i32) -> bool,
    }

    impl FaunaWorld for Canopy {
        fn loaded(&self, _: i32, _: i32) -> bool {
            true
        }
        fn ground_y(&self, _: i32, _: i32) -> i32 {
            65
        }
        fn canopy_y(&self, _: i32, _: i32) -> i32 {
            76
        }
        fn biome(&self, _: i32, _: i32, _: i32) -> Option<HabitatBiome> {
            None
        }
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            let leaf = Block { kind: BlockKind::Other, leaves: true, collision_top: Some(1.0), replaceable: false, ..Block::AIR };
            if y <= 64 {
                Block { kind: BlockKind::Dirt, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR }
            } else if (73..=75).contains(&y) || y < 73 && (self.wall)(x, z) {
                leaf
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
            let cells = |lo: f64, hi: f64| lo.floor() as i32..=(hi - 1.0e-7).floor() as i32;
            cells(b.min.x, b.max.x).any(|x| {
                cells(b.min.y, b.max.y)
                    .any(|y| cells(b.min.z, b.max.z).any(|z| self.block(x, y, z).collision_top.is_some_and(|top| f64::from(y) + top > b.min.y)))
            })
        }
    }

    const OPEN: Canopy = Canopy { wall: |_, _| false };

    #[test]
    fn a_free_way_is_one_leg_and_a_blocked_one_goes_round() {
        let (w, h) = size();
        let mut r = JavaRandom::new(7);
        let from = Vec3::new(0.5, 68.0, 0.5);
        let to = Vec3::new(12.5, 68.0, 0.5);
        assert_eq!(plan(&OPEN, from, to, false, w, h, &mut r), Some(vec![to]));
        // A wall of leaves across the way, open beyond z = 2: the direct leg is blocked, so are the legs from the
        // departure and to the approach point, and a waypoint in the cruise band beside the wall carries the route.
        let walled = Canopy { wall: |x, z| x == 6 && z <= 2 };
        let mut found = None;
        for seed in 0..40 {
            let mut r = JavaRandom::new(seed);
            if let Some(legs) = plan(&walled, from, to, false, w, h, &mut r) {
                found = Some(legs);
                break;
            }
        }
        let legs = found.expect("a route round the wall");
        assert!(legs.len() >= 2 && *legs.last().unwrap() == to, "{legs:?}");
        let mut at = from;
        for &p in &legs {
            assert!(jay::segment_clear(&walled, at, p, w, h), "{at:?} to {p:?}");
            at = p;
        }
        // A wall right across: no route at all.
        let closed = Canopy { wall: |x, _| x == 6 };
        assert_eq!(plan(&closed, from, to, false, w, h, &mut JavaRandom::new(7)), None);
        // Over the canopy the way is free but not the jay's.
        assert!(!fits(&OPEN, Vec3::new(0.5, 80.0, 0.5), Vec3::new(12.5, 80.0, 0.5), w, h));
        // From the ground it rises straight (no departure point, no draw); from a height it leaves to a side.
        let mut a = JavaRandom::new(3);
        assert_eq!(departure(&OPEN, Vec3::new(0.5, 65.0, 0.5), w, h, &mut a), None);
        assert_eq!(a, JavaRandom::new(3));
        let p = departure(&OPEN, from, w, h, &mut a).expect("a free side");
        assert!((p.y - from.y - DEPARTURE_RISE).abs() < 1.0e-9 && (p.horizontal(from) - DEPARTURE_SIDE).abs() < 1.0e-9, "{p:?}");
    }

    #[test]
    fn a_flight_speeds_up_turns_and_lands() {
        let mut f = JayFlight::default();
        let mut r = JavaRandom::new(1);
        let from = Vec3::new(0.5, 68.0, 0.5);
        let to = Vec3::new(8.5, 65.5, 0.5);
        assert_eq!(f.tick(&OPEN, from, 0.0, 0), FlightStep::Ground);
        // A target in a block is no target.
        assert!(!f.fly_to(&OPEN, from, Vec3::ZERO, Vec3::new(8.5, 74.0, 0.5), Landing::LEAVES, jay::CRUISE_SPEED, 0, &mut r));
        assert!(!f.active());
        assert!(f.fly_to(&OPEN, from, Vec3::ZERO, to, Landing::BRANCH, jay::CRUISE_SPEED, 0, &mut r));
        assert!(f.active() && f.end() == Some(to) && f.kind() == FlightKind::FLY);
        let (mut here, mut yaw, mut last) = (from, 0.0_f32, jay::CRUISE_SPEED * 0.5);
        let mut glided = false;
        let mut landed = None;
        for t in 1..200 {
            match f.tick(&OPEN, here, yaw, t) {
                FlightStep::Fly { velocity, yaw: turned } => {
                    let speed = velocity.length();
                    // It speeds up by at most the acceleration, to the cruise speed (and slows into the waypoint).
                    assert!(speed <= jay::CRUISE_SPEED + 1.0e-9 && speed - last <= ACCEL + 1.0e-9, "tick {t}: {speed} after {last}");
                    last = speed;
                    // It turns east (yaw -90) by at most 30 degrees a tick.
                    let turned = turned.expect("a horizontal leg");
                    assert!((turned - yaw).abs() <= TURN + 1.0e-4 && turned <= yaw, "tick {t}: {yaw} to {turned}");
                    yaw = turned;
                    glided |= f.kind() == FlightKind::GLIDE;
                    here = here.add(velocity);
                }
                FlightStep::Landed { at, landing } => {
                    landed = Some((at, landing, t));
                    break;
                }
                step => panic!("tick {t}: {step:?}"),
            }
        }
        let (at, landing, t) = landed.expect("it lands");
        assert_eq!((at, landing), (Some(to.add(Vec3::new(0.0, LANDING_LIFT, 0.0))), Landing::BRANCH));
        assert!(here.distance_to(to) <= REACHED && t < 60, "{here:?} at tick {t}");
        assert!((yaw + 90.0).abs() < 1.0e-3, "{yaw}");
        // A descent steeper than one in four, at speed, is a glide.
        assert!(glided);
        assert!(!f.active() && f.kind() == FlightKind::GROUND && f.end().is_none());
    }

    #[test]
    fn a_flight_without_progress_ends() {
        let mut f = JayFlight::default();
        let from = Vec3::new(0.5, 68.0, 0.5);
        assert!(f.fly_to(&OPEN, from, Vec3::ZERO, Vec3::new(8.5, 68.0, 0.5), Landing::GROUND, jay::FLEE_SPEED, 100, &mut JavaRandom::new(1)));
        // The body does not move (something the plan did not see holds it): the first tick counts as progress, the
        // next thirty do not, the one after ends the flight.
        for t in 0..=STALL_TICKS as i64 {
            assert!(matches!(f.tick(&OPEN, from, 0.0, 101 + t), FlightStep::Fly { .. }), "tick {t}");
        }
        assert_eq!(f.tick(&OPEN, from, 0.0, 102 + STALL_TICKS as i64), FlightStep::Stalled);
        assert!(!f.active());
        assert_eq!(f.tick(&OPEN, from, 0.0, 200), FlightStep::Ground);
    }

    #[test]
    fn the_turn_takes_the_short_way() {
        assert_eq!(approach_degrees(0.0, 90.0, 30.0), 30.0);
        assert_eq!(approach_degrees(0.0, 20.0, 30.0), 20.0);
        assert_eq!(approach_degrees(170.0, -170.0, 30.0), 190.0);
        assert_eq!(approach_degrees(-170.0, 170.0, 30.0), -190.0);
        assert_eq!(approach_degrees(10.0, -90.0, 30.0), -20.0);
    }
}
