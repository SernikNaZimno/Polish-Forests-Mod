//! `LandCover`: physiognomy of a column (2 bits of the habitat code).

use super::habitat_biome::{Group, HabitatBiome};

crate::landscape::types::java_enum!(
    /// Forest, scrub, open land or water.
    LandCover {
        FOREST,
        // Shrub scrub: willow scrub, dwarf pine.
        SCRUB,
        // Open land: meadows, mires, reedbeds, dunes, beach, arable land, alpine grassland.
        OPEN,
        WATER,
    }
);

impl LandCover {
    /// Land cover of a biome.
    pub fn for_biome(b: HabitatBiome) -> LandCover {
        match b {
            HabitatBiome::WILLOW_SCRUB | HabitatBiome::DWARF_PINE_SCRUB => LandCover::SCRUB,
            _ => match b.group() {
                Group::FOREST => LandCover::FOREST,
                Group::NON_FOREST => LandCover::OPEN,
                Group::WATER => LandCover::WATER,
            },
        }
    }
}
