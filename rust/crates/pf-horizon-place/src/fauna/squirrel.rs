//! The red squirrel (Java `entity/squirrel/RedSquirrel`, `SquirrelMind`, `TreeGeometry`, `TreeSpace`; step FA5).
//!
//! **Look.** Two colour morphs, the rufous one and the dark brown one (saved in `Dark`; drawn at spawn:
//! [`DARK_MOUNTAIN`] in the montane spruce and the fir forests, [`DARK_ELSEWHERE`] elsewhere), each in a summer and a
//! winter coat (the winter coat has the ear tufts). While eating it holds a pine cone (in the conifer forests,
//! [`cone_forest`]) or a hazelnut. Textures `<red|dark>_<summer|winter>`; drawn at [`MODEL_SCALE`].
//!
//! **Life** ([`SquirrelMind`]): diurnal (the summer day, the short winter day: [`super::rhythm::schedule`]); it feeds on
//! the ground ([`GROUND_FEED`] of the feeding bouts, hopping between feeding stops and onto lying logs) and in the
//! crowns (a cone); moving is a series of leaps between trunks or a run to another tree and up it; it rests and sleeps
//! high on a trunk in the crown (its drey). It flees from a player, an alarm or a hurt up the nearest trunk (those
//! towards the threat last) to at least [`SAFE_HEIGHT`] blocks, round to the far side of its trunk, or into the next
//! crown. Alone, no young. Java has no caching for the squirrel (only the jay hides acorns, [`super::jay`]).
//!
//! **Climbing targets.** The trunks it climbs ([`trunks_near`]), the trunks it leaps to ([`leap_targets`]), the lying
//! logs it runs onto ([`lying_log_near`]) and the clinging place on a trunk ([`cling_point`]) are pure functions of
//! the blocks; the moves themselves (`TreeMotion`: the legs of the tree mode with their collision checks) are
//! [`super::tree_motion`], which the mind reaches through its body ([`SquirrelBody`]).

use super::alarm::AnimalAlarm;
use super::profile::{period_index, Activity, Period, Species};
use super::random::{next_int_between, FaunaRandom};
use super::rhythm::schedule;
use super::world::{standable, surface, Aabb, Block, FaunaWorld};
use super::{Action, State, SubSeason, Vec3};
use pf_core::habitat::HabitatBiome;
use pf_core::habitat::HabitatBiome::*;
use pf_core::jmath;

/// Bones the renderer hides: the winter ear tufts and the two foods.
pub const TUFTS: &str = "tuft_left,tuft_right";
pub const CONE: &str = "food_cone";
pub const NUT: &str = "food_nut";
/// Share of the dark morph in the montane spruce and the fir forests, and elsewhere.
pub const DARK_MOUNTAIN: f32 = 0.4;
pub const DARK_ELSEWHERE: f32 = 0.15;
/// Fall (blocks) its own moves stay within (a jump down, a drop from the trunk).
pub const SAFE_FALL: f64 = 10.0;
/// Fall (blocks) it takes without damage (the attribute `SAFE_FALL_DISTANCE`).
pub const HARMLESS_FALL: f64 = 40.0;
/// Its step height (a lying log of radius 7 px is 0.94 blocks high).
pub const STEP: f64 = 1.0;
/// Speed above which a moving squirrel on the ground hops instead of walking (blocks per tick, horizontal).
pub const HOP_SPEED: f64 = 0.09;
/// The render scale of the model (`RedSquirrelRenderer.MODEL_SCALE`; shadow radius 0.2).
pub const MODEL_SCALE: f32 = 0.5;
/// Ticks between two checks on the ground mode that its hitbox is free (`TreeMotion.rescue`).
pub const RESCUE_CHECK: i32 = 10;

// ------------------------------------------------------------------ look

/// The habitats with cones to eat (the conifer forests and the mixed ones).
pub fn cone_forest(b: Option<HabitatBiome>) -> bool {
    matches!(
        b,
        Some(
            DRY_PINE_FOREST
                | FRESH_PINE_FOREST
                | COASTAL_PINE_FOREST
                | MOIST_PINE_FOREST
                | BOG_WOODLAND
                | MIXED_PINE_FOREST
                | MIXED_FOREST
                | UPLAND_FIR_FOREST
                | MONTANE_SPRUCE_FOREST
        )
    )
}

/// The share of the dark morph in a habitat.
pub fn dark_share(b: Option<HabitatBiome>) -> f32 {
    if matches!(b, Some(MONTANE_SPRUCE_FOREST | UPLAND_FIR_FOREST)) { DARK_MOUNTAIN } else { DARK_ELSEWHERE }
}

/// `RedSquirrel.finalizeSpawn` with its own random, at the habitat of its column: (dark morph, eats cones).
pub fn finalize_spawn(r: &mut dyn FaunaRandom, b: Option<HabitatBiome>) -> (bool, bool) {
    (r.next_float() < dark_share(b), cone_forest(b))
}

/// The texture variant of a morph and a coat.
pub fn variant(dark: bool, winter: bool) -> String {
    format!("{}_{}", if dark { "dark" } else { "red" }, if winter { "winter" } else { "summer" })
}

/// Every texture variant of the red squirrel.
pub fn variants() -> Vec<String> {
    vec![variant(false, false), variant(false, true), variant(true, false), variant(true, true)]
}

/// The bones the renderer hides: the tufts in summer, the food it does not hold (both when it does not eat).
pub fn hidden_bones(winter: bool, eating: bool, cone: bool) -> String {
    let mut hidden = Vec::new();
    if !winter {
        hidden.push(TUFTS);
    }
    if !eating || !cone {
        hidden.push(CONE);
    }
    if !eating || cone {
        hidden.push(NUT);
    }
    hidden.join(",")
}

/// The look keys of the fauna report.
pub fn looks(dark: bool, winter: bool) -> Vec<&'static str> {
    vec![if dark { "dark_morph" } else { "red_morph" }, if winter { "winter_coat" } else { "summer_coat" }]
}

/// The kind of the leg of the tree mode (`TreeMotion.Kind`, synchronized for the animation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MotionKind {
    GROUND,
    RUN,
    CLIMB,
    DESCEND,
    LEAP,
    CLING,
}

/// `RedSquirrel.state`: on the ground the common state; in the tree climbing, moving (or fleeing) on a run or a leap,
/// else its action (`IN_TREE` without one).
pub fn state(kind: MotionKind, moving: bool, fleeing: bool, action: Action) -> State {
    match kind {
        MotionKind::GROUND => State::of(moving, fleeing, action),
        MotionKind::CLIMB | MotionKind::DESCEND => State::CLIMBING,
        MotionKind::RUN | MotionKind::LEAP => {
            if fleeing {
                State::FLEEING
            } else {
                State::MOVING
            }
        }
        MotionKind::CLING => match action {
            Action::EAT => State::GRAZING,
            Action::REST => State::RESTING,
            Action::ALERT => State::ALERT,
            _ => State::IN_TREE,
        },
    }
}

/// `RedSquirrel.animate` with `Display.AUTO` (the controller is frozen, speed 0, while it clings).
pub fn animation(kind: MotionKind, moving: bool, horizontal_speed: f64, action: Action) -> &'static str {
    match kind {
        MotionKind::CLIMB | MotionKind::CLING => "move.climb",
        MotionKind::DESCEND => "move.descend",
        MotionKind::LEAP => "move.jump",
        MotionKind::RUN => "move.hop",
        MotionKind::GROUND if moving => {
            if horizontal_speed > HOP_SPEED {
                "move.hop"
            } else {
                "move.walk"
            }
        }
        MotionKind::GROUND => match action {
            Action::EAT => "misc.eat",
            Action::REST => "misc.rest",
            Action::ALERT => "misc.alert",
            _ => "misc.idle",
        },
    }
}

// ------------------------------------------------------------------ geometry (TreeGeometry)

/// Half the width of the squirrel's hitbox (blocks).
pub const HALF_WIDTH: f64 = 0.2;
/// Air between the bark and the hitbox of a clinging squirrel (blocks).
pub const BARK_GAP: f64 = 0.02;
/// Half the width of a vanilla log (blocks).
pub const VANILLA_LOG_HALF: f64 = 0.5;
/// Shortest and longest leap between two trunks (horizontal blocks).
pub const MIN_LEAP: f64 = 1.0;
pub const MAX_LEAP: f64 = 4.0;
/// Largest drop and largest rise of a leap (blocks).
pub const MAX_LEAP_DROP: f64 = 3.0;
pub const MAX_LEAP_RISE: f64 = 1.0;
/// Horizontal speed of a leap (blocks per tick).
pub const LEAP_SPEED: f64 = 0.32;
/// Shortest leap in ticks.
pub const MIN_LEAP_TICKS: i32 = 6;
const SHAPE_EPS: f64 = 1.0e-6;
/// Climbing speed (blocks per tick) of a calm squirrel and of a fleeing one (`TreeMotion`).
pub const CLIMB_SPEED: f64 = 0.12;
pub const FLEE_CLIMB_SPEED: f64 = 0.24;
/// How far from the clinging place it takes a trunk (blocks, `TreeMotion.ATTACH_REACH`).
pub const ATTACH_REACH: f64 = 2.0;

/// A cardinal side of a trunk (`Direction` on the horizontal plane).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum Side {
    NORTH,
    EAST,
    SOUTH,
    WEST,
}

impl Side {
    pub fn step_x(self) -> i32 {
        match self {
            Side::EAST => 1,
            Side::WEST => -1,
            _ => 0,
        }
    }

    pub fn step_z(self) -> i32 {
        match self {
            Side::SOUTH => 1,
            Side::NORTH => -1,
            _ => 0,
        }
    }

    pub fn clockwise(self) -> Side {
        match self {
            Side::NORTH => Side::EAST,
            Side::EAST => Side::SOUTH,
            Side::SOUTH => Side::WEST,
            Side::WEST => Side::NORTH,
        }
    }

    pub fn counter_clockwise(self) -> Side {
        self.clockwise().clockwise().clockwise()
    }

    pub fn opposite(self) -> Side {
        self.clockwise().clockwise()
    }
}

/// Distance (blocks) from the axis to the bark of a trunk of the mod of the radius (px).
pub fn trunk_half(radius_px: i32) -> f64 {
    radius_px as f64 / 16.0
}

/// `TreeGeometry.blockHalfOver`: the largest distance from the axis to the bark of one upright block over the share
/// [f0, f1] of its height: its own half width `own` up to `core_top`, and the arm of its upright child above (`arm`,
/// 0 without) from the centre up.
pub fn block_half_over(own: f64, core_top: f64, arm: f64, f0: f64, f1: f64) -> f64 {
    let mut m = 0.0;
    if f0 < core_top + SHAPE_EPS && f1 > -SHAPE_EPS {
        m = own;
    }
    if arm > 0.0 && f0 < 1.0 + SHAPE_EPS && f1 > 0.5 - SHAPE_EPS {
        m = f64::max(m, arm);
    }
    m
}

/// `TreeGeometry.columnHalfOver`: the widest bark of the trunk from `base_y` to `top_y` over the heights [y0, y1]; a
/// span past an end takes the whole nearest block.
pub fn column_half_over(base_y: i32, top_y: i32, y0: f64, y1: f64, block: &dyn Fn(i32, f64, f64) -> f64) -> f64 {
    let b0 = (y0.floor() as i64).clamp(base_y as i64, top_y as i64) as i32;
    let b1 = ((y1 - 1.0e-7).floor() as i64).clamp(base_y as i64, top_y as i64) as i32;
    let mut m: f64 = 0.0;
    for by in b0..=b1 {
        let f0 = (y0 - by as f64).clamp(0.0, 1.0);
        let f1 = (y1 - by as f64).clamp(0.0, 1.0);
        if f1 > f0 {
            m = m.max(block(by, f0, f1));
        }
    }
    if m > 0.0 { m } else { block(b0, 0.0, 1.0) }
}

/// Distance of a clinging squirrel's centre from the axis of a trunk whose bark is `half` from it.
pub fn cling_distance(half: f64) -> f64 {
    half + HALF_WIDTH + BARK_GAP
}

/// The x and z of a squirrel clinging to the trunk of the column (bx, bz) on a side.
pub fn cling_xz(bx: i32, bz: i32, side: Side, half: f64) -> [f64; 2] {
    let d = cling_distance(half);
    [bx as f64 + 0.5 + side.step_x() as f64 * d, bz as f64 + 0.5 + side.step_z() as f64 * d]
}

/// Minecraft yaw (degrees) of an entity facing the horizontal direction (dx, dz); yaw 0 faces +z (south).
pub fn yaw_facing(dx: f64, dz: f64) -> f32 {
    jmath::to_degrees(jmath::atan2(-dx, dz)) as f32
}

/// Yaw of a squirrel climbing up (or clinging to) a trunk on the side: it faces the trunk.
pub fn climb_yaw(side: Side) -> f32 {
    yaw_facing(-side.step_x() as f64, -side.step_z() as f64)
}

/// Yaw of a squirrel going down a trunk head first: it faces away from the trunk.
pub fn descend_yaw(side: Side) -> f32 {
    yaw_facing(side.step_x() as f64, side.step_z() as f64)
}

/// The cardinal side of a trunk at (bx, bz) that looks towards the point (x, z).
pub fn side_towards(bx: i32, bz: i32, x: f64, z: f64) -> Side {
    let dx = x - (bx as f64 + 0.5);
    let dz = z - (bz as f64 + 0.5);
    if dx.abs() >= dz.abs() {
        if dx >= 0.0 { Side::EAST } else { Side::WEST }
    } else if dz >= 0.0 {
        Side::SOUTH
    } else {
        Side::NORTH
    }
}

/// Whether a leap of the horizontal length and height difference (landing minus take-off) is one a squirrel makes.
pub fn leapable(horizontal: f64, dy: f64) -> bool {
    (MIN_LEAP..=MAX_LEAP).contains(&horizontal) && dy >= -MAX_LEAP_DROP && dy <= MAX_LEAP_RISE
}

/// Ticks of a leap of the horizontal length.
pub fn leap_ticks(horizontal: f64) -> i32 {
    MIN_LEAP_TICKS.max((horizontal / LEAP_SPEED).ceil() as i32)
}

/// Height of the top of a leap's arc above the straight line.
pub fn arc_height(horizontal: f64, dy: f64) -> f64 {
    0.4 + 0.15 * horizontal + dy.max(0.0)
}

/// The point of a leap from a to b at the share t (0-1) of its time.
pub fn arc(a: Vec3, b: Vec3, t: f64, height: f64) -> Vec3 {
    let y = a.y + (b.y - a.y) * t + 4.0 * height * t * (1.0 - t);
    Vec3::new(a.x + (b.x - a.x) * t, y, a.z + (b.z - a.z) * t)
}

// ------------------------------------------------------------------ the trees (TreeSpace)

/// Fewest upright blocks of a trunk a squirrel climbs (lower: a stump, a sapling).
pub const MIN_TRUNK: i32 = 4;
/// Longest trunk followed up or down (blocks).
pub const MAX_TRUNK: i32 = 64;

/// An upright trunk: the column and the y of its lowest and highest upright block (`TreeSpace.Trunk`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Trunk {
    pub x: i32,
    pub z: i32,
    pub base_y: i32,
    pub top_y: i32,
}

impl Trunk {
    pub fn height(&self) -> i32 {
        self.top_y - self.base_y + 1
    }

    /// The axis of the trunk at a height.
    pub fn axis(&self, y: f64) -> Vec3 {
        Vec3::new(self.x as f64 + 0.5, y, self.z as f64 + 0.5)
    }
}

/// `TreeSpace.trunkAt`: the trunk the upright block at a position belongs to (followed down and up), or `None`.
pub fn trunk_at(w: &dyn FaunaWorld, p: [i32; 3]) -> Option<Trunk> {
    let [x, y, z] = p;
    if !w.block(x, y, z).upright() {
        return None;
    }
    let mut base = y;
    let mut i = 0;
    while i < MAX_TRUNK && w.block(x, base - 1, z).upright() {
        base -= 1;
        i += 1;
    }
    let mut top = y;
    i = 0;
    while i < MAX_TRUNK && w.block(x, top + 1, z).upright() {
        top += 1;
        i += 1;
    }
    Some(Trunk { x, z, base_y: base, top_y: top })
}

/// `TreeSpace.halfOver`: the widest bark of the trunk's collision over the heights [y0, y1] (a mod trunk block's own
/// part and the arm of its upright child above; a vanilla log 0.5 all the way up).
pub fn half_over(w: &dyn FaunaWorld, t: &Trunk, y0: f64, y1: f64) -> f64 {
    column_half_over(t.base_y, t.top_y, y0, y1, &|by, f0, f1| {
        let b = w.block(t.x, by, t.z);
        let Some(log) = b.log else { return VANILLA_LOG_HALF };
        if log.radius_px.is_none() {
            return log.half();
        }
        let own = log.half();
        let above: Block = w.block(t.x, by + 1, t.z);
        let arm = match above.log {
            Some(a) if a.radius_px.is_some() && above.upright() => a.half(),
            _ => 0.0,
        };
        block_half_over(own, 0.5 + own, arm, f0, f1)
    })
}

/// `TreeMotion.clingPoint`: where a squirrel of the height clings to a trunk on a side with its feet at `y`.
pub fn cling_point(w: &dyn FaunaWorld, t: &Trunk, side: Side, y: f64, height: f32) -> Vec3 {
    let [x, z] = cling_xz(t.x, t.z, side, half_over(w, t, y, y + height as f64));
    Vec3::new(x, y, z)
}

/// `TreeSpace.holds`: whether the trunk is still there at a height (an upright block in its column).
pub fn holds(w: &dyn FaunaWorld, t: &Trunk, y: f64) -> bool {
    let by = y.floor() as i32;
    by >= t.base_y - 1 && by <= t.top_y + 1 && w.block(t.x, by.clamp(t.base_y, t.top_y), t.z).upright()
}

/// `TreeSpace.clear`: no collision of a block other than leaves in the box, no fluid, a loaded chunk.
pub fn clear(w: &dyn FaunaWorld, b: &Aabb) -> bool {
    !w.box_blocked(b, true)
}

/// `TreeSpace.free`: no collision at all (leaves included) and no fluid: where the vanilla physics may take over.
pub fn free(w: &dyn FaunaWorld, b: &Aabb) -> bool {
    !w.box_blocked(b, false)
}

/// `TreeSpace.inCrown`: a leaf block within one block of the point.
pub fn in_crown(w: &dyn FaunaWorld, at: Vec3) -> bool {
    let [cx, cy, cz] = Vec3::new(at.x, at.y + 0.2, at.z).block();
    (-1..=1).any(|dx| (-1..=1).any(|dy| (-1..=1).any(|dz| w.block(cx + dx, cy + dy, cz + dz).leaves)))
}

/// `TreeSpace.trunksNear`: the trunks of at least [`MIN_TRUNK`] blocks whose base is within 2 blocks of `y` and whose
/// column is within `radius` blocks (Chebyshev) of (x, z), nearest rings first; at most `limit`, the scan stops one ring
/// after the first trunk.
pub fn trunks_near(w: &dyn FaunaWorld, x: i32, y: i32, z: i32, radius: i32, limit: usize) -> Vec<Trunk> {
    let mut out: Vec<Trunk> = Vec::new();
    let mut stop_at = i32::MAX;
    let mut r = 0;
    while r <= radius && r <= stop_at && out.len() < limit {
        for dx in -r..=r {
            for dz in -r..=r {
                if dx.abs().max(dz.abs()) != r {
                    continue;
                }
                let (cx, cz) = (x + dx, z + dz);
                for dy in -2..=2 {
                    if !w.loaded(cx, cz) || !w.block(cx, y + dy, cz).upright() {
                        continue;
                    }
                    if let Some(t) = trunk_at(w, [cx, y + dy, cz]) {
                        if t.height() >= MIN_TRUNK && (t.base_y - y).abs() <= 2 && !out.contains(&t) {
                            out.push(t);
                            stop_at = stop_at.min(r + 1);
                        }
                    }
                    break;
                }
            }
        }
        r += 1;
    }
    out
}

/// `TreeSpace.leapTargets`: the trunks a squirrel at height `y` on `from` may leap to: columns 2-5 blocks away whose
/// trunk has an upright block within [`MAX_LEAP_DROP`] below and [`MAX_LEAP_RISE`] above `y`.
pub fn leap_targets(w: &dyn FaunaWorld, from: &Trunk, y: f64, limit: usize) -> Vec<Trunk> {
    let mut out: Vec<Trunk> = Vec::new();
    let yi = y.floor() as i32;
    let mut dx: i32 = -5;
    while dx <= 5 && out.len() < limit {
        let mut dz: i32 = -5;
        while dz <= 5 && out.len() < limit {
            if dx.abs().max(dz.abs()) >= 2 {
                let mut dy = MAX_LEAP_RISE as i32;
                while dy >= -(MAX_LEAP_DROP as i32) {
                    let p = [from.x + dx, yi + dy, from.z + dz];
                    if w.loaded(p[0], p[2]) && w.block(p[0], p[1], p[2]).upright() {
                        if let Some(t) = trunk_at(w, p) {
                            if t.height() >= MIN_TRUNK && !out.contains(&t) {
                                out.push(t);
                            }
                        }
                        break;
                    }
                    dy -= 1;
                }
            }
            dz += 1;
        }
        dx += 1;
    }
    out
}

/// `TreeSpace.lyingLogNear`: a lying log within `radius` blocks of the feet whose top the squirrel can stand on (free
/// above it), as the point of its feet there, or `None` (up to 12 columns drawn).
pub fn lying_log_near(w: &dyn FaunaWorld, feet: [i32; 3], radius: i32, width: f32, height: f32, r: &mut dyn FaunaRandom) -> Option<Vec3> {
    for _ in 0..12 {
        let x = feet[0] + r.next_int(2 * radius + 1) - radius;
        let z = feet[2] + r.next_int(2 * radius + 1) - radius;
        for dy in (-2..=1).rev() {
            let y = feet[1] + dy;
            let b = w.block(x, y, z);
            let Some(log) = b.log.filter(|_| b.lying()) else { continue };
            let top = Vec3::new(x as f64 + 0.5, y as f64 + log.lying_top() + 0.01, z as f64 + 0.5);
            if free(w, &Aabb::at_feet(top, width, height)) {
                return Some(top);
            }
        }
    }
    None
}

// ------------------------------------------------------------------ the mind (SquirrelMind)

pub const BOUT_MIN: i32 = 200;
pub const BOUT_MAX: i32 = 700;
pub const GROUND_FEED: f32 = 0.6;
pub const TREE_RADIUS: i32 = 12;
pub const FLEE_RADIUS: i32 = 12;
/// Height (blocks) above the threat (or above the base of the trunk) at which a fleeing squirrel feels safe.
pub const SAFE_HEIGHT: f64 = 4.0;
/// Ticks a run to a trunk may take.
pub const TO_TREE_TICKS: i64 = 240;
/// Ticks between two decisions (spread by entity id).
pub const THINK: i64 = 10;
/// Sides tried for a descent before the jump down, and the ticks it waits after a failed way down.
pub const DOWN_SIDES: i32 = 3;
pub const DOWN_WAIT: i64 = 100;
/// Ticks a trunk it could not take is left out of its choices.
pub const REFUSED_TICKS: i64 = 200;

/// The squirrel's body: its entity state, its ground navigation and the moves of its tree mode (`TreeMotion`,
/// [`super::tree_motion::TreeMotion`]), as [`super::live`] gives them to the mind.
pub trait SquirrelBody {
    fn entity_id(&self) -> i32;
    fn pos(&self) -> Vec3;
    /// Where it lives (`PolishAnimal.home`).
    fn home(&self) -> Vec3;
    fn time_of_day(&self) -> i64;
    /// The sub-season of its last calendar tick.
    fn sub_season(&self) -> Option<SubSeason>;
    /// The position of the nearest player within its flight distance (`nearestThreat`, [`super::flee::nearest_threat`]).
    fn nearest_threat(&self) -> Option<Vec3>;
    /// Its alarm and flight timers.
    fn alarm(&mut self) -> &mut AnimalAlarm;
    fn action(&self) -> Action;
    fn set_action(&mut self, a: Action);
    fn set_bout(&mut self, a: Activity);
    /// Whether the food it eats is a cone (else a hazelnut).
    fn set_cone(&mut self, cone: bool);
    /// The ground navigation has a path in progress.
    fn path_in_progress(&self) -> bool;
    /// `WalkTarget(target, speed, close_enough)` of the ground navigation.
    fn set_walk_target(&mut self, target: Vec3, speed: f32, close_enough: i32);
    /// `LandRandomPos.getPosAway(squirrel, horizontal, vertical, from)`, drawn from the squirrel's own random.
    fn pos_away(&mut self, from: Vec3, horizontal: i32, vertical: i32, r: &mut dyn FaunaRandom) -> Option<Vec3>;
    // ---- TreeMotion
    fn motion_active(&self) -> bool;
    fn motion_busy(&self) -> bool;
    fn trunk(&self) -> Option<Trunk>;
    fn side(&self) -> Side;
    fn height_on_trunk(&self) -> f64;
    /// Plans a climb to `to_y`; returns the height it will reach.
    fn climb(&mut self, to_y: f64, speed: f64) -> f64;
    fn switch_side(&mut self, to: Side) -> bool;
    fn leap(&mut self, to: Trunk) -> bool;
    fn grab(&mut self, radius: i32) -> bool;
    fn hop_onto(&mut self, top: Vec3) -> bool;
    fn attach(&mut self, t: Trunk, side: Side) -> bool;
    fn descend(&mut self, speed: f64) -> bool;
    fn jump_down(&mut self) -> bool;
    fn drop_off(&mut self);
}

/// The goal of the squirrel's mind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Goal {
    IDLE,
    FORAGE,
    TO_TREE,
    TREE,
    RUN_AWAY,
}

/// What the red squirrel does (`SquirrelMind`): its own state machine, ticked by the entity on the server every tick
/// (deciding every [`THINK`] ticks), in place of a SmartBrainLib brain. See the module comment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SquirrelMind {
    pub goal: Goal,
    pub bout: Activity,
    pub bout_end: i64,
    pub period: Option<usize>,
    pub fleeing: bool,
    pub flight_start: Option<i64>,
    pub threat: Option<Vec3>,
    pub threat_until: i64,
    pub target: Option<Trunk>,
    pub target_side: Side,
    pub goal_until: i64,
    pub next_stop: i64,
    pub log_top: Option<Vec3>,
    pub stuck_tries: i32,
    pub refused: Option<Trunk>,
    pub refused_until: i64,
    pub down_tries: i32,
    pub down_again: i64,
    pub climbed: bool,
}

impl Default for SquirrelMind {
    fn default() -> Self {
        SquirrelMind {
            goal: Goal::IDLE,
            bout: Activity::FEED,
            bout_end: 0,
            period: None,
            fleeing: false,
            flight_start: None,
            threat: None,
            threat_until: 0,
            target: None,
            target_side: Side::NORTH,
            goal_until: 0,
            next_stop: 0,
            log_top: None,
            stuck_tries: 0,
            refused: None,
            refused_until: 0,
            down_tries: 0,
            down_again: 0,
            climbed: false,
        }
    }
}

/// The world, the body and the random of one tick of the mind.
struct Ctx<'a> {
    w: &'a dyn FaunaWorld,
    s: &'a mut dyn SquirrelBody,
    r: &'a mut dyn FaunaRandom,
    now: i64,
}

impl Ctx<'_> {
    fn block_pos(&self) -> [i32; 3] {
        self.s.pos().block()
    }

    /// Whether it stands on leaves (on the ground mode, on top of a crown or a bush).
    fn on_leaves(&self) -> bool {
        let p = self.s.pos();
        let [x, y, z] = Vec3::new(p.x, p.y - 0.2, p.z).block();
        self.w.block(x, y, z).leaves
    }

    fn mark_fleeing(&mut self, ticks: i64) {
        let now = self.now;
        self.s.alarm().mark_fleeing(ticks, now);
        self.s.set_action(Action::NONE);
    }

    fn is_fleeing(&mut self) -> bool {
        let now = self.now;
        self.s.alarm().is_fleeing(now)
    }

    fn schedule(&self) -> &'static [Period] {
        schedule(Species::RedSquirrel, self.s.sub_season())
    }
}

impl SquirrelMind {
    /// `hurt`: hurt by something at `from` (or nowhere in particular: a point drawn around it): a flight from there.
    pub fn hurt(&mut self, from: Option<Vec3>, pos: Vec3, now: i64, r: &mut dyn FaunaRandom) {
        self.threat = Some(from.unwrap_or_else(|| {
            let gx = r.next_gaussian();
            let gz = r.next_gaussian();
            pos.add(Vec3::new(gx, 0.0, gz))
        }));
        self.threat_until = now + 60;
    }

    /// `tick`: one server tick (see the module comment). `r` is the squirrel's own random.
    pub fn tick(&mut self, now: i64, s: &mut dyn SquirrelBody, w: &dyn FaunaWorld, r: &mut dyn FaunaRandom) {
        let mut c = Ctx { w, s, r, now };
        let active = c.s.motion_active();
        if active && self.goal != Goal::TREE {
            self.goal = Goal::TREE;
        } else if !active && self.goal == Goal::TREE {
            self.goal = Goal::IDLE;
            if c.s.action() != Action::NONE {
                c.s.set_action(Action::NONE);
            }
        }
        if self.fleeing && self.flight_start.is_some() && active && c.s.height_on_trunk() >= SAFE_HEIGHT {
            self.flight_start = None;
        }
        if (now + c.s.entity_id() as i64).rem_euclid(THINK) != 0 {
            if self.goal == Goal::TO_TREE {
                self.approach(&mut c);
            }
            return;
        }
        if let Some(danger) = self.danger(&mut c) {
            self.flee(&mut c, danger);
            if self.goal != Goal::IDLE {
                return;
            }
        } else if self.fleeing && !c.is_fleeing() {
            self.fleeing = false;
            self.flight_start = None;
        }
        match self.goal {
            Goal::IDLE => self.decide(&mut c),
            Goal::FORAGE => self.forage(&mut c),
            Goal::TO_TREE => self.approach(&mut c),
            Goal::TREE => self.tree(&mut c),
            Goal::RUN_AWAY => {
                if now > self.goal_until || !c.s.path_in_progress() {
                    self.goal = Goal::IDLE;
                }
            }
        }
    }

    /// The source of a danger now: a player within its flight distance, an alarm it flees from, or a recent hurt.
    fn danger(&mut self, c: &mut Ctx) -> Option<Vec3> {
        if let Some(p) = c.s.nearest_threat() {
            return Some(p);
        }
        let now = c.now;
        if let Some(a) = c.s.alarm().alarm_source(now) {
            c.s.alarm().clear_alarm();
            self.threat = Some(a);
            self.threat_until = now + 60;
        }
        if now < self.threat_until { self.threat } else { None }
    }

    fn flee(&mut self, c: &mut Ctx, from: Vec3) {
        let here = c.s.pos();
        if c.s.motion_active() {
            let t = c.s.trunk();
            let Some(t) = t.filter(|_| !c.s.motion_busy()) else { return };
            if here.y - from.y >= SAFE_HEIGHT && c.s.height_on_trunk() >= SAFE_HEIGHT {
                c.s.set_action(Action::ALERT);
                return;
            }
            c.mark_fleeing(60);
            if c.s.climb((here.y + SAFE_HEIGHT).max(from.y + SAFE_HEIGHT + 1.0), FLEE_CLIMB_SPEED) > here.y + 0.5 {
                return;
            }
            let away = side_towards(t.x, t.z, 2.0 * (t.x as f64 + 0.5) - from.x, 2.0 * (t.z as f64 + 0.5) - from.z);
            if away != c.s.side() && c.s.switch_side(away) {
                return;
            }
            self.leap_away(c, &t, from);
            return;
        }
        if self.goal == Goal::TO_TREE && self.fleeing {
            return;
        }
        if !self.fleeing {
            self.flight_start = Some(c.now);
        }
        self.fleeing = true;
        c.mark_fleeing(100);
        let [bx, by, bz] = c.block_pos();
        let mut best = None;
        let mut best_score = f64::MAX;
        for t in trunks_near(c.w, bx, by, bz, FLEE_RADIUS, 6) {
            if self.is_refused(&t, c.now) {
                continue;
            }
            let axis = t.axis(here.y);
            let d = here.horizontal(axis);
            // towards the threat only when nothing else is near
            let toward = (axis.x - here.x) * (from.x - here.x) + (axis.z - here.z) * (from.z - here.z);
            let score = d + if toward > 0.0 && axis.horizontal(from) < here.horizontal(from) { 8.0 } else { 0.0 };
            if score < best_score {
                best = Some(t);
                best_score = score;
            }
        }
        if let Some(t) = best {
            self.go_to(c, t, true);
            return;
        }
        if c.s.grab(3) {
            // on top of a crown: the trunk next to it, then up
            self.goal = Goal::TREE;
            return;
        }
        if c.on_leaves() {
            // on top of a crown with no trunk to take: it keeps still there
            c.s.set_action(Action::ALERT);
            return;
        }
        // No trunk near: away on the ground, as the other animals.
        if let Some(away) = c.s.pos_away(from, 12, 5, c.r) {
            c.s.set_walk_target(away, 2.0, 0);
            self.goal = Goal::RUN_AWAY;
            self.goal_until = c.now + 80;
        }
    }

    fn leap_away(&mut self, c: &mut Ctx, t: &Trunk, from: Vec3) {
        let y = c.s.pos().y;
        let mut best = None;
        let mut best_dist = -1.0;
        for o in leap_targets(c.w, t, y, 8) {
            let d = o.axis(0.0).horizontal(Vec3::new(from.x, 0.0, from.z));
            if d > best_dist {
                best = Some(o);
                best_dist = d;
            }
        }
        if let Some(b) = best {
            c.s.leap(b);
        }
    }

    // ---------------------------------------------------------------- bouts

    fn period_index(&self, c: &Ctx) -> usize {
        period_index(c.schedule(), c.s.time_of_day())
    }

    /// A new bout from the period of the schedule.
    fn new_bout(&mut self, c: &mut Ctx) {
        let i = self.period_index(c);
        self.period = Some(i);
        self.bout = c.schedule()[i].pick(c.r.next_float());
        self.bout_end = c.now + next_int_between(c.r, BOUT_MIN, BOUT_MAX) as i64;
        c.s.set_bout(self.bout);
        self.climbed = false;
        self.stuck_tries = 0;
    }

    fn bout_over(&self, c: &Ctx) -> bool {
        c.now >= self.bout_end || Some(self.period_index(c)) != self.period
    }

    /// On the ground without a goal: a new bout.
    fn decide(&mut self, c: &mut Ctx) {
        self.new_bout(c);
        match self.bout {
            Activity::FEED => {
                if c.r.next_float() < GROUND_FEED && !c.on_leaves() {
                    self.start_forage(c.now);
                } else {
                    self.to_tree(c);
                }
            }
            Activity::REST | Activity::MOVE => self.to_tree(c),
        }
    }

    fn start_forage(&mut self, now: i64) {
        self.goal = Goal::FORAGE;
        self.next_stop = now;
        self.log_top = None;
    }

    /// Feeding on the ground: stops of feeding, hops between them, a lying log when one is near.
    fn forage(&mut self, c: &mut Ctx) {
        if self.bout_over(c) {
            c.s.set_action(Action::NONE);
            // after the feeding, up a tree
            self.to_tree(c);
            return;
        }
        if c.on_leaves() && c.s.grab(3) {
            c.s.set_action(Action::NONE);
            self.goal = Goal::TREE;
            self.climbed = false;
            return;
        }
        if let Some(top) = self.log_top {
            if c.s.pos().horizontal(top) <= 1.6 {
                self.log_top = None;
                if c.s.hop_onto(top) {
                    self.next_stop = c.now + 20;
                }
            } else if !c.s.path_in_progress() {
                self.log_top = None;
            }
            return;
        }
        if c.now < self.next_stop || c.s.path_in_progress() {
            return;
        }
        if c.s.action() == Action::EAT && c.r.next_float() < 0.5 {
            // on to the next feeding stop: a lying log near, or a few blocks on the ground
            c.s.set_action(Action::NONE);
            let (w, h) = Species::RedSquirrel.size(false);
            let feet = c.block_pos();
            let log = if c.r.next_float() < 0.5 { lying_log_near(c.w, feet, 5, w, h, c.r) } else { None };
            if let Some(log) = log {
                self.log_top = Some(log);
                c.s.set_walk_target(log, 1.3, 1);
                return;
            }
            let here = c.s.pos();
            if let Some(spot) = self.ground_spot(c, here, 5) {
                c.s.set_walk_target(spot, 1.3, 0);
            }
            self.next_stop = c.now + 40;
            return;
        }
        let [bx, _, bz] = c.block_pos();
        c.s.set_cone(cone_forest(surface(c.w, bx, bz)));
        c.s.set_action(Action::EAT);
        self.next_stop = c.now + next_int_between(c.r, 40, 140) as i64;
    }

    /// A place to stand on the ground within the radius, near its home (8 tries), or `None`.
    fn ground_spot(&self, c: &mut Ctx, base: Vec3, radius: i32) -> Option<Vec3> {
        let home = c.s.home();
        let range = Species::RedSquirrel.profile().home_range as f64;
        for _ in 0..8 {
            let x = base.x.floor() as i32 + c.r.next_int(2 * radius + 1) - radius;
            let z = base.z.floor() as i32 + c.r.next_int(2 * radius + 1) - radius;
            if !c.w.loaded(x, z) {
                continue;
            }
            let feet = [x, c.w.ground_y(x, z), z];
            if (feet[1] as f64 - base.y).abs() > 4.0 || !standable(c.w, feet) {
                continue;
            }
            let p = Vec3::bottom_center(feet[0], feet[1], feet[2]);
            if p.horizontal(home) <= range || p.horizontal(home) < base.horizontal(home) {
                return Some(p);
            }
        }
        None
    }

    /// Runs to a trunk near (one of the nearest few, back towards home beyond the home range) to climb it.
    fn to_tree(&mut self, c: &mut Ctx) {
        if c.on_leaves() && c.s.grab(3) {
            self.goal = Goal::TREE;
            self.climbed = false;
            return;
        }
        let [bx, by, bz] = c.block_pos();
        let trunks: Vec<Trunk> =
            trunks_near(c.w, bx, by, bz, TREE_RADIUS, 6).into_iter().filter(|t| !self.is_refused(t, c.now)).collect();
        if trunks.is_empty() {
            // no tree near: feed on the ground (the next bout looks again)
            self.start_forage(c.now);
            return;
        }
        let home = c.s.home();
        let far = c.s.pos().horizontal(home) > Species::RedSquirrel.profile().home_range as f64;
        let mut pick = trunks[c.r.next_int(trunks.len() as i32) as usize];
        if far {
            let h = Vec3::new(home.x, 0.0, home.z);
            for t in &trunks {
                if t.axis(0.0).horizontal(h) < pick.axis(0.0).horizontal(h) {
                    pick = *t;
                }
            }
        }
        self.go_to(c, pick, false);
    }

    fn go_to(&mut self, c: &mut Ctx, t: Trunk, flight: bool) {
        let p = c.s.pos();
        self.target = Some(t);
        self.target_side = side_towards(t.x, t.z, p.x, p.z);
        self.goal = Goal::TO_TREE;
        self.goal_until = c.now + TO_TREE_TICKS;
        c.s.set_action(Action::NONE);
        self.walk_to(c, &t, flight);
        // already next to the trunk: takes it at once
        self.approach(c);
    }

    fn walk_to(&self, c: &mut Ctx, t: &Trunk, flight: bool) {
        let (_, h) = Species::RedSquirrel.size(false);
        let at = cling_point(c.w, t, self.target_side, t.base_y as f64, h);
        c.s.set_walk_target(at, if flight { 2.2 } else { 1.2 }, 1);
    }

    /// On the way to the trunk: close enough, it takes the trunk (the side towards it, else another) and climbs.
    fn approach(&mut self, c: &mut Ctx) {
        let Some(t) = self.target.filter(|_| c.now <= self.goal_until) else {
            self.target = None;
            self.goal = Goal::IDLE;
            return;
        };
        let here = c.s.pos();
        let (_, h) = Species::RedSquirrel.size(false);
        let foot = cling_point(c.w, &t, self.target_side, here.y, h);
        let near = here.horizontal(foot) <= ATTACH_REACH
            || !c.s.path_in_progress() && here.horizontal(t.axis(here.y)) <= ATTACH_REACH + 0.6;
        if !near {
            if !c.s.path_in_progress() && (c.now + c.s.entity_id() as i64).rem_euclid(20) == 0 {
                self.walk_to(c, &t, self.fleeing);
            }
            return;
        }
        let first = side_towards(t.x, t.z, here.x, here.z);
        for side in [first, first.clockwise(), first.counter_clockwise(), first.opposite()] {
            if c.s.attach(t, side) {
                let to_y = if self.fleeing {
                    t.base_y as f64 + SAFE_HEIGHT + 1.5 + c.r.next_int(3) as f64
                } else {
                    self.crown_height(c, &t)
                };
                c.s.climb(to_y, if self.fleeing { FLEE_CLIMB_SPEED } else { CLIMB_SPEED });
                self.goal = Goal::TREE;
                self.target = None;
                self.climbed = true;
                return;
            }
        }
        self.refused = Some(t);
        self.refused_until = c.now + REFUSED_TICKS;
        self.target = None;
        self.goal = Goal::IDLE;
    }

    fn is_refused(&self, t: &Trunk, now: i64) -> bool {
        now < self.refused_until && self.refused.as_ref() == Some(t)
    }

    /// The height of the feet in the crown of a trunk: 1.5-3 blocks below its top, at least 3 above its base.
    fn crown_height(&self, c: &mut Ctx, t: &Trunk) -> f64 {
        let top = t.top_y as f64 + 1.0 - 1.5 - c.r.next_double() * 1.5;
        (t.base_y as f64 + 3.0).max(top)
    }

    // ---------------------------------------------------------------- in the tree

    fn tree(&mut self, c: &mut Ctx) {
        if c.s.motion_busy() || c.is_fleeing() {
            return;
        }
        let Some(t) = c.s.trunk() else { return };
        if self.bout_over(c) {
            self.new_bout(c);
        }
        let y = c.s.pos().y;
        match self.bout {
            Activity::REST => {
                if !self.climbed {
                    self.climbed = true;
                    c.s.set_action(Action::NONE);
                    let to = self.crown_height(c, &t);
                    if c.s.climb(to, CLIMB_SPEED) > y + 0.5 {
                        return;
                    }
                }
                if c.s.action() != Action::REST {
                    c.s.set_action(Action::REST);
                }
            }
            Activity::FEED => {
                let [bx, _, bz] = c.block_pos();
                let cone = cone_forest(surface(c.w, bx, bz));
                if !cone && c.s.action() != Action::EAT || c.r.next_float() < 0.02 {
                    self.down(c);
                    return;
                }
                if !self.climbed {
                    self.climbed = true;
                    let to = self.crown_height(c, &t);
                    if c.s.climb(to, CLIMB_SPEED) > y + 0.5 {
                        return;
                    }
                }
                c.s.set_cone(true);
                if c.s.action() != Action::EAT {
                    c.s.set_action(Action::EAT);
                }
            }
            Activity::MOVE => {
                c.s.set_action(Action::NONE);
                if c.r.next_float() < 0.3 {
                    // along the crowns: a leap to the next trunk, or up the trunk first
                    if c.s.height_on_trunk() < 3.0 {
                        let to = self.crown_height(c, &t);
                        if c.s.climb(to, CLIMB_SPEED) > y + 0.5 {
                            return;
                        }
                    }
                    let targets = leap_targets(c.w, &t, y, 8);
                    if !targets.is_empty() && c.s.leap(targets[c.r.next_int(targets.len() as i32) as usize]) {
                        return;
                    }
                    self.stuck_tries += 1;
                    if self.stuck_tries > 4 {
                        self.down(c);
                    }
                }
            }
        }
    }

    /// Down the trunk to the ground: head first, from another side when a branch blocks the way (up to [`DOWN_SIDES`]
    /// sides), else a jump down, else a drop when low enough; after a failed try it waits [`DOWN_WAIT`] ticks.
    fn down(&mut self, c: &mut Ctx) {
        c.s.set_action(Action::NONE);
        if c.now < self.down_again {
            return;
        }
        if c.s.descend(CLIMB_SPEED) {
            self.down_tries = 0;
            return;
        }
        if self.down_tries < DOWN_SIDES {
            let side = c.s.side();
            for other in [side.clockwise(), side.counter_clockwise(), side.opposite()] {
                if c.s.switch_side(other) {
                    self.down_tries += 1;
                    return;
                }
            }
        }
        self.down_tries = 0;
        if c.s.jump_down() {
            return;
        }
        if c.s.height_on_trunk() < SAFE_FALL - 2.0 {
            c.s.drop_off();
        }
        self.down_again = c.now + DOWN_WAIT;
    }
}
