//! `Material`: the blocks of the surface plan as abstract materials (the Horizon adapter maps them to block states).
//! The order is frozen: profiles pack the ordinals.

use crate::landscape::types::java_enum;
use crate::landscape::Substrate;

java_enum!(
    /// A block of the surface plan.
    Material {
        AIR, WATER, BEDROCK, STONE, DEEPSLATE, ANDESITE, GRASS_BLOCK, DIRT, COARSE_DIRT, PODZOL, ROOTED_DIRT, MUD,
        MOSS_BLOCK, SAND, GRAVEL, CLAY, COBBLESTONE,
        // Diagnostic mode: concrete and wool for zones, terracotta, concrete powder and wool for biomes.
        WHITE_CONCRETE, ORANGE_CONCRETE, MAGENTA_CONCRETE, LIGHT_BLUE_CONCRETE, YELLOW_CONCRETE, LIME_CONCRETE,
        PINK_CONCRETE, GRAY_CONCRETE, LIGHT_GRAY_CONCRETE, CYAN_CONCRETE, PURPLE_CONCRETE, BLUE_CONCRETE, BROWN_CONCRETE,
        GREEN_CONCRETE, RED_CONCRETE, BLACK_CONCRETE,
        WHITE_TERRACOTTA, ORANGE_TERRACOTTA, MAGENTA_TERRACOTTA, LIGHT_BLUE_TERRACOTTA, YELLOW_TERRACOTTA,
        LIME_TERRACOTTA, PINK_TERRACOTTA, GRAY_TERRACOTTA, LIGHT_GRAY_TERRACOTTA, CYAN_TERRACOTTA, PURPLE_TERRACOTTA,
        BLUE_TERRACOTTA, BROWN_TERRACOTTA, GREEN_TERRACOTTA, RED_TERRACOTTA, BLACK_TERRACOTTA,
        WHITE_WOOL, ORANGE_WOOL, MAGENTA_WOOL, LIGHT_BLUE_WOOL, YELLOW_WOOL, LIME_WOOL, PINK_WOOL, GRAY_WOOL,
        LIGHT_GRAY_WOOL, CYAN_WOOL, PURPLE_WOOL, BLUE_WOOL, BROWN_WOOL, GREEN_WOOL, RED_WOOL, BLACK_WOOL,
        WHITE_CONCRETE_POWDER, ORANGE_CONCRETE_POWDER, MAGENTA_CONCRETE_POWDER, LIGHT_BLUE_CONCRETE_POWDER,
        YELLOW_CONCRETE_POWDER, LIME_CONCRETE_POWDER, PINK_CONCRETE_POWDER, GRAY_CONCRETE_POWDER,
        LIGHT_GRAY_CONCRETE_POWDER, CYAN_CONCRETE_POWDER, PURPLE_CONCRETE_POWDER, BLUE_CONCRETE_POWDER,
        BROWN_CONCRETE_POWDER, GREEN_CONCRETE_POWDER, RED_CONCRETE_POWDER, BLACK_CONCRETE_POWDER,
        // Caves (step J1).
        LAVA, SANDSTONE,
        // Cave biomes (step J2).
        SULFUR, CINNABAR,
        // Step TT1: the rocks of the Tatra massif (the mod's own blocks).
        TATRA_GRANITE, GNEISS, LIMESTONE, DOLOMITE,
        // Step TT2: the surface of the Tatras.
        GRANITE_SCREE, LIMESTONE_SCREE, RENDZINA, SNOW_BLOCK,
    }
);

/// Number of colors of each diagnostic block family.
pub const COLORS: i32 = 16;

impl Material {
    /// The block id (`polishforests:` for the mod's own blocks, else `minecraft:`).
    pub fn id(self) -> String {
        format!("{}:{}", if self.is_mod_block() { "polishforests" } else { "minecraft" }, self.name().to_lowercase())
    }

    pub fn is_mod_block(self) -> bool {
        self.is_tatra_rock() || matches!(self, Material::GRANITE_SCREE | Material::LIMESTONE_SCREE | Material::RENDZINA)
    }

    pub fn is_tatra_rock(self) -> bool {
        matches!(self, Material::TATRA_GRANITE | Material::GNEISS | Material::LIMESTONE | Material::DOLOMITE)
    }

    /// The rock material of a Tatra bedrock substrate, or `None`.
    pub fn tatra_rock(rock: Option<Substrate>) -> Option<Material> {
        match rock? {
            Substrate::GRANITE => Some(Material::TATRA_GRANITE),
            Substrate::CRYSTALLINE => Some(Material::GNEISS),
            Substrate::LIMESTONE => Some(Material::LIMESTONE),
            Substrate::DOLOMITE => Some(Material::DOLOMITE),
            _ => None,
        }
    }

    fn family(first: Material, index: i32) -> Material {
        Material::of(first.ordinal() + index.rem_euclid(COLORS) as usize)
    }

    pub fn concrete(index: i32) -> Material {
        Material::family(Material::WHITE_CONCRETE, index)
    }

    pub fn terracotta(index: i32) -> Material {
        Material::family(Material::WHITE_TERRACOTTA, index)
    }

    pub fn wool(index: i32) -> Material {
        Material::family(Material::WHITE_WOOL, index)
    }

    pub fn concrete_powder(index: i32) -> Material {
        Material::family(Material::WHITE_CONCRETE_POWDER, index)
    }

    /// The diagnostic block of a zone (ordinal − 1).
    pub fn zone_color(index: i32) -> Material {
        if index < COLORS { Material::concrete(index) } else { Material::wool(index - COLORS) }
    }

    /// The diagnostic block of a biome (ordinal).
    pub fn biome_color(index: i32) -> Material {
        if index < COLORS {
            Material::terracotta(index)
        } else if index < 2 * COLORS {
            Material::concrete_powder(index - COLORS)
        } else {
            Material::wool(COLORS - 1 - (index - 2 * COLORS))
        }
    }

    pub fn is_diagnostic(self) -> bool {
        self.ordinal() >= Material::WHITE_CONCRETE.ordinal()
    }
}
