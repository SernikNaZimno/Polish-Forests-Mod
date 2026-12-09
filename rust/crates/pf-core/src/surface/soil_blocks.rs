//! `SoilBlocks`: the top block and the soil layers under it for a soil (docs/03-m2-biomy.md §7.4), packed into an
//! `i32`: top, first layer and its depth, second layer and its depth; and the beds under water.

use super::material::Material;
use crate::habitat::{HabitatBiome, Soil, Zone};
use crate::landscape::types::java_enum;

/// Share of coarse dirt on the initial podzol.
pub const INITIAL_PODZOL_COARSE: f64 = 0.60;
/// Water deeper than this (m) has a mud bottom at sea instead of sand.
pub const SEA_MUD_DEPTH: f64 = 20.0;
/// Below this low-shore share the beach is stony.
pub const STONY_BEACH: f64 = 0.5;

const M: u32 = 7;
const M_MASK: i32 = (1 << M) - 1;

/// A packed profile.
pub fn profile(top: Material, l1: Material, l1_depth: i32, l2: Material, l2_depth: i32) -> i32 {
    top.ordinal() as i32
        | (l1.ordinal() as i32) << M
        | l1_depth << (2 * M)
        | (l2.ordinal() as i32) << (2 * M + 4)
        | l2_depth << (3 * M + 4)
}

pub fn profile1(top: Material, l1: Material, l1_depth: i32) -> i32 {
    profile(top, l1, l1_depth, Material::AIR, 0)
}

pub fn profile0(top: Material) -> i32 {
    profile(top, Material::AIR, 0, Material::AIR, 0)
}

pub fn top(profile: i32) -> Material {
    Material::of((profile & M_MASK) as usize)
}

pub fn layer1(profile: i32) -> Material {
    Material::of(((profile as u32) >> M) as usize & M_MASK as usize)
}

pub fn layer1_depth(profile: i32) -> i32 {
    ((profile as u32) >> (2 * M)) as i32 & 15
}

pub fn layer2(profile: i32) -> Material {
    Material::of(((profile as u32) >> (2 * M + 4)) as usize & M_MASK as usize)
}

pub fn layer2_depth(profile: i32) -> i32 {
    ((profile as u32) >> (3 * M + 4)) as i32 & 15
}

/// Blocks of the soil profile: the top block and both layers.
pub fn depth(profile: i32) -> i32 {
    1 + layer1_depth(profile) + layer2_depth(profile)
}

/// Profile of a dry column (`q1`, `q2`: independent uniform patch quantiles; `turf`: a turf clump of the subnival
/// belt; `low_shore`: the low sea shore share of the column).
pub fn dry(soil: Soil, zone: Zone, biome: HabitatBiome, q1: f64, q2: f64, turf: bool, low_shore: f64) -> i32 {
    use Material::*;
    match soil {
        Soil::INITIAL_PODZOL => profile0(if q1 < INITIAL_PODZOL_COARSE { COARSE_DIRT } else { PODZOL }),
        Soil::PODZOL => profile1(PODZOL, COARSE_DIRT, 1),
        Soil::RUSTY_SOIL => profile1(if q1 < 0.5 { PODZOL } else { GRASS_BLOCK }, DIRT, 1),
        Soil::SANDY_GLEYSOL => profile(if q2 < 0.15 { MUD } else { PODZOL }, SAND, 1, CLAY, 2),
        Soil::BOG_PEAT => profile(MOSS_BLOCK, MUD, 3 + (q2 * 3.999) as i32, SAND, 2),
        Soil::FEN_PEAT => profile(MUD, MUD, 2, MUD, 1),
        Soil::ACID_BROWN_SOIL => profile1(if q1 < 0.6 { GRASS_BLOCK } else { PODZOL }, DIRT, 2),
        Soil::BROWN_SOIL => profile(GRASS_BLOCK, ROOTED_DIRT, 1, DIRT, 2),
        Soil::BEECH_BROWN_SOIL => profile1(
            if q1 < 0.45 {
                PODZOL
            } else if q1 < 0.8 {
                COARSE_DIRT
            } else {
                ROOTED_DIRT
            },
            DIRT,
            2,
        ),
        Soil::MUCK => profile(if q1 < 0.4 { ROOTED_DIRT } else { MUD }, DIRT, 1, MUD, 1),
        Soil::LIGHT_ALLUVIAL_SOIL => {
            if zone == Zone::POINT_BAR {
                profile1(if q2 < 0.25 { MUD } else { SAND }, SAND, 2)
            } else {
                let t = if q2 < 0.10 {
                    MUD
                } else if q1 < 0.7 {
                    GRASS_BLOCK
                } else {
                    COARSE_DIRT
                };
                profile(t, SAND, 1, DIRT, 1)
            }
        }
        Soil::HEAVY_ALLUVIAL_SOIL => profile(GRASS_BLOCK, DIRT, 3, CLAY, 1),
        Soil::GRAVELLY_ALLUVIAL_SOIL => {
            if zone == Zone::GRAVEL_BAR {
                profile1(if q2 < 0.2 { COARSE_DIRT } else { GRAVEL }, GRAVEL, 2)
            } else {
                profile1(if q1 < 0.5 { COARSE_DIRT } else { GRASS_BLOCK }, GRAVEL, 2)
            }
        }
        Soil::MOUNTAIN_BROWN_SOIL => profile1(if q1 < 0.7 { GRASS_BLOCK } else { COARSE_DIRT }, COARSE_DIRT, 1),
        Soil::MOUNTAIN_PODZOL => profile1(if q2 < 0.2 { MOSS_BLOCK } else { PODZOL }, COARSE_DIRT, 1),
        Soil::RANKER => {
            if biome == HabitatBiome::SUBNIVAL_ROCKS {
                subnival(turf, GRANITE_SCREE, COARSE_DIRT)
            } else {
                profile(if q1 < 0.5 { COARSE_DIRT } else { GRASS_BLOCK }, COARSE_DIRT, 1, GRAVEL, 1)
            }
        }
        Soil::DUNE_SAND => {
            if biome == HabitatBiome::GRAY_DUNE && q1 >= 0.6 {
                profile0(COARSE_DIRT)
            } else {
                profile0(SAND)
            }
        }
        Soil::BEACH_SAND => {
            if low_shore < STONY_BEACH {
                profile1(if q2 < 0.3 { SAND } else { GRAVEL }, GRAVEL, 1)
            } else {
                profile0(SAND)
            }
        }
        Soil::TILL => profile1(COARSE_DIRT, DIRT, 1),
        Soil::CHANNEL_BED => profile0(SAND),
        Soil::STREAM_BED => profile0(GRAVEL),
        Soil::LAKE_BED | Soil::DYSTROPHIC_LAKE_BED | Soil::LAGOON_BED => profile0(MUD),
        Soil::SEA_BED => profile0(SAND),
        Soil::RENDZINA => {
            if biome == HabitatBiome::SUBNIVAL_ROCKS {
                subnival(turf, LIMESTONE_SCREE, RENDZINA)
            } else {
                let t = if q1 < 0.55 {
                    GRASS_BLOCK
                } else if q1 < 0.85 {
                    RENDZINA
                } else {
                    COARSE_DIRT
                };
                profile(t, RENDZINA, 1, LIMESTONE_SCREE, 1)
            }
        }
        Soil::GRANITE_SCREE => profile1(GRANITE_SCREE, GRANITE_SCREE, 2),
        Soil::LIMESTONE_SCREE => profile1(LIMESTONE_SCREE, LIMESTONE_SCREE, 2),
        Soil::SNOW => profile(SNOW_BLOCK, SNOW_BLOCK, 1, GRAVEL, 1),
    }
}

/// The top of the subnival belt outside the bare rock: scree, or in a turf clump a grass block on humus over scree.
pub fn subnival(turf: bool, scree: Material, humus: Material) -> i32 {
    if turf { profile(Material::GRASS_BLOCK, humus, 1, scree, 1) } else { profile1(scree, scree, 2) }
}

java_enum!(
    /// Kind of a water bed.
    Bed { CHANNEL, STREAM, LAKE, DYSTROPHIC_LAKE, SEA, LAGOON, PUDDLE }
);

/// Profile of a bed under water (`shore_belt`: the column lies in the belt by the shore; `depth`: water depth, m).
pub fn bed(bed: Bed, shore_belt: bool, q2: f64, depth: f64) -> i32 {
    use Material::*;
    match bed {
        Bed::CHANNEL => {
            if shore_belt {
                profile1(MUD, SAND, 1)
            } else {
                profile1(if q2 < 0.35 { GRAVEL } else { SAND }, SAND, 1)
            }
        }
        Bed::STREAM => profile1(if !shore_belt && q2 < 0.3 { COBBLESTONE } else { GRAVEL }, GRAVEL, 1),
        Bed::LAKE => profile1(if !shore_belt && q2 < 0.3 { CLAY } else { MUD }, MUD, 1),
        Bed::DYSTROPHIC_LAKE | Bed::LAGOON | Bed::PUDDLE => profile1(MUD, MUD, 1),
        Bed::SEA => {
            if depth > SEA_MUD_DEPTH {
                profile1(MUD, MUD, 1)
            } else {
                profile0(SAND)
            }
        }
    }
}
