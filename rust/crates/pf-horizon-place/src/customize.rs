//! The options of a new "Poland" world (Java `PolandWorldOptionsScreen`, the *Customize* screen of the world type, step
//! R5d-4). Horizon has no editor for a world type of a mod, so the options live in the mod's config file
//! (`config/polishforests-common.toml`, [`DEFAULT`]): a new world of either "Poland" type takes them when it is
//! created and saves them in its generator settings, so later changes to the file never alter an existing world. The
//! scale is the world type itself.

use super::settings::PolandSettings;
use pf_core::surface::LooseCover;

/// The text of a missing config file: the options of the Java screen with their defaults (the presets').
pub const DEFAULT: &str = r#"# Polish Forests: the options of a new "Poland" world (the Customize screen of the Java mod).
# A world takes them when it is created; changing this file never changes an existing world.
# The scale is the world type: "Poland" (1:1) or "Poland (Gameplay Scale)".

# Size of the landscape regions (lowlands, uplands, lake districts, mountains), 0.1 to 2.0.
region_scale = 1.0

# false: the natural landscape (forests where the habitat allows). true: the landscape of today (fields and meadows).
agriculture = false

# Share of managed forest (planted stands of fewer species), 0.0 to 1.0.
managed_forest_share = 0.85

# Loose cover over the rock: "thin" or "realistic" (tens of meters of sediment in the lowlands).
loose_cover = "thin"

# Vanilla caves, cave biomes and aquifers under the land.
caves = true

# The Tatra mountains in the south.
tatra = true

# Not a world option: the forest ambience (birds, woodpeckers, owls by habitat, season and hour) in every world
# (the Java mod's game rule polishforests:forest_ambience).
forest_ambience = true

# Not world options either: the mod's animals (roe deer, wild boar, red squirrel, Eurasian jay) appear in a "Poland"
# world (the game rule polishforests:forest_fauna; animals already there stay), and the wild boar roots up the ground
# (polishforests:boar_rooting; vanilla's mob_griefing must be on too).
forest_fauna = true
boar_rooting = true
"#;

/// The settings of a new world: `base` (the world type's preset) with the options of `text` over it. Keys missing
/// from the text keep the preset's values; an unknown key, a malformed line or a value out of range is an error.
pub fn apply(text: &str, base: PolandSettings) -> Result<PolandSettings, String> {
    let mut s = base;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or_else(|| format!("line {}: expected key = value", n + 1))?;
        let (key, value) = (key.trim(), value.trim());
        let err = |what: &str| format!("line {}: {key} {what}", n + 1);
        let boolean = || match value {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(err("must be true or false")),
        };
        let number = |lo: f64, hi: f64| {
            let v: f64 = value.parse().map_err(|_| err("must be a number"))?;
            if (lo..=hi).contains(&v) { Ok(v) } else { Err(err(&format!("must be between {lo} and {hi}"))) }
        };
        match key {
            "region_scale" => s.region_scale = number(0.1, 2.0)?,
            "agriculture" => s.agriculture = boolean()?,
            "managed_forest_share" => s.managed_forest_share = number(0.0, 1.0)?,
            "loose_cover" => {
                s.loose_cover = match value.trim_matches('"') {
                    "thin" => LooseCover::THIN,
                    "realistic" => LooseCover::REALISTIC,
                    _ => return Err(err("must be \"thin\" or \"realistic\"")),
                }
            }
            "caves" => s.caves = boolean()?,
            "tatra" => s.tatra = boolean()?,
            "forest_ambience" | "forest_fauna" | "boar_rooting" => {
                boolean()?;
            }
            _ => return Err(format!("line {}: unknown option {key}", n + 1)),
        }
    }
    Ok(s)
}

/// The `forest_ambience` switch of the text (default on; a malformed value keeps it on).
pub fn forest_ambience(text: &str) -> bool {
    switch(text, "forest_ambience")
}

/// The `forest_fauna` switch of the text (default on; a malformed value keeps it on).
pub fn forest_fauna(text: &str) -> bool {
    switch(text, "forest_fauna")
}

/// The `boar_rooting` switch of the text (default on; a malformed value keeps it on).
pub fn boar_rooting(text: &str) -> bool {
    switch(text, "boar_rooting")
}

/// A switch of the text: off only when its line says `false`.
fn switch(text: &str, name: &str) -> bool {
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if let Some((key, value)) = line.split_once('=') {
            if key.trim() == name {
                return value.trim() != "false";
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_text_gives_the_preset() {
        assert_eq!(apply(DEFAULT, PolandSettings::PRESET).unwrap(), PolandSettings::PRESET);
        assert_eq!(apply(DEFAULT, PolandSettings::PRESET_GAMEPLAY).unwrap(), PolandSettings::PRESET_GAMEPLAY);
        assert_eq!(apply("", PolandSettings::PRESET).unwrap(), PolandSettings::PRESET);
    }

    #[test]
    fn options_change_the_settings() {
        let s = apply("caves = false\ntatra=false # no mountains\nloose_cover = \"realistic\"\nregion_scale = 0.5\nagriculture = true\nmanaged_forest_share = 0", PolandSettings::PRESET).unwrap();
        assert!(!s.caves && !s.tatra && s.agriculture);
        assert_eq!(s.loose_cover, LooseCover::REALISTIC);
        assert_eq!(s.region_scale, 0.5);
        assert_eq!(s.managed_forest_share, 0.0);
        assert_eq!(s.scale, PolandSettings::PRESET.scale);
    }

    #[test]
    fn bad_options_are_errors() {
        assert!(apply("caves = yes", PolandSettings::PRESET).is_err());
        assert!(apply("region_scale = 3", PolandSettings::PRESET).is_err());
        assert!(apply("seed = 1", PolandSettings::PRESET).is_err());
        assert!(apply("tatra", PolandSettings::PRESET).is_err());
        assert!(apply("forest_ambience = maybe", PolandSettings::PRESET).is_err());
    }

    #[test]
    fn the_ambience_switch() {
        assert!(forest_ambience(DEFAULT));
        assert!(forest_ambience(""));
        assert!(!forest_ambience("forest_ambience = false # quiet"));
        assert_eq!(apply("forest_ambience = false", PolandSettings::PRESET).unwrap(), PolandSettings::PRESET);
    }

    #[test]
    fn the_fauna_switches() {
        assert!(forest_fauna(DEFAULT) && boar_rooting(DEFAULT));
        assert!(forest_fauna("") && boar_rooting(""));
        assert!(!forest_fauna("forest_fauna = false") && boar_rooting("forest_fauna = false"));
        assert!(!boar_rooting("boar_rooting=false # tidy lawns") && forest_fauna("boar_rooting=false"));
        assert_eq!(apply("forest_fauna = false
boar_rooting = false", PolandSettings::PRESET).unwrap(), PolandSettings::PRESET);
        assert!(apply("boar_rooting = sometimes", PolandSettings::PRESET).is_err());
    }
}
