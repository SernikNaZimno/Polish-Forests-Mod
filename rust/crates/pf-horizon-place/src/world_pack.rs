//! The world data pack of a "Poland" world (step R5c-2, 02-adapter.md section 15). Horizon makes a biome real (stored in
//! the chunks, saved by name, coloured by the client, decorated with its `features`) only when a data pack of the world
//! defines it; a content mod cannot. So the bundle writes this pack into `datapacks/` of every "Poland" world before
//! the game reads the world's packs (the [[injection]] "shape"): the 38 biomes of the mod, the placed features they
//! name and the biome tags, as the Java datagen wrote them.
//!
//! One change against the Java files: `minecraft:freeze_top_layer` in the biomes' step 10 becomes
//! [`FREEZE_STAND_IN`], a placed feature whose configured feature does not exist, so Horizon skips it (and keeps the
//! place of every other feature in the decoration order, so the vanilla features keep the seeds of Java). The bundle
//! freezes the top layer itself with the Poland climate (`freeze.rs`). Our own feature types (`polishforests:*`) and
//! placement modifiers have no decoder in Horizon either: those placed features are skipped the same way and the
//! bundle writes their objects in its own pass.

use super::world_pack_files::FILES;
use serde_json::Value;
use std::path::Path;

/// The pack's folder under `datapacks/` (Horizon's id `file/polishforests_poland`).
pub const PACK_DIR: &str = "polishforests_poland";
/// The placed feature that stands in for `minecraft:freeze_top_layer` in our biomes.
pub const FREEZE_STAND_IN: &str = "polishforests:freeze_top_layer";
/// The data pack format of Horizon 26.3 (`horizon_core::version::DATA_PACK_FORMAT`).
const FORMAT: i64 = 121;

/// Every file of the pack: (path inside the pack folder, text).
pub fn files() -> Vec<(String, String)> {
    let mut out = vec![(
        "pack.mcmeta".to_string(),
        format!(
            "{{\"pack\":{{\"description\":\"Polish Forests: the biomes of the Poland world (written by the mod)\",\"min_format\":{FORMAT},\"max_format\":{FORMAT}}}}}\n"
        ),
    )];
    for (path, text) in FILES {
        let text = if path.starts_with("data/polishforests/worldgen/biome/") { biome(text) } else { text.to_string() };
        out.push((path.to_string(), text));
    }
    out.push((
        "data/polishforests/worldgen/placed_feature/freeze_top_layer.json".to_string(),
        "{\"feature\":\"polishforests:freeze_top_layer\",\"placement\":[]}\n".to_string(),
    ));
    out
}

/// A biome JSON with the vanilla top-layer freezing replaced by [`FREEZE_STAND_IN`].
fn biome(text: &str) -> String {
    let mut v: Value = serde_json::from_str(text).expect("the datagen biomes are JSON");
    if let Some(steps) = v.get_mut("features").and_then(Value::as_array_mut) {
        for id in steps.iter_mut().filter_map(Value::as_array_mut).flatten() {
            if id == "minecraft:freeze_top_layer" {
                *id = Value::from(FREEZE_STAND_IN);
            }
        }
    }
    let mut s = serde_json::to_string_pretty(&v).expect("a JSON value serialises");
    s.push('\n');
    s
}

/// The pack's folder in a world of the type "Default + Polish Forests" (R8b, `super::vanilla_forests`).
pub const VANILLA_FORESTS_PACK_DIR: &str = "polishforests_vanilla_forests";
/// The carvers of the vanilla forests (every vanilla overworld biome's): the replaced forests keep the vanilla caves
/// and canyons (Java `VanillaForestsBiomeSource.carverBiome`).
pub const VANILLA_CARVERS: [&str; 3] = ["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"];

/// Every file of the pack of a world of the type "Default + Polish Forests": the pack of a "Poland" world, with
/// - the vanilla carvers in the habitat biomes that replace vanilla forests ([`VANILLA_CARVERS`]: Horizon carves a
///   chunk by its stored biome, Java by the vanilla biome before the swap, the same caves);
/// - the vanilla tree features of the open land with trees (`trees_plains`, `trees_grove`, Java
///   `VanillaForests.REPLACED_TREE_FEATURES` without the meadow's bee trees, which still run) placed nowhere: a
///   placed feature with zero positions keeps its index, and so every other feature its seed (Java skips them).
pub fn vanilla_forests_files() -> Vec<(String, String)> {
    let replaced: Vec<String> = super::vanilla_forests::habitat_biome_ids()
        .iter()
        .map(|id| format!("data/polishforests/worldgen/biome/{}.json", id.trim_start_matches("polishforests:")))
        .collect();
    let mut out: Vec<(String, String)> = files()
        .into_iter()
        .map(|(path, text)| {
            if path == "pack.mcmeta" {
                let text = text.replace("the biomes of the Poland world", "the forests of the Default + Polish Forests world");
                return (path, text);
            }
            if !replaced.contains(&path) {
                return (path, text);
            }
            let mut v: Value = serde_json::from_str(&text).expect("the pack's biomes are JSON");
            v["carvers"] = Value::from(VANILLA_CARVERS.to_vec());
            let mut s = serde_json::to_string_pretty(&v).expect("a JSON value serialises");
            s.push('\n');
            (path, s)
        })
        .collect();
    for (path, feature) in super::vanilla_forests::REPLACED_TREE_FEATURES
        .iter()
        .filter(|f| !super::vanilla_forests::BEE_TREE_FEATURES.contains(f))
        .map(|f| (format!("data/minecraft/worldgen/placed_feature/{f}.json"), f))
    {
        out.push((path, format!("{{\"feature\":\"minecraft:{feature}\",\"placement\":[{{\"type\":\"minecraft:count\",\"count\":0}}]}}\n")));
    }
    out
}

/// Writes the pack into `world_root/datapacks/` where a file is missing or differs; the number of files written.
pub fn install(world_root: &Path) -> std::io::Result<usize> {
    write_pack(&world_root.join("datapacks").join(PACK_DIR), files())
}

/// Writes the pack of a world of the type "Default + Polish Forests" ([`vanilla_forests_files`]), as [`install`].
pub fn install_vanilla_forests(world_root: &Path) -> std::io::Result<usize> {
    write_pack(&world_root.join("datapacks").join(VANILLA_FORESTS_PACK_DIR), vanilla_forests_files())
}

fn write_pack(dir: &Path, files: Vec<(String, String)>) -> std::io::Result<usize> {
    let mut written = 0;
    for (path, text) in files {
        let file = dir.join(&path);
        if std::fs::read(&file).is_ok_and(|old| old == text.as_bytes()) {
            continue;
        }
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&file, text)?;
        written += 1;
    }
    Ok(written)
}

/// The biome ids the pack defines.
pub fn biome_ids() -> Vec<String> {
    FILES
        .iter()
        .filter_map(|(p, _)| p.strip_prefix("data/polishforests/worldgen/biome/")?.strip_suffix(".json"))
        .map(|b| format!("polishforests:{b}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_pack_lists_every_file() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/main/generated/data/polishforests/worldgen/biome");
        let on_disk = std::fs::read_dir(root).unwrap().count();
        assert_eq!(biome_ids().len(), on_disk, "run world_pack_list.py");
        assert_eq!(biome_ids().len(), 38);
        let all = files();
        let placed: Vec<&str> = all.iter().filter_map(|(p, _)| p.strip_prefix("data/polishforests/worldgen/placed_feature/")).collect();
        for (path, text) in all.iter().filter(|(p, _)| p.starts_with("data/polishforests/worldgen/biome/")) {
            let v: Value = serde_json::from_str(text).unwrap();
            for id in v["features"].as_array().unwrap().iter().flat_map(|s| s.as_array().unwrap()) {
                let id = id.as_str().unwrap();
                assert_ne!(id, "minecraft:freeze_top_layer", "{path}");
                if let Some(own) = id.strip_prefix("polishforests:") {
                    assert!(placed.contains(&format!("{own}.json").as_str()), "{path} names {id}, not in the pack");
                }
            }
            assert!(v["carvers"].is_array() && v["temperature"].is_number() && v["has_precipitation"].is_boolean(), "{path}");
        }
    }

    #[test]
    fn the_vanilla_forests_pack_keeps_the_caves_and_places_no_open_land_trees() {
        let all = vanilla_forests_files();
        assert_eq!(all.len(), files().len() + 2);
        let get = |p: &str| all.iter().find(|(path, _)| path == p).map(|(_, t)| t.clone()).unwrap_or_else(|| panic!("{p}"));
        let oak: Value = serde_json::from_str(&get("data/polishforests/worldgen/biome/oak_hornbeam_forest.json")).unwrap();
        assert_eq!(oak["carvers"], serde_json::json!(VANILLA_CARVERS));
        let meadow: Value = serde_json::from_str(&get("data/polishforests/worldgen/biome/hay_meadow.json")).unwrap();
        assert_ne!(meadow["carvers"], serde_json::json!(VANILLA_CARVERS), "only the replacing biomes change");
        let plains: Value = serde_json::from_str(&get("data/minecraft/worldgen/placed_feature/trees_plains.json")).unwrap();
        assert_eq!(plains["placement"][0]["count"], 0);
        assert!(all.iter().any(|(p, _)| p.ends_with("trees_grove.json")));
        assert!(!all.iter().any(|(p, _)| p.ends_with("trees_meadow.json")), "the meadow's bee trees stay");
        let dir = std::env::temp_dir().join(format!("pf-world-pack-vf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(install_vanilla_forests(&dir).unwrap(), all.len());
        assert_eq!(install_vanilla_forests(&dir).unwrap(), 0);
        assert!(dir.join("datapacks").join(VANILLA_FORESTS_PACK_DIR).join("pack.mcmeta").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn install_writes_once() {
        let dir = std::env::temp_dir().join(format!("pf-world-pack-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let n = install(&dir).unwrap();
        assert_eq!(n, files().len());
        assert_eq!(install(&dir).unwrap(), 0);
        assert!(dir.join("datapacks").join(PACK_DIR).join("pack.mcmeta").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
