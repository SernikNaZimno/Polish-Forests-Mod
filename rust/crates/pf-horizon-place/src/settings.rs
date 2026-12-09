//! The settings of a "Poland" world (Java `PolandSettings`, `PolandScale`): read from and written to the JSON object
//! the world preset's level stem carries, with the Java codec's defaults for missing fields.

use pf_core::habitat::Mode;
use pf_core::landscape::LandscapeScale;
use pf_core::surface::{LooseCover, VerticalScale};
use serde_json::{Map, Value, json};

/// Version of new worlds (M2: habitat biomes).
pub const CURRENT_VERSION: i32 = 2;
/// Version of worlds saved without the field (M1).
pub const LEGACY_VERSION: i32 = 1;

/// World scale (Java `PolandScale`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    Realistic,
    Gameplay,
}

impl Scale {
    pub fn id(self) -> &'static str {
        match self {
            Scale::Realistic => "realistic",
            Scale::Gameplay => "gameplay",
        }
    }

    pub fn from_id(id: &str) -> Option<Scale> {
        match id {
            "realistic" => Some(Scale::Realistic),
            "gameplay" => Some(Scale::Gameplay),
            _ => None,
        }
    }

    pub fn landscape(self) -> LandscapeScale {
        match self {
            Scale::Realistic => LandscapeScale::REALISTIC,
            Scale::Gameplay => LandscapeScale::GAMEPLAY,
        }
    }

    pub fn vertical(self) -> VerticalScale {
        match self {
            Scale::Realistic => VerticalScale::REAL,
            Scale::Gameplay => VerticalScale::GAMEPLAY,
        }
    }

    /// The Java mod's dimension type of the scale (`polishforests:poland`, `polishforests:poland_gameplay`).
    pub fn java_dimension_type(self) -> &'static str {
        match self {
            Scale::Realistic => "polishforests:poland",
            Scale::Gameplay => "polishforests:poland_gameplay",
        }
    }
}

/// Settings of a "Poland" world (see the Java record for the meaning of each field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolandSettings {
    pub scale: Scale,
    pub region_scale: f64,
    pub agriculture: bool,
    pub managed_forest_share: f64,
    pub alien_species: bool,
    pub version: i32,
    pub cover_in_blocks: bool,
    pub loose_cover: LooseCover,
    pub caves: bool,
    pub tatra: bool,
}

impl PolandSettings {
    /// The settings of a new world (Java `PolandSettings.DEFAULT` with the Tatras on, as the `poland` preset).
    pub const PRESET: PolandSettings = PolandSettings {
        scale: Scale::Realistic,
        region_scale: 1.0,
        agriculture: false,
        managed_forest_share: 0.85,
        alien_species: true,
        version: CURRENT_VERSION,
        cover_in_blocks: true,
        loose_cover: LooseCover::THIN,
        caves: true,
        tatra: true,
    };

    /// The settings of the `poland_gameplay` preset.
    pub const PRESET_GAMEPLAY: PolandSettings = PolandSettings { scale: Scale::Gameplay, ..PolandSettings::PRESET };

    /// Decodes the settings object as the Java codec does: every field optional, missing ones with the meaning they had
    /// when they could be missing (a world without `version` is an M1 world), ranges checked.
    pub fn from_json(v: &Value) -> Result<PolandSettings, String> {
        let o = v.as_object().ok_or("the settings are not an object")?;
        let version = match o.get("version") {
            None => LEGACY_VERSION,
            Some(x) => {
                let n = x.as_i64().ok_or("version is not an integer")?;
                if !(1..=1_000).contains(&n) {
                    return Err(format!("version {n} outside 1..1000"));
                }
                n as i32
            }
        };
        let scale = match o.get("scale") {
            None => Scale::Realistic,
            Some(x) => x.as_str().and_then(Scale::from_id).ok_or_else(|| format!("unknown scale {x}"))?,
        };
        let loose_cover = match o.get("loose_cover") {
            None => LooseCover::REALISTIC,
            Some(x) => match x.as_str() {
                Some("realistic") => LooseCover::REALISTIC,
                Some("thin") => LooseCover::THIN,
                _ => return Err(format!("unknown loose_cover {x}")),
            },
        };
        Ok(PolandSettings {
            scale,
            region_scale: number(o, "region_scale", 0.05, 4.0)?.unwrap_or(1.0),
            agriculture: boolean(o, "agriculture")?.unwrap_or(version < 2),
            managed_forest_share: number(o, "managed_forest_share", 0.0, 1.0)?.unwrap_or(0.85),
            alien_species: boolean(o, "alien_species")?.unwrap_or(true),
            version,
            cover_in_blocks: boolean(o, "cover_in_blocks")?.unwrap_or(false),
            loose_cover,
            caves: boolean(o, "caves")?.unwrap_or(false),
            tatra: boolean(o, "tatra")?.unwrap_or(false),
        })
    }

    /// Every field, always (as the Java codec writes them, so a later default change never alters a saved world).
    pub fn to_json(&self) -> Value {
        json!({
            "scale": self.scale.id(),
            "region_scale": self.region_scale,
            "agriculture": self.agriculture,
            "managed_forest_share": self.managed_forest_share,
            "alien_species": self.alien_species,
            "version": self.version,
            "cover_in_blocks": self.cover_in_blocks,
            "loose_cover": self.loose_cover.id(),
            "caves": self.caves,
            "tatra": self.tatra,
        })
    }

    /// The vegetation mode of the classifier.
    pub fn mode(&self) -> Mode {
        if self.agriculture { Mode::PRESENT_DAY } else { Mode::NATURAL }
    }
}

fn number(o: &Map<String, Value>, key: &str, lo: f64, hi: f64) -> Result<Option<f64>, String> {
    match o.get(key) {
        None => Ok(None),
        Some(x) => {
            let n = x.as_f64().ok_or_else(|| format!("{key} is not a number"))?;
            if !(lo..=hi).contains(&n) {
                return Err(format!("{key} {n} outside {lo}..{hi}"));
            }
            Ok(Some(n))
        }
    }
}

/// A boolean, or a number as NBT stores booleans (a level stem saved as NBT comes back with bytes 0 and 1, which the
/// Java codec reads as booleans too).
fn boolean(o: &Map<String, Value>, key: &str) -> Result<Option<bool>, String> {
    match o.get(key) {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(x) => x.as_f64().map(|n| Some(n != 0.0)).ok_or_else(|| format!("{key} is not a boolean")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for s in [PolandSettings::PRESET, PolandSettings::PRESET_GAMEPLAY] {
            assert_eq!(PolandSettings::from_json(&s.to_json()).unwrap(), s);
        }
    }

    #[test]
    fn missing_fields_mean_what_they_meant() {
        let m1 = PolandSettings::from_json(&json!({})).unwrap();
        assert_eq!(m1.version, LEGACY_VERSION);
        assert!(m1.agriculture, "an M1 world without the field is present-day Poland");
        assert_eq!(m1.mode(), Mode::PRESENT_DAY);
        assert_eq!(m1.loose_cover, LooseCover::REALISTIC);
        assert!(!m1.caves && !m1.tatra && !m1.cover_in_blocks);
        let m2 = PolandSettings::from_json(&json!({"version": 2})).unwrap();
        assert!(!m2.agriculture);
        assert_eq!(m2.mode(), Mode::NATURAL);
    }

    #[test]
    fn the_java_preset_reads_as_ours() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../src/main/resources/data/polishforests/worldgen/world_preset/poland.json");
        let preset: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let settings = &preset["dimensions"]["minecraft:overworld"]["generator"]["settings"];
        assert_eq!(PolandSettings::from_json(settings).unwrap(), PolandSettings::PRESET);
    }

    #[test]
    fn nbt_bytes_read_as_booleans() {
        let s = PolandSettings::from_json(&json!({"version": 2, "caves": 1, "tatra": 0, "agriculture": 0})).unwrap();
        assert!(s.caves && !s.tatra && !s.agriculture);
        assert!(PolandSettings::from_json(&json!({"caves": "yes"})).is_err());
    }

    #[test]
    fn ranges_are_checked() {
        assert!(PolandSettings::from_json(&json!({"region_scale": 9.0})).is_err());
        assert!(PolandSettings::from_json(&json!({"scale": "huge"})).is_err());
        assert!(PolandSettings::from_json(&json!({"version": 0})).is_err());
        assert!(PolandSettings::from_json(&json!(3)).is_err());
    }
}
