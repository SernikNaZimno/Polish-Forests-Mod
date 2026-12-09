//! Checks of the built mod, before it is written: the content fence and limits Horizon applies
//! (`horizon_mods::content`: plain paths, own namespaces plus vanilla and `c` tags, 65,536 files of 16 MiB at most,
//! 512 MiB in all), JSON that parses, ids of `[a-z0-9_]`, every declared block with a blockstate that binds to its
//! states, models, an item definition and a loot table, and every model, texture, sound and item reference resolving
//! inside the mod or in vanilla's namespace (checked against the vanilla client jar's file list when one is given).
use crate::declare::{BlockDecl, ItemDecl};
use crate::files::ModFiles;
use crate::mapping;
use crate::registry::{NAMESPACE, Registry};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Horizon's limits per content mod (`horizon_mods::content::{MAX_FILES, MAX_FILE, MAX_TOTAL}`).
pub const MAX_FILES: usize = 65_536;
pub const MAX_FILE: u64 = 16 << 20;
pub const MAX_TOTAL: u64 = 512 << 20;

/// The file names of a vanilla client jar (`assets/minecraft/...`), to check references into vanilla's namespace.
/// Only the names are read: nothing of vanilla goes into the mod.
#[derive(Clone, Debug, Default)]
pub struct VanillaIndex {
    pub files: BTreeSet<String>,
}

impl VanillaIndex {
    pub fn from_jar(path: &std::path::Path) -> Result<VanillaIndex, String> {
        let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let zip = zip::ZipArchive::new(file).map_err(|e| format!("{}: {e}", path.display()))?;
        let files: BTreeSet<String> = zip.file_names().filter(|n| n.starts_with("assets/minecraft/")).map(str::to_string).collect();
        if files.is_empty() {
            return Err(format!("{}: no assets/minecraft/ in the jar (not a client jar?)", path.display()));
        }
        Ok(VanillaIndex { files })
    }

    pub fn has(&self, path: &str) -> bool {
        self.files.contains(path)
    }
}

/// What the checks found.
#[derive(Clone, Debug, Default)]
pub struct Findings {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    /// Textures of the mod that models name but that are derived from vanilla's in the Java client
    /// (`WoodPartTexture`): a known gap, not an error.
    pub derived_missing: BTreeSet<String>,
    /// Model references counted (resolved).
    pub model_refs: usize,
    pub texture_refs: usize,
    /// Whether vanilla references were checked against a jar.
    pub vanilla_checked: bool,
}

impl Findings {
    fn error(&mut self, m: String) {
        self.errors.push(m);
    }
    fn warn(&mut self, m: String) {
        self.warnings.push(m);
    }
}

/// Horizon's `content::check_path`: `assets/` or `data/`, then parts of `[a-z0-9_.-]`, none `.` or `..`, two at least.
pub fn check_path(name: &str) -> bool {
    let mut parts = name.split('/');
    if !matches!(parts.next(), Some("assets" | "data")) {
        return false;
    }
    let mut count = 0;
    for part in parts {
        count += 1;
        let ok = part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b));
        if part.is_empty() || part == "." || part == ".." || !ok {
            return false;
        }
    }
    count >= 2
}

/// Horizon's content fence: own namespace, vanilla and `c` tags, vanilla atlases.
pub fn in_fence(name: &str) -> bool {
    let mut parts = name.splitn(3, '/');
    let (top, ns, rest) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    ns == NAMESPACE
        || (top == "data" && matches!(ns, "minecraft" | "c") && rest.starts_with("tags/"))
        || (top == "assets" && ns == "minecraft" && rest.starts_with("atlases/"))
}

/// A mod id path: `[a-z0-9_]`, not empty.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// `ns:path` (no namespace means `minecraft`).
fn split_id(id: &str) -> (&str, &str) {
    id.split_once(':').unwrap_or(("minecraft", id))
}

/// The inputs of the checks.
pub struct Context<'a> {
    pub files: &'a ModFiles,
    pub registry: &'a Registry,
    pub blocks: &'a [BlockDecl],
    pub items: &'a [ItemDecl],
    pub vanilla: Option<&'a VanillaIndex>,
    /// The wood set prefixes (`ash`, `scots_pine`, ...): their door, trapdoor, sign, shelf and boat textures are
    /// derived in the Java client.
    pub wood_sets: &'a [String],
}

impl Context<'_> {
    fn declared_items(&self) -> BTreeSet<String> {
        let mut out: BTreeSet<String> = self.blocks.iter().filter(|b| b.item).map(|b| b.id.clone()).collect();
        for i in self.items {
            if let ItemDecl::Declared { id, .. } = i {
                out.insert(id.clone());
            }
        }
        out
    }

    fn declared_blocks(&self) -> BTreeSet<String> {
        self.blocks.iter().map(|b| b.id.clone()).collect()
    }

    /// Whether a texture path (`block/ash_door_top`) is one the Java client derives from vanilla's.
    pub fn is_derived(&self, path: &str) -> bool {
        const BLOCK: &[&str] = &["door_top", "door_bottom", "trapdoor", "sign", "hanging_sign", "shelf"];
        const ITEM: &[&str] = &["door", "sign", "hanging_sign", "boat", "chest_boat"];
        let (dir, name) = match path.split_once('/') {
            Some(x) => x,
            None => return false,
        };
        let parts = match dir {
            "block" => BLOCK,
            "item" => ITEM,
            _ => return false,
        };
        self.wood_sets.iter().any(|set| {
            name.strip_prefix(set.as_str()).and_then(|r| r.strip_prefix('_')).is_some_and(|part| parts.contains(&part))
        })
    }
}

/// Runs every check.
pub fn validate(cx: &Context) -> Findings {
    let mut f = Findings { vanilla_checked: cx.vanilla.is_some(), ..Findings::default() };
    check_files(cx, &mut f);
    check_declarations(cx, &mut f);
    check_blockstates(cx, &mut f);
    check_models(cx, &mut f);
    check_item_definitions(cx, &mut f);
    check_data(cx, &mut f);
    check_sounds(cx, &mut f);
    check_lang(cx, &mut f);
    f
}

fn check_files(cx: &Context, f: &mut Findings) {
    let files = &cx.files.files;
    if files.len() > MAX_FILES {
        f.error(format!("{} files, Horizon takes at most {MAX_FILES}", files.len()));
    }
    let mut total = 0u64;
    for (path, source) in files {
        if !check_path(path) {
            f.error(format!("{path}: not a plain assets/ or data/ path of [a-z0-9_.-]"));
        }
        if !in_fence(path) {
            f.error(format!("{path}: outside the content fence (own namespace, vanilla and c tags, vanilla atlases)"));
        }
        let size = match source {
            crate::files::Source::Bytes(b) => b.len() as u64,
            crate::files::Source::Copy(p) => std::fs::metadata(p).map(|m| m.len()).unwrap_or(0),
        };
        if size > MAX_FILE {
            f.error(format!("{path}: {size} bytes, over 16 MiB"));
        }
        total += size;
        if (path.ends_with(".json") || path.ends_with(".mcmeta"))
            && let Err(e) = cx.files.read_json(path)
        {
            f.error(format!("JSON does not parse: {e}"));
        }
    }
    if total > MAX_TOTAL {
        f.error(format!("{total} bytes in all, over 512 MiB"));
    }
}

fn check_declarations(cx: &Context, f: &mut Findings) {
    for b in cx.blocks {
        if !valid_id(&b.id) {
            f.error(format!("block id {:?} is not [a-z0-9_]", b.id));
        }
        let decl = format!("data/{NAMESPACE}/horizon/block/{}.json", b.id);
        if !cx.files.contains(&decl) {
            f.error(format!("{}: no declaration {decl}", b.id));
        }
        let t = mapping::template(b.kind).block;
        if let Some(v) = cx.vanilla {
            let path = format!("assets/minecraft/blockstates/{}.json", split_id(t).1);
            if !v.has(&path) {
                f.error(format!("{}: template {t} is not a vanilla 26.3 block", b.id));
            }
            if b.item && !v.has(&format!("assets/minecraft/items/{}.json", split_id(t).1)) {
                f.error(format!("{}: template {t} has no item, but the block has one", b.id));
            }
            if let Some(sounds) = b.json.pointer("/properties/sounds").and_then(Value::as_str)
                && !v.has(&format!("assets/minecraft/blockstates/{}.json", split_id(sounds).1))
            {
                f.error(format!("{}: sounds {sounds} is not a vanilla block", b.id));
            }
        }
        // A sign's own wood type names the editor background of the mod (docs/mods.md, signs).
        if let Some(wood) = b.json.get("wood_type").and_then(Value::as_str) {
            let (ns, name) = split_id(wood);
            let dir = if t.contains("hanging") { "hanging_signs" } else { "signs" };
            let path = format!("assets/{ns}/textures/gui/{dir}/{name}.png");
            if !t.ends_with("_sign") {
                f.error(format!("{}: wood_type on a template that is not a sign", b.id));
            } else if ns == NAMESPACE && !cx.files.contains(&path) {
                f.error(format!("{}: wood_type {wood} has no editor background {path}", b.id));
            }
        }
    }
    for i in cx.items {
        if let ItemDecl::Declared { id, template, .. } = i {
            if !valid_id(id) {
                f.error(format!("item id {id:?} is not [a-z0-9_]"));
            }
            if !cx.files.contains(&format!("data/{NAMESPACE}/horizon/item/{id}.json")) {
                f.error(format!("{id}: no item declaration"));
            }
            if let Some(v) = cx.vanilla
                && !v.has(&format!("assets/minecraft/items/{}.json", split_id(template).1))
            {
                f.error(format!("{id}: template {template} is not a vanilla 26.3 item"));
            }
        }
    }
    // Every block of the registry is declared, every block item too.
    let declared = cx.declared_blocks();
    for b in &cx.registry.blocks {
        if !declared.contains(&b.id) {
            f.error(format!("{}: registered in Java, not declared", b.id));
        }
    }
    // Per declared block: blockstate, loot table, item definition.
    for b in cx.blocks {
        for (what, path) in [
            ("blockstate", format!("assets/{NAMESPACE}/blockstates/{}.json", b.id)),
            ("loot table", format!("data/{NAMESPACE}/loot_table/blocks/{}.json", b.id)),
        ] {
            if !cx.files.contains(&path) {
                f.error(format!("{}: no {what} ({path})", b.id));
            }
        }
    }
    for id in cx.declared_items() {
        let path = format!("assets/{NAMESPACE}/items/{id}.json");
        if !cx.files.contains(&path) {
            f.error(format!("{id}: no item definition ({path})"));
        }
    }
    // The creative tab names declared items.
    let tab = format!("data/{NAMESPACE}/horizon/creative_tab/{NAMESPACE}.json");
    if let Ok(v) = cx.files.read_json(&tab) {
        let items = cx.declared_items();
        for i in v["items"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if !i.strip_prefix("polishforests:").is_some_and(|p| items.contains(p)) {
                f.error(format!("{tab}: {i} is not a declared item"));
            }
        }
    }
}

/// The state properties a block has in Horizon: the mod's own plus the template's extra ones.
fn block_states(cx: &Context, b: &BlockDecl) -> BTreeMap<String, BTreeSet<String>> {
    let mut out = BTreeMap::new();
    if let Some(e) = cx.registry.block(&b.id) {
        for p in &e.properties {
            out.insert(p.name.clone(), p.values.iter().cloned().collect());
        }
    }
    for (name, values) in mapping::template(b.kind).properties {
        out.entry(name.to_string()).or_insert_with(|| values.iter().map(|s| s.to_string()).collect());
    }
    out
}

/// Checks a `prop=value,...` condition against the block's states.
fn check_condition(props: &BTreeMap<String, BTreeSet<String>>, cond: &str, what: &str, f: &mut Findings) {
    for kv in cond.split(',').filter(|s| !s.is_empty()) {
        let Some((k, v)) = kv.split_once('=') else {
            f.error(format!("{what}: condition {kv:?} is not prop=value"));
            continue;
        };
        match props.get(k) {
            None => f.error(format!("{what}: property {k} does not exist on the block")),
            Some(values) => {
                for alt in v.split('|') {
                    let alt = alt.trim_start_matches('!');
                    if !values.contains(alt) {
                        f.error(format!("{what}: {k}={alt} is not a value of the block"));
                    }
                }
            }
        }
    }
}

fn check_when(props: &BTreeMap<String, BTreeSet<String>>, when: &Value, what: &str, f: &mut Findings) {
    let Some(obj) = when.as_object() else { return };
    for (k, v) in obj {
        if k == "OR" || k == "AND" {
            for sub in v.as_array().into_iter().flatten() {
                check_when(props, sub, what, f);
            }
            continue;
        }
        let value = match v {
            Value::String(s) => s.clone(),
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => n.to_string(),
            _ => {
                f.error(format!("{what}: when {k} is not a string"));
                continue;
            }
        };
        check_condition(props, &format!("{k}={value}"), what, f);
    }
}

fn check_blockstates(cx: &Context, f: &mut Findings) {
    for b in cx.blocks {
        let path = format!("assets/{NAMESPACE}/blockstates/{}.json", b.id);
        let Ok(v) = cx.files.read_json(&path) else { continue };
        let props = block_states(cx, b);
        let mut models = Vec::new();
        if let Some(variants) = v.get("variants").and_then(Value::as_object) {
            for (key, value) in variants {
                check_condition(&props, key, &path, f);
                collect_models(value, &mut models);
            }
        } else if let Some(parts) = v.get("multipart").and_then(Value::as_array) {
            for part in parts {
                if let Some(when) = part.get("when") {
                    check_when(&props, when, &path, f);
                }
                if let Some(apply) = part.get("apply") {
                    collect_models(apply, &mut models);
                }
            }
        } else {
            f.error(format!("{path}: neither variants nor multipart"));
        }
        for m in models {
            resolve_model(cx, &m, &path, f);
        }
    }
}

/// The `model` strings of a variant (one object or a weighted list).
fn collect_models(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Array(list) => list.iter().for_each(|x| collect_models(x, out)),
        Value::Object(o) => {
            if let Some(m) = o.get("model").and_then(Value::as_str) {
                out.push(m.to_string());
            }
        }
        _ => {}
    }
}

fn resolve_model(cx: &Context, id: &str, from: &str, f: &mut Findings) {
    f.model_refs += 1;
    let (ns, path) = split_id(id);
    if path.starts_with("builtin/") {
        return;
    }
    let file = format!("assets/{ns}/models/{path}.json");
    if ns == NAMESPACE {
        if !cx.files.contains(&file) {
            f.error(format!("{from}: model {id} is not in the mod"));
        }
    } else if ns == "minecraft" {
        if let Some(v) = cx.vanilla
            && !v.has(&file)
        {
            f.error(format!("{from}: model {id} is not a vanilla 26.3 model"));
        }
    } else {
        f.error(format!("{from}: model {id} is in a foreign namespace"));
    }
}

fn resolve_texture(cx: &Context, id: &str, from: &str, f: &mut Findings) {
    f.texture_refs += 1;
    let (ns, path) = split_id(id);
    let file = format!("assets/{ns}/textures/{path}.png");
    if ns == NAMESPACE {
        if !cx.files.contains(&file) {
            if cx.is_derived(path) {
                f.derived_missing.insert(id.to_string());
            } else {
                f.error(format!("{from}: texture {id} is not in the mod"));
            }
        }
    } else if ns == "minecraft" {
        if let Some(v) = cx.vanilla
            && !v.has(&file)
        {
            f.error(format!("{from}: texture {id} is not a vanilla 26.3 texture"));
        }
    } else {
        f.error(format!("{from}: texture {id} is in a foreign namespace"));
    }
}

fn check_models(cx: &Context, f: &mut Findings) {
    let prefix = format!("assets/{NAMESPACE}/models/");
    let paths: Vec<String> = cx.files.under(&prefix).cloned().collect();
    for path in paths {
        let Ok(v) = cx.files.read_json(&path) else { continue };
        if let Some(parent) = v.get("parent").and_then(Value::as_str) {
            resolve_model(cx, parent, &path, f);
        }
        if let Some(textures) = v.get("textures").and_then(Value::as_object) {
            for value in textures.values() {
                // A texture is a name or (26.3) an object with a sprite.
                let name = match value {
                    Value::String(s) => Some(s.as_str()),
                    Value::Object(o) => o.get("sprite").and_then(Value::as_str),
                    _ => None,
                };
                match name {
                    Some(n) if n.starts_with('#') => {}
                    Some(n) => resolve_texture(cx, n, &path, f),
                    None => f.error(format!("{path}: a texture that is neither a name nor a sprite")),
                }
            }
        }
    }
}

/// Item model definitions: every `minecraft:model` node's model resolves (any depth: conditions, selects, ranges).
fn check_item_definitions(cx: &Context, f: &mut Findings) {
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(o) => {
                let is_model = o.get("type").and_then(Value::as_str).is_some_and(|t| t == "minecraft:model" || t == "model");
                if is_model && let Some(m) = o.get("model").and_then(Value::as_str) {
                    out.push(m.to_string());
                }
                o.values().for_each(|x| walk(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let prefix = format!("assets/{NAMESPACE}/items/");
    let paths: Vec<String> = cx.files.under(&prefix).cloned().collect();
    for path in paths {
        let Ok(v) = cx.files.read_json(&path) else { continue };
        let mut models = Vec::new();
        walk(&v, &mut models);
        if models.is_empty() {
            f.warn(format!("{path}: no minecraft:model node"));
        }
        for m in models {
            resolve_model(cx, &m, &path, f);
        }
    }
}

/// Loot tables, recipes and tags name declared items and blocks.
fn check_data(cx: &Context, f: &mut Findings) {
    let items = cx.declared_items();
    let blocks = cx.declared_blocks();
    let own = |s: &str| s.strip_prefix("polishforests:").map(str::to_string);
    // Loot tables: item entries.
    fn loot_items(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(o) => {
                if o.get("type").and_then(Value::as_str) == Some("minecraft:item")
                    && let Some(n) = o.get("name").and_then(Value::as_str)
                {
                    out.push(n.to_string());
                }
                o.values().for_each(|x| loot_items(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| loot_items(x, out)),
            _ => {}
        }
    }
    let loot_prefix = format!("data/{NAMESPACE}/loot_table/");
    for path in cx.files.under(&loot_prefix).cloned().collect::<Vec<_>>() {
        let Ok(v) = cx.files.read_json(&path) else { continue };
        let mut names = Vec::new();
        loot_items(&v, &mut names);
        for n in names {
            if let Some(p) = own(&n)
                && !items.contains(&p)
            {
                f.error(format!("{path}: drops {n}, which is not a declared item"));
            }
        }
    }
    // Recipes: the result and the ingredients.
    fn strings(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) => out.push(s.clone()),
            Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
            Value::Object(o) => o.values().for_each(|x| strings(x, out)),
            _ => {}
        }
    }
    let recipe_prefix = format!("data/{NAMESPACE}/recipe/");
    for path in cx.files.under(&recipe_prefix).cloned().collect::<Vec<_>>() {
        let Ok(v) = cx.files.read_json(&path) else { continue };
        let mut refs = Vec::new();
        if let Some(id) = v.pointer("/result/id").and_then(Value::as_str) {
            refs.push(id.to_string());
        }
        for key in ["key", "ingredients", "ingredient", "base", "addition", "template"] {
            if let Some(x) = v.get(key) {
                strings(x, &mut refs);
            }
        }
        for r in refs {
            if let Some(tag) = r.strip_prefix("#polishforests:") {
                if !cx.files.contains(&format!("data/{NAMESPACE}/tags/item/{tag}.json")) {
                    f.error(format!("{path}: item tag #polishforests:{tag} is not in the mod"));
                }
            } else if let Some(p) = own(&r)
                && !items.contains(&p)
            {
                f.error(format!("{path}: {r} is not a declared item"));
            }
        }
    }
    // Tags: entries of the mod's namespace name declared ids (Horizon drops the others, so a warning), tag references
    // exist.
    for (kind, ids) in [("block", &blocks), ("item", &items)] {
        for ns in [NAMESPACE, "minecraft"] {
            let prefix = format!("data/{ns}/tags/{kind}/");
            for path in cx.files.under(&prefix).cloned().collect::<Vec<_>>() {
                let Ok(v) = cx.files.read_json(&path) else { continue };
                for entry in v["values"].as_array().into_iter().flatten() {
                    let id = match entry {
                        Value::String(s) => s.as_str(),
                        Value::Object(o) => o.get("id").and_then(Value::as_str).unwrap_or(""),
                        _ => "",
                    };
                    if let Some(tag) = id.strip_prefix("#polishforests:") {
                        if !cx.files.contains(&format!("data/{NAMESPACE}/tags/{kind}/{tag}.json")) {
                            f.error(format!("{path}: tag #polishforests:{tag} is not in the mod"));
                        }
                    } else if let Some(p) = own(id)
                        && !ids.contains(&p)
                    {
                        f.warn(format!("{path}: {id} is not a declared {kind} (Horizon drops the entry)"));
                    }
                }
            }
        }
    }
}

fn check_sounds(cx: &Context, f: &mut Findings) {
    let path = format!("assets/{NAMESPACE}/sounds.json");
    let Ok(v) = cx.files.read_json(&path) else {
        return;
    };
    for (event, def) in v.as_object().into_iter().flatten() {
        for s in def["sounds"].as_array().into_iter().flatten() {
            let (name, is_event) = match s {
                Value::String(n) => (n.as_str(), false),
                Value::Object(o) => (
                    o.get("name").and_then(Value::as_str).unwrap_or(""),
                    o.get("type").and_then(Value::as_str) == Some("event"),
                ),
                _ => ("", false),
            };
            if is_event {
                continue;
            }
            let (ns, p) = split_id(name);
            if ns == NAMESPACE {
                if !cx.files.contains(&format!("assets/{NAMESPACE}/sounds/{p}.ogg")) {
                    f.error(format!("{path}: {event}: sound {name} has no .ogg"));
                }
            } else if ns != "minecraft" {
                f.error(format!("{path}: {event}: sound {name} in a foreign namespace"));
            }
        }
    }
}

fn check_lang(cx: &Context, f: &mut Findings) {
    let path = format!("assets/{NAMESPACE}/lang/en_us.json");
    let Ok(v) = cx.files.read_json(&path) else {
        f.warn(format!("{path}: missing, names show as keys"));
        return;
    };
    let mut missing = Vec::new();
    for b in cx.blocks.iter().filter(|b| b.item) {
        if v.get(format!("block.{NAMESPACE}.{}", b.id)).is_none() {
            missing.push(b.id.clone());
        }
    }
    for i in cx.items {
        if let ItemDecl::Declared { id, .. } = i
            && v.get(format!("item.{NAMESPACE}.{id}")).is_none()
        {
            missing.push(id.clone());
        }
    }
    if !missing.is_empty() {
        f.warn(format!("{path}: no name for {} ids: {}", missing.len(), missing.join(", ")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declare;
    use crate::files::Source;
    use crate::mapping::Kind;
    use crate::registry::{BlockEntry, ItemEntry, Property};
    use serde_json::json;

    fn put(files: &mut ModFiles, path: &str, v: Value) {
        files.insert(path.into(), Source::Bytes(serde_json::to_vec(&v).unwrap())).unwrap();
    }

    fn fixture() -> (ModFiles, Registry, Vec<BlockDecl>) {
        let entry = BlockEntry {
            id: "ash_log".into(),
            properties: vec![Property { name: "axis".into(), values: vec!["x".into(), "y".into(), "z".into()] }],
            default: [("axis".to_string(), "y".to_string())].into(),
        };
        let reg = Registry { blocks: vec![entry.clone()], items: vec![ItemEntry { id: "ash_log".into(), block: Some("ash_log".into()) }], others: vec![] };
        let decl = declare::block(&entry, Kind::Log, true).unwrap();
        let mut files = ModFiles::default();
        put(&mut files, "data/polishforests/horizon/block/ash_log.json", decl.json.clone());
        put(&mut files, "assets/polishforests/blockstates/ash_log.json", json!({"variants": {"axis=y": {"model": "polishforests:block/ash_log"}, "axis=x": {"model": "polishforests:block/ash_log_horizontal", "x": 90}}}));
        put(&mut files, "assets/polishforests/models/block/ash_log.json", json!({"parent": "minecraft:block/cube_column", "textures": {"end": "polishforests:block/ash_log_top", "side": "#end"}}));
        put(&mut files, "assets/polishforests/models/block/ash_log_horizontal.json", json!({"parent": "minecraft:block/cube_column_horizontal", "textures": {"end": "polishforests:block/ash_log_top"}}));
        files.insert("assets/polishforests/textures/block/ash_log_top.png".into(), Source::Bytes(vec![0])).unwrap();
        put(&mut files, "assets/polishforests/items/ash_log.json", json!({"model": {"type": "minecraft:model", "model": "polishforests:block/ash_log"}}));
        put(&mut files, "data/polishforests/loot_table/blocks/ash_log.json", json!({"type": "minecraft:block", "pools": [{"entries": [{"type": "minecraft:item", "name": "polishforests:ash_log"}]}]}));
        put(&mut files, "assets/polishforests/lang/en_us.json", json!({"block.polishforests.ash_log": "Ash Log"}));
        (files, reg, vec![decl])
    }

    fn run(files: &ModFiles, reg: &Registry, blocks: &[BlockDecl], vanilla: Option<&VanillaIndex>) -> Findings {
        let sets = vec!["ash".to_string()];
        validate(&Context { files, registry: reg, blocks, items: &[], vanilla, wood_sets: &sets })
    }

    #[test]
    fn a_complete_block_passes() {
        let (files, reg, blocks) = fixture();
        let f = run(&files, &reg, &blocks, None);
        assert!(f.errors.is_empty(), "{:?}", f.errors);
        assert!(f.warnings.is_empty(), "{:?}", f.warnings);
        assert_eq!(f.model_refs, 5);
        assert_eq!(f.texture_refs, 2);
    }

    #[test]
    fn missing_pieces_are_errors() {
        let (mut files, reg, blocks) = fixture();
        files.files.remove("data/polishforests/loot_table/blocks/ash_log.json");
        files.files.remove("assets/polishforests/textures/block/ash_log_top.png");
        put(&mut files, "assets/polishforests/models/block/extra.json", json!({"parent": "polishforests:block/nothing"}));
        let f = run(&files, &reg, &blocks, None);
        let all = f.errors.join("\n");
        assert!(all.contains("no loot table"), "{all}");
        assert!(all.contains("texture polishforests:block/ash_log_top is not in the mod"), "{all}");
        assert!(all.contains("model polishforests:block/nothing is not in the mod"), "{all}");
    }

    #[test]
    fn blockstates_must_bind_to_the_states() {
        let (mut files, reg, blocks) = fixture();
        files.files.remove("assets/polishforests/blockstates/ash_log.json");
        put(&mut files, "assets/polishforests/blockstates/ash_log.json", json!({"variants": {"axis=w": {"model": "polishforests:block/ash_log"}, "facing=north": {"model": "polishforests:block/ash_log"}}}));
        let f = run(&files, &reg, &blocks, None);
        let all = f.errors.join("\n");
        assert!(all.contains("axis=w is not a value"), "{all}");
        assert!(all.contains("property facing does not exist"), "{all}");
    }

    #[test]
    fn derived_textures_are_a_known_gap() {
        let (mut files, reg, blocks) = fixture();
        put(&mut files, "assets/polishforests/models/block/ash_door_top_left.json", json!({"parent": "minecraft:block/door_top_left", "textures": {"top": "polishforests:block/ash_door_top"}}));
        let f = run(&files, &reg, &blocks, None);
        assert!(f.errors.is_empty(), "{:?}", f.errors);
        assert!(f.derived_missing.contains("polishforests:block/ash_door_top"));
    }

    #[test]
    fn a_sign_wood_type_needs_its_editor_background() {
        let (mut files, reg, _) = fixture();
        let entry = BlockEntry { id: "ash_hanging_sign".into(), properties: vec![], default: Default::default() };
        let mut decl = declare::block(&entry, Kind::HangingSign, false).unwrap();
        decl.json.as_object_mut().unwrap().insert("wood_type".into(), json!("polishforests:ash"));
        let blocks = vec![decl];
        let f = run(&files, &reg, &blocks, None);
        assert!(f.errors.iter().any(|e| e.contains("no editor background assets/polishforests/textures/gui/hanging_signs/ash.png")), "{:?}", f.errors);
        files.insert("assets/polishforests/textures/gui/hanging_signs/ash.png".into(), Source::Bytes(vec![0])).unwrap();
        let f = run(&files, &reg, &blocks, None);
        assert!(!f.errors.iter().any(|e| e.contains("editor background")), "{:?}", f.errors);
    }

    #[test]
    fn vanilla_references_are_checked_against_the_jar() {
        let (files, reg, blocks) = fixture();
        let mut v = VanillaIndex::default();
        v.files.insert("assets/minecraft/models/block/cube_column.json".into());
        v.files.insert("assets/minecraft/blockstates/oak_log.json".into());
        v.files.insert("assets/minecraft/items/oak_log.json".into());
        let f = run(&files, &reg, &blocks, Some(&v));
        assert_eq!(f.errors.len(), 1, "{:?}", f.errors);
        assert!(f.errors[0].contains("cube_column_horizontal"));
    }

    #[test]
    fn paths_and_fence_follow_horizon() {
        assert!(check_path("assets/polishforests/textures/block/a.png"));
        assert!(!check_path("assets/polishforests/Textures/a.png"));
        assert!(!check_path("assets/x"));
        assert!(!check_path("other/polishforests/a.json"));
        assert!(!check_path("data/polishforests/../x.json"));
        assert!(in_fence("data/minecraft/tags/block/logs.json"));
        assert!(!in_fence("data/minecraft/recipe/x.json"));
        assert!(!in_fence("data/sereneseasons/tags/block/x.json"));
        assert!(valid_id("scots_pine_log"));
        assert!(!valid_id("Scots-pine"));
    }
}
