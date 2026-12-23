//! The seasons and the forest sound of the mod, the game-independent half (Java `pl.polishforests.season`,
//! `pl.polishforests.sound` and the season parts of `pl.polishforests.client`): pure functions a game-side hook calls
//! with the world clock, a block's position and properties, the raw biome colors or a random source.
//!
//! | module | Java | what |
//! |---|---|---|
//! | [`calendar`] | `SubSeason`, `Seasons`, `FallbackCalendar`, `SeasonPhase`, `SeasonProvider`, `compat.SereneSeasonsProvider` | sub-season, year progress and color step of a day time; a new world starts in May |
//! | [`foliage`] | `FoliageCurve` | leaf colors per species, phase and step; the leafless window; conifer needles |
//! | [`leaves`] | `LeafFall`, `VanillaLeafPhase`, `client.ClientLeafFall`, `client.ClientSeasonModels` (leaves) | falling leaf chances, the phase of vanilla leaves, bare twigs and fruit models |
//! | [`fruit`] | `TreeFruit`, `BerrySeason`, `SeasonalProperties`, `block.BerryShrubBlock` (season) | the rowan's fruit look; the bilberry's `berries` state, random tick and catch-up |
//! | [`ground`] | `GroundPhases`, `block.GroundPlant`, `client.ClientSeasonModels` (herbs) | herb looks and outlines; bilberry, bracken and lily tints |
//! | [`colors`] | `client.ClientSeasonPhase`, `client.ClientGroundPlants` | the tint hooks: grass, water, leaves, twigs, herbs |
//! | [`ambience`] | `sound.AmbienceRules`, `ForestVoice`, `ForestAmbience`, `ModSounds` | the forest voices: rules, weights, the per-player schedule, volumes |
//! | [`random`] | `RandomSource`, `XoroshiroRandomSource` | the draws the rules make |
//!
//! Enum orders, constants and the floating-point arithmetic are Java's (golden test `tests/season.rs` against
//! `pf-core/tests/golden/season.txt`, dumped by `rust/golden/regen.sh season`).
//!
//! Source rule: no `crate::` paths (the mod folder holds this crate as a module, `pf-content/src/native.rs`).

pub mod ambience;
pub mod calendar;
pub mod colors;
pub mod foliage;
pub mod fruit;
pub mod ground;
pub mod leaves;
pub mod twigs;
pub mod random;

pub use ambience::{ForestKind, ForestVoice, Phase};
pub use calendar::{FallbackCalendar, SeasonState, SubSeason, BUILT_IN, STEPS};
pub use colors::{grass_color, water_color};
pub use ground::GroundPlant;
pub use random::{GameRandom, XoroshiroSource};

use pf_core::habitat::{HabitatBiome, Species};

/// The season of a level with the built-in calendar at a world clock time (`getOverworldClockTime()`).
pub fn built_in_season(day_time: i64) -> SeasonState {
    SeasonState::built_in(day_time)
}

/// The tint of a species leaf block (tint index 0) in a season: [`colors::leaf_tint`] at the season's curve step.
pub fn leaf_color(species: Species, season: &SeasonState, phase: i32, marcescent: bool, raw_foliage: u32) -> Option<u32> {
    colors::leaf_tint(species, season.curve_step(), phase, marcescent, raw_foliage)
}

/// The model of a species leaf block in a season: [`leaves::leaf_look`] at the season's color step.
pub fn leaf_look(species: Species, season: &SeasonState, phase: i32, marcescent: bool, pos: [i32; 3]) -> leaves::LeafLook {
    leaves::leaf_look(species, season.step(), phase, marcescent, pos[0], pos[1], pos[2])
}

/// The context of one ambience draw: the habitat of the voice's trunk, the sub-season and the world clock time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmbienceContext {
    pub habitat: Option<HabitatBiome>,
    pub sub_season: SubSeason,
    pub clock_time: i64,
}

/// The voice of one ambience event ([`ambience::choose`] at the part of the day of the clock time), `None` for silence.
pub fn ambience_pick<R: GameRandom>(ctx: &AmbienceContext, random: &mut R) -> Option<ForestVoice> {
    ambience::choose(ctx.habitat, ctx.sub_season, ambience::phase(ctx.clock_time), random)
}
