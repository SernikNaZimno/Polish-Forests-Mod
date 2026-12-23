//! The chunk habitats the Java features read (`ChunkHabitats`, attached to a chunk by `PolandChunkGenerator.fill`):
//! the habitat codes, the top ground block and the water surface of the surface plan (after the bank shelf and the
//! micro-relief, so trees stand on hummocks and not in puddles), and O and P at the chunk centre.
//!
//! The generator keeps the final habitats of a chunk (R5d-3, [`PolandWorld::keep_final_habitats`]): the plan after the
//! structure beard, the vegetation mask of the structure pieces and the columns the caves opened. Habitats computed
//! again from the plan alone (Java `computeHabitats`) have no pieces and no opened columns. A "Poland" world has no
//! blocked columns and no open land with trees: those masks belong to the world type "Default + Polish Forests"
//! ([`super::vanilla_forests`]).

use super::world::{ChunkPlan, PolandWorld};
use pf_core::landscape::ColumnSample;
use pf_core::stand::plant_layer;
use pf_core::surface::structure_ground;
use pf_core::tree::tree_request::{self, Ground};
use std::sync::Arc;

/// `TreeStandFeature.BUILDING_GAP`: least distance of a placeholder trunk from a building piece.
pub const BUILDING_GAP: i32 = 5;
/// `TreeStandFeature.PIECE_GAP`: least distance of a trunk (and of dead wood, mounds) from any structure piece.
pub const PIECE_GAP: i32 = 2;
/// `PlantLayerFeature.FEATURE_GAP` (also `DeadwoodFeature.PIECE_GAP`): plants placed by a feature and dead wood keep
/// this distance from structure pieces.
pub const FEATURE_GAP: i32 = 3;
/// `TreeStandFeature.MIN_CROWN_GAP`.
pub const MIN_CROWN_GAP: i32 = 3;
/// `TreeStandFeature.CROWN_BUILDING_GAP`: the crowns leave out columns this near a building piece.
pub const CROWN_BUILDING_GAP: i32 = 1;

/// No water in a column (`ChunkHabitats.NO_WATER`).
pub const NO_WATER: i16 = i16::MIN;

/// The habitats of one chunk (columns `i = x << 4 | z`).
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkHabitats {
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub codes: [i32; 256],
    pub top: [i16; 256],
    pub water: [i16; 256],
    pub oceanicity: f32,
    pub mountain_influence: f32,
    /// The vegetation mask of the structure pieces (`StructureGround`: building distance in the high nibble, any-piece
    /// distance in the low nibble).
    pub structures: [u8; 256],
    /// The columns whose top ground block the caves took away (step J1), one bit per column.
    pub cave_opened: [u64; 4],
    /// The columns the mod places nothing on (Java `ChunkHabitats.blocked`, world type "Default + Polish Forests": a
    /// vanilla biome, too steep, no soil), one bit per column; none in a "Poland" world.
    pub blocked: [u64; 4],
    /// The blocked columns of the open land with trees that take the planner's trees (Java `openTrees`, step DR4-lite).
    pub open_trees: [u64; 4],
}

impl ChunkHabitats {
    /// The habitats of a chunk plan; `center` is the model's sample of the column (8, 8).
    pub fn of(plan: &ChunkPlan, center: &ColumnSample) -> Self {
        let mut top = [0i16; 256];
        let mut water = [NO_WATER; 256];
        for i in 0..256 {
            top[i] = plan.surface.top(i) as i16;
            if plan.surface.wet(i) {
                water[i] = plan.surface.water_top(i) as i16;
            }
        }
        ChunkHabitats {
            chunk_x: plan.chunk_x,
            chunk_z: plan.chunk_z,
            codes: plan.codes,
            top,
            water,
            oceanicity: center.region.oceanicity as f32,
            mountain_influence: center.region.mountain_influence as f32,
            structures: [structure_ground::NO_PIECES; 256],
            cave_opened: plan.caves.as_ref().map_or([0; 4], |caves| caves.opened(&plan.surface)),
            blocked: [0; 4],
            open_trees: [0; 4],
        }
    }

    /// Whether the mod places nothing on the column (Java `blocked`).
    pub fn blocked(&self, i: usize) -> bool {
        self.blocked[i >> 6] >> (i & 63) & 1 != 0
    }

    /// Whether the column is open land with trees (Java `openTrees`).
    pub fn open_trees(&self, i: usize) -> bool {
        self.open_trees[i >> 6] >> (i & 63) & 1 != 0
    }

    /// Whether any column is open land with trees (Java `anyOpenTrees`).
    pub fn any_open_trees(&self) -> bool {
        self.open_trees.iter().any(|&b| b != 0)
    }

    /// Distance of the column to the nearest building piece of a structure (blocks, 15 = none nearby).
    pub fn building_distance(&self, i: usize) -> i32 {
        structure_ground::building(self.structures[i])
    }

    /// Distance of the column to the nearest structure piece of any kind, also a street (blocks, 15 = none nearby).
    pub fn piece_distance(&self, i: usize) -> i32 {
        structure_ground::any(self.structures[i])
    }

    /// Whether a cave entrance took away the top ground block of the column (step J1).
    pub fn cave_opened(&self, i: usize) -> bool {
        self.cave_opened[i >> 6] >> (i & 63) & 1 != 0
    }

    /// Whether a cave entrance took away the top of any column of the chunk.
    pub fn any_cave_opened(&self) -> bool {
        self.cave_opened.iter().any(|&b| b != 0)
    }

    pub fn index(x: i32, z: i32) -> usize {
        (x << 4 | z) as usize
    }

    pub fn has_water(&self, i: usize) -> bool {
        self.water[i] > self.top[i]
    }

    /// Water depth of a column (0: dry), as `VegetationColumns.waterDepth`.
    pub fn water_depth(&self, i: usize) -> i32 {
        if self.has_water(i) { self.water[i] as i32 - self.top[i] as i32 } else { 0 }
    }

    pub fn min_x(&self) -> i32 {
        self.chunk_x.wrapping_shl(4)
    }

    pub fn min_z(&self) -> i32 {
        self.chunk_z.wrapping_shl(4)
    }

    /// The view the plant layer decisions of the core read.
    pub fn view(&self) -> plant_layer::ChunkHabitats<'_> {
        plant_layer::ChunkHabitats { codes: &self.codes, top: &self.top, water: &self.water }
    }
}

/// The habitats of a chunk and its 8 neighbours (Java `TreeStandFeature.Around`, `DeadwoodFeature.Ground`,
/// `VegetationColumns.Neighbors`): in Java the neighbours of a chunk being decorated always carry theirs.
#[derive(Clone, Debug)]
pub struct Around {
    pub chunk_x: i32,
    pub chunk_z: i32,
    chunks: [Arc<ChunkHabitats>; 9],
}

impl Around {
    pub fn new(world: &PolandWorld, chunk_x: i32, chunk_z: i32, min_y: i32, max_y: i32) -> Self {
        let chunks = std::array::from_fn(|n| {
            let (dx, dz) = (n as i32 / 3 - 1, n as i32 % 3 - 1);
            world.habitats(chunk_x + dx, chunk_z + dz, min_y, max_y)
        });
        Around { chunk_x, chunk_z, chunks }
    }

    /// The chunk (chunk_x, chunk_z) and its neighbours from habitats kept elsewhere (the world type "Default + Polish
    /// Forests"), neighbour `n = (dx + 1) * 3 + dz + 1`.
    pub fn of_chunks(chunk_x: i32, chunk_z: i32, chunks: [Arc<ChunkHabitats>; 9]) -> Self {
        Around { chunk_x, chunk_z, chunks }
    }

    /// The chunk being decorated.
    pub fn own(&self) -> &ChunkHabitats {
        &self.chunks[4]
    }

    /// Neighbour `n = (dx + 1) * 3 + dz + 1`.
    pub fn chunk(&self, n: usize) -> &ChunkHabitats {
        &self.chunks[n]
    }

    /// The habitats of the chunk holding world column (x, z), or `None` beyond the 8 neighbours.
    pub fn at(&self, x: i32, z: i32) -> Option<&ChunkHabitats> {
        let dx = (x >> 4) - self.chunk_x;
        let dz = (z >> 4) - self.chunk_z;
        if !(-1..=1).contains(&dx) || !(-1..=1).contains(&dz) {
            return None;
        }
        Some(&self.chunks[((dx + 1) * 3 + dz + 1) as usize])
    }

    /// The codes of the 9 chunks for an ecotone region.
    pub fn codes(&self) -> [Option<&[i32]>; 9] {
        std::array::from_fn(|n| Some(&self.chunks[n].codes[..]))
    }

    /// The views of the 9 chunks for the plant layer columns.
    pub fn views(&self) -> [Option<plant_layer::ChunkHabitats<'_>>; 9] {
        std::array::from_fn(|n| Some(self.chunks[n].view()))
    }

    /// The ground of a column for the roots (`Around.rootGround`): its top, or unknown for a column with water, on or
    /// near a structure piece (`PIECE_GAP`), opened by a cave or blocked (but the open land with trees).
    pub fn root_ground(&self, x: i32, z: i32) -> i32 {
        match self.at(x, z) {
            None => tree_request::UNKNOWN,
            Some(h) => {
                let i = ChunkHabitats::index(x & 15, z & 15);
                if h.has_water(i) || h.piece_distance(i) <= PIECE_GAP || h.cave_opened(i) || h.blocked(i) && !h.open_trees(i) {
                    tree_request::UNKNOWN
                } else {
                    h.top[i] as i32
                }
            }
        }
    }

    /// Whether world column (x, z) is in the structure mask of the crowns (`Around.structure`): by a building or on a
    /// piece.
    pub fn structure(&self, x: i32, z: i32) -> bool {
        self.at(x, z).is_some_and(|h| {
            let i = ChunkHabitats::index(x & 15, z & 15);
            h.building_distance(i) <= CROWN_BUILDING_GAP || h.piece_distance(i) == 0
        })
    }

    /// Whether world column (x, z) lies in the chunk being decorated (`DeadwoodFeature.Ground.known`).
    pub fn known(&self, x: i32, z: i32) -> bool {
        (x >> 4) == self.chunk_x && (z >> 4) == self.chunk_z
    }
}

impl Ground for Around {
    fn top(&self, x: i32, z: i32) -> i32 {
        self.at(x, z).map_or(tree_request::UNKNOWN, |h| h.top[ChunkHabitats::index(x & 15, z & 15)] as i32)
    }

    fn water(&self, x: i32, z: i32) -> bool {
        self.at(x, z).is_some_and(|h| h.has_water(ChunkHabitats::index(x & 15, z & 15)))
    }
}

/// `DeadwoodFeature.Ground`: the top of a column, unknown over water, on or near a structure piece
/// ([`FEATURE_GAP`]), over a top a cave took away or on a blocked column (dead wood, creeping shrubs).
pub struct DryGround<'a>(pub &'a Around);

impl Ground for DryGround<'_> {
    fn top(&self, x: i32, z: i32) -> i32 {
        match self.0.at(x, z) {
            None => tree_request::UNKNOWN,
            Some(h) => {
                let i = ChunkHabitats::index(x & 15, z & 15);
                if h.has_water(i) || h.piece_distance(i) <= FEATURE_GAP || h.cave_opened(i) || h.blocked(i) {
                    tree_request::UNKNOWN
                } else {
                    h.top[i] as i32
                }
            }
        }
    }
}

/// `TreeStandFeature.Around.rootGround` as a ground for the roots of the stand's trees.
pub struct RootGround<'a>(pub &'a Around);

impl Ground for RootGround<'_> {
    fn top(&self, x: i32, z: i32) -> i32 {
        self.0.root_ground(x, z)
    }
}
