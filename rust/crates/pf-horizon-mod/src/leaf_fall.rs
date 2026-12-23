//! The falling leaves of the mod's leaf blocks through the year (Java `LeafFall` and `client.ClientLeafFall`; the
//! chances are `place::season::leaves`): none from a broadleaf crown in leaf until its autumn, more and more until
//! the leaf fall, the last ones until the crown is bare, a rare dry leaf from marcescent crowns in winter, and a
//! rare needle from the conifers. A leaf falls in the colour its block shows.
//!
//! Java changes the chance of the game's own falling leaf particle in the animation tick of the block. On Horizon
//! a block of a mod has no animation tick (the template's is not taken over), so the window's tick draws the blocks
//! around the player as the game does for its own blocks and adds the particle itself.
//!
//! Left out: the water dripping from leaves in the rain, and vanilla's own leaves, which keep the game's fall.

use crate::parts;
use crate::pf_core::habitat::Species;
use crate::place::blocks_behavior::leaves::leaves_species;
use crate::place::season::colors;
use crate::place::season::foliage;
use crate::place::season::leaves::{animated_block, leaf_start, species_leaf_fall, ANIMATED, ANIMATE_REACH};
use crate::place::season::random::{GameRandom, XoroshiroSource};
use mod_api::{BlockFace, BlockKey, ClientHost, ParticleKey, ParticleOptions, Registrar, SupportType};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// The game's falling leaf particle that takes a colour.
static PARTICLE: OnceLock<ParticleKey> = OnceLock::new();
/// Whether the game is paused: nothing is animated then.
static PAUSED: AtomicBool = AtomicBool::new(false);

/// The draws of the window's thread and the leaf blocks it has met.
struct Fall {
    random: XoroshiroSource,
    /// The species of each block met, `None` for a block that is no leaf block of the mod.
    blocks: HashMap<BlockKey, Option<Species>>,
}

thread_local! {
    static FALL: RefCell<Option<Fall>> = const { RefCell::new(None) };
}

fn new_fall() -> Fall {
    // What the eye sees only: the draws need not repeat.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    Fall { random: XoroshiroSource::new(now as i64, (now >> 64) as i64 ^ 0x6C65_6166), blocks: HashMap::new() }
}

/// Asks for the particle at the start of the game.
pub fn register(registrar: &mut dyn Registrar) {
    let _ = PARTICLE.set(registrar.particle_key("minecraft:tinted_leaves"));
}

/// `client_pause_change_post`.
pub fn pause(paused: bool) {
    PAUSED.store(paused, Ordering::Relaxed);
}

fn channels(color: u32) -> [f32; 4] {
    let channel = |shift: u32| ((color >> shift) & 0xFF) as f32 / 255.0;
    [channel(16), channel(8), channel(0), 1.0]
}

/// One tick of the window in a world, at the colour step shown.
///
/// In game: `block_state` reads the window's world around the player; `add_particle` with `minecraft:tinted_leaves`
/// and a colour draws the falling leaf of that colour; the window's tick is told of a pause by
/// `client_pause_change_post`.
pub fn client_tick(host: &mut dyn ClientHost, step: i32) {
    if PAUSED.load(Ordering::Relaxed) {
        return;
    }
    let Some(&particle) = PARTICLE.get() else {
        return;
    };
    let Some(center) = host.local_player().and_then(|player| player.entity().block_position(&*host)) else {
        return;
    };
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let mut falls: Vec<([f64; 3], u32)> = Vec::new();
    FALL.with(|cell| {
        let mut cell = cell.borrow_mut();
        let fall = cell.get_or_insert_with(new_fall);
        for reach in ANIMATE_REACH {
            for _ in 0..ANIMATED {
                let pos = animated_block(center, reach, &mut fall.random);
                let Some(state) = level.block_state(&*host, pos) else {
                    continue;
                };
                let species = match fall.blocks.get(&state.block()) {
                    Some(species) => *species,
                    None => {
                        let name = parts::name_of(state, |state| host.block_state_string(state));
                        let species = name.and_then(|name| leaves_species(&name.name));
                        fall.blocks.insert(state.block(), species);
                        species
                    }
                };
                let Some(species) = species else {
                    continue;
                };
                let Some(name) = parts::name_of(state, |state| host.block_state_string(state)) else {
                    continue;
                };
                let phase = name.property("phase").and_then(|phase| phase.parse().ok()).unwrap_or(0);
                let marcescent = name.property("marcescent") == Some("true");
                let chance = species_leaf_fall(species, step, phase, marcescent);
                if chance <= 0.0 || fall.random.next_float() >= chance {
                    continue;
                }
                // As the game's leaves: no leaf falls onto a full face right below.
                let below = [pos[0], pos[1] - 1, pos[2]];
                if level.block_face_sturdy(&*host, below, BlockFace::Up, SupportType::Full) != Some(false) {
                    continue;
                }
                let raw = if foliage::conifer(species) {
                    0
                } else {
                    let biome = level.biome_at(&*host, pos).unwrap_or_default();
                    colors::raw_foliage_of(&biome, foliage::DEFAULT_FOLIAGE)
                };
                let color = colors::leaf_tint(species, step, phase, marcescent, raw).unwrap_or(raw);
                falls.push((leaf_start(pos, &mut fall.random), color));
            }
        }
    });
    for (at, color) in falls {
        host.add_particle(&ParticleOptions::colored(particle, channels(color)), at, [0.0; 3]);
    }
}
