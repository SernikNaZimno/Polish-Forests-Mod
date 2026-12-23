//! The world type "Default + Polish Forests" (Java `worldgen/vanilla`, step W1, step DR4-lite; R8b of the port): the
//! vanilla overworld with the vanilla forests replaced by habitat biomes of the mod ([`REPLACEMENTS`], Java
//! `VanillaForests`), the chunk habitats read from the vanilla terrain with the blocked and open-trees masks (Java
//! `VanillaForestWorld.habitats`), the forest of that world (its own stand seed, the gameplay scale's k, the habitat
//! of the surface biome as the sampler of the forest blend) and the decoration of a chunk in Java's order.
//!
//! What needs Horizon (the terrain, the biome sampling, the base temperatures of the vanilla biomes) comes in as plain
//! values and closures, so everything here is pure and tested without the game. Nothing binds it to the game on
//! Horizon's mod API yet (docs/rust-horizon/04-nightly-nowy-model.md, section 8).

use super::decoration::{DecorationStats, ObjectWorld};
use super::forest::{Forest, ForestParams, ForestWorld};
use super::habitats::{Around, ChunkHabitats, NO_WATER};
use pf_core::habitat::{Association, ForestSiteType, Habitat, HabitatBiome, LandCover, Soil, Species, Zone};
use pf_core::landscape::LandscapeScale;
use pf_core::noise::Noise;
use pf_core::stand::plant_layer::ChunkEcotones;
use pf_core::surface::{LooseCover, Material, SurfaceBuilder, VerticalScale};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

/// The world preset's id (Java `data/polishforests/worldgen/world_preset/default_polish_forests.json`).
pub const PRESET_ID: &str = "polishforests:default_polish_forests";
/// Its label: the Java lang key of the world preset.
pub const PRESET_LABEL: &str = "generator.polishforests.default_polish_forests";
/// The Java biome source type of the preset (`VanillaForestsBiomeSource`); a Java world's saved stem names it.
pub const BIOME_SOURCE: &str = "polishforests:vanilla_forests";
/// The key of the overworld generator object that marks a Horizon world of this type (the stem stays a vanilla noise
/// stem otherwise, as the "Poland" one does, `super::preset`).
pub const MARKER_KEY: &str = "polishforests:vanilla_forests";

/// Vanilla forest biome (path in the `minecraft` namespace) → habitat biome of the mod (Java `REPLACEMENTS`, in order).
pub const REPLACEMENTS: [(&str, HabitatBiome); 11] = [
    ("forest", HabitatBiome::OAK_HORNBEAM_FOREST),
    ("flower_forest", HabitatBiome::OAK_HORNBEAM_FOREST),
    ("birch_forest", HabitatBiome::MIXED_FOREST),
    ("old_growth_birch_forest", HabitatBiome::MIXED_FOREST),
    ("dark_forest", HabitatBiome::LOWLAND_BEECH_FOREST),
    ("taiga", HabitatBiome::MIXED_PINE_FOREST),
    ("old_growth_pine_taiga", HabitatBiome::FRESH_PINE_FOREST),
    ("old_growth_spruce_taiga", HabitatBiome::MONTANE_SPRUCE_FOREST),
    ("snowy_taiga", HabitatBiome::MONTANE_SPRUCE_FOREST),
    ("windswept_forest", HabitatBiome::MONTANE_BEECH_FOREST),
    ("swamp", HabitatBiome::ALDER_CARR),
];

/// Vanilla forests and wooded biomes that stay (Java `KEPT`).
pub const KEPT: [&str; 8] =
    ["jungle", "sparse_jungle", "bamboo_jungle", "mangrove_swamp", "pale_garden", "cherry_grove", "grove", "dappled_forest"];

/// Oceanicity O of the chunk habitats of that world (Java `OCEANICITY`).
pub const OCEANICITY: f32 = 0.45;
/// Mountain influence P of the chunk habitats (Java `MOUNTAIN_INFLUENCE`): every flagged species' ramp is full, and the
/// glacial erratics (P ≤ 0.3) do not appear.
pub const MOUNTAIN_INFLUENCE: f32 = 0.65;

/// Salt of the stand map's seed (Java `VanillaForestWorld.STAND_SALT`).
pub const STAND_SALT: &str = "vanilla_forests.stands";
/// Salt of the seed of the soil patches (Java `SOIL_SALT`).
pub const SOIL_SALT: &str = "vanilla_forests.soil";
/// Least height difference to a neighbour of the chunk that makes a column too steep (Java `STEEP`).
pub const STEEP: i32 = 4;
/// Block Y at which the surface biome of a column is read for the blend (Java `SURFACE_BIOME_Y`).
pub const SURFACE_BIOME_Y: i32 = 319;
/// Managed share of the stands (Java `PolandSettings.DEFAULT.managedForestShare()`).
pub const MANAGED_SHARE: f64 = 0.85;

/// Salt of the copse field (Java `COPSE_SALT`).
pub const COPSE_SALT: &str = "vanilla_forests.copses";
/// Wavelength of the copse field (blocks).
pub const COPSE_WAVELENGTH: f64 = 40.0;
/// Least value of the copse field in a copse.
pub const COPSE_THRESHOLD: f64 = 0.55;

/// The vanilla placed features skipped at the decoration of that world type (Java `REPLACED_TREE_FEATURES`).
pub const REPLACED_TREE_FEATURES: [&str; 3] = ["trees_plains", "trees_meadow", "trees_grove"];
/// The replaced features that still run after the planner's trees (Java `BEE_TREE_FEATURES`: the meadow's bee nests).
pub const BEE_TREE_FEATURES: [&str; 1] = ["trees_meadow"];

/// The habitat biome replacing the vanilla biome with this path, or none when it stays.
pub fn replacement(path: &str) -> Option<HabitatBiome> {
    REPLACEMENTS.iter().find(|(p, _)| *p == path).map(|&(_, b)| b)
}

/// Whether a habitat biome replaces some vanilla forest in that world (Java `present`).
pub fn present(biome: HabitatBiome) -> bool {
    REPLACEMENTS.iter().any(|&(_, b)| b == biome)
}

/// Range flags of the species the forest carries in that world (Java `flags`).
pub fn flags(biome: HabitatBiome) -> i32 {
    match biome {
        HabitatBiome::OAK_HORNBEAM_FOREST | HabitatBiome::MIXED_FOREST => Species::FLAG_HORNBEAM,
        HabitatBiome::LOWLAND_BEECH_FOREST => Species::FLAG_BEECH | Species::FLAG_HORNBEAM,
        HabitatBiome::MIXED_PINE_FOREST => Species::FLAG_SPRUCE,
        HabitatBiome::MONTANE_SPRUCE_FOREST => Species::FLAG_SPRUCE | Species::FLAG_FIR,
        HabitatBiome::MONTANE_BEECH_FOREST => Species::FLAG_BEECH | Species::FLAG_FIR | Species::FLAG_SPRUCE,
        _ => 0,
    }
}

/// Forest site type of the canonical code (Java `siteType`).
pub fn site_type(biome: HabitatBiome) -> ForestSiteType {
    match biome {
        HabitatBiome::FRESH_PINE_FOREST => ForestSiteType::FRESH_CONIFEROUS,
        HabitatBiome::MIXED_PINE_FOREST => ForestSiteType::FRESH_MIXED_CONIFEROUS,
        HabitatBiome::MIXED_FOREST => ForestSiteType::FRESH_MIXED_BROADLEAVED,
        HabitatBiome::OAK_HORNBEAM_FOREST | HabitatBiome::LOWLAND_BEECH_FOREST => ForestSiteType::FRESH_BROADLEAVED,
        HabitatBiome::MONTANE_SPRUCE_FOREST => ForestSiteType::MOUNTAIN_CONIFEROUS,
        HabitatBiome::MONTANE_BEECH_FOREST => ForestSiteType::MOUNTAIN_BROADLEAVED,
        HabitatBiome::ALDER_CARR => ForestSiteType::ALDER_SWAMP,
        _ => ForestSiteType::NONE,
    }
}

/// The canonical code of a habitat biome of [`REPLACEMENTS`] (Java `code`), none for any other biome.
pub fn code(biome: HabitatBiome) -> Option<i32> {
    present(biome).then(|| {
        Habitat::pack(
            biome,
            Zone::NONE,
            site_type(biome),
            Association::TYPICAL,
            LandCover::for_biome(biome),
            flags(biome),
            Soil::for_biome(biome, Zone::NONE),
        )
    })
}

/// What a foreign column stands for at the forest edges of the mod (Java `Foreign`, in order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreign {
    /// Any land: plains, meadows, deserts, mountains, the vanilla forests that stay.
    Land,
    River,
    Sea,
    Beach,
}

impl Foreign {
    pub const ALL: [Foreign; 4] = [Foreign::Land, Foreign::River, Foreign::Sea, Foreign::Beach];

    /// The habitat biome whose code a foreign column carries.
    pub fn biome(self) -> HabitatBiome {
        match self {
            Foreign::Land => HabitatBiome::HAY_MEADOW,
            Foreign::River => HabitatBiome::RIVER,
            Foreign::Sea => HabitatBiome::SEA,
            Foreign::Beach => HabitatBiome::BEACH,
        }
    }
}

/// The code of a foreign column of this kind (Java `foreignCode`).
pub fn foreign_code(kind: Foreign) -> i32 {
    let b = kind.biome();
    Habitat::pack(b, Zone::NONE, ForestSiteType::NONE, Association::TYPICAL, LandCover::for_biome(b), 0, Soil::for_biome(b, Zone::NONE))
}

/// The kind of a vanilla biome that is not replaced, from its tags (`is_river`, `is_ocean`, `is_beach`) and, without
/// them, from its path (Java `foreign`).
pub fn foreign(path: &str, river: bool, ocean: bool, beach: bool) -> Foreign {
    if river || path.contains("river") {
        Foreign::River
    } else if ocean || path.contains("ocean") {
        Foreign::Sea
    } else if beach || path.contains("beach") || path == "stony_shore" {
        Foreign::Beach
    } else {
        Foreign::Land
    }
}

/// The open land whose trees are the planner's (Java `OpenLand`, step DR4-lite).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenLand {
    /// `plains`, `sunflower_plains`, `meadow`: lone trees and copses.
    Meadow,
    /// `grove`: the planner's montane spruces on the snowy ground.
    Grove,
}

/// The open land of a vanilla biome path, or none for a biome whose trees stay vanilla (Java `openLand`).
pub fn open_land(path: &str) -> Option<OpenLand> {
    match path {
        "plains" | "sunflower_plains" | "meadow" => Some(OpenLand::Meadow),
        "grove" => Some(OpenLand::Grove),
        _ => None,
    }
}

fn open_land_code_of(association: Association, flags: i32) -> i32 {
    let b = Foreign::Land.biome();
    Habitat::pack(b, Zone::NONE, ForestSiteType::NONE, association, LandCover::for_biome(b), flags, Soil::for_biome(b, Zone::NONE))
}

/// Code of a copse column of the open land (Java `COPSE_CODE`).
pub fn copse_code() -> i32 {
    open_land_code_of(Association::FIELD_COPSE, Species::FLAG_HORNBEAM)
}

/// Code of a grove column (Java `GROVE_CODE`).
pub fn grove_code() -> i32 {
    open_land_code_of(Association::GROVE_SPRUCES, Species::FLAG_SPRUCE)
}

/// Whether a code is one of the open land the planner's trees may stand on (Java `openLandCode(int)`).
pub fn open_land_code(code: i32) -> bool {
    code == foreign_code(Foreign::Land) || code == copse_code() || code == grove_code()
}

/// Whether column (x, z) of the open land [`OpenLand::Meadow`] lies in a copse (Java `copse`).
pub fn copse(copses: &Noise, x: i32, z: i32) -> bool {
    copses.at(x as f64, z as f64, COPSE_WAVELENGTH) >= COPSE_THRESHOLD
}

/// The code of a column of a vanilla biome: a grove or copse code on the open land with trees, else `plain` (Java
/// `columnCode`).
pub fn column_code(open: Option<OpenLand>, copse: bool, plain: i32) -> i32 {
    match open {
        Some(OpenLand::Grove) => grove_code(),
        Some(OpenLand::Meadow) if copse => copse_code(),
        _ => plain,
    }
}

/// Whether a code is the code of a habitat biome of this world (Java `VanillaForestWorld.forest`).
pub fn forest(code: i32) -> bool {
    present(Habitat::biome(code))
}

/// The habitat code of a column of the biome `name` (Java `VanillaForestWorld.computeCode`): a habitat biome of the
/// mod (`polishforests:<id>`) that replaces a forest has its canonical code, and so has a vanilla forest that is
/// replaced (the same code whether the biome source swapped it or not); any other biome the foreign code of its kind.
pub fn biome_code(name: &str, river: bool, ocean: bool, beach: bool) -> i32 {
    let (namespace, path) = name.split_once(':').unwrap_or(("minecraft", name));
    let habitat = match namespace {
        "polishforests" => HabitatBiome::by_id(path),
        "minecraft" => replacement(path),
        _ => None,
    };
    if let Some(c) = habitat.and_then(code) {
        return c;
    }
    foreign_code(foreign(path, river, ocean, beach))
}

/// The open land of a biome by its full name (only vanilla biomes have one).
pub fn open_land_of(name: &str) -> Option<OpenLand> {
    name.strip_prefix("minecraft:").and_then(open_land)
}

/// The vanilla biome a habitat biome stands for in that world, when it replaces exactly one name's worth of climate:
/// every replaced path with its habitat biome, for the base temperatures of the replaced forests.
pub fn replaced_paths(biome: HabitatBiome) -> impl Iterator<Item = &'static str> {
    REPLACEMENTS.iter().filter(move |&&(_, b)| b == biome).map(|&(p, _)| p)
}

/// Whether column `i` differs by at least [`STEEP`] blocks from a neighbour column of the chunk (Java `steep`).
pub fn steep(tops: &[i16; 256], i: usize) -> bool {
    let (x, z) = (i >> 4, i & 15);
    let t = tops[i] as i32;
    let d = |j: usize| (t - tops[j] as i32).abs() >= STEEP;
    x > 0 && d(i - 16) || x < 15 && d(i + 16) || z > 0 && d(i - 1) || z < 15 && d(i + 1)
}

/// What the habitats of one column of the vanilla terrain are made from (read by the bundle at the end of the chunk's
/// terrain stage, before any feature writes into it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    /// The top ground block (Java heightmap `OCEAN_FLOOR_WG`).
    pub top: i32,
    /// The top block of any kind (Java heightmap `WORLD_SURFACE_WG`), and whether its fluid is water.
    pub surface: i32,
    pub surface_water: bool,
    /// The code of the biome the vanilla zoom picks at the top block ([`biome_code`]) and its open land.
    pub code: i32,
    pub open: Option<OpenLand>,
    /// The top block carries vegetation (`#minecraft:substrate_overworld`, `#minecraft:sand`, gravel), or is a snow
    /// block (the ground of a grove).
    pub soil: bool,
    pub snow_block: bool,
}

/// The chunk habitats of the vanilla terrain (Java `VanillaForestWorld.habitats`): codes with the copses and groves,
/// tops, water, the structure mask, the blocked columns (not a forest of the mod, no soil, too steep) and the open land
/// with trees (soil and not steep).
pub fn chunk_habitats(
    chunk_x: i32,
    chunk_z: i32,
    columns: &[Column],
    copses: &Noise,
    structures: Option<[u8; 256]>,
) -> ChunkHabitats {
    assert_eq!(columns.len(), 256, "a chunk has 256 columns");
    let (x0, z0) = (chunk_x.wrapping_shl(4), chunk_z.wrapping_shl(4));
    let mut codes = [0i32; 256];
    let mut top = [0i16; 256];
    let mut water = [NO_WATER; 256];
    let mut ground = [false; 256];
    for (i, c) in columns.iter().enumerate() {
        let (x, z) = (x0 + (i as i32 >> 4), z0 + (i as i32 & 15));
        top[i] = c.top as i16;
        if c.surface > c.top && c.surface_water {
            water[i] = c.surface as i16;
        }
        codes[i] = match c.open {
            Some(land) => column_code(Some(land), land == OpenLand::Meadow && copse(copses, x, z), c.code),
            None => c.code,
        };
        ground[i] = c.soil || c.open == Some(OpenLand::Grove) && c.snow_block;
    }
    let mut blocked = [0u64; 4];
    let mut open_trees = [0u64; 4];
    for i in 0..256 {
        let steep = steep(&top, i);
        if columns[i].open.is_some() && ground[i] && !steep {
            open_trees[i >> 6] |= 1 << (i & 63);
        }
        if !forest(codes[i]) || !ground[i] || steep {
            blocked[i >> 6] |= 1 << (i & 63);
        }
    }
    ChunkHabitats {
        chunk_x,
        chunk_z,
        codes,
        top,
        water,
        oceanicity: OCEANICITY,
        mountain_influence: MOUNTAIN_INFLUENCE,
        structures: structures.unwrap_or([pf_core::surface::structure_ground::NO_PIECES; 256]),
        cave_opened: [0; 4],
        blocked,
        open_trees,
    }
}

/// The soil tops of a chunk's habitat columns (Java `soilTops`): each dry, unblocked column away from structure pieces
/// whose top block is a grass block (`grass[i]`) and whose biome's soil has another top. Returns (column, material).
pub fn soil_tops(h: &ChunkHabitats, soil: &SurfaceBuilder, grass: &[bool]) -> Vec<(usize, Material)> {
    let mut out = Vec::new();
    for i in 0..256 {
        if h.blocked(i) || h.has_water(i) || h.piece_distance(i) <= 1 || !grass[i] {
            continue;
        }
        let (x, z) = (h.min_x() + (i as i32 >> 4), h.min_z() + (i as i32 & 15));
        let top = soil.soil_top(h.codes[i], x, z);
        if top != Material::GRASS_BLOCK {
            out.push((i, top));
        }
    }
    out
}

/// The surface code sampler of the forest blend: the habitat code of the biome at the top of column (x, z), no zoom.
pub type SurfaceCode = Arc<dyn Fn(i32, i32) -> i32 + Send + Sync>;
/// The vanilla temperature of a biome with base temperature `base` at a block (`Biome.getHeightAdjustedTemperature`).
pub type VanillaTemperature = Box<dyn Fn(f32, [i32; 3]) -> f32 + Send + Sync>;
/// The height of the generated surface of column (x, z): the first free Y above it (Java
/// `getBaseHeight(WORLD_SURFACE_WG)`), for the coordinates of the command reports.
pub type BaseHeight = Box<dyn Fn(i32, i32) -> i32 + Send + Sync>;

/// The habitats of a generated chunk and the base temperature of each column's vanilla biome before the swap (Java
/// `ColumnClimate`, step C2).
#[derive(Clone, Debug)]
pub struct VanillaChunk {
    pub habitats: Arc<ChunkHabitats>,
    pub bases: [f32; 256],
}

/// Chunks kept per world until their decoration and their neighbours' read them (oldest dropped first).
const KEPT_CHUNKS: usize = 16384;

/// The forests of the mod in one world of that type (Java `VanillaForestWorld`): shared by every generation thread.
pub struct VanillaForestWorld {
    seed: i64,
    sea_level: i32,
    copses: Noise,
    soil: SurfaceBuilder,
    surface_code: SurfaceCode,
    temperature: VanillaTemperature,
    base_height: OnceLock<BaseHeight>,
    forest: OnceLock<Result<Forest, String>>,
    chunks: Mutex<(HashMap<(i32, i32), Arc<VanillaChunk>>, VecDeque<(i32, i32)>)>,
}

impl std::fmt::Debug for VanillaForestWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VanillaForestWorld").field("seed", &self.seed).finish_non_exhaustive()
    }
}

impl VanillaForestWorld {
    /// The world of a seed; `surface_code` samples the habitat code of the surface biome ([`SURFACE_BIOME_Y`]),
    /// `temperature` the vanilla height-adjusted temperature.
    pub fn new(seed: i64, sea_level: i32, surface_code: SurfaceCode, temperature: VanillaTemperature) -> Self {
        let root = Noise::new(seed);
        VanillaForestWorld {
            seed,
            sea_level,
            copses: root.derive(COPSE_SALT),
            soil: SurfaceBuilder::new(root.derive(SOIL_SALT).seed(), VerticalScale::GAMEPLAY, true, LooseCover::THIN, false),
            surface_code,
            temperature,
            base_height: OnceLock::new(),
            forest: OnceLock::new(),
            chunks: Mutex::new((HashMap::new(), VecDeque::new())),
        }
    }

    pub fn seed(&self) -> i64 {
        self.seed
    }

    pub fn sea_level(&self) -> i32 {
        self.sea_level
    }

    /// Binds the height of the generated surface (the bundle: the vanilla pipeline's base height); the first binding
    /// stays.
    pub fn set_base_height(&self, height: BaseHeight) {
        let _ = self.base_height.set(height);
    }

    /// The first free Y above the generated surface of column (x, z), when bound.
    pub fn base_height(&self, x: i32, z: i32) -> Option<i32> {
        self.base_height.get().map(|h| h(x, z))
    }

    /// The copse field of the open land.
    pub fn copses(&self) -> &Noise {
        &self.copses
    }

    /// The forest's parameters (Java `ForestWorld` of the vanilla world: gameplay k, default managed share, own stand
    /// seed, no present-day stands).
    pub fn params(seed: i64) -> ForestParams {
        ForestParams {
            seed,
            k: LandscapeScale::GAMEPLAY.local,
            stand_seed: Noise::new(seed).derive(STAND_SALT).seed(),
            managed_share: MANAGED_SHARE,
            present_day: false,
        }
    }

    /// The habitat code of the surface biome of column (x, z) (Java `surfaceCode`).
    pub fn surface_code(&self, x: i32, z: i32) -> i32 {
        (self.surface_code)(x, z)
    }

    /// The vanilla temperature of base `base` at a block.
    pub fn temperature(&self, base: f32, pos: [i32; 3]) -> f32 {
        (self.temperature)(base, pos)
    }

    /// Keeps the habitats of a chunk (Java: attached at the end of its terrain stage).
    pub fn keep(&self, chunk: VanillaChunk) -> Arc<VanillaChunk> {
        let key = (chunk.habitats.chunk_x, chunk.habitats.chunk_z);
        let chunk = Arc::new(chunk);
        let mut kept = self.chunks.lock().unwrap_or_else(|p| p.into_inner());
        let (map, order) = &mut *kept;
        if map.insert(key, chunk.clone()).is_none() {
            order.push_back(key);
            while order.len() > KEPT_CHUNKS {
                if let Some(old) = order.pop_front() {
                    map.remove(&old);
                }
            }
        }
        chunk
    }

    /// The kept habitats of a chunk, if any.
    pub fn chunk(&self, chunk_x: i32, chunk_z: i32) -> Option<Arc<VanillaChunk>> {
        self.chunks.lock().unwrap_or_else(|p| p.into_inner()).0.get(&(chunk_x, chunk_z)).cloned()
    }

    /// The habitats of the chunk and its 8 neighbours, when all are kept.
    pub fn around(&self, chunk_x: i32, chunk_z: i32) -> Option<Around> {
        let kept = self.chunks.lock().unwrap_or_else(|p| p.into_inner());
        let mut chunks = Vec::with_capacity(9);
        for n in 0..9 {
            let (dx, dz) = (n / 3 - 1, n % 3 - 1);
            chunks.push(kept.0.get(&(chunk_x + dx, chunk_z + dz))?.habitats.clone());
        }
        let chunks: [Arc<ChunkHabitats>; 9] = chunks.try_into().ok()?;
        Some(Around::of_chunks(chunk_x, chunk_z, chunks))
    }
}

impl ForestWorld for VanillaForestWorld {
    fn seed(&self) -> i64 {
        self.seed
    }
    fn forest(&self) -> Result<&Forest, String> {
        self.forest
            .get_or_init(|| {
                let sampler = self.surface_code.clone();
                Forest::build(Self::params(self.seed), Box::new(move |x: i32, z: i32| sampler(x, z)), None)
            })
            .as_ref()
            .map_err(Clone::clone)
    }
    fn soil_builder(&self) -> &SurfaceBuilder {
        &self.soil
    }
    fn vertical(&self) -> Option<VerticalScale> {
        None
    }
    fn lee_azimuth(&self, _x: f64, _z: f64) -> f64 {
        f64::NAN
    }
}

/// Index of the first column whose code is a habitat biome of this world, or none (Java `TopOfWorldPlacement.firstForest`).
pub fn first_forest(h: &ChunkHabitats) -> Option<usize> {
    (0..256).find(|&i| forest(h.codes[i]))
}

/// Decorates chunk (chunk_x, chunk_z) of that world after the vanilla decoration (Java: the soil blend at the head of
/// `applyBiomeDecoration`, the dispatchers of the habitat biomes from the first forest column (`TopOfWorldPlacement`)
/// in the `vegetal_decoration` step, `freeze_top_layer` with the column climates and the anthills; in a chunk with open
/// land with trees and no forest column only the tree stand, `VanillaTrees.plant`). A chunk whose habitats or whose
/// neighbours' habitats are not kept is left as it is (Java does not recompute missing habitats either).
pub fn decorate<W: ObjectWorld>(
    world: &VanillaForestWorld,
    w: &mut W,
    chunk_x: i32,
    chunk_z: i32,
) -> Result<Result<DecorationStats, String>, W::Error> {
    let mut stats = DecorationStats::default();
    let (Some(around), Some(own)) = (world.around(chunk_x, chunk_z), world.chunk(chunk_x, chunk_z)) else {
        return Ok(Ok(stats));
    };
    let forest_chunk = first_forest(around.own()).is_some();
    if !forest_chunk && !around.own().any_open_trees() {
        return Ok(Ok(stats));
    }
    let forest = match world.forest() {
        Ok(f) => f,
        Err(e) => return Ok(Err(e)),
    };
    if forest_chunk {
        stats.soil = super::soil::blend(world, forest, &around, w)?;
    }
    let ecotones = ChunkEcotones::new(world.seed, super::stand::region(forest, &around));
    super::stand::place(world, forest, &around, &ecotones, w, &mut stats)?;
    if !forest_chunk {
        return Ok(Ok(stats));
    }
    let cx = super::layers::Context { forest, around: &around };
    for layer in &forest.layers {
        super::layers::place(&cx, &ecotones, layer, w, &mut stats)?;
    }
    let frozen = super::freeze::place_columns(w, chunk_x, chunk_z, |i, pos| {
        self::forest(own.habitats.codes[i]).then(|| world.temperature(own.bases[i], pos))
    })?;
    stats.ice = frozen.ice;
    stats.snow = frozen.snow;
    super::anthills::place(forest, &around, w, &mut stats)?;
    Ok(Ok(stats))
}

// ------------------------------------------------------------------ the world preset

/// The overworld level stem of a new world of that type: the vanilla noise stem with [`MARKER_KEY`] (the stem stays
/// one that every Horizon path reads; the bundle swaps the forests).
pub fn overworld_stem() -> Value {
    json!({
        "type": "minecraft:overworld",
        "generator": {
            "type": "minecraft:noise",
            "settings": "minecraft:overworld",
            "biome_source": { "type": "minecraft:multi_noise", "preset": "minecraft:overworld" },
            MARKER_KEY: true,
        }
    })
}

/// Whether a saved overworld generator object is one of this world type: ours with [`MARKER_KEY`], or a Java one with
/// the biome source [`BIOME_SOURCE`].
pub fn recognizes(generator: &Value) -> bool {
    // `true` in a new stem; the byte 1 once the stem went through NBT (`json_to_tag`) and back.
    generator.get(MARKER_KEY).is_some_and(|m| m.as_bool() == Some(true) || m.as_i64() == Some(1))
        || generator["biome_source"]["type"].as_str() == Some(BIOME_SOURCE)
}

/// The generator object the vanilla pipeline is built from: the stem's, without the marker, with the Java biome source
/// unwrapped to its vanilla source.
pub fn vanilla_generator(generator: &Value) -> Value {
    let mut g = generator.clone();
    if let Some(o) = g.as_object_mut() {
        o.remove(MARKER_KEY);
    }
    if g["biome_source"]["type"].as_str() == Some(BIOME_SOURCE) {
        g["biome_source"] = generator["biome_source"]["source"].clone();
    }
    g
}

/// Java `Climate.quantizeCoord` as Horizon computes it (`(value * 10000) as i64` in `f32`).
fn quantize(value: f32) -> i64 {
    (value * 10_000.0) as i64
}

/// The `f32` an inline multi-noise parameter is written as so that Horizon quantizes it back to `q` exactly.
fn unquantize_exact(q: i64) -> Result<f32, String> {
    let mut f = q as f32 / 10_000.0;
    for _ in 0..64 {
        let back = quantize(f);
        if back == q {
            return Ok(f);
        }
        f = if back < q { f.next_up() } else { f.next_down() };
    }
    Err(format!("the climate value {q} has no exact float"))
}

/// The multi-noise biome source of the world type: the quantized vanilla overworld table (Horizon's
/// `presets["minecraft:overworld"]`) as an inline `minecraft:multi_noise` source with the replaced forests renamed to
/// their habitat biomes (`polishforests:<id>`), each entry in its place. The search tree and so every climate point's
/// leaf stay the vanilla ones, and the possible biomes come in Java's order (`possibleBiomes().map(swap).distinct()`),
/// so the decoration's feature order is Java's (a biome mapper would append the habitat biomes instead).
pub fn swapped_source(quantized: &str) -> Result<Value, String> {
    const NAMES: [&str; 6] = ["temperature", "humidity", "continentalness", "erosion", "depth", "weirdness"];
    let table: Value = serde_json::from_str(quantized).map_err(|e| format!("the overworld biome table: {e}"))?;
    let entries = table.as_array().ok_or("the overworld biome table is not a list")?;
    let mut biomes = Vec::with_capacity(entries.len());
    for e in entries {
        let name = e["biome"].as_str().ok_or("a biome table entry without a biome")?;
        let coordinates = e["coordinates"].as_array().filter(|c| c.len() == 6).ok_or("a biome table entry without 6 coordinates")?;
        let mut parameters = serde_json::Map::new();
        for (key, c) in NAMES.iter().zip(coordinates) {
            let (min, max) = match c.as_array().map(Vec::as_slice) {
                Some([a, b]) => (a.as_i64(), b.as_i64()),
                _ => (None, None),
            };
            let (min, max) = min.zip(max).ok_or("a climate interval is not two integers")?;
            parameters.insert(key.to_string(), json!([unquantize_exact(min)?, unquantize_exact(max)?]));
        }
        let offset = e["offset"].as_i64().ok_or("a biome table entry without an offset")?;
        parameters.insert("offset".into(), json!(unquantize_exact(offset)?));
        let swapped = match name.strip_prefix("minecraft:").and_then(replacement) {
            Some(b) => format!("polishforests:{}", b.id()),
            None => name.to_string(),
        };
        biomes.push(json!({ "parameters": parameters, "biome": swapped }));
    }
    Ok(json!({ "type": "minecraft:multi_noise", "biomes": biomes }))
}

/// The ids of the habitat biomes that replace vanilla forests (each once, in [`REPLACEMENTS`] order).
pub fn habitat_biome_ids() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for &(_, b) in &REPLACEMENTS {
        let id = format!("polishforests:{}", b.id());
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_replacement_is_a_forest_with_its_canonical_code() {
        for &(path, b) in &REPLACEMENTS {
            let c = code(b).expect("a replacement has a code");
            assert!(present(b), "{path}");
            assert_eq!(Habitat::biome(c), b);
            assert_eq!(Habitat::zone(c), Zone::NONE);
            assert_eq!(Habitat::cover(c), LandCover::FOREST, "{path}");
            assert_ne!(Habitat::site_type(c), ForestSiteType::NONE, "{path}");
            assert_eq!(Habitat::flags(c), flags(b));
            assert!(forest(c));
            assert!(!KEPT.contains(&path));
            assert_eq!(biome_code(&format!("minecraft:{path}"), false, false, false), c);
            assert_eq!(biome_code(&format!("polishforests:{}", b.id()), false, false, false), c);
        }
        assert!(!present(HabitatBiome::HAY_MEADOW));
        assert_eq!(code(HabitatBiome::HAY_MEADOW), None);
        assert_eq!(replacement("forest"), Some(HabitatBiome::OAK_HORNBEAM_FOREST));
        assert_eq!(replacement("old_growth_pine_taiga"), Some(HabitatBiome::FRESH_PINE_FOREST));
        assert_eq!(replacement("swamp"), Some(HabitatBiome::ALDER_CARR));
        assert_eq!(replacement("plains"), None);
        assert_eq!(replacement("dappled_forest"), None);
        assert_eq!(flags(HabitatBiome::MONTANE_SPRUCE_FOREST), Species::FLAG_SPRUCE | Species::FLAG_FIR);
        assert!(MOUNTAIN_INFLUENCE > 0.3);
        assert_eq!(habitat_biome_ids().len(), 8);
    }

    #[test]
    fn the_range_ramp_is_full_for_every_flag() {
        // Java `theRangeRampIsFullForEveryFlag`: at O and P of that world each species ramp is 1 for any jitter.
        for shift in [-1.0, 0.0, 1.0] {
            let f = pf_core::stand::species_ramp::factors(OCEANICITY as f64, MOUNTAIN_INFLUENCE as f64, shift);
            for (bit, v) in f.iter().enumerate() {
                assert!((v - 1.0).abs() < 1e-6, "flag bit {bit} at shift {shift}: {v}");
            }
        }
    }

    #[test]
    fn foreign_columns_have_distinct_non_forest_codes() {
        let mut codes = HashSet::new();
        for kind in Foreign::ALL {
            let c = foreign_code(kind);
            assert_eq!(Habitat::biome(c), kind.biome());
            assert_ne!(Habitat::cover(c), LandCover::FOREST, "{kind:?}");
            assert!(!forest(c), "{kind:?}");
            assert!(codes.insert(c), "{kind:?}: code twice");
        }
        for &(_, b) in &REPLACEMENTS {
            assert!(!codes.contains(&code(b).unwrap()));
        }
        assert_eq!(foreign("frozen_river", false, false, false), Foreign::River);
        assert_eq!(foreign("deep_lukewarm_ocean", false, false, false), Foreign::Sea);
        assert_eq!(foreign("snowy_beach", false, false, false), Foreign::Beach);
        assert_eq!(foreign("stony_shore", false, false, false), Foreign::Beach);
        assert_eq!(foreign("plains", false, false, false), Foreign::Land);
        assert_eq!(foreign("custom", false, true, false), Foreign::Sea);
        assert_eq!(biome_code("minecraft:river", false, false, false), foreign_code(Foreign::River));
        assert_eq!(biome_code("minecraft:jungle", false, false, false), foreign_code(Foreign::Land));
        assert_eq!(biome_code("polishforests:hay_meadow", false, false, false), foreign_code(Foreign::Land));
    }

    #[test]
    fn the_copse_and_grove_codes_are_open_land_of_their_own() {
        let land = foreign_code(Foreign::Land);
        let codes = [land, copse_code(), grove_code()];
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), 3);
        for c in codes {
            assert_eq!(Habitat::biome(c), HabitatBiome::HAY_MEADOW);
            assert!(!forest(c));
            assert!(open_land_code(c));
            assert_eq!(Habitat::zone(c), Zone::NONE);
            assert_eq!(Habitat::site_type(c), ForestSiteType::NONE);
        }
        assert_eq!(Habitat::association(copse_code()), Association::FIELD_COPSE);
        assert_eq!(Habitat::association(grove_code()), Association::GROVE_SPRUCES);
        assert!(Habitat::has(grove_code(), Species::SPRUCE));
        assert!(Habitat::has(copse_code(), Species::HORNBEAM));
        for kind in [Foreign::River, Foreign::Sea, Foreign::Beach] {
            assert!(!open_land_code(foreign_code(kind)));
        }
        for &(_, b) in &REPLACEMENTS {
            assert!(!open_land_code(code(b).unwrap()));
        }
        assert_eq!(column_code(Some(OpenLand::Grove), false, land), grove_code());
        assert_eq!(column_code(Some(OpenLand::Grove), true, land), grove_code());
        assert_eq!(column_code(Some(OpenLand::Meadow), true, land), copse_code());
        assert_eq!(column_code(Some(OpenLand::Meadow), false, land), land);
        assert_eq!(column_code(None, true, land), land);
        assert_eq!(open_land("plains"), Some(OpenLand::Meadow));
        assert_eq!(open_land("sunflower_plains"), Some(OpenLand::Meadow));
        assert_eq!(open_land("meadow"), Some(OpenLand::Meadow));
        assert_eq!(open_land("grove"), Some(OpenLand::Grove));
        assert_eq!(open_land_of("polishforests:grove"), None);
        for other in ["forest", "snowy_plains", "savanna", "desert", "cherry_grove"] {
            assert_eq!(open_land(other), None, "{other}");
        }
        assert!(KEPT.contains(&"grove"));
    }

    #[test]
    fn copses_are_rounded_patches_of_a_few_percent_of_the_open_land() {
        for seed in [20261104i64, 1, -42] {
            let copses = Noise::new(seed).derive(COPSE_SALT);
            let (mut inside, mut n) = (0, 0);
            for x in (-4000..4000).step_by(4) {
                for z in (-4000..4000).step_by(4) {
                    inside += copse(&copses, x, z) as i32;
                    n += 1;
                }
            }
            let share = inside as f64 / n as f64;
            assert!(share > 0.015 && share < 0.05, "seed {seed}: copse share {share}");
            let (mut columns, mut runs) = (0, 0);
            for z in 0..1000 {
                let mut last = false;
                for x in 0..1000 {
                    let c = copse(&copses, x, z);
                    columns += c as i32;
                    runs += (c && !last) as i32;
                    last = c;
                }
            }
            let run = if runs == 0 { 0.0 } else { columns as f64 / runs as f64 };
            assert!((5.0..=20.0).contains(&run), "seed {seed}: mean copse run {run}");
        }
    }

    #[test]
    fn steep_columns_differ_by_the_threshold_from_a_neighbour() {
        let mut tops = [64i16; 256];
        let i = 5 << 4 | 7;
        assert!(!steep(&tops, i));
        tops[i] = 67;
        assert!(!steep(&tops, i));
        tops[i] = 68;
        assert!(steep(&tops, i));
        assert!(steep(&tops, i + 16));
        assert!(!steep(&tops, 0));
    }

    fn column(code: i32, open: Option<OpenLand>) -> Column {
        Column { top: 70, surface: 70, surface_water: false, code, open, soil: true, snow_block: false }
    }

    #[test]
    fn the_chunk_habitats_block_what_the_mod_does_not_plant() {
        let oak = code(HabitatBiome::OAK_HORNBEAM_FOREST).unwrap();
        let land = foreign_code(Foreign::Land);
        let mut columns = vec![column(oak, None); 256];
        // A plains column, a rock top in the forest, a steep forest column, a lake in the forest, a grove on snow.
        columns[1] = column(land, Some(OpenLand::Meadow));
        columns[2].soil = false;
        columns[3 << 4 | 3].top = 80;
        columns[4] = Column { surface: 75, surface_water: true, ..column(oak, None) };
        columns[5] = Column { soil: false, snow_block: true, ..column(land, Some(OpenLand::Grove)) };
        columns[6] = Column { soil: false, snow_block: true, ..column(oak, None) };
        let h = chunk_habitats(10, -3, &columns, &Noise::new(9).derive(COPSE_SALT), None);
        assert!(!h.blocked(0) && !h.open_trees(0));
        assert!(h.blocked(1) && h.open_trees(1), "the plains column: blocked, but open land with trees");
        assert!(h.blocked(2) && !h.open_trees(2), "no soil");
        assert!(h.blocked(3 << 4 | 3) && h.blocked(2 << 4 | 3), "steep, and its neighbour too");
        assert!(!h.blocked(4) && h.has_water(4) && h.water[4] == 75, "water stays a forest column");
        assert!(h.blocked(5) && h.open_trees(5) && h.codes[5] == grove_code(), "a grove on its snow block");
        assert!(h.blocked(6), "a snow block is no ground of a forest");
        assert!(h.any_open_trees());
        assert_eq!((h.oceanicity, h.mountain_influence), (OCEANICITY, MOUNTAIN_INFLUENCE));
        assert_eq!(first_forest(&h), Some(0));
    }

    #[test]
    fn the_stem_is_recognised_and_unwrapped() {
        let stem = overworld_stem();
        assert!(recognizes(&stem["generator"]));
        let g = vanilla_generator(&stem["generator"]);
        assert!(g.get(MARKER_KEY).is_none());
        assert_eq!(g["biome_source"]["type"], "minecraft:multi_noise");
        let java = json!({"type": "minecraft:noise", "settings": "minecraft:overworld",
            "biome_source": {"type": BIOME_SOURCE, "source": {"type": "minecraft:multi_noise", "preset": "minecraft:overworld"}}});
        assert!(recognizes(&java));
        assert_eq!(vanilla_generator(&java)["biome_source"], json!({"type": "minecraft:multi_noise", "preset": "minecraft:overworld"}));
        assert!(!recognizes(&json!({"type": "minecraft:noise"})));
        assert!(recognizes(&json!({"type": "minecraft:noise", MARKER_KEY: 1})));
        assert!(!super::super::preset::recognizes(&stem["generator"]), "not a Poland stem");
    }

    #[test]
    fn the_swapped_source_requantizes_exactly_and_renames_in_place() {
        let mut entries = Vec::new();
        let names = ["minecraft:plains", "minecraft:forest", "minecraft:snowy_taiga", "minecraft:old_growth_spruce_taiga", "minecraft:river"];
        let mut k: i64 = 0;
        for (n, name) in names.iter().enumerate() {
            let mut coordinates = Vec::new();
            for c in 0..6 {
                k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let a = (k >> 33).rem_euclid(40001) - 20000;
                let b = a + ((k >> 13) & 0xFFF);
                coordinates.push(json!([a, b.min(20000) + c - c]));
            }
            entries.push(json!({"coordinates": coordinates, "offset": (n as i64) * 1375, "biome": name}));
        }
        // Edge values of vanilla's table.
        entries.push(json!({"coordinates": [[-20000, 20000], [-10000, 10000], [-11000, -4550], [3, 7], [0, 0], [-1, 1]], "offset": 0, "biome": "minecraft:taiga"}));
        let quantized = serde_json::to_string(&entries).unwrap();
        let source = swapped_source(&quantized).unwrap();
        let out = source["biomes"].as_array().unwrap();
        assert_eq!(out.len(), entries.len());
        let biomes: Vec<&str> = out.iter().map(|e| e["biome"].as_str().unwrap()).collect();
        assert_eq!(
            biomes,
            [
                "minecraft:plains",
                "polishforests:oak_hornbeam_forest",
                "polishforests:montane_spruce_forest",
                "polishforests:montane_spruce_forest",
                "minecraft:river",
                "polishforests:mixed_pine_forest"
            ]
        );
        const NAMES: [&str; 6] = ["temperature", "humidity", "continentalness", "erosion", "depth", "weirdness"];
        for (e, q) in out.iter().zip(&entries) {
            for (c, name) in NAMES.iter().enumerate() {
                for m in 0..2 {
                    // Horizon parses the text as f32 and quantizes it.
                    let text = e["parameters"][name][m].to_string();
                    let f: f32 = text.parse().unwrap();
                    assert!((-2.0..=2.0).contains(&f));
                    assert_eq!(quantize(f), q["coordinates"][c][m].as_i64().unwrap(), "{name} {text}");
                }
            }
            let f: f32 = e["parameters"]["offset"].to_string().parse().unwrap();
            assert_eq!(quantize(f), q["offset"].as_i64().unwrap());
        }
        for q in -20000..=20000 {
            assert_eq!(quantize(unquantize_exact(q).unwrap()), q);
        }
    }

    #[test]
    fn soil_tops_turn_only_dry_unblocked_grass() {
        let pine = code(HabitatBiome::FRESH_PINE_FOREST).unwrap();
        let columns = vec![column(pine, None); 256];
        let mut h = chunk_habitats(0, 0, &columns, &Noise::new(1).derive(COPSE_SALT), None);
        h.blocked[0] |= 1;
        let world = VanillaForestWorld::new(1, 63, Arc::new(move |_, _| pine), Box::new(|b, _| b));
        let mut grass = [true; 256];
        grass[2] = false;
        let tops = soil_tops(&h, world.soil_builder(), &grass);
        assert!(tops.iter().all(|&(i, m)| i != 0 && i != 2 && m != Material::GRASS_BLOCK));
        assert!(!tops.is_empty(), "the pine forest's podzol shows somewhere in a chunk");
    }
}
