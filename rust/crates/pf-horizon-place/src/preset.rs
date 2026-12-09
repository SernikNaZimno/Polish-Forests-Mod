//! The "Polish Forests" world preset as Horizon sees it (decision D-RH2): the overworld level stem the create-world
//! screen saves, and the gate the generator constructor hook uses to recognise a "Poland" overworld.
//!
//! The stem stays a vanilla noise stem (`minecraft:noise` with the `minecraft:overworld` settings and multi-noise
//! source, the vanilla `minecraft:overworld` dimension type), so every Horizon path that reads the stem keeps working,
//! and carries the world settings under the key [`SETTINGS_KEY`]. Only the hook reads that key: it replaces the
//! terrain, the biomes and the decoration, while the vanilla pipeline it wraps keeps structures, spawn search and
//! locating. The level's build height is the dimension type's, so a taller world needs a data pack that reshapes
//! `minecraft:overworld` (02-adapter.md, "Wysokość świata").

use super::settings::PolandSettings;
use serde_json::{Value, json};

/// The preset's id in the world-type list (Horizon `CustomPreset::id`).
pub const PRESET_ID: &str = "polishforests:poland";
/// The preset's label (Horizon shows it as the button text; a translation key of our content mod's lang files).
pub const PRESET_LABEL: &str = "generator.polishforests.poland";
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

/// What the constructor hook decided for one call.
#[derive(Clone, Debug, PartialEq)]
pub enum Gate {
    /// Not ours: let the vanilla constructor run.
    Vanilla,
    /// A "Poland" overworld with these settings.
    Poland(PolandSettings),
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
        None => Gate::Vanilla,
        Some(settings) => match PolandSettings::from_json(settings) {
            Ok(s) => Gate::Poland(s),
            Err(e) => Gate::Invalid(format!("Polish Forests: the world settings cannot be read: {e}")),
        },
    }
}

#[cfg(test)]
mod tests {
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
    fn broken_settings_fail_closed() {
        let stem = json!({"generator": {SETTINGS_KEY: {"scale": "huge"}}});
        assert!(matches!(gate(DIMENSION, Some(&stem)), Gate::Invalid(_)));
    }
}
