//! Builds the content mod from the real repository into a temporary directory and checks the counts, the validation
//! and the `.hmod`. With the vanilla 26.3 client jar from the Gradle cache (Loom) present, vanilla references and the
//! template table are checked against its file names too; without it those parts are skipped. With the jar, one more
//! build derives the wood set textures from it (decision D-RH4) into a temporary directory, checks them and removes them:
//! nothing derived is kept or written into the repository.
use pf_content::build::{Options, build};
use pf_content::mapping::TEMPLATES;
use pf_content::report;
use pf_content::validate::{VanillaIndex, check_path};
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn vanilla_jar() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    let jar = PathBuf::from(home).join(".gradle/caches/fabric-loom/26.3/minecraft-client.jar");
    jar.is_file().then_some(jar)
}

/// The constants of a Java enum file: the lines `\tNAME(` of its body.
fn enum_constants(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix('\t'))
        .filter_map(|line| line.split_once('(').map(|(name, _)| name))
        .filter(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        .collect()
}

/// The map colours of the wood are Java's: the tables of `mapping` against `TreeTrunk.java`, `StrippedTrunk.java` and
/// `WoodSet.java`, row by row and in the enums' order.
#[test]
fn the_wood_map_colors_are_javas() {
    use pf_content::mapping::{TRUNK_BARE, TRUNK_BARK, WOOD_SET_TRUNKS};
    let java = |name: &str| std::fs::read_to_string(repo().join("src/main/java/pl/polishforests/block").join(name)).unwrap();
    let color_after = |text: &str, start: &str| -> String {
        let at = text.find(start).unwrap_or_else(|| panic!("missing {start}"));
        let rest = &text[at + start.len()..];
        let rest = &rest[rest.find("MapColor.").expect("a map colour") + "MapColor.".len()..];
        rest.chars().take_while(|c| c.is_ascii_uppercase() || *c == '_').collect()
    };
    let trunks = java("TreeTrunk.java");
    assert_eq!(enum_constants(&trunks), TRUNK_BARK.iter().map(|(name, _, _)| *name).collect::<Vec<_>>());
    for (name, id, color) in TRUNK_BARK {
        assert_eq!(color_after(&trunks, &format!("\t{name}(\"{id}\", ")), *color, "{name}");
    }
    let stripped = java("StrippedTrunk.java");
    assert_eq!(enum_constants(&stripped), TRUNK_BARE.iter().map(|(name, _)| *name).collect::<Vec<_>>());
    for (name, color) in TRUNK_BARE {
        assert_eq!(color_after(&stripped, &format!("\t{name}(TreeTrunk.{name}, ")), *color, "{name}");
    }
    let sets = java("WoodSet.java");
    assert_eq!(enum_constants(&sets), WOOD_SET_TRUNKS.iter().map(|(_, name)| *name).collect::<Vec<_>>());
    for (prefix, name) in WOOD_SET_TRUNKS {
        let row = format!("\t{name}(\"{prefix}\", TreeTrunk.{name}, StrippedTrunk.{name}, ");
        assert!(sets.contains(&row), "{row}");
    }
}

fn count_files(dir: &Path, suffix: &str) -> usize {
    pf_content::files::walk(dir).unwrap().iter().filter(|p| p.ends_with(suffix)).count()
}

#[test]
fn builds_the_mod_from_the_repository() {
    let out = std::env::temp_dir().join(format!("pf-content-it-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let opts = Options { repo: repo(), out: out.clone(), vanilla_jar: vanilla_jar(), vanilla_assets: None, derive_textures: false, no_pack: false, native: false };
    let built = build(&opts).unwrap_or_else(|e| panic!("build failed: {e}"));
    assert!(built.findings.errors.is_empty(), "{:?}", built.findings.errors);

    let gen_assets = repo().join("src/main/generated/assets/polishforests");
    let res_assets = repo().join("src/main/resources/assets/polishforests");
    let c = report::counts(&built.files);
    // Pinned to the 1.0 registry (src/test/resources/registry_snapshot.txt): update when it grows.
    assert_eq!(c.blockstates, 450);
    assert_eq!(c.block_declarations, 450);
    assert_eq!(built.blocks.len(), 450);
    assert_eq!(built.blocks.iter().filter(|b| b.item).count(), 398);
    // Everything of the inputs that is carried over.
    assert_eq!(c.blockstates, count_files(&gen_assets.join("blockstates"), ".json"));
    assert_eq!(c.block_models, count_files(&gen_assets.join("models/block"), ".json"));
    assert_eq!(c.item_models, count_files(&gen_assets.join("models/item"), ".json"));
    assert_eq!(
        c.textures,
        count_files(&res_assets.join("textures/block"), ".png")
            + count_files(&res_assets.join("textures/item"), ".png")
            + count_files(&res_assets.join("textures/entity"), ".png")
    );
    assert_eq!(c.sounds, count_files(&res_assets.join("sounds"), ".ogg"));
    assert_eq!(c.recipes, count_files(&repo().join("src/main/generated/data/polishforests/recipe"), ".json"));
    assert_eq!(c.lang, 2);
    // 420 tables of the datagen and one for each of the 30 wall signs.
    assert_eq!(c.loot_tables, 450);
    assert_eq!(built.generated_loot.len(), 30);
    // Bilberries, the 30 boats and the 4 spawn eggs (plain items the native mod gives their use).
    assert_eq!(c.item_declarations, 35);
    assert_eq!(c.item_definitions, count_files(&gen_assets.join("items"), ".json"));
    // The door, trapdoor, sign, hanging sign and shelf textures and the door, sign, hanging sign, boat and chest boat
    // item textures of each of the 15 wood sets are derived in the Java client.
    assert_eq!(built.findings.derived_missing.len(), 15 * 11);
    assert!(built.derivation.is_none());
    assert!(!built.manifest.local_only);
    assert!(!out.join(pf_content::derived::NOTICE_FILE).exists());
    assert_eq!(built.wood_sets.len(), 15);

    // The folder and the archive.
    assert!(built.mod_dir.join("horizon-mod.toml").is_file());
    assert!(built.mod_dir.join("data/polishforests/horizon/block/oak_leaves.json").is_file());
    let hmod = built.hmod.clone().expect("an .hmod");
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&hmod).unwrap()).unwrap();
    assert_eq!(zip.len(), built.files.files.len() + 1);
    let mut manifest = String::new();
    zip.by_index(0).unwrap().read_to_string(&mut manifest).unwrap();
    assert!(manifest.contains("id = \"polishforests\""));
    assert!(manifest.contains("api = \"0.2\""));
    assert!(manifest.contains("capabilities = [\"registries\"]"));
    assert!(manifest.contains("version = \"0.1.0\""));
    for i in 1..zip.len() {
        let name = zip.by_index(i).unwrap().name().to_string();
        assert!(check_path(&name), "{name}");
    }
    let leaves: serde_json::Value = {
        let mut s = String::new();
        zip.by_name("data/polishforests/horizon/block/oak_leaves.json").unwrap().read_to_string(&mut s).unwrap();
        serde_json::from_str(&s).unwrap()
    };
    assert_eq!(leaves["template"], "minecraft:oak_leaves");
    assert!(leaves["state_properties"]["phase"].is_object());

    // A second build into the same directory replaces the first.
    let again = build(&opts).unwrap();
    assert_eq!(std::fs::read(&hmod).unwrap(), std::fs::read(again.hmod.unwrap()).unwrap());
    let _ = std::fs::remove_dir_all(&out);
}

/// With the player's own client jar: every placeable wood set texture is derived into the (temporary) output, the
/// models' derived textures are all there, the sign blocks name their editor backgrounds, and the output is marked
/// local only. The derived files are removed at the end.
#[test]
fn derives_the_wood_textures_from_the_local_jar() {
    let Some(jar) = vanilla_jar() else {
        eprintln!("no vanilla 26.3 client jar in the Gradle cache: skipped");
        return;
    };
    /// Removes the output however the test ends.
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let out = std::env::temp_dir().join(format!("pf-content-derive-it-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let _cleanup = Cleanup(out.clone());
    let opts = Options { repo: repo(), out: out.clone(), vanilla_jar: Some(jar), vanilla_assets: None, derive_textures: true, no_pack: false, native: false };
    let built = build(&opts).unwrap_or_else(|e| panic!("build failed: {e}"));
    {
        assert!(built.findings.errors.is_empty(), "{:?}", built.findings.errors);
        assert_eq!(built.findings.derived_missing.len(), 0, "{:?}", built.findings.derived_missing);
        let d = built.derivation.as_ref().expect("derived");
        use pf_content::derived::Outcome;
        assert_eq!(d.textures.len(), 15 * 15);
        // 6 block, 5 item and 2 screen textures per set; the 2 boat entity textures per set have no place.
        assert_eq!(d.derived().count(), 15 * 13);
        assert_eq!(d.textures.iter().filter(|t| matches!(t.outcome, Outcome::Unplaceable(_))).count(), 15 * 2);
        for t in d.derived() {
            let dest = t.dest.as_ref().unwrap();
            assert!(built.files.contains(dest), "{dest}");
            assert!(built.mod_dir.join(dest).is_file(), "{dest}");
        }
        assert!(built.manifest.local_only);
        assert!(std::fs::read_to_string(built.mod_dir.join("horizon-mod.toml")).unwrap().contains("LOCAL ONLY"));
        assert!(out.join(pf_content::derived::NOTICE_FILE).is_file());
        assert!(std::fs::read_to_string(&built.report).unwrap().contains("**LOCAL ONLY.**"));
        let sign = built.blocks.iter().find(|b| b.id == "ash_wall_hanging_sign").unwrap();
        assert_eq!(sign.json["wood_type"], "polishforests:ash");
    }
}

/// Deriving refuses an output inside the repository other than its ignored rust/target.
#[test]
fn derived_textures_never_go_into_the_repository() {
    let opts = Options {
        repo: repo(),
        out: repo().join("rust/pf-content-derived-test"),
        vanilla_jar: None,
        vanilla_assets: Some(repo().join("rust/no-such-folder")),
        derive_textures: true,
        no_pack: true,
        native: false,
    };
    let e = build(&opts).unwrap_err();
    assert!(e.contains("outside the repository"), "{e}");
    assert!(!repo().join("rust/pf-content-derived-test").exists());
}

/// The hand-written template table names every property the vanilla blockstate of the template uses.
#[test]
fn template_properties_cover_the_vanilla_blockstates() {
    let Some(jar) = vanilla_jar() else {
        eprintln!("no vanilla 26.3 client jar in the Gradle cache: skipped");
        return;
    };
    let index = VanillaIndex::from_jar(&jar).unwrap();
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&jar).unwrap()).unwrap();
    for t in TEMPLATES {
        let path = format!("assets/minecraft/blockstates/{}.json", t.block.trim_start_matches("minecraft:"));
        assert!(index.has(&path), "{}", t.block);
        let mut text = String::new();
        zip.by_name(&path).unwrap().read_to_string(&mut text).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut used = BTreeSet::new();
        if let Some(variants) = v["variants"].as_object() {
            for key in variants.keys() {
                for kv in key.split(',').filter(|s| !s.is_empty()) {
                    used.insert(kv.split('=').next().unwrap().to_string());
                }
            }
        }
        fn when(v: &serde_json::Value, used: &mut BTreeSet<String>) {
            if let Some(o) = v.as_object() {
                for (k, x) in o {
                    if k == "OR" || k == "AND" {
                        x.as_array().into_iter().flatten().for_each(|y| when(y, used));
                    } else {
                        used.insert(k.clone());
                    }
                }
            }
        }
        for part in v["multipart"].as_array().into_iter().flatten() {
            when(&part["when"], &mut used);
        }
        let table: BTreeSet<String> = t.properties.iter().map(|(n, _)| n.to_string()).collect();
        assert!(used.is_subset(&table), "{}: vanilla blockstate uses {used:?}, the table has {table:?}", t.block);
    }
}

/// The whole native mod (stage R9): the folder Horizon's launcher builds from. World presets, the 38 biomes with only
/// placeable features, their tags, the `[native]` manifest and one crate's source with nothing pointing outside it.
#[test]
fn builds_the_native_mod_folder() {
    let out = std::env::temp_dir().join(format!("pf-content-native-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let opts = Options { repo: repo(), out: out.clone(), vanilla_jar: None, vanilla_assets: None, derive_textures: false, no_pack: false, native: true };
    let built = build(&opts).unwrap();
    assert!(built.hmod.is_none(), "a native mod is built by the launcher from the folder");
    let dir = &built.mod_dir;
    let text = |rel: &str| std::fs::read_to_string(dir.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));

    let manifest = text("horizon-mod.toml");
    assert!(manifest.contains("\n[native]\ngame = \"26.3\"\n"), "{manifest}");
    let cargo = text("Cargo.toml");
    assert!(cargo.contains("horizon-mod-api = { path = \".horizon/sdk/api/crates/horizon-mod-api\" }"));
    assert_eq!(cargo.matches("path =").count(), 1, "the API is the only dependency");

    let w = built.worldgen.as_ref().unwrap();
    assert_eq!((w.presets, w.biomes), (2, 38));
    assert!(w.biome_tags > 0);
    assert!(w.kept_features.iter().all(|f| pf_content::worldgen::keeps(f)));
    assert!(w.kept_features.contains("polishforests:deep_lava_lake") && w.kept_features.contains("minecraft:ore_iron_middle"), "{:?}", w.kept_features);
    assert!(w.dropped_features.contains("minecraft:freeze_top_layer"));
    assert!(w.dropped_features.iter().all(|f| f.starts_with("polishforests:") || f == "minecraft:freeze_top_layer"));
    for preset in ["poland", "poland_gameplay"] {
        let v: serde_json::Value = serde_json::from_str(&text(&format!("data/polishforests/worldgen/world_preset/{preset}.json"))).unwrap();
        let stem = &v["dimensions"]["minecraft:overworld"];
        assert_eq!(stem["generator"]["type"], format!("polishforests:{preset}"));
        assert_eq!(stem["generator"]["biome_source"]["type"], format!("polishforests:{preset}"));
        assert!(stem["type"].is_object() && stem["generator"]["settings"].is_object(), "dimension type and noise settings inline");
    }
    let tag: serde_json::Value = serde_json::from_str(&text("data/minecraft/tags/worldgen/world_preset/normal.json")).unwrap();
    assert_eq!(tag["values"].as_array().unwrap().len(), 2);
    // The structures that stand on the surface start only in the open biomes (no way to clear trees under them).
    // The commands name the biome region where Java names its world type; every other text is Java's.
    assert_eq!(w.region_texts, 4);
    for language in ["en_us", "pl_pl"] {
        let lang: serde_json::Value = serde_json::from_str(&text(&format!("assets/polishforests/lang/{language}.json"))).unwrap();
        let lang = lang.as_object().unwrap();
        for (key, line) in lang.iter().filter(|(key, _)| key.starts_with("polishforests.command.")) {
            let line = line.as_str().unwrap();
            assert!(!line.contains("Default + Polish Forests") && !line.contains("Domyślny + polskie lasy"), "{key}: {line}");
        }
        assert!(lang.len() > 600 && lang.contains_key("block.polishforests.ash_log"), "{language}: {} keys", lang.len());
    }
    // The habitat biomes of the mod's biome region carry vanilla's carvers; the other biomes none.
    assert_eq!(w.carved_biomes, 8);
    let carved: serde_json::Value = serde_json::from_str(&text("data/polishforests/worldgen/biome/lowland_beech_forest.json")).unwrap();
    assert_eq!(carved["carvers"], serde_json::json!(["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"]));
    let open: serde_json::Value = serde_json::from_str(&text("data/polishforests/worldgen/biome/hay_meadow.json")).unwrap();
    assert_eq!(open["carvers"], serde_json::json!([]));
    let village: serde_json::Value = serde_json::from_str(&text("data/minecraft/tags/worldgen/biome/has_structure/village_plains.json")).unwrap();
    let village: Vec<&str> = village["values"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(village, ["polishforests:hay_meadow", "polishforests:arable_land", "polishforests:heath"]);
    let shafts: serde_json::Value = serde_json::from_str(&text("data/minecraft/tags/worldgen/biome/has_structure/trial_chambers.json")).unwrap();
    assert_eq!(shafts["values"].as_array().unwrap().len(), 38, "an underground structure keeps every biome");
    assert!(w.structure_tags.iter().any(|(tag, left, out)| tag == "village_taiga" && *left == 0 && *out == 7), "{:?}", w.structure_tags);
    // Only vanilla-typed placed features ship: the game refuses a level whose data it cannot decode.
    assert_eq!(count_files(&dir.join("data/polishforests/worldgen/placed_feature"), ".json"), 4);
    // The features of the caves go without the gate of the Java mod, which Horizon could not decode.
    for id in pf_content::worldgen::CAVE_FEATURES {
        let name = id.strip_prefix("polishforests:").unwrap();
        let packed = text(&format!("data/polishforests/worldgen/placed_feature/{name}.json"));
        assert!(!packed.contains("polishforests:"), "{name}: {packed}");
        let v: serde_json::Value = serde_json::from_str(&packed).unwrap();
        assert!(v["placement"].as_array().unwrap().len() >= 4, "{name}: the other modifiers stay");
    }
    let beech: serde_json::Value = serde_json::from_str(&text("data/polishforests/worldgen/biome/lowland_beech_forest.json")).unwrap();
    let listed = |id: &str| beech["features"].as_array().unwrap().iter().flat_map(|s| s.as_array().unwrap()).any(|f| f == id);
    assert!(pf_content::worldgen::CAVE_FEATURES.iter().all(|id| listed(id)), "the biomes keep the features of the caves");
    assert!(!dir.join("data/polishforests/worldgen/feature").exists());
    assert!(!dir.join("data/polishforests/worldgen/configured_feature").exists());
    // The biomes name only features that are vanilla's or shipped.
    for rel in pf_content::files::walk(&dir.join("data/polishforests/worldgen/biome")).unwrap() {
        let v: serde_json::Value = serde_json::from_str(&text(&format!("data/polishforests/worldgen/biome/{rel}"))).unwrap();
        assert_eq!(v["features"].as_array().unwrap().len(), 11, "{rel}: every decoration step stays");
        for f in v["features"].as_array().unwrap().iter().flat_map(|s| s.as_array().unwrap()) {
            assert!(pf_content::worldgen::keeps(f.as_str().unwrap()), "{rel}: {f}");
        }
    }

    // The source: one crate, the pure crates as modules, no file read at compile time, nothing but Rust and TOML.
    let src = pf_content::files::walk(&dir.join("src")).unwrap();
    assert!(src.iter().all(|p| p.ends_with(".rs")), "only Rust files under src/");
    assert!(src.contains(&"lib.rs".to_string()) && src.contains(&"pf_core/mod.rs".to_string()) && src.contains(&"place/mod.rs".to_string()));
    let lib = text("src/lib.rs");
    assert!(lib.contains("mod pf_core;") && lib.contains("mod place;") && !lib.contains("extern crate"));
    assert!(lib.contains("#[mod_api::horizon_mod]"));
    assert_eq!(built.native_files, src.len() + 1);
    for rel in &src {
        let t = text(&format!("src/{rel}"));
        assert!(!t.contains("include_str!(") && !t.contains("include_bytes!("), "{rel}: reads a file at compile time");
        assert!(!t.contains("forbid(unsafe_code)"), "{rel}");
        for line in t.lines().filter(|l| l.starts_with("use ")) {
            assert!(
                !line.starts_with("use pf_core") && !line.starts_with("use serde_json") && !line.starts_with("use pf_horizon_place"),
                "{rel}: {line}"
            );
        }
    }
    assert!(!dir.join("tests").exists() && !dir.join("build.rs").exists());
    let _ = std::fs::remove_dir_all(&out);
}

/// Horizon refuses a mod that asks for a block the game does not have. The names the native mod asks for at
/// registration are the mod's own blocks, which the same package declares, and vanilla blocks, checked here against
/// the block state files of the vanilla 26.3 client jar when it is present.
#[test]
fn the_blocks_the_native_mod_asks_for_exist() {
    let out = std::env::temp_dir().join(format!("pf-content-names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let opts = Options { repo: repo(), out: out.clone(), vanilla_jar: None, vanilla_assets: None, derive_textures: false, no_pack: true, native: false };
    let built = build(&opts).unwrap();
    let declared: BTreeSet<String> = built.blocks.iter().map(|b| format!("polishforests:{}", b.id)).collect();
    let _ = std::fs::remove_dir_all(&out);
    let asked = pf_horizon_place::blocks::registration_names();
    assert_eq!(asked.iter().collect::<BTreeSet<_>>().len(), asked.len(), "each name once");
    let vanilla = vanilla_jar().map(|jar| VanillaIndex::from_jar(&jar).unwrap());
    let mut vanilla_names = 0;
    for name in &asked {
        match name.split_once(':') {
            Some(("polishforests", _)) => assert!(declared.contains(name), "{name}: not declared by the content"),
            Some(("minecraft", path)) => {
                vanilla_names += 1;
                if let Some(index) = &vanilla {
                    assert!(index.has(&format!("assets/minecraft/blockstates/{path}.json")), "{name}: not a vanilla 26.3 block");
                }
            }
            _ => panic!("{name}: unexpected namespace"),
        }
    }
    assert!(vanilla_names > 10 && declared.iter().all(|d| asked.contains(d)), "every own block is asked for");
}
