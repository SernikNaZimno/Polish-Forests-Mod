//! `ChunkSurface`: the surface plan of a chunk (docs/03-m2-biomy.md §7), the output of
//! [`SurfaceBuilder::build`](super::surface_builder::SurfaceBuilder::build): per column the top block, the water, the
//! soil profile, the flags of the shelf and the micro-relief, the rock boundaries; [`ChunkSurface::material`] answers
//! the material of any block of a column.

use super::material::Material;
use super::soil_blocks;
use crate::landscape::Substrate;

/// No water in the column.
pub const NO_WATER: i32 = i32::MIN;

/// The column was lowered by the bank shelf.
pub const SHELF: i32 = 1;
/// A dry shore column next to water.
pub const SHORE: i32 = 2;
/// A puddle (water source on the lowered top).
pub const PUDDLE: i32 = 4;
/// A puddle place that could not hold water (mud instead).
pub const PUDDLE_MUD: i32 = 8;
/// A hummock (one block higher).
pub const HUMMOCK: i32 = 16;
/// The shore belt of a bed.
pub const SHORE_BED: i32 = 32;

/// The surface plan of a chunk (columns `i = x << 4 | z`).
#[derive(Clone, Debug)]
pub struct ChunkSurface {
    pub(crate) top: [i32; 256],
    pub(crate) water_top: [i32; 256],
    pub(crate) model_top: [i32; 256],
    pub(crate) model_water: [i32; 256],
    pub(crate) rock_top: [i32; 256],
    pub(crate) bedrock_top: [i32; 256],
    pub(crate) deep_rock_y: [i32; 256],
    pub(crate) profile: [i32; 256],
    pub(crate) flags: [i32; 256],
    pub(crate) substrate: [u8; 256],
    pub(crate) band_offset: [i32; 256],
    pub(crate) gravel_patch: [bool; 256],
    pub(crate) rock: [Option<Material>; 256],
}

impl ChunkSurface {
    pub(crate) fn new() -> Self {
        ChunkSurface {
            top: [0; 256],
            water_top: [0; 256],
            model_top: [0; 256],
            model_water: [0; 256],
            rock_top: [0; 256],
            bedrock_top: [0; 256],
            deep_rock_y: [0; 256],
            profile: [0; 256],
            flags: [0; 256],
            substrate: [0; 256],
            band_offset: [0; 256],
            gravel_patch: [false; 256],
            rock: [None; 256],
        }
    }

    /// Y of the topmost solid block of the column.
    pub fn top(&self, i: usize) -> i32 {
        self.top[i]
    }

    /// Y of the topmost water block, or [`NO_WATER`].
    pub fn water_top(&self, i: usize) -> i32 {
        self.water_top[i]
    }

    pub fn wet(&self, i: usize) -> bool {
        self.water_top[i] > self.top[i]
    }

    /// The top of the landscape model, before the shelf and the micro-relief.
    pub fn model_top(&self, i: usize) -> i32 {
        self.model_top[i]
    }

    pub fn model_water(&self, i: usize) -> i32 {
        self.model_water[i]
    }

    pub fn flags(&self, i: usize) -> i32 {
        self.flags[i]
    }

    pub fn profile(&self, i: usize) -> i32 {
        self.profile[i]
    }

    pub fn top_material(&self, i: usize) -> Material {
        self.material(i, self.top[i])
    }

    /// The highest top or water block of the chunk.
    pub fn highest(&self) -> i32 {
        (0..256).fold(i32::MIN, |h, i| h.max(self.top[i].max(self.water_top[i])))
    }

    /// The material of the block at y of column i.
    pub fn material(&self, i: usize, y: i32) -> Material {
        let t = self.top[i];
        if y > t {
            return if y <= self.water_top[i] { Material::WATER } else { Material::AIR };
        }
        if y <= self.bedrock_top[i] {
            return Material::BEDROCK;
        }
        if y > self.rock_top[i] {
            let depth = t - y;
            let p = self.profile[i];
            if depth == 0 {
                return soil_blocks::top(p);
            }
            let l1 = soil_blocks::layer1_depth(p);
            if depth <= l1 {
                return soil_blocks::layer1(p);
            }
            if depth <= l1 + soil_blocks::layer2_depth(p) {
                return soil_blocks::layer2(p);
            }
            return deposit(Substrate::of(self.substrate[i] as usize), depth, self.gravel_patch[i]);
        }
        if y < self.deep_rock_y[i] {
            return Material::DEEPSLATE;
        }
        if let Some(r) = self.rock[i] {
            return r;
        }
        if self.substrate[i] as usize == Substrate::FLYSCH.ordinal() {
            return if (y.wrapping_add(self.band_offset[i])).rem_euclid(9) < 3 { Material::ANDESITE } else { Material::STONE };
        }
        Material::STONE
    }

    /// Bounds for [`uniform_rock`]: highest bedrock top, lowest rock top, lowest and highest deepslate boundary, and
    /// 1 when some column has flysch or Tatra rock.
    pub fn rock_bounds(&self) -> [i32; 5] {
        let mut b = [i32::MIN, i32::MAX, i32::MAX, i32::MIN, 0];
        for i in 0..256 {
            b[0] = b[0].max(self.bedrock_top[i]);
            b[1] = b[1].min(self.rock_top[i]);
            b[2] = b[2].min(self.deep_rock_y[i]);
            b[3] = b[3].max(self.deep_rock_y[i]);
            if self.substrate[i] as usize == Substrate::FLYSCH.ordinal() || self.rock[i].is_some() {
                b[4] = 1;
            }
        }
        b
    }

    /// Moves the top of a column (the ground of a structure), the rock top down with it.
    pub fn adjust_top(&mut self, i: usize, new_top: i32) {
        let t = self.top[i];
        if new_top < t {
            self.rock_top[i] = self.bedrock_top[i].max(self.rock_top[i] - (t - new_top));
        }
        self.top[i] = new_top;
    }

    /// Blocks of loose cover above the rock.
    pub fn cover_blocks(&self, i: usize) -> i32 {
        0.max(self.top[i] - self.rock_top[i])
    }
}

/// The material of a whole section of 16 blocks from y0 in every column, or `None`.
pub fn uniform_rock(y0: i32, bounds: &[i32; 5]) -> Option<Material> {
    let y1 = y0 + 15;
    if y0 <= bounds[0] || y1 > bounds[1] {
        return None;
    }
    if y1 < bounds[2] {
        return Some(Material::DEEPSLATE);
    }
    if y0 >= bounds[3] && bounds[4] == 0 {
        return Some(Material::STONE);
    }
    None
}

/// The deposit under the soil profile.
pub fn deposit(sub: Substrate, depth: i32, gravel_patch: bool) -> Material {
    use Material::*;
    match sub {
        Substrate::SAND | Substrate::BEACH_SAND => SAND,
        Substrate::RIVERBED => {
            if depth < 3 && gravel_patch {
                GRAVEL
            } else {
                SAND
            }
        }
        Substrate::LAKE_MUD => {
            if depth < 2 {
                MUD
            } else {
                CLAY
            }
        }
        Substrate::PEAT => {
            if depth < 3 {
                MUD
            } else {
                CLAY
            }
        }
        Substrate::ALLUVIUM => {
            if depth < 4 {
                DIRT
            } else {
                SAND
            }
        }
        Substrate::GLACIAL_TILL => {
            if depth < 3 {
                DIRT
            } else {
                CLAY
            }
        }
        Substrate::FLYSCH => {
            if depth < 2 {
                DIRT
            } else {
                COARSE_DIRT
            }
        }
        Substrate::GRANITE | Substrate::CRYSTALLINE | Substrate::LIMESTONE | Substrate::DOLOMITE => {
            if depth < 2 {
                DIRT
            } else {
                GRAVEL
            }
        }
    }
}
