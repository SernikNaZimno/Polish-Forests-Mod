//! The forest ambience (Java `ForestAmbience`): the voices of birds from the tall trunks around the player, by the
//! habitat, the season of the built-in calendar and the part of the day (`place::season::ambience`).
//!
//! It runs in the window: the listener is the local player, the trunks and the biomes are the client level's, and
//! a voice plays for this player alone (as the Java mod sends it to the listener only). So it is heard wherever
//! the mod's forest biomes are, on a server of another process too.
//!
//! The mod's jays are the fauna's (`fauna::jay_near`, `fauna::jay_answers`): a jay near takes the place of the
//! ambience's unseen one. The fauna is the server's, so it answers only in the process that runs the server (a
//! single player game, the host of a LAN game); elsewhere no jay is near, and the screech of the unseen jay is
//! heard by this player only and alarms no animal.

use crate::config;
use crate::fauna;
use crate::pf_core::habitat::HabitatBiome;
use crate::place::commands::vanilla::habitat_of;
use crate::place::fauna::Vec3;
use crate::place::fauna::alarm::{AlarmKind, ForestAlarm};
use crate::place::season::ambience::{self as voices, AmbienceWorld, EventOutcome, JayOutcome, Listener, ModSound, PlayerView};
use crate::place::season::calendar::SeasonState;
use crate::running;
use mod_api::{ClientHost, Heightmap, LevelRef, SoundPlay, SoundSource};
use std::sync::Mutex;

const OVERWORLD: &str = "minecraft:overworld";

/// The listener of the window's player and the game time of its last tick.
struct Heard {
    player: u128,
    listener: Listener,
    ticked: i64,
}

static HEARD: Mutex<Option<Heard>> = Mutex::new(None);

/// The client level as the ambience reads it.
struct World<'a> {
    host: &'a dyn ClientHost,
    level: LevelRef,
    min_y: i32,
    /// The world clock of the tick.
    clock: i64,
}

impl World<'_> {
    /// `getHeight(MOTION_BLOCKING_NO_LEAVES, x, z)`, `None` for a column the client does not hold.
    fn height(&self, x: i32, z: i32) -> Option<i32> {
        self.host.client_surface_heights(&[(x, z)], Heightmap::MotionBlockingNoLeaves).ok()?.pop()?
    }

    /// The habitat at the surface of a column (`FaunaHabitat.surface`).
    fn surface(&self, x: i32, z: i32) -> Option<HabitatBiome> {
        self.habitat(x, self.height_no_leaves(x, z), z)
    }
}

impl AmbienceWorld for World<'_> {
    fn has_chunk(&self, chunk_x: i32, chunk_z: i32) -> bool {
        self.height(chunk_x << 4, chunk_z << 4).is_some()
    }

    fn height_no_leaves(&self, x: i32, z: i32) -> i32 {
        self.height(x, z).unwrap_or(self.min_y)
    }

    fn is_log(&self, x: i32, y: i32, z: i32) -> bool {
        let block = self.level.block(self.host, [x, y, z]);
        block.and_then(|key| self.host.block_in_tag(key, "minecraft:logs")).unwrap_or(false)
    }

    fn habitat(&self, x: i32, y: i32, z: i32) -> Option<HabitatBiome> {
        habitat_of(&self.level.client_biome(self.host, [x, y, z])?)
    }

    fn jay_near(&self, x: f64, y: f64, z: f64) -> bool {
        fauna::jay_near([x, y, z])
    }

    fn jay_answers(&mut self, x: f64, y: f64, z: f64, now: i64) -> bool {
        fauna::jay_answers([x, y, z], now, self.clock)
    }
}

/// The window's tick: one tick of the listener for each step of the level's game time (a paused game and the
/// title screen tick the window, not the level).
///
/// In game: on a client `game_time` advances with the level's ticks only; `client_surface_heights` answers the
/// `MOTION_BLOCKING_NO_LEAVES` height; `play_local_sound` plays a sound event of the mod's `sounds.json`.
pub fn client_tick(host: &mut dyn ClientHost) {
    let mut heard = HEARD.lock().unwrap_or_else(|p| p.into_inner());
    let Some(player) = host.local_player() else {
        *heard = None;
        return;
    };
    if !config::forest_ambience() || host.dimension() != OVERWORLD {
        return;
    }
    let Some(level) = host.level(OVERWORLD) else {
        return;
    };
    let (Some(now), Some(clock)) = (level.game_time(&*host), level.day_time(&*host)) else {
        return;
    };
    // A listener is of one player in one world: a game time that ran back is another world's.
    if !heard.as_ref().is_some_and(|h| h.player == player.uuid() && h.ticked <= now) {
        let uuid = player.uuid();
        let listener = Listener::new(running::seed(), (uuid >> 64) as i64, uuid as i64, now, 1);
        *heard = Some(Heard { player: uuid, listener, ticked: now - 1 });
    }
    let Some(heard) = heard.as_mut() else {
        return;
    };
    if heard.ticked == now {
        return;
    }
    heard.ticked = now;
    let entity = player.entity();
    if entity.spectator(&*host) == Some(true) {
        return;
    }
    let Some(feet) = entity.position(&*host) else {
        return;
    };
    let eye_y = feet[1] + entity.eye_height(&*host).unwrap_or(1.62);
    let running_threat = entity.is_sprinting(&*host).unwrap_or(false);
    let min_y = level.height(&*host).map_or(-64, |(min_y, _)| min_y);
    let mut world = World { host: &*host, level, min_y, clock };
    // The surface habitat only matters to the jay check (every tenth tick, a running player).
    let surface_habitat = (running_threat && now.rem_euclid(voices::JAY_CHECK) == 5)
        .then(|| world.surface(feet[0].floor() as i32, feet[2].floor() as i32))
        .flatten();
    let view = PlayerView { x: feet[0], y: feet[1], z: feet[2], eye_y, running_threat, surface_habitat };
    let sub = SeasonState::built_in(clock).sub_season;
    let out = heard.listener.tick(&mut world, &view, now, clock, sub, 1);
    let play = |id: String, at: [f64; 3], volume: f32, pitch: f32| {
        let sound = SoundPlay::at(&id, SoundSource::Ambient, at).with_volume(volume).with_pitch(pitch);
        host.play_local_sound(&sound, 0);
    };
    for event in [out.chorus, out.event].into_iter().flatten() {
        if let EventOutcome::Played(voice) = event {
            play(voice.sound.id(), [voice.x, voice.y, voice.z], voice.volume, voice.pitch);
        }
    }
    if let Some(JayOutcome::Screech { x, y, z, volume, pitch }) = out.jay {
        play(ModSound::JAY.id(), [x, y, z], volume, pitch);
        // `new ForestAlarm(at, JAY_RADIUS, JAY_STRENGTH, Kind.JAY, null)`: the animals of this process's server hear it.
        if let Ok(alarm) = ForestAlarm::new(Vec3::new(x, y, z), voices::JAY_RADIUS, voices::JAY_STRENGTH, AlarmKind::JAY, None) {
            fauna::hear(alarm);
        }
    }
}
