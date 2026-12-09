//! The decoration of a "Poland" chunk: the world the object writers see, and the order the objects are written in
//! (Java `PolandChunkGenerator.blendSoil`, then the biome features of the `vegetal_decoration` step: tree stand, dead
//! wood, understory, waterside zones, ground layer, aquatic plants; then the anthills of `top_layer_modification`).
//!
//! Stage R5b runs the soil blend and the tree stand ([`super::stand`]: the planned trees with their crown territories,
//! vacancies and ecotones, the procedural trees with their roots, moss and hop, the vanilla-shaped shrubs and the
//! creeping dwarf pine). The other layers are listed as gaps in `docs/rust-horizon/02-adapter.md`.

use super::blocks::BlockKey;
use super::habitats::Around;
use super::trees;
use super::world::PolandWorld;
use pf_core::habitat::Species;
use pf_core::tree::{AgeClass, CrownLayer, TreeVoxels};
use std::sync::Arc;

/// What a writer needs to know about a block before it replaces it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Probe {
    pub air: bool,
    /// In `#minecraft:replaceable_by_trees`.
    pub replaceable_by_trees: bool,
    /// In `#minecraft:leaves`.
    pub leaves: bool,
}

/// The block tags the writers ask the world about.
pub mod tags {
    pub const REPLACEABLE_BY_TREES: &str = "minecraft:replaceable_by_trees";
    pub const LEAVES: &str = "minecraft:leaves";
    pub const LOGS: &str = "minecraft:logs";
    pub const DIRT: &str = "minecraft:dirt";
    pub const SAND: &str = "minecraft:sand";
    pub const SUPPORTS_VEGETATION: &str = "minecraft:supports_vegetation";
    pub const CANNOT_REPLACE_BELOW_TREE_TRUNK: &str = "minecraft:cannot_replace_below_tree_trunk";
}

/// The generation region the writers work in (Horizon `ExternalFeatureWorld` in the adapter, a map in tests).
pub trait ObjectWorld {
    type Error;
    /// The world seed (the phase and marcescence rolls of the trees hash it).
    fn seed(&self) -> i64;
    /// The lowest block Y of the level (Java `getMinY()`).
    fn min_y(&self) -> i32;
    /// Inclusive top block Y of the level (Java `getMaxY()`).
    fn max_y(&self) -> i32;
    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Self::Error>;
    /// The block at a position (air outside the region's chunks is the adapter's business).
    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<BlockKey>, Self::Error>;
    /// Whether the block at a position is in a block tag (`minecraft:dirt`, see [`tags`]).
    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, Self::Error>;
    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), Self::Error>;
}

/// One object of a chunk's decoration.
#[derive(Clone, Debug)]
pub enum PlacedObject {
    /// A planned tree of the tree stand (or a shrub with a tree shape).
    Tree { voxels: TreeVoxels, species: Species, layer: CrownLayer, age: AgeClass },
}

/// Counters of one chunk's decoration (Java `ModFeatures.STATS`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecorationStats {
    pub trees: u32,
    pub wood: u32,
    pub leaves: u32,
    /// Top blocks the soil blend changed.
    pub soil: u32,
    /// Root flares, roots and rooted dirt written.
    pub roots: u32,
    /// Moss carpets, mossy podzol, tussocks and hop written.
    pub ground: u32,
}

/// The objects of one chunk, in writing order.
#[derive(Clone, Debug, Default)]
pub struct ChunkObjects {
    pub objects: Vec<PlacedObject>,
}

impl ChunkObjects {
    /// Decorates chunk (chunk_x, chunk_z) of the world: the soil blend, then the tree stand, as the Java generator
    /// and features do, reading and writing the world in their order (a tree's base check sees the trees written
    /// before it, also those of the neighbour chunks decorated earlier).
    pub fn decorate<W: ObjectWorld>(
        world: &PolandWorld,
        w: &mut W,
        chunk_x: i32,
        chunk_z: i32,
    ) -> Result<Result<DecorationStats, String>, W::Error> {
        let forest = match world.forest() {
            Ok(f) => f,
            Err(e) => return Ok(Err(e)),
        };
        let around = Around::new(world, chunk_x, chunk_z, w.min_y(), w.max_y());
        let mut stats = DecorationStats::default();
        stats.soil = super::soil::blend(world, forest, &around, w)?;
        super::stand::place(world, forest, &around, w, &mut stats)?;
        Ok(Ok(stats))
    }

    /// Writes every object into the world.
    pub fn write<W: ObjectWorld>(&self, world: &mut W) -> Result<DecorationStats, W::Error> {
        let mut stats = DecorationStats::default();
        for o in &self.objects {
            match o {
                PlacedObject::Tree { voxels, species, layer, age } => {
                    let (wood, leaves) = trees::write_tree(world, voxels, *species, *layer, *age)?;
                    if wood > 0 {
                        stats.trees += 1;
                    }
                    stats.wood += wood;
                    stats.leaves += leaves;
                }
            }
        }
        Ok(stats)
    }
}

/// An in-memory world for tests and tools: blocks by position, everything else air; tags by block name (a small
/// approximation of the vanilla tags, enough for the tests).
#[derive(Debug, Default)]
pub struct MapWorld {
    pub seed: i64,
    pub min_y: i32,
    pub max_y: i32,
    pub blocks: std::collections::BTreeMap<[i32; 3], BlockKey>,
}

/// The tags of [`MapWorld`] by block name.
pub fn map_tag(name: &str, tag: &str) -> bool {
    let path = name.split_once(':').map_or(name, |(_, p)| p);
    let leaves = path.ends_with("_leaves");
    let dirt = matches!(
        path,
        "dirt" | "grass_block" | "podzol" | "coarse_dirt" | "rooted_dirt" | "mycelium" | "moss_block" | "mud" | "mossy_podzol"
            | "sphagnum_block" | "rendzina" | "pale_moss_block" | "muddy_mangrove_roots"
    );
    match tag {
        tags::LEAVES => leaves,
        tags::LOGS => path.ends_with("_log") || path.ends_with("_wood"),
        tags::DIRT => dirt,
        tags::SAND => matches!(path, "sand" | "red_sand" | "suspicious_sand"),
        tags::SUPPORTS_VEGETATION => dirt || path == "farmland",
        tags::CANNOT_REPLACE_BELOW_TREE_TRUNK => dirt && !matches!(path, "grass_block" | "mycelium"),
        tags::REPLACEABLE_BY_TREES => {
            leaves
                || matches!(
                    path,
                    "short_grass" | "tall_grass" | "fern" | "large_fern" | "dead_bush" | "vine" | "glow_lichen" | "water"
                        | "hanging_roots" | "leaf_litter" | "bush" | "seagrass" | "tall_seagrass"
                )
        }
        _ => false,
    }
}

impl ObjectWorld for MapWorld {
    type Error = std::convert::Infallible;

    fn seed(&self) -> i64 {
        self.seed
    }

    fn min_y(&self) -> i32 {
        self.min_y
    }

    fn max_y(&self) -> i32 {
        self.max_y
    }

    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Self::Error> {
        Ok(match self.blocks.get(&pos) {
            None => Probe { air: true, ..Probe::default() },
            Some(k) => Probe {
                air: super::blocks::shape::air(k),
                replaceable_by_trees: map_tag(&k.name, tags::REPLACEABLE_BY_TREES),
                leaves: map_tag(&k.name, tags::LEAVES),
            },
        })
    }

    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<BlockKey>, Self::Error> {
        Ok(Arc::new(self.blocks.get(&pos).cloned().unwrap_or_else(|| BlockKey::of("minecraft:air"))))
    }

    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, Self::Error> {
        Ok(self.blocks.get(&pos).is_some_and(|k| map_tag(&k.name, tag)))
    }

    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), Self::Error> {
        if super::blocks::shape::air(block) {
            self.blocks.remove(&pos);
        } else {
            self.blocks.insert(pos, block.clone());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_core::tree::creeping_shrub_plan::{self, Flat, ShrubRequest};

    fn shrub() -> TreeVoxels {
        creeping_shrub_plan::plan(&ShrubRequest { seed: 7, x: 10, y: 64, z: -20, size: 1.0, ground: &Flat })
    }

    #[test]
    fn a_dwarf_pine_writes_spruce_stems_and_its_leaves() {
        let v = shrub();
        assert!(v.wood_count() > 0 && v.leaf_count() > 0);
        let mut w = MapWorld { seed: 7, max_y: 319, ..MapWorld::default() };
        let objects = ChunkObjects {
            objects: vec![PlacedObject::Tree {
                voxels: v.clone(),
                species: Species::DWARF_MOUNTAIN_PINE,
                layer: CrownLayer::CANOPY,
                age: AgeClass::MATURE,
            }],
        };
        let stats = objects.write(&mut w).unwrap();
        assert_eq!(stats.trees, 1);
        assert_eq!(stats.wood as usize, v.wood_count());
        assert_eq!(stats.leaves as usize, (0..v.leaf_count()).filter(|&i| v.leaf_distance(i) >= 1).count());
        assert!(w.blocks.values().all(|k| k.name == "polishforests:spruce_trunk"
            || k.name == "minecraft:spruce_log"
            || k.name == "polishforests:dwarf_mountain_pine_leaves"));
        let phase = trees::phase(7, v.x(), v.z()).to_string();
        assert!(w.blocks.values().filter(|k| k.name.ends_with("_leaves")).all(|k| k.property("phase") == Some(&phase)));
    }

    #[test]
    fn blocked_wood_cuts_its_branch_and_the_top_of_the_world_cuts_the_rest() {
        let v = shrub();
        let root = [v.x() + v.wood_x(0), v.y() + v.wood_y(0), v.z() + v.wood_z(0)];
        let mut w = MapWorld { seed: 7, max_y: 319, ..MapWorld::default() };
        w.blocks.insert(root, BlockKey::of("minecraft:stone"));
        let (wood, leaves) = trees::write_tree(&mut w, &v, Species::DWARF_MOUNTAIN_PINE, CrownLayer::CANOPY, AgeClass::MATURE).unwrap();
        assert_eq!((wood, leaves), (0, 0), "nothing grows from a blocked root");
        let mut low = MapWorld { seed: 7, max_y: v.y(), ..MapWorld::default() };
        let (wood, _) = trees::write_tree(&mut low, &v, Species::DWARF_MOUNTAIN_PINE, CrownLayer::CANOPY, AgeClass::MATURE).unwrap();
        assert!(low.blocks.keys().all(|p| p[1] < v.y()));
        assert!((wood as usize) < v.wood_count() || v.wood_y(0) < 0);
    }
}
