//! The tints by biome and season (Java `client.ClientSeasonPhase`, `client.ClientGroundPlants`): what a game-side color
//! hook returns for the grass, the water, the leaves of the mod's species and their bare twigs, and the seasonal herbs.
//!
//! The mod's biomes fix their grass, foliage and water colors (`HabitatBiome`, no grass color modifier); the season
//! changes none of them. The season colors only the blocks of the mod: the species leaves follow their curve
//! ([`super::foliage`]) over the <b>raw</b> foliage color of the biome blend (the resolver `RAW_FOLIAGE`, which Serene
//! Seasons does not season), the bilberry, the bracken and, in the Polska world, the leaves model of the vanilla lily of
//! the valley follow theirs ([`super::ground`]) over the raw grass color (`RAW_GRASS`). With the foliage colors of Serene
//! Seasons switched off the curves keep the summer ([`super::calendar::curve_step`]). The biome blend itself (the
//! client's average over the neighbouring biomes) is the game's: the functions here take the blended raw color.
//!
//! Every tint is ARGB with full alpha, as `BlockTintSource.color`/`colorInWorld` return it.

use super::foliage;
use super::ground::{self, GroundPlant, Kind};
use pf_core::habitat::{HabitatBiome, Species};

const OPAQUE: u32 = 0xFF00_0000;

/// The constant tint of vanilla birch leaves (`ClientSeasonPhase.VANILLA_BIRCH`, `BlockColors.createDefault`), ARGB.
pub const VANILLA_BIRCH: u32 = -8_345_771_i32 as u32;
/// The default grass color of vanilla (`GrassColor.getDefaultColor()`, item colors and the tint without a level).
pub const DEFAULT_GRASS: u32 = 0x91BD59;

/// The fixed colors of a biome of the mod (`HabitatBiome`: `effects` of its biome JSON), RGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BiomeColors {
    pub grass: u32,
    pub foliage: u32,
    pub dry_foliage: u32,
    pub water: u32,
}

/// The colors of a biome of the mod.
pub fn biome_colors(biome: HabitatBiome) -> BiomeColors {
    BiomeColors {
        grass: biome.grass_color() as u32 & 0xFFFFFF,
        foliage: biome.foliage_color() as u32 & 0xFFFFFF,
        dry_foliage: biome.dry_foliage_color() as u32 & 0xFFFFFF,
        water: biome.water_color() as u32 & 0xFFFFFF,
    }
}

/// The grass color of a biome of the mod at any date (the season does not change it), RGB.
pub fn grass_color(biome: HabitatBiome) -> u32 {
    biome_colors(biome).grass
}

/// The raw foliage color of a biome of the mod (the base of the species curves), RGB.
pub fn foliage_color(biome: HabitatBiome) -> u32 {
    biome_colors(biome).foliage
}

/// The water color of a biome of the mod at any date, RGB.
pub fn water_color(biome: HabitatBiome) -> u32 {
    biome_colors(biome).water
}

/// `ClientSeasonPhase.SpeciesTint.colorInWorld` (tint index 0 of a species leaf block): the species curve at the curve
/// step, the leaf's `phase` and `marcescent` properties, over the raw biome foliage color at the block (conifers ignore
/// it: Java passes 0). `None` for a species without a curve.
pub fn leaf_tint(species: Species, curve_step: i32, phase: i32, marcescent: bool, raw_foliage: u32) -> Option<u32> {
    let raw = if foliage::conifer(species) { 0 } else { raw_foliage };
    foliage::color(species, curve_step, phase, marcescent, raw).map(|c| OPAQUE | c)
}

/// `ClientSeasonPhase.SpeciesTint.color` (no level: items, the tint of a block state alone): over
/// [`foliage::DEFAULT_FOLIAGE`].
pub fn leaf_item_tint(species: Species, curve_step: i32, phase: i32, marcescent: bool) -> Option<u32> {
    foliage::color(species, curve_step, phase, marcescent, foliage::DEFAULT_FOLIAGE).map(|c| OPAQUE | c)
}

/// `ClientSeasonPhase.TwigTint` (tint index 1 of the leaf blocks of the mod and, with the species of
/// [`super::leaves::VanillaLeaves::twig_species`], of vanilla oak, dark oak, jungle and birch leaves): the twig color
/// over the raw biome foliage color (`None` without a level: pass [`foliage::DEFAULT_FOLIAGE`]), the same all year.
pub fn twig_tint(species: Species, raw_foliage: Option<u32>) -> Option<u32> {
    foliage::twigs(species, raw_foliage.unwrap_or(foliage::DEFAULT_FOLIAGE)).map(|c| OPAQUE | c)
}

/// `ClientGroundPlants.SeasonalGrass` and `LilyTint`: the seasonal tint of a ground plant block of the mod at the curve
/// step, over the raw grass color at the block (`None` without a level: the default grass color at column (0, 0)); the
/// bracken takes both halves from its lower block (pass the lower block's x and z, which are the same column). `None`
/// for the plants without a seasonal tint (the flower beds tint their stems with the plain grass color at index 1, the
/// other plants keep the colors of their textures).
pub fn ground_tint(plant: GroundPlant, curve_step: i32, x: i32, z: i32, raw_grass: Option<u32>) -> Option<u32> {
    let (raw, x, z) = match raw_grass {
        Some(raw) => (raw, x, z),
        None => (DEFAULT_GRASS, 0, 0),
    };
    match plant.kind() {
        Kind::BERRY_SHRUB => Some(OPAQUE | ground::bilberry_color(curve_step, x, z, raw)),
        Kind::TALL => Some(OPAQUE | ground::bracken_color(curve_step, x, z, raw)),
        _ => None,
    }
}

/// `ClientGroundPlants.LilyTint`: the tint of the leaves model of the vanilla lily of the valley (tint index 0; the
/// vanilla flowering model has none).
pub fn lily_tint(curve_step: i32, x: i32, z: i32, raw_grass: Option<u32>) -> u32 {
    match raw_grass {
        Some(raw) => OPAQUE | ground::lily_color(curve_step, x, z, raw),
        None => OPAQUE | ground::lily_color(curve_step, 0, 0, DEFAULT_GRASS),
    }
}

/// Horizon only (R6b-2): the foliage color of a biome of the mod at a curve step. Horizon tints leaves by the biome's
/// foliage color alone (no tint per block, so no species curve per leaf block): a broadleaf biome takes the oak's
/// curve over its raw color, a mixed one half of it, a conifer one keeps its raw color (Java's conifers ignore the
/// season). Through `native_biome_colors`, refreshed when the curve step changes.
pub fn biome_foliage(biome: HabitatBiome, curve_step: i32) -> u32 {
    use super::ambience::{kind, ForestKind};
    let raw = foliage_color(biome) & 0x00FF_FFFF;
    let Some(oak) = leaf_tint(Species::OAK, curve_step, 0, false, raw).map(|c| c & 0x00FF_FFFF) else {
        return raw;
    };
    match kind(Some(biome)) {
        Some(ForestKind::CONIFER) => raw,
        Some(ForestKind::MIXED) => blend(raw, oak),
        _ => oak,
    }
}

/// [`biome_foliage`] of a biome by its id (`polishforests:pine_forest`); `None` for a biome not the mod's.
pub fn biome_foliage_of(biome: &str, curve_step: i32) -> Option<u32> {
    let b = HabitatBiome::by_id(biome.strip_prefix("polishforests:")?)?;
    Some(biome_foliage(b, curve_step))
}

/// The mean of two RGB colors, channel by channel.
fn blend(a: u32, b: u32) -> u32 {
    let ch = |s: u32| (((a >> s) & 0xFF) + ((b >> s) & 0xFF)) / 2 << s;
    ch(16) | ch(8) | ch(0)
}

#[cfg(test)]
mod horizon_tests {
    use super::*;

    #[test]
    fn biome_foliage_follows_the_oak_through_the_year() {
        let broadleaf = HabitatBiome::ALL.iter().copied().find(|&b| super::super::ambience::kind(Some(b)) == Some(super::super::ambience::ForestKind::BROADLEAF)).unwrap();
        let summer = biome_foliage(broadleaf, 15);
        let autumn = biome_foliage(broadleaf, 27);
        assert!(summer <= 0xFF_FFFF && autumn <= 0xFF_FFFF);
        assert_ne!(summer, autumn);
        assert_eq!(blend(0x000000, 0xFEFEFE), 0x7F7F7F);
    }
}
