//! The seasons in the window: the foliage colour of the mod's biomes follows the year of the built-in calendar
//! (`place::season`; grass and water keep their colours, as in the Java mod).
//!
//! The game asks for a biome's colours only when told to, and then rebuilds the terrain, so it is told when the
//! colour step of the season changes (36 a year) and when a world opens.

use crate::place::season::{calendar::SeasonState, colors};
use crate::running;
use mod_api::{BiomeColorsEvent, ClientHost};
use std::sync::atomic::{AtomicI64, Ordering};

/// No colour step is shown (no world is open in the window).
const NONE: i64 = i64::MIN;

/// The colour step the terrain was last built with.
static SHOWN: AtomicI64 = AtomicI64::new(NONE);

/// The time of day counter of the window's world, `None` outside one.
fn day_time(host: &dyn ClientHost) -> Option<i64> {
    host.local_player()?;
    host.level(host.dimension())?.day_time(host)
}

/// `biome_colors`: the foliage of a biome of the mod at the step shown.
pub fn biome_colors(host: &dyn ClientHost, event: &mut BiomeColorsEvent<'_>) {
    if !event.biome.starts_with("polishforests:") {
        return;
    }
    let step = match SHOWN.load(Ordering::Relaxed) {
        // Asked before the first tick of a world: the step of its clock, which the tick then finds shown.
        NONE => match day_time(host) {
            Some(day_time) => i64::from(SeasonState::built_in(day_time).curve_step()),
            None => return,
        },
        step => step,
    };
    if let Some(foliage) = colors::biome_foliage_of(event.biome, step as i32) {
        event.colors.foliage = foliage;
    }
}

/// The window's tick: asks the game to take the biome colours again when the colour step changed.
///
/// In game: `client_tick_post` also runs on the title screen (no local player there), and
/// `refresh_biome_colors` calls `biome_colors` for the mod's biomes of a world made by a mod's generator.
pub fn client_tick(host: &mut dyn ClientHost) {
    let Some(day_time) = day_time(host) else {
        SHOWN.store(NONE, Ordering::Relaxed);
        return;
    };
    running::set_client_day_time(day_time);
    let step = i64::from(SeasonState::built_in(day_time).curve_step());
    if SHOWN.swap(step, Ordering::Relaxed) != step {
        host.refresh_biome_colors();
    }
}
