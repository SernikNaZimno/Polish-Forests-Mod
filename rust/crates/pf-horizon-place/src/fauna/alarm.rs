//! Alarms in the forest (Java `entity/base/ForestAlarm`) and an animal's alarm and flight timers (the alarm half of
//! `PolishAnimal`: `hearAlarm`, `markFleeing`, `isFleeing`, `isAlerted`, `flared`, `alarmSource`).
//!
//! An alarm has a source, a radius and a strength; the intensity falls linearly to 0 at the radius
//! ([`ForestAlarm::intensity_at`]). An animal that hears at least [`FLEE_INTENSITY`] flees from the source, otherwise
//! it stands alert for [`ALERT_TICKS`] ticks (the roe deer with its rump patch flared). The sources: a running player
//! (every [`PLAYER_INTERVAL`] ticks, radius [`PLAYER_RADIUS`]), the bark of a fleeing roe deer, the snort of a fleeing
//! wild boar, the screech of the ambience and of a Eurasian jay entity. The last four are warnings: an animal that
//! flees from a warning does not warn again, so an alarm does not run on through the forest. The jay alarm call
//! propagates through [`hearers`] like any alarm: every animal of the mod within the radius (32 blocks up and down)
//! hears it, the jay itself (its cause) excluded.

use super::flee::Player;
use super::profile::Species;
use super::Vec3;

/// Least intensity that makes an animal flee instead of standing alert.
pub const FLEE_INTENSITY: f32 = 0.5;
/// Ticks between two alarms of a running player.
pub const PLAYER_INTERVAL: i64 = 10;
/// Radius of the alarm of a running player (blocks).
pub const PLAYER_RADIUS: f64 = 64.0;
/// Ticks an alarm below the flight intensity keeps the animal alert.
pub const ALERT_TICKS: i64 = 80;
/// Ticks an alarm at the flight intensity stays the animal's reason to flee (`hearAlarm`: `now + 40`).
pub const ALARM_MEMORY: i64 = 40;

/// What raised an alarm (`ForestAlarm.Kind`). New kinds only at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum AlarmKind {
    TEST,
    RUNNING_PLAYER,
    BARK,
    SNORT,
    JAY,
    JAY_BIRD,
}

/// An alarm (`ForestAlarm`): the cause is the entity id of what raised it (it does not hear its own alarm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForestAlarm {
    pub source: Vec3,
    pub radius: f64,
    pub strength: f32,
    pub kind: AlarmKind,
    pub cause: Option<i32>,
}

impl ForestAlarm {
    /// The alarm, or an error for a radius at or below 0 or a strength outside 0-1 (the record's check).
    pub fn new(source: Vec3, radius: f64, strength: f32, kind: AlarmKind, cause: Option<i32>) -> Result<ForestAlarm, String> {
        if radius <= 0.0 || !(0.0..=1.0).contains(&strength) {
            return Err(format!("Bad alarm radius {radius} or strength {strength}"));
        }
        Ok(ForestAlarm { source, radius, strength, kind, cause })
    }

    /// Whether the alarm is the warning of another animal (the bark, the snort, the jay's screech).
    pub fn warning(&self) -> bool {
        matches!(self.kind, AlarmKind::BARK | AlarmKind::SNORT | AlarmKind::JAY | AlarmKind::JAY_BIRD)
    }

    /// The intensity at a distance from the source: the strength falling linearly to 0 at the radius.
    pub fn intensity_at(&self, distance: f64) -> f32 {
        if distance >= self.radius { 0.0 } else { (self.strength as f64 * (1.0 - distance / self.radius)) as f32 }
    }

    /// Whether an animal at a distance flees (else it stands alert, when it hears it at all).
    pub fn flees_at(&self, distance: f64) -> bool {
        self.intensity_at(distance) >= FLEE_INTENSITY
    }

    /// The distance within which the alarm makes an animal flee (from [`FLEE_INTENSITY`]; roughly 12 blocks for a bark,
    /// 9 for a snort, 16 for a jay).
    pub fn flight_reach(&self) -> f64 {
        if self.strength < FLEE_INTENSITY { 0.0 } else { self.radius * (1.0 - (FLEE_INTENSITY / self.strength) as f64) }
    }
}

/// An animal of the mod that may hear an alarm (`ForestAlarm.Listener`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub entity_id: i32,
    pub pos: Vec3,
    pub alive: bool,
}

/// `ForestAlarm.raise`: the listeners that hear the alarm, with their distances from the source: alive, not its cause,
/// in the box of the radius (32 blocks up and down) and at an intensity above 0. The game side then calls
/// [`AnimalAlarm::hear`] on each.
pub fn hearers(alarm: &ForestAlarm, listeners: &[Listener]) -> Vec<(usize, f64)> {
    let s = alarm.source;
    let r = alarm.radius;
    listeners
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            l.alive
                && Some(l.entity_id) != alarm.cause
                && (l.pos.x - s.x).abs() <= r
                && (l.pos.z - s.z).abs() <= r
                && (l.pos.y - s.y).abs() <= 32.0
        })
        .map(|(i, l)| (i, l.pos.distance_to(s)))
        .filter(|&(_, d)| alarm.intensity_at(d) > 0.0)
        .collect()
}

/// `ForestAlarm.tick`: whether the running players raise their alarms in this tick (`gameTime % 10 == 3`).
pub fn player_alarm_due(game_time: i64) -> bool {
    game_time % PLAYER_INTERVAL == 3
}

/// `ForestAlarm.runningThreat`: a player whose running the animals hear: sprinting, alive, not a spectator, not
/// invisible.
pub fn running_threat(p: &Player) -> bool {
    p.alive && !p.spectator && p.sprinting && !p.invisible
}

/// The alarm of a running player (radius 64, strength 1), or `None` for a player that is not a running threat.
pub fn running_player_alarm(p: &Player) -> Option<ForestAlarm> {
    running_threat(p).then(|| ForestAlarm {
        source: p.pos,
        radius: PLAYER_RADIUS,
        strength: 1.0,
        kind: AlarmKind::RUNNING_PLAYER,
        cause: Some(p.entity_id),
    })
}

/// The alarm and flight timers of an animal (not saved; game times in ticks).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AnimalAlarm {
    /// Until when it is fleeing (set by the flight behaviours).
    pub fleeing_until: i64,
    /// Until when it stands alert after an alarm below the flight intensity.
    pub alert_until: i64,
    /// Until when its "flared" flag (synchronized to the client: the roe deer's rump patch) is on.
    pub flared_until: i64,
    /// The source of an alarm it flees from, until `alarm_flee_until`, and whether that alarm was a warning.
    pub alarm_source: Option<Vec3>,
    pub alarm_flee_until: i64,
    pub alarm_from_bark: bool,
}

impl AnimalAlarm {
    /// `PolishAnimal.hearAlarm` (and the jay's override: the alarm of a running player does not make a jay flee, it
    /// watches with its own eyes). Nothing for an animal without AI.
    pub fn hear(&mut self, species: Species, no_ai: bool, alarm: &ForestAlarm, distance: f64, now: i64) {
        if no_ai || species == Species::EurasianJay && alarm.kind == AlarmKind::RUNNING_PLAYER {
            return;
        }
        if alarm.flees_at(distance) {
            self.alarm_source = Some(alarm.source);
            self.alarm_flee_until = now + ALARM_MEMORY;
            self.alarm_from_bark = alarm.warning();
        } else if !self.is_fleeing(now) {
            self.alert_until = self.alert_until.max(now + ALERT_TICKS);
            self.flared_until = self.flared_until.max(self.alert_until);
        }
    }

    /// The source of an alarm the animal should flee from now.
    pub fn alarm_source(&self, now: i64) -> Option<Vec3> {
        if now < self.alarm_flee_until { self.alarm_source } else { None }
    }

    /// Forgets the alarm it has started to flee from.
    pub fn clear_alarm(&mut self) {
        self.alarm_flee_until = 0;
    }

    pub fn is_fleeing(&self, now: i64) -> bool {
        now < self.fleeing_until
    }

    pub fn is_alerted(&self, now: i64) -> bool {
        now < self.alert_until
    }

    /// The flag "flared" (the server sets the synchronized data when it changes).
    pub fn flared(&self, now: i64) -> bool {
        now < self.flared_until
    }

    /// `markFleeing(ticks, warns)`: marks the animal fleeing for the ticks (its action becomes `NONE`); returns true
    /// when it was not fleeing yet: the game side then calls the species' `onFlightStart(warns)`
    /// ([`super::roe_deer::BarkState::on_flight_start`], [`super::wild_boar::on_flight_start`]).
    pub fn mark_fleeing(&mut self, ticks: i64, now: i64) -> bool {
        let was = self.is_fleeing(now);
        self.fleeing_until = self.fleeing_until.max(now + ticks);
        self.flared_until = self.flared_until.max(self.fleeing_until);
        !was
    }
}
