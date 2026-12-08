//! `Soil`: soil of a column (docs/03-m2-biomy.md §7.4), picked from the zone, or from the biome when the zone has no
//! soil of its own. At most 32 entries.

use super::habitat_biome::HabitatBiome;
use super::zone::Zone;

crate::landscape::types::java_enum!(
    /// Soil type of a column.
    Soil {
        INITIAL_PODZOL,
        PODZOL,
        RUSTY_SOIL,
        SANDY_GLEYSOL,
        BOG_PEAT,
        FEN_PEAT,
        ACID_BROWN_SOIL,
        BROWN_SOIL,
        BEECH_BROWN_SOIL,
        MUCK,
        LIGHT_ALLUVIAL_SOIL,
        HEAVY_ALLUVIAL_SOIL,
        GRAVELLY_ALLUVIAL_SOIL,
        MOUNTAIN_BROWN_SOIL,
        MOUNTAIN_PODZOL,
        RANKER,
        DUNE_SAND,
        BEACH_SAND,
        // Bare till of a cliff face.
        TILL,
        CHANNEL_BED,
        STREAM_BED,
        LAKE_BED,
        DYSTROPHIC_LAKE_BED,
        SEA_BED,
        LAGOON_BED,
        // Step TT2: rendzina, the thin humus soil on the Tatra limestone and dolomite.
        RENDZINA,
        // Step TT2: granite (and gneiss) scree without soil.
        GRANITE_SCREE,
        // Step TT2: limestone (and dolomite) scree without soil.
        LIMESTONE_SCREE,
        // Step TT2: a perennial snow patch.
        SNOW,
    }
);

impl Soil {
    /// Soil for a biome and zone.
    pub fn for_biome(b: HabitatBiome, s: Zone) -> Soil {
        match s {
            Zone::POINT_BAR | Zone::WILLOW_SCRUB => {
                if b.is_water() {
                    Self::default_for_biome(b)
                } else {
                    Soil::LIGHT_ALLUVIAL_SOIL
                }
            }
            Zone::GRAVEL_BAR => Soil::GRAVELLY_ALLUVIAL_SOIL,
            Zone::WILLOW_CARR | Zone::SHORE_REEDBED => Soil::FEN_PEAT,
            Zone::FLOATING_MAT => {
                if b.is_water() {
                    Soil::DYSTROPHIC_LAKE_BED
                } else {
                    Soil::BOG_PEAT
                }
            }
            Zone::SPRING_AREA => Soil::MUCK,
            Zone::CLIFF_FACE => Soil::TILL,
            Zone::STRANDLINE => Soil::BEACH_SAND,
            Zone::EMBRYO_DUNE => Soil::DUNE_SAND,
            // Step TT2: Tatra scree (limestone scree on limestone, see onLimestone) and snow patches.
            Zone::SCREE => Soil::GRANITE_SCREE,
            Zone::SNOW_PATCH => Soil::SNOW,
            _ => Self::default_for_biome(b),
        }
    }

    /// Step TT2: the soil on the Tatra limestone and dolomite: rendzina instead of the mountain soils of the silicate
    /// rocks, limestone scree instead of granite scree.
    pub fn on_limestone(self) -> Soil {
        match self {
            Soil::RANKER | Soil::MOUNTAIN_PODZOL | Soil::MOUNTAIN_BROWN_SOIL | Soil::ACID_BROWN_SOIL => Soil::RENDZINA,
            Soil::GRANITE_SCREE => Soil::LIMESTONE_SCREE,
            _ => self,
        }
    }

    fn default_for_biome(b: HabitatBiome) -> Soil {
        use HabitatBiome::*;
        match b {
            DRY_PINE_FOREST | HEATH => Soil::INITIAL_PODZOL,
            FRESH_PINE_FOREST | COASTAL_PINE_FOREST => Soil::PODZOL,
            MIXED_PINE_FOREST => Soil::RUSTY_SOIL,
            MOIST_PINE_FOREST => Soil::SANDY_GLEYSOL,
            RAISED_BOG | BOG_WOODLAND => Soil::BOG_PEAT,
            ALDER_CARR | FEN | REEDBED => Soil::FEN_PEAT,
            MIXED_FOREST | UPLAND_FIR_FOREST => Soil::ACID_BROWN_SOIL,
            OAK_HORNBEAM_FOREST | HAY_MEADOW | ARABLE_LAND => Soil::BROWN_SOIL,
            LOWLAND_BEECH_FOREST => Soil::BEECH_BROWN_SOIL,
            ASH_ALDER_FOREST => Soil::MUCK,
            WILLOW_POPLAR_FOREST | WILLOW_SCRUB => Soil::LIGHT_ALLUVIAL_SOIL,
            ELM_ASH_FOREST | WET_MEADOW => Soil::HEAVY_ALLUVIAL_SOIL,
            GRAY_ALDER_FOREST => Soil::GRAVELLY_ALLUVIAL_SOIL,
            MONTANE_BEECH_FOREST => Soil::MOUNTAIN_BROWN_SOIL,
            MONTANE_SPRUCE_FOREST => Soil::MOUNTAIN_PODZOL,
            DWARF_PINE_SCRUB | ALPINE_GRASSLAND | SUBNIVAL_ROCKS => Soil::RANKER,
            WHITE_DUNE | GRAY_DUNE => Soil::DUNE_SAND,
            BEACH => Soil::BEACH_SAND,
            RIVER => Soil::CHANNEL_BED,
            STREAM => Soil::STREAM_BED,
            LAKE | MOUNTAIN_TARN => Soil::LAKE_BED,
            DYSTROPHIC_LAKE => Soil::DYSTROPHIC_LAKE_BED,
            SEA => Soil::SEA_BED,
            LAGOON => Soil::LAGOON_BED,
        }
    }
}
