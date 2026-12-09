//! Block keys: a block name with the properties the generator sets. Properties left out take the block's default
//! state (as Java's `defaultBlockState().setValue(...)`); the adapter resolves a key to a Horizon block state id once
//! and caches it.

use pf_core::surface::Material;
use std::fmt;

/// A block state by name and the properties that differ from (or pin) its default state.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockKey {
    pub name: String,
    /// Sorted by property name, each name once.
    pub properties: Vec<(&'static str, String)>,
}

impl BlockKey {
    /// The default state of a block.
    pub fn of(name: impl Into<String>) -> Self {
        BlockKey { name: name.into(), properties: Vec::new() }
    }

    /// The same key with `property` set to `value` (replacing an earlier value).
    pub fn with(mut self, property: &'static str, value: impl ToString) -> Self {
        let value = value.to_string();
        match self.properties.binary_search_by(|(k, _)| (*k).cmp(property)) {
            Ok(i) => self.properties[i].1 = value,
            Err(i) => self.properties.insert(i, (property, value)),
        }
        self
    }

    pub fn property(&self, property: &str) -> Option<&str> {
        self.properties.iter().find(|(k, _)| *k == property).map(|(_, v)| v.as_str())
    }

    /// The namespace of the block (`minecraft` without one).
    pub fn namespace(&self) -> &str {
        self.name.split_once(':').map_or("minecraft", |(ns, _)| ns)
    }
}

impl fmt::Display for BlockKey {
    /// `name[key=value,...]`, the block state string of commands and the debug screen.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)?;
        if !self.properties.is_empty() {
            f.write_str("[")?;
            for (i, (k, v)) in self.properties.iter().enumerate() {
                if i > 0 {
                    f.write_str(",")?;
                }
                write!(f, "{k}={v}")?;
            }
            f.write_str("]")?;
        }
        Ok(())
    }
}

/// The block of a surface material: its default state (Java `MaterialStates`), `polishforests:` for the mod's own
/// rocks and screes, else vanilla.
pub fn material(m: Material) -> BlockKey {
    BlockKey::of(m.id())
}

/// Every material's key, indexed by ordinal (the adapter resolves the whole table once per world).
pub fn material_table() -> Vec<BlockKey> {
    Material::ALL.iter().map(|&m| material(m)).collect()
}

/// The air of the surface plan; runs of it are not written.
pub fn is_air(m: Material) -> bool {
    m == Material::AIR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn properties_stay_sorted_and_unique() {
        let k = BlockKey::of("polishforests:oak_leaves").with("phase", 2).with("distance", 3).with("phase", 1);
        assert_eq!(k.to_string(), "polishforests:oak_leaves[distance=3,phase=1]");
        assert_eq!(k.property("phase"), Some("1"));
        assert_eq!(k.namespace(), "polishforests");
        assert_eq!(BlockKey::of("stone").namespace(), "minecraft");
    }

    #[test]
    fn materials_map_to_their_ids() {
        assert_eq!(material(Material::GRASS_BLOCK).to_string(), "minecraft:grass_block");
        assert_eq!(material(Material::TATRA_GRANITE).to_string(), "polishforests:tatra_granite");
        assert_eq!(material(Material::GRANITE_SCREE).to_string(), "polishforests:granite_scree");
        assert_eq!(material(Material::SNOW_BLOCK).to_string(), "minecraft:snow_block");
        assert_eq!(material_table().len(), Material::ALL.len());
    }
}
