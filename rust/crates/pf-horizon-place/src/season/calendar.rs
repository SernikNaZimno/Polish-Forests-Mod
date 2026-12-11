//! The calendar: the sub-seasons (Java `SubSeason`), the built-in calendar (`FallbackCalendar`, `Seasons`), the color
//! steps of the year (`SeasonPhase`) and the year progress of Serene Seasons (`compat.SereneSeasonsProvider`).
//!
//! The year has twelve sub-seasons, each a month of the Polish calendar, from EARLY_SPRING (March) to LATE_WINTER
//! (February). The built-in calendar counts the world's day time (`Level.getOverworldClockTime()`, ticks): by default 12
//! game days per sub-season (a 144-day year), and day 0 of the clock is the first day of LATE_SPRING (May, decision
//! CP-B.4: a new world starts with the forest in full leaf). The year progress is a fraction in [0, 1) from 1 March;
//! the color step ([`step_at`]) cuts it into 36 steps of about ten days each, the unit of every phenological date of
//! the season module.

/// The ticks of a game day (`FallbackCalendar.TICKS_PER_DAY`).
pub const TICKS_PER_DAY: i64 = 24_000;
/// Game days per sub-season of the built-in calendar (`Seasons.DEFAULT_DAYS_PER_SUB_SEASON`).
pub const DEFAULT_DAYS_PER_SUB_SEASON: i32 = 12;
/// The sub-season of day 0 of a new world (`Seasons.START_SUB_SEASON`, decision CP-B.4).
pub const START_SUB_SEASON: SubSeason = SubSeason::LATE_SPRING;
/// Color steps per sub-season (`SeasonPhase.STEPS_PER_SUB_SEASON`).
pub const STEPS_PER_SUB_SEASON: i32 = 3;
/// Color steps per year (`SeasonPhase.STEPS`).
pub const STEPS: i32 = 12 * STEPS_PER_SUB_SEASON;

/// The twelve sub-seasons of the year (Java `SubSeason`; order and number as Serene Seasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
#[repr(u8)]
pub enum SubSeason {
    EARLY_SPRING,
    MID_SPRING,
    LATE_SPRING,
    EARLY_SUMMER,
    MID_SUMMER,
    LATE_SUMMER,
    EARLY_AUTUMN,
    MID_AUTUMN,
    LATE_AUTUMN,
    EARLY_WINTER,
    MID_WINTER,
    LATE_WINTER,
}

impl SubSeason {
    pub const ALL: [SubSeason; 12] = [
        SubSeason::EARLY_SPRING,
        SubSeason::MID_SPRING,
        SubSeason::LATE_SPRING,
        SubSeason::EARLY_SUMMER,
        SubSeason::MID_SUMMER,
        SubSeason::LATE_SUMMER,
        SubSeason::EARLY_AUTUMN,
        SubSeason::MID_AUTUMN,
        SubSeason::LATE_AUTUMN,
        SubSeason::EARLY_WINTER,
        SubSeason::MID_WINTER,
        SubSeason::LATE_WINTER,
    ];

    pub fn ordinal(self) -> usize {
        self as usize
    }

    /// `SubSeason.byOrdinal`: the sub-season of an ordinal, cyclic (any integer).
    pub fn by_ordinal(ordinal: i32) -> SubSeason {
        SubSeason::ALL[ordinal.rem_euclid(12) as usize]
    }

    /// `month().getValue()`: the month of the Polish calendar, 1 = January (EARLY_SPRING is March).
    pub fn month(self) -> i32 {
        (self as i32 + 2) % 12 + 1
    }

    /// `SubSeason.of(Month)`: the sub-season of a month (1 = January).
    pub fn of_month(month: i32) -> SubSeason {
        SubSeason::by_ordinal(month - 3)
    }

    /// The Java constant name.
    pub fn name(self) -> &'static str {
        const NAMES: [&str; 12] = [
            "EARLY_SPRING", "MID_SPRING", "LATE_SPRING", "EARLY_SUMMER", "MID_SUMMER", "LATE_SUMMER", "EARLY_AUTUMN",
            "MID_AUTUMN", "LATE_AUTUMN", "EARLY_WINTER", "MID_WINTER", "LATE_WINTER",
        ];
        NAMES[self as usize]
    }
}

/// The mod's own calendar (Java `FallbackCalendar`), used without Serene Seasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FallbackCalendar {
    days_per_sub_season: i32,
    start: SubSeason,
}

/// `Seasons.BUILT_IN`: 12 days per sub-season, starting in LATE_SPRING.
pub const BUILT_IN: FallbackCalendar =
    FallbackCalendar { days_per_sub_season: DEFAULT_DAYS_PER_SUB_SEASON, start: START_SUB_SEASON };

impl FallbackCalendar {
    /// `new FallbackCalendar(days, start)`; Java throws for `days < 1`, this panics.
    pub fn new(days_per_sub_season: i32, start: SubSeason) -> FallbackCalendar {
        assert!(days_per_sub_season >= 1, "daysPerSubSeason must be >= 1");
        FallbackCalendar { days_per_sub_season, start }
    }

    /// `new FallbackCalendar(days)`: starting in EARLY_SPRING (the calendar of mod versions before step Z1).
    pub fn from_march(days_per_sub_season: i32) -> FallbackCalendar {
        FallbackCalendar::new(days_per_sub_season, SubSeason::EARLY_SPRING)
    }

    pub fn days_per_sub_season(&self) -> i32 {
        self.days_per_sub_season
    }

    /// The sub-season of day 0 of the world's clock.
    pub fn start(&self) -> SubSeason {
        self.start
    }

    /// `name()`: the calendar's name in the log line and `/polishforests here`.
    pub fn name(&self) -> String {
        format!("built-in ({} days/sub-season)", self.days_per_sub_season)
    }

    /// `dayTimeOf`: the first day time (ticks) of day `day` of a sub-season in the first year of the clock (for `time
    /// set`): the sub-season's offset from the start sub-season, modulo the year.
    pub fn day_time_of(&self, sub: SubSeason, day: i32) -> i64 {
        let offset = (sub as i64 - self.start as i64).rem_euclid(12);
        offset
            .wrapping_mul(self.days_per_sub_season as i64)
            .wrapping_add(day as i64)
            .wrapping_mul(TICKS_PER_DAY)
    }

    /// `subSeasonAt`: the sub-season at a day time (`subSeason(level)` of the clock time).
    pub fn sub_season_at(&self, day_time: i64) -> SubSeason {
        SubSeason::by_ordinal((self.progress_at(day_time) * 12.0).floor() as i32)
    }

    /// `progressAt`: the year progress in [0, 1) at a day time (`yearProgress(level)` of the clock time).
    pub fn progress_at(&self, day_time: i64) -> f64 {
        let sub_ticks = TICKS_PER_DAY * self.days_per_sub_season as i64;
        let year_ticks = sub_ticks * 12;
        day_time.wrapping_add((self.start as i64).wrapping_mul(sub_ticks)).rem_euclid(year_ticks) as f64 / year_ticks as f64
    }

    /// The color step at a day time (`SeasonPhase.step(level)` with this calendar).
    pub fn step_at(&self, day_time: i64) -> i32 {
        step_at(self.progress_at(day_time))
    }
}

/// `SeasonPhase.stepAt`: the color step at a year progress in [0, 1), 0 … 35 (clamped).
pub fn step_at(year_progress: f64) -> i32 {
    // `(int) Math.floor(x)` saturates and maps NaN to 0, as Rust's `as`.
    ((year_progress * STEPS as f64).floor() as i32).clamp(0, STEPS - 1)
}

/// `SeasonPhase.subSeason`: the sub-season of a color step (any integer, cyclic).
pub fn sub_season_of_step(step: i32) -> SubSeason {
    SubSeason::by_ordinal(step.rem_euclid(STEPS) / STEPS_PER_SUB_SEASON)
}

/// `SeasonPhase.firstStep`: the first color step of a sub-season.
pub fn first_step(sub: SubSeason) -> i32 {
    sub as i32 * STEPS_PER_SUB_SEASON
}

/// `SereneSeasonsProvider.yearProgress`: the year progress from the Serene Seasons state (its sub-season ordinal and the
/// progress within the sub-season), below 1.
pub fn serene_year_progress(sub: SubSeason, sub_season_progress: f32) -> f64 {
    // `Math.clamp(float, 0f, 1f)` keeps NaN, as `f32::clamp`.
    let sub = sub as i32 as f64 + sub_season_progress.clamp(0.0, 1.0) as f64;
    pf_core::jmath::min(sub / 12.0, f64::from_bits(1.0f64.to_bits() - 1))
}

/// `AnthillBlock.antsActive`: the ants are out from April to October (MID_SPRING … MID_AUTUMN).
pub fn ants_active(sub: SubSeason) -> bool {
    sub >= SubSeason::MID_SPRING && sub <= SubSeason::MID_AUTUMN
}

/// The season of a level as the game side reads it each tick (Java `SeasonProvider`: the built-in calendar or Serene
/// Seasons): the sub-season, the year progress and the `changeFoliageColor` switch (`SeasonPhase.foliageChanges`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeasonState {
    pub sub_season: SubSeason,
    pub year_progress: f64,
    pub foliage_changes: bool,
}

impl SeasonState {
    /// The built-in calendar ([`BUILT_IN`]) at a world clock time (`Level.getOverworldClockTime()`); it always changes
    /// the foliage colors.
    pub fn built_in(day_time: i64) -> SeasonState {
        SeasonState::of_calendar(&BUILT_IN, day_time)
    }

    /// A built-in calendar at a world clock time.
    pub fn of_calendar(c: &FallbackCalendar, day_time: i64) -> SeasonState {
        SeasonState { sub_season: c.sub_season_at(day_time), year_progress: c.progress_at(day_time), foliage_changes: true }
    }

    /// Serene Seasons: its sub-season, the progress within it and its `changeFoliageColor` switch.
    pub fn serene(sub: SubSeason, sub_season_progress: f32, change_foliage_color: bool) -> SeasonState {
        SeasonState {
            sub_season: sub,
            year_progress: serene_year_progress(sub, sub_season_progress),
            foliage_changes: change_foliage_color,
        }
    }

    /// `SeasonPhase.step(level)`: the color step, 0 … 35.
    pub fn step(&self) -> i32 {
        step_at(self.year_progress)
    }

    /// `ClientSeasonPhase.curveStep`: the step the color curves use, the middle of MID_SUMMER when the foliage colors do
    /// not change (the Serene Seasons switch); the seasonal models and the phases use [`SeasonState::step`] always.
    pub fn curve_step(&self) -> i32 {
        curve_step(self.step(), self.foliage_changes)
    }
}

/// `ClientSeasonPhase.curveStep` for a color step and the `changeFoliageColor` switch.
pub fn curve_step(step: i32, foliage_changes: bool) -> i32 {
    if foliage_changes {
        step
    } else {
        first_step(SubSeason::MID_SUMMER) + 1
    }
}

/// `SeasonProvider.temperatureInSeason` of the built-in calendar: the temperature without a seasonal change (Serene
/// Seasons applies its own hook, game side).
pub fn temperature_in_season(temperature: f32) -> f32 {
    temperature
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_seasons_map_to_the_polish_months() {
        for (i, s) in SubSeason::ALL.iter().enumerate() {
            assert_eq!(s.ordinal(), i);
            assert_eq!(SubSeason::of_month(s.month()), *s);
            assert_eq!(SubSeason::by_ordinal(i as i32 - 12), *s);
        }
        assert_eq!(SubSeason::EARLY_SPRING.month(), 3);
        assert_eq!(SubSeason::LATE_WINTER.month(), 2);
        assert_eq!(SubSeason::by_ordinal(-1), SubSeason::LATE_WINTER);
        assert_eq!(SubSeason::MID_AUTUMN.name(), "MID_AUTUMN");
    }

    #[test]
    fn color_steps_cover_the_year() {
        assert_eq!(sub_season_of_step(-1), SubSeason::LATE_WINTER);
        assert_eq!(sub_season_of_step(36), SubSeason::EARLY_SPRING);
        assert_eq!(first_step(SubSeason::MID_SUMMER), 12);
        assert_eq!(step_at(f64::NAN), 0);
        assert_eq!(curve_step(30, false), 13);
        assert_eq!(BUILT_IN.start(), SubSeason::LATE_SPRING);
        assert_eq!(FallbackCalendar::from_march(12).sub_season_at(0), SubSeason::EARLY_SPRING);
    }
}
