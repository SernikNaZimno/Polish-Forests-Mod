//! The files of the mod (paths inside the `.hmod`: `assets/...`, `data/...`) and where each comes from, plus the copy
//! plan from the repository: what is carried over from `src/main/generated` and `src/main/resources`, and what is
//! skipped and why.
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where a file of the mod comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// A file of the repository, copied as it is.
    Copy(PathBuf),
    /// Written by the generator.
    Bytes(Vec<u8>),
}

/// The mod's content files by path, sorted (the order Horizon lists and packs them in).
#[derive(Clone, Debug, Default)]
pub struct ModFiles {
    pub files: BTreeMap<String, Source>,
}

impl ModFiles {
    /// Adds a file; a path that is already there is an error (two inputs for one file).
    pub fn insert(&mut self, path: String, source: Source) -> Result<(), String> {
        if let Some(old) = self.files.get(&path) {
            return Err(format!("{path}: two sources ({old:?} and {source:?})"));
        }
        self.files.insert(path, source);
        Ok(())
    }

    pub fn contains(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    pub fn read(&self, path: &str) -> Result<Cow<'_, [u8]>, String> {
        match self.files.get(path) {
            Some(Source::Bytes(b)) => Ok(Cow::Borrowed(b)),
            Some(Source::Copy(p)) => std::fs::read(p).map(Cow::Owned).map_err(|e| format!("{}: {e}", p.display())),
            None => Err(format!("{path}: not in the mod")),
        }
    }

    pub fn read_json(&self, path: &str) -> Result<serde_json::Value, String> {
        serde_json::from_slice(&self.read(path)?).map_err(|e| format!("{path}: {e}"))
    }

    /// The paths under a prefix (`assets/polishforests/blockstates/`).
    pub fn under<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a String> + 'a {
        self.files.range(prefix.to_string()..).map(|(k, _)| k).take_while(move |k| k.starts_with(prefix))
    }

    pub fn count_under(&self, prefix: &str, suffix: &str) -> usize {
        self.under(prefix).filter(|p| p.ends_with(suffix)).count()
    }
}

/// A directory of the repository the mod skips, and why (for the report).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skipped {
    pub path: String,
    pub files: usize,
    pub reason: &'static str,
}

/// One copy rule: a directory or file of the repository (relative to `src/main/<root>`), where it goes in the mod.
struct Rule {
    from: &'static str,
    to: &'static str,
}

/// What is carried over, per input root.
const COPY: &[(&str, &[Rule])] = &[
    (
        "generated",
        &[
            Rule { from: "assets/polishforests/blockstates", to: "assets/polishforests/blockstates" },
            Rule { from: "assets/polishforests/models", to: "assets/polishforests/models" },
            Rule { from: "assets/polishforests/items", to: "assets/polishforests/items" },
            Rule { from: "assets/polishforests/lang", to: "assets/polishforests/lang" },
            Rule { from: "data/polishforests/loot_table", to: "data/polishforests/loot_table" },
            Rule { from: "data/polishforests/recipe", to: "data/polishforests/recipe" },
            Rule { from: "data/polishforests/advancement", to: "data/polishforests/advancement" },
            Rule { from: "data/polishforests/tags/block", to: "data/polishforests/tags/block" },
            Rule { from: "data/polishforests/tags/item", to: "data/polishforests/tags/item" },
            Rule { from: "data/minecraft/tags/block", to: "data/minecraft/tags/block" },
            Rule { from: "data/minecraft/tags/item", to: "data/minecraft/tags/item" },
        ],
    ),
    (
        "resources",
        &[
            Rule { from: "assets/polishforests/textures/block", to: "assets/polishforests/textures/block" },
            Rule { from: "assets/polishforests/textures/item", to: "assets/polishforests/textures/item" },
            // The fauna's textures (stage R7-2): the atlas sprites `polishforests:entity/<species>/<variant>` the native
            // mod draws its animals with (`native_draw_cube`).
            Rule { from: "assets/polishforests/textures/entity", to: "assets/polishforests/textures/entity" },
            Rule { from: "assets/polishforests/sounds.json", to: "assets/polishforests/sounds.json" },
            Rule { from: "assets/polishforests/sounds", to: "assets/polishforests/sounds" },
            Rule { from: "assets/polishforests/lang", to: "assets/polishforests/lang" },
        ],
    ),
];

/// What is not carried over, with the reason. Every file of the two input roots is either copied or listed here, so a
/// new kind of file is noticed (it fails the build until a rule says what to do with it).
const SKIP: &[(&str, &str, &str)] = &[
    ("generated", "data/polishforests/worldgen", "worldgen features of the Java generator (custom feature types; stage R5, native mod)"),
    ("generated", "data/polishforests/tags/worldgen", "biome tags of the mod's biomes, which content mods cannot add (docs/modpacks.md: \"Mod biomes, noise and density functions are not carried yet\")"),
    ("generated", "data/minecraft/tags/worldgen", "biome and feature tags naming the mod's biomes (stage R5)"),
    ("generated", "data/sereneseasons", "Serene Seasons compatibility (a Java mod; another namespace, which the content fence refuses)"),
    ("resources", "data/polishforests/worldgen", "world presets and biomes of the Java generator (stage R5)"),
    ("resources", "data/polishforests/dimension_type", "dimension types of the world presets (stage R5)"),
    ("resources", "data/polishforests/frog_variant", "frog variant of the mod's fauna (stage R7)"),
    ("resources", "data/minecraft/tags/worldgen", "world preset tag (stage R5/R8)"),
    ("resources", "assets/minecraft/atlases", "atlas sources polishforests:derived_planks / derived_wood are Java client code (textures derived from vanilla's at load); Horizon would not know the source types"),
    ("resources", "assets/polishforests/geckolib", "GeckoLib entity models and animations of the fauna: the native mod embeds them (pf-horizon-place fauna::geo, stage R7-2)"),
    ("resources", "assets/polishforests/particles", "particle definition of the polishforests:ant particle type, registered in Java (native mod)"),
    ("resources", "assets/polishforests/icon.png", "Fabric mod icon (fabric.mod.json), not content"),
    ("resources", "assets/polishforests/icon_16.png", "Fabric mod icon"),
    ("resources", "assets/polishforests/icon_32.png", "Fabric mod icon"),
    ("resources", "assets/polishforests/icon_64.png", "Fabric mod icon"),
    ("resources", "assets/polishforests/icon_128.png", "Fabric mod icon"),
    ("resources", "fabric.mod.json", "Fabric metadata (read for the manifest)"),
    ("resources", "polishforests.mixins.json", "Fabric mixins (Java code)"),
    ("resources", "polishforests.compat.mixins.json", "Fabric mixins (Java code)"),
];

/// The relative paths of the files under `dir`, with `/`, sorted.
pub fn walk(dir: &Path) -> Result<Vec<String>, String> {
    fn go(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
        let read = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in read {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_dir() {
                go(root, &path, out)?;
            } else if kind.is_file() {
                let rel = path.strip_prefix(root).map_err(|e| e.to_string())?;
                let parts: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
                out.push(parts.join("/"));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    if dir.exists() {
        go(dir, dir, &mut out)?;
    }
    out.sort();
    Ok(out)
}

fn under(path: &str, prefix: &str) -> bool {
    path == prefix || path.starts_with(&format!("{prefix}/"))
}

/// Collects the copied files of `<repo>/src/main/{generated,resources}` into `files`; returns the skipped groups.
/// A file no rule covers is an error.
pub fn collect(repo: &Path, files: &mut ModFiles) -> Result<Vec<Skipped>, String> {
    let mut skipped: Vec<Skipped> = Vec::new();
    let mut unknown = Vec::new();
    for (root, rules) in COPY {
        let base = repo.join("src/main").join(root);
        if !base.is_dir() {
            return Err(format!("{}: missing (is --repo the mod's root?)", base.display()));
        }
        for rel in walk(&base)? {
            if let Some(rule) = rules.iter().find(|r| under(&rel, r.from)) {
                let dest = format!("{}{}", rule.to, &rel[rule.from.len()..]);
                files.insert(dest, Source::Copy(base.join(&rel)))?;
                continue;
            }
            if let Some((_, prefix, reason)) = SKIP.iter().find(|(r, p, _)| r == root && under(&rel, p)) {
                let key = format!("src/main/{root}/{prefix}");
                match skipped.iter_mut().find(|s| s.path == key) {
                    Some(s) => s.files += 1,
                    None => skipped.push(Skipped { path: key, files: 1, reason }),
                }
                continue;
            }
            unknown.push(format!("src/main/{root}/{rel}"));
        }
    }
    if !unknown.is_empty() {
        return Err(format!(
            "{} input files have no copy or skip rule (pf-content files.rs): {}",
            unknown.len(),
            unknown.iter().take(10).cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    Ok(skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_files_refuse_two_sources_and_list_by_prefix() {
        let mut f = ModFiles::default();
        f.insert("assets/polishforests/blockstates/a.json".into(), Source::Bytes(b"{}".to_vec())).unwrap();
        f.insert("assets/polishforests/blockstates/b.json".into(), Source::Bytes(b"{}".to_vec())).unwrap();
        f.insert("assets/polishforests/models/block/a.json".into(), Source::Bytes(b"{}".to_vec())).unwrap();
        assert!(f.insert("assets/polishforests/blockstates/a.json".into(), Source::Bytes(vec![])).is_err());
        assert_eq!(f.count_under("assets/polishforests/blockstates/", ".json"), 2);
        assert_eq!(f.read_json("assets/polishforests/blockstates/b.json").unwrap(), serde_json::json!({}));
        assert!(f.read("data/x").is_err());
    }

    #[test]
    fn rules_match_whole_path_parts() {
        assert!(under("assets/polishforests/sounds/a.ogg", "assets/polishforests/sounds"));
        assert!(under("assets/polishforests/sounds.json", "assets/polishforests/sounds.json"));
        assert!(!under("assets/polishforests/sounds.json", "assets/polishforests/sounds"));
    }

    #[test]
    fn the_fauna_textures_are_carried_and_their_models_are_not() {
        let rules = COPY.iter().find(|(root, _)| *root == "resources").unwrap().1;
        assert!(rules.iter().any(|r| r.from == "assets/polishforests/textures/entity" && r.to == r.from));
        assert!(SKIP.iter().any(|(root, p, _)| *root == "resources" && *p == "assets/polishforests/geckolib"));
        assert!(!SKIP.iter().any(|(_, p, _)| p.contains("textures/entity")));
    }

    #[test]
    fn every_copy_rule_lands_in_an_allowed_namespace() {
        for (_, rules) in COPY {
            for r in *rules {
                assert!(r.to.starts_with("assets/polishforests/") || r.to.starts_with("data/polishforests/") || r.to.starts_with("data/minecraft/tags/"), "{}", r.to);
            }
        }
    }
}
