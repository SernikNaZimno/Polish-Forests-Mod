//! The chunk decoration as a Horizon external feature ("Seed-derived native world features"): one object per world,
//! bound by the world's decoder to the feature type [`CHUNK_DECORATION`]; it plans the objects of the chunk at its
//! origin and writes them through `ExternalFeatureWorld` (generation-chunk writes with heightmap updates, no
//! neighbour notifications). The pipeline also calls it directly after the structures (`pipeline.rs`).

use super::blocks::BlockStates;
use super::hw::worldgen::DecodeError;
use super::hw::worldgen::anchor::WorldGenerationContext;
use super::hw::worldgen::feature_region::{TerrainFeatureAccess, TerrainRegion};
use super::hw::worldgen::terrain::{TerrainBlockStates, TerrainChunk};
use horizon_core::biome::{BiomeZoom, obfuscate_seed};
use horizon_core::position::{BlockPos, ChunkPos};
use super::hw::heightmap::HeightmapType;
use super::hw::worldgen::block_feature::FeatureBlockBindings;
use super::hw::worldgen::external_feature::{ExternalFeature, ExternalFeatureDecoder, ExternalFeatureWorld};
use super::hw::worldgen::placement::PlacementQueryError;
use super::place::blocks::BlockKey;
use super::place::decoration::{ChunkObjects, DecorationStats, ObjectWorld, Probe};
use super::place::world::PolandWorld;
use std::sync::Arc;

/// The feature type our decoder claims (a configured feature `{"type": "polishforests:chunk_decoration"}`).
pub const CHUNK_DECORATION: &str = "polishforests:chunk_decoration";

/// The decoration of a "Poland" world.
pub struct ChunkDecoration {
    world: Arc<PolandWorld>,
    blocks: Arc<BlockStates>,
}

impl std::fmt::Debug for ChunkDecoration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChunkDecoration").field("seed", &self.world.seed()).finish_non_exhaustive()
    }
}

impl ChunkDecoration {
    pub fn new(world: Arc<PolandWorld>, blocks: Arc<BlockStates>) -> Self {
        ChunkDecoration { world, blocks }
    }

    /// Plans and writes the objects of the chunk holding `origin`.
    pub fn decorate(
        &self,
        world: &mut dyn ExternalFeatureWorld,
        origin: [i32; 3],
    ) -> Result<DecorationStats, PlacementQueryError> {
        let mut w = FeatureWorld::new(world, &self.blocks)?;
        ChunkObjects::decorate(&self.world, &mut w, origin[0] >> 4, origin[2] >> 4)?.map_err(PlacementQueryError::Failed)
    }
}

impl ChunkDecoration {
    /// Decorates the centre of a 3×3 region of terrain chunks (the pipeline's own pass, after the vanilla structure
    /// pieces): the chunks become a `TerrainRegion` bound to the world's block tags and seed, and come back in X-then-Z
    /// order. When the region cannot be built the chunks are lost and the error fails the chunk, as in Horizon's own
    /// decoration.
    pub fn decorate_region<'r, B: TerrainBlockStates>(
        &self,
        chunks: Vec<TerrainChunk<'r, B>>,
        bindings: &FeatureBlockBindings<'r>,
        generation: WorldGenerationContext,
        seed: i64,
        center: ChunkPos,
    ) -> (Vec<TerrainChunk<'r, B>>, Result<DecorationStats, String>) {
        in_region(chunks, bindings, generation, seed, center, |w, origin| self.decorate(w, origin))
    }
}

/// Runs `decorate` over a 3×3 region of terrain chunks bound to the world's block tags and seed, with the origin of the
/// centre chunk; the chunks come back in X-then-Z order (lost, with the error, when the region cannot be built).
pub fn in_region<'r, B: TerrainBlockStates>(
    chunks: Vec<TerrainChunk<'r, B>>,
    bindings: &FeatureBlockBindings<'r>,
    generation: WorldGenerationContext,
    seed: i64,
    center: ChunkPos,
    decorate: impl FnOnce(&mut dyn ExternalFeatureWorld, [i32; 3]) -> Result<DecorationStats, PlacementQueryError>,
) -> (Vec<TerrainChunk<'r, B>>, Result<DecorationStats, String>) {
    let region = TerrainRegion::new(chunks, generation)
        .and_then(|r| r.with_block_bindings(bindings))
        .map(|r| r.with_world_seed(seed));
    let mut region = match region {
        Ok(region) => region,
        Err(e) => return (Vec::new(), Err(e.to_string())),
    };
    let origin = [center.x.wrapping_mul(16), generation.min_y, center.z.wrapping_mul(16)];
    // The region alone answers the placement queries but refuses every write (`PlacementContext`'s default); the
    // writes go through `TerrainFeatureAccess`, as Horizon's own decoration: a generation-chunk write with its
    // heightmaps, no neighbour updates.
    let result = {
        let mut access = TerrainFeatureAccess::new(&mut region, |r: &mut TerrainRegion<'r, B>, pos, state, _flags| {
            r.set_block_worldgen(pos, state).map(|_| true)
        });
        decorate(&mut access, origin).map_err(|e| format!("{e:?}"))
    };
    (region.into_chunks(), result)
}

impl ExternalFeature for ChunkDecoration {
    fn place(&self, world: &mut dyn ExternalFeatureWorld, origin: [i32; 3]) -> Result<bool, PlacementQueryError> {
        let stats = self.decorate(world, origin)?;
        Ok(stats.wood + stats.leaves > 0)
    }
}

/// `ExternalFeatureWorld` as the writers' world.
pub struct FeatureWorld<'a> {
    world: &'a mut dyn ExternalFeatureWorld,
    blocks: &'a BlockStates,
    seed: i64,
    min_y: i32,
    max_y: i32,
    zoom: BiomeZoom,
}

impl<'a> FeatureWorld<'a> {
    pub fn new(world: &'a mut dyn ExternalFeatureWorld, blocks: &'a BlockStates) -> Result<Self, PlacementQueryError> {
        let seed = world.world_seed()?;
        let min_y = world.min_y()?;
        let max_y = world.max_y()?;
        Ok(FeatureWorld { world, blocks, seed, min_y, max_y, zoom: BiomeZoom::new(obfuscate_seed(seed)) })
    }
}

impl ObjectWorld for FeatureWorld<'_> {
    type Error = PlacementQueryError;

    fn seed(&self) -> i64 {
        self.seed
    }

    fn min_y(&self) -> i32 {
        self.min_y
    }

    fn max_y(&self) -> i32 {
        self.max_y
    }

    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<BlockKey>, PlacementQueryError> {
        let id = self.world.block_state(pos)?;
        self.blocks.key(id).map_err(PlacementQueryError::Failed)
    }

    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, PlacementQueryError> {
        self.world.block_matches_tag(pos, tag)
    }

    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, PlacementQueryError> {
        let id = self.world.block_state(pos)?;
        if self.blocks.is_air(id) {
            return Ok(Probe { air: true, ..Probe::default() });
        }
        Ok(Probe {
            air: false,
            replaceable_by_trees: self.world.block_matches_tag(pos, "minecraft:replaceable_by_trees")?,
            leaves: self.world.block_matches_tag(pos, "minecraft:leaves")?,
        })
    }

    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), PlacementQueryError> {
        let id = self.blocks.resolve(block).map_err(PlacementQueryError::Failed)?;
        self.world.set_chunk_block(pos, id)
    }

    fn biome_quart(&self, pos: [i32; 3]) -> [i32; 3] {
        self.zoom.quart_at_block(BlockPos::new(pos[0], pos[1], pos[2]))
    }

    fn motion_blocking_top(&mut self, x: i32, z: i32) -> Result<i32, PlacementQueryError> {
        self.world.height(HeightmapType::MotionBlocking, x, z)
    }
}

/// The world's decoder: binds [`CHUNK_DECORATION`] to the world's decoration object; every other type is left to the
/// ordinary decoder. Step R5c adds the Java feature types of our biomes here (`polishforests:tree_stand`, ...).
pub struct PolandFeatures {
    decoration: Arc<ChunkDecoration>,
}

impl std::fmt::Debug for PolandFeatures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PolandFeatures").finish_non_exhaustive()
    }
}

impl PolandFeatures {
    pub fn new(decoration: Arc<ChunkDecoration>) -> Self {
        PolandFeatures { decoration }
    }

    pub fn decoration(&self) -> &Arc<ChunkDecoration> {
        &self.decoration
    }
}

impl ExternalFeatureDecoder for PolandFeatures {
    fn decode(
        &self,
        kind: &str,
        _json: &str,
        _blocks: &FeatureBlockBindings<'_>,
    ) -> Option<Result<Arc<dyn ExternalFeature>, DecodeError>> {
        (kind == CHUNK_DECORATION).then(|| Ok(self.decoration.clone() as Arc<dyn ExternalFeature>))
    }
}
