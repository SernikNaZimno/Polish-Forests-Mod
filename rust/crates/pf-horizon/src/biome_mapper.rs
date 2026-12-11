//! The biome mapper (Horizon "World-owned biome mappings"): wraps the vanilla multi-noise source of the overworld and
//! answers every quart with the biome of its column's habitat, as the Java biome source does (the column is
//! classified through its centre), and in worlds with caves a vanilla cave biome below the surface (step J2,
//! [`CaveClimate`]).

use super::hw::worldgen::biome_source::BiomeMapper;
use super::hw::worldgen::density::DensityRegistry;
use super::place::biomes::{self, BiomeIds};
use super::place::cave_biomes::{self as cb, CavePoints};
use super::place::caves::Relief;
use super::place::world::PolandWorld;
use horizon_core::density::graph::DensityCompiler;
use horizon_core::density::{DensitySampler, SampleError, SamplerContext};
use pf_core::habitat::HabitatBiome;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// The vanilla climate functions of the cave biomes (`NoiseRouterData.OVERWORLD_FUNCTIONS` in 26.3), in the order of
/// [`cb::climate`]'s arguments.
pub const CLIMATE_FUNCTIONS: [&str; 5] = [
    "minecraft:overworld/temperature",
    "minecraft:overworld/vegetation",
    "minecraft:overworld/continents",
    "minecraft:overworld/erosion",
    "minecraft:overworld/ridges",
];

/// Slots of the column cache (direct-mapped by quart column).
const CACHE: usize = 4096;

/// What a quart column needs for the cave biomes: the model top, the level and the Y-independent distances.
#[derive(Clone, Copy, Debug)]
struct CaveColumn {
    key: (i32, i32),
    top: i32,
    level: f32,
    costs: [i64; 4],
}

/// `CaveBiomes` of a world: the climate functions compiled with the world seed, the points, the relief and a cache.
pub struct CaveClimate {
    samplers: [Arc<dyn DensitySampler>; 5],
    points: CavePoints,
    relief: Relief,
    cache: Box<[Mutex<Option<CaveColumn>>]>,
}

impl CaveClimate {
    /// `noises` and `densities`: the world's registries; `overworld_preset`: the quantized overworld multi-noise table
    /// (Horizon's `presets["minecraft:overworld"]`).
    pub fn new(
        seed: i64,
        noises: &BTreeMap<String, String>,
        densities: &BTreeMap<String, String>,
        overworld_preset: &str,
    ) -> Result<Self, String> {
        let points = CavePoints::from_preset(overworld_preset)?;
        let mut registry = DensityRegistry::from_json(noises, densities).map_err(|e| format!("cave climate: {e}"))?;
        let json: Vec<String> = CLIMATE_FUNCTIONS.iter().map(|f| serde_json::json!(f).to_string()).collect();
        let refs: Vec<&str> = json.iter().map(String::as_str).collect();
        let ids = registry.decode_functions(&refs).map_err(|e| format!("cave climate: {e}"))?;
        let mut compiler = DensityCompiler::new_seeded(registry.into_graph(), seed, false);
        let mut samplers = Vec::with_capacity(5);
        for (id, name) in ids.into_iter().zip(CLIMATE_FUNCTIONS) {
            samplers.push(compiler.get_sampler(id).map_err(|e| format!("cave climate {name}: {e}"))?);
        }
        let samplers: [Arc<dyn DensitySampler>; 5] = samplers.try_into().map_err(|_| "cave climate".to_string())?;
        Ok(CaveClimate {
            samplers,
            points,
            relief: Relief::new(seed),
            cache: (0..CACHE).map(|_| Mutex::new(None)).collect(),
        })
    }

    fn column(&self, world: &PolandWorld, qx: i32, qz: i32) -> Result<CaveColumn, SampleError> {
        let h = (qx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (qz as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        let slot = &self.cache[(h >> 40) as usize & (CACHE - 1)];
        if let Some(c) = *slot.lock().expect("the cave column cache")
            && c.key == (qx, qz)
        {
            return Ok(c);
        }
        // The climate at the quart's corner, the top and level at its centre (Java `PolandBiomeSource.slot`).
        let (bx, bz) = (qx.wrapping_shl(2), qz.wrapping_shl(2));
        let mut context = SamplerContext::default();
        let mut v = [0f32; 5];
        for (value, sampler) in v.iter_mut().zip(&self.samplers) {
            *value = sampler.sample_value(&mut context, [bx, 0, bz])?;
        }
        let climate = cb::climate(&self.points, v[0], v[1], v[2], v[3], v[4]);
        let (x, z) = (bx + 2, bz + 2);
        let column = CaveColumn {
            key: (qx, qz),
            top: cb::column_top(world, &world.sample(x, z)),
            level: cb::level(world, &self.relief, x, z),
            costs: self.points.costs(&climate),
        };
        *slot.lock().expect("the cave column cache") = Some(column);
        Ok(column)
    }

    /// The cave biome of the quart cell, if any (index into [`cb::KEYS`]).
    pub fn choose(&self, world: &PolandWorld, quart: [i32; 3]) -> Result<Option<usize>, SampleError> {
        let c = self.column(world, quart[0], quart[2])?;
        Ok(self.points.choose_by_costs(&c.costs, c.top, c.level, quart[1].wrapping_shl(2)))
    }
}

pub struct PolandBiomes {
    world: Arc<PolandWorld>,
    /// Biome id by habitat biome ordinal.
    names: Vec<String>,
    /// Every id `names` holds, once, and the cave biomes with caves (declared before the pipeline is built).
    additional: Vec<String>,
    caves: Option<CaveClimate>,
}

impl std::fmt::Debug for PolandBiomes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PolandBiomes")
            .field("additional", &self.additional)
            .field("caves", &self.caves.is_some())
            .finish_non_exhaustive()
    }
}

impl PolandBiomes {
    pub fn new(world: Arc<PolandWorld>, ids: BiomeIds, caves: Option<CaveClimate>) -> Self {
        let names = HabitatBiome::ALL.iter().map(|&b| biomes::biome_id(b, ids)).collect();
        let mut additional = biomes::possible(ids);
        if caves.is_some() {
            additional.extend(cb::KEYS.iter().map(|k| k.to_string()).filter(|k| !additional.contains(k)).collect::<Vec<_>>());
        }
        PolandBiomes { world, names, additional, caves }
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
        if let Some(caves) = &self.caves
            && let Some(k) = caves.choose(&self.world, quart)?
        {
            return Ok(cb::KEYS[k]);
        }
        Ok(self.name(self.world.quart_biome(quart[0], quart[2])))
    }
}
