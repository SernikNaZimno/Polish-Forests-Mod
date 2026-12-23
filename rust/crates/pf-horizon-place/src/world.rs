//! A "Poland" world bound to its seed (Java `PolandChunkGenerator.model(seed)`): the landscape model, the habitat
//! classifier and the surface builder, and the chunk plan the generator fills blocks from.

use super::biomes;
use super::caves::CaveCarving;
use super::own_caves::OwnCaves;
use super::settings::PolandSettings;
use pf_core::habitat::{Habitat, HabitatBiome, HabitatClassifier};
use pf_core::landscape::{ColumnSample, LandscapeModel};
use pf_core::surface::vertical::DEEP_ROCK_Y;
use pf_core::surface::{ChunkSurface, SurfaceBuilder, VerticalScale};
use super::forest::Forest;
use super::habitats::ChunkHabitats;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Chunk habitats kept per world (the decoration of a chunk reads its 8 neighbours').
const HABITATS_KEPT: usize = 4096;
/// Final habitats of generated chunks kept per world (oldest dropped first), until their decoration reads them.
const FINAL_KEPT: usize = 16384;

/// The habitat codes and the surface plan of one chunk (columns `i = x << 4 | z`).
#[derive(Clone, Debug)]
pub struct ChunkPlan {
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub codes: [i32; 256],
    pub surface: ChunkSurface,
    /// The model samples of the 256 columns (index x · 16 + z), for the caves.
    pub samples: Vec<ColumnSample>,
    /// The caves of the chunk where they open its ground (the mod's own caves, [`PolandWorld::with_own_caves`]):
    /// what is planted on the chunk must see the openings. None in every other chunk, whose caves stay under cover.
    pub caves: Option<Arc<CaveCarving>>,
}

impl ChunkPlan {
    pub fn min_x(&self) -> i32 {
        self.chunk_x.wrapping_shl(4)
    }

    pub fn min_z(&self) -> i32 {
        self.chunk_z.wrapping_shl(4)
    }
}

/// One world's model, classifier and surface builder. Shared by every generation thread.
pub struct PolandWorld {
    seed: i64,
    settings: PolandSettings,
    model: Arc<LandscapeModel>,
    classifier: Arc<HabitatClassifier>,
    surface: SurfaceBuilder,
    quarts: QuartBiomes,
    /// The mod's own caves, in a world that carves them.
    own_caves: Option<OwnCaves>,
    forest: OnceLock<Result<Forest, String>>,
    habitats: Mutex<HashMap<(i32, i32), Arc<ChunkHabitats>>>,
    /// The final habitats of generated chunks (with the structure mask and the opened columns) and their order.
    finals: Mutex<(HashMap<(i32, i32), Arc<ChunkHabitats>>, VecDeque<(i32, i32)>)>,
    /// The same of the chunks the far terrain generated (Horizon's level-of-detail builds share the world): kept
    /// apart, or the many far chunks would push the near ones out before their decoration and the fauna read them.
    far_finals: Mutex<(HashMap<(i32, i32), Arc<ChunkHabitats>>, VecDeque<(i32, i32)>)>,
}

impl PolandWorld {
    /// Builds the world of a seed (the model's grids take a moment: build it once per world, not per chunk).
    pub fn new(seed: i64, settings: PolandSettings) -> Self {
        let model = Arc::new(LandscapeModel::new(seed, settings.scale.landscape(), settings.region_scale, settings.tatra));
        let classifier = Arc::new(HabitatClassifier::with_model(seed, model.clone(), settings.mode()));
        let surface = SurfaceBuilder::new(seed, settings.scale.vertical(), settings.cover_in_blocks, settings.loose_cover, false);
        PolandWorld {
            seed,
            settings,
            model,
            classifier,
            surface,
            quarts: QuartBiomes::new(1 << 16),
            own_caves: None,
            forest: OnceLock::new(),
            habitats: Mutex::new(HashMap::new()),
            finals: Mutex::new((HashMap::new(), VecDeque::new())),
            far_finals: Mutex::new((HashMap::new(), VecDeque::new())),
        }
    }

    /// The same world with the mod's own caves under it ([`OwnCaves`]), where its settings ask for caves: the plans
    /// of its chunks then carry the caves that open the ground. Horizon Nightly's worlds; Java's caves are vanilla's.
    pub fn with_own_caves(mut self) -> Self {
        self.own_caves = self.settings.caves.then(|| OwnCaves::new(self.seed));
        self
    }

    /// The mod's own caves of the world, if it carves them.
    pub fn own_caves(&self) -> Option<&OwnCaves> {
        self.own_caves.as_ref()
    }

    pub fn seed(&self) -> i64 {
        self.seed
    }

    pub fn settings(&self) -> &PolandSettings {
        &self.settings
    }

    pub fn vertical(&self) -> VerticalScale {
        self.settings.scale.vertical()
    }

    pub fn model(&self) -> &Arc<LandscapeModel> {
        &self.model
    }

    pub fn classifier(&self) -> &Arc<HabitatClassifier> {
        &self.classifier
    }

    pub fn surface_builder(&self) -> &SurfaceBuilder {
        &self.surface
    }

    /// The model's sample of the column at block (x, z).
    pub fn sample(&self, x: i32, z: i32) -> ColumnSample {
        self.model.sample(x as f64, z as f64)
    }

    /// The habitat code of a column at block (x, z).
    pub fn code(&self, s: &ColumnSample, x: i32, z: i32) -> i32 {
        self.classifier.classify(s, x as f64, z as f64)
    }

    /// The habitat biome of a quart column (classified through its centre, cached).
    pub fn quart_biome(&self, quart_x: i32, quart_z: i32) -> HabitatBiome {
        if let Some(b) = self.quarts.get(quart_x, quart_z) {
            return b;
        }
        let (x, z) = (biomes::quart_center(quart_x), biomes::quart_center(quart_z));
        let b = Habitat::biome(self.code(&self.sample(x, z), x, z));
        self.quarts.put(quart_x, quart_z, b);
        b
    }

    /// The chunk plan, exactly as the Java `fill()` computes it before the caves and structures: the 256 samples
    /// (reusing those the surface builder cached for its neighbours), the codes and the surface plan for the level's
    /// build range `min_y..=max_y`.
    pub fn chunk(&self, chunk_x: i32, chunk_z: i32, min_y: i32, max_y: i32) -> ChunkPlan {
        let min_x = chunk_x.wrapping_shl(4);
        let min_z = chunk_z.wrapping_shl(4);
        let mut columns = Vec::with_capacity(256);
        for i in 0..256 {
            let (x, z) = (min_x + (i >> 4), min_z + (i & 15));
            columns.push(self.surface.reuse(x, z).unwrap_or_else(|| self.sample(x, z)));
        }
        let mut codes = [0i32; 256];
        for (i, code) in codes.iter_mut().enumerate() {
            *code = self.code(&columns[i], min_x + (i as i32 >> 4), min_z + (i as i32 & 15));
        }
        let outside = |x: i32, z: i32| self.sample(x, z);
        let surface = self.surface.build(&columns, &codes, min_x, min_z, min_y, max_y, DEEP_ROCK_Y, &outside);
        let mut plan = ChunkPlan { chunk_x, chunk_z, codes, surface, samples: columns, caves: None };
        if let Some(caves) = &self.own_caves {
            plan.caves = caves.opening(self, &plan, min_y, max_y).map(Arc::new);
        }
        self.keep_habitats(&plan);
        plan
    }

    /// The forest objects of the world (built on first use; `Err` when the embedded data does not parse).
    pub fn forest(&self) -> Result<&Forest, String> {
        self.forest.get_or_init(|| Forest::new(self)).as_ref().map_err(Clone::clone)
    }

    /// The habitats of a chunk (Java `ChunkHabitats`, attached in `fill`): from the cache, else from its plan.
    pub fn habitats(&self, chunk_x: i32, chunk_z: i32, min_y: i32, max_y: i32) -> Arc<ChunkHabitats> {
        if let Some(h) = self.finals.lock().unwrap_or_else(|p| p.into_inner()).0.get(&(chunk_x, chunk_z)) {
            return h.clone();
        }
        if let Some(h) = self.far_finals.lock().unwrap_or_else(|p| p.into_inner()).0.get(&(chunk_x, chunk_z)) {
            return h.clone();
        }
        if let Some(h) = self.habitats.lock().unwrap_or_else(|p| p.into_inner()).get(&(chunk_x, chunk_z)) {
            return h.clone();
        }
        let plan = self.chunk(chunk_x, chunk_z, min_y, max_y);
        self.keep_habitats(&plan)
    }

    /// Keeps the final habitats of a generated chunk (Java: attached in `fill`): `plan` after the structure beard, the
    /// vegetation mask of the pieces (none without pieces) and the columns the caves opened. `far`: a chunk of the far
    /// terrain (its own store, the same values).
    pub fn keep_final_habitats(
        &self,
        plan: &ChunkPlan,
        structures: Option<[u8; 256]>,
        cave_opened: [u64; 4],
        far: bool,
    ) -> Arc<ChunkHabitats> {
        let center = self.sample(plan.min_x() + 8, plan.min_z() + 8);
        let mut h = ChunkHabitats::of(plan, &center);
        if let Some(mask) = structures {
            h.structures = mask;
        }
        h.cave_opened = cave_opened;
        let h = Arc::new(h);
        let key = (plan.chunk_x, plan.chunk_z);
        let store = if far { &self.far_finals } else { &self.finals };
        let mut finals = store.lock().unwrap_or_else(|p| p.into_inner());
        let (map, order) = &mut *finals;
        if map.insert(key, h.clone()).is_none() {
            order.push_back(key);
            while order.len() > FINAL_KEPT {
                if let Some(old) = order.pop_front() {
                    map.remove(&old);
                }
            }
        }
        h
    }

    fn keep_habitats(&self, plan: &ChunkPlan) -> Arc<ChunkHabitats> {
        let center = self.sample(plan.min_x() + 8, plan.min_z() + 8);
        self.keep(Arc::new(ChunkHabitats::of(plan, &center)))
    }

    fn keep(&self, h: Arc<ChunkHabitats>) -> Arc<ChunkHabitats> {
        let (chunk_x, chunk_z) = (h.chunk_x, h.chunk_z);
        let mut cache = self.habitats.lock().unwrap_or_else(|p| p.into_inner());
        if cache.len() >= HABITATS_KEPT {
            cache.clear();
        }
        cache.insert((chunk_x, chunk_z), h.clone());
        h
    }
}

impl PolandWorld {
    /// A spawn column: the first dry column (no water in the model sample) on a square spiral of chunk centres around
    /// the origin, up to `radius_chunks`; the origin when none is dry. (The vanilla spawn finder searches the
    /// multi-noise climate, which a "Poland" world does not use.)
    pub fn spawn_column(&self, radius_chunks: i32) -> [i32; 2] {
        for [cx, cz] in square_spiral(radius_chunks) {
            let (x, z) = (cx * 16 + 8, cz * 16 + 8);
            if !self.sample(x, z).has_water() {
                return [x, z];
            }
        }
        [8, 8]
    }
}

/// The positions of a square spiral around (0, 0), ring by ring, out to `radius` (inclusive).
pub fn square_spiral(radius: i32) -> impl Iterator<Item = [i32; 2]> {
    (0..=radius.max(0)).flat_map(|r| {
        let ring: Vec<[i32; 2]> = if r == 0 {
            vec![[0, 0]]
        } else {
            let mut v = Vec::with_capacity(8 * r as usize);
            for i in -r..r {
                v.push([i, -r]);
            }
            for i in -r..r {
                v.push([r, i]);
            }
            for i in (-r + 1..=r).rev() {
                v.push([i, r]);
            }
            for i in (-r + 1..=r).rev() {
                v.push([-r, i]);
            }
            v
        };
        ring.into_iter()
    })
}

/// A lock-free direct-mapped cache of quart-column biomes: the biome mapper asks for every quart of a column (one
/// per four blocks of height), the answer is the column's.
struct QuartBiomes {
    slots: Vec<AtomicU64>,
}

impl QuartBiomes {
    fn new(size: usize) -> Self {
        assert!(size.is_power_of_two());
        QuartBiomes { slots: (0..size).map(|_| AtomicU64::new(0)).collect() }
    }

    /// Entry: 1 valid bit, 8 bits of biome ordinal, 27 + 27 bits of quart coordinates (the world's ±30 million blocks
    /// are ±7.5 million quarts, inside 2^26).
    fn key(qx: i32, qz: i32) -> u64 {
        ((qx as u64) & 0x7FF_FFFF) << 27 | ((qz as u64) & 0x7FF_FFFF)
    }

    fn slot(&self, qx: i32, qz: i32) -> &AtomicU64 {
        let h = (qx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (qz as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        &self.slots[(h >> 40) as usize & (self.slots.len() - 1)]
    }

    fn get(&self, qx: i32, qz: i32) -> Option<HabitatBiome> {
        let e = self.slot(qx, qz).load(Ordering::Relaxed);
        if e >> 63 == 1 && e & ((1 << 54) - 1) == Self::key(qx, qz) {
            Some(HabitatBiome::of(((e >> 54) & 0xFF) as usize))
        } else {
            None
        }
    }

    fn put(&self, qx: i32, qz: i32, b: HabitatBiome) {
        let e = 1u64 << 63 | (b.ordinal() as u64) << 54 | Self::key(qx, qz);
        self.slot(qx, qz).store(e, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send_sync<T: Send + Sync>() {}

    #[test]
    fn the_world_is_shared_across_threads() {
        assert_send_sync::<PolandWorld>();
    }

    #[test]
    fn the_spiral_visits_every_position_of_its_square_once() {
        let v: Vec<[i32; 2]> = square_spiral(3).collect();
        assert_eq!(v.len(), 49);
        assert_eq!(v[0], [0, 0]);
        let set: std::collections::BTreeSet<[i32; 2]> = v.iter().copied().collect();
        assert_eq!(set.len(), 49);
        assert!(v.iter().all(|p| p[0].abs() <= 3 && p[1].abs() <= 3));
    }

    #[test]
    fn quart_cache_round_trip() {
        let c = QuartBiomes::new(64);
        assert_eq!(c.get(5, -7), None);
        c.put(5, -7, HabitatBiome::MIXED_FOREST);
        assert_eq!(c.get(5, -7), Some(HabitatBiome::MIXED_FOREST));
        c.put(-1_000_000, 7_000_000, HabitatBiome::MOUNTAIN_TARN);
        assert_eq!(c.get(-1_000_000, 7_000_000), Some(HabitatBiome::MOUNTAIN_TARN));
        assert_ne!(QuartBiomes::key(1, 0), QuartBiomes::key(0, 1));
        assert_ne!(QuartBiomes::key(-1, 0), QuartBiomes::key(0, -1));
    }
}
