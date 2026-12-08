//! `ForestSiteType`: forest site type (STL, Polish State Forests nomenclature). `NONE` on non-forest sites in the
//! NATURAL mode; in the PRESENT_DAY mode an unforested site keeps its potential STL. At most 32 entries.

use super::fertility::Fertility;
use super::habitat_biome::HabitatBiome;
use super::moisture::Moisture;

crate::landscape::types::java_enum!(
    /// Forest site type.
    ForestSiteType {
        NONE,
        // Dry coniferous forest.
        DRY_CONIFEROUS,
        FRESH_CONIFEROUS,
        MOIST_CONIFEROUS,
        BOGGY_CONIFEROUS,
        FRESH_MIXED_CONIFEROUS,
        MOIST_MIXED_CONIFEROUS,
        BOGGY_MIXED_CONIFEROUS,
        FRESH_MIXED_BROADLEAVED,
        MOIST_MIXED_BROADLEAVED,
        BOGGY_MIXED_BROADLEAVED,
        FRESH_BROADLEAVED,
        MOIST_BROADLEAVED,
        // Alder swamp forest.
        ALDER_SWAMP,
        // Ash-alder swamp forest (ash-alder riparian forest).
        ASH_ALDER_SWAMP,
        // Riparian forest (riverside floodplain forests).
        RIPARIAN,
        UPLAND_MIXED_CONIFEROUS,
        UPLAND_MIXED_BROADLEAVED,
        UPLAND_BROADLEAVED,
        // Mountain broadleaved forest (beech forest).
        MOUNTAIN_BROADLEAVED,
        MOUNTAIN_MIXED_BROADLEAVED,
        MOUNTAIN_MIXED_CONIFEROUS,
        HIGH_MOUNTAIN_CONIFEROUS,
        // Mountain coniferous forest (spruce forest).
        MOUNTAIN_CONIFEROUS,
        // Mountain riparian forest (gray alder forest).
        MOUNTAIN_RIPARIAN,
        MOUNTAIN_ASH_ALDER_SWAMP,
        // Subalpine belt.
        SUBALPINE_SCRUB,
    }
);

impl ForestSiteType {
    /// State Forests (LP) abbreviation, with Polish diacritics.
    pub fn code(self) -> &'static str {
        use ForestSiteType::*;
        match self {
            NONE => "-",
            DRY_CONIFEROUS => "Bs",
            FRESH_CONIFEROUS => "Bśw",
            MOIST_CONIFEROUS => "Bw",
            BOGGY_CONIFEROUS => "Bb",
            FRESH_MIXED_CONIFEROUS => "BMśw",
            MOIST_MIXED_CONIFEROUS => "BMw",
            BOGGY_MIXED_CONIFEROUS => "BMb",
            FRESH_MIXED_BROADLEAVED => "LMśw",
            MOIST_MIXED_BROADLEAVED => "LMw",
            BOGGY_MIXED_BROADLEAVED => "LMb",
            FRESH_BROADLEAVED => "Lśw",
            MOIST_BROADLEAVED => "Lw",
            ALDER_SWAMP => "Ol",
            ASH_ALDER_SWAMP => "OlJ",
            RIPARIAN => "Lł",
            UPLAND_MIXED_CONIFEROUS => "BMwyż",
            UPLAND_MIXED_BROADLEAVED => "LMwyż",
            UPLAND_BROADLEAVED => "Lwyż",
            MOUNTAIN_BROADLEAVED => "LG",
            MOUNTAIN_MIXED_BROADLEAVED => "LMG",
            MOUNTAIN_MIXED_CONIFEROUS => "BMG",
            HIGH_MOUNTAIN_CONIFEROUS => "BWG",
            MOUNTAIN_CONIFEROUS => "BG",
            MOUNTAIN_RIPARIAN => "LłG",
            MOUNTAIN_ASH_ALDER_SWAMP => "OlJG",
            SUBALPINE_SCRUB => "subalp",
        }
    }

    /// Zonal STL from fertility and moisture (lowland sites, §3.3).
    pub fn zonal(t: Fertility, w: Moisture) -> ForestSiteType {
        use ForestSiteType::*;
        match t {
            Fertility::OLIGOTROPHIC => match w {
                Moisture::DRY => DRY_CONIFEROUS,
                Moisture::FRESH => FRESH_CONIFEROUS,
                Moisture::MOIST => MOIST_CONIFEROUS,
                Moisture::BOGGY => BOGGY_CONIFEROUS,
            },
            Fertility::OLIGO_MESOTROPHIC => match w {
                Moisture::DRY | Moisture::FRESH => FRESH_MIXED_CONIFEROUS,
                Moisture::MOIST => MOIST_MIXED_CONIFEROUS,
                Moisture::BOGGY => BOGGY_MIXED_CONIFEROUS,
            },
            Fertility::MESOTROPHIC => match w {
                Moisture::DRY | Moisture::FRESH => FRESH_MIXED_BROADLEAVED,
                Moisture::MOIST => MOIST_MIXED_BROADLEAVED,
                Moisture::BOGGY => BOGGY_MIXED_BROADLEAVED,
            },
            Fertility::EUTROPHIC => match w {
                Moisture::DRY | Moisture::FRESH => FRESH_BROADLEAVED,
                Moisture::MOIST => MOIST_BROADLEAVED,
                Moisture::BOGGY => ALDER_SWAMP,
            },
        }
    }

    /// STL of the forest in a forest biome: zonal biomes get [`ForestSiteType::zonal`], the others the type implied by
    /// the biome (varied by fertility and moisture where the biome covers several types).
    pub fn for_biome(b: HabitatBiome, t: Fertility, w: Moisture) -> ForestSiteType {
        use ForestSiteType::*;
        let wet = w == Moisture::MOIST || w == Moisture::BOGGY;
        match b {
            HabitatBiome::DRY_PINE_FOREST => DRY_CONIFEROUS,
            HabitatBiome::FRESH_PINE_FOREST => FRESH_CONIFEROUS,
            HabitatBiome::COASTAL_PINE_FOREST => {
                if w == Moisture::DRY {
                    DRY_CONIFEROUS
                } else {
                    FRESH_CONIFEROUS
                }
            }
            HabitatBiome::MOIST_PINE_FOREST => {
                if t == Fertility::OLIGOTROPHIC {
                    MOIST_CONIFEROUS
                } else {
                    MOIST_MIXED_CONIFEROUS
                }
            }
            HabitatBiome::BOG_WOODLAND => {
                if t == Fertility::OLIGOTROPHIC {
                    BOGGY_CONIFEROUS
                } else {
                    BOGGY_MIXED_CONIFEROUS
                }
            }
            HabitatBiome::MIXED_PINE_FOREST => {
                if wet {
                    MOIST_MIXED_CONIFEROUS
                } else {
                    FRESH_MIXED_CONIFEROUS
                }
            }
            HabitatBiome::MIXED_FOREST => {
                if wet {
                    MOIST_MIXED_BROADLEAVED
                } else {
                    FRESH_MIXED_BROADLEAVED
                }
            }
            HabitatBiome::OAK_HORNBEAM_FOREST => {
                if wet {
                    MOIST_BROADLEAVED
                } else {
                    FRESH_BROADLEAVED
                }
            }
            HabitatBiome::LOWLAND_BEECH_FOREST => {
                if t == Fertility::EUTROPHIC {
                    FRESH_BROADLEAVED
                } else {
                    FRESH_MIXED_BROADLEAVED
                }
            }
            HabitatBiome::ALDER_CARR => {
                if t == Fertility::EUTROPHIC {
                    ALDER_SWAMP
                } else {
                    BOGGY_MIXED_BROADLEAVED
                }
            }
            HabitatBiome::ASH_ALDER_FOREST => ASH_ALDER_SWAMP,
            HabitatBiome::WILLOW_POPLAR_FOREST | HabitatBiome::ELM_ASH_FOREST => RIPARIAN,
            HabitatBiome::UPLAND_FIR_FOREST => match t {
                Fertility::OLIGOTROPHIC | Fertility::OLIGO_MESOTROPHIC => UPLAND_MIXED_CONIFEROUS,
                Fertility::MESOTROPHIC => UPLAND_MIXED_BROADLEAVED,
                Fertility::EUTROPHIC => UPLAND_BROADLEAVED,
            },
            HabitatBiome::MONTANE_BEECH_FOREST => {
                if t == Fertility::EUTROPHIC {
                    MOUNTAIN_BROADLEAVED
                } else {
                    MOUNTAIN_MIXED_BROADLEAVED
                }
            }
            HabitatBiome::MONTANE_SPRUCE_FOREST => {
                if wet {
                    HIGH_MOUNTAIN_CONIFEROUS
                } else if t == Fertility::OLIGOTROPHIC || t == Fertility::OLIGO_MESOTROPHIC {
                    MOUNTAIN_CONIFEROUS
                } else {
                    MOUNTAIN_MIXED_CONIFEROUS
                }
            }
            HabitatBiome::GRAY_ALDER_FOREST => {
                if w == Moisture::BOGGY {
                    MOUNTAIN_ASH_ALDER_SWAMP
                } else {
                    MOUNTAIN_RIPARIAN
                }
            }
            HabitatBiome::DWARF_PINE_SCRUB => SUBALPINE_SCRUB,
            _ => Self::zonal(t, w),
        }
    }
}
