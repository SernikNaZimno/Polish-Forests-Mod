//! The terrain of a "Poland" chunk in Horizon's terms: the chunk plan's block runs written into a `TerrainChunk`
//! (Java `PolandChunkGenerator.fill`, without caves and structure ground yet), the primed heightmaps, and the
//! far-terrain columns (`SurfaceSample`, `LodColumn`) from the model sample alone.

use super::blocks::BlockStates;
use super::hw::heightmap::HeightmapType;
use super::hw::registry::BlockStateId;
use super::hw::worldgen::biome::BiomeId;
use super::hw::worldgen::generator::{GenBlockStates, GeneratorData, LodColumn, SurfaceSample};
use super::hw::worldgen::terrain::{PreLightChunkStage, TerrainChunk, TerrainError};
use super::place::biomes::{self, BiomeIds};
use super::caves::SulfurChunk;
use super::place::caves::CaveCarving;
use super::place::columns::column_runs;
use super::place::world::{ChunkPlan, PolandWorld};
use horizon_core::position::ChunkPos;
use pf_core::habitat::{Habitat, HabitatBiome};
use pf_core::surface::Material;
use std::sync::Arc;

/// The heightmaps a generated chunk has primed at the TERRAIN status.
pub const HEIGHTMAPS: [HeightmapType; 6] = [
    HeightmapType::WorldSurfaceWg,
    HeightmapType::OceanFloorWg,
    HeightmapType::MotionBlocking,
    HeightmapType::MotionBlockingNoLeaves,
    HeightmapType::OceanFloor,
    HeightmapType::WorldSurface,
];

/// One world's terrain: its model, block states, biome ids and build range.
pub struct PolandTerrain {
    world: Arc<PolandWorld>,
    blocks: Arc<BlockStates>,
    /// Biome id by habitat biome ordinal.
    biome_ids: Vec<BiomeId>,
    min_y: i32,
    height: i32,
}

impl std::fmt::Debug for PolandTerrain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PolandTerrain").field("min_y", &self.min_y).field("height", &self.height).finish_non_exhaustive()
    }
}

impl PolandTerrain {
    /// `level` is the level's build range (minimum Y, height): the dimension type's, which the game's chunk storage
    /// uses too. The plan's frame is clamped to it.
    pub fn new(
        world: Arc<PolandWorld>,
        blocks: Arc<BlockStates>,
        data: &GeneratorData,
        ids: BiomeIds,
        level: (i32, i32),
    ) -> Result<Self, String> {
        let mut biome_ids = Vec::with_capacity(HabitatBiome::ALL.len());
        for &b in HabitatBiome::ALL {
            let name = biomes::biome_id(b, ids);
            biome_ids.push(data.biome_id(&name).ok_or_else(|| format!("Polish Forests: unknown biome {name}"))?);
        }
        Ok(PolandTerrain { world, blocks, biome_ids, min_y: level.0, height: level.1 })
    }

    pub fn world(&self) -> &Arc<PolandWorld> {
        &self.world
    }

    pub fn blocks(&self) -> &Arc<BlockStates> {
        &self.blocks
    }

    pub fn level(&self) -> (i32, i32) {
        (self.min_y, self.height)
    }

    /// Inclusive top block Y.
    pub fn max_y(&self) -> i32 {
        self.min_y + self.height - 1
    }

    pub fn sea_level(&self) -> i32 {
        self.world.vertical().sea_level_y()
    }

    /// The biome id of a habitat biome.
    pub fn biome_id(&self, b: HabitatBiome) -> BiomeId {
        self.biome_ids[b.ordinal()]
    }

    /// The chunk plan of a chunk.
    pub fn plan(&self, pos: ChunkPos) -> ChunkPlan {
        self.world.chunk(pos.x, pos.z, self.min_y, self.max_y())
    }

    /// Writes the plan into an empty chunk, with the blocks the caves change (`carving`, step J1) over it, primes its
    /// heightmaps and marks it TERRAIN.
    pub fn fill(
        &self,
        plan: &ChunkPlan,
        carving: Option<&CaveCarving>,
        sulfur: Option<&SulfurChunk<'_>>,
        chunk: &mut TerrainChunk<'_, GenBlockStates>,
    ) -> Result<(), TerrainError> {
        let bounds = plan.surface.rock_bounds();
        let max_y = self.max_y();
        for i in 0..256usize {
            let x = plan.min_x() + (i >> 4) as i32;
            let z = plan.min_z() + (i & 15) as i32;
            for run in column_runs(&plan.surface, &bounds, i, self.min_y, max_y) {
                chunk.fill_solid_run(x, run.top, z, run.len, self.blocks.material(run.material))?;
                // The rock bands of the sulfur caves over the plan's rock, before the caves (Java `fill()`).
                if let Some(sulfur) = sulfur {
                    for y in run.bottom()..=run.top {
                        if sulfur.section(((y - self.min_y) >> 4) as usize)
                            && let Some(band) = sulfur.material(x, y, z, run.material)
                        {
                            chunk.set_block_raw(x, y, z, self.blocks.material(band))?;
                        }
                    }
                }
            }
        }
        if let Some(carving) = carving {
            for (i, y, m) in carving.changes() {
                let (x, z) = (plan.min_x() + (i >> 4) as i32, plan.min_z() + (i & 15) as i32);
                chunk.set_block_raw(x, y, z, self.blocks.material(m))?;
            }
            for &[x, y, z] in carving.marks() {
                chunk.mark_postprocessing(x, y, z);
            }
        }
        chunk.prime_heightmaps(&HEIGHTMAPS)?;
        chunk.set_generation_stage(PreLightChunkStage::Terrain);
        Ok(())
    }

    /// The top block Y of a column's ground and of the water standing above it (`None` on dry ground), from the model
    /// sample alone (Java `topY` and `waterTopY`, as `PolandChunkGenerator.getBaseHeight` reads them).
    pub fn column_tops(&self, x: i32, z: i32) -> (i32, Option<i32>) {
        let max_y = self.max_y();
        let b = self.world.surface_builder();
        let s = self.world.sample(x, z);
        let top = b.top_y(&s, self.min_y, max_y);
        let water = b.water_top_y(&s, max_y);
        (top, (water > top).then_some(water))
    }

    /// A far-terrain column from the model sample alone (no bank shelf, micro-relief or neighbours): the top of the
    /// ground with the top block of its dry soil, and the water above it.
    pub fn surface_sample(&self, x: i32, z: i32, spans: Option<&mut Vec<(i32, i32, BlockStateId)>>) -> SurfaceSample {
        let max_y = self.max_y();
        let b = self.world.surface_builder();
        let s = self.world.sample(x, z);
        let code = self.world.code(&s, x, z);
        let top = b.top_y(&s, self.min_y, max_y);
        let water = b.water_top_y(&s, max_y);
        let wet = water > top;
        let top_material = if wet { Material::GRAVEL } else { b.soil_top(code, x, z) };
        let state = self.blocks.material(top_material);
        if let Some(spans) = spans {
            // From the top down, as the vanilla sampler gives them (the client turns them over): the water, the top
            // block, the rock.
            let rock = Material::tatra_rock(s.terrain.rock).unwrap_or(Material::STONE);
            if wet {
                spans.push((top + 1, water + 1, self.blocks.water()));
            }
            spans.push((top, top + 1, state));
            if top > self.min_y {
                spans.push((self.min_y, top, self.blocks.material(rock)));
            }
        }
        SurfaceSample {
            height: top + 1,
            state,
            water: wet.then(|| (water + 1, self.blocks.water())),
            biome: self.biome_id(Habitat::biome(code)),
        }
    }

    /// `side × side` far columns `width` blocks apart from (x, z), rows of z outermost (as Horizon's sampler).
    pub fn lod_grid(&self, x: i32, z: i32, width: i32, side: usize) -> Vec<LodColumn> {
        let mut out = Vec::with_capacity(side * side);
        for dz in 0..side {
            for dx in 0..side {
                let (wx, wz) = (x + dx as i32 * width, z + dz as i32 * width);
                let mut spans = Vec::new();
                let sample = self.surface_sample(wx, wz, Some(&mut spans));
                out.push((Some(sample), spans));
            }
        }
        out
    }

    /// Noise biomes at quart positions (unloaded chunks): the column's habitat biome.
    pub fn noise_biome_names(&self, data: &GeneratorData, quarts: &[[i32; 3]]) -> Vec<Option<String>> {
        quarts
            .iter()
            .map(|q| Some(data.biome_name(self.biome_id(self.world.quart_biome(q[0], q[2]))).to_owned()))
            .collect()
    }
}
