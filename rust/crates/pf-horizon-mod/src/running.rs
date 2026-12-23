//! The world of the server running in this process, for the code that is given no host to ask.
//!
//! A block's tick hook gets a level that knows neither the world seed nor the time of day, and the client's hooks
//! cannot read the seed at all. The server's hooks that do get a host ([`server_level`], from `server_started` and
//! each level's `level_tick_post`) keep both here. The window of a single player game runs in the same process, so
//! its hooks read the same values; with no server in the process (a remote server's client) nothing is known.

use crate::place::mod_preset;
use crate::place::settings::Scale;
use mod_api::{DimensionKey, Host, LevelRef};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU8, Ordering};

/// A server of this process has its Overworld open.
static OPEN: AtomicBool = AtomicBool::new(false);
static SEED: AtomicI64 = AtomicI64::new(0);
/// The time of day counter of the server (it runs past a day: the season calendar reads it).
static DAY_TIME: AtomicI64 = AtomicI64::new(0);
/// The scale of the server's Overworld when it is a "Poland" level: 0 for none, else the scale's place in
/// [`SCALES`] plus one.
static SCALE: AtomicU8 = AtomicU8::new(0);
/// `Level.getSkyDarken` of each level that ticked, by dimension id.
static SKY_DARKEN: Mutex<Vec<(String, i32)>> = Mutex::new(Vec::new());
/// The time of day counter as this process's window has it (a remote server's too).
static CLIENT_DAY_TIME: AtomicI64 = AtomicI64::new(0);

const SCALES: [Scale; 2] = [Scale::Realistic, Scale::Gameplay];

/// Reads what the hooks without a host need from a server level that ticked or has just opened.
pub fn server_level(host: &dyn Host, level: LevelRef, dimension: &str) {
    if let Some(darken) = level.get_sky_darken(host) {
        let mut all = SKY_DARKEN.lock().unwrap_or_else(|p| p.into_inner());
        match all.iter_mut().find(|(id, _)| id == dimension) {
            Some(entry) => entry.1 = darken,
            None => all.push((dimension.to_owned(), darken)),
        }
    }
    if level.dimension() != DimensionKey::OVERWORLD {
        return;
    }
    if let Some(seed) = level.seed(host) {
        SEED.store(seed, Ordering::Relaxed);
    }
    if let Some(day_time) = level.day_time(host) {
        DAY_TIME.store(day_time, Ordering::Relaxed);
    }
    let scale = level.height(host).and_then(|(min_y, height)| mod_preset::scale_of_range(min_y, height));
    let place = scale.and_then(|s| SCALES.iter().position(|known| *known == s)).map_or(0, |i| i as u8 + 1);
    SCALE.store(place, Ordering::Relaxed);
    OPEN.store(true, Ordering::Relaxed);
}

/// No server world is open (a server is about to start, or its Overworld closed).
pub fn forget() {
    OPEN.store(false, Ordering::Relaxed);
    SCALE.store(0, Ordering::Relaxed);
    SEED.store(0, Ordering::Relaxed);
    DAY_TIME.store(0, Ordering::Relaxed);
    SKY_DARKEN.lock().unwrap_or_else(|p| p.into_inner()).clear();
}

/// The seed of the server's world, 0 while none is known.
pub fn seed() -> i64 {
    SEED.load(Ordering::Relaxed)
}

/// The server's time of day counter.
pub fn day_time() -> i64 {
    DAY_TIME.load(Ordering::Relaxed)
}

/// `Level.getSkyDarken` of a server level as of its last tick, 0 before its first.
pub fn sky_darken(dimension: &str) -> i32 {
    let all = SKY_DARKEN.lock().unwrap_or_else(|p| p.into_inner());
    all.iter().find(|(id, _)| id == dimension).map_or(0, |(_, darken)| *darken)
}

/// The seed and the scale of the "Poland" Overworld of the server in this process: `None` with no server here or
/// another kind of world.
pub fn poland() -> Option<(i64, Scale)> {
    if !OPEN.load(Ordering::Relaxed) {
        return None;
    }
    let place = SCALE.load(Ordering::Relaxed) as usize;
    Some((seed(), *SCALES.get(place.checked_sub(1)?)?))
}

/// The window's time of day counter, kept by its tick.
pub fn set_client_day_time(day_time: i64) {
    CLIENT_DAY_TIME.store(day_time, Ordering::Relaxed);
}

pub fn client_day_time() -> i64 {
    CLIENT_DAY_TIME.load(Ordering::Relaxed)
}
