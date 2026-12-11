//! The daily and seasonal rhythm of the fauna: the schedules of the profiles (Java `X.PROFILE`, `RedSquirrel.schedule`,
//! `EurasianJay.SCHEDULE`), the period at a time of day and the seasonal states (coats, winter groups, the young, the
//! roe deer's antlers, the sow's warning season, the jay's caching season, the frogs' hibernation).
//!
//! A time of day is the game's `getOverworldClockTime` modulo a day: 0 = 6:00, 6000 = noon, 18000 = midnight. A
//! period gives the shares of the bouts of feeding, resting and moving that start in it; Java has no separate sleep:
//! the night periods are those whose main activity is resting (the squirrel's drey, the jay's roost), and the jay does
//! not screech while it rests in such a period ([`roosting`]). Java has no rut or other mating state (C10: no
//! breeding).

use super::profile::{period_index, Activity, Period, Range, Species, DAY};
use super::SubSeason;
use super::SubSeason::*;

/// The summer day of the red squirrel (the profile's schedule): a morning and an afternoon peak of feeding, a rest at
/// midday, the night in the drey.
pub const SQUIRREL_SUMMER: &[Period] = &[
    Period::new(0, 0.60, 0.10, 0.30),      // 6:00 the morning peak
    Period::new(4_000, 0.35, 0.35, 0.30),  // 10:00
    Period::new(6_500, 0.25, 0.55, 0.20),  // 12:30 the midday rest
    Period::new(8_500, 0.60, 0.10, 0.30),  // 14:30 the afternoon peak
    Period::new(12_500, 0.03, 0.95, 0.02), // 18:30 the night in the drey
    Period::new(22_500, 0.10, 0.80, 0.10), // 4:30 before dawn
];

/// The short winter day of the red squirrel: one bout of activity around noon, the rest of the day in the drey.
pub const SQUIRREL_WINTER: &[Period] = &[
    Period::new(0, 0.05, 0.90, 0.05),      // 6:00 still in the drey
    Period::new(2_000, 0.65, 0.15, 0.20),  // 8:00 out to feed
    Period::new(6_000, 0.55, 0.20, 0.25),  // 12:00
    Period::new(8_500, 0.03, 0.95, 0.02),  // 14:30 back in the drey
];

/// The sub-seasons of the squirrel's short winter day (`RedSquirrel.SHORT_DAYS`).
pub const SQUIRREL_SHORT_DAYS: &[SubSeason] = &[LATE_AUTUMN, EARLY_WINTER, MID_WINTER, LATE_WINTER];

/// The day of the jay (`EurasianJay.SCHEDULE`): active from dawn to dusk, a calmer midday, the night on a roost.
pub const JAY_DAY: &[Period] = &[
    Period::new(0, 0.55, 0.10, 0.35),      // 6:00
    Period::new(5_000, 0.40, 0.30, 0.30),  // 11:00 a calmer midday
    Period::new(8_000, 0.50, 0.12, 0.38),  // 14:00
    Period::new(12_500, 0.02, 0.96, 0.02), // 18:30 the roost
    Period::new(22_800, 0.25, 0.50, 0.25), // 4:48 dawn
];

/// The time of day of a clock time (`PolishAnimal.timeOfDay`).
pub fn time_of_day(clock: i64) -> i64 {
    clock.rem_euclid(DAY)
}

/// The schedule of a species in a sub-season: the squirrel's short winter day in its short days
/// (`RedSquirrel.schedule`, also before its first calendar tick: `None` gives the summer day), else the profile's.
pub fn schedule(species: Species, sub: Option<SubSeason>) -> &'static [Period] {
    match species {
        Species::RedSquirrel if sub.is_some_and(|s| SQUIRREL_SHORT_DAYS.contains(&s)) => SQUIRREL_WINTER,
        _ => species.profile().schedule,
    }
}

/// The rhythm of a species at a time of day: its period and the shares of the bouts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rhythm {
    /// The index of the period in [`schedule`].
    pub period: usize,
    pub from_tick: i32,
    pub feed: f32,
    pub rest: f32,
    pub move_: f32,
    /// The largest share (`Period.main`).
    pub main: Activity,
}

/// The rhythm of a species at a time of day in a sub-season.
pub fn rhythm(species: Species, day_time: i64, sub: Option<SubSeason>) -> Rhythm {
    let s = schedule(species, sub);
    let i = period_index(s, day_time);
    let p = &s[i];
    Rhythm {
        period: i,
        from_tick: p.from_tick,
        feed: p.share(Activity::FEED),
        rest: p.share(Activity::REST),
        move_: p.share(Activity::MOVE),
        main: p.main(),
    }
}

/// The seasonal state of a species in a sub-season.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seasonal {
    /// The winter coat (the roe deer X-IV, the squirrel X-III with its ear tufts; the boar and the jay have none).
    pub winter_coat: bool,
    /// The winter groups (the roe deer's rudle XI-III): groups merge up to the winter maximum.
    pub winter_groups: bool,
    /// The group size range of the sub-season.
    pub group: Range,
    /// Whether a spawned summer group may be a mother with young.
    pub young: bool,
    /// The sow with young holds her ground (March to June, [`super::wild_boar::WARN_SEASONS`]).
    pub sow_warns: bool,
    /// The jay hides acorns (September to November, in the oak forests).
    pub caching: bool,
    /// The squirrel's short winter day.
    pub short_days: bool,
}

pub fn seasonal(species: Species, sub: SubSeason) -> Seasonal {
    let p = species.profile();
    Seasonal {
        winter_coat: p.winter_coat(sub),
        winter_groups: p.winter_groups(sub),
        group: p.group(sub),
        young: p.young(sub),
        sow_warns: species == Species::WildBoar && super::wild_boar::WARN_SEASONS.contains(&sub),
        caching: species == Species::EurasianJay && super::jay::caching_season(Some(sub)),
        short_days: species == Species::RedSquirrel && SQUIRREL_SHORT_DAYS.contains(&sub),
    }
}

/// `PolishAnimal.outOfSeasonYoung`: a young one outside the sub-seasons of the young of its profile grows up at once
/// in the calendar tick, unless a player locked its age.
pub fn out_of_season_young(species: Species, sub: SubSeason, baby: bool, age_locked: bool) -> bool {
    baby && !age_locked && !species.profile().young(sub)
}

/// Whether the jay roosts: a resting bout in a period whose main activity is resting (`JayMind.canScreech`'s night
/// condition).
pub fn roosting(bout: Activity, day_time: i64) -> bool {
    bout == Activity::REST && Species::EurasianJay.profile().period(day_time).main() == Activity::REST
}

/// The calendar and group update runs every 100 ticks per animal, spread by entity id (`PolishAnimal.SLOW_INTERVAL`).
pub const SLOW_INTERVAL: i64 = 100;

/// Whether the calendar (coat, antlers, young growing up) and the group update of an animal run in this tick.
pub fn calendar_due(game_time: i64, entity_id: i32) -> bool {
    (game_time + entity_id as i64).rem_euclid(SLOW_INTERVAL) == 0
}
