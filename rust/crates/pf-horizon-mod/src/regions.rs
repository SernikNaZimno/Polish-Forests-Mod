//! The mod's forests in vanilla worlds: the biome region, and the stands planted in its chunks.
//!
//! The region ([`register`], `place::regions`) puts the habitat biomes of the mod on the land of about half of the
//! areas of a new vanilla Overworld. The game generates those chunks itself, and the habitat biomes carry no trees
//! (the game cannot place the mod's features), so a chunk comes bare. The mod plants it on the server once it is in
//! the world: the soil tops, the tree stand, the undergrowth, the frost and snow and the anthills of
//! `place::vanilla_forests`, the same pure code that reads the habitats of a chunk from vanilla terrain.
//!
//! A chunk goes through three stages, all of them in the Overworld's tick ([`level_tick`]):
//! - sorted: a few columns of the generator tell whether the chunk holds a forest of the region at all; a chunk
//!   that does not is forgotten, so a world without the region and the vanilla biomes of any world stay untouched;
//! - waiting: until the eight chunks around it are loaded (its trees reach into them). The wait is kept in the
//!   chunk's own saved data ([`WAITING`]), so a chunk at the edge of the generated world is planted in a later game;
//! - planted: the habitats of the nine chunks, the land around for the forest blend, a copy of the chunks' blocks,
//!   the pure decoration into that copy, and one bulk edit.
//!
//! Each tick does a bounded part of this ([`SORT_TIME`], [`PLANT_TIME`]); the rest waits for the next.
//!
//! The fauna and the commands of the mod work in the habitat biomes of such a world too. They ask here whether the
//! open world holds the region ([`region_world`], [`region_world_at`]: a cell of a habitat biome was read, or the
//! game's biome search finds a habitat biome near a player), which chunks were planted ([`take_planted`]) and for
//! the land of cells of their own ([`read_cells`]).
//!
//! What only a running game can confirm is marked "In game:" where the code relies on it.

use crate::parts;
use crate::place::biomes;
use crate::place::blocks as names;
use crate::place::forest::ForestWorld;
use crate::place::regions as region;
use crate::place::regions_planting::{self as planting, Generated};
use crate::place::vanilla_forests::{self as vf, VanillaChunk, VanillaForestWorld};
use crate::regions_world::Snapshot;
use crate::running;
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, BiomePoint, BiomeRegion, BiomeSearch, ChunkLoadEvent, ChunkUnloadEvent,
    Compound, DimensionKey, Heightmap, Holder, LevelRef, Registrar, ServerHost, Tag,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const OVERWORLD: &str = "minecraft:overworld";

/// Declares the biome region of the mod. Horizon keeps the regions of a world in its save, so the region reaches
/// the worlds made with the mod installed (and an older world whose owner adopts the installed regions).
pub fn register(registrar: &mut dyn Registrar) {
    let points = region::points()
        .into_iter()
        .map(|p| BiomePoint {
            biome: p.biome,
            temperature: p.temperature,
            humidity: p.humidity,
            continentalness: p.continentalness,
            erosion: p.erosion,
            // The surface: under the ground a column keeps its surface biome.
            depth: (0.0, 0.0),
            weirdness: p.weirdness,
            offset: 0.0,
        })
        .collect();
    let declared = registrar.declare_biome_region(region::ID, BiomeRegion::new(region::DIMENSION.to_owned(), region::WEIGHT, points));
    if let Err(e) = declared {
        eprintln!("Polish Forests: the biome region was refused ({e:?}); vanilla worlds get no forests of the mod");
    }
}

// ------------------------------------------------------------------------------------------------ what a tick may do

/// The time of a tick after which no more chunks are sorted, and after which no further step of the planting
/// starts. One batch of sorting and one step of planting run in every tick that has any.
const SORT_TIME: Duration = Duration::from_millis(3);
const PLANT_TIME: Duration = Duration::from_millis(8);
/// The chunks sorted by one read of the generator (36 columns each at most).
const SORT_BATCH: usize = 32;
/// The chunks whose habitats one step reads (256 generator columns each).
const HABITAT_CHUNKS: usize = 3;
/// The most columns of one `terrain_surface` call.
const TERRAIN_COLUMNS: usize = 4096;
/// The cells of land one step reads for the forest blend of a chunk (the first chunk of a place needs 2704, the
/// next one beside it 208).
const STEP_CELLS: usize = 1024;
/// The cells of land kept; past it they are dropped between two plantings and read again where needed.
const CELLS_KEPT: usize = 1 << 18;
/// The base temperature of a column whose biome the level does not know.
const UNKNOWN_BASE: f32 = 0.8;
/// How many refusals of the game are logged in one world.
const COMPLAINTS: u32 = 8;
/// Every so many ticks a world that has shown no forest of the region is asked for one.
const REGION_LOOK: i64 = 100;
/// The biome search that asks: the columns [`REGION_STEP`] blocks apart within [`REGION_REACH`] blocks of a player
/// (17 x 17 columns a habitat biome at most; the areas of a region are about 512 blocks wide).
const REGION_REACH: i32 = 2048;
const REGION_STEP: i32 = 256;
/// How far around its place a command asks (65 x 65 columns a habitat biome at most).
const COMMAND_REACH: i32 = 8192;
/// The planted chunks kept for the fauna between two of its ticks.
const PLANTED_KEPT: usize = 4096;

// --------------------------------------------------------------------------------------------- the wait of a chunk

/// The mark of a chunk that waits for its planting, saved with the chunk.
///
/// In game: a chunk's attachment set in the tick the chunk arrived is saved with it, and is there again
/// (`has`) when the chunk loads in a later game.
static WAITING: AttachmentType<i32> = AttachmentType {
    namespace: "polishforests",
    name: "planting",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: |stage| Ok([("stage".into(), Tag::Int(*stage))].into()),
        decode: |data: &Compound| match data.get(&"stage".into()) {
            Some(Tag::Int(stage)) => Ok(*stage),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// What the chunk hooks tell the tick.
enum Event {
    /// A chunk the game has just generated.
    New((i32, i32)),
    /// A chunk read from the save.
    Saved((i32, i32)),
    Gone((i32, i32)),
}

/// The Overworld's chunks that came and went since its last tick. The hooks only note them: the level and the
/// world's kind are known in the tick.
static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());

/// `chunk_load` on the server.
pub fn chunk_loaded(event: &ChunkLoadEvent<'_>) {
    if event.dimension != OVERWORLD {
        return;
    }
    let chunk = (event.chunk[0], event.chunk[1]);
    let event = if event.new { Event::New(chunk) } else { Event::Saved(chunk) };
    EVENTS.lock().unwrap_or_else(|p| p.into_inner()).push(event);
}

/// `chunk_unload` on the server.
pub fn chunk_unloaded(event: &ChunkUnloadEvent<'_>) {
    if event.dimension == OVERWORLD {
        EVENTS.lock().unwrap_or_else(|p| p.into_inner()).push(Event::Gone((event.chunk[0], event.chunk[1])));
    }
}

/// Nothing of a closed world is planted in the next one.
pub fn forget() {
    EVENTS.lock().unwrap_or_else(|p| p.into_inner()).clear();
    *PLANTING.lock().unwrap_or_else(|p| p.into_inner()) = None;
    forget_region();
}

// ------------------------------------------------------------------------------- what the fauna and the commands ask

/// The forests of the open vanilla Overworld once it has shown to hold the mod's biome region. Apart from
/// [`PLANTING`]: it is read from hooks that may run while a tick of the planting holds that.
static REGION: Mutex<Option<Arc<VanillaForestWorld>>> = Mutex::new(None);
/// The chunks planted since the fauna last asked.
static PLANTED: Mutex<Vec<[i32; 2]>> = Mutex::new(Vec::new());

fn forget_region() {
    *REGION.lock().unwrap_or_else(|p| p.into_inner()) = None;
    PLANTED.lock().unwrap_or_else(|p| p.into_inner()).clear();
}

/// The forests of the server's Overworld when it is a vanilla world that holds the mod's biome region: `None` in a
/// "Poland" world, in a vanilla world without the region, and until the region has shown (a tick or two into a
/// world whose player stands near a forest of the mod).
pub fn region_world() -> Option<Arc<VanillaForestWorld>> {
    REGION.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

/// [`region_world`] for a command run at `at`: a world that has not shown the region is asked for it once more,
/// farther around the command's place (the console's, or a player's with no forest near).
pub fn region_world_at(host: &dyn ServerHost, at: [f64; 3]) -> Option<Arc<VanillaForestWorld>> {
    if let Some(world) = region_world() {
        return Some(world);
    }
    {
        // A command does not run inside a tick of the planting; if one ever does, it gets what is known.
        let mut planting = PLANTING.try_lock().ok()?;
        let planting = planting.as_mut()?;
        let level = host.level(OVERWORLD)?;
        let near = planting.habitat_near(host, level, at, COMMAND_REACH);
        planting.region |= near;
        planting.tell_region();
    }
    region_world()
}

/// The chunks planted since the last call, for the animals that come with a chunk's forest. Their habitats are
/// kept ([`VanillaForestWorld::chunk`]).
pub fn take_planted() -> Vec<[i32; 2]> {
    std::mem::take(&mut *PLANTED.lock().unwrap_or_else(|p| p.into_inner()))
}

/// The habitat codes of the land of quart cells, read from the generator for a reader that keeps them itself (a
/// search): the planting keeps none of them. `Err` with no vanilla Overworld open and where the game refuses the
/// read (outside the Overworld's tick).
pub fn read_cells(host: &dyn ServerHost, level: LevelRef, cells: &[(i32, i32)]) -> Result<Vec<i32>, String> {
    let mut planting = PLANTING.lock().unwrap_or_else(|p| p.into_inner());
    let Some(planting) = planting.as_mut() else {
        return Err("no vanilla Overworld is open".to_owned());
    };
    let codes = planting.read_cells(host, level, cells);
    planting.tell_region();
    codes
}

// ------------------------------------------------------------------------------------------------- the land around

/// The land of one quart cell: the habitat code of its biome, and whether that biome takes the mod's trees.
#[derive(Clone, Copy)]
struct Cell {
    code: i32,
    planted: bool,
}

/// The land by quart cell, read from the generator: what the forest blend samples around a chunk, loaded or not.
/// The forest's sampler has no host to ask, so every cell it may need is read before a chunk is planted.
#[derive(Default)]
struct Cells {
    known: Mutex<HashMap<(i32, i32), Cell>>,
    /// The times the forest asked for a cell that was not read.
    misses: AtomicU64,
}

impl Cells {
    /// The sampler of the forest blend. A cell that was not read answers open land, and is counted: the forest
    /// keeps what it was told, so a miss is a wrong forest edge for good.
    fn code(&self, x: i32, z: i32) -> i32 {
        let cell = (planting::cell(x), planting::cell(z));
        if let Some(known) = self.known.lock().unwrap_or_else(|p| p.into_inner()).get(&cell) {
            return known.code;
        }
        if self.misses.fetch_add(1, Ordering::Relaxed) == 0 {
            eprintln!(
                "Polish Forests: the forest asked for the land at {x}, {z}, which was not read for the chunk being planted; \
                 it counts as open land (further misses are counted, not logged)"
            );
        }
        vf::foreign_code(vf::Foreign::Land)
    }
}

/// What the mod reads of a biome of the level.
#[derive(Clone, Copy)]
struct Biome {
    code: i32,
    /// The base temperature, for the frost and the snow.
    base: f32,
}

// ------------------------------------------------------------------------------------------------------ the planting

struct Wait {
    /// The chunk is known to need planting.
    sorted: bool,
    /// The chunk carries [`WAITING`].
    marked: bool,
}

/// What a step of the planting came to.
enum Step {
    /// The chunk needs another step.
    Again,
    /// The chunk is done with, planted or not.
    Next,
    /// The game refused: nothing more in this tick.
    Stop,
}

/// The planting of one open vanilla Overworld.
struct Planting {
    seed: i64,
    min_y: i32,
    height: i32,
    world: Arc<VanillaForestWorld>,
    cells: Arc<Cells>,
    /// The chunks in the world, by the chunk hooks.
    loaded: HashSet<(i32, i32)>,
    waiting: HashMap<(i32, i32), Wait>,
    /// The chunks read from the save whose mark is not looked at yet.
    saved: Vec<(i32, i32)>,
    /// The waiting chunks not sorted yet, oldest first.
    unsorted: VecDeque<(i32, i32)>,
    /// The sorted chunks whose neighbours are all loaded.
    ready: VecDeque<(i32, i32)>,
    /// A chunk came or was sorted since the ready chunks were last looked for.
    stale: bool,
    biomes: HashMap<String, Biome>,
    /// The world holds the mod's biome region: a cell of a habitat biome was read, or the game found one.
    region: bool,
    /// The game time the game was last asked for a habitat biome.
    looked: Option<i64>,
    /// Block name: whether it carries vegetation.
    soils: HashMap<String, bool>,
    /// Whether the game's tags have the vegetation ground tag.
    substrate_known: Option<bool>,
    /// The forest does not build: nothing can be planted in this world.
    broken: bool,
    complaints: u32,
}

static PLANTING: Mutex<Option<Planting>> = Mutex::new(None);

/// The end of a tick of a server level: the planting of the Overworld's chunks.
///
/// In game: in `level_tick_post` of the Overworld it is the level in place, which the bulk reads, the bulk edit
/// and `Holder::Chunk` all mean; `running::server_level` has read the level's range before this runs.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    if level.dimension() != DimensionKey::OVERWORLD {
        return;
    }
    if running::poland().is_some() {
        // A "Poland" world's generator plants its own chunks.
        forget();
        return;
    }
    let (Some(seed), Some((min_y, height)), Some(sea_level)) =
        (level.seed(&*host), level.height(&*host), level.sea_level(&*host))
    else {
        return;
    };
    let started = Instant::now();
    let events = std::mem::take(&mut *EVENTS.lock().unwrap_or_else(|p| p.into_inner()));
    let mut planting = PLANTING.lock().unwrap_or_else(|p| p.into_inner());
    if !planting.as_ref().is_some_and(|p| (p.seed, p.min_y, p.height) == (seed, min_y, height)) {
        *planting = Some(Planting::new(seed, min_y, height, sea_level));
        forget_region();
    }
    let planting = planting.as_mut().expect("just set");
    planting.note(events);
    planting.look_for_region(&*host, level);
    if !planting.broken {
        planting.sort(host, level, started);
        planting.plant(host, level, started);
    }
    planting.tell_region();
}

fn holder((x, z): (i32, i32)) -> Holder {
    Holder::Chunk([x, z])
}

/// The nine chunks around a chunk, itself among them.
fn around((x, z): (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    (-1..=1).flat_map(move |dx| (-1..=1).map(move |dz| (x + dx, z + dz)))
}

impl Planting {
    fn new(seed: i64, min_y: i32, height: i32, sea_level: i32) -> Self {
        let cells = Arc::new(Cells::default());
        let sampler = cells.clone();
        let world = VanillaForestWorld::new(
            seed,
            sea_level,
            Arc::new(move |x, z| sampler.code(x, z)),
            Box::new(move |base, pos| planting::vanilla_temperature(base, pos, sea_level)),
        );
        Planting {
            seed,
            min_y,
            height,
            world: Arc::new(world),
            cells,
            loaded: HashSet::new(),
            waiting: HashMap::new(),
            saved: Vec::new(),
            unsorted: VecDeque::new(),
            ready: VecDeque::new(),
            stale: false,
            biomes: HashMap::new(),
            region: false,
            looked: None,
            soils: HashMap::new(),
            substrate_known: None,
            broken: false,
            complaints: 0,
        }
    }

    fn complain(&mut self, what: &str, why: &str) {
        self.complaints += 1;
        if self.complaints <= COMPLAINTS {
            eprintln!("Polish Forests: {what} ({why}); the forests of this world's new chunks may stay unplanted");
        }
    }

    /// Takes in the chunks that came and went.
    fn note(&mut self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::New(chunk) => {
                    self.loaded.insert(chunk);
                    if self.waiting.insert(chunk, Wait { sorted: false, marked: false }).is_none() {
                        self.unsorted.push_back(chunk);
                    }
                    self.stale = true;
                }
                Event::Saved(chunk) => {
                    self.loaded.insert(chunk);
                    self.saved.push(chunk);
                    self.stale = true;
                }
                Event::Gone(chunk) => {
                    self.loaded.remove(&chunk);
                    // Its mark stays in its save.
                    self.waiting.remove(&chunk);
                }
            }
        }
    }

    // ------------------------------------------------------------------------------------------------- sorting

    /// Tells the chunks that need planting from those that do not, and marks the former.
    fn sort(&mut self, host: &mut dyn ServerHost, level: LevelRef, started: Instant) {
        // The chunks of an earlier game that still wait.
        for chunk in std::mem::take(&mut self.saved) {
            if self.loaded.contains(&chunk) && !self.waiting.contains_key(&chunk) && WAITING.has(&mut *host, holder(chunk)) == Ok(true) {
                self.waiting.insert(chunk, Wait { sorted: false, marked: true });
                self.unsorted.push_back(chunk);
            }
        }
        let mut batches = 0;
        while !self.unsorted.is_empty() && (batches == 0 || started.elapsed() < SORT_TIME) {
            batches += 1;
            let mut batch: Vec<(i32, i32)> = Vec::with_capacity(SORT_BATCH);
            while batch.len() < SORT_BATCH
                && let Some(chunk) = self.unsorted.pop_front()
            {
                if self.waiting.get(&chunk).is_some_and(|wait| !wait.sorted) && !batch.contains(&chunk) {
                    batch.push(chunk);
                }
            }
            let cells: Vec<(i32, i32)> = batch.iter().flat_map(|&(x, z)| cells_in(planting::sorting_cells(x, z))).collect();
            if let Err(e) = self.learn_cells(&*host, level, &cells, usize::MAX) {
                self.complain("the generator's land cannot be read", &e);
                self.unsorted.extend(batch);
                break;
            }
            for chunk in batch {
                let planted = {
                    let known = self.cells.known.lock().unwrap_or_else(|p| p.into_inner());
                    cells_in(planting::sorting_cells(chunk.0, chunk.1)).any(|cell| known.get(&cell).is_some_and(|c| c.planted))
                };
                let marked = self.waiting.get(&chunk).is_some_and(|wait| wait.marked);
                if planted {
                    let marked = marked || WAITING.set(&mut *host, holder(chunk), 1).is_ok();
                    self.waiting.insert(chunk, Wait { sorted: true, marked });
                    self.stale = true;
                } else {
                    // No forest of the region: the chunk stays as the game made it.
                    if marked {
                        let _ = WAITING.remove(&mut *host, holder(chunk));
                    }
                    self.waiting.remove(&chunk);
                }
            }
        }
        // A chunk that may leave before it is sorted is marked first, so that it is sorted when it comes back.
        for chunk in &self.unsorted {
            if let Some(wait) = self.waiting.get_mut(chunk)
                && !wait.marked
            {
                wait.marked = WAITING.set(&mut *host, holder(*chunk), 1).is_ok();
            }
        }
    }

    /// Reads the land of the cells that are not known yet, `limit` of them at most. Whether all are known now.
    ///
    /// In game: `terrain_surface` reads the generator of the level in place for any column, loaded or not, and
    /// its biome is the one the chunk gets there (the region's habitat biome in the region's areas).
    fn learn_cells(&mut self, host: &dyn ServerHost, level: LevelRef, cells: &[(i32, i32)], limit: usize) -> Result<bool, String> {
        let mut missing: Vec<(i32, i32)> = {
            let mut known = self.cells.known.lock().unwrap_or_else(|p| p.into_inner());
            if known.len() > CELLS_KEPT {
                known.clear();
            }
            let mut seen = HashSet::new();
            cells.iter().copied().filter(|cell| !known.contains_key(cell) && seen.insert(*cell)).collect()
        };
        let all = missing.len() <= limit;
        missing.truncate(limit);
        for part in missing.chunks(TERRAIN_COLUMNS) {
            let columns: Vec<(i32, i32)> = part.iter().map(|&(x, z)| (planting::cell_center(x), planting::cell_center(z))).collect();
            let read = host.terrain_surface(OVERWORLD, &columns)?;
            if read.len() != part.len() {
                return Err("the terrain read has another length than was asked for".to_owned());
            }
            let learnt: Vec<Cell> = read.iter().map(|column| self.cell(host, level, column.as_ref().map(|c| c.biome.as_str()))).collect();
            self.cells.known.lock().unwrap_or_else(|p| p.into_inner()).extend(part.iter().copied().zip(learnt));
        }
        Ok(all)
    }

    /// The land of a cell whose biome is `biome` (none: the void).
    fn cell(&mut self, host: &dyn ServerHost, level: LevelRef, biome: Option<&str>) -> Cell {
        match biome.map(|name| self.biome(host, level, name)) {
            Some(biome) => {
                let planted = planting::planted(biome.code);
                // A habitat biome in the generator's land: the world holds the region.
                self.region |= planted;
                Cell { code: biome.code, planted }
            }
            None => Cell { code: vf::foreign_code(vf::Foreign::Land), planted: false },
        }
    }

    // -------------------------------------------------------------------------------------------- the region

    /// Asks the game for a habitat biome of the region near a player, every [`REGION_LOOK`] ticks until the world
    /// has shown one: a world whose loaded chunks were all planted in an earlier game sorts no chunk that would.
    fn look_for_region(&mut self, host: &dyn ServerHost, level: LevelRef) {
        if self.region {
            return;
        }
        let Some(now) = level.game_time(host) else {
            return;
        };
        if self.looked.is_some_and(|last| (0..REGION_LOOK).contains(&(now - last))) {
            return;
        }
        self.looked = Some(now);
        let players = level.online_players(host).unwrap_or_default();
        let at = players.into_iter().find_map(|player| player.entity().position(host)).unwrap_or([0.0; 3]);
        self.region = self.habitat_near(host, level, at, REGION_REACH);
    }

    /// Whether the game's biome search finds a habitat biome of the region within `reach` blocks of a place, on
    /// the columns [`REGION_STEP`] apart. A world without the region costs eight refused searches.
    ///
    /// In game: `find_closest_biome` answers `None` at once for a biome the level's biome source cannot place
    /// (Horizon `worldgen/generator.rs`, `find_closest_biome`: the candidates are the source's possible biomes, and
    /// a region's biomes are among them), and samples the generator, loaded or not, for one it can; a vertical step
    /// above the level's height samples the origin's height alone.
    fn habitat_near(&self, host: &dyn ServerHost, level: LevelRef, at: [f64; 3], reach: i32) -> bool {
        // The top of the level: the biome of the surface, whatever lies under it.
        let origin = [at[0].floor() as i32, self.min_y + self.height - 1, at[2].floor() as i32];
        let whole_column = self.height.saturating_mul(2).max(1);
        region::habitats().into_iter().any(|biome| {
            let search = BiomeSearch::new(origin, reach, REGION_STEP, whole_column);
            level.find_closest_biome(host, &biomes::own_id(biome), search).is_some()
        })
    }

    /// Hands the forests of a world that holds the region to the fauna and the commands.
    fn tell_region(&self) {
        if self.region {
            let mut told = REGION.lock().unwrap_or_else(|p| p.into_inner());
            if told.is_none() {
                *told = Some(self.world.clone());
            }
        }
    }

    /// The habitat codes of the land of cells, read from the generator and not kept.
    fn read_cells(&mut self, host: &dyn ServerHost, level: LevelRef, cells: &[(i32, i32)]) -> Result<Vec<i32>, String> {
        let mut codes = Vec::with_capacity(cells.len());
        for part in cells.chunks(TERRAIN_COLUMNS) {
            let columns: Vec<(i32, i32)> = part.iter().map(|&(x, z)| (planting::cell_center(x), planting::cell_center(z))).collect();
            let read = host.terrain_surface(OVERWORLD, &columns)?;
            if read.len() != part.len() {
                return Err("the terrain read has another length than was asked for".to_owned());
            }
            codes.extend(read.iter().map(|column| self.cell(host, level, column.as_ref().map(|c| c.biome.as_str())).code));
        }
        Ok(codes)
    }

    fn biome(&mut self, host: &dyn ServerHost, level: LevelRef, name: &str) -> Biome {
        if let Some(known) = self.biomes.get(name) {
            return *known;
        }
        let tagged = |tag: &str| level.biome_in_tag(host, name, tag).unwrap_or(false);
        let biome = Biome {
            code: planting::biome_code(name, tagged("minecraft:is_river"), tagged("minecraft:is_ocean"), tagged("minecraft:is_beach")),
            base: level.biome_properties(host, name).map_or(UNKNOWN_BASE, |properties| properties.temperature),
        };
        self.biomes.insert(name.to_owned(), biome);
        biome
    }

    /// Whether a block carries vegetation, by its tags.
    fn soil(&mut self, host: &dyn ServerHost, block: &str) -> bool {
        if let Some(known) = self.soils.get(block) {
            return *known;
        }
        let in_tag = |name: &str, tag: &str| {
            parts::block_of(name, |text| host.block_state_id(text)).and_then(|key| host.block_in_tag(key, tag)).unwrap_or(false)
        };
        let substrate_known = *self.substrate_known.get_or_insert_with(|| in_tag("minecraft:grass_block", planting::SUBSTRATE));
        let soil = planting::soil(block, substrate_known, |tag| in_tag(block, tag));
        self.soils.insert(block.to_owned(), soil);
        soil
    }

    // ------------------------------------------------------------------------------------------------ planting

    /// Plants the chunks that are ready, a step at a time, while the tick has time.
    fn plant(&mut self, host: &mut dyn ServerHost, level: LevelRef, started: Instant) {
        let mut steps = 0;
        while steps == 0 || started.elapsed() < PLANT_TIME {
            if self.ready.is_empty() {
                if !self.stale {
                    return;
                }
                self.stale = false;
                let mut ready: Vec<(i32, i32)> =
                    self.waiting.iter().filter(|(chunk, wait)| wait.sorted && self.around_loaded(**chunk)).map(|(chunk, _)| *chunk).collect();
                // A fixed order: a tree sees the trees planted before it.
                ready.sort_unstable();
                self.ready = ready.into();
            }
            let Some(&chunk) = self.ready.front() else {
                return;
            };
            steps += 1;
            match self.step(host, level, chunk) {
                Step::Again => {}
                Step::Next => {
                    self.ready.pop_front();
                }
                Step::Stop => return,
            }
        }
    }

    fn around_loaded(&self, chunk: (i32, i32)) -> bool {
        around(chunk).all(|c| self.loaded.contains(&c))
    }

    /// One step for a ready chunk: the habitats of some of its nine chunks, or the planting itself.
    fn step(&mut self, host: &mut dyn ServerHost, level: LevelRef, chunk: (i32, i32)) -> Step {
        if !self.waiting.get(&chunk).is_some_and(|wait| wait.sorted) || !self.around_loaded(chunk) {
            return Step::Next;
        }
        let missing: Vec<(i32, i32)> =
            around(chunk).filter(|&(x, z)| self.world.chunk(x, z).is_none()).take(HABITAT_CHUNKS).collect();
        if !missing.is_empty() {
            return match self.learn_habitats(&*host, level, &missing) {
                Ok(true) => Step::Again,
                // A neighbour is not in the world after all: the chunk waits for it.
                Ok(false) => Step::Next,
                Err(e) => {
                    self.complain("the generator's terrain cannot be read", &e);
                    Step::Stop
                }
            };
        }
        let margin: Vec<(i32, i32)> = cells_in(planting::sampler_cells(chunk.0, chunk.1)).collect();
        match self.learn_cells(&*host, level, &margin, STEP_CELLS) {
            Ok(true) => {}
            Ok(false) => return Step::Again,
            Err(e) => {
                self.complain("the generator's land cannot be read", &e);
                return Step::Stop;
            }
        }
        let Some(own) = self.world.chunk(chunk.0, chunk.1) else {
            return Step::Next;
        };
        let mut copy = match Snapshot::read(&*host, OVERWORLD, self.seed, (self.min_y, self.height), chunk.0, chunk.1) {
            Ok(copy) => copy,
            Err(e) => {
                // The mark stays: the chunk is tried again when it next loads.
                self.complain("the chunks around a chunk to plant cannot be read", &e);
                self.waiting.remove(&chunk);
                return Step::Next;
            }
        };
        // The soil tops of the habitats (Java lays them with the terrain), then the stands on them.
        let habitats = &own.habitats;
        let top = |i: usize| [habitats.min_x() + (i as i32 >> 4), habitats.top[i] as i32, habitats.min_z() + (i as i32 & 15)];
        let grass: Vec<bool> = (0..256).map(|i| copy.at(top(i)).name == "minecraft:grass_block").collect();
        for (i, material) in vf::soil_tops(habitats, self.world.soil_builder(), &grass) {
            copy.put(top(i), &names::material(material));
        }
        match vf::decorate(&self.world, &mut copy, chunk.0, chunk.1) {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => {
                self.broken = true;
                eprintln!("Polish Forests: the forest of this world does not build ({e}); its chunks stay unplanted");
                return Step::Stop;
            }
            Err(never) => match never {},
        }
        let (edit, unknown) = copy.into_edit();
        if unknown > 0 {
            self.complain("a planted chunk lacks blocks", &format!("{unknown} writes name a block state the game does not have"));
        }
        // In game: one `edit_blocks` writes every run in the nine loaded chunks, relights them and sends them to
        // the players; it tells no neighbour, which the planted blocks do not need (the writers set whole states).
        if !edit.runs.is_empty()
            && let Err(e) = host.edit_blocks(OVERWORLD, &edit)
        {
            // The mark stays: the chunk is tried again when it next loads.
            self.complain("a chunk cannot be planted", &e);
            self.waiting.remove(&chunk);
            return Step::Next;
        }
        let _ = WAITING.remove(&mut *host, holder(chunk));
        self.waiting.remove(&chunk);
        // The fauna's animals of the chunk come now that its forest stands.
        let mut planted = PLANTED.lock().unwrap_or_else(|p| p.into_inner());
        if planted.len() < PLANTED_KEPT {
            planted.push([chunk.0, chunk.1]);
        }
        Step::Next
    }

    /// Reads the habitats of chunks from the generator's columns and the heights the chunks have now, and keeps
    /// them. False when one of the chunks is not loaded.
    ///
    /// The habitats of a chunk are read before any of its neighbours is planted (a chunk is planted only with all
    /// nine kept), and again in a later game, when a neighbour's crowns may hang over it: the height that is
    /// compared does not count leaves.
    ///
    /// In game: `surface_heights(MotionBlockingNoLeaves)` is one above the highest block of the column in
    /// `#minecraft:blocks_motion_in_heightmap_no_leaves` or holding a fluid, so a snow layer, a plant and the
    /// leaves of any tree (the mod's too) do not raise it, and a trunk, a wall and a lily pad do.
    fn learn_habitats(&mut self, host: &dyn ServerHost, level: LevelRef, chunks: &[(i32, i32)]) -> Result<bool, String> {
        let columns: Vec<(i32, i32)> =
            chunks.iter().flat_map(|&(x, z)| (0..256).map(move |i| (x * 16 + (i >> 4), z * 16 + (i & 15)))).collect();
        let generated = host.terrain_surface(OVERWORLD, &columns)?;
        let heights = host.surface_heights(OVERWORLD, &columns, Heightmap::MotionBlockingNoLeaves)?;
        if generated.len() != columns.len() || heights.len() != columns.len() {
            return Err("the terrain read has another length than was asked for".to_owned());
        }
        let mut all = true;
        for (n, &(chunk_x, chunk_z)) in chunks.iter().enumerate() {
            let (generated, heights) = (&generated[n * 256..(n + 1) * 256], &heights[n * 256..(n + 1) * 256]);
            if heights.iter().any(Option::is_none) {
                self.loaded.remove(&(chunk_x, chunk_z));
                all = false;
                continue;
            }
            let mut habitat_columns = Vec::with_capacity(256);
            let mut bases = [UNKNOWN_BASE; 256];
            for i in 0..256 {
                let column = generated[i].as_ref().map(|g| {
                    let biome = self.biome(host, level, &g.biome);
                    bases[i] = biome.base;
                    Generated {
                        height: g.height,
                        block: g.block.as_str(),
                        water: g.water,
                        code: biome.code,
                        soil: self.soil(host, &g.block),
                    }
                });
                habitat_columns.push(planting::column(column.as_ref(), heights[i], self.min_y).0);
            }
            let habitats = vf::chunk_habitats(chunk_x, chunk_z, &habitat_columns, self.world.copses(), None);
            self.world.keep(VanillaChunk { habitats: Arc::new(habitats), bases });
            // The centres of the chunk's own cells are among the columns read.
            let mut learnt = Vec::with_capacity(16);
            for cell_x in 0..4 {
                for cell_z in 0..4 {
                    let i = ((cell_x * 4 + 2) << 4 | (cell_z * 4 + 2)) as usize;
                    let cell = self.cell(host, level, generated[i].as_ref().map(|g| g.biome.as_str()));
                    learnt.push(((chunk_x * 4 + cell_x, chunk_z * 4 + cell_z), cell));
                }
            }
            self.cells.known.lock().unwrap_or_else(|p| p.into_inner()).extend(learnt);
        }
        Ok(all)
    }
}

/// The cells of a range (lowest and highest on x, then on z, inclusive).
fn cells_in([x0, x1, z0, z1]: [i32; 4]) -> impl Iterator<Item = (i32, i32)> {
    (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
}
