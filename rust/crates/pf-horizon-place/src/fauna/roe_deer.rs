//! The European roe deer (Java `entity/roedeer/RoeDeer`; steps V8, FA1, FA2).
//!
//! **Look.** A doe or a buck (50 : 50 at spawn, saved in `Buck`) in the summer (V-IX) or winter coat (X-IV, saved in
//! `WinterCoat`); the buck's antlers follow the date ([`antlers`]): polished V-IX, in October polished or cast (half
//! of the bucks, a stable draw from the id, [`early_shedder`]), cast in November, in velvet XII-IV. A young one (kid)
//! has a spotted coat and no antlers. Textures `<doe|buck>_<summer|winter>`, `buck_winter_hard`, `kid`, and for the
//! adults the same with `_flared`: the white rump patch puffed up while fleeing or alert after an alarm
//! ([`variant`]).
//!
//! **Life.** It flees from a player within its flight distance (20 blocks sneaking, 30 walking, 40 sprinting) to 16
//! blocks beyond that, or from an alarm; a new flight starts with the bark "bo-bo" ([`BarkState`]) that raises a
//! [`AlarmKind::BARK`] alarm for its group and neighbours. It stands alert when a player comes within 10 blocks of its
//! flight distance or after a weaker alarm, and otherwise lives by its daily routine (browsing at dawn, at midday and
//! at dusk, resting in a thicket in the late morning, the afternoon and at night).

use super::alarm::{AlarmKind, ForestAlarm};
use super::random::FaunaRandom;
use super::super::random::mix_stafford13;
use super::{Action, SubSeason, Vec3};

/// The texture of a young one (spotted coat, no antlers, no flared patch).
pub const KID: &str = "kid";
pub const ANTLER_BONES: &str = "antler_left,antler_right";
/// Speed above which a moving deer runs instead of walking (blocks per tick, horizontal).
pub const RUN_SPEED: f64 = 0.12;
/// Ticks between two barks of one deer.
pub const BARK_COOLDOWN: i64 = 100;
/// Radius (blocks) and strength of the alarm of a bark: its group and neighbours flee within about 12 blocks.
pub const BARK_RADIUS: f64 = 32.0;
pub const BARK_STRENGTH: f32 = 0.8;
pub const BARK_SOUND: &str = "polishforests:entity.roe_deer.bark";

/// The antlers of a buck (`RoeDeer.Antlers`; not saved: they follow from the date).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum Antlers {
    NONE,
    VELVET,
    HARD,
    CAST,
}

impl Antlers {
    pub fn id(self) -> &'static str {
        match self {
            Antlers::NONE => "none",
            Antlers::VELVET => "velvet",
            Antlers::HARD => "hard",
            Antlers::CAST => "cast",
        }
    }

    /// Whether the antler bones are drawn.
    pub fn shown(self) -> bool {
        matches!(self, Antlers::VELVET | Antlers::HARD)
    }
}

/// Winter coat from October to April.
pub fn winter_coat(sub: SubSeason) -> bool {
    super::profile::ROE_DEER.winter_coat(sub)
}

/// Whether a buck casts its antlers already in October (about half of them, by a mix of its id).
pub fn early_shedder(individual: i64) -> bool {
    mix_stafford13(individual ^ 0x5A4E_FA02_A47E_105D) & 1 == 0
}

/// The stable draw of an animal for its antlers: the two halves of its UUID xor-ed.
pub fn individual(uuid_most: i64, uuid_least: i64) -> i64 {
    uuid_least ^ uuid_most
}

/// `RoeDeer.antlers`: the antlers of a roe deer in a sub-season; none for a doe and a young one.
pub fn antlers(sub: SubSeason, buck: bool, young: bool, individual: i64) -> Antlers {
    use SubSeason::*;
    if !buck || young {
        return Antlers::NONE;
    }
    match sub {
        LATE_SPRING | EARLY_SUMMER | MID_SUMMER | LATE_SUMMER | EARLY_AUTUMN => Antlers::HARD,
        MID_AUTUMN => {
            if early_shedder(individual) {
                Antlers::CAST
            } else {
                Antlers::HARD
            }
        }
        LATE_AUTUMN => Antlers::CAST,
        EARLY_WINTER | MID_WINTER | LATE_WINTER | EARLY_SPRING | MID_SPRING => Antlers::VELVET,
    }
}

/// The antlers a coat has outside October and November (`setWinterCoat`: velvet with the winter coat, else polished):
/// those of a deer loaded from its save until the next calendar tick.
pub fn antlers_of_coat(winter: bool) -> Antlers {
    if winter { Antlers::VELVET } else { Antlers::HARD }
}

/// The texture variant of an adult: `<doe|buck>_<summer|winter>`, `buck_winter_hard` for polished antlers with the
/// winter coat (October), and `_flared` with the rump patch puffed up; [`KID`] for a young one.
pub fn variant(baby: bool, buck: bool, winter: bool, antlers: Antlers, flared: bool) -> String {
    if baby {
        return KID.to_owned();
    }
    let mut v = format!("{}_{}", if buck { "buck" } else { "doe" }, if winter { "winter" } else { "summer" });
    if buck && winter && antlers == Antlers::HARD {
        v.push_str("_hard");
    }
    if flared {
        v.push_str("_flared");
    }
    v
}

/// Every texture variant of the roe deer (the files under `textures/entity/roe_deer/`).
pub fn variants() -> Vec<String> {
    let mut out = Vec::new();
    for base in ["doe_summer", "doe_winter", "buck_summer", "buck_winter", "buck_winter_hard"] {
        out.push(base.to_owned());
        out.push(format!("{base}_flared"));
    }
    out.push(KID.to_owned());
    out
}

/// The bones the renderer hides: the antlers unless a grown buck with antlers shown.
pub fn hidden_bones(buck: bool, baby: bool, antlers: Antlers) -> &'static str {
    if buck && !baby && antlers.shown() { "" } else { ANTLER_BONES }
}

/// The look keys of the fauna report: `young`, the coat, the buck's antlers.
pub fn looks(baby: bool, buck: bool, winter: bool, antlers: Antlers) -> Vec<String> {
    let mut out = Vec::new();
    if baby {
        out.push("young".to_owned());
    }
    out.push(if winter { "winter_coat" } else { "summer_coat" }.to_owned());
    if buck && !baby {
        out.push(format!("antlers_{}", antlers.id()));
    }
    out
}

/// `RoeDeer.onCalendar`: the coat of the sub-season and, for a grown buck, its antlers.
pub fn on_calendar(sub: SubSeason, buck: bool, baby: bool, individual: i64) -> (bool, Option<Antlers>) {
    let a = (buck && !baby).then(|| antlers(sub, buck, baby, individual));
    (winter_coat(sub), a)
}

/// `RoeDeer.finalizeSpawn` with the deer's own random: whether it is a buck.
pub fn finalize_spawn(r: &mut dyn FaunaRandom) -> bool {
    r.next_boolean()
}

/// The role of a spawned group on a deer: a mother becomes a doe (`becomeMother`). Returns whether it is a buck.
pub fn apply_role(mother: bool, buck: bool) -> bool {
    buck && !mother
}

/// Only a grown doe mothers the young.
pub fn can_mother(buck: bool, baby: bool) -> bool {
    !baby && !buck
}

/// A bark: its pitch (a draw of the deer's random) and its alarm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bark {
    pub volume: f32,
    pub pitch: f32,
    pub alarm: ForestAlarm,
}

/// The bark timer of one deer.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BarkState {
    pub last_bark: Option<i64>,
}

impl BarkState {
    /// `RoeDeer.onFlightStart`: a new flight that warns (not one from another animal's warning) of a grown deer, at
    /// most once in [`BARK_COOLDOWN`] ticks, barks: the sound and a [`AlarmKind::BARK`] alarm.
    pub fn on_flight_start(&mut self, warns: bool, baby: bool, now: i64, pos: Vec3, entity_id: i32, r: &mut dyn FaunaRandom) -> Option<Bark> {
        if !warns || baby || self.last_bark.is_some_and(|t| now - t < BARK_COOLDOWN) {
            return None;
        }
        self.last_bark = Some(now);
        let pitch = 0.95 + r.next_float() * 0.1;
        let alarm = ForestAlarm { source: pos, radius: BARK_RADIUS, strength: BARK_STRENGTH, kind: AlarmKind::BARK, cause: Some(entity_id) };
        Some(Bark { volume: 2.0, pitch, alarm })
    }
}

/// `RoeDeer.animate` with `Display.AUTO`: run or walk while moving, else the animation of the action.
pub fn animation(moving: bool, horizontal_speed: f64, action: Action) -> &'static str {
    if moving {
        return if horizontal_speed > RUN_SPEED { "move.run" } else { "move.walk" };
    }
    match action {
        Action::EAT | Action::ROOT => "misc.eat",
        Action::REST | Action::WALLOW => "misc.rest",
        Action::ALERT => "misc.alert",
        Action::NONE => "misc.idle",
    }
}
