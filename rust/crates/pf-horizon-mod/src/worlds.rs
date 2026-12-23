//! The "Poland" worlds of the running game: the model of a seed and scale, shared by the chunk generator, the biome
//! source and the density function (Horizon gives each of them the seed and nothing else to find the others by).
//!
//! Building a world takes a moment (the model's grids), so it is built once and kept; the generation threads reach it
//! through a slot of their own, without the lock.

use crate::place::cave_biomes;
use crate::place::customize;
use crate::place::pull::Pull;
use crate::place::settings::{PolandSettings, Scale};
use crate::place::world::PolandWorld;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

struct Entry {
    seed: i64,
    scale: Scale,
    world: Arc<PolandWorld>,
    /// The decoration plans of the build ranges asked for (one in practice: the level's).
    pulls: Vec<Arc<Pull>>,
}

/// The worlds kept (a game has one "Poland" overworld open; a second slot for a world opened right after another).
const KEPT: usize = 2;

static WORLDS: Mutex<Vec<Entry>> = Mutex::new(Vec::new());
/// Counts the times the worlds were forgotten: a thread's slot is of one of them.
static EPOCH: AtomicU64 = AtomicU64::new(1);

/// The preset of a world type.
pub fn preset(scale: Scale) -> PolandSettings {
    match scale {
        Scale::Realistic => PolandSettings::PRESET,
        Scale::Gameplay => PolandSettings::PRESET_GAMEPLAY,
    }
}

/// The options of the open world as it keeps them (`customize::world_text`): `None` until the world is read
/// (`options::level_loaded`) and for a world that keeps none.
static OPTIONS: RwLock<Option<String>> = RwLock::new(None);

/// The settings of the open world of a scale: its preset with the options the world keeps.
pub fn settings(scale: Scale) -> PolandSettings {
    let base = preset(scale);
    let options = OPTIONS.read().unwrap_or_else(|p| p.into_inner());
    match options.as_deref().map(|text| customize::of_world(text, base)) {
        Some(Ok(settings)) => settings,
        // `options` checks the text before it sets it, so this is a text of the other scale's making at worst.
        Some(Err(_)) | None => base,
    }
}

/// Sets the options the open world keeps and drops what was computed without them. Returns whether a world had
/// been computed already (terrain may have been generated from the preset alone).
pub fn set_options(text: Option<String>) -> bool {
    *OPTIONS.write().unwrap_or_else(|p| p.into_inner()) = text;
    let used = !WORLDS.lock().unwrap_or_else(|p| p.into_inner()).is_empty();
    forget();
    used
}

/// Drops every world (a server is about to start: its world may have other options, and the old one is closed).
pub fn forget() {
    WORLDS.lock().unwrap_or_else(|p| p.into_inner()).clear();
    EPOCH.fetch_add(1, Ordering::Relaxed);
}

fn entry(worlds: &mut Vec<Entry>, seed: i64, scale: Scale) -> &mut Entry {
    if let Some(i) = worlds.iter().position(|e| e.seed == seed && e.scale == scale) {
        return &mut worlds[i];
    }
    if worlds.len() >= KEPT {
        worlds.remove(0);
    }
    worlds.push(Entry { seed, scale, world: Arc::new(PolandWorld::new(seed, settings(scale)).with_own_caves()), pulls: Vec::new() });
    worlds.last_mut().expect("just pushed")
}

struct Slot {
    epoch: u64,
    seed: i64,
    scale: Scale,
    world: Arc<PolandWorld>,
    pull: Option<Arc<Pull>>,
    /// The ground tops of the columns last asked for (the density function asks a column many times).
    tops: Vec<(i64, i32)>,
}

const TOPS: usize = 1024;
/// No column has this key (x and z are 32 bits each).
const NO_COLUMN: i64 = i64::MIN;

thread_local! {
    static SLOT: RefCell<Option<Slot>> = const { RefCell::new(None) };
}

fn with_slot<T>(seed: i64, scale: Scale, f: impl FnOnce(&mut Slot) -> T) -> T {
    SLOT.with(|cell| {
        let mut cell = cell.borrow_mut();
        let epoch = EPOCH.load(Ordering::Relaxed);
        if !cell.as_ref().is_some_and(|s| s.epoch == epoch && s.seed == seed && s.scale == scale) {
            let world = entry(&mut WORLDS.lock().unwrap_or_else(|p| p.into_inner()), seed, scale).world.clone();
            *cell = Some(Slot { epoch, seed, scale, world, pull: None, tops: vec![(NO_COLUMN, 0); TOPS] });
        }
        f(cell.as_mut().expect("just set"))
    })
}

/// Runs `f` with the world of a seed and scale. The thread's slot is free while `f` runs: `f` may call the game,
/// and the game may come back for the terrain on the same thread.
pub fn with_world<T>(seed: i64, scale: Scale, f: impl FnOnce(&PolandWorld) -> T) -> T {
    let world = with_slot(seed, scale, |slot| slot.world.clone());
    f(&world)
}

/// The decoration plans of a world for the build range `min_y..=max_y`.
pub fn pull(seed: i64, scale: Scale, min_y: i32, max_y: i32) -> Arc<Pull> {
    with_slot(seed, scale, |slot| {
        if let Some(p) = slot.pull.as_ref().filter(|p| p.min_y() == min_y && p.max_y() == max_y) {
            return p.clone();
        }
        let mut worlds = WORLDS.lock().unwrap_or_else(|p| p.into_inner());
        let e = entry(&mut worlds, seed, scale);
        let p = match e.pulls.iter().find(|p| p.min_y() == min_y && p.max_y() == max_y) {
            Some(p) => p.clone(),
            None => {
                let p = Arc::new(Pull::new(e.world.clone(), min_y, max_y));
                e.pulls.push(p.clone());
                p
            }
        };
        slot.pull = Some(p.clone());
        p
    })
}

/// The Y of the top ground block of the model at column (x, z) (Java `getBaseHeight`: the model's top, before the
/// cover and the objects).
pub fn top(seed: i64, scale: Scale, x: i32, z: i32) -> i32 {
    with_slot(seed, scale, |slot| {
        let key = (x as i64) << 32 | (z as u32 as i64);
        let i = ((x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA6B)) as usize % TOPS;
        if slot.tops[i].0 == key {
            return slot.tops[i].1;
        }
        let top = cave_biomes::column_top(&slot.world, &slot.world.sample(x, z));
        slot.tops[i] = (key, top);
        top
    })
}
