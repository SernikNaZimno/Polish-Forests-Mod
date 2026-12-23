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

/// Horizon only: the dry foliage color of a biome of the mod with a mark in the lowest bits of its channels: the curve
/// step and which of two turns a world was opened in. The game builds its section meshes again (and asks the block
/// tints again) only when a biome color changed, and the season changes none of the mod's biome colors: so every step
/// shows a color of its own, at most 7 of 255 a channel from the biome's, and so does a world opened after another.
pub fn dry_foliage_marked(dry_foliage: u32, curve_step: i32, turn: bool) -> u32 {
    let mark = curve_step.rem_euclid(64) as u32 | u32::from(turn) << 6;
    (dry_foliage & 0x00FC_F8FC) | ((mark >> 5) & 3) << 16 | ((mark >> 2) & 7) << 8 | (mark & 3)
}

/// The raw foliage color a color resolver gives for a biome by its id: the fixed color of a biome of the mod, else
/// the color the game has for the biome (`given`).
pub fn raw_foliage_of(biome: &str, given: u32) -> u32 {
    match biome.strip_prefix("polishforests:").and_then(HabitatBiome::by_id) {
        Some(b) => foliage_color(b),
        None => given & 0x00FF_FFFF,
    }
}

/// [`raw_foliage_of`] for the grass.
pub fn raw_grass_of(biome: &str, given: u32) -> u32 {
    match biome.strip_prefix("polishforests:").and_then(HabitatBiome::by_id) {
        Some(b) => grass_color(b),
        None => given & 0x00FF_FFFF,
    }
}

#[cfg(test)]
mod horizon_tests {
    use super::*;
    use super::super::calendar::STEPS;

    #[test]
    fn every_step_marks_the_dry_foliage_with_a_color_of_its_own_close_to_the_biomes() {
        let dry = 0xA3_7546;
        // Step 63 is the mark before the first tick of a world.
        let steps = (0..STEPS).chain([63]);
        let marked: std::collections::HashSet<u32> =
            steps.flat_map(|step| [false, true].map(|turn| dry_foliage_marked(dry, step, turn))).collect();
        assert_eq!(marked.len(), 2 * (STEPS as usize + 1));
        for &color in &marked {
            for shift in [0, 8, 16] {
                let (a, b) = ((color >> shift) & 0xFF, (dry >> shift) & 0xFF);
                assert!(a.abs_diff(b) <= 7, "{color:06x}");
            }
            assert_eq!(color >> 24, 0);
        }
    }

    #[test]
    fn the_raw_colors_of_a_biome_of_the_mod_are_its_own() {
        let b = HabitatBiome::ALL[0];
        let id = format!("polishforests:{}", b.id());
        assert_eq!(raw_foliage_of(&id, 0x123456), foliage_color(b));
        assert_eq!(raw_grass_of(&id, 0x123456), grass_color(b));
        assert_eq!(raw_foliage_of("minecraft:forest", 0xFF12_3456), 0x12_3456);
        assert_eq!(raw_grass_of("polishforests:no_such_biome", 0x65_4321), 0x65_4321);
    }
}
