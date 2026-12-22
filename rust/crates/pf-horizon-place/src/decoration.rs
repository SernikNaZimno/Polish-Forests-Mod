//! The decoration of a "Poland" chunk: the world the object writers see, and the order the objects are written in
//! (Java `PolandChunkGenerator.blendSoil`, then the biome features of the `vegetal_decoration` step: tree stand, dead
//! wood, understory, waterside zones, ground layer, aquatic plants; then the anthills of `top_layer_modification`).
//!
//! Stage R5b runs the soil blend and the tree stand ([`super::stand`]: the planned trees with their crown territories,
//! vacancies and ecotones, the procedural trees with their roots, moss and hop, the vanilla-shaped shrubs and the
//! creeping dwarf pine); stage R5b-2 the column layers ([`super::layers`]: dead wood and stumps, shrubs and small trees
//! of the understory, the waterside, ground and aquatic plants) and the anthills ([`super::anthills`]); stage R5c-1 the
//! Tatra details ([`super::tatra`]) between the layers and the anthills. The remaining
//! gaps are listed in `docs/rust-horizon/02-adapter.md`.

use super::blocks::BlockKey;
use super::habitats::Around;
use super::layers;
use super::trees;
use super::world::PolandWorld;
use pf_core::habitat::Species;
use pf_core::stand::plant_layer::ChunkEcotones;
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
    /// The update flags of the writes that follow (Java `setBlock(pos, state, flags)`), for a world that runs: a
    /// generation region has no updates, so the default ignores them.
    fn write_flags(&mut self, _flags: i32) {}
    /// The quart (biome cell) whose biome the block at `pos` has (Java `BiomeManager.getBiome`'s zoom). The default,
    /// for tests, takes the quart that holds the block; the adapter uses the vanilla zoom with the world's seed.
    fn biome_quart(&self, pos: [i32; 3]) -> [i32; 3] {
        pos.map(|v| v >> 2)
    }
    /// The first block Y above the highest motion-blocking block of column (x, z) (Java `getHeight(MOTION_BLOCKING)`):
    /// a block that blocks motion or holds a fluid. The default scans down from the top of the level; the adapter reads
    /// the chunk's heightmap.
    fn motion_blocking_top(&mut self, x: i32, z: i32) -> Result<i32, Self::Error> {
        let mut y = self.max_y();
        while y >= self.min_y() {
            let k = self.block([x, y, z])?;
            if !super::blocks::shape::fluid_empty(&k) || super::tatra::solid(&k) || k.name.ends_with("_leaves") {
                return Ok(y + 1);
            }
            y -= 1;
        }
        Ok(self.min_y())
    }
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
    /// Plants placed by each column layer (Java `ModFeatures.STATS`), by `Dispatcher` ordinal (block and feature
    /// plants; index 0, the tree stand, stays 0).
    pub layers: [u32; 6],
    /// Dead wood objects written, by `deadwood_plan::Kind` ordinal (log, snag, broken, windthrow, stump).
    pub deadwood: [u32; 5],
    /// Vanilla-shaped shrubs and dwarf pines of the layers.
    pub shrubs: u32,
    /// Lone procedural trees of the layers (stunted birches and pines, understory rowans).
    pub layer_trees: u32,
    /// Ground blocks turned into a rule's plant ground (mossy podzol, turf, sphagnum).
    pub plant_ground: u32,
    /// Anthills written.
    pub anthills: u32,
    /// Tatra details by `tatra::WATERFALLS` .. `tatra::BOULDERS`, and the anchors whose plan found no place
    /// (`tatra::REJECTED`).
    pub tatra: [u32; 6],
    /// Glacial erratics (block blobs) written.
    pub erratics: u32,
    /// Water turned into ice and snow layers laid by the top-layer freezing.
    pub ice: u32,
    pub snow: u32,
}

impl DecorationStats {
    /// Adds another chunk's counters.
    pub fn add(&mut self, o: &DecorationStats) {
        self.trees += o.trees;
        self.ice += o.ice;
        self.erratics += o.erratics;
        self.snow += o.snow;
        self.wood += o.wood;
        self.leaves += o.leaves;
        self.soil += o.soil;
        self.roots += o.roots;
        self.ground += o.ground;
        for (a, b) in self.layers.iter_mut().zip(o.layers) {
            *a += b;
        }
        for (a, b) in self.deadwood.iter_mut().zip(o.deadwood) {
            *a += b;
        }
        self.shrubs += o.shrubs;
        self.layer_trees += o.layer_trees;
        self.plant_ground += o.plant_ground;
        self.anthills += o.anthills;
        for (a, b) in self.tatra.iter_mut().zip(o.tatra) {
            *a += b;
        }
    }
}

/// The objects of one chunk, in writing order.
#[derive(Clone, Debug, Default)]
pub struct ChunkObjects {
    pub objects: Vec<PlacedObject>,
}

impl ChunkObjects {
    /// Decorates chunk (chunk_x, chunk_z) of the world: the soil blend, the tree stand, the five column layers and the
    /// anthills, as the Java generator and features do, reading and writing the world in their order (a tree's base
    /// check sees the trees written before it, also those of the neighbour chunks decorated earlier; a plant sees the
    /// trees and the plants of the earlier layers).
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
        // Step 2: the glacial erratics (before the trees, as in Java).
        stats.erratics = super::erratics::place(&around, w, chunk_x, chunk_z)?;
        let ecotones = ChunkEcotones::new(world.seed(), super::stand::region(forest, &around));
        super::stand::place(world, forest, &around, &ecotones, w, &mut stats)?;
        let cx = layers::Context { forest, around: &around };
        for layer in &forest.layers {
            layers::place(&cx, &ecotones, layer, w, &mut stats)?;
        }
        // `cave/glow_lichen` needs caves (none in a Horizon "Poland" world yet); then the Tatra details.
        super::tatra::place(world, &around, w, &mut stats)?;
        // Step 10: the top-layer freezing, then the anthills.
        let frozen = super::freeze::place(world, w, chunk_x, chunk_z)?;
        stats.ice = frozen.ice;
        stats.snow = frozen.snow;
        super::anthills::place(forest, &around, w, &mut stats)?;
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
    use super::plant_blocks::tags as pt;
    let path = name.split_once(':').map_or(name, |(_, p)| p);
    let leaves = path.ends_with("_leaves");
    let dirt = matches!(
        path,
        "dirt" | "grass_block" | "podzol" | "coarse_dirt" | "rooted_dirt" | "mycelium" | "moss_block" | "mud" | "mossy_podzol"
            | "sphagnum_block" | "rendzina" | "pale_moss_block" | "muddy_mangrove_roots"
    );
    let sand = matches!(path, "sand" | "red_sand" | "suspicious_sand");
    let ours = name.starts_with("polishforests:");
    match tag {
        tags::LEAVES => leaves,
        tags::LOGS => path.ends_with("_log") || path.ends_with("_wood"),
        tags::DIRT => dirt,
        tags::SAND => sand,
        tags::SUPPORTS_VEGETATION => dirt || path == "farmland",
        pt::SUPPORTS_DRY_VEGETATION => dirt || sand || path == "farmland" || path.ends_with("terracotta"),
        pt::SUPPORTS_SMALL_DRIPLEAF => matches!(path, "clay" | "moss_block"),
        pt::SUPPORTS_BIG_DRIPLEAF => dirt || matches!(path, "farmland" | "clay" | "moss_block"),
        pt::SUPPORTS_SUGAR_CANE => dirt || sand,
        pt::SUPPORTS_SUGAR_CANE_ADJACENTLY => path == "frosted_ice",
        pt::SUPPORTS_LILY_PAD => matches!(path, "ice" | "frosted_ice"),
        pt::CANNOT_SUPPORT_SEAGRASS => path == "magma_block",
        pt::SAPLINGS => path.ends_with("_sapling"),
        tags::CANNOT_REPLACE_BELOW_TREE_TRUNK => dirt && !matches!(path, "grass_block" | "mycelium"),
        super::erratics::CAN_PLACE_ON => super::erratics::can_place_on(name),
        tags::REPLACEABLE_BY_TREES => {
            leaves
                || if ours {
                    // The mod's additions to the tag (`data/minecraft/tags/block/replaceable_by_trees.json`): every
                    // ground plant, the hop, the carpets and the anthill.
                    super::plant_blocks::survival(name).is_some() || matches!(path, "hop" | "anthill")
                } else {
                    matches!(
                        path,
                        "short_grass" | "tall_grass" | "fern" | "large_fern" | "dead_bush" | "vine" | "glow_lichen" | "water"
                            | "hanging_roots" | "leaf_litter" | "bush" | "seagrass" | "tall_seagrass" | "firefly_bush"
                            | "short_dry_grass" | "tall_dry_grass" | "sunflower" | "lilac" | "rose_bush" | "peony"
                            | "pitcher_plant" | "moss_carpet"
                    )
                }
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
