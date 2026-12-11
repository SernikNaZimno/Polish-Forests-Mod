//! Flight from players and alarms (Java `entity/base/FleeFromPlayers`, `PolishAnimal.fleeDistance`/`nearestThreat`,
//! the `watchful` checks of `RoeDeer` and `WildBoar`).
//!
//! When a player is closer than the animal's flight distance ([`flee_distance`]: the profile's `fleeMin` for a sneaking
//! player, `fleeMax` for a sprinting one, the middle for a walking one) the animal runs away from it, re-aiming every
//! second, until it is `beyond` blocks further than that distance or [`MAX_TICKS`] have passed; also from the source
//! of an alarm heard at the flight intensity, for [`ALARM_TICKS`]. The distance alone decides, without a line of sight
//! (a deer hears and smells a walking person through the undergrowth). A player within the flight distance plus
//! [`FleeParams::alert_beyond`] makes a ground animal stand and watch ([`watchful`]).

use super::alarm::AnimalAlarm;
use super::profile::{AnimalProfile, Species};
use super::Vec3;

/// Longest flight before the animal stops to look back (ticks).
pub const MAX_TICKS: i64 = 200;
/// Ticks of a flight from an alarm.
pub const ALARM_TICKS: i64 = 100;
/// Length of one leg of the flight (blocks; `LandRandomPos.getPosAway(animal, 16, 7, from)` in the game).
pub const LEG: i32 = 16;
/// Places drawn for one leg until one has a path that reaches it.
pub const LEG_TRIES: i32 = 3;
/// Ticks a flight marks the animal fleeing at each re-aim (`markFleeing(40, warns)`).
pub const FLEE_MARK: i64 = 40;

/// A player as the fauna sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub entity_id: i32,
    pub pos: Vec3,
    pub alive: bool,
    pub spectator: bool,
    /// `isShiftKeyDown`.
    pub sneaking: bool,
    pub sprinting: bool,
    pub invisible: bool,
    /// `getArmorCoverPercentage` (0-1).
    pub armor_cover: f32,
}

/// The flight parameters of a species (the arguments of its `FleeFromPlayers`, `Panic`, `LeaveWater` and the
/// `ALERT_BEYOND` of its `playerNear`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FleeParams {
    /// Speed modifier of the flight's walk target.
    pub speed: f32,
    /// How far beyond its flight distance it runs (blocks).
    pub beyond: f32,
    /// How far beyond the flight distance a player makes it stop and watch (blocks; 0: it does not watch).
    pub alert_beyond: f32,
    /// Speed modifier of the panic when hurt (`markFleeing(100)` at its start).
    pub panic_speed: f32,
    /// Speed modifier of the walk out of water.
    pub leave_water_speed: f32,
}

pub fn params(species: Species) -> FleeParams {
    match species {
        Species::RoeDeer => FleeParams { speed: 2.4, beyond: 16.0, alert_beyond: 10.0, panic_speed: 2.4, leave_water_speed: 1.2 },
        Species::WildBoar => FleeParams { speed: 2.3, beyond: 16.0, alert_beyond: 8.0, panic_speed: 2.2, leave_water_speed: 1.2 },
        // The squirrel and the jay flee in their own minds (to a trunk, to a perch), no SmartBrainLib flight.
        Species::RedSquirrel => FleeParams { speed: 2.0, beyond: 0.0, alert_beyond: 0.0, panic_speed: 0.0, leave_water_speed: 1.4 },
        Species::EurasianJay => FleeParams { speed: 1.0, beyond: 0.0, alert_beyond: 0.0, panic_speed: 0.0, leave_water_speed: 1.4 },
    }
}

/// `PolishAnimal.fleeDistance`: `fleeMin` for a sneaking player, `fleeMax` for a sprinting one, the middle for a
/// walking one; 0 for a spectator (a creative player is still a threat); an invisible player counts only from very
/// close (times 0.7 times its armor cover, at least 0.1). Floats as Java.
pub fn flee_distance(profile: &AnimalProfile, p: &Player) -> f32 {
    if p.spectator {
        return 0.0;
    }
    let d = if p.sneaking {
        profile.flee_min as f32
    } else if p.sprinting {
        profile.flee_max as f32
    } else {
        (profile.flee_min + profile.flee_max) as f32 / 2.0
    };
    if p.invisible { d * 0.7 * p.armor_cover.max(0.1) } else { d }
}

/// `PolishAnimal.nearestThreat`: the index of the nearest player (alive, not a spectator) closer than its flight
/// distance (`flee` gives it, so a species may change it: the sow that holds her ground), or `None`.
pub fn nearest_threat(pos: Vec3, players: &[Player], flee: &dyn Fn(&Player) -> f32) -> Option<usize> {
    let mut best = None;
    let mut best_dist = f64::MAX;
    for (i, p) in players.iter().enumerate() {
        if p.spectator || !p.alive {
            continue;
        }
        let d = pos.entity_distance(p.pos);
        if d < flee(p) && (d as f64) < best_dist {
            best = Some(i);
            best_dist = d as f64;
        }
    }
    best
}

/// `playerNear` of the roe deer and the wild boar: a player (alive, not a spectator) within the flight distance plus
/// `alert_beyond`, while the animal is not fleeing (nor warning: `busy`).
pub fn player_near(pos: Vec3, players: &[Player], flee: &dyn Fn(&Player) -> f32, alert_beyond: f32, busy: bool) -> bool {
    !busy && players.iter().any(|p| !p.spectator && p.alive && pos.entity_distance(p.pos) < flee(p) + alert_beyond)
}

/// `watchful`: it stands and watches after a weaker alarm or with a player near (the `Idle` of 30-69 ticks with the
/// action `ALERT`, before the daily routine).
pub fn watchful(alarm: &AnimalAlarm, now: i64, player_near: bool) -> bool {
    alarm.is_alerted(now) || player_near
}

/// What an animal flees from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FleeFrom {
    /// The player at this index of the snapshot.
    Player(usize),
    /// The source of an alarm.
    Alarm(Vec3),
}

/// The start of a flight (`FleeFromPlayers.start`): what it flees from, whether the flight warns (bark, snort), and
/// for an alarm the game time until which it runs (the alarm is then cleared: [`AnimalAlarm::clear_alarm`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FleeStart {
    pub from: FleeFrom,
    pub warns: bool,
    pub alarm_until: Option<i64>,
}

/// `FleeFromPlayers.checkExtraStartConditions` and `start`: only an animal that flees on its own (`fleesAlone`); a
/// threat first ([`nearest_threat`]), else an alarm it flees from. A flight from a player always warns; a flight from
/// an alarm warns unless the alarm was another animal's warning.
pub fn flee_start(flees_alone: bool, threat: Option<usize>, alarm: &AnimalAlarm, now: i64) -> Option<FleeStart> {
    if !flees_alone {
        return None;
    }
    if let Some(i) = threat {
        return Some(FleeStart { from: FleeFrom::Player(i), warns: true, alarm_until: None });
    }
    alarm.alarm_source(now).map(|s| FleeStart { from: FleeFrom::Alarm(s), warns: !alarm.alarm_from_bark, alarm_until: Some(now + ALARM_TICKS) })
}

/// `FleeFromPlayers.shouldKeepRunning`: a flight from an alarm runs its time; a flight from a player while the player
/// (alive, not a spectator, in the level) is closer than its flight distance plus `beyond`. `player` is the threat's
/// current snapshot (`None` when it left the level or was removed); the behaviour also ends after [`MAX_TICKS`].
pub fn flee_keep_running(
    flees_alone: bool,
    start: &FleeStart,
    now: i64,
    pos: Vec3,
    player: Option<&Player>,
    flee_distance: f32,
    beyond: f32,
) -> bool {
    if !flees_alone {
        return false;
    }
    if let Some(until) = start.alarm_until {
        return now < until;
    }
    player.is_some_and(|p| p.alive && !p.spectator && pos.entity_distance(p.pos) < flee_distance + beyond)
}

/// `FleeFromPlayers.tick`: whether the flight takes a new leg now (no path in progress, or every 20 ticks of the
/// animal's age); each new leg marks it fleeing for [`FLEE_MARK`] ticks with the flight's `warns`.
pub fn reaim(path_in_progress: bool, tick_count: i32) -> bool {
    !path_in_progress || tick_count % 20 == 0
}
