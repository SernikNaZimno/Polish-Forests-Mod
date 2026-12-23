//! The red squirrel's own movement in the trees (Java `entity/squirrel/TreeMotion`; step FA5): the **tree mode**.
//!
//! The game's physics and its ground navigation know no climbing, so in the tree mode the squirrel is not the
//! physics' (Java: `noPhysics`, an empty `travel`): this state machine sets its position every tick along a queue of
//! legs, each checked against the collision of every block except the leaves ([`squirrel::clear`]) when it is planned
//! and again in every tick:
//!
//! - [`MotionKind::RUN`]: a straight run (to the foot of a trunk from the ground, around a trunk to another side);
//! - [`MotionKind::CLIMB`] and [`MotionKind::DESCEND`]: up or down the trunk on one of its four sides at the clinging
//!   distance ([`squirrel::cling_point`]), facing the trunk going up and away from it going down head first; a
//!   descent ends on the ground where the next step would hit it;
//! - [`MotionKind::LEAP`]: a parabola from one trunk to another ([`squirrel::arc`]) through the leaves of the
//!   crowns, a hop onto a lying log, a jump down;
//! - [`MotionKind::CLING`]: holding still on the trunk.
//!
//! A leg whose box is no longer clear ends the queue: the squirrel clings where it is if its trunk is still there,
//! takes a trunk next to it ([`TreeMotion::grab`]) or drops ([`TreeMotion::drop`]). The tree mode ends only where the
//! hitbox is free of every block, the leaves included ([`TreeMotion::free_near`]); deep in a crown with no free
//! place near it keeps clinging. Nothing of the tree mode is saved: a squirrel loaded in the air falls and catches
//! the nearest trunk ([`TreeMotion::try_catch`]), one loaded inside the leaves of a crown takes the trunk next to it
//! or gets out ([`TreeMotion::rescue`]).
//!
//! The entity the Java class holds is the [`TreeBody`] of the tick here: the motion reads it and moves it (`setPos`,
//! the yaw), and [`TreeMotion::step`] says what the game's body must do for it ([`TreeStep`]) once the tick and the
//! mind's plans are through. Java's constants and the order of its checks are kept; no random number is drawn here
//! (Java draws none either). The counters of Java's fauna game test (`CLIMBS`, `LEAPS`, ...) are not kept.

use super::squirrel::{self, MotionKind, Side, Trunk};
use super::world::{Aabb, FaunaWorld};
use super::Vec3;
use pf_core::fdlibm;
use pf_core::jmath::{clamp, floor_int};
use std::collections::VecDeque;

/// Running speed on the bark and on the ground (blocks per tick).
pub const RUN_SPEED: f64 = 0.18;
/// Step (blocks) of the boxes checked along a planned leg.
pub const CHECK_STEP: f64 = 0.2;
/// Ticks between two checks that the trunk of a clinging squirrel is still there.
pub const HOLD_CHECK: i64 = 20;
/// Farthest (blocks) from a clinging place at which a stopped squirrel still holds on to the bark.
pub const AT_BARK: f64 = 0.75;
/// Highest hop (blocks) onto a trunk from the ground.
pub const ATTACH_LIFT: f64 = 1.6;
/// Farthest (blocks) from the bark a jump down looks for its place on the ground.
pub const JUMP_OUT: f64 = 1.5;
/// The fall (blocks) from which a falling squirrel catches a trunk, and how near its clinging place must be.
pub const CATCH_FALL: f64 = 1.5;
pub const CATCH_REACH: f64 = 0.8;
/// Speed (blocks per tick) a jump down is timed by.
pub const JUMP_DOWN_SPEED: f64 = 0.45;

/// The four sides in the order of Java's `Direction.Plane.HORIZONTAL`.
const SIDES: [Side; 4] = [Side::NORTH, Side::EAST, Side::SOUTH, Side::WEST];

/// One leg of the queue: for `CLIMB` and `DESCEND` only `to.y` counts (the x and z follow the trunk).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    kind: MotionKind,
    to: Vec3,
    ticks: i32,
    arc: f64,
    trunk: Option<Trunk>,
    side: Side,
    /// The tree mode ends where this leg ends.
    ground: bool,
}

/// The squirrel's body as its tree motion reads and moves it in one tick (Java: the entity the motion holds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeBody {
    /// The feet (`position()`, `setPos`).
    pub pos: Vec3,
    /// The yaw the body, and its head with it, is turned to (`face`).
    pub yaw: f32,
    pub on_ground: bool,
    pub fall_distance: f64,
    /// `tickCount` and `getId()`.
    pub age: i64,
    pub id: i32,
    /// `getBbWidth()` and `getBbHeight()`.
    pub width: f32,
    pub height: f32,
    /// The motion put the body somewhere in this tick (`setPos`).
    pub placed: bool,
    /// The tree mode began in this tick: the navigation stops and its walk target is gone (`enter`).
    pub entered: bool,
}

impl TreeBody {
    /// A body at a place, on the ground, that nothing moved yet in this tick.
    pub fn at(pos: Vec3, yaw: f32, width: f32, height: f32) -> TreeBody {
        TreeBody { pos, yaw, on_ground: true, fall_distance: 0.0, age: 0, id: 0, width, height, placed: false, entered: false }
    }

    fn set_pos(&mut self, p: Vec3) {
        self.pos = p;
        self.placed = true;
    }

    /// `face`: the body and the head turn to the yaw.
    fn face(&mut self, yaw: f32) {
        self.yaw = yaw;
    }

    fn box_at(&self, feet: Vec3) -> Aabb {
        Aabb::at_feet(feet, self.width, self.height)
    }
}

/// What the game's body does for the tree motion after a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TreeStep {
    /// On the ground and not moved by the motion: the body is the game's.
    Ground,
    /// The tree mode is over (or a rescue moved it) and the body was put at a free place: it goes there at rest, and
    /// the game's physics takes over.
    Release { at: Vec3 },
    /// In the tree mode: the body is put at the place whatever stands in its way (the leaves of a crown) and kept
    /// there at rest, turned to the yaw; given every tick, so that it never falls.
    Hold { at: Vec3, yaw: f32 },
}

/// The tree mode of one squirrel.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeMotion {
    legs: VecDeque<Leg>,
    kind: MotionKind,
    trunk: Option<Trunk>,
    side: Side,
    leg: Option<Leg>,
    leg_from: Vec3,
    leg_tick: i32,
    speed: f64,
}

impl Default for TreeMotion {
    fn default() -> Self {
        TreeMotion {
            legs: VecDeque::new(),
            kind: MotionKind::GROUND,
            trunk: None,
            side: Side::NORTH,
            leg: None,
            leg_from: Vec3::ZERO,
            leg_tick: 0,
            speed: squirrel::CLIMB_SPEED,
        }
    }
}

fn clear(w: &dyn FaunaWorld, b: &TreeBody, feet: Vec3) -> bool {
    squirrel::clear(w, &b.box_at(feet))
}

fn free(w: &dyn FaunaWorld, b: &TreeBody, feet: Vec3) -> bool {
    squirrel::free(w, &b.box_at(feet))
}

/// `clingPoint`: the feet of the squirrel clinging to the trunk on the side at the height.
fn cling(w: &dyn FaunaWorld, b: &TreeBody, t: &Trunk, s: Side, y: f64) -> Vec3 {
    squirrel::cling_point(w, t, s, y, b.height)
}

/// `lineClear`: every box along the straight line from `a` to `c` (steps of [`CHECK_STEP`] blocks) is clear.
fn line_clear(w: &dyn FaunaWorld, b: &TreeBody, a: Vec3, c: Vec3) -> bool {
    let n = ((a.distance_to(c) / CHECK_STEP).ceil() as i32).max(1);
    (1..=n).all(|i| clear(w, b, a.lerp(c, f64::from(i) / f64::from(n))))
}

/// `arcClear`: the box at every tick of an arc is clear.
fn arc_clear(w: &dyn FaunaWorld, b: &TreeBody, a: Vec3, c: Vec3, arc: f64, ticks: i32) -> bool {
    (1..=ticks).all(|i| clear(w, b, squirrel::arc(a, c, f64::from(i) / f64::from(ticks), arc)))
}

fn run_ticks(a: Vec3, c: Vec3, speed: f64) -> i32 {
    ((a.distance_to(c) / speed).ceil() as i32).max(1)
}

impl TreeMotion {
    /// Whether the squirrel is in the tree mode.
    pub fn active(&self) -> bool {
        self.kind != MotionKind::GROUND
    }

    /// The kind of the current leg (synchronized to the clients for the animation).
    pub fn kind(&self) -> MotionKind {
        self.kind
    }

    /// The trunk it clings to, or `None` on the ground or in a leap to the ground.
    pub fn trunk(&self) -> Option<Trunk> {
        self.trunk
    }

    pub fn side(&self) -> Side {
        self.side
    }

    /// Whether it moves along legs (not clinging still).
    pub fn busy(&self) -> bool {
        self.leg.is_some() || !self.legs.is_empty()
    }

    /// Height (blocks) of the feet above the base of its trunk (0 without a trunk).
    pub fn height_on_trunk(&self, b: &TreeBody) -> f64 {
        self.trunk.map_or(0.0, |t| b.pos.y - f64::from(t.base_y))
    }

    /// What the game's body does after this tick's [`TreeMotion::tick`] and the mind's plans.
    pub fn step(&self, b: &TreeBody) -> TreeStep {
        if self.active() {
            TreeStep::Hold { at: b.pos, yaw: b.yaw }
        } else if b.placed {
            TreeStep::Release { at: b.pos }
        } else {
            TreeStep::Ground
        }
    }

    // ------------------------------------------------------------------ planning

    /// `attach`: from the ground it runs (or hops) to the foot of the trunk on the side, where its feet are now or up
    /// to [`ATTACH_LIFT`] blocks higher (above the root flares of an old tree), and enters the tree mode clinging
    /// there. False (nothing changes) when the place or the way is not clear.
    pub fn attach(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody, t: Trunk, s: Side) -> bool {
        let here = b.pos;
        let mut lift = 0.0;
        while lift <= ATTACH_LIFT + 1.0e-6 {
            let at = cling(w, b, &t, s, here.y + lift);
            // The way checked is the way taken: straight up (a hop) first, then across to the bark.
            let up = Vec3::new(here.x, at.y, here.z);
            let fits = here.horizontal(at) <= squirrel::ATTACH_REACH
                && clear(w, b, at)
                && !(lift > 0.0 && !line_clear(w, b, here, up) || !line_clear(w, b, up, at));
            if fits {
                self.enter(b);
                self.trunk = Some(t);
                self.side = s;
                if lift > 0.0 {
                    self.legs.push_back(Leg { kind: MotionKind::RUN, to: up, ticks: run_ticks(here, up, RUN_SPEED), arc: 0.0, trunk: Some(t), side: s, ground: false });
                }
                self.legs.push_back(Leg { kind: MotionKind::RUN, to: at, ticks: run_ticks(up, at, RUN_SPEED), arc: 0.0, trunk: Some(t), side: s, ground: false });
                return true;
            }
            lift += 0.2;
        }
        false
    }

    /// `climb`: up the trunk to the height `to_y` of the feet (clamped to the top of the trunk), as far as the boxes
    /// are clear; the height it will reach (its feet now when it cannot climb at all). Queued after the legs already
    /// planned.
    pub fn climb(&mut self, w: &dyn FaunaWorld, b: &TreeBody, to_y: f64, climb_speed: f64) -> f64 {
        let Some(t) = self.trunk else { return b.pos.y };
        let start_y = self.legs.back().map_or(b.pos.y, |l| l.to.y);
        let top = to_y.min(f64::from(t.top_y) + 1.0 - f64::from(b.height) * 0.5);
        let mut reach = start_y;
        let mut y = start_y + CHECK_STEP;
        while y <= top + 1.0e-6 {
            if !clear(w, b, cling(w, b, &t, self.side, y)) {
                break;
            }
            reach = y;
            y += CHECK_STEP;
        }
        if reach > start_y + 0.5 {
            self.speed = climb_speed;
            self.legs.push_back(Leg { kind: MotionKind::CLIMB, to: Vec3::new(0.0, reach, 0.0), ticks: 0, arc: 0.0, trunk: Some(t), side: self.side, ground: false });
        }
        reach
    }

    /// `descend`: head first down the trunk to the ground (or onto a bush there); false when even the first step is
    /// blocked.
    pub fn descend(&mut self, w: &dyn FaunaWorld, b: &TreeBody, climb_speed: f64) -> bool {
        let Some(t) = self.trunk.filter(|_| !self.busy()) else { return false };
        if !clear(w, b, cling(w, b, &t, self.side, b.pos.y - CHECK_STEP)) {
            return false;
        }
        self.speed = climb_speed;
        self.legs.push_back(Leg { kind: MotionKind::DESCEND, to: Vec3::new(0.0, f64::from(t.base_y) - 4.0, 0.0), ticks: 0, arc: 0.0, trunk: Some(t), side: self.side, ground: true });
        true
    }

    /// `switchSide`: around the trunk to another side at the same height: two runs through the point by the corner
    /// between the sides (to the opposite side through both corners, clockwise). False when a box on the way is not
    /// clear.
    pub fn switch_side(&mut self, w: &dyn FaunaWorld, b: &TreeBody, to: Side) -> bool {
        let Some(t) = self.trunk.filter(|_| !self.busy() && to != self.side) else { return false };
        let here = b.pos;
        let y = here.y;
        let via = (to == self.side.opposite()).then(|| self.side.clockwise());
        let mut points = Vec::with_capacity(4);
        let mut from = self.side;
        for next in via.into_iter().chain([to]) {
            let a = cling(w, b, &t, from, y);
            let c = cling(w, b, &t, next, y);
            // The corner point: the clinging distances of both sides, so the box keeps off the bark there too.
            points.push(Vec3::new(if from.step_x() != 0 { a.x } else { c.x }, y, if from.step_z() != 0 { a.z } else { c.z }));
            points.push(c);
            from = next;
        }
        let mut prev = here;
        for &p in &points {
            if !clear(w, b, p) || !line_clear(w, b, prev, p) {
                return false;
            }
            prev = p;
        }
        prev = here;
        let last = points.len() - 1;
        for (i, &p) in points.iter().enumerate() {
            let side = if i == last { to } else { self.side };
            self.legs.push_back(Leg { kind: MotionKind::RUN, to: p, ticks: run_ticks(prev, p, RUN_SPEED), arc: 0.0, trunk: Some(t), side, ground: false });
            prev = p;
        }
        true
    }

    /// `leap`: a leap from the trunk it clings to onto the side of `to` that faces it, at the nearest height of that
    /// trunk within the drop and the rise of a leap; first around its own trunk to the side that faces the target
    /// when it is elsewhere. False when the leap is out of reach or not clear.
    pub fn leap(&mut self, w: &dyn FaunaWorld, b: &TreeBody, to: Trunk) -> bool {
        let Some(t) = self.trunk.filter(|t| !self.busy() && to != *t) else { return false };
        let out = squirrel::side_towards(t.x, t.z, f64::from(to.x) + 0.5, f64::from(to.z) + 0.5);
        let into = squirrel::side_towards(to.x, to.z, f64::from(t.x) + 0.5, f64::from(t.z) + 0.5);
        let y = b.pos.y;
        let start = cling(w, b, &t, out, y);
        let land_y = clamp(y, f64::from(to.base_y) + 1.0, f64::from(to.top_y) + 1.0 - f64::from(b.height) * 0.5);
        let land = cling(w, b, &to, into, land_y);
        let h = start.horizontal(land);
        if !squirrel::leapable(h, land.y - start.y) || !clear(w, b, land) {
            return false;
        }
        let ticks = squirrel::leap_ticks(h);
        let arc = squirrel::arc_height(h, land.y - start.y);
        if !arc_clear(w, b, start, land, arc, ticks) {
            return false;
        }
        if out != self.side && !self.switch_side(w, b, out) {
            return false;
        }
        self.legs.push_back(Leg { kind: MotionKind::LEAP, to: land, ticks, arc, trunk: Some(to), side: into, ground: false });
        true
    }

    /// `hopOnto`: from the ground a hop onto the top of a lying log (its feet there), after which the game's physics
    /// takes over.
    pub fn hop_onto(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody, top: Vec3) -> bool {
        let here = b.pos;
        let h = here.horizontal(top);
        if h > 1.8 || top.y - here.y > 1.2 || !free(w, b, top) {
            return false;
        }
        let ticks = ((h / RUN_SPEED).ceil() as i32).max(4);
        let arc = 0.3 + (top.y - here.y).max(0.0) * 0.5;
        if !arc_clear(w, b, here, top, arc, ticks) {
            return false;
        }
        self.enter(b);
        self.trunk = None;
        self.legs.push_back(Leg { kind: MotionKind::LEAP, to: top, ticks, arc, trunk: None, side: self.side, ground: true });
        true
    }

    /// `jumpDown`: down from the trunk when the descent is blocked on every side (a branch under it): a jump out from
    /// the bark (up to [`JUMP_OUT`] blocks) to a free place on the ground at most `SAFE_FALL - 1` blocks below, along
    /// an arc clear of every block but the leaves. False when no such place is found.
    pub fn jump_down(&mut self, w: &dyn FaunaWorld, b: &TreeBody) -> bool {
        let Some(t) = self.trunk.filter(|_| !self.busy()) else { return false };
        let here = b.pos;
        let half = squirrel::half_over(w, &t, here.y, here.y + f64::from(b.height));
        let side = self.side;
        for s in [side, side.clockwise(), side.counter_clockwise(), side.opposite()] {
            let mut out = 0.5;
            while out <= JUMP_OUT + 1.0e-6 {
                let from = Vec3::new(
                    f64::from(t.x) + 0.5 + f64::from(s.step_x()) * (half + out),
                    here.y,
                    f64::from(t.z) + 0.5 + f64::from(s.step_z()) * (half + out),
                );
                out += 0.5;
                let Some(land) = self.ground_below(w, b, from, squirrel::SAFE_FALL - 1.0) else { continue };
                let ticks = ((here.distance_to(land) / JUMP_DOWN_SPEED).ceil() as i32).max(4);
                if !arc_clear(w, b, here, land, 0.3, ticks) {
                    continue;
                }
                self.legs.push_back(Leg { kind: MotionKind::LEAP, to: land, ticks, arc: 0.3, trunk: None, side, ground: true });
                return true;
            }
        }
        false
    }

    /// `groundBelow`: the feet on the first collision under the point that is not leaves (the ground, a log), on a
    /// free place there (or up to 2 blocks higher, on a bush), at most `max_fall` blocks down.
    fn ground_below(&self, w: &dyn FaunaWorld, b: &TreeBody, from: Vec3, max_fall: f64) -> Option<Vec3> {
        if !clear(w, b, from) {
            return None;
        }
        let mut y = from.y;
        let bottom = from.y - max_fall;
        while y - 0.25 >= bottom && clear(w, b, Vec3::new(from.x, y - 0.25, from.z)) {
            y -= 0.25;
        }
        if y - 0.25 < bottom {
            return None;
        }
        // Down to 1/16 block above the collision.
        while clear(w, b, Vec3::new(from.x, y - 1.0 / 16.0, from.z)) {
            y -= 1.0 / 16.0;
        }
        self.free_near(w, b, Vec3::new(from.x, y, from.z), false)
    }

    /// `freeNear`: a free place for the hitbox near the feet ([`squirrel::free`]: no leaves either): the point
    /// itself, up to 2 blocks higher (on top of the leaves of a bush) and, when `aside`, up to 1.5 blocks aside at up
    /// to 1 block higher; `None` when there is none (deep in a crown).
    pub fn free_near(&self, w: &dyn FaunaWorld, b: &TreeBody, at: Vec3, aside: bool) -> Option<Vec3> {
        let mut lift = 0.0;
        while lift <= 2.0 + 1.0e-6 {
            let up = at.add(Vec3::new(0.0, lift, 0.0));
            if free(w, b, up) {
                return Some(up);
            }
            lift += 1.0 / 16.0;
        }
        if aside {
            let mut r = 0.5;
            while r <= 1.5 + 1.0e-6 {
                for k in 0..8 {
                    let a = std::f64::consts::PI / 4.0 * f64::from(k);
                    let mut lift = 0.0;
                    while lift <= 1.0 + 1.0e-6 {
                        let p = at.add(Vec3::new(fdlibm::cos(a) * r, lift, fdlibm::sin(a) * r));
                        if free(w, b, p) {
                            return Some(p);
                        }
                        lift += 0.25;
                    }
                }
                r += 0.5;
            }
        }
        None
    }

    /// `grab`: takes a trunk next to it at the height of its feet: an upright trunk within `radius` blocks (not the
    /// one it clings to) whose clinging place, the nearest of the four sides, is clear and reached by a clear run;
    /// the tree mode starts with that run. For a squirrel on top of a crown, inside the leaves of one after a load,
    /// or whose clinging place a growing tree took. False when there is none.
    pub fn grab(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody, radius: i32) -> bool {
        let here = b.pos;
        let (bx, by, bz) = (floor_int(here.x), floor_int(here.y + 0.2), floor_int(here.z));
        let mut best: Option<(Trunk, Side, Vec3)> = None;
        let mut best_d = f64::MAX;
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                for dy in [0, -1, 1] {
                    let (x, y, z) = (bx + dx, by + dy, bz + dz);
                    if !w.loaded(x, z) || !w.block(x, y, z).upright() {
                        continue;
                    }
                    // The first upright block of the column decides.
                    let Some(t) = squirrel::trunk_at(w, [x, y, z]).filter(|t| t.height() >= squirrel::MIN_TRUNK && Some(*t) != self.trunk) else { break };
                    let y = clamp(here.y, f64::from(t.base_y), f64::from(t.top_y) + 1.0 - f64::from(b.height) * 0.5);
                    for s in SIDES {
                        let at = cling(w, b, &t, s, y);
                        let d = at.distance_to(here);
                        if d < best_d && d <= f64::from(radius) + 0.8 && clear(w, b, at) && (line_clear(w, b, here, at) || !clear(w, b, here)) {
                            best = Some((t, s, at));
                            best_d = d;
                        }
                    }
                    break;
                }
            }
        }
        let Some((t, s, at)) = best else { return false };
        let inside = !clear(w, b, here);
        self.enter(b);
        self.trunk = Some(t);
        self.side = s;
        if inside {
            // Inside a block (a rescue): straight onto the clinging place, a run from in there would be stopped at
            // once.
            b.set_pos(at);
            b.face(squirrel::climb_yaw(s));
        } else {
            self.legs.push_back(Leg { kind: MotionKind::RUN, to: at, ticks: run_ticks(here, at, RUN_SPEED), arc: 0.0, trunk: Some(t), side: s, ground: false });
        }
        true
    }

    /// `rescue`: on the ground mode with the hitbox not free (inside the leaves of a crown after a load or a fall, a
    /// block placed into it): the trunk next to it ([`TreeMotion::grab`]), else a free place near
    /// ([`TreeMotion::free_near`]). True when it moved.
    pub fn rescue(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody) -> bool {
        if self.active() || free(w, b, b.pos) {
            return false;
        }
        if self.grab(w, b, 2) {
            return true;
        }
        match self.free_near(w, b, b.pos, true) {
            Some(p) => {
                b.set_pos(p);
                true
            }
            None => false,
        }
    }

    // ------------------------------------------------------------------ mode changes

    /// `enter`: the tree mode begins (the navigation stops, the physics lets go of the body), the legs start anew.
    fn enter(&mut self, b: &mut TreeBody) {
        if self.kind == MotionKind::GROUND {
            b.entered = true;
            self.kind = MotionKind::CLING;
        }
        self.legs.clear();
        self.leg = None;
    }

    /// `land`: ends the tree mode at a free place near (on top of the leaves of a bush when its box is in one, or a
    /// little aside). With no free place near it keeps clinging to its trunk when the trunk is there (the mind tries
    /// again later); only without a trunk it lets go where it is ([`TreeMotion::rescue`] takes over on the ground).
    fn land(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody) {
        if let Some(p) = self.free_near(w, b, b.pos, true) {
            b.set_pos(p);
            self.exit(b);
            return;
        }
        if self.trunk.is_some_and(|t| squirrel::holds(w, &t, b.pos.y + 0.2)) && clear(w, b, b.pos) {
            self.legs.clear();
            self.leg = None;
            self.kind = MotionKind::CLING;
            return;
        }
        self.exit(b);
    }

    fn exit(&mut self, b: &mut TreeBody) {
        self.legs.clear();
        self.leg = None;
        self.trunk = None;
        b.fall_distance = 0.0;
        self.kind = MotionKind::GROUND;
    }

    /// `drop`: lets go: the tree mode ends at a free place near and the squirrel falls; deep in a crown it keeps
    /// clinging instead.
    pub fn drop(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody) {
        if self.active() {
            self.land(w, b);
        }
    }

    /// `halt`: stops the legs still to come; the squirrel clings where it is when it is at the bark, else it takes a
    /// trunk next to it or drops (a leap or a run onto a trunk stopped in the air).
    pub fn halt(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody) {
        self.legs.clear();
        self.leg = None;
        if self.active() {
            if self.trunk.is_some_and(|t| squirrel::holds(w, &t, b.pos.y + 0.2) && self.near_bark(w, b, &t)) {
                self.kind = MotionKind::CLING;
            } else if !self.grab(w, b, 2) {
                self.drop(w, b);
            }
        }
    }

    /// `nearBark`: within [`AT_BARK`] blocks of the clinging place of one of the trunk's sides (a run onto the trunk
    /// stopped on its way from the ground is not).
    fn near_bark(&self, w: &dyn FaunaWorld, b: &TreeBody, t: &Trunk) -> bool {
        SIDES.iter().any(|&s| b.pos.horizontal(cling(w, b, t, s, b.pos.y)) <= AT_BARK)
    }

    /// `tryCatch`: a falling squirrel on the ground mode (more than [`CATCH_FALL`] blocks of fall) grabs an upright
    /// trunk whose clinging place on the side towards it is within [`CATCH_REACH`] blocks and clear: the tree mode
    /// starts there, clinging.
    pub fn try_catch(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody) -> bool {
        if self.active() || b.on_ground || b.fall_distance < CATCH_FALL {
            return false;
        }
        let here = b.pos;
        let (bx, by, bz) = (floor_int(here.x), floor_int(here.y + 0.2), floor_int(here.z));
        for dx in -1..=1 {
            for dz in -1..=1 {
                let Some(t) = squirrel::trunk_at(w, [bx + dx, by, bz + dz]) else { continue };
                let s = squirrel::side_towards(t.x, t.z, here.x, here.z);
                let at = cling(w, b, &t, s, here.y);
                if here.horizontal(at) <= CATCH_REACH && clear(w, b, at) {
                    self.enter(b);
                    self.trunk = Some(t);
                    self.side = s;
                    b.set_pos(at);
                    b.fall_distance = 0.0;
                    b.face(squirrel::climb_yaw(s));
                    return true;
                }
            }
        }
        false
    }

    // ------------------------------------------------------------------ tick

    /// `tick`: one tick of the tree mode (nothing on the ground).
    pub fn tick(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody) {
        if !self.active() {
            return;
        }
        b.fall_distance = 0.0;
        b.on_ground = false;
        if self.leg.is_none() {
            self.leg = self.legs.pop_front();
            self.leg_from = b.pos;
            self.leg_tick = 0;
            if let Some(l) = self.leg {
                if l.trunk.is_some() || l.kind == MotionKind::LEAP {
                    self.trunk = l.trunk;
                }
                self.kind = l.kind;
            }
        }
        let Some(l) = self.leg else {
            self.kind = MotionKind::CLING;
            self.hold(w, b);
            return;
        };
        let before = b.pos;
        let (next, done) = match (l.kind, l.trunk) {
            (MotionKind::CLIMB | MotionKind::DESCEND, Some(t)) => {
                let up = l.kind == MotionKind::CLIMB;
                let mut y = before.y + if up { self.speed } else { -self.speed };
                let done = if up { y >= l.to.y } else { y <= l.to.y };
                if done {
                    y = l.to.y;
                }
                b.face(if up { squirrel::climb_yaw(self.side) } else { squirrel::descend_yaw(self.side) });
                (cling(w, b, &t, self.side, y), done)
            }
            _ => {
                self.leg_tick += 1;
                let t = (f64::from(self.leg_tick) / f64::from(l.ticks.max(1))).min(1.0);
                let next = if l.kind == MotionKind::LEAP { squirrel::arc(self.leg_from, l.to, t, l.arc) } else { self.leg_from.lerp(l.to, t) };
                if next.distance_sqr(before) > 1.0e-6 {
                    b.face(squirrel::yaw_facing(next.x - before.x, next.z - before.z));
                }
                (next, self.leg_tick >= l.ticks)
            }
        };
        if !clear(w, b, next) {
            if l.kind == MotionKind::DESCEND && l.trunk.is_none_or(|t| before.y <= f64::from(t.base_y) + 1.6) {
                // The ground (or a root, a stone) under the next step: the descent ends here.
                self.land(w, b);
                return;
            }
            // Higher up a branch of the trunk (or of another tree) blocks the way: it clings there, and the mind
            // tries another side.
            if l.kind == MotionKind::LEAP && l.ground {
                self.land(w, b);
                return;
            }
            self.halt(w, b);
            return;
        }
        b.set_pos(next);
        if done {
            self.leg = None;
            if l.trunk.is_some() {
                self.side = l.side;
            }
            if l.ground {
                self.land(w, b);
            } else if self.legs.is_empty() {
                self.kind = MotionKind::CLING;
                b.face(squirrel::climb_yaw(self.side));
            }
        }
    }

    /// `hold`: clinging still: every [`HOLD_CHECK`] ticks a check that the trunk is still there and the place clear,
    /// else it takes another trunk next to it ([`TreeMotion::grab`]) or lets go from a free place near.
    fn hold(&mut self, w: &dyn FaunaWorld, b: &mut TreeBody) {
        if (b.age + i64::from(b.id)) % HOLD_CHECK != 0 {
            return;
        }
        let holds = self.trunk.is_some_and(|t| squirrel::holds(w, &t, b.pos.y + 0.2)) && clear(w, b, b.pos);
        if !holds && !self.grab(w, b, 2) {
            if let Some(p) = self.free_near(w, b, b.pos, true) {
                b.set_pos(p);
            }
            self.exit(b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::profile::Species;
    use super::super::world::{Block, BlockKind, Log, LogOrientation};
    use pf_core::habitat::HabitatBiome;
    use std::collections::HashMap;

    /// Flat ground (its top at y 65) with the blocks set on it: vanilla logs, leaves, stone.
    #[derive(Default)]
    struct Grove {
        blocks: HashMap<[i32; 3], Block>,
    }

    const LOG: Block = Block {
        kind: BlockKind::Other,
        log: Some(Log { radius_px: None, orientation: LogOrientation::Upright }),
        collision_top: Some(1.0),
        sturdy_top: true,
        replaceable: false,
        ..Block::AIR
    };
    const LEAVES: Block = Block { kind: BlockKind::Other, leaves: true, collision_top: Some(1.0), replaceable: false, ..Block::AIR };
    const STONE: Block = Block { kind: BlockKind::Other, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR };

    impl Grove {
        /// An upright trunk on the ground, `height` blocks tall.
        fn trunk(mut self, x: i32, z: i32, height: i32) -> Grove {
            for y in 65..65 + height {
                self.blocks.insert([x, y, z], LOG);
            }
            self
        }

        fn set(mut self, p: [i32; 3], b: Block) -> Grove {
            self.blocks.insert(p, b);
            self
        }

        /// Leaves in a box of blocks (where nothing stands yet).
        fn leaves(mut self, from: [i32; 3], to: [i32; 3]) -> Grove {
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    for z in from[2]..=to[2] {
                        self.blocks.entry([x, y, z]).or_insert(LEAVES);
                    }
                }
            }
            self
        }
    }

    impl FaunaWorld for Grove {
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
        fn block(&self, x: i32, y: i32, z: i32) -> Block {
            if y < 65 {
                return Block { kind: BlockKind::GrassBlock, spawnable_on: true, collision_top: Some(1.0), sturdy_top: true, replaceable: false, ..Block::AIR };
            }
            self.blocks.get(&[x, y, z]).copied().unwrap_or(Block::AIR)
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

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance_to(b) < 1.0e-9
    }

    fn body(pos: Vec3) -> TreeBody {
        let (w, h) = Species::RedSquirrel.size(false);
        TreeBody::at(pos, 0.0, w, h)
    }

    /// Ticks the motion until it is not busy (at most `limit` ticks); the kinds of the legs it went through.
    fn run(m: &mut TreeMotion, w: &Grove, b: &mut TreeBody, limit: usize) -> Vec<MotionKind> {
        let mut kinds = Vec::new();
        for _ in 0..limit {
            b.age += 1;
            let before = b.pos;
            m.tick(w, b);
            assert!(b.pos.distance_to(before) < 0.6, "a jump from {before:?} to {:?}", b.pos);
            if kinds.last() != Some(&m.kind()) {
                kinds.push(m.kind());
            }
            if !m.busy() {
                break;
            }
        }
        kinds
    }

    #[test]
    fn it_runs_to_the_bark_climbs_and_clings() {
        let w = Grove::default().trunk(3, 0, 8);
        let t = squirrel::trunk_at(&w, [3, 66, 0]).unwrap();
        let mut b = body(Vec3::new(1.5, 65.0, 0.5));
        let mut m = TreeMotion::default();
        assert!(m.attach(&w, &mut b, t, Side::WEST) && b.entered && m.active());
        assert!((m.climb(&w, &b, 70.0, squirrel::CLIMB_SPEED) - 70.0).abs() < 1e-9);
        let kinds = run(&mut m, &w, &mut b, 200);
        assert_eq!(kinds, [MotionKind::RUN, MotionKind::CLIMB, MotionKind::CLING]);
        // On the west side, a bark gap off the log, at the height the climb reached, facing the trunk (east).
        assert!((b.pos.x - (3.0 - squirrel::HALF_WIDTH - squirrel::BARK_GAP)).abs() < 1e-9 && b.pos.z == 0.5, "{:?}", b.pos);
        assert!((b.pos.y - 70.0).abs() < 1e-9 && m.height_on_trunk(&b) > 4.9);
        assert_eq!((b.yaw, m.side(), m.trunk()), (squirrel::climb_yaw(Side::WEST), Side::WEST, Some(t)));
        assert_eq!(m.step(&b), TreeStep::Hold { at: b.pos, yaw: b.yaw });
        // A fleeing climb is twice as fast.
        let mut slow = (m.clone(), b);
        let mut fast = (m.clone(), b);
        slow.0.climb(&w, &slow.1, 72.0, squirrel::CLIMB_SPEED);
        fast.0.climb(&w, &fast.1, 72.0, squirrel::FLEE_CLIMB_SPEED);
        slow.0.tick(&w, &mut slow.1);
        fast.0.tick(&w, &mut fast.1);
        assert!((fast.1.pos.y - b.pos.y - 2.0 * (slow.1.pos.y - b.pos.y)).abs() < 1e-9);
        // The climb ends half a body under the top of the trunk.
        m.climb(&w, &b, 90.0, squirrel::FLEE_CLIMB_SPEED);
        run(&mut m, &w, &mut b, 200);
        assert!(b.pos.y <= 73.0 - 0.45 * 0.5 + 1e-6 && b.pos.y > 72.5, "{:?}", b.pos);
    }

    #[test]
    fn a_trunk_out_of_reach_or_walled_in_is_not_taken() {
        let w = Grove::default().trunk(3, 0, 8);
        let t = squirrel::trunk_at(&w, [3, 66, 0]).unwrap();
        // Too far from the clinging place.
        let mut b = body(Vec3::new(0.2, 65.0, 0.5));
        let mut m = TreeMotion::default();
        assert!(!m.attach(&w, &mut b, t, Side::WEST) && !m.active() && !b.entered);
        // A wall of stone against the west side, higher than the hop onto a trunk: only the other sides are free.
        let w = Grove::default().trunk(3, 0, 8).set([2, 65, 0], STONE).set([2, 66, 0], STONE).set([2, 67, 0], STONE);
        let mut b = body(Vec3::new(3.5, 65.0, -1.0));
        assert!(!m.attach(&w, &mut b, t, Side::WEST));
        assert!(m.attach(&w, &mut b, t, Side::NORTH) && m.side() == Side::NORTH);
        // Over a low stone it hops first: a run straight up, then across to the bark.
        let w = Grove::default().trunk(3, 0, 8).set([2, 65, 0], STONE);
        let mut b = body(Vec3::new(1.7, 65.0, 0.5));
        let mut m = TreeMotion::default();
        assert!(m.attach(&w, &mut b, t, Side::WEST));
        assert_eq!(run(&mut m, &w, &mut b, 60), [MotionKind::RUN, MotionKind::CLING]);
        assert!(b.pos.y >= 66.0 && b.pos.y < 66.01 && b.pos.x > 2.7, "{:?}", b.pos);
    }

    #[test]
    fn it_goes_around_the_trunk_by_the_corners() {
        let w = Grove::default().trunk(3, 0, 8);
        let t = squirrel::trunk_at(&w, [3, 66, 0]).unwrap();
        let mut b = body(Vec3::new(1.5, 65.0, 0.5));
        let mut m = TreeMotion::default();
        assert!(m.attach(&w, &mut b, t, Side::WEST));
        m.climb(&w, &b, 69.0, squirrel::CLIMB_SPEED);
        run(&mut m, &w, &mut b, 200);
        let y = b.pos.y;
        // To the next side: through the corner, never into the log.
        assert!(!m.switch_side(&w, &b, Side::WEST), "the side it is on");
        assert!(m.switch_side(&w, &b, Side::NORTH) && m.busy());
        assert!(!m.switch_side(&w, &b, Side::EAST) && !m.descend(&w, &b, squirrel::CLIMB_SPEED), "busy");
        assert_eq!(run(&mut m, &w, &mut b, 60), [MotionKind::RUN, MotionKind::CLING]);
        assert_eq!((m.side(), b.yaw), (Side::NORTH, squirrel::climb_yaw(Side::NORTH)));
        assert!(near(b.pos, squirrel::cling_point(&w, &t, Side::NORTH, y, b.height)), "{:?}", b.pos);
        // To the opposite side: through both corners, clockwise.
        assert!(m.switch_side(&w, &b, Side::SOUTH));
        let mut east = false;
        for _ in 0..80 {
            m.tick(&w, &mut b);
            east |= b.pos.x > 4.0;
            assert!(clear(&w, &b, b.pos));
            if !m.busy() {
                break;
            }
        }
        assert!(east && m.side() == Side::SOUTH && near(b.pos, squirrel::cling_point(&w, &t, Side::SOUTH, y, b.height)));
        // A block against the east side: no way around there.
        let w = Grove::default().trunk(3, 0, 8).set([4, 69, 0], STONE);
        assert!(!m.switch_side(&w, &b, Side::EAST));
    }

    #[test]
    fn it_leaps_to_the_next_trunk_through_the_leaves() {
        // Two trunks three blocks apart, their crowns closed over and between them.
        let w = Grove::default().trunk(3, 0, 8).trunk(7, 0, 8).leaves([1, 69, -2], [9, 73, 2]);
        let (a, c) = (squirrel::trunk_at(&w, [3, 66, 0]).unwrap(), squirrel::trunk_at(&w, [7, 66, 0]).unwrap());
        let mut b = body(Vec3::new(1.5, 65.0, 0.5));
        let mut m = TreeMotion::default();
        assert!(m.attach(&w, &mut b, a, Side::WEST));
        m.climb(&w, &b, 70.0, squirrel::CLIMB_SPEED);
        run(&mut m, &w, &mut b, 200);
        assert!(!m.leap(&w, &b, a), "its own trunk");
        // The leap starts on the side that faces the target: around the trunk first.
        assert!(m.leap(&w, &b, c));
        let kinds = run(&mut m, &w, &mut b, 200);
        assert_eq!(kinds, [MotionKind::RUN, MotionKind::LEAP, MotionKind::CLING]);
        assert_eq!((m.trunk(), m.side()), (Some(c), Side::WEST));
        assert!(near(b.pos, squirrel::cling_point(&w, &c, Side::WEST, b.pos.y, b.height)) && (b.pos.y - 70.0).abs() < 1e-6, "{:?}", b.pos);
        assert_eq!(b.yaw, squirrel::climb_yaw(Side::WEST));
        // It passed through leaves: the place is clear but not free.
        assert!(clear(&w, &b, b.pos) && !free(&w, &b, b.pos));
        // A trunk too far, and one behind a wall, are no leap.
        let far = Trunk { x: 13, z: 0, base_y: 65, top_y: 72 };
        assert!(!m.leap(&w, &b, far));
        let w = Grove::default().trunk(3, 0, 8).trunk(7, 0, 8).set([5, 70, 0], STONE).set([5, 71, 0], STONE).set([5, 72, 0], STONE).set([5, 73, 0], STONE);
        let mut back = m.clone();
        assert!(!back.leap(&w, &b, a) && !back.busy());
    }

    #[test]
    fn it_descends_head_first_to_the_ground() {
        let w = Grove::default().trunk(3, 0, 8);
        let t = squirrel::trunk_at(&w, [3, 66, 0]).unwrap();
        let mut b = body(Vec3::new(1.5, 65.0, 0.5));
        let mut m = TreeMotion::default();
        assert!(m.attach(&w, &mut b, t, Side::WEST));
        m.climb(&w, &b, 70.0, squirrel::CLIMB_SPEED);
        run(&mut m, &w, &mut b, 200);
        assert!(m.descend(&w, &b, squirrel::CLIMB_SPEED));
        b.placed = false;
        let mut yaws = Vec::new();
        for _ in 0..200 {
            m.tick(&w, &mut b);
            if m.kind() == MotionKind::DESCEND {
                yaws.push(b.yaw);
            }
            if !m.active() {
                break;
            }
        }
        // Head first: turned away from the trunk all the way; then on the ground, free, the body the game's again.
        assert!(!yaws.is_empty() && yaws.iter().all(|&y| y == squirrel::descend_yaw(Side::WEST)));
        assert!(!m.active() && m.trunk().is_none() && b.pos.y < 65.2 && free(&w, &b, b.pos), "{:?}", b.pos);
        assert_eq!(m.step(&b), TreeStep::Release { at: b.pos });
        b.placed = false;
        m.tick(&w, &mut b);
        assert_eq!(m.step(&b), TreeStep::Ground);
    }

    #[test]
    fn a_blocked_descent_ends_in_a_jump_down_or_a_drop() {
        // A stone ring around the trunk under the squirrel: no side leads down, and the jump out from the bark lands
        // on the first thing under it, the ring.
        let mut w = Grove::default().trunk(3, 0, 10);
        for (dx, dz) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
            w = w.set([3 + dx, 68, dz], STONE);
        }
        let t = squirrel::trunk_at(&w, [3, 66, 0]).unwrap();
        let mut m = TreeMotion::default();
        let mut b = body(squirrel::cling_point(&w, &t, Side::WEST, 69.0, 0.45));
        b.on_ground = false;
        b.fall_distance = 2.0;
        // It caught the trunk in a fall.
        assert!(m.try_catch(&w, &mut b) && m.kind() == MotionKind::CLING && b.fall_distance == 0.0);
        assert!(!m.descend(&w, &b, squirrel::CLIMB_SPEED));
        assert!(m.jump_down(&w, &b));
        let kinds = run(&mut m, &w, &mut b, 100);
        assert_eq!(kinds, [MotionKind::LEAP, MotionKind::GROUND]);
        assert!(near(b.pos, Vec3::new(2.5, 69.0, 0.5)) && free(&w, &b, b.pos), "{:?}", b.pos);
        assert_eq!(m.step(&b), TreeStep::Release { at: b.pos });
        // A drop: off the bark at once, at a free place.
        let w = Grove::default().trunk(3, 0, 10);
        let mut m = TreeMotion::default();
        let mut b = body(squirrel::cling_point(&w, &t, Side::WEST, 69.0, 0.45));
        b.on_ground = false;
        b.fall_distance = 2.0;
        assert!(m.try_catch(&w, &mut b));
        m.drop(&w, &mut b);
        assert!(!m.active() && matches!(m.step(&b), TreeStep::Release { .. }));
    }

    #[test]
    fn a_fall_is_caught_only_near_a_trunk() {
        let w = Grove::default().trunk(3, 0, 10);
        let mut m = TreeMotion::default();
        // On the ground, or after a short fall: nothing.
        let mut b = body(Vec3::new(2.6, 69.0, 0.5));
        assert!(!m.try_catch(&w, &mut b));
        b.on_ground = false;
        b.fall_distance = 1.0;
        assert!(!m.try_catch(&w, &mut b));
        // Too far from the bark.
        let mut far = body(Vec3::new(1.2, 69.0, 0.5));
        far.on_ground = false;
        far.fall_distance = 3.0;
        assert!(!m.try_catch(&w, &mut far));
        b.fall_distance = 3.0;
        assert!(m.try_catch(&w, &mut b) && b.placed && b.entered);
        assert_eq!((m.side(), b.yaw), (Side::WEST, squirrel::climb_yaw(Side::WEST)));
    }

    #[test]
    fn deep_in_a_crown_it_keeps_clinging_and_a_felled_trunk_lets_it_go() {
        // A trunk in a block of leaves: no free place within reach of the squirrel high in it.
        let w = Grove::default().trunk(3, 0, 12).leaves([-2, 68, -5], [8, 78, 5]);
        let t = squirrel::trunk_at(&w, [3, 66, 0]).unwrap();
        let mut m = TreeMotion::default();
        let mut b = body(Vec3::new(1.5, 65.0, 0.5));
        assert!(m.attach(&w, &mut b, t, Side::WEST));
        m.climb(&w, &b, 73.0, squirrel::CLIMB_SPEED);
        run(&mut m, &w, &mut b, 300);
        let at = b.pos;
        m.drop(&w, &mut b);
        assert!(m.active() && m.kind() == MotionKind::CLING && b.pos == at, "it lets go only where it is free");
        // The trunk is felled: at its next check it lets go where it is (nothing free near), and a rescue finds
        // nothing either.
        let w = Grove::default().leaves([-2, 68, -5], [8, 78, 5]);
        for age in 0..HOLD_CHECK {
            b.age = age;
            m.tick(&w, &mut b);
        }
        assert!(!m.active() && b.pos == at);
        assert!(!m.rescue(&w, &mut b));
        // With another trunk beside it, it takes that one instead.
        let w = Grove::default().trunk(3, 0, 12).trunk(1, 0, 12).leaves([-2, 68, -5], [8, 78, 5]);
        let mut m = TreeMotion::default();
        let mut b = body(Vec3::new(2.0, 73.0, 1.5));
        assert!(!free(&w, &b, b.pos) && m.rescue(&w, &mut b) && m.active());
        run(&mut m, &w, &mut b, 60);
        assert!(m.kind() == MotionKind::CLING && m.trunk().is_some());
        // On top of a bush: the free place above it.
        let w = Grove::default().leaves([0, 65, 0], [0, 65, 0]);
        let mut m = TreeMotion::default();
        let mut b = body(Vec3::new(0.5, 65.5, 0.5));
        assert!(m.rescue(&w, &mut b) && !m.active());
        assert!((b.pos.y - 66.0).abs() < 1e-9 && m.step(&b) == TreeStep::Release { at: b.pos });
    }

    #[test]
    fn a_block_put_in_the_way_stops_a_climb_at_the_bark() {
        let w = Grove::default().trunk(3, 0, 10);
        let t = squirrel::trunk_at(&w, [3, 66, 0]).unwrap();
        let mut m = TreeMotion::default();
        let mut b = body(Vec3::new(1.5, 65.0, 0.5));
        assert!(m.attach(&w, &mut b, t, Side::WEST));
        assert!(m.climb(&w, &b, 73.0, squirrel::CLIMB_SPEED) > 72.0);
        // A block is put against the bark above it after the plan.
        let w = Grove::default().trunk(3, 0, 10).set([2, 70, 0], STONE);
        run(&mut m, &w, &mut b, 300);
        assert!(m.kind() == MotionKind::CLING && !m.busy() && b.pos.y < 70.0 - 0.45 + 1e-9 && b.pos.y > 69.0, "{:?}", b.pos);
        // A new climb reaches no higher.
        assert!(m.climb(&w, &b, 73.0, squirrel::CLIMB_SPEED) < b.pos.y + 0.5 && !m.busy());
    }

    #[test]
    fn it_hops_onto_a_lying_log() {
        let lying = Block { log: Some(Log { radius_px: None, orientation: LogOrientation::Lying }), ..LOG };
        let w = Grove::default().set([2, 65, 0], lying);
        let mut m = TreeMotion::default();
        let mut b = body(Vec3::new(1.2, 65.0, 0.5));
        let top = Vec3::new(2.5, 66.0, 0.5);
        assert!(m.hop_onto(&w, &mut b, top) && b.entered);
        let kinds = run(&mut m, &w, &mut b, 40);
        assert_eq!(kinds, [MotionKind::LEAP, MotionKind::GROUND]);
        assert!(near(b.pos, top), "{:?}", b.pos);
        // Too far, or too high.
        let mut b = body(Vec3::new(0.0, 65.0, 0.5));
        assert!(!m.hop_onto(&w, &mut b, top));
        let mut b = body(Vec3::new(1.2, 64.5, 0.5));
        assert!(!m.hop_onto(&w, &mut b, top));
    }
}
