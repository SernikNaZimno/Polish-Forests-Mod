//! The chunk habitats the Java features read (`ChunkHabitats`, attached to a chunk by `PolandChunkGenerator.fill`):
//! the habitat codes, the top ground block and the water surface of the surface plan (after the bank shelf and the
//! micro-relief, so trees stand on hummocks and not in puddles), and O and P at the chunk centre.
//!
//! A "Poland" world in Horizon has no structure mask, no caves and no blocked columns (R5): the piece and building
//! distances are "far", `caveOpened` and `blocked` are false everywhere, as in Java's `computeHabitats` without
//! structures and caves.

use super::world::{ChunkPlan, PolandWorld};
use pf_core::landscape::ColumnSample;
use pf_core::stand::plant_layer;
use pf_core::tree::tree_request::{self, Ground};
use std::sync::Arc;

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
        }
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

    /// The ground of a column for the roots (`Around.rootGround`): its top, or unknown for a column with water.
    pub fn root_ground(&self, x: i32, z: i32) -> i32 {
        match self.at(x, z) {
            None => tree_request::UNKNOWN,
            Some(h) => {
                let i = ChunkHabitats::index(x & 15, z & 15);
                if h.has_water(i) { tree_request::UNKNOWN } else { h.top[i] as i32 }
            }
        }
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

/// `DeadwoodFeature.Ground`: the top of a column, unknown over water (no wood over water).
pub struct DryGround<'a>(pub &'a Around);

impl Ground for DryGround<'_> {
    fn top(&self, x: i32, z: i32) -> i32 {
        self.0.root_ground(x, z)
    }
}
