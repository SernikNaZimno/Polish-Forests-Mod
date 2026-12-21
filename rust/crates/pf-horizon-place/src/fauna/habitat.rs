//! The habitat of a column for the fauna (Java `entity/spawn/FaunaHabitat`, KFA-3): the habitat biome of the mod and
//! the forest edge (an open land column within [`EDGE_REACH`] blocks of a forest of the species). At generation the
//! habitat codes of the chunk give the biome ([`column_weights`]); later the biome of the level at the surface
//! ([`weight`]), which is the same biome. Both world types of the mod have these biomes ([`HabitatModel`]: the plan of
//! a "Poland" world, the kept chunk habitats and the level's biomes of a "Default + Polish Forests" world).

use super::profile::{AnimalProfile, EDGE_REACH};
use super::world::{surface, FaunaWorld};
use super::super::habitats::ChunkHabitats;
use super::super::vanilla_forests::VanillaForestWorld;
use super::super::world::PolandWorld;
use pf_core::habitat::{Habitat, HabitatBiome};
use std::sync::Arc;

/// `FaunaHabitat.weight`: the weight of the column's biome, or, for an open land column of weight 0, the edge weight
/// when a column [`EDGE_REACH`] blocks away in one of the four directions has a biome of weight above 0.
pub fn weight(w: &dyn FaunaWorld, profile: &AnimalProfile, x: i32, z: i32) -> f32 {
    let here = surface(w, x, z);
    let v = profile.weight(here);
    if v > 0.0 || profile.edge_weight <= 0.0 {
        return v;
    }
    match here {
        None => return 0.0,
        Some(b) if b.is_water() => return 0.0,
        _ => {}
    }
    let r = EDGE_REACH;
    for [dx, dz] in [[r, 0], [-r, 0], [0, r], [0, -r]] {
        if profile.weight(surface(w, x + dx, z + dz)) > 0.0 {
            return profile.edge_weight;
        }
    }
    0.0
}

/// The habitat biome of a column of a chunk's habitats (`ChunkHabitats.biome`, local x and z 0-15).
pub fn chunk_biome(h: &ChunkHabitats, x: i32, z: i32) -> HabitatBiome {
    Habitat::biome(h.codes[ChunkHabitats::index(x, z)])
}

/// `FaunaHabitat.columnWeights`: the weights of the 256 columns of a chunk from its habitat codes (index
/// `x * 16 + z`): the biome weight, or the edge weight for an open land column (no water biome, no water over it)
/// within [`EDGE_REACH`] blocks (Euclidean, inside the chunk: the neighbours' codes are not at hand at the last
/// generation stage) of a column of weight above 0; 0 on the columns the mod does not decorate
/// ([`ChunkHabitats::blocked`]: a "Default + Polish Forests" world's foreign, soil-less or steep columns; a "Poland"
/// world has none).
pub fn column_weights(h: &ChunkHabitats, profile: &AnimalProfile) -> [f32; 256] {
    let mut w = [0f32; 256];
    let mut forest = [false; 256];
    for i in 0..256 {
        if h.blocked(i) {
            continue;
        }
        w[i] = profile.weight(Some(chunk_biome(h, (i >> 4) as i32, (i & 15) as i32)));
        forest[i] = w[i] > 0.0;
    }
    if profile.edge_weight <= 0.0 {
        return w;
    }
    let r = EDGE_REACH;
    for x in 0..16 {
        for z in 0..16 {
            let i = ChunkHabitats::index(x, z);
            let b = chunk_biome(h, x, z);
            if forest[i] || h.blocked(i) || b.is_water() || h.has_water(i) {
                continue;
            }
            'search: for dx in -r..=r {
                for dz in -r..=r {
                    let (nx, nz) = (x + dx, z + dz);
                    if (0..16).contains(&nx)
                        && (0..16).contains(&nz)
                        && dx * dx + dz * dz <= r * r
                        && forest[ChunkHabitats::index(nx, nz)]
                    {
                        w[i] = profile.edge_weight;
                        break 'search;
                    }
                }
            }
        }
    }
    w
}

/// The habitat biome of a column of a "Poland" world from its plan (the code of the habitat classifier), what the
/// biome source writes at the surface: a [`FaunaWorld::biome`] for the game side and the tests.
pub fn plan_biome(world: &PolandWorld, x: i32, z: i32) -> HabitatBiome {
    let s = world.sample(x, z);
    Habitat::biome(world.code(&s, x, z))
}

/// The habitat model of the world the fauna lives in (Java: `FaunaHabitat` reads the level's biomes and the chunk
/// habitats of either world type).
pub trait HabitatModel {
    /// The world's seed.
    fn seed(&self) -> i64;
    /// The habitat biome the world's biome source writes at the surface of column (x, z) when the model knows it
    /// without the level (a "Poland" world: the classifier's code of the plan); `None` reads the level's biome.
    fn column_biome(&self, x: i32, z: i32) -> Option<HabitatBiome>;
    /// The habitats of a chunk generated in this session, for the spawn at generation; `None` when not at hand.
    fn chunk_habitats(&self, chunk_x: i32, chunk_z: i32, min_y: i32, max_y: i32) -> Option<Arc<ChunkHabitats>>;
}

impl HabitatModel for PolandWorld {
    fn seed(&self) -> i64 {
        PolandWorld::seed(self)
    }
    fn column_biome(&self, x: i32, z: i32) -> Option<HabitatBiome> {
        Some(plan_biome(self, x, z))
    }
    fn chunk_habitats(&self, chunk_x: i32, chunk_z: i32, min_y: i32, max_y: i32) -> Option<Arc<ChunkHabitats>> {
        Some(self.habitats(chunk_x, chunk_z, min_y, max_y))
    }
}

/// "Default + Polish Forests": the biomes are the level's (the biome source wrote the habitat biomes), the chunk
/// habitats those the world kept at the chunk's terrain stage.
impl HabitatModel for VanillaForestWorld {
    fn seed(&self) -> i64 {
        VanillaForestWorld::seed(self)
    }
    fn column_biome(&self, _x: i32, _z: i32) -> Option<HabitatBiome> {
        None
    }
    fn chunk_habitats(&self, chunk_x: i32, chunk_z: i32, _min_y: i32, _max_y: i32) -> Option<Arc<ChunkHabitats>> {
        self.chunk(chunk_x, chunk_z).map(|c| c.habitats.clone())
    }
}
