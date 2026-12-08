//! `HabitatMatch`: the condition of a palette rule on the habitat code of a column, as bit masks of enum ordinals.

use crate::habitat::{Association, ForestSiteType, Habitat, HabitatBiome, Soil, Zone};

/// Sets of biomes, zones, forest site types, associations and soils as masks of the ordinals (0: any).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HabitatMatch {
    pub biomes: i64,
    pub zones: i32,
    pub site_types: i32,
    pub associations: i32,
    pub soils: i32,
}

impl HabitatMatch {
    /// Matches every column.
    pub const ANY: HabitatMatch = HabitatMatch { biomes: 0, zones: 0, site_types: 0, associations: 0, soils: 0 };

    pub fn of(
        biomes: &[HabitatBiome],
        zones: &[Zone],
        site_types: &[ForestSiteType],
        associations: &[Association],
        soils: &[Soil],
    ) -> HabitatMatch {
        let mut b = 0i64;
        for x in biomes {
            b |= 1i64 << x.ordinal();
        }
        HabitatMatch {
            biomes: b,
            zones: mask(zones.iter().map(|z| z.ordinal())),
            site_types: mask(site_types.iter().map(|s| s.ordinal())),
            associations: mask(associations.iter().map(|a| a.ordinal())),
            soils: mask(soils.iter().map(|s| s.ordinal())),
        }
    }

    /// Whether the habitat code satisfies every non-empty set.
    pub fn matches(&self, code: i32) -> bool {
        (self.biomes == 0 || ((self.biomes as u64) >> Habitat::biome(code).ordinal()) & 1 != 0)
            && (self.zones == 0 || ((self.zones as u32) >> Habitat::zone(code).ordinal()) & 1 != 0)
            && (self.site_types == 0 || ((self.site_types as u32) >> Habitat::site_type(code).ordinal()) & 1 != 0)
            && (self.associations == 0 || ((self.associations as u32) >> Habitat::association(code).ordinal()) & 1 != 0)
            && (self.soils == 0 || ((self.soils as u32) >> Habitat::soil(code).ordinal()) & 1 != 0)
    }
}

fn mask(ordinals: impl Iterator<Item = usize>) -> i32 {
    let mut m = 0i32;
    for o in ordinals {
        m |= 1i32 << o;
    }
    m
}
