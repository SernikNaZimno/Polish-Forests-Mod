//! Block keys: a block name with the properties the generator sets. Properties left out take the block's default
//! state (as Java's `defaultBlockState().setValue(...)`); the adapter resolves a key to a Horizon block state id once
//! and caches it.

use pf_core::surface::Material;
use std::borrow::Cow;
use std::fmt;

/// A block state by name and the properties that differ from (or pin) its default state.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockKey {
    pub name: String,
    /// Sorted by property name, each name once.
    pub properties: Vec<(Cow<'static, str>, String)>,
}

impl BlockKey {
    /// The default state of a block.
    pub fn of(name: impl Into<String>) -> Self {
        BlockKey { name: name.into(), properties: Vec::new() }
    }

    /// The same key with `property` set to `value` (replacing an earlier value).
    pub fn with(self, property: &'static str, value: impl ToString) -> Self {
        self.with_owned(Cow::Borrowed(property), value.to_string())
    }

    /// [`BlockKey::with`] for a property name read from the world.
    pub fn with_owned(mut self, property: Cow<'static, str>, value: String) -> Self {
        match self.properties.binary_search_by(|(k, _)| k.as_ref().cmp(property.as_ref())) {
            Ok(i) => self.properties[i].1 = value,
            Err(i) => self.properties.insert(i, (property, value)),
        }
        self
    }

    /// Whether this is the block `name` (any state).
    pub fn is(&self, name: &str) -> bool {
        self.name == name
    }

    pub fn property(&self, property: &str) -> Option<&str> {
        self.properties.iter().find(|(k, _)| k == property).map(|(_, v)| v.as_str())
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

/// The names of the mod's own blocks (`polishforests:<path>`), from the registry snapshot the content mod is built from.
pub fn own_names() -> Vec<&'static str> {
    super::data::REGISTRY_SNAPSHOT
        .lines()
        .filter_map(|l| l.strip_prefix("block "))
        .filter_map(|rest| rest.split_whitespace().next())
        .collect()
}

/// The materials the terrain of any chunk may hold: the surface plan's and those of the mod's own caves (lava, the
/// sandstone of a ceiling). The materials of the vanilla cave biomes are left out: Horizon's mod API has no such
/// biomes under a mod's terrain (docs/rust-horizon/04-nightly-nowy-model.md, section 3).
pub fn terrain_materials() -> impl Iterator<Item = Material> {
    Material::ALL
        .iter()
        .copied()
        .filter(|m| !matches!(m, Material::AIR | Material::SULFUR | Material::CINNABAR))
}

/// The blocks the native mod asks the game for when it registers: air, the terrain materials and the mod's own
/// blocks, each once. Horizon refuses a mod that asks for a block the game does not have, so every name here must
/// exist: the vanilla ones in the game, the mod's own in the content the same package declares.
pub fn registration_names() -> Vec<String> {
    let mut names = vec!["minecraft:air".to_owned()];
    names.extend(terrain_materials().map(|m| m.id()));
    names.extend(own_names().into_iter().map(str::to_owned));
    let mut seen = std::collections::HashSet::new();
    names.retain(|n| seen.insert(n.clone()));
    names
}

/// The air of the surface plan; runs of it are not written.
pub fn is_air(m: Material) -> bool {
    m == Material::AIR
}

/// The shape and fluid facts of a block that the writers ask and the world's tags do not answer (Java
/// `isFaceSturdy(UP)`, `isSolidRender`, `getFluidState`), by block name and state, for the blocks a "Poland" world
/// holds: the surface materials, our content mod's blocks and the vanilla plants and soils the features write (the
/// shapes of our blocks follow their vanilla templates in `pf-content::mapping`: thin trunks as mangrove roots, ground
/// plants as bushes, carpets, the anthill as snow layers). A block outside these lists counts as a full block.
pub mod shape {
    use super::BlockKey;

    pub fn air(k: &BlockKey) -> bool {
        matches!(k.name.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
    }

    /// Blocks whose fluid is always a water source (no `waterlogged` property).
    fn always_water(name: &str) -> bool {
        matches!(name, "minecraft:seagrass" | "minecraft:tall_seagrass" | "minecraft:kelp" | "minecraft:kelp_plant" | "minecraft:bubble_column")
    }

    /// `getFluidState().isEmpty()`.
    pub fn fluid_empty(k: &BlockKey) -> bool {
        !(k.name == "minecraft:water" || k.name == "minecraft:lava" || always_water(&k.name) || k.property("waterlogged") == Some("true"))
    }

    /// `fluid.is(WATER) && fluid.isSource()`.
    pub fn water_source(k: &BlockKey) -> bool {
        (k.name == "minecraft:water" && k.property("level").is_none_or(|l| l == "0"))
            || always_water(&k.name)
            || k.property("waterlogged") == Some("true")
    }

    /// The water block itself as a source (`state.is(Blocks.WATER)` with a source fluid).
    pub fn water_block_source(k: &BlockKey) -> bool {
        k.name == "minecraft:water" && k.property("level").is_none_or(|l| l == "0")
    }

    fn layers_full(k: &BlockKey) -> bool {
        k.property("layers").is_none_or(|l| l == "8")
    }

    const OWN_FULL: &[&str] = &[
        "mossy_podzol", "sphagnum_block", "tatra_granite", "gneiss", "limestone", "dolomite", "granite_scree", "limestone_scree",
        "rendzina",
    ];

    const VANILLA_NOT_FULL: &[&str] = &[
        "water", "lava", "short_grass", "tall_grass", "fern", "large_fern", "bush", "firefly_bush", "short_dry_grass",
        "tall_dry_grass", "dead_bush", "sugar_cane", "lily_pad", "seagrass", "tall_seagrass", "kelp", "kelp_plant",
        "big_dripleaf", "big_dripleaf_stem", "small_dripleaf", "dandelion", "poppy", "blue_orchid", "allium", "azure_bluet",
        "oxeye_daisy", "cornflower", "lily_of_the_valley", "torchflower", "wither_rose", "sunflower", "lilac", "rose_bush",
        "peony", "pink_petals", "wildflowers", "leaf_litter", "vine", "glow_lichen", "hanging_roots", "cobweb",
        "brown_mushroom", "red_mushroom", "sweet_berry_bush", "cactus", "mangrove_roots", "pointed_dripstone", "farmland",
        "dirt_path", "torch", "bubble_column", "spore_blossom", "cave_vines", "cave_vines_plant", "pale_hanging_moss",
        "closed_eyeblossom", "open_eyeblossom", "cactus_flower",
    ];

    const NOT_FULL_SUFFIXES: &[&str] = &[
        "_carpet", "_sapling", "_button", "_pressure_plate", "_door", "_sign", "_fence", "_fence_gate", "_trapdoor", "_slab",
        "_stairs", "_tulip", "_shelf", "_wall", "_torch", "_coral", "_coral_fan", "_bed", "_banner", "_head", "_skull",
    ];

    /// `isFaceSturdy(level, pos, Direction.UP)` (full support).
    pub fn sturdy_up(k: &BlockKey) -> bool {
        if air(k) {
            return false;
        }
        let (namespace, path) = k.name.split_once(':').unwrap_or(("minecraft", k.name.as_str()));
        if namespace == "polishforests" {
            if path == "anthill" {
                return layers_full(k);
            }
            return OWN_FULL.contains(&path)
                || ["_leaves", "_log", "_wood", "_planks"].iter().any(|s| path.ends_with(s) && !path.ends_with("_sapling"));
        }
        if path == "snow" {
            return layers_full(k);
        }
        !VANILLA_NOT_FULL.contains(&path) && !NOT_FULL_SUFFIXES.iter().any(|s| path.ends_with(s))
    }

    /// `isSolidRender()`: a full block that hides its neighbours (not leaves, not see-through).
    pub fn solid_render(k: &BlockKey) -> bool {
        let path = k.name.split_once(':').map_or(k.name.as_str(), |(_, p)| p);
        sturdy_up(k)
            && !path.ends_with("_leaves")
            && !path.ends_with("glass")
            && !matches!(path, "ice" | "anthill" | "snow" | "barrier")
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn shapes_of_the_ground_trunks_and_plants() {
        let full = |n: &str| shape::sturdy_up(&BlockKey::of(n));
        for n in ["minecraft:grass_block", "minecraft:podzol", "minecraft:dirt", "polishforests:mossy_podzol", "polishforests:rendzina", "polishforests:oak_leaves", "minecraft:oak_leaves", "minecraft:sand"] {
            assert!(full(n), "{n} has a sturdy top");
        }
        for n in ["minecraft:air", "minecraft:water", "minecraft:short_grass", "minecraft:farmland", "polishforests:oak_trunk", "polishforests:oak_root_flare", "polishforests:tree_root", "polishforests:forest_moss_carpet", "polishforests:oak_sapling", "minecraft:leaf_litter"] {
            assert!(!full(n), "{n} has no sturdy top");
        }
        assert!(!shape::sturdy_up(&BlockKey::of("polishforests:anthill").with("layers", 4)));
        assert!(shape::sturdy_up(&BlockKey::of("polishforests:anthill").with("layers", 8)));
        assert!(!shape::solid_render(&BlockKey::of("minecraft:oak_leaves")));
        assert!(shape::solid_render(&BlockKey::of("minecraft:coarse_dirt")));
        assert!(shape::water_source(&BlockKey::of("minecraft:water")));
        assert!(shape::water_source(&BlockKey::of("polishforests:oak_trunk").with("waterlogged", true)));
        assert!(!shape::fluid_empty(&BlockKey::of("minecraft:seagrass")));
        assert!(shape::fluid_empty(&BlockKey::of("minecraft:dirt")));
    }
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
