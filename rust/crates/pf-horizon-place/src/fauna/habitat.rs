//! The habitat of a column for the fauna (Java `entity/spawn/FaunaHabitat`, KFA-3): the habitat biome of the mod and
//! the forest edge (an open land column within [`EDGE_REACH`] blocks of a forest of the species). At generation the
//! habitat codes of the chunk give the biome ([`column_weights`]); later the biome of the level at the surface
//! ([`weight`]), which is the same biome.

use super::profile::{AnimalProfile, EDGE_REACH};
use super::world::{surface, FaunaWorld};
use super::super::habitats::ChunkHabitats;
use super::super::world::PolandWorld;
use pf_core::habitat::{Habitat, HabitatBiome};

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
/// generation stage) of a column of weight above 0. A "Poland" world has no blocked columns.
pub fn column_weights(h: &ChunkHabitats, profile: &AnimalProfile) -> [f32; 256] {
    let mut w = [0f32; 256];
    let mut forest = [false; 256];
    for i in 0..256 {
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
            if forest[i] || b.is_water() || h.has_water(i) {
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
