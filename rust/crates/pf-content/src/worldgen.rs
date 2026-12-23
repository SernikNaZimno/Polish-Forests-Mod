//! The world generation data of the native mod (stage R9, docs/rust-horizon/04-nightly-nowy-model.md): the world
//! presets, the mod's 38 biomes and their tags. Horizon reads world presets, biomes, placed features and tags from a
//! mod's own `data/`; dimension types and noise settings it does not, so the presets carry them inline
//! (`pf_horizon_place::mod_preset`).
//!
//! The biomes are the Java datagen's with their feature lists cut to what Horizon's vanilla feature stage can place:
//! the vanilla placed features (ores, geodes, dungeons) and the mod's placed features made of vanilla types only
//! ([`KEPT_OWN_FEATURES`]). A level whose biomes list a feature the game cannot place does not open, and the mod's own
//! feature types have no decoder in Horizon: the generator plans those objects itself (`pf_horizon_place::pull`).
//! `minecraft:freeze_top_layer` goes too, the generator freezes the top layer with the Poland climate. The kept
//! features stay in their steps and order, so their place in the decoration seeds is Java's.

use crate::files::{self, ModFiles, Source};
use pf_horizon_place::mod_preset;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// The mod's own placed features the biomes keep: vanilla feature types and placement modifiers only.
pub const KEPT_OWN_FEATURES: &[&str] = &["polishforests:deep_lava_lake"];
/// The vanilla placed feature the generator replaces.
pub const FREEZE: &str = "minecraft:freeze_top_layer";

const GENERATED: &str = "src/main/generated/data";
const BIOMES: &str = "polishforests/worldgen/biome";
/// The biome tags of the Java datagen: (folder under `data/`, kept as it is).
const BIOME_TAGS: &[&str] = &["minecraft/tags/worldgen/biome", "polishforests/tags/worldgen/biome"];

/// What [`add`] wrote.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Worldgen {
    pub presets: usize,
    pub biomes: usize,
    pub biome_tags: usize,
    /// The placed features left in the biomes.
    pub kept_features: BTreeSet<String>,
    /// The placed features taken out of the biomes.
    pub dropped_features: BTreeSet<String>,
}

/// Whether a placed feature of a biome stays.
pub fn keeps(feature: &str) -> bool {
    (feature.starts_with("minecraft:") && feature != FREEZE) || KEPT_OWN_FEATURES.contains(&feature)
}

/// A biome of the Java datagen with its features cut to the kept ones; the ids kept and dropped go into `report`.
pub fn biome(text: &str, report: &mut Worldgen) -> Result<Value, String> {
    let mut v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let steps = v.get_mut("features").and_then(Value::as_array_mut).ok_or("no features list")?;
    for step in steps {
        let list = step.as_array_mut().ok_or("a feature step is not a list")?;
        let mut kept = Vec::new();
        for id in list.drain(..) {
            let name = id.as_str().ok_or("a feature is not an id")?.to_owned();
            if keeps(&name) {
                report.kept_features.insert(name);
                kept.push(id);
            } else {
                report.dropped_features.insert(name);
            }
        }
        *list = kept;
    }
    Ok(v)
}

fn json_bytes(v: &Value) -> Vec<u8> {
    let mut s = serde_json::to_string_pretty(v).expect("a JSON value serialises");
    s.push('\n');
    s.into_bytes()
}

/// Adds the world generation data to the mod's files.
pub fn add(repo: &Path, files: &mut ModFiles) -> Result<Worldgen, String> {
    let mut out = Worldgen::default();
    for (path, json) in mod_preset::files() {
        files.insert(format!("data/{path}"), Source::Bytes(json_bytes(&json)))?;
        out.presets += usize::from(path.contains("/world_preset/") && !path.contains("/tags/"));
    }
    let generated = repo.join(GENERATED);
    let biomes = generated.join(BIOMES);
    for rel in files::walk(&biomes)? {
        let path = biomes.join(&rel);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let json = biome(&text, &mut out).map_err(|e| format!("{}: {e}", path.display()))?;
        files.insert(format!("data/{BIOMES}/{rel}"), Source::Bytes(json_bytes(&json)))?;
        out.biomes += 1;
    }
    for id in KEPT_OWN_FEATURES {
        let (_, name) = id.split_once(':').expect("an id with a namespace");
        let rel = format!("polishforests/worldgen/placed_feature/{name}.json");
        let path = generated.join(&rel);
        if !path.is_file() {
            return Err(format!("{}: the kept placed feature {id} is missing", path.display()));
        }
        files.insert(format!("data/{rel}"), Source::Copy(path))?;
    }
    for dir in BIOME_TAGS {
        let base = generated.join(dir);
        for rel in files::walk(&base)? {
            files.insert(format!("data/{dir}/{rel}"), Source::Copy(base.join(&rel)))?;
            out.biome_tags += 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_biome_keeps_the_vanilla_features_in_their_steps() {
        let text = r#"{"carvers": [], "features": [
            [],
            ["polishforests:deep_lava_lake", "polishforests:cave/lake_lava_underground"],
            ["minecraft:amethyst_geode", "polishforests:glacial_erratics"],
            ["minecraft:ore_dirt", "minecraft:ore_copper", "polishforests:cave/underwater_magma"],
            ["polishforests:tree_stand"],
            ["minecraft:freeze_top_layer", "polishforests:ground/anthills"]
        ]}"#;
        let mut report = Worldgen::default();
        let v = biome(text, &mut report).unwrap();
        let steps: Vec<Vec<&str>> =
            v["features"].as_array().unwrap().iter().map(|s| s.as_array().unwrap().iter().map(|i| i.as_str().unwrap()).collect()).collect();
        assert_eq!(
            steps,
            vec![
                vec![],
                vec!["polishforests:deep_lava_lake"],
                vec!["minecraft:amethyst_geode"],
                vec!["minecraft:ore_dirt", "minecraft:ore_copper"],
                vec![],
                vec![],
            ]
        );
        assert!(report.dropped_features.contains("minecraft:freeze_top_layer"));
        assert!(report.dropped_features.contains("polishforests:tree_stand"));
        assert_eq!(report.kept_features.len(), 4);
    }
}
