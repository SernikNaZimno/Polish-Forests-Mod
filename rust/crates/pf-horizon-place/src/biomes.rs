//! The biome of a habitat code: the mod's own biome (`polishforests:<id>`, 38 of them, as the Java biome source) or,
//! while Horizon cannot register them (02-adapter.md, step R5c), the closest vanilla biome.
//!
//! Horizon reads no biomes from content mods ("biomes, noise and density functions change the terrain and are not
//! read from mods") and keeps only the biomes its client table knows from a world's data packs, so the first playable
//! stage maps every habitat to a vanilla stand-in. The stand-in drives grass, foliage and water colours, weather,
//! music and mob spawns; the blocks and the decoration do not depend on it (they read the habitat codes).

use pf_core::habitat::{Habitat, HabitatBiome};

/// Which biome ids the mapper hands to Horizon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BiomeIds {
    /// The mod's own biomes (needs their registration in Horizon, step R5c).
    Own,
    /// Vanilla stand-ins (works on the pinned revision without registering biomes).
    VanillaStandIn,
}

/// `polishforests:<id>` of a habitat biome.
pub fn own_id(b: HabitatBiome) -> String {
    format!("polishforests:{}", b.id())
}

/// The vanilla biome that stands in for a habitat biome: the closest in vegetation, colours and climate.
pub fn vanilla_stand_in(b: HabitatBiome) -> &'static str {
    use HabitatBiome::*;
    match b {
        DRY_PINE_FOREST | FRESH_PINE_FOREST | COASTAL_PINE_FOREST | MIXED_PINE_FOREST => "minecraft:old_growth_pine_taiga",
        MOIST_PINE_FOREST | BOG_WOODLAND => "minecraft:taiga",
        MIXED_FOREST | OAK_HORNBEAM_FOREST | ELM_ASH_FOREST => "minecraft:forest",
        LOWLAND_BEECH_FOREST | MONTANE_BEECH_FOREST => "minecraft:dark_forest",
        ALDER_CARR | ASH_ALDER_FOREST | WILLOW_POPLAR_FOREST | REEDBED | WILLOW_SCRUB | FEN | RAISED_BOG => {
            "minecraft:swamp"
        }
        UPLAND_FIR_FOREST | MONTANE_SPRUCE_FOREST | GRAY_ALDER_FOREST => "minecraft:old_growth_spruce_taiga",
        DWARF_PINE_SCRUB => "minecraft:grove",
        HEATH | WET_MEADOW | HAY_MEADOW => "minecraft:meadow",
        ARABLE_LAND => "minecraft:plains",
        BEACH | WHITE_DUNE | GRAY_DUNE => "minecraft:beach",
        ALPINE_GRASSLAND => "minecraft:windswept_hills",
        SEA => "minecraft:cold_ocean",
        LAGOON | LAKE | DYSTROPHIC_LAKE | MOUNTAIN_TARN => "minecraft:river",
        RIVER | STREAM => "minecraft:river",
        SUBNIVAL_ROCKS => "minecraft:stony_peaks",
    }
}

/// The biome id of a habitat biome in the chosen mode.
pub fn biome_id(b: HabitatBiome, ids: BiomeIds) -> String {
    match ids {
        BiomeIds::Own => own_id(b),
        BiomeIds::VanillaStandIn => vanilla_stand_in(b).to_owned(),
    }
}

/// The biome of a habitat code.
pub fn of_code(code: i32, ids: BiomeIds) -> String {
    biome_id(Habitat::biome(code), ids)
}

/// Every id the mapper can return in a mode, in habitat order without duplicates (Horizon's `additional_biomes`).
pub fn possible(ids: BiomeIds) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for &b in HabitatBiome::ALL {
        let id = biome_id(b, ids);
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// The structures of the vanilla tag `#minecraft:village` (26.3).
pub const VILLAGES: [&str; 5] = [
    "minecraft:village_plains",
    "minecraft:village_desert",
    "minecraft:village_savanna",
    "minecraft:village_snowy",
    "minecraft:village_taiga",
];

/// Whether a structure is a village (`structure.is(StructureTags.VILLAGE)`).
pub fn is_village(structure: &str) -> bool {
    VILLAGES.iter().any(|v| *v == structure || v.strip_prefix("minecraft:") == Some(structure))
}

/// The mod's biome tag `polishforests:forests` (datagen `ModBiomeTagProvider`: the forest habitats): in the
/// present-day mode a village does not start in one of them (Java `PolandChunkGenerator.structureBiomes`).
pub fn forests() -> Vec<String> {
    HabitatBiome::ALL.iter().copied().filter(|b| b.is_forest()).map(own_id).collect()
}

/// Java `PolandChunkGenerator.canStart`: whether a structure whose start biomes are `biomes` (after the village rule)
/// can start anywhere in a world whose biome source gives `possible`.
pub fn can_start<T: Ord>(biomes: &std::collections::BTreeSet<T>, possible: &std::collections::BTreeSet<T>) -> bool {
    !biomes.is_disjoint(possible)
}

/// The habitat biome sampled for a quart column: the Java biome source classifies the column through its centre
/// (block `quart * 4 + 2`), at the top of the world, for every quart of the column.
pub fn quart_center(quart: i32) -> i32 {
    quart.wrapping_mul(4).wrapping_add(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_habitat_has_both_ids() {
        for &b in HabitatBiome::ALL {
            assert!(own_id(b).starts_with("polishforests:"));
            assert!(vanilla_stand_in(b).starts_with("minecraft:"));
        }
        assert_eq!(possible(BiomeIds::Own).len(), 38);
        let vanilla = possible(BiomeIds::VanillaStandIn);
        assert!(vanilla.len() < 38 && vanilla.iter().all(|id| id.starts_with("minecraft:")));
    }

    #[test]
    fn own_ids_match_the_generated_biomes() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../src/main/generated/data/polishforests/worldgen/biome");
        for &b in HabitatBiome::ALL {
            assert!(dir.join(format!("{}.json", b.id())).is_file(), "no generated biome for {}", own_id(b));
        }
    }

    #[test]
    fn the_forests_are_the_generated_tag() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../src/main/generated/data/polishforests/tags/worldgen/biome/forests.json");
        let tag: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let mut tagged: Vec<String> = tag["values"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        let mut ours = forests();
        tagged.sort();
        ours.sort();
        assert_eq!(ours, tagged);
        assert!(is_village("minecraft:village_taiga") && !is_village("minecraft:pillager_outpost"));
    }

    #[test]
    fn a_taiga_village_cannot_start_in_present_day_poland() {
        use std::collections::BTreeSet;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../src/main/generated/data/minecraft/tags/worldgen/biome/has_structure");
        let biomes = |name: &str| -> BTreeSet<String> {
            let tag: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join(name)).unwrap()).unwrap();
            tag["values"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
        };
        let possible: BTreeSet<String> = possible(BiomeIds::Own).into_iter().collect();
        let forests = forests();
        let narrowed = |name: &str| -> BTreeSet<String> { biomes(name).into_iter().filter(|b| !forests.contains(b)).collect() };
        // Natural mode: both villages can start. Present day: every biome of the taiga village is a forest.
        assert!(can_start(&biomes("village_taiga.json"), &possible));
        assert!(!can_start(&narrowed("village_taiga.json"), &possible));
        assert!(can_start(&narrowed("village_plains.json"), &possible));
    }

    #[test]
    fn quart_centres() {
        assert_eq!(quart_center(0), 2);
        assert_eq!(quart_center(-1), -2);
        assert_eq!(quart_center(3), 14);
    }
}
