//! The decoration of a "Poland" chunk: the world the object writers see, the objects a chunk gets and the order they
//! are written in (the Java biome features' order in the `vegetal_decoration` step: tree stand, dead wood,
//! understory, waterside zones, ground layer, aquatic plants; then the anthills of `top_layer_modification`).
//!
//! Stage R5a writes what the core already plans per object (trees through [`write_tree`](super::trees::write_tree)).
//! Which objects a chunk gets is the Java features' orchestration (`TreeStandFeature`, `DeadwoodFeature`,
//! `PlantLayerFeature`, `AnthillFeature`, `CreepingShrubFeature`, `TreeRoots`, `TreeMoss`, `TreeHop`), ported in
//! step R5b; until then [`ChunkObjects::plan`] returns no objects and the chunk keeps its bare surface.

use super::blocks::BlockKey;
use super::trees;
use pf_core::habitat::Species;
use pf_core::tree::{AgeClass, CrownLayer, TreeVoxels};

/// What a writer needs to know about a block before it replaces it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Probe {
    pub air: bool,
    /// In `#minecraft:replaceable_by_trees`.
    pub replaceable_by_trees: bool,
    /// In `#minecraft:leaves`.
    pub leaves: bool,
}

/// The generation region the writers work in (Horizon `ExternalFeatureWorld` in the adapter, a map in tests).
pub trait ObjectWorld {
    type Error;
    /// The world seed (the phase and marcescence rolls of the trees hash it).
    fn seed(&self) -> i64;
    /// Inclusive top block Y of the level (Java `getMaxY()`).
    fn max_y(&self) -> i32;
    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Self::Error>;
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
}

/// The objects of one chunk, in writing order.
#[derive(Clone, Debug, Default)]
pub struct ChunkObjects {
    pub objects: Vec<PlacedObject>,
}

impl ChunkObjects {
    /// The objects of chunk (chunk_x, chunk_z). Step R5b ports the Java features' orchestration here; the planners
    /// it calls (`TreeStandPlan`, `ForestStandMap`, `CrownTerritories`, `TreeShapePlan`, `DeadwoodPlan`, `RootPlan`,
    /// `CreepingShrubPlan`, `AnthillPlan`, the plant layer decisions) are in `pf-core` already.
    pub fn plan(_world: &super::world::PolandWorld, _chunk_x: i32, _chunk_z: i32) -> ChunkObjects {
        ChunkObjects::default()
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

/// An in-memory world for tests and tools: blocks by position, everything else air.
#[derive(Debug, Default)]
pub struct MapWorld {
    pub seed: i64,
    pub max_y: i32,
    pub blocks: std::collections::BTreeMap<[i32; 3], BlockKey>,
}

impl ObjectWorld for MapWorld {
    type Error = std::convert::Infallible;

    fn seed(&self) -> i64 {
        self.seed
    }

    fn max_y(&self) -> i32 {
        self.max_y
    }

    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Self::Error> {
        Ok(match self.blocks.get(&pos) {
            None => Probe { air: true, ..Probe::default() },
            Some(k) => Probe {
                air: false,
                replaceable_by_trees: k.name.ends_with("_leaves") || k.name == "minecraft:short_grass",
                leaves: k.name.ends_with("_leaves"),
            },
        })
    }

    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), Self::Error> {
        self.blocks.insert(pos, block.clone());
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
