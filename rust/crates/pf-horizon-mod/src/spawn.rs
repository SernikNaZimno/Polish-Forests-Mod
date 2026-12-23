//! The world spawn of a new "Poland" world: the first dry column of the model on a spiral around the origin, at the
//! ground. (The game's own search starts from the multi-noise climate, which the model does not follow, and may
//! settle on the sea.)

use crate::place::mod_preset;
use crate::worlds;
use mod_api::{CreateSpawnPositionEvent, Flow, ServerHost};

/// How far the dry column is looked for, in chunks (as the Java mod and the first Horizon port did).
const RADIUS_CHUNKS: i32 = 64;

/// Sets the spawn of a new world whose Overworld is a "Poland" level; any other world is left to the game.
pub fn choose(host: &mut dyn ServerHost, event: &mut CreateSpawnPositionEvent<'_>) -> Flow {
    let Some(level) = host.level("minecraft:overworld") else {
        return Flow::Continue;
    };
    let (Some((min_y, height)), Some(seed)) = (level.height(host), level.seed(host)) else {
        return Flow::Continue;
    };
    let Some(scale) = mod_preset::scale_of_range(min_y, height) else {
        return Flow::Continue;
    };
    let [x, z] = worlds::with_world(seed, scale, |world| world.spawn_column(RADIUS_CHUNKS));
    *event.position = [x, worlds::top(seed, scale, x, z) + 1, z];
    Flow::Cancel
}
