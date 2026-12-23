//! The world generation data of the native mod (stage R9, docs/rust-horizon/04-nightly-nowy-model.md): the world
//! presets, the mod's 38 biomes and their tags. Horizon reads world presets, biomes, placed features and tags from a
//! mod's own `data/`; dimension types and noise settings it does not, so the presets carry them inline
//! (`pf_horizon_place::mod_preset`).
//!
//! The biomes are the Java datagen's with their feature lists cut to what Horizon's vanilla feature stage can place:
//! the vanilla placed features (ores, geodes, dungeons) and the mod's placed features made of vanilla types only
//! ([`KEPT_OWN_FEATURES`]; those of the caves once their gate is taken off, [`CAVE_FEATURES`]). A level whose biomes list a feature the game cannot place does not open, and the mod's own
//! feature types have no decoder in Horizon: the generator plans those objects itself (`pf_horizon_place::pull`).
//! `minecraft:freeze_top_layer` goes too, the generator freezes the top layer with the Poland climate. The kept
//! features stay in their steps and order, so their place in the decoration seeds is Java's.
//!
//! The structure tags lose the tree-covered biomes for the structures that stand on the surface
//! ([`stands_on_the_surface`], [`tree_covered`]). Horizon places structure pieces after the generator wrote its
//! chunk, trees included, and gives the generator no way to know the pieces: a village in a forest would lay its
//! streets on the crowns (the Java mod clears the vegetation under structures). Those structures keep the open
//! biomes; the underground ones (mineshafts, trial chambers) keep every biome.
//!
//! The habitat biomes of the mod's biome region (`pf_horizon_place::regions`) also stand in vanilla worlds, where the
//! caves and canyons come from the carvers of each biome: they get vanilla's ([`REGION_CARVERS`]). A Poland world
//! runs no carver stage, so the list changes nothing there.

use crate::files::{self, ModFiles, Source};
use pf_horizon_place::{mod_preset, regions};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// The mod's own placed features the biomes keep: vanilla feature types and placement modifiers only.
pub const KEPT_OWN_FEATURES: &[&str] = &["polishforests:deep_lava_lake"];
/// The mod's placed features of the caves the biomes keep: vanilla's glow lichen and springs behind the gate
/// `polishforests:caves` (Java: only in a world with caves). The gate is a placement modifier of the mod's own, so
/// the packed copies go without it ([`ungated`]); in a world without caves they find next to no place anyway (the
/// lichen needs air under the ground, a spring a rock wall with one open side).
pub const CAVE_FEATURES: &[&str] =
    &["polishforests:cave/glow_lichen", "polishforests:cave/spring_water", "polishforests:cave/spring_lava"];
/// The placement modifier of the Java mod that lets a feature through only in a world with caves.
pub const CAVES_GATE: &str = "polishforests:caves";
/// The vanilla placed feature the generator replaces.
pub const FREEZE: &str = "minecraft:freeze_top_layer";
/// The configured carvers of vanilla's land biomes, in their order.
pub const REGION_CARVERS: &[&str] = &["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"];

const GENERATED: &str = "src/main/generated/data";
const BIOMES: &str = "polishforests/worldgen/biome";
/// The biome tags of the Java datagen: (folder under `data/`, kept as it is).
const BIOME_TAGS: &[&str] = &["minecraft/tags/worldgen/biome", "polishforests/tags/worldgen/biome"];

/// The folder of the structure tags under a biome tag folder.
const HAS_STRUCTURE: &str = "has_structure/";
/// The structures that do not read the surface: their biome tags stay whole.
const UNDERGROUND_STRUCTURES: &[&str] = &["mineshaft", "trial_chambers", "ocean_ruin_cold"];
/// The biomes with a tree or tall shrub cover that are not named `*_forest`.
const WOODED_BIOMES: &[&str] = &["bog_woodland", "alder_carr", "dwarf_pine_scrub", "willow_scrub"];

/// Whether the structures of a `has_structure` tag (its file name without `.json`) stand on the surface.
pub fn stands_on_the_surface(structure_tag: &str) -> bool {
    !UNDERGROUND_STRUCTURES.contains(&structure_tag)
}

/// Whether a biome of the mod (`polishforests:<path>`) is covered by trees or tall shrubs.
pub fn tree_covered(biome: &str) -> bool {
    biome.strip_prefix("polishforests:").is_some_and(|path| path.ends_with("_forest") || WOODED_BIOMES.contains(&path))
}

/// A surface structure's biome tag without the tree-covered biomes; the biomes taken out are returned too.
pub fn open_biomes_only(text: &str) -> Result<(Value, Vec<String>), String> {
    let mut v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let values = v.get_mut("values").and_then(Value::as_array_mut).ok_or("no values list")?;
    let mut dropped = Vec::new();
    values.retain(|entry| match entry.as_str() {
        Some(id) if tree_covered(id) => {
            dropped.push(id.to_owned());
            false
        }
        _ => true,
    });
    Ok((v, dropped))
}

/// The command texts that name the world the mod's forests grow in outside a "Poland" world, by language file.
/// Java names its world type "Default + Polish Forests" there; this mod has no such type: the forests grow in every
/// vanilla world that holds the mod's biome region.
pub const REGION_TEXTS: [(&str, [(&str, &str); 2]); 2] = [
    (
        "en_us",
        [
            ("polishforests.command.vanilla_here", "Biome: %s (vanilla world with the Polish Forests biome region)"),
            ("polishforests.command.vanilla_absent", "%s does not grow in the Polish Forests biome region; its forests here: %s"),
        ],
    ),
    (
        "pl_pl",
        [
            ("polishforests.command.vanilla_here", "Biom: %s (zwykły świat z regionem biomów polskich lasów)"),
            ("polishforests.command.vanilla_absent", "%s nie rośnie w regionie biomów polskich lasów; lasy moda w nim: %s"),
        ],
    ),
];

/// Puts new texts under keys a language file already has; a key it lacks is an error (the Java file changed).
pub fn retext(lang: &mut Value, texts: &[(&str, &str)]) -> Result<(), String> {
    let map = lang.as_object_mut().ok_or("not an object")?;
    for (key, text) in texts {
        let old = map.get_mut(*key).ok_or_else(|| format!("no key {key}"))?;
        *old = Value::String((*text).to_owned());
    }
    Ok(())
}

/// What [`add`] wrote.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Worldgen {
    pub presets: usize,
    pub biomes: usize,
    pub biome_tags: usize,
    /// The biomes of the mod's biome region, which got vanilla's carvers.
    pub carved_biomes: usize,
    /// The command texts rewritten for the biome region ([`REGION_TEXTS`]), over all language files.
    pub region_texts: usize,
    /// The placed features left in the biomes.
    pub kept_features: BTreeSet<String>,
    /// The placed features taken out of the biomes.
    pub dropped_features: BTreeSet<String>,
    /// The surface structure tags that lost tree-covered biomes: (tag, biomes left, biomes taken out).
    pub structure_tags: Vec<(String, usize, usize)>,
}

/// Whether a placed feature of a biome stays.
pub fn keeps(feature: &str) -> bool {
    (feature.starts_with("minecraft:") && feature != FREEZE) || KEPT_OWN_FEATURES.contains(&feature) || CAVE_FEATURES.contains(&feature)
}

/// A placed feature of the caves without its gate ([`CAVES_GATE`]). What is left must be vanilla's: the game
/// refuses a level whose data it cannot decode.
pub fn ungated(text: &str) -> Result<Value, String> {
    let mut v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let placement = v.get_mut("placement").and_then(Value::as_array_mut).ok_or("no placement list")?;
    let before = placement.len();
    placement.retain(|modifier| modifier["type"] != CAVES_GATE);
    if placement.len() + 1 != before {
        return Err(format!("{} gates of the caves, not one", before - placement.len()));
    }
    fn own_type(v: &Value) -> Option<&str> {
        match v {
            Value::Object(o) => o.iter().find_map(|(k, v)| match v.as_str() {
                Some(id) if k == "type" && !id.starts_with("minecraft:") => Some(id),
                _ => own_type(v),
            }),
            Value::Array(a) => a.iter().find_map(own_type),
            _ => None,
        }
    }
    match own_type(&v) {
        Some(id) => Err(format!("the type {id} is not vanilla's")),
        None if !v["feature"].as_str().is_some_and(|id| id.starts_with("minecraft:")) => Err("the feature is not vanilla's".to_owned()),
        None => Ok(v),
    }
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

/// Whether a biome of the mod (its file name without `.json`) is one the mod's biome region puts in vanilla worlds.
pub fn in_the_region(biome: &str) -> bool {
    regions::habitats().iter().any(|habitat| habitat.id() == biome)
}

/// Gives a biome vanilla's cave and canyon carvers.
pub fn carve(biome: &mut Value) {
    biome["carvers"] = Value::Array(REGION_CARVERS.iter().map(|id| Value::String((*id).to_owned())).collect());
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
        let mut json = biome(&text, &mut out).map_err(|e| format!("{}: {e}", path.display()))?;
        if rel.strip_suffix(".json").is_some_and(in_the_region) {
            carve(&mut json);
            out.carved_biomes += 1;
        }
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
    for id in CAVE_FEATURES {
        let (_, name) = id.split_once(':').expect("an id with a namespace");
        let rel = format!("polishforests/worldgen/placed_feature/{name}.json");
        let path = generated.join(&rel);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let json = ungated(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        files.insert(format!("data/{rel}"), Source::Bytes(json_bytes(&json)))?;
    }
    for dir in BIOME_TAGS {
        let base = generated.join(dir);
        for rel in files::walk(&base)? {
            out.biome_tags += 1;
            let structure = rel.strip_prefix(HAS_STRUCTURE).and_then(|name| name.strip_suffix(".json"));
            if let Some(structure) = structure.filter(|s| stands_on_the_surface(s)) {
                let path = base.join(&rel);
                let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                let (json, dropped) = open_biomes_only(&text).map_err(|e| format!("{}: {e}", path.display()))?;
                if !dropped.is_empty() {
                    let left = json["values"].as_array().map_or(0, Vec::len);
                    out.structure_tags.push((structure.to_owned(), left, dropped.len()));
                    files.insert(format!("data/{dir}/{rel}"), Source::Bytes(json_bytes(&json)))?;
                    continue;
                }
            }
            files.insert(format!("data/{dir}/{rel}"), Source::Copy(base.join(&rel)))?;
        }
    }
    for (language, texts) in REGION_TEXTS {
        let path = format!("assets/polishforests/lang/{language}.json");
        let mut lang = files.read_json(&path)?;
        retext(&mut lang, &texts).map_err(|e| format!("{path}: {e}"))?;
        files.files.insert(path, Source::Bytes(json_bytes(&lang)));
        out.region_texts += texts.len();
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

    #[test]
    fn a_feature_of_the_caves_loses_its_gate_and_nothing_else() {
        let text = r#"{"feature": "minecraft:glow_lichen", "placement": [
            {"type": "polishforests:caves"},
            {"type": "minecraft:count", "count": {"type": "minecraft:uniform", "max_inclusive": 157, "min_inclusive": 104}},
            {"type": "minecraft:in_square"},
            {"type": "minecraft:biome"}
        ]}"#;
        let v = ungated(text).unwrap();
        let types: Vec<&str> = v["placement"].as_array().unwrap().iter().map(|m| m["type"].as_str().unwrap()).collect();
        assert_eq!(types, ["minecraft:count", "minecraft:in_square", "minecraft:biome"]);
        assert_eq!(v["feature"], "minecraft:glow_lichen");
        assert!(CAVE_FEATURES.iter().all(|id| keeps(id)));
        assert!(!keeps("polishforests:cave/underwater_magma"));
        // No gate, a type of the mod's own left, or a feature of the mod's own: not a file to pack.
        assert!(ungated(r#"{"feature": "minecraft:glow_lichen", "placement": [{"type": "minecraft:biome"}]}"#).is_err());
        let own = text.replace("minecraft:in_square", "polishforests:habitat");
        assert!(ungated(&own).unwrap_err().contains("polishforests:habitat"));
        assert!(ungated(&text.replace("minecraft:glow_lichen", "polishforests:lichen")).is_err());
    }

    #[test]
    fn the_command_texts_name_the_biome_region() {
        let mut lang: Value = serde_json::from_str(
            r#"{"polishforests.command.vanilla_here": "Biome: %s (Default + Polish Forests)",
                "polishforests.command.vanilla_absent": "%s does not grow in the world type Default + Polish Forests; its forests here: %s",
                "polishforests.command.here": "kept"}"#,
        )
        .unwrap();
        retext(&mut lang, &REGION_TEXTS[0].1).unwrap();
        assert_eq!(lang["polishforests.command.vanilla_here"], "Biome: %s (vanilla world with the Polish Forests biome region)");
        assert_eq!(lang["polishforests.command.here"], "kept");
        assert!(!lang.to_string().contains("Default + Polish Forests"));
        // The arguments of a text stay as many as Java gives it.
        for (_, texts) in REGION_TEXTS {
            assert_eq!(texts[0].1.matches("%s").count(), 1);
            assert_eq!(texts[1].1.matches("%s").count(), 2);
        }
        assert!(retext(&mut serde_json::json!({}), &REGION_TEXTS[0].1).is_err());
    }

    #[test]
    fn the_biomes_of_the_region_get_vanillas_carvers() {
        assert!(in_the_region("oak_hornbeam_forest") && in_the_region("alder_carr") && in_the_region("montane_spruce_forest"));
        assert!(!in_the_region("hay_meadow") && !in_the_region("bog_woodland") && !in_the_region("forest"));
        let mut v: Value = serde_json::from_str(r#"{"carvers": [], "features": []}"#).unwrap();
        carve(&mut v);
        assert_eq!(v["carvers"], serde_json::json!(["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"]));
    }

    #[test]
    fn surface_structures_keep_only_the_open_biomes() {
        let text = r##"{"values": ["polishforests:hay_meadow", "polishforests:oak_hornbeam_forest", "polishforests:heath",
            "polishforests:alder_carr", "polishforests:dwarf_pine_scrub", "#minecraft:is_ocean"]}"##;
        let (v, dropped) = open_biomes_only(text).unwrap();
        let left: Vec<&str> = v["values"].as_array().unwrap().iter().map(|e| e.as_str().unwrap()).collect();
        assert_eq!(left, ["polishforests:hay_meadow", "polishforests:heath", "#minecraft:is_ocean"]);
        assert_eq!(dropped.len(), 3);
        assert!(stands_on_the_surface("village_plains") && stands_on_the_surface("trail_ruins"));
        assert!(!stands_on_the_surface("mineshaft") && !stands_on_the_surface("trial_chambers"));
        assert!(tree_covered("polishforests:montane_spruce_forest") && tree_covered("polishforests:bog_woodland"));
        assert!(!tree_covered("polishforests:arable_land") && !tree_covered("minecraft:forest"));
    }
}
