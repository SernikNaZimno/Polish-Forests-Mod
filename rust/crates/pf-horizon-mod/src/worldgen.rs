//! The "Poland" world on Horizon's world generation API: a chunk generator, a biome source and a density function
//! type for each scale (`place::mod_preset` writes the world presets that name them).
//!
//! Horizon hands a generator one chunk to write and runs vanilla's stages around it. The generator writes the
//! terrain of the surface plan, carves the mod's own caves in it (`place::own_caves`) and writes, over it, the
//! objects of the chunk and of its eight neighbours that fall in it (`place::pull`). Vanilla then places its
//! structures and the vanilla features of our biomes (ores, geodes); both read the level's noise settings, whose
//! router is [`Terrain`], the same ground without the caves.

use crate::blocks::Palette;
use crate::pf_core::habitat::HabitatBiome;
use crate::place::biomes::{self, BiomeIds};
use crate::place::blocks::{self as names, BlockKey as Name};
use crate::place::mod_preset::{self, DENSITY_TYPE, VALUE_DENSITY, VALUE_SURFACE};
use crate::place::settings::Scale;
use crate::worlds;
use mod_api::{
    BiomeSource, ChunkAccess, ChunkGenerator, DensityFunction, DensityFunctionType, Registrar, VanillaStages, serde_json,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const SCALES: [Scale; 2] = [Scale::Realistic, Scale::Gameplay];

/// Registers the generators, the biome sources and the density function type.
pub fn register(registrar: &mut dyn Registrar) {
    for scale in SCALES {
        let id = mod_preset::generator_id(scale);
        registrar.register_chunk_generator(id, Poland { scale });
        registrar.register_biome_source(id, Habitats::new(scale));
    }
    registrar.register_density_function_type(DENSITY_TYPE, TerrainType);
}

/// The chunk generator of a scale.
struct Poland {
    scale: Scale,
}

/// Set once the decoration failed (the embedded forest data did not parse): said once, the terrain still generates.
static DECORATION_FAILED: AtomicBool = AtomicBool::new(false);

impl ChunkGenerator for Poland {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let pos = chunk.pos();
        let (min_y, max_y) = (chunk.min_y(), chunk.min_y() + chunk.height() - 1);
        let pull = worlds::pull(chunk.seed(), self.scale, min_y, max_y);
        let mut palette = Palette::new();
        let (min_x, min_z) = (pos.x << 4, pos.z << 4);
        for (i, column) in pull.terrain(pos.x, pos.z).iter().enumerate() {
            let (x, z) = (min_x + (i as i32 >> 4), min_z + (i as i32 & 15));
            for run in column {
                let Some(state) = palette.material(chunk, run.material) else {
                    continue;
                };
                for y in run.bottom()..=run.top {
                    chunk.set_block([x, y, z], state);
                }
            }
        }
        if let Some(caves) = pull.caves(pos.x, pos.z) {
            let air = palette.state(chunk, &Name::of("minecraft:air"));
            for (i, y, material) in caves.changes() {
                let state = if names::is_air(material) { air } else { palette.material(chunk, material) };
                if let Some(state) = state {
                    chunk.set_block([min_x + (i as i32 >> 4), y, min_z + (i as i32 & 15)], state);
                }
            }
        }
        match pull.chunk_objects(pos.x, pos.z) {
            Ok(objects) => {
                for (at, name) in &objects {
                    if let Some(state) = palette.state(chunk, name) {
                        chunk.set_block(*at, state);
                    }
                }
            }
            Err(e) => {
                if !DECORATION_FAILED.swap(true, Ordering::Relaxed) {
                    eprintln!("Polish Forests: the forest objects cannot be planned, chunks generate bare: {e}");
                }
            }
        }
    }

    fn vanilla_stages(&self) -> VanillaStages {
        // The surface and the caves are the mod's own (no material rule, no carvers: `build_terrain` carves the
        // caves of `place::own_caves`); vanilla places its structures
        // and the vanilla features our biomes list.
        VanillaStages { surface: false, carvers: false, structures: true, features: true }
    }
}

/// The biome source of a scale: the habitat biome of each column (Java `PolandBiomeSource` without the cave biomes).
struct Habitats {
    scale: Scale,
    /// The index of each habitat biome (by ordinal) in [`BiomeSource::possible_biomes`].
    index: Vec<u16>,
}

impl Habitats {
    fn new(scale: Scale) -> Self {
        let possible = biomes::possible(BiomeIds::Own);
        let index = HabitatBiome::ALL
            .iter()
            .map(|&b| possible.iter().position(|id| *id == biomes::own_id(b)).unwrap_or(0) as u16)
            .collect();
        Habitats { scale, index }
    }
}

impl BiomeSource for Habitats {
    fn possible_biomes(&self) -> Vec<String> {
        biomes::possible(BiomeIds::Own)
    }

    fn noise_biome(&self, [x, _, z]: [i32; 3], seed: i64) -> u16 {
        let biome = worlds::with_world(seed, self.scale, |world| world.quart_biome(x, z));
        self.index[biome.ordinal()]
    }
}

/// `{"type": "polishforests:terrain", "scale": "realistic" | "gameplay", "value": "density" | "surface_level"}`.
struct TerrainType;

impl DensityFunctionType for TerrainType {
    fn decode(&self, json: &str) -> Result<Arc<dyn DensityFunction>, String> {
        let object: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let scale = object["scale"].as_str().and_then(Scale::from_id).ok_or("scale must be realistic or gameplay")?;
        let surface = match object["value"].as_str() {
            Some(VALUE_DENSITY) | None => false,
            Some(VALUE_SURFACE) => true,
            Some(other) => return Err(format!("value must be {VALUE_DENSITY} or {VALUE_SURFACE}, not {other}")),
        };
        Ok(Arc::new(Terrain { scale, surface }))
    }
}

/// The ground of the model as a density function: its density ([`mod_preset::density`]) or the Y of its top block.
struct Terrain {
    scale: Scale,
    surface: bool,
}

impl Terrain {
    fn value(&self, top: i32, y: i32) -> f32 {
        if self.surface {
            // Kept inside `range`: the game stops on a value outside the range a function declares.
            let v = self.scale.vertical();
            top.clamp(v.min_y(), v.max_y()) as f32
        } else {
            mod_preset::density(top, y)
        }
    }
}

impl DensityFunction for Terrain {
    fn range(&self) -> [f32; 2] {
        if self.surface {
            let v = self.scale.vertical();
            [v.min_y() as f32, v.max_y() as f32]
        } else {
            [-1.0, 1.0]
        }
    }

    fn varies_with_y(&self) -> bool {
        !self.surface
    }

    fn sample(&self, [x, y, z]: [i32; 3], seed: i64) -> f32 {
        self.value(worlds::top(seed, self.scale, x, z), y)
    }

    fn fill(&self, origin: [i32; 3], step: [i32; 3], count: [usize; 3], seed: i64, out: &mut [f32]) {
        let at = |axis: usize, i: usize| origin[axis].wrapping_add((i as i32).wrapping_mul(step[axis]));
        let mut index = 0;
        for z in 0..count[2] {
            for x in 0..count[0] {
                let top = worlds::top(seed, self.scale, at(0, x), at(2, z));
                for y in 0..count[1] {
                    out[index] = self.value(top, at(1, y));
                    index += 1;
                }
            }
        }
    }
}
