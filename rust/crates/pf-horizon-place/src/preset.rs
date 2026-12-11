//! The "Polish Forests" world preset as Horizon sees it (decision D-RH2): the overworld level stem the create-world
//! screen saves, and the gate the generator constructor hook uses to recognise a "Poland" overworld.
//!
//! The stem stays a vanilla noise stem (`minecraft:noise` with the `minecraft:overworld` settings and multi-noise
//! source, the vanilla `minecraft:overworld` dimension type), so every Horizon path that reads the stem keeps working,
//! and carries the world settings under the key [`SETTINGS_KEY`]. Only the hook reads that key: it replaces the
//! terrain, the biomes and the decoration, while the vanilla pipeline it wraps keeps structures, spawn search and
//! locating. The level's build height is the scale's ([`level_height`], the Java dimension types `polishforests:poland`
//! and `polishforests:poland_gameplay`): the bundle gives it to the generator and, through the client's level shapes,
//! to the chunk storage and the renderer (02-adapter.md, section 13).

use super::settings::PolandSettings;
use serde_json::{Value, json};

/// The preset's id in the world-type list (Horizon `CustomPreset::id`).
pub const PRESET_ID: &str = "polishforests:poland";
/// The preset's label (Horizon shows it as the button text; a translation key of our content mod's lang files).
pub const PRESET_LABEL: &str = "generator.polishforests.poland";
/// The id of the second world type, "Poland (Gameplay Scale)" (Java preset `polishforests:poland_gameplay`).
pub const PRESET_GAMEPLAY_ID: &str = "polishforests:poland_gameplay";
/// Its label (a translation key of our content mod's lang files).
pub const PRESET_GAMEPLAY_LABEL: &str = "generator.polishforests.poland_gameplay";

/// The key of the generator object that holds the settings of a "Poland" world.
pub const SETTINGS_KEY: &str = "polishforests:poland";
/// The dimension the generator replaces.
pub const DIMENSION: &str = "minecraft:overworld";

/// The overworld level stem of a new "Poland" world.
pub fn overworld_stem(settings: &PolandSettings) -> Value {
    json!({
        "type": "minecraft:overworld",
        "generator": {
            "type": "minecraft:noise",
            "settings": "minecraft:overworld",
            "biome_source": { "type": "minecraft:multi_noise", "preset": "minecraft:overworld" },
            SETTINGS_KEY: settings.to_json(),
        }
    })
}

/// Whether a saved overworld generator object is ours (Horizon `CustomPreset::recognizes`).
pub fn recognizes(generator: &Value) -> bool {
    generator.get(SETTINGS_KEY).is_some_and(Value::is_object)
}

/// The world type a saved overworld generator object of ours belongs to: [`PRESET_GAMEPLAY_ID`] for the gameplay
/// scale, [`PRESET_ID`] for the rest (also for settings that cannot be read, so the world still shows as ours).
pub fn preset_of(generator: &Value) -> Option<&'static str> {
    let settings = generator.get(SETTINGS_KEY).filter(|s| s.is_object())?;
    let gameplay = PolandSettings::from_json(settings).is_ok_and(|s| s.scale == super::settings::Scale::Gameplay);
    Some(if gameplay { PRESET_GAMEPLAY_ID } else { PRESET_ID })
}

/// The overworld stem of a new world of one of our world types (None: not one of ours), for the generator hook when
/// the world saved no stem.
pub fn preset_stem(preset: &str) -> Option<Value> {
    match preset {
        super::vanilla_forests::PRESET_ID => Some(super::vanilla_forests::overworld_stem()),
        _ => preset_settings(preset).map(|s| overworld_stem(&s)),
    }
}

/// The settings a new "Poland" world of the world type `preset` starts with (None: not a "Poland" one).
pub fn preset_settings(preset: &str) -> Option<PolandSettings> {
    match preset {
        PRESET_ID => Some(PolandSettings::PRESET),
        PRESET_GAMEPLAY_ID => Some(PolandSettings::PRESET_GAMEPLAY),
        _ => None,
    }
}

/// What the constructor hook decided for one call.
#[derive(Clone, Debug, PartialEq)]
pub enum Gate {
    /// Not ours: let the vanilla constructor run.
    Vanilla,
    /// A "Poland" overworld with these settings.
    Poland(PolandSettings),
    /// The world type "Default + Polish Forests" (`super::vanilla_forests`): the vanilla overworld with our forests.
    VanillaForests,
    /// Ours, but the settings cannot be read: the constructor must fail rather than generate vanilla terrain into a
    /// "Poland" world.
    Invalid(String),
}

/// The gate on the stem the vanilla constructor would use (a data pack's level stem, else the saved one, else the
/// preset's) for `dimension`.
pub fn gate(dimension: &str, stem: Option<&Value>) -> Gate {
    if dimension != DIMENSION {
        return Gate::Vanilla;
    }
    let Some(generator) = stem.and_then(|s| s.get("generator")) else {
        return Gate::Vanilla;
    };
    match generator.get(SETTINGS_KEY) {
        None if super::vanilla_forests::recognizes(generator) => Gate::VanillaForests,
        None => Gate::Vanilla,
        Some(settings) => match PolandSettings::from_json(settings) {
            Ok(s) => Gate::Poland(s),
            Err(e) => Gate::Invalid(format!("Polish Forests: the world settings cannot be read: {e}")),
        },
    }
}

/// The build range (minimum Y, height) of a "Poland" overworld: the Java dimension type of the scale (-64 + 2096 for
/// the realistic scale, -64 + 832 for the gameplay one).
pub fn level_height(settings: &PolandSettings) -> (i32, i32) {
    let v = settings.scale.vertical();
    (v.min_y(), v.height())
}

/// The build range of the overworld whose saved level stem is `stem`, when it is a "Poland" one with readable settings.
pub fn saved_level_height(stem: Option<&Value>) -> Option<(i32, i32)> {
    match gate(DIMENSION, stem) {
        Gate::Poland(settings) => Some(level_height(&settings)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn each_scale_has_its_world_type() {
        use super::*;
        let realistic = overworld_stem(&preset_settings(PRESET_ID).unwrap());
        let gameplay = overworld_stem(&preset_settings(PRESET_GAMEPLAY_ID).unwrap());
        assert_eq!(preset_of(&realistic["generator"]), Some(PRESET_ID));
        assert_eq!(preset_of(&gameplay["generator"]), Some(PRESET_GAMEPLAY_ID));
        assert_eq!(preset_of(&json!({"type": "minecraft:noise"})), None);
        assert_eq!(preset_settings("minecraft:normal"), None);
    }

    #[test]
    fn the_level_height_is_the_java_dimension_type() {
        use super::*;
        assert_eq!(level_height(&PolandSettings::PRESET), (-64, 2096));
        assert_eq!(level_height(&PolandSettings::PRESET_GAMEPLAY), (-64, 832));
        let stem = overworld_stem(&PolandSettings::PRESET_GAMEPLAY);
        assert_eq!(saved_level_height(Some(&stem)), Some((-64, 832)));
        let vanilla = json!({"type": "minecraft:overworld", "generator": {"type": "minecraft:noise"}});
        assert_eq!(saved_level_height(Some(&vanilla)), None);
        assert_eq!(saved_level_height(None), None);
    }

    use super::*;

    #[test]
    fn the_preset_stem_passes_its_own_gate() {
        let stem = overworld_stem(&PolandSettings::PRESET);
        assert!(recognizes(&stem["generator"]));
        assert_eq!(gate(DIMENSION, Some(&stem)), Gate::Poland(PolandSettings::PRESET));
        assert_eq!(gate("minecraft:the_nether", Some(&stem)), Gate::Vanilla);
        assert_eq!(stem["generator"]["type"], "minecraft:noise");
    }

    #[test]
    fn vanilla_stems_stay_vanilla() {
        let vanilla = json!({"type": "minecraft:overworld", "generator": {"type": "minecraft:noise", "settings": "minecraft:overworld"}});
        assert!(!recognizes(&vanilla["generator"]));
        assert_eq!(gate(DIMENSION, Some(&vanilla)), Gate::Vanilla);
        assert_eq!(gate(DIMENSION, None), Gate::Vanilla);
    }

    #[test]
    fn the_default_with_polish_forests_stem_has_its_own_gate() {
        let stem = preset_stem(super::super::vanilla_forests::PRESET_ID).unwrap();
        assert_eq!(gate(DIMENSION, Some(&stem)), Gate::VanillaForests);
        assert_eq!(gate("minecraft:the_end", Some(&stem)), Gate::Vanilla);
        assert_eq!(saved_level_height(Some(&stem)), None, "the vanilla build range");
        assert_eq!(preset_of(&stem["generator"]), None);
        assert_eq!(preset_stem(PRESET_ID), Some(overworld_stem(&PolandSettings::PRESET)));
        assert_eq!(preset_stem("minecraft:normal"), None);
    }

    #[test]
    fn broken_settings_fail_closed() {
        let stem = json!({"generator": {SETTINGS_KEY: {"scale": "huge"}}});
        assert!(matches!(gate(DIMENSION, Some(&stem)), Gate::Invalid(_)));
    }
}
