//! The searches of `/polishforests find` in a vanilla world that holds the mod's biome region
//! (`place::commands::region`).
//!
//! The land of such a world is the game's generator, and the game answers for it on the server's tick alone, so
//! no search samples it from a thread of its own as a "Poland" world's does:
//! - a search by surface code (`find biome`, and the sea, a river and a beach of `find`) is a walk over squares of
//!   the game's own biome search ([`Walk`]), a few squares each tick ([`SEARCH_TIME`]);
//! - the anthill search runs the plan on a thread, over a forest of its own whose land ([`Land`]) the tick reads
//!   from the generator one block of cells at a time ([`fill`]); the thread waits for the block it needs. The
//!   forest the chunks are planted with is not asked: its sampler answers open land for a cell that was not read
//!   for it, and the forest keeps what it was told.
//!
//! Both end in an outcome the tick reports ([`tick`]), with the height of the generated surface for the teleport
//! link.

use crate::commands::{self, Asker};
use crate::place::commands::region::{self, Square, SquareSearch};
use crate::place::commands::vanilla::{VanillaJob, VanillaSearch};
use crate::place::commands::{self as pure, Deadline, Outcome, Reply, SEARCH_LIMIT_MS};
use crate::place::regions_planting as planting;
use crate::place::vanilla_forests::{self as vf, VanillaForestWorld};
use crate::regions;
use mod_api::{BiomeSearch, LevelRef, ServerHost};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

const OVERWORLD: &str = "minecraft:overworld";

/// The time of a tick's walks after which no further square is asked. One square is asked in every tick that has
/// a walk: 729 columns of the generator's biomes at most (`SquareSearch::for_biomes`).
const SEARCH_TIME: Duration = Duration::from_millis(4);
/// How long a thread waits for its land before it looks again whether its search is over.
const WAIT: Duration = Duration::from_millis(50);

/// A search by surface code: the walk over the squares of the game's biome search.
struct Walk {
    asker: Asker,
    stop: Arc<AtomicBool>,
    search: VanillaSearch,
    /// The biomes of the level that carry the code.
    biomes: Vec<String>,
    squares: SquareSearch,
    /// When the search gives up.
    until: Instant,
}

static WALKS: Mutex<Vec<Walk>> = Mutex::new(Vec::new());
/// The lands of the anthill searches that run.
static LANDS: Mutex<Vec<Arc<Land>>> = Mutex::new(Vec::new());
/// The searches that ended since the last tick, to report.
static ENDED: Mutex<Vec<(Asker, VanillaSearch, Outcome)>> = Mutex::new(Vec::new());

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|p| p.into_inner())
}

/// Starts a search of `asker` in the world of `world`; `stop` ends it without a report.
pub fn start(world: &VanillaForestWorld, search: VanillaSearch, asker: Asker, stop: Arc<AtomicBool>) {
    let until = Instant::now() + Duration::from_millis(SEARCH_LIMIT_MS);
    match search.job {
        VanillaJob::Code(test) => {
            let biomes = region::level_biomes(test);
            if biomes.is_empty() {
                // No biome of such a world carries the code.
                commands::end(asker, &stop);
                lock(&ENDED).push((asker, search, Outcome::NotFound));
                return;
            }
            let squares = SquareSearch::for_biomes([search.origin[0], search.origin[2]], biomes.len());
            lock(&WALKS).push(Walk { asker, stop, search, biomes, squares, until });
        }
        VanillaJob::Anthill => anthills(world.seed(), world.sea_level(), search, asker, stop, until),
    }
}

/// After a tick of the Overworld: a part of every running search, and the reports of those that ended.
pub fn tick(host: &dyn ServerHost) -> Vec<(Asker, Vec<Reply>)> {
    let walking = !lock(&WALKS).is_empty() || !lock(&LANDS).is_empty();
    if walking && let Some(level) = host.level(OVERWORLD) {
        walk(host, level);
        fill(host, level);
    }
    let ended = std::mem::take(&mut *lock(&ENDED));
    ended
        .into_iter()
        .map(|(asker, search, outcome)| {
            let replies = pure::report(&search.name, search.radius, search.origin, &outcome, &|x, z| surface(host, x, z));
            (asker, replies)
        })
        .collect()
}

/// Ends every search without a report (their world is closing). The threads see their stop flags
/// (`commands::forget` sets them first).
pub fn forget() {
    lock(&WALKS).clear();
    lock(&ENDED).clear();
    for land in std::mem::take(&mut *lock(&LANDS)) {
        land.arrived.notify_all();
    }
}

/// The first free block above the generated surface of a column, its water counted (Java
/// `getBaseHeight(WORLD_SURFACE_WG)`).
///
/// In game: `terrain_surface` answers in the Overworld's tick for any column, loaded or not.
fn surface(host: &dyn ServerHost, x: i32, z: i32) -> Option<i32> {
    let column = host.terrain_surface(OVERWORLD, &[(x, z)]).ok()?.pop()??;
    Some(column.water.map_or(column.height, |water| water.max(column.height)))
}

// ------------------------------------------------------------------------------------------------------ the walks

/// A part of every walk: squares are asked while the tick has time, the walk that went first in this tick goes
/// last in the next. A walk that ended, or ran out of its time, is reported.
///
/// In game: `find_closest_biome` samples the generator's biome at the columns `horizontal_step` apart within
/// `radius` of the origin, at the origin's height alone when the vertical step is above the level's height, and
/// answers the first match of its spiral (Horizon `worldgen/generator.rs`, `find_closest_biome`); the biome at the
/// top of the level is the one of the surface.
fn walk(host: &dyn ServerHost, level: LevelRef) {
    let walks = std::mem::take(&mut *lock(&WALKS));
    let Some((min_y, height)) = level.height(host).filter(|_| !walks.is_empty()) else {
        lock(&WALKS).extend(walks);
        return;
    };
    let (top, whole_column) = (min_y + height - 1, height.saturating_mul(2).max(1));
    let started = Instant::now();
    let mut asked = false;
    let mut left = Vec::with_capacity(walks.len());
    for mut walk in walks {
        // Another search of the asker took its place, or the world is closing.
        if walk.stop.load(Ordering::Relaxed) {
            continue;
        }
        let late = Instant::now() > walk.until;
        let mut ended = false;
        if !late && (!asked || started.elapsed() < SEARCH_TIME) {
            asked = true;
            let biomes = &walk.biomes;
            let mut probe = |square: &Square| {
                let search = BiomeSearch::new([square.center[0], top, square.center[1]], square.radius(), square.step, whole_column);
                biomes.iter().find_map(|biome| level.find_closest_biome(host, biome, search)).map(|hit| [hit.position[0], hit.position[2]])
            };
            ended = walk.squares.advance(&mut probe, &mut || started.elapsed() < SEARCH_TIME);
        }
        if !ended && !late {
            left.push(walk);
            continue;
        }
        let outcome = match walk.squares.best() {
            // The middle of the block, as the place of a column.
            Some([x, z]) => Outcome::Found { at: [f64::from(x) + 0.5, f64::from(z) + 0.5], elevation: None, unconfirmed: !ended },
            None if ended => Outcome::NotFound,
            None => Outcome::TimedOut,
        };
        commands::end(walk.asker, &walk.stop);
        lock(&ENDED).push((walk.asker, walk.search, outcome));
    }
    if left.len() > 1 {
        left.rotate_left(1);
    }
    lock(&WALKS).extend(left);
}

// ---------------------------------------------------------------------------------------- the land of the anthills

/// The land an anthill search samples: the habitat codes of the quart cells read for it, and the blocks of cells
/// its thread waits for.
struct Land {
    known: Mutex<Known>,
    arrived: Condvar,
    stop: Arc<AtomicBool>,
    until: Instant,
    /// A cell was answered without being read, because the search was over: what the thread makes of it is not
    /// reported.
    spoiled: AtomicBool,
}

#[derive(Default)]
struct Known {
    codes: HashMap<(i32, i32), i32>,
    /// The blocks of cells asked for and not read yet.
    wanted: Vec<(i32, i32)>,
    /// The game refused a read.
    failed: bool,
}

impl Land {
    /// The sampler of the search's forest, on the search's thread: the code of the cell of a column, waited for
    /// until the tick has read the cell's block.
    fn code(&self, x: i32, z: i32) -> i32 {
        let cell = (planting::cell(x), planting::cell(z));
        let block = region::fill_block(cell);
        let mut known = lock(&self.known);
        loop {
            if let Some(code) = known.codes.get(&cell) {
                return *code;
            }
            if known.failed || self.stop.load(Ordering::Relaxed) || Instant::now() > self.until {
                self.spoiled.store(true, Ordering::Relaxed);
                return vf::foreign_code(vf::Foreign::Land);
            }
            if !known.wanted.contains(&block) {
                known.wanted.push(block);
            }
            known = self.arrived.wait_timeout(known, WAIT).unwrap_or_else(|p| p.into_inner()).0;
        }
    }
}

/// Reads one block of cells that an anthill search waits for: 1024 columns of the generator a tick. The land that
/// was served goes last in the next tick.
fn fill(host: &dyn ServerHost, level: LevelRef) {
    let lands: Vec<Arc<Land>> = lock(&LANDS).clone();
    let Some((land, block)) = lands.iter().find_map(|land| lock(&land.known).wanted.first().map(|block| (land, *block))) else {
        return;
    };
    let cells = region::fill_cells(block);
    // The thread is not kept from its land while the game reads.
    let read = regions::read_cells(host, level, &cells);
    let mut known = lock(&land.known);
    match read {
        Ok(codes) if codes.len() == cells.len() => known.codes.extend(cells.into_iter().zip(codes)),
        Ok(_) => known.failed = true,
        Err(e) => {
            known.failed = true;
            eprintln!("Polish Forests: the land of an anthill search cannot be read ({e}); the search gives up");
        }
    }
    known.wanted.retain(|wanted| *wanted != block);
    drop(known);
    land.arrived.notify_all();
    let mut all = lock(&LANDS);
    if let Some(place) = all.iter().position(|other| Arc::ptr_eq(other, land)) {
        let served = all.remove(place);
        all.push(served);
    }
}

/// The land of a search that is over is read no more.
fn leave(land: &Arc<Land>) {
    lock(&LANDS).retain(|other| !Arc::ptr_eq(other, land));
}

/// Starts the anthill search of a world with this seed and sea level on a thread of its own.
fn anthills(seed: i64, sea_level: i32, search: VanillaSearch, asker: Asker, stop: Arc<AtomicBool>, until: Instant) {
    let land = Arc::new(Land { known: Mutex::default(), arrived: Condvar::new(), stop: stop.clone(), until, spoiled: AtomicBool::new(false) });
    lock(&LANDS).push(land.clone());
    let thread = {
        let (land, stop) = (land.clone(), stop.clone());
        move || {
            let sampler = land.clone();
            let forest = VanillaForestWorld::new(
                seed,
                sea_level,
                Arc::new(move |x, z| sampler.code(x, z)),
                Box::new(move |base, pos| planting::vanilla_temperature(base, pos, sea_level)),
            );
            let mut outcome = search.execute(&forest, &Deadline::new(Duration::from_millis(SEARCH_LIMIT_MS), &stop));
            if land.spoiled.load(Ordering::Relaxed) {
                outcome = Outcome::TimedOut;
            }
            leave(&land);
            if !stop.load(Ordering::Relaxed) {
                lock(&ENDED).push((asker, search, outcome));
            }
            commands::end(asker, &stop);
        }
    };
    // No thread to search on: the asker has no running search to stop.
    if std::thread::Builder::new().name("polishforests-search".into()).spawn(thread).is_err() {
        leave(&land);
        commands::end(asker, &stop);
    }
}
