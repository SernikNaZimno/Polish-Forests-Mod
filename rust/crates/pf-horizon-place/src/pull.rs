//! The decoration of a chunk "on demand" (stage R9, docs/rust-horizon/04-nightly-nowy-model.md, decision D-RH8).
//!
//! Horizon's mod API gives a chunk generator one chunk to write and nothing to read: no neighbours, no blocks written
//! before. The objects of a chunk reach into its neighbours (a crown, a fallen log), so the generator of chunk C
//! cannot wait for the decoration of the chunks around it. Instead every chunk's decoration is a value of its own:
//! it is planned in memory on the pure terrain of the model (the surface plans of the chunks around it, no caves,
//! no structures, no objects of other chunks), and the blocks it writes are kept by the chunk they fall in. The
//! generator of C then takes, from the decoration of C and of its eight neighbours, the blocks that fall in C.
//!
//! The same seed, settings and chunk give the same blocks whatever order the game generates chunks in. The difference
//! from Java: an object does not see the objects of the neighbour chunks (Java decorates chunks one after another in
//! one region), so where two of them meet the more solid block wins ([`rank`]).

use super::blocks::{self, BlockKey, shape};
use super::caves::CaveCarving;
use super::columns::{Run, column_runs};
use super::decoration::{ChunkObjects, DecorationStats, ObjectWorld, Probe, map_tag, tags};
use super::world::{ChunkPlan, PolandWorld};
use pf_core::surface::Material;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// How many chunk plans and decorations a world keeps (each generation thread asks for the 5 x 5 plans and the
/// 3 x 3 decorations around its chunk; neighbours ask for most of them again).
const PLANS_KEPT: usize = 1024;
const DECORATIONS_KEPT: usize = 512;

/// The blocks one chunk's decoration writes, by the chunk they fall in.
#[derive(Debug, Default)]
pub struct Decorated {
    pub stats: DecorationStats,
    writes: HashMap<(i32, i32), Vec<([i32; 3], Arc<BlockKey>)>>,
}

impl Decorated {
    /// The writes that fall in chunk (chunk_x, chunk_z), in no order (each position once).
    pub fn in_chunk(&self, chunk_x: i32, chunk_z: i32) -> &[([i32; 3], Arc<BlockKey>)] {
        self.writes.get(&(chunk_x, chunk_z)).map_or(&[], Vec::as_slice)
    }

    /// Every write, for tests.
    pub fn all(&self) -> impl Iterator<Item = &([i32; 3], Arc<BlockKey>)> {
        self.writes.values().flatten()
    }
}

/// One world's plans and decorations, shared by the generation threads.
pub struct Pull {
    world: Arc<PolandWorld>,
    min_y: i32,
    max_y: i32,
    materials: Vec<Arc<BlockKey>>,
    air: Arc<BlockKey>,
    plans: Mutex<HashMap<(i32, i32), Arc<ChunkPlan>>>,
    decorations: Mutex<HashMap<(i32, i32), Arc<Decorated>>>,
}

impl Pull {
    /// `min_y..=max_y` is the level's build range.
    pub fn new(world: Arc<PolandWorld>, min_y: i32, max_y: i32) -> Self {
        Pull {
            world,
            min_y,
            max_y,
            materials: blocks::material_table().into_iter().map(Arc::new).collect(),
            air: Arc::new(BlockKey::of("minecraft:air")),
            plans: Mutex::new(HashMap::new()),
            decorations: Mutex::new(HashMap::new()),
        }
    }

    pub fn world(&self) -> &Arc<PolandWorld> {
        &self.world
    }

    pub fn min_y(&self) -> i32 {
        self.min_y
    }

    pub fn max_y(&self) -> i32 {
        self.max_y
    }

    /// The block of a surface material.
    pub fn material(&self, m: Material) -> &Arc<BlockKey> {
        &self.materials[m.ordinal()]
    }

    /// The surface plan of a chunk (kept).
    pub fn plan(&self, chunk_x: i32, chunk_z: i32) -> Arc<ChunkPlan> {
        if let Some(p) = self.plans.lock().unwrap_or_else(|p| p.into_inner()).get(&(chunk_x, chunk_z)) {
            return p.clone();
        }
        // Planned outside the lock: two threads may plan the same chunk, with the same result.
        let plan = Arc::new(self.world.chunk(chunk_x, chunk_z, self.min_y, self.max_y));
        let mut plans = self.plans.lock().unwrap_or_else(|p| p.into_inner());
        if plans.len() >= PLANS_KEPT {
            plans.clear();
        }
        plans.entry((chunk_x, chunk_z)).or_insert(plan).clone()
    }

    /// The non-air runs of the 256 columns of a chunk's terrain, column `i = x << 4 | z` (what the generator writes
    /// before the decoration).
    pub fn terrain(&self, chunk_x: i32, chunk_z: i32) -> Vec<Vec<Run>> {
        let plan = self.plan(chunk_x, chunk_z);
        let bounds = plan.surface.rock_bounds();
        (0..256).map(|i| column_runs(&plan.surface, &bounds, i, self.min_y, self.max_y)).collect()
    }

    /// The caves of a chunk in a world that carves its own ([`PolandWorld::with_own_caves`]): the blocks they change
    /// in the terrain ([`CaveCarving::changes`]), written after it and before the objects. The caves that open the
    /// ground come with the plan; the others, which nothing planted on the chunk can see, are carved here.
    pub fn caves(&self, chunk_x: i32, chunk_z: i32) -> Option<Arc<CaveCarving>> {
        let caves = self.world.own_caves()?;
        let plan = self.plan(chunk_x, chunk_z);
        Some(match &plan.caves {
            Some(carving) => carving.clone(),
            None => Arc::new(caves.carve(&self.world, &plan, self.min_y, self.max_y)),
        })
    }

    /// The decoration of a chunk, planned on the terrain of the model alone (kept).
    pub fn decoration(&self, chunk_x: i32, chunk_z: i32) -> Result<Arc<Decorated>, String> {
        if let Some(d) = self.decorations.lock().unwrap_or_else(|p| p.into_inner()).get(&(chunk_x, chunk_z)) {
            return Ok(d.clone());
        }
        let mut w = PlanWorld {
            pull: self,
            center: (chunk_x, chunk_z),
            plans: HashMap::new(),
            overlay: HashMap::new(),
            tops: HashMap::new(),
        };
        let stats = match ChunkObjects::decorate(&self.world, &mut w, chunk_x, chunk_z) {
            Ok(Ok(stats)) => stats,
            Ok(Err(e)) => return Err(e),
            Err(never) => match never {},
        };
        let mut writes: HashMap<(i32, i32), Vec<([i32; 3], Arc<BlockKey>)>> = HashMap::new();
        for (pos, key) in w.overlay {
            writes.entry((pos[0] >> 4, pos[2] >> 4)).or_default().push((pos, key));
        }
        let decorated = Arc::new(Decorated { stats, writes });
        let mut decorations = self.decorations.lock().unwrap_or_else(|p| p.into_inner());
        if decorations.len() >= DECORATIONS_KEPT {
            decorations.clear();
        }
        Ok(decorations.entry((chunk_x, chunk_z)).or_insert(decorated).clone())
    }

    /// The blocks the decorations of chunk (chunk_x, chunk_z) and of its eight neighbours write into that chunk, over
    /// its terrain: each position once, air where a block of the terrain is taken away. The chunk's own decoration
    /// goes first and whole; a neighbour's block then replaces what is there only when it is at least as solid
    /// ([`rank`]), and a neighbour takes a block away only from the bare terrain.
    pub fn chunk_objects(&self, chunk_x: i32, chunk_z: i32) -> Result<HashMap<[i32; 3], Arc<BlockKey>>, String> {
        let plan = self.plan(chunk_x, chunk_z);
        let own = self.decoration(chunk_x, chunk_z)?;
        let mut merged: HashMap<[i32; 3], Arc<BlockKey>> = own.in_chunk(chunk_x, chunk_z).iter().cloned().collect();
        for dx in -1..=1 {
            for dz in -1..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let other = self.decoration(chunk_x + dx, chunk_z + dz)?;
                for (pos, key) in other.in_chunk(chunk_x, chunk_z) {
                    let air = shape::air(key);
                    match merged.get(pos) {
                        Some(_) if air => {}
                        Some(there) if rank(key) < rank(there) => {}
                        None if !air && rank(key) < rank(self.base(&plan, *pos)) => {}
                        _ => {
                            merged.insert(*pos, key.clone());
                        }
                    }
                }
            }
        }
        Ok(merged)
    }

    /// The block of the terrain at a position of the chunk of `plan`.
    fn base(&self, plan: &ChunkPlan, pos: [i32; 3]) -> &Arc<BlockKey> {
        let [x, y, z] = pos;
        if y < self.min_y || y > self.max_y {
            return &self.air;
        }
        let i = ((x & 15) << 4 | (z & 15)) as usize;
        if y > plan.surface.top(i).max(plan.surface.water_top(i)) {
            return &self.air;
        }
        // The caves that open the ground of the chunk: an object must not stand over an opening.
        match plan.caves.as_ref().and_then(|caves| caves.get(i, y)) {
            Some(Material::AIR) => &self.air,
            Some(changed) => self.material(changed),
            None => self.material(plan.surface.material(i, y)),
        }
    }
}

/// How solid a block is where the decorations of two chunks meet: air, then the plants and other blocks a tree may
/// replace, then leaves, then everything else (wood, soil, rock).
pub fn rank(k: &BlockKey) -> u8 {
    if shape::air(k) {
        0
    } else if map_tag(&k.name, tags::LEAVES) {
        2
    } else if map_tag(&k.name, tags::REPLACEABLE_BY_TREES) || k.name == "minecraft:snow" {
        1
    } else {
        3
    }
}

/// The terrain of the model around one chunk, with the blocks its decoration writes over it.
struct PlanWorld<'a> {
    pull: &'a Pull,
    /// The chunk being decorated: writes beyond its eight neighbours are dropped (Java's generation region refuses
    /// them the same way), since no chunk would ever take them.
    center: (i32, i32),
    plans: HashMap<(i32, i32), Arc<ChunkPlan>>,
    overlay: HashMap<[i32; 3], Arc<BlockKey>>,
    /// The highest block written in a column, for the height queries.
    tops: HashMap<(i32, i32), i32>,
}

impl PlanWorld<'_> {
    fn plan(&mut self, chunk_x: i32, chunk_z: i32) -> &Arc<ChunkPlan> {
        self.plans.entry((chunk_x, chunk_z)).or_insert_with(|| self.pull.plan(chunk_x, chunk_z))
    }

    fn at(&mut self, pos: [i32; 3]) -> Arc<BlockKey> {
        if let Some(k) = self.overlay.get(&pos) {
            return k.clone();
        }
        let pull = self.pull;
        let plan = self.plan(pos[0] >> 4, pos[2] >> 4);
        pull.base(plan, pos).clone()
    }
}

impl ObjectWorld for PlanWorld<'_> {
    type Error = std::convert::Infallible;

    fn seed(&self) -> i64 {
        self.pull.world.seed()
    }

    fn min_y(&self) -> i32 {
        self.pull.min_y
    }

    fn max_y(&self) -> i32 {
        self.pull.max_y
    }

    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Self::Error> {
        let k = self.at(pos);
        Ok(if shape::air(&k) {
            Probe { air: true, ..Probe::default() }
        } else {
            Probe {
                air: false,
                replaceable_by_trees: map_tag(&k.name, tags::REPLACEABLE_BY_TREES),
                leaves: map_tag(&k.name, tags::LEAVES),
            }
        })
    }

    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<BlockKey>, Self::Error> {
        Ok(self.at(pos))
    }

    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, Self::Error> {
        let k = self.at(pos);
        Ok(!shape::air(&k) && map_tag(&k.name, tag))
    }

    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), Self::Error> {
        let (dx, dz) = ((pos[0] >> 4) - self.center.0, (pos[2] >> 4) - self.center.1);
        if pos[1] < self.pull.min_y || pos[1] > self.pull.max_y || !(-1..=1).contains(&dx) || !(-1..=1).contains(&dz) {
            return Ok(());
        }
        if !shape::air(block) {
            let top = self.tops.entry((pos[0], pos[2])).or_insert(pos[1]);
            *top = (*top).max(pos[1]);
        }
        self.overlay.insert(pos, Arc::new(block.clone()));
        Ok(())
    }

    fn motion_blocking_top(&mut self, x: i32, z: i32) -> Result<i32, Self::Error> {
        let i = ((x & 15) << 4 | (z & 15)) as usize;
        let (min_y, max_y) = (self.pull.min_y, self.pull.max_y);
        let plan = self.plan(x >> 4, z >> 4);
        let mut y = plan.surface.top(i).max(plan.surface.water_top(i)).min(max_y);
        if let Some(&top) = self.tops.get(&(x, z)) {
            y = y.max(top);
        }
        while y >= min_y {
            let k = self.at([x, y, z]);
            if !shape::fluid_empty(&k) || super::tatra::solid(&k) || k.name.ends_with("_leaves") {
                return Ok(y + 1);
            }
            y -= 1;
        }
        Ok(min_y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::settings::PolandSettings;

    const MIN_Y: i32 = -64;
    const MAX_Y: i32 = 319;

    fn pull(seed: i64) -> Pull {
        Pull::new(Arc::new(PolandWorld::new(seed, PolandSettings::PRESET_GAMEPLAY)), MIN_Y, MAX_Y)
    }

    /// A chunk with trees in a forest of the gameplay world.
    fn forest_chunk(p: &Pull) -> (i32, i32) {
        for [x, z] in super::super::world::square_spiral(24) {
            let d = p.decoration(x, z).expect("decoration");
            if d.stats.trees >= 4 {
                return (x, z);
            }
        }
        panic!("no forest chunk near the origin");
    }

    #[test]
    fn a_decoration_is_the_same_whenever_it_is_asked() {
        let (a, b) = (pull(20260523), pull(20260523));
        let (x, z) = forest_chunk(&a);
        // `b` plans the neighbours first, as another generation order would.
        for dx in -1..=1 {
            for dz in -1..=1 {
                b.decoration(x + dx, z + dz).expect("decoration");
            }
        }
        let sorted = |p: &Pull| {
            let d = p.decoration(x, z).expect("decoration");
            let mut all: Vec<([i32; 3], String)> = d.all().map(|(pos, k)| (*pos, k.to_string())).collect();
            all.sort();
            all
        };
        assert_eq!(sorted(&a), sorted(&b));
        assert!(!sorted(&a).is_empty());
    }

    #[test]
    fn the_objects_of_a_chunk_stay_in_it_and_cover_its_neighbours_reach() {
        let p = pull(20260523);
        let (x, z) = forest_chunk(&p);
        let own = p.decoration(x, z).expect("decoration");
        // Nothing reaches beyond the eight neighbours (the generator reads only those).
        for (pos, _) in own.all() {
            let (dx, dz) = ((pos[0] >> 4) - x, (pos[2] >> 4) - z);
            assert!((-1..=1).contains(&dx) && (-1..=1).contains(&dz), "{pos:?} of chunk ({x}, {z})");
            assert!((MIN_Y..=MAX_Y).contains(&pos[1]));
        }
        let merged = p.chunk_objects(x, z).expect("objects");
        for pos in merged.keys() {
            assert_eq!((pos[0] >> 4, pos[2] >> 4), (x, z));
        }
        // The chunk's own objects are all there, as they were planned.
        for (pos, key) in own.in_chunk(x, z) {
            let there = merged.get(pos).expect("own write kept");
            assert!(there == key || rank(there) >= rank(key), "{pos:?}: {there} over {key}");
        }
        // And what the neighbours reach in with: every block of theirs that is at least as solid as what was there.
        let mut reached = 0;
        for dx in -1..=1 {
            for dz in -1..=1 {
                if (dx, dz) != (0, 0) {
                    reached += p.decoration(x + dx, z + dz).expect("decoration").in_chunk(x, z).len();
                }
            }
        }
        assert!(merged.len() >= own.in_chunk(x, z).len());
        assert!(merged.len() <= own.in_chunk(x, z).len() + reached);
    }

    #[test]
    fn the_more_solid_block_wins_where_two_chunks_meet() {
        let log = BlockKey::of("minecraft:oak_log");
        let leaves = BlockKey::of("polishforests:oak_leaves");
        let fern = BlockKey::of("minecraft:fern");
        let air = BlockKey::of("minecraft:air");
        assert!(rank(&log) > rank(&leaves) && rank(&leaves) > rank(&fern) && rank(&fern) > rank(&air));
        assert_eq!(rank(&BlockKey::of("minecraft:podzol")), rank(&log));
    }

    #[test]
    fn the_terrain_runs_are_the_plan() {
        let p = pull(20260523);
        let plan = p.plan(3, -2);
        let runs = p.terrain(3, -2);
        assert_eq!(runs.len(), 256);
        for (i, column) in runs.iter().enumerate() {
            let top = plan.surface.top(i).max(plan.surface.water_top(i)).min(MAX_Y);
            assert_eq!(column.first().map(|r| r.top), Some(top), "column {i}");
            for r in column {
                for y in r.bottom()..=r.top {
                    assert_eq!(plan.surface.material(i, y), r.material);
                }
            }
        }
    }

    #[test]
    fn the_caves_come_with_the_terrain_and_nothing_stands_over_an_opening() {
        assert!(pull(20260523).caves(0, 0).is_none(), "a world without caves of its own");
        let world = Arc::new(PolandWorld::new(20260523, PolandSettings::PRESET_GAMEPLAY).with_own_caves());
        let p = Pull::new(world.clone(), MIN_Y, MAX_Y);
        let caves = world.own_caves().expect("the preset asks for caves");
        let (mut openings, mut covered) = (0, 0);
        for [cx, cz] in super::super::world::square_spiral(40) {
            let entrance = (0..256).any(|i| caves.open((cx << 4) + (i >> 4), (cz << 4) + (i & 15), 0.0) > 0.0);
            if !entrance && covered >= 2 {
                continue;
            }
            let plan = p.plan(cx, cz);
            let carving = p.caves(cx, cz).expect("caves");
            let Some(of_plan) = &plan.caves else {
                // Caves under cover: the terrain's alone.
                covered += 1;
                assert_eq!(carving.opened(&plan.surface), [0; 4]);
                continue;
            };
            assert!(Arc::ptr_eq(&carving, of_plan));
            openings += 1;
            let objects = p.chunk_objects(cx, cz).expect("objects");
            let opened = carving.opened(&plan.surface);
            for i in (0..256).filter(|i| opened[i >> 6] >> (i & 63) & 1 != 0) {
                let (x, z, top) = (plan.min_x() + (i as i32 >> 4), plan.min_z() + (i as i32 & 15), plan.surface.top(i));
                assert!(shape::air(p.base(&plan, [x, top, z])), "the plan's block stays in the opening at {x} {top} {z}");
                assert!(!shape::air(p.base(&plan, [x, carving.solid_top(i), z])));
                // A crown may hang over the opening; nothing stands on the block the caves took.
                if let Some(k) = objects.get(&[x, top + 1, z]) {
                    assert!(rank(k) == 0 || rank(k) == 2, "{k} over the opening at {x} {top} {z}");
                }
                // And nothing fills the opening again (the soil of the forest floor, a root).
                for y in carving.solid_top(i) + 1..=top {
                    if let Some(k) = objects.get(&[x, y, z]) {
                        assert!(rank(k) <= 2, "{k} in the opening at {x} {y} {z}");
                    }
                }
            }
            if openings >= 8 {
                break;
            }
        }
        assert!(openings >= 4 && covered >= 2, "{openings} chunks with openings, {covered} without");
    }
}
