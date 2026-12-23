//! The world types as Horizon's mod API reads them (stage R9, docs/rust-horizon/04-nightly-nowy-model.md): the level
//! stems of the "Poland" world presets, which a mod ships as data (`data/polishforests/worldgen/world_preset/`).
//!
//! The overworld stem names the mod's chunk generator and biome source by id. Horizon gives a generator its chunk and
//! nothing of the stem, so each scale has a generator and a biome source of its own ([`generator_id`]). The generator
//! asks for vanilla's structures and features, and those read the level's noise settings, which a mod cannot ship as
//! a file: they are inline in the stem ([`noise_settings`]), and so is the dimension type. Their router is the mod's
//! density function type ([`DENSITY_TYPE`]), the same terrain the generator writes, so a structure starts at the
//! height of our ground.

use super::preset::{PRESET_GAMEPLAY_ID, PRESET_ID};
use super::settings::Scale;
use serde_json::{Value, json};

/// The density function type of the "Poland" terrain (`{"type": ..., "scale": ..., "value": ...}`).
pub const DENSITY_TYPE: &str = "polishforests:terrain";
/// `value` of the density function: positive inside the ground, negative above it.
pub const VALUE_DENSITY: &str = "density";
/// `value` of the density function: the Y of the top block of the ground.
pub const VALUE_SURFACE: &str = "surface_level";
/// The density changes by 1 over this many blocks below and above the ground top, then stays at 1 or -1.
pub const DENSITY_SPAN: f32 = 64.0;

/// The id of the chunk generator, the biome source and the world preset of a scale.
pub fn generator_id(scale: Scale) -> &'static str {
    match scale {
        Scale::Realistic => PRESET_ID,
        Scale::Gameplay => PRESET_GAMEPLAY_ID,
    }
}

/// The build range of a scale's level: its lowest block Y and its height (the dimension type's and the noise
/// settings').
pub fn level_range(scale: Scale) -> (i32, i32) {
    let v = scale.vertical();
    (v.min_y(), v.height())
}

/// The scale whose level has this build range. No vanilla level has either range, so a running level is told to be
/// a "Poland" world by it (Horizon tells a mod a level's range and seed, not its generator).
pub fn scale_of_range(min_y: i32, height: i32) -> Option<Scale> {
    [Scale::Realistic, Scale::Gameplay].into_iter().find(|s| level_range(*s) == (min_y, height))
}

/// The density of the terrain at block Y `y` of a column whose top ground block is at `top`.
pub fn density(top: i32, y: i32) -> f32 {
    ((top - y) as f32 + 0.5).clamp(-DENSITY_SPAN, DENSITY_SPAN) / DENSITY_SPAN
}

/// The dimension type of a scale: the Java mod's own (`data/polishforests/dimension_type/`).
pub fn dimension_type(scale: Scale) -> Value {
    let text = match scale {
        Scale::Realistic => include_str!("../../../../src/main/resources/data/polishforests/dimension_type/poland.json"),
        Scale::Gameplay => {
            include_str!("../../../../src/main/resources/data/polishforests/dimension_type/poland_gameplay.json")
        }
    };
    serde_json::from_str(text).expect("the mod's dimension types are JSON")
}

fn terrain(scale: Scale, value: &str) -> Value {
    json!({ "type": DENSITY_TYPE, "scale": scale.id(), "value": value })
}

/// The noise settings of a scale (the 26.3 format): the level's whole build range, the sea level of the scale, no
/// aquifers, vanilla's material rule (unused: the generator writes its own surface) and a router of the terrain.
pub fn noise_settings(scale: Scale) -> Value {
    let v = scale.vertical();
    json!({
        "sea_level": v.sea_level_y(),
        "disable_mob_generation": false,
        "legacy_random_source": false,
        "default_block": "minecraft:stone",
        "default_fluid": "minecraft:water",
        "material_rule": "minecraft:overworld",
        "noise": { "min_y": v.min_y(), "height": v.height() },
        "noise_router": {
            "temperature": 0.0,
            "vegetation": 0.0,
            "continents": 0.0,
            "erosion": 0.0,
            "depth": 0.0,
            "ridges": 0.0,
            "chunk_surface_level": terrain(scale, VALUE_SURFACE),
            "final_density": terrain(scale, VALUE_DENSITY),
        },
    })
}

/// The overworld level stem of a scale.
pub fn overworld_stem(scale: Scale) -> Value {
    json!({
        "type": dimension_type(scale),
        "generator": {
            "type": generator_id(scale),
            "biome_source": { "type": generator_id(scale) },
            "settings": noise_settings(scale),
        }
    })
}

/// The world preset of a scale: our overworld, vanilla's Nether and End (as the Java preset).
pub fn world_preset(scale: Scale) -> Value {
    json!({
        "dimensions": {
            "minecraft:overworld": overworld_stem(scale),
            "minecraft:the_nether": {
                "type": "minecraft:the_nether",
                "generator": {
                    "type": "minecraft:noise",
                    "biome_source": { "type": "minecraft:multi_noise", "preset": "minecraft:nether" },
                    "settings": "minecraft:nether",
                }
            },
            "minecraft:the_end": {
                "type": "minecraft:the_end",
                "generator": {
                    "type": "minecraft:noise",
                    "biome_source": { "type": "minecraft:the_end" },
                    "settings": "minecraft:end",
                }
            },
        }
    })
}

/// The files of the world types in the mod's data: (path under `data/`, JSON).
pub fn files() -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for scale in [Scale::Realistic, Scale::Gameplay] {
        let (_, path) = generator_id(scale).split_once(':').expect("an id with a namespace");
        out.push((format!("polishforests/worldgen/world_preset/{path}.json"), world_preset(scale)));
    }
    out.push((
        "minecraft/tags/worldgen/world_preset/normal.json".to_owned(),
        json!({ "replace": false, "values": [PRESET_ID, PRESET_GAMEPLAY_ID] }),
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_density_is_positive_in_the_ground_and_negative_above() {
        assert!(density(70, 70) > 0.0 && density(70, 71) < 0.0);
        assert_eq!(density(70, -64), 1.0);
        assert_eq!(density(70, 2000), -1.0);
        // Linear between the cell corners of an interpolation: the zero stays between the top block and the air.
        let (a, b) = (density(70, 64), density(70, 72));
        let zero = 64.0 + 8.0 * a / (a - b);
        assert!((70.0..71.0).contains(&zero), "{zero}");
    }

    #[test]
    fn the_noise_range_is_the_levels_build_range() {
        for scale in [Scale::Realistic, Scale::Gameplay] {
            let (ty, noise) = (dimension_type(scale), noise_settings(scale));
            assert_eq!(ty["min_y"], noise["noise"]["min_y"]);
            assert_eq!(ty["height"], noise["noise"]["height"]);
            let (min_y, height) = (ty["min_y"].as_i64().unwrap(), ty["height"].as_i64().unwrap());
            assert!(min_y % 16 == 0 && height % 16 == 0 && min_y >= -2032 && min_y + height <= 2032);
            let sea = noise["sea_level"].as_i64().unwrap();
            assert!(sea > min_y && sea < min_y + height);
        }
        assert_eq!(dimension_type(Scale::Realistic)["height"], 2096);
        assert_eq!(dimension_type(Scale::Gameplay)["height"], 832);
    }

    #[test]
    fn a_level_is_told_by_its_build_range() {
        for scale in [Scale::Realistic, Scale::Gameplay] {
            let ty = dimension_type(scale);
            let (min_y, height) = level_range(scale);
            assert_eq!((ty["min_y"].as_i64().unwrap(), ty["height"].as_i64().unwrap()), (min_y as i64, height as i64));
            assert_eq!(scale_of_range(min_y, height), Some(scale));
        }
        // The vanilla Overworld, Nether and End.
        assert_eq!(scale_of_range(-64, 384), None);
        assert_eq!(scale_of_range(0, 256), None);
    }

    #[test]
    fn each_preset_names_its_own_generator_and_source() {
        let files = files();
        assert_eq!(files.len(), 3);
        for scale in [Scale::Realistic, Scale::Gameplay] {
            let stem = overworld_stem(scale);
            assert_eq!(stem["generator"]["type"], generator_id(scale));
            assert_eq!(stem["generator"]["biome_source"]["type"], generator_id(scale));
            assert_eq!(stem["generator"]["settings"]["noise_router"]["final_density"]["scale"], scale.id());
            assert!(stem["type"].is_object());
        }
        assert_ne!(generator_id(Scale::Realistic), generator_id(Scale::Gameplay));
        let tag = &files[2].1;
        assert_eq!(tag["values"].as_array().unwrap().len(), 2);
    }
}
