//! The world preset for Horizon's create-world screen ("Native world presets", decision D-RH2): the callbacks of a
//! `horizon_client::save::custom_presets::CustomPreset`, which the bundle registers once at the first frame
//! (`rust/horizon-bundle/polish_forests/register_preset.rs`). `CustomPreset` itself lives in `horizon-client`, which
//! this crate does not build (wgpu, winit...); its fields are `id`, `label`, `overworld: fn() -> Result<Tag, String>`
//! and `recognizes: fn(&Tag) -> bool`.

use super::hw::nbt::Tag;
use super::place::customize;
use super::place::preset::{self, SETTINGS_KEY};
use super::place::settings::PolandSettings;
use serde_json::Value;

pub use super::place::preset::{PRESET_GAMEPLAY_ID, PRESET_GAMEPLAY_LABEL, PRESET_ID, PRESET_LABEL};
pub use super::place::vanilla_forests::{PRESET_ID as VANILLA_FORESTS_ID, PRESET_LABEL as VANILLA_FORESTS_LABEL};
use super::place::vanilla_forests as vf;

/// JSON as NBT the way vanilla's `JsonOps` → `NbtOps` conversion stores it: booleans as bytes, integers as ints (or
/// longs), other numbers as doubles, arrays as lists, objects as compounds.
pub fn json_to_tag(v: &Value) -> Tag {
    match v {
        Value::Null => Tag::End,
        Value::Bool(b) => Tag::Byte(*b as i8),
        Value::Number(n) => match n.as_i64() {
            Some(i) if i32::try_from(i).is_ok() => Tag::Int(i as i32),
            Some(i) => Tag::Long(i),
            None => Tag::Double(n.as_f64().unwrap_or(0.0).to_bits()),
        },
        Value::String(s) => Tag::String(s.as_str().into()),
        Value::Array(a) => Tag::List(a.iter().map(json_to_tag).collect()),
        Value::Object(o) => Tag::compound(o.iter().map(|(k, v)| (k.as_str(), json_to_tag(v)))),
    }
}

/// The text of the mod's config file with the options of new worlds (`place::customize`), as the game last read it;
/// none before the first read (the defaults).
static NEW_WORLD_OPTIONS: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

/// Keeps the text of the options config (the [[injection]]s `config` and `config_reload`).
pub fn set_new_world_options(text: &str) {
    *NEW_WORLD_OPTIONS.write().unwrap_or_else(|p| p.into_inner()) = Some(text.to_owned());
}

/// The options config in the game's `config/` folder (`NativeConfig::new("polishforests", Common, ..)`).
pub const OPTIONS_FILE: &str = "polishforests-common.toml";

/// Whether the game has read the options config in this process.
pub fn new_world_options_known() -> bool {
    NEW_WORLD_OPTIONS.read().unwrap_or_else(|p| p.into_inner()).is_some()
}

/// The settings of a new world of a world type: its preset with the options of the config over it.
pub fn new_world_settings(base: PolandSettings) -> Result<PolandSettings, String> {
    match &*NEW_WORLD_OPTIONS.read().unwrap_or_else(|p| p.into_inner()) {
        Some(text) => customize::apply(text, base).map_err(|e| format!("config/polishforests-common.toml: {e}")),
        None => Ok(base),
    }
}

/// `CustomPreset::overworld`: the overworld level stem of a new "Poland" world (realistic scale, the Java `poland`
/// preset's settings with the options of the config).
pub fn overworld() -> Result<Tag, String> {
    Ok(json_to_tag(&preset::overworld_stem(&new_world_settings(PolandSettings::PRESET)?)))
}

/// `CustomPreset::overworld` of "Poland (Gameplay Scale)" (the Java `poland_gameplay` preset's settings with the
/// options of the config).
pub fn overworld_gameplay() -> Result<Tag, String> {
    Ok(json_to_tag(&preset::overworld_stem(&new_world_settings(PolandSettings::PRESET_GAMEPLAY)?)))
}

/// The build range (minimum Y, height) of the overworld whose saved level stem (as JSON) is `stem`, when it is a
/// "Poland" one: the client's level shape (the [[injection]] "shape", `level_shape_head.rs`) and the generator take
/// the same range.
pub fn overworld_height(stem: Option<&Value>) -> Option<(i32, i32)> {
    preset::saved_level_height(stem)
}

/// `CustomPreset::recognizes`: a saved overworld generator that carries our settings (narrow on purpose: the
/// built-in presets keep priority).
pub fn recognizes(generator: &Tag) -> bool {
    matches!(generator.get(SETTINGS_KEY), Some(Tag::Compound(_))) && !is_gameplay(generator)
}

/// `CustomPreset::recognizes` of "Poland (Gameplay Scale)": our settings with `scale: "gameplay"`.
pub fn recognizes_gameplay(generator: &Tag) -> bool {
    matches!(generator.get(SETTINGS_KEY), Some(Tag::Compound(_))) && is_gameplay(generator)
}

fn is_gameplay(generator: &Tag) -> bool {
    matches!(generator.get(SETTINGS_KEY).and_then(|s| s.get("scale")), Some(Tag::String(s)) if s.to_string_lossy() == "gameplay")
}

/// `CustomPreset::overworld` of "Default + Polish Forests" (R8b): the vanilla overworld stem with the world type's
/// marker (`place::vanilla_forests::overworld_stem`).
pub fn overworld_vanilla_forests() -> Result<Tag, String> {
    Ok(json_to_tag(&vf::overworld_stem()))
}

/// `CustomPreset::recognizes` of "Default + Polish Forests": the marker, or the Java biome source of the world type.
pub fn recognizes_vanilla_forests(generator: &Tag) -> bool {
    matches!(generator.get(vf::MARKER_KEY), Some(Tag::Byte(1)))
        || matches!(generator.get("biome_source").and_then(|s| s.get("type")), Some(Tag::String(s)) if s.to_string_lossy() == vf::BIOME_SOURCE)
}

/// Whether the overworld whose saved level stem (as JSON) is `stem` is one of "Default + Polish Forests" (the
/// [[injection]] "shape" writes its biome pack).
pub fn is_vanilla_forests(stem: Option<&Value>) -> bool {
    matches!(super::place::preset::gate(super::place::preset::DIMENSION, stem), super::place::preset::Gate::VanillaForests)
}
