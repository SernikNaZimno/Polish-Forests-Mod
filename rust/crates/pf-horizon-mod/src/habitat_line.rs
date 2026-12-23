//! The habitat line of the debug screen (Java `HabitatDebugEntry`): the habitat of the column at the player's feet
//! as the generator has it, an entry of the position group that is switched with vanilla's.
//!
//! The line comes from the "Poland" model, which is built from the world's seed. A client is not told the seed, so
//! the line shows where the server runs in this process (single player and its LAN host) and nowhere else.

use crate::commands;
use crate::place::commands::here::HabitatInfo;
use crate::place::mod_preset;
use crate::place::settings::Scale;
use crate::running;
use crate::worlds;
use mod_api::{ClientHost, DebugEntry, DebugEntryLinesEvent, DebugGroup, RegisterDebugEntriesEvent};
use std::sync::Mutex;

const ENTRY: &str = "polishforests:habitat";
const OVERWORLD: &str = "minecraft:overworld";

/// The line of the block last asked for (the screen asks every frame; the feet move far less often).
static LAST: Mutex<Option<(i64, Scale, [i32; 3], String)>> = Mutex::new(None);

/// `register_debug_entries`.
pub fn register(event: &mut RegisterDebugEntriesEvent<'_>) {
    event.entries.push(DebugEntry { id: ENTRY.to_owned(), group: DebugGroup::Position });
}

/// `debug_entry_lines`: the line of the entry, when the window shows the "Poland" Overworld of this process.
///
/// In game: `text_string` resolves the mod's translation keys in the window's language.
pub fn lines(host: &dyn ClientHost, event: &mut DebugEntryLinesEvent<'_>) {
    if event.id != ENTRY {
        return;
    }
    let Some((seed, scale)) = running::poland() else {
        return;
    };
    let Some(player) = host.local_player() else {
        return;
    };
    if host.dimension() != OVERWORLD {
        return;
    }
    let Some(feet) = player.entity().block_position(host) else {
        return;
    };
    let mut last = LAST.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((_, _, _, line)) = last.as_ref().filter(|(s, c, at, _)| (*s, *c, *at) == (seed, scale, feet)) {
        event.lines.push(line.clone());
        return;
    }
    // The level the window shows is the one the model describes: it has the scale's build range.
    let shown = host.level(OVERWORLD).and_then(|level| level.height(host));
    if shown.and_then(|(min_y, height)| mod_preset::scale_of_range(min_y, height)) != Some(scale) {
        return;
    }
    let message = worlds::with_world(seed, scale, |world| HabitatInfo::of(world, feet[0], feet[1], feet[2]).line());
    let Ok(line) = host.text_string(&commands::message(&message)) else {
        return;
    };
    if !line.is_empty() {
        event.lines.push(line.clone());
    }
    *last = Some((seed, scale, feet, line));
}
