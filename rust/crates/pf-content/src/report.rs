//! The build report (`pf-content-report.md` beside the mod): counts, the template mapping with the gaps the native mod
//! must fill, what was skipped and why, and the validation findings.
use crate::build::Built;
use crate::declare::ItemDecl;
use crate::derived::{self, Outcome};
use crate::files::ModFiles;
use crate::mapping::{Kind, TEMPLATES};
use crate::registry::NAMESPACE;
use std::collections::BTreeMap;
use std::fmt::Write;

/// Counts of the mod's files by kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub block_declarations: usize,
    pub item_declarations: usize,
    pub blockstates: usize,
    pub block_models: usize,
    pub item_models: usize,
    pub item_definitions: usize,
    pub textures: usize,
    pub texture_metas: usize,
    pub sounds: usize,
    pub sound_events: usize,
    pub loot_tables: usize,
    pub recipes: usize,
    pub advancements: usize,
    pub tags: usize,
    pub lang: usize,
    pub total_files: usize,
}

pub fn counts(files: &ModFiles) -> Counts {
    let ns = NAMESPACE;
    let events = files
        .read_json(&format!("assets/{ns}/sounds.json"))
        .ok()
        .and_then(|v| v.as_object().map(|o| o.len()))
        .unwrap_or(0);
    Counts {
        block_declarations: files.count_under(&format!("data/{ns}/horizon/block/"), ".json"),
        item_declarations: files.count_under(&format!("data/{ns}/horizon/item/"), ".json"),
        blockstates: files.count_under(&format!("assets/{ns}/blockstates/"), ".json"),
        block_models: files.count_under(&format!("assets/{ns}/models/block/"), ".json"),
        item_models: files.count_under(&format!("assets/{ns}/models/item/"), ".json"),
        item_definitions: files.count_under(&format!("assets/{ns}/items/"), ".json"),
        textures: files.count_under(&format!("assets/{ns}/textures/"), ".png"),
        texture_metas: files.count_under(&format!("assets/{ns}/textures/"), ".mcmeta"),
        sounds: files.count_under(&format!("assets/{ns}/sounds/"), ".ogg"),
        sound_events: events,
        loot_tables: files.count_under(&format!("data/{ns}/loot_table/"), ".json"),
        recipes: files.count_under(&format!("data/{ns}/recipe/"), ".json"),
        advancements: files.count_under(&format!("data/{ns}/advancement/"), ".json"),
        tags: files.count_under(&format!("data/{ns}/tags/"), ".json") + files.count_under("data/minecraft/tags/", ".json"),
        lang: files.count_under(&format!("assets/{ns}/lang/"), ".json"),
        total_files: files.files.len() + 1,
    }
}

/// The section on the wood set textures the Java client derives from vanilla's (decision D-RH4).
fn derived_section(s: &mut String, b: &Built) {
    let parts = b.wood_sets.len() * crate::wood::Part::ALL.len();
    let _ = writeln!(s, "\n## Textures derived from vanilla's ({} wood sets x 15 parts = {parts})\n", b.wood_sets.len());
    let _ = writeln!(
        s,
        "The Java client derives the door, trapdoor, sign, hanging sign and shelf textures, the door, sign, hanging sign, boat and chest boat item textures, the sign editor backgrounds and the boat entity textures of every wood set at resource load from the player's vanilla textures (`DerivedWoodSource`, `DerivedSignScreens`, `WoodPartTexture`: no pixel of vanilla in the mod). Horizon cannot run that code. `pf-content build --vanilla-jar <your client jar>` (or `--vanilla-assets <your prepared resources>`) derives them on this machine with the Rust port (`wood.rs`, bit for bit the Java results) into this local output only (decision D-RH4).\n"
    );
    match &b.derivation {
        None => {
            let _ = writeln!(
                s,
                "Not derived in this build (no `--vanilla-jar`/`--vanilla-assets`, or `--no-derive`): the models name {} textures that are not in the mod, and Horizon draws its missing texture for them; the sign editors show the template's oak background. Missing model textures:\n",
                b.findings.derived_missing.len()
            );
            for t in &b.findings.derived_missing {
                let _ = writeln!(s, "- `{t}`");
            }
        }
        Some(d) => {
            let count = |f: fn(&Outcome) -> bool| d.textures.iter().filter(|t| f(&t.outcome)).count();
            let _ = writeln!(
                s,
                "Derived from your {}: {} placed, {} already in the mod, {} missing or failed, {} not placeable. Model textures still missing: {}.\n",
                d.source.describe(),
                count(|o| matches!(o, Outcome::Derived { .. })),
                count(|o| matches!(o, Outcome::OwnFile)),
                count(|o| matches!(o, Outcome::Missing(_) | Outcome::Failed(_))),
                count(|o| matches!(o, Outcome::Unplaceable(_))),
                b.findings.derived_missing.len()
            );
            for t in &b.findings.derived_missing {
                let _ = writeln!(s, "- still missing: `{t}`");
            }
            let _ = writeln!(s, "| Set | Part | From (vanilla) | In the mod | Result |\n|---|---|---|---|---|");
            for t in &d.textures {
                let result = match &t.outcome {
                    Outcome::Derived { width, height, hash } => format!("derived {width}x{height}, hash {hash:016x}"),
                    Outcome::OwnFile => "the mod has its own file".into(),
                    Outcome::Missing(r) => format!("MISSING: {r}"),
                    Outcome::Failed(r) => format!("FAILED: {r}"),
                    Outcome::Unplaceable(_) => "not placeable (below)".into(),
                };
                let dest = t.dest.as_deref().map_or("-".to_string(), |d| format!("`{d}`"));
                let _ = writeln!(s, "| {} | {} | `{}` | {} | {} |", t.set, t.part.java_name(), t.base, dest, result);
            }
            let unplaceable: Vec<&str> = d
                .textures
                .iter()
                .filter_map(|t| match t.outcome {
                    Outcome::Unplaceable(why) => Some(why),
                    _ => None,
                })
                .collect();
            if let Some(why) = unplaceable.first() {
                let _ = writeln!(s, "\nNot placeable ({}, the `BOAT` and `CHEST_BOAT` entity textures, not derived): {why}.", unplaceable.len());
            }
            let _ = writeln!(
                s,
                "\nThe sign blocks of a set with a derived editor background name it (`wood_type` `polishforests:<set>`: `assets/polishforests/textures/gui/signs/<set>.png`, `hanging_signs/<set>.png`)."
            );
        }
    }
}

/// The report text.
pub fn markdown(b: &Built) -> String {
    let mut s = String::new();
    let c = counts(&b.files);
    let _ = writeln!(s, "# Polish Forests: Horizon content mod build report\n");
    let _ = writeln!(s, "Generated by `pf-content build`. Mod `{NAMESPACE}` {} (api 0.2, side both, capabilities registries).\n", b.manifest.version);
    let status = if b.findings.errors.is_empty() { "OK" } else { "FAILED (nothing written but this report)" };
    if b.manifest.local_only {
        let _ = writeln!(
            s,
            "> **LOCAL ONLY.** This build {}: textures of the wood sets were derived on this machine from Minecraft's own textures ({}). Keep the folder, the `.hmod` and this output on this machine; do not upload, share, publish or commit them. Build without `--vanilla-jar`/`--vanilla-assets` (or with `--no-derive`) for a mod you can share.\n",
            derived::LOCAL_ONLY,
            b.derivation.as_ref().map(|d| d.source.describe()).unwrap_or_default()
        );
    }
    let _ = writeln!(s, "Status: **{status}**. Vanilla references checked against a client jar: {}.\n", if b.findings.vanilla_checked { "yes" } else { "no (pass --vanilla-jar)" });
    if let Some(h) = &b.hmod {
        let _ = writeln!(s, "Output: `{}` and the folder `{}`.\n", h.display(), b.mod_dir.display());
    }

    let _ = writeln!(s, "## Counts\n\n| What | Files |\n|---|---|");
    for (what, n) in [
        ("block declarations (`horizon/block`)", c.block_declarations),
        ("item declarations (`horizon/item`, not block items)", c.item_declarations),
        ("blockstates", c.blockstates),
        ("block models", c.block_models),
        ("item models", c.item_models),
        ("item definitions (`items/`)", c.item_definitions),
        ("textures (.png)", c.textures),
        ("texture animations (.mcmeta)", c.texture_metas),
        ("sounds (.ogg)", c.sounds),
        ("sound events (sounds.json)", c.sound_events),
        ("loot tables", c.loot_tables),
        ("recipes", c.recipes),
        ("advancements", c.advancements),
        ("tags (own and vanilla)", c.tags),
        ("lang files", c.lang),
        ("all files in the .hmod (with the manifest)", c.total_files),
    ] {
        let _ = writeln!(s, "| {what} | {n} |");
    }
    let block_items = b.blocks.iter().filter(|x| x.item).count();
    let _ = writeln!(s, "\nBlocks: {} ({} with a block item). Model references resolved: {}, texture references: {}.\n", b.blocks.len(), block_items, b.findings.model_refs, b.findings.texture_refs);

    let _ = writeln!(s, "## Template mapping\n\n| Java class | Template | Blocks | Declared state properties | Template's extra properties | Gap (native mod) |\n|---|---|---|---|---|---|");
    let mut by_kind: BTreeMap<Kind, Vec<&crate::declare::BlockDecl>> = BTreeMap::new();
    for d in &b.blocks {
        by_kind.entry(d.kind).or_default().push(d);
    }
    for t in TEMPLATES {
        let Some(list) = by_kind.get(&t.kind) else { continue };
        let mut declared: Vec<String> = list.iter().flat_map(|d| d.declared.clone()).collect();
        declared.sort();
        declared.dedup();
        let mut extra: Vec<String> = list.iter().flat_map(|d| d.extra.clone()).collect();
        extra.sort();
        extra.dedup();
        let _ = writeln!(
            s,
            "| {} | `{}` | {} | {} | {} | {} |",
            t.java,
            t.block,
            list.len(),
            if declared.is_empty() { "-".into() } else { declared.join(", ") },
            if extra.is_empty() { "-".into() } else { extra.join(", ") },
            t.gap.unwrap_or("-")
        );
    }
    let _ = writeln!(s, "\n### Blocks per template\n");
    for t in TEMPLATES {
        let Some(list) = by_kind.get(&t.kind) else { continue };
        let ids: Vec<&str> = list.iter().map(|d| d.id.as_str()).collect();
        let _ = writeln!(s, "- `{}` ({:?}): {}", t.block, t.kind, ids.join(", "));
    }

    let _ = writeln!(s, "\n## Items that are not block items\n");
    for i in &b.items {
        match i {
            ItemDecl::Declared { id, template, .. } => {
                let _ = writeln!(s, "- `{id}`: template `{template}`");
            }
            ItemDecl::Skipped { id, reason } => {
                let _ = writeln!(s, "- `{id}`: left out: {reason}");
            }
        }
    }
    let _ = writeln!(s, "\nThe boats place the template's oak boat entity (Horizon content mods copy only `minecraft:snowball` for entities); the bilberries are a plain food (eating works, composting and other Java item properties such as fuel values are the template's).");
    if !b.generated_loot.is_empty() {
        let _ = writeln!(s, "\nLoot tables written for the wall signs (copies of the standing form's, Java `overrideLootTable`): {}.", b.generated_loot.len());
    }

    let _ = writeln!(s, "\n## Skipped inputs\n\n| Path | Files | Why |\n|---|---|---|");
    for sk in &b.skipped {
        let _ = writeln!(s, "| `{}` | {} | {} |", sk.path, sk.files, sk.reason);
    }

    derived_section(&mut s, b);

    let _ = writeln!(s, "\n## Other gaps (behaviour that needs the native mod)\n");
    for line in [
        "World generation (biomes, terrain, trees, ground flora): the native mod (`--native`, stage R9); this content-only build carries no biomes or world presets.",
        "Fauna (red squirrel, Eurasian jay, roe deer, wild boar, frog variant): the textures are in the mod, the animals, their models and their minds are the native mod's (stage R7-2); the spawn eggs are plain items the native mod gives their use.",
        "Seasons: leaf phases, colour curves, falling leaves, ground plant phases: stage R6 (`native_biome_colors`).",
        "Ambient forest sounds: the sound events and .ogg files are in the mod, the rules that play them are native (`native_play_local_sound`).",
        "Axe stripping and trunk thinning, sapling growth into planner trees, berry ripening and picking, hop support rules.",
        "Flammability, composting and furnace fuel of the mod's blocks and items follow the template rows if Horizon copies them (unverified).",
        "Species map colours of the wood sets (the template's oak colours are used; only rocks, soils and mosses set theirs).",
    ] {
        let _ = writeln!(s, "- {line}");
    }

    let _ = writeln!(s, "\n## Validation\n\nErrors: {}. Warnings: {}.\n", b.findings.errors.len(), b.findings.warnings.len());
    for e in &b.findings.errors {
        let _ = writeln!(s, "- ERROR: {e}");
    }
    for w in &b.findings.warnings {
        let _ = writeln!(s, "- warning: {w}");
    }
    s
}
