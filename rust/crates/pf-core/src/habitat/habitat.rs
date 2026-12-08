//! `Habitat`: habitat of a column packed into one `i32` (§3.4 of the M2 plan), from the least significant bits:
//! biome 6 b | zone 5 b | site type 5 b | association 5 b | cover 2 b | BEECH/FIR/SPRUCE/HORNBEAM flags 4 b | soil 5 b.
//! The struct serves commands, tests and the preview; generation keeps only the code.

use super::association::Association;
use super::forest_site_type::ForestSiteType;
use super::habitat_biome::HabitatBiome;
use super::land_cover::LandCover;
use super::soil::Soil;
use super::species::Species;
use super::zone::Zone;

const B_BIOME: i32 = 0;
const B_ZONE: i32 = 6;
const B_SITE_TYPE: i32 = 11;
const B_ASSOCIATION: i32 = 16;
const B_COVER: i32 = 21;
const B_FLAGS: i32 = 23;
const B_SOIL: i32 = 27;

// The fields must fit in their bits (enums are only appended to, so this guards the limits).
const _: () = assert!(HabitatBiome::ALL.len() <= 1 << 6);
const _: () = assert!(Zone::ALL.len() <= 1 << 5);
const _: () = assert!(ForestSiteType::ALL.len() <= 1 << 5);
const _: () = assert!(Association::ALL.len() <= 1 << 5);
const _: () = assert!(LandCover::ALL.len() <= 1 << 2);
const _: () = assert!(Soil::ALL.len() <= 1 << 5);

/// Unpacked habitat code. `flags` is the mask of [`Species::flag`] for species within their range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Habitat {
    pub biome: HabitatBiome,
    pub zone: Zone,
    pub site_type: ForestSiteType,
    pub association: Association,
    pub cover: LandCover,
    pub flags: i32,
    pub soil: Soil,
}

/// Java `code >>> shift & mask`.
#[inline]
fn field(code: i32, shift: i32, mask: i32) -> usize {
    (((code as u32) >> shift) as i32 & mask) as usize
}

impl Habitat {
    /// Habitat code.
    pub fn pack(
        biome: HabitatBiome,
        zone: Zone,
        site_type: ForestSiteType,
        association: Association,
        cover: LandCover,
        flags: i32,
        soil: Soil,
    ) -> i32 {
        (biome.ordinal() as i32) << B_BIOME
            | (zone.ordinal() as i32) << B_ZONE
            | (site_type.ordinal() as i32) << B_SITE_TYPE
            | (association.ordinal() as i32) << B_ASSOCIATION
            | (cover.ordinal() as i32) << B_COVER
            | (flags & 15) << B_FLAGS
            | (soil.ordinal() as i32) << B_SOIL
    }

    pub fn code(&self) -> i32 {
        Self::pack(self.biome, self.zone, self.site_type, self.association, self.cover, self.flags, self.soil)
    }

    pub fn of(code: i32) -> Habitat {
        Habitat {
            biome: Self::biome(code),
            zone: Self::zone(code),
            site_type: Self::site_type(code),
            association: Self::association(code),
            cover: Self::cover(code),
            flags: Self::flags(code),
            soil: Self::soil(code),
        }
    }

    pub fn biome(code: i32) -> HabitatBiome {
        HabitatBiome::of(field(code, B_BIOME, 63))
    }

    pub fn zone(code: i32) -> Zone {
        Zone::of(field(code, B_ZONE, 31))
    }

    pub fn site_type(code: i32) -> ForestSiteType {
        ForestSiteType::of(field(code, B_SITE_TYPE, 31))
    }

    pub fn association(code: i32) -> Association {
        Association::of(field(code, B_ASSOCIATION, 31))
    }

    /// Step TT4: the code with another association (the other fields kept).
    pub fn with_association(code: i32, association: Association) -> i32 {
        code & !(31 << B_ASSOCIATION) | (association.ordinal() as i32) << B_ASSOCIATION
    }

    pub fn cover(code: i32) -> LandCover {
        LandCover::of(field(code, B_COVER, 3))
    }

    pub fn flags(code: i32) -> i32 {
        field(code, B_FLAGS, 15) as i32
    }

    pub fn soil(code: i32) -> Soil {
        Soil::of(field(code, B_SOIL, 31))
    }

    /// Whether a flagged species is within its range (beech, fir, spruce and hornbeam only).
    pub fn has(code: i32, g: Species) -> bool {
        (Self::flags(code) & g.flag()) != 0
    }
}
