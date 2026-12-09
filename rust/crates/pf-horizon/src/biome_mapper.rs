//! The biome mapper (Horizon "World-owned biome mappings"): wraps the vanilla multi-noise source of the overworld and
//! answers every quart with the biome of its column's habitat, as the Java biome source does (the column is
//! classified through its centre; the same biome at every height, no cave biomes yet).

use super::hw::worldgen::biome_source::BiomeMapper;
use super::place::biomes::{self, BiomeIds};
use super::place::world::PolandWorld;
use horizon_core::density::SampleError;
use pf_core::habitat::HabitatBiome;
use std::sync::Arc;

pub struct PolandBiomes {
    world: Arc<PolandWorld>,
    /// Biome id by habitat biome ordinal.
    names: Vec<String>,
    /// Every id `names` holds, once (declared before the pipeline is built).
    additional: Vec<String>,
}

impl std::fmt::Debug for PolandBiomes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PolandBiomes").field("additional", &self.additional).finish_non_exhaustive()
    }
}

impl PolandBiomes {
    pub fn new(world: Arc<PolandWorld>, ids: BiomeIds) -> Self {
        let names = HabitatBiome::ALL.iter().map(|&b| biomes::biome_id(b, ids)).collect();
        PolandBiomes { world, names, additional: biomes::possible(ids) }
    }

    /// The id of a habitat biome.
    pub fn name(&self, b: HabitatBiome) -> &str {
        &self.names[b.ordinal()]
    }
}

impl BiomeMapper for PolandBiomes {
    fn additional_biomes(&self) -> &[String] {
        &self.additional
    }

    fn map<'a>(&'a self, _parent: &'a str, quart: [i32; 3]) -> Result<&'a str, SampleError> {
        Ok(self.name(self.world.quart_biome(quart[0], quart[2])))
    }
}
