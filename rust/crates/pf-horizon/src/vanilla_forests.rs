//! The decoration of the world type "Default + Polish Forests" (R8b, docs/rust-horizon/02-adapter.md section 27): the
//! world's [`VanillaForestWorld`] writing through `ExternalFeatureWorld` after Horizon's vanilla decoration of the
//! chunk (`rust/horizon-bundle/polish_forests/vanilla_pipeline.rs`). The terrain, the biomes, the caves, the structures
//! and the vanilla features are Horizon's vanilla pipeline.

use super::blocks::BlockStates;
use super::feature::{FeatureWorld, in_region};
use super::hw::worldgen::anchor::WorldGenerationContext;
use super::hw::worldgen::block_feature::FeatureBlockBindings;
use super::hw::worldgen::external_feature::ExternalFeatureWorld;
use super::hw::worldgen::placement::PlacementQueryError;
use super::hw::worldgen::terrain::{TerrainBlockStates, TerrainChunk};
use super::place::decoration::DecorationStats;
use super::place::vanilla_forests::{self as vf, VanillaForestWorld};
use horizon_core::position::ChunkPos;
use std::sync::Arc;

/// The decoration of one world of that type.
pub struct VanillaDecoration {
    world: Arc<VanillaForestWorld>,
    blocks: Arc<BlockStates>,
}

impl std::fmt::Debug for VanillaDecoration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VanillaDecoration").field("world", &self.world).finish_non_exhaustive()
    }
}

impl VanillaDecoration {
    pub fn new(world: Arc<VanillaForestWorld>, blocks: Arc<BlockStates>) -> Self {
        VanillaDecoration { world, blocks }
    }

    pub fn world(&self) -> &Arc<VanillaForestWorld> {
        &self.world
    }

    pub fn blocks(&self) -> &Arc<BlockStates> {
        &self.blocks
    }

    /// Plans and writes the mod's objects of the chunk holding `origin` (`place::vanilla_forests::decorate`).
    pub fn decorate(
        &self,
        world: &mut dyn ExternalFeatureWorld,
        origin: [i32; 3],
    ) -> Result<DecorationStats, PlacementQueryError> {
        let mut w = FeatureWorld::new(world, &self.blocks)?;
        vf::decorate(&self.world, &mut w, origin[0] >> 4, origin[2] >> 4)?.map_err(PlacementQueryError::Failed)
    }

    /// Decorates the centre of a 3×3 region of terrain chunks (after Horizon's vanilla decoration of it), as
    /// `ChunkDecoration::decorate_region`.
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
