//! The daily routine of the ground animals (Java `entity/base/DailyRoutine`, `PolishAnimal.settle`/`restTarget`, the
//! `walkTargetOk` of `RoeDeer` and `WildBoar`): bouts of feeding, resting and moving drawn from the shares of the
//! period of the profile's schedule; a member of a group takes its leader's bout ([`FOLLOW_LEADER`] of the time) and
//! stays near it.
//!
//! - **Feed** ([`FEED_MIN`]-[`FEED_MAX`] ticks): grazing on the spot, or after a few steps (half of the bouts) within
//!   [`FEED_RADIUS`] blocks. The roe deer browses (`EAT`); the wild boar roots (`ROOT`) in the habitats of
//!   [`super::wild_boar::ROOTING`].
//! - **Rest** ([`REST_MIN`]-[`REST_MAX`] ticks): a leader or a lone animal walks to the best thicket within
//!   [`THICKET_RADIUS`] blocks (the boar in the wet forests may go to a wallow) and lies down; a member lies near its
//!   leader.
//! - **Move**: a walk within [`MOVE_RADIUS`] blocks; a leader beyond its home range walks back towards home.
//!
//! A bout ends when its time is up, when the period changes, when a member is farther than [`LEADER_REACH`] from its
//! leader, when the animal flees, or when the species' interrupt holds (a player near, an alarm; the boar also when
//! it wants to follow its sounder).

use super::habitat::weight;
use super::profile::{Activity, AnimalProfile, Species};
use super::random::{next_int_between, FaunaRandom};
use super::world::{standable, thicket_find, FaunaWorld};
use super::{wild_boar, Action, Vec3};
use pf_core::jmath::floor_int;

pub const FEED_MIN: i32 = 200;
pub const FEED_MAX: i32 = 600;
pub const REST_MIN: i32 = 500;
pub const REST_MAX: i32 = 1400;
pub const FEED_RADIUS: i32 = 6;
pub const THICKET_RADIUS: i32 = 16;
pub const MOVE_RADIUS: i32 = 12;
/// Distance (blocks) from its leader within which a member stays.
pub const LEADER_NEAR: i32 = 6;
/// Distance (blocks) from its leader beyond which a member's bout ends.
pub const LEADER_REACH: i32 = 16;
/// Share of the bouts of a member that copy its leader's bout.
pub const FOLLOW_LEADER: f32 = 0.8;
/// Ticks a walk to the place of a bout may take.
pub const WALK_TICKS: i64 = 300;

/// The leader of a member as the routine sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leader {
    pub pos: Vec3,
    /// Its current bout (`PolishAnimal.bout`), `None` between bouts.
    pub bout: Option<Activity>,
}

/// The animal at the start of a bout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoutineInput {
    pub species: Species,
    pub pos: Vec3,
    pub home: Vec3,
    pub game_time: i64,
    pub time_of_day: i64,
    pub leader: Option<Leader>,
}

/// A walk target (`WalkTarget(target, speed, 1)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    pub target: Vec3,
    pub speed: f32,
}

/// What a new bout does first: walk to its place, or settle at once ([`settle`] with [`DailyRoutine::settling`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoutStart {
    pub activity: Activity,
    pub walk: Option<Walk>,
    pub settle_now: bool,
}

/// The state of one animal's daily routine (`DailyRoutine`'s fields; the behaviour runs at most
/// `REST_MAX + WALK_TICKS` ticks).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DailyRoutine {
    pub activity: Activity,
    pub period: usize,
    pub end_tick: i64,
    pub walk_until: i64,
    pub target: Option<Vec3>,
    pub settled: bool,
    /// The rest being walked to is a wallow (the boar's `wallowNext`, set by its rest target).
    pub wallow_next: bool,
}

impl Default for DailyRoutine {
    fn default() -> Self {
        DailyRoutine { activity: Activity::MOVE, period: 0, end_tick: 0, walk_until: 0, target: None, settled: false, wallow_next: false }
    }
}

impl DailyRoutine {
    /// `checkExtraStartConditions`: not fleeing and not interrupted.
    pub fn can_start(fleeing: bool, interrupted: bool) -> bool {
        !fleeing && !interrupted
    }

    /// `start`: the activity (the leader's with [`FOLLOW_LEADER`], else drawn from the period), the time of the bout and
    /// its place. The game side sets the action `NONE` and the bout, then the walk target, or settles at once.
    pub fn start(&mut self, a: &RoutineInput, w: &dyn FaunaWorld, r: &mut dyn FaunaRandom) -> BoutStart {
        let profile = a.species.profile();
        let now = a.game_time;
        self.period = profile.period_index(a.time_of_day);
        let led = a.leader.and_then(|l| l.bout);
        self.activity = match led {
            Some(l) if r.next_float() < FOLLOW_LEADER => l,
            _ => profile.schedule[self.period].pick(r.next_float()),
        };
        self.settled = false;
        self.target = None;
        let ticks = match self.activity {
            Activity::FEED => next_int_between(r, FEED_MIN, FEED_MAX) as i64,
            Activity::REST => next_int_between(r, REST_MIN, REST_MAX) as i64,
            Activity::MOVE => WALK_TICKS,
        };
        let base = a.leader.map_or(a.pos, |l| l.pos);
        let far = a.leader.is_some_and(|l| a.pos.entity_distance(l.pos) > LEADER_NEAR as f32);
        let block = a.pos.block();
        let ok = |p: Vec3| walk_target_ok(w, profile, [block[0], block[2]], p);
        self.target = match self.activity {
            Activity::FEED => {
                if far || r.next_boolean() {
                    point_near(w, base, if far { LEADER_NEAR / 2 } else { FEED_RADIUS }, r, &ok)
                } else {
                    None
                }
            }
            Activity::REST => {
                if a.leader.is_some() {
                    if far { point_near(w, base, 3, r, &ok) } else { None }
                } else {
                    let (t, wallow) = rest_target(a.species, w, a.pos, THICKET_RADIUS, r);
                    // Only set, never cleared here (Java's `wallowNext` is cleared by `settle` alone).
                    self.wallow_next |= wallow;
                    t
                }
            }
            Activity::MOVE => self.move_target(a, profile, w, r, &ok),
        };
        let walk = self.target.map(|t| Walk { target: t, speed: if far { 1.15 } else { 1.0 } });
        if walk.is_some() {
            self.walk_until = now + WALK_TICKS;
        } else {
            self.settled = true;
        }
        self.end_tick = now + if self.target.is_some() && self.activity != Activity::MOVE { WALK_TICKS } else { 0 } + ticks;
        BoutStart { activity: self.activity, walk, settle_now: walk.is_none() }
    }

    /// The activity and the wallow flag of the settling bout (the wallow flag is used up, as the boar's `wallowNext`).
    pub fn settling(&mut self) -> (Activity, bool) {
        let w = self.wallow_next;
        self.wallow_next = false;
        (self.activity, w)
    }

    /// `tick`: whether the animal settles now (arrived within 1.5 blocks, or stuck: the walk's time over, or no path and
    /// no walk target left). The game side then clears the walk target, stops the navigation and calls [`settle`].
    pub fn tick(&mut self, now: i64, pos: Vec3, path_in_progress: bool, has_walk_target: bool) -> bool {
        if self.settled {
            return false;
        }
        let arrived = self.target.is_none_or(|t| pos.distance_sqr(t) < 2.25);
        let stuck = now > self.walk_until || !path_in_progress && !has_walk_target;
        if arrived || stuck {
            self.settled = true;
        }
        self.settled
    }

    /// `shouldKeepRunning`: not fleeing, not interrupted, the time not up, a move not finished, the same period, and a
    /// member within [`LEADER_REACH`] of its leader (`leader_distance`, the float `distanceTo`).
    pub fn should_keep_running(
        &self,
        profile: &AnimalProfile,
        fleeing: bool,
        interrupted: bool,
        now: i64,
        time_of_day: i64,
        leader_distance: Option<f32>,
    ) -> bool {
        if fleeing || interrupted || now >= self.end_tick {
            return false;
        }
        if self.activity == Activity::MOVE && self.settled {
            return false;
        }
        if profile.period_index(time_of_day) != self.period {
            return false;
        }
        leader_distance.is_none_or(|d| d <= LEADER_REACH as f32)
    }

    /// `stop`: the action after the bout (an action other than `NONE` and `ALERT` is cleared); the bout is cleared.
    pub fn stop(action: Action) -> Action {
        if action != Action::NONE && action != Action::ALERT { Action::NONE } else { action }
    }

    fn move_target(
        &self,
        a: &RoutineInput,
        profile: &AnimalProfile,
        w: &dyn FaunaWorld,
        r: &mut dyn FaunaRandom,
        ok: &dyn Fn(Vec3) -> bool,
    ) -> Option<Vec3> {
        if let Some(l) = a.leader {
            return point_near(w, l.pos, LEADER_NEAR, r, ok);
        }
        let range = profile.home_range as f64;
        if a.pos.horizontal(a.home) > range {
            return point_near(w, a.home, MOVE_RADIUS, r, ok);
        }
        for _ in 0..4 {
            if let Some(p) = point_near(w, a.pos, MOVE_RADIUS, r, ok) {
                if p.horizontal(a.home) <= range {
                    return Some(p);
                }
            }
        }
        None
    }
}

/// `DailyRoutine.pointNear`: a place to stand within `radius` blocks of `base` that the species may walk to, or `None`
/// (8 tries).
pub fn point_near(w: &dyn FaunaWorld, base: Vec3, radius: i32, r: &mut dyn FaunaRandom, ok: &dyn Fn(Vec3) -> bool) -> Option<Vec3> {
    for _ in 0..8 {
        let x = floor_int(base.x) + r.next_int(2 * radius + 1) - radius;
        let z = floor_int(base.z) + r.next_int(2 * radius + 1) - radius;
        if !w.loaded(x, z) {
            continue;
        }
        let feet = [x, w.ground_y(x, z), z];
        if (feet[1] as f64 - base.y).abs() > 6.0 || !standable(w, feet) {
            continue;
        }
        let p = Vec3::bottom_center(feet[0], feet[1], feet[2]);
        if ok(p) {
            return Some(p);
        }
    }
    None
}

/// `walkTargetOk` of the roe deer and the wild boar: never on leaves, never in water; in a column of weight above 0
/// (forest or forest edge), unless the animal itself stands where it has none (out in the fields it may walk anywhere,
/// the next targets take it back).
pub fn walk_target_ok(w: &dyn FaunaWorld, profile: &AnimalProfile, animal_xz: [i32; 2], target: Vec3) -> bool {
    let [x, y, z] = target.block();
    if w.block(x, y - 1, z).leaves || w.block(x, y, z).has_fluid() || w.block(x, y - 1, z).has_fluid() {
        return false;
    }
    if weight(w, profile, x, z) > 0.0 {
        return true;
    }
    weight(w, profile, animal_xz[0], animal_xz[1]) <= 0.0
}

/// `PolishAnimal.restTarget` (and the boar's override): the place of a rest of a leader or a lone animal and whether it
/// is a wallow. The boar in the wet forests goes to a wallow with [`wild_boar::WALLOW_CHANCE`] when one is near;
/// otherwise the best thicket within `radius`, or `None` to lie down where it stands.
pub fn rest_target(species: Species, w: &dyn FaunaWorld, pos: Vec3, radius: i32, r: &mut dyn FaunaRandom) -> (Option<Vec3>, bool) {
    let feet = pos.block();
    if species == Species::WildBoar
        && wild_boar::wallows_at(super::world::surface(w, feet[0], feet[2]))
        && r.next_float() < wild_boar::WALLOW_CHANCE
    {
        if let Some(spot) = wild_boar::wallow_spot(w, feet, r) {
            return (Some(spot), true);
        }
    }
    (thicket_find(w, feet, radius, r).map(|t| Vec3::bottom_center(t[0], t[1], t[2])), false)
}

/// What a settling bout does: the action it shows and, for a boar in a wallow, the ground block that became mud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settled {
    pub action: Action,
    /// The block to set to `minecraft:mud` (the plant above it removed without drops), if any.
    pub mud: Option<[i32; 3]>,
    /// The boar's rooting timer starts anew ([`wild_boar::RootingTimer::reset`]).
    pub reset_rooting: bool,
}

/// `PolishAnimal.settle` and the boar's override: grazing for feeding (the boar roots where it may), lying for resting
/// (the boar wallows in a wallow, [`wild_boar::wallow`] with the boar's random), nothing for moving. `rules` is
/// [`super::spawn::rooting`] of the level.
pub fn settle(
    species: Species,
    activity: Activity,
    wallow: bool,
    w: &dyn FaunaWorld,
    feet: [i32; 3],
    r: &mut dyn FaunaRandom,
    rules: bool,
) -> Settled {
    let plain = |action| Settled { action, mud: None, reset_rooting: false };
    if species != Species::WildBoar {
        return plain(match activity {
            Activity::FEED => Action::EAT,
            Activity::REST => Action::REST,
            Activity::MOVE => Action::NONE,
        });
    }
    match activity {
        Activity::FEED => Settled {
            action: if wild_boar::roots_at(super::world::surface(w, feet[0], feet[2])) { Action::ROOT } else { Action::EAT },
            mud: None,
            reset_rooting: true,
        },
        Activity::REST if wallow => Settled { action: Action::WALLOW, mud: wild_boar::wallow(w, feet, r, rules).mud(), reset_rooting: false },
        Activity::REST => plain(Action::REST),
        Activity::MOVE => plain(Action::NONE),
    }
}
