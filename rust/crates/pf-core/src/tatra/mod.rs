//! The planners of the Tatra details (Java package `worldgen.feature.tatra`, step TT6): where the anchors are
//! (`TatraSites`), and the plans of a waterfall and a karst spring (`WaterPlan` with the flow model `FluidSim`), of a
//! cave mouth (`MouthPlan`), of a shepherd's hut (`HutPlan`) and of a boulder (`BoulderPlan`), read over the ground a
//! [`TerrainView`] holds. Pure functions of the seed and the ground; the feature that writes the blocks is
//! `pf-horizon-place::tatra`.

mod fluid;
mod plans;
mod sites;

pub use fluid::{contained, stray};
pub use plans::{boulder, hut, hut_plan, MAX_RADIUS, mouth, mouth_at, spring, unit, waterfall, waterfall_at, HutPlanResult, MouthPlanResult, WaterPlanResult};
pub use sites::{block_slope, cell_chunks, exists, find, in_chunk, nearest, open_land, site, Kind, Site, EXTENT, MARGIN, WATERFALL_MAX_HEIGHT};

use std::collections::HashMap;

/// What a planner puts into a cell (`Piece`); the feature turns it into a block state. `param` of a [`Placement`]: for
/// [`Piece::Stairs`] the direction the stairs face (0 north, 1 east, 2 south, 3 west), for [`Piece::Log`] the axis (0
/// along x, 1 along z), for [`Piece::Lichen`] the number of segments (2-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Air,
    Rock,
    Scree,
    Source,
    FlowLip,
    Fall,
    Lichen,
    Planks,
    Log,
    Stairs,
    Hay,
}

impl Piece {
    /// Whether the piece is water.
    pub fn water(self) -> bool {
        matches!(self, Piece::Source | Piece::FlowLip | Piece::Fall)
    }

    /// The Java enum name (golden files).
    pub fn name(self) -> &'static str {
        match self {
            Piece::Air => "AIR",
            Piece::Rock => "ROCK",
            Piece::Scree => "SCREE",
            Piece::Source => "SOURCE",
            Piece::FlowLip => "FLOW_LIP",
            Piece::Fall => "FALL",
            Piece::Lichen => "LICHEN",
            Piece::Planks => "PLANKS",
            Piece::Log => "LOG",
            Piece::Stairs => "STAIRS",
            Piece::Hay => "HAY",
        }
    }
}

/// A piece in a world cell (`Placement`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub piece: Piece,
    pub param: i32,
}

impl Placement {
    pub fn key(&self) -> i64 {
        pack(self.x, self.y, self.z)
    }
}

const XZ_BIAS: i32 = 1 << 21;
const Y_BIAS: i32 = 1 << 19;

/// `Cells.pack`: x and z within 2^21, Y within 2^19.
pub fn pack(x: i32, y: i32, z: i32) -> i64 {
    ((x + XZ_BIAS) as i64) << 42 | ((z + XZ_BIAS) as i64) << 20 | (y + Y_BIAS) as i64
}

pub fn cell_x(key: i64) -> i32 {
    ((key as u64 >> 42) as i32) - XZ_BIAS
}

pub fn cell_z(key: i64) -> i32 {
    (((key as u64 >> 20) & ((1u64 << 22) - 1)) as i32) - XZ_BIAS
}

pub fn cell_y(key: i64) -> i32 {
    ((key & ((1i64 << 20) - 1)) as i32) - Y_BIAS
}

/// `Dirs`: 0 north (-z), 1 east (+x), 2 south (+z), 3 west (-x).
pub const DX: [i32; 4] = [0, 1, 0, -1];
pub const DZ: [i32; 4] = [-1, 0, 1, 0];

pub fn opposite(d: usize) -> usize {
    (d + 2) & 3
}

/// The direction a quarter turn clockwise (north to east).
pub fn right(d: usize) -> usize {
    (d + 1) & 3
}

/// A read outside the window of the region (`TatraDetailsFeature.Region.OutOfWindow`): the plan is rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutOfWindow;

pub type Read<T> = Result<T, OutOfWindow>;

/// `TerrainView`: the ground the planners read, the planned top of each column (without trees) and the blocks of the
/// region. Reads may fail outside the region's window.
pub trait TerrainView {
    /// Y of the top ground block of the column (planned surface, without trees).
    fn top(&mut self, x: i32, z: i32) -> Read<i32>;
    /// Whether the cell is solid ground or rock (blocks motion, not a tree, not a plant).
    fn solid(&mut self, x: i32, y: i32, z: i32) -> Read<bool>;
    /// Whether the cell holds water or lava.
    fn fluid(&mut self, x: i32, y: i32, z: i32) -> Read<bool>;
    /// Whether a plan may write the column (its own chunk). True by default.
    fn writable(&self, _x: i32, _z: i32) -> bool {
        true
    }
    /// Whether the cell holds a log, which a plan must not cut. False by default.
    fn log(&mut self, _x: i32, _y: i32, _z: i32) -> Read<bool> {
        Ok(false)
    }
    /// The lowest cell of the world.
    fn min_y(&self) -> i32 {
        -64
    }
}

/// `PlanBuilder`: the placements of one plan, one per cell, in the order of the first write of the cell (a
/// `LinkedHashMap`: a later piece replaces an earlier one in place).
#[derive(Clone, Debug, Default)]
pub struct PlanBuilder {
    index: HashMap<i64, usize>,
    cells: Vec<Placement>,
}

impl PlanBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, x: i32, y: i32, z: i32, piece: Piece) {
        self.set_param(x, y, z, piece, 0);
    }

    pub fn set_param(&mut self, x: i32, y: i32, z: i32, piece: Piece, param: i32) {
        let p = Placement { x, y, z, piece, param };
        match self.index.get(&p.key()) {
            Some(&i) => self.cells[i] = p,
            None => {
                self.index.insert(p.key(), self.cells.len());
                self.cells.push(p);
            }
        }
    }

    /// Puts the piece only where the cell has none yet.
    pub fn set_if_absent(&mut self, x: i32, y: i32, z: i32, piece: Piece, param: i32) {
        if !self.has(x, y, z) {
            self.set_param(x, y, z, piece, param);
        }
    }

    pub fn has(&self, x: i32, y: i32, z: i32) -> bool {
        self.index.contains_key(&pack(x, y, z))
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> Option<Placement> {
        self.index.get(&pack(x, y, z)).map(|&i| self.cells[i])
    }

    pub fn size(&self) -> usize {
        self.cells.len()
    }

    pub fn build(&self) -> Vec<Placement> {
        self.cells.clone()
    }
}

/// `Fit.fits`: every cell of the plan lies in a writable column (a tunnel's air under the ground may cross, `buried`) and
/// no trunk stands in a planned column from its lowest cell to the cell above its highest one.
pub fn fits(t: &mut dyn TerrainView, plan: &[Placement], buried: bool) -> Read<bool> {
    let mut columns: HashMap<i64, [i32; 4]> = HashMap::new();
    let mut order: Vec<i64> = Vec::new();
    for p in plan {
        if !t.writable(p.x, p.z) && !(buried && p.piece == Piece::Air && p.y < t.top(p.x, p.z)?) {
            return Ok(false);
        }
        let k = pack(p.x, 0, p.z);
        match columns.get_mut(&k) {
            Some(a) => {
                a[0] = a[0].min(p.y);
                a[1] = a[1].max(p.y);
            }
            None => {
                columns.insert(k, [p.y, p.y, p.x, p.z]);
                order.push(k);
            }
        }
    }
    // Java walks a HashMap; any trunk rejects, so the order only decides which read fails first outside the window.
    for k in order {
        let c = columns[&k];
        for y in c[0]..=c[1] + 1 {
            if t.log(c[2], y, c[3])? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
