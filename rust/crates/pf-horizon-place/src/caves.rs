//! The game-independent half of the vanilla caves under the "Poland" terrain (Java `worldgen/cave/PolandCaves`,
//! `ColumnField`, `CaveCarving` and the depth of `CaveBiomes`; step J1, user decision CP-C.4): the model columns the
//! cave density reads, the water guard of the beds, the record of the carved blocks and the finish of the ceilings and
//! floors. The density functions, the aquifer and the carvers are Horizon's (`pf-horizon::caves`), fed by this module.

use super::world::{ChunkPlan, PolandWorld};
use pf_core::landscape::ColumnSample;
use pf_core::noise::Noise;
use pf_core::surface::chunk_surface::{ChunkSurface, NO_WATER};
use pf_core::surface::surface_builder;
use pf_core::surface::Material;

/// Least number of ground blocks between a cave and the bed of the water of its column or its neighbours.
pub const WATER_ROOF: i32 = 4;
/// Height of the volumes in which the density is sampled (a multiple of the vanilla cell height 8).
pub const SLAB: i32 = 64;
/// The vanilla overworld lava level (`NoiseBasedChunkGenerator.createFluidPicker`).
pub const LAVA_LEVEL: i32 = -54;

/// Vanilla sloped cheese per block below the surface (`CaveDensity.SLOPE_PER_BLOCK`: 4 · 5 / 128).
pub const SLOPE_PER_BLOCK: f32 = 4.0 * 5.0 / 128.0;
/// Step TT6: how much of the final density the full karst takes off below the fade.
pub const KARST_STRENGTH: f32 = 0.05;
/// Step TT6: the karst fades in from this many blocks under the surface ...
pub const KARST_FADE_FROM: i32 = 12;
/// ... to this many.
pub const KARST_FADE_TO: i32 = 36;
/// The vanilla lower limit of the noodle caves, 4 blocks above the world bottom.
pub const NOODLE_ABOVE_BOTTOM: i32 = 4;
/// Typical Y of the top block of a vanilla plain, the reference of the big entrances' gradient by depth.
pub const VANILLA_SURFACE_Y: i32 = 70;

/// `CaveBiomes`: vanilla depth per block below the surface.
pub const DEPTH_PER_BLOCK: f32 = 1.0 / 128.0;
/// `CaveBiomes`: largest depth counted.
pub const MAX_DEPTH: f32 = 2.5;
/// `CaveBiomes`: spacing of the lattice of the smoothed top.
pub const LATTICE: i32 = 64;
/// `CaveBiomes.Relief`: amplitude and wavelength (blocks).
pub const RELIEF_BLOCKS: f64 = 48.0;
pub const RELIEF_WAVELENGTH: f64 = 48.0;

/// `ColumnField.DEPTH`: the vanilla sloped cheese below a column whose top block is at `top`.
pub fn depth(top: f32, y: i32) -> f32 {
    SLOPE_PER_BLOCK * (top + 1.0 - y as f32)
}

/// `CaveBiomes.depth`: the vanilla depth parameter at Y below the smoothed top.
pub fn biome_depth(smooth_top: f32, y: i32) -> f32 {
    MAX_DEPTH.min((smooth_top + 1.0 - y as f32) * DEPTH_PER_BLOCK)
}

/// `PolandCaves.guardBelow`: highest Y a cave may reach under the lowest water bed of a 3 × 3 neighbourhood.
pub fn guard_below(lowest_bed: i32) -> i32 {
    if lowest_bed == i32::MAX { i32::MAX } else { lowest_bed - WATER_ROOF }
}

/// `PolandCaves.carvable`: whether a cave may take a block of the plan.
pub fn carvable(m: Material) -> bool {
    !matches!(m, Material::AIR | Material::WATER | Material::LAVA | Material::BEDROCK)
}

/// `CaveCarving.isCave`: air or a fluid of the aquifers.
pub fn is_cave(m: Material) -> bool {
    matches!(m, Material::AIR | Material::WATER | Material::LAVA)
}

/// `CaveBiomes.smoothTop`: the bilinear interpolation of the tops at the corners of the column's lattice cell.
pub fn smooth_top(tops: &mut impl FnMut(i32, i32) -> i32, x: i32, z: i32) -> f32 {
    let x0 = x.div_euclid(LATTICE) * LATTICE;
    let z0 = z.div_euclid(LATTICE) * LATTICE;
    let fx = (x - x0) as f32 / LATTICE as f32;
    let fz = (z - z0) as f32 / LATTICE as f32;
    let t00 = tops(x0, z0) as f32;
    let t10 = tops(x0 + LATTICE, z0) as f32;
    let t01 = tops(x0, z0 + LATTICE) as f32;
    let t11 = tops(x0 + LATTICE, z0 + LATTICE) as f32;
    t00 + fx * (t10 - t00) + fz * (t01 - t00) + fx * fz * (t00 - t10 - t01 + t11)
}

/// `CaveBiomes.Relief`: the relief of the level from which the cave biomes count their depth.
#[derive(Clone, Debug)]
pub struct Relief {
    noise: Noise,
}

impl Relief {
    pub fn new(seed: i64) -> Self {
        Relief { noise: Noise::new(seed).derive("cave_biomes.relief") }
    }

    /// Blocks by which the level of column (x, z) lies above the smoothed top.
    pub fn offset(&self, x: i32, z: i32) -> f32 {
        (RELIEF_BLOCKS * self.noise.fbm(x as f64, z as f64, RELIEF_WAVELENGTH, 3, 0.5)) as f32
    }

    /// The level of column (x, z): the smoothed top plus the relief.
    pub fn level(&self, tops: &mut impl FnMut(i32, i32) -> i32, x: i32, z: i32) -> f32 {
        smooth_top(tops, x, z) + self.offset(x, z)
    }
}

/// `PolandCaves.Columns` of the generator (`PolandChunkGenerator.caveColumns`): the model summaries of the columns, the
/// chunk's own from its samples, the others from the surface builder's shared cache.
pub struct Columns<'a> {
    world: &'a PolandWorld,
    samples: Option<(&'a [ColumnSample], i32, i32)>,
    min_y: i32,
    max_y: i32,
    last: Option<((i32, i32), i32)>,
}

impl<'a> Columns<'a> {
    /// `samples`: the 256 samples of the chunk at (`min_x`, `min_z`), index x · 16 + z, or none.
    pub fn new(world: &'a PolandWorld, samples: Option<(&'a [ColumnSample], i32, i32)>, min_y: i32, max_y: i32) -> Self {
        Columns { world, samples, min_y, max_y, last: None }
    }

    fn summary(&mut self, x: i32, z: i32) -> i32 {
        if let Some((key, s)) = self.last
            && key == (x, z)
        {
            return s;
        }
        let b = self.world.surface_builder();
        let own = self.samples.and_then(|(samples, min_x, min_z)| {
            let (dx, dz) = (x - min_x, z - min_z);
            ((0..16).contains(&dx) && (0..16).contains(&dz)).then(|| &samples[(dx * 16 + dz) as usize])
        });
        let s = match own {
            Some(sample) => b.summary(sample, self.min_y, self.max_y),
            None => {
                let world = self.world;
                b.cached_summary(x, z, &|x, z| world.sample(x, z), self.min_y, self.max_y)
            }
        };
        self.last = Some(((x, z), s));
        s
    }

    /// Y of the top ground block of the model column.
    pub fn top(&mut self, x: i32, z: i32) -> i32 {
        surface_builder::summary_top(self.summary(x, z))
    }

    /// Y of the top water block of the model column, or [`NO_WATER`].
    pub fn water(&mut self, x: i32, z: i32) -> i32 {
        surface_builder::summary_water(self.summary(x, z))
    }

    /// Step TT2: whether the caves of the column hold no water above the sea level (the Tatra rocks).
    pub fn dry_above(&self, x: i32, z: i32) -> bool {
        let m = self.world.model();
        let (x, z) = (x as f64, z as f64);
        m.has_tatra() && m.tatra_near(x, z, x, z) && m.tatra_rock(x, z)
    }

    /// Step TT6: the karst of the column 0-1.
    pub fn karst(&self, x: i32, z: i32) -> f32 {
        let m = self.world.model();
        let (x, z) = (x as f64, z as f64);
        if m.has_tatra() && m.tatra_near(x, z, x, z) { m.karst(x, z) as f32 } else { 0.0 }
    }
}

/// `PolandChunkGenerator.edgeNear`: the border columns of the chunk whose neighbours beyond it may hold water.
pub fn edge_near(world: &PolandWorld, samples: &[ColumnSample], surface: &ChunkSurface, min_y: i32, max_y: i32) -> [bool; 256] {
    let b = world.surface_builder();
    let sea = world.vertical().sea_level_y();
    let mut near = [false; 256];
    for (i, n) in near.iter_mut().enumerate() {
        let (x, z) = (i >> 4, i & 15);
        if x != 0 && x != 15 && z != 0 && z != 15 {
            continue;
        }
        *n = surface.wet(i)
            || surface_builder::summary_near(b.summary(&samples[i], min_y, max_y))
            || surface.top(i) <= sea + 3;
    }
    near
}

fn needs_ring(edge_near: Option<&[bool; 256]>, ex: i32, ez: i32) -> bool {
    let Some(near) = edge_near else { return true };
    for x in (ex - 1).max(0)..=(ex + 1).min(15) {
        for z in (ez - 1).max(0)..=(ez + 1).min(15) {
            if near[(x << 4 | z) as usize] {
                return true;
            }
        }
    }
    false
}

/// `PolandCaves.guards`: the water guard of the 256 columns, from the plan inside the chunk and the model beyond it.
pub fn guards(surface: &ChunkSurface, columns: &mut Columns, edge_near: Option<&[bool; 256]>, min_x: i32, min_z: i32) -> [i32; 256] {
    let mut bed = [i32::MAX; 18 * 18];
    for ex in -1..=16 {
        for ez in -1..=16 {
            let mut b = i32::MAX;
            if (0..16).contains(&ex) && (0..16).contains(&ez) {
                let i = (ex << 4 | ez) as usize;
                if surface.wet(i) {
                    b = surface.top(i);
                }
            } else if needs_ring(edge_near, ex, ez) {
                let (x, z) = (min_x + ex, min_z + ez);
                if columns.water(x, z) != NO_WATER {
                    b = columns.top(x, z);
                }
            }
            bed[((ex + 1) * 18 + ez + 1) as usize] = b;
        }
    }
    let mut guard = [0; 256];
    for x in 0..16 {
        for z in 0..16 {
            let mut lowest = i32::MAX;
            for dx in 0..=2 {
                for dz in 0..=2 {
                    lowest = lowest.min(bed[((x + dx) * 18 + z + dz) as usize]);
                }
            }
            guard[(x << 4 | z) as usize] = guard_below(lowest);
        }
    }
    guard
}

/// `CaveCarving`: the blocks of the plan that the caves of one chunk change, by section (column index x · 16 + z).
#[derive(Clone, Debug)]
pub struct CaveCarving {
    min_y: i32,
    /// Per section from the bottom: material ordinal + 1 of a changed block, 0 = the plan's block (`dy << 8 | x << 4 | z`).
    sections: Vec<Option<Box<[u8; 4096]>>>,
    lowest: [i32; 256],
    highest: [i32; 256],
    solid_top: [i32; 256],
    fluid_top: [i32; 256],
    marks: Vec<[i32; 3]>,
    carved: u32,
}

impl CaveCarving {
    pub fn new(min_y: i32, height: i32) -> Self {
        CaveCarving {
            min_y,
            sections: vec![None; ((height + 15) >> 4) as usize],
            lowest: [i32::MAX; 256],
            highest: [i32::MIN; 256],
            solid_top: [0; 256],
            fluid_top: [i32::MIN; 256],
            marks: Vec::new(),
            carved: 0,
        }
    }

    fn index(i: usize, y: i32) -> usize {
        ((y & 15) as usize) << 8 | i
    }

    /// Changes the block of column `i` at `y`; a cave block extends the carved range of the column.
    pub fn set(&mut self, i: usize, y: i32, m: Material) {
        let s = ((y - self.min_y) >> 4) as usize;
        let section = self.sections[s].get_or_insert_with(|| Box::new([0; 4096]));
        section[Self::index(i, y)] = m.ordinal() as u8 + 1;
        if is_cave(m) {
            self.lowest[i] = self.lowest[i].min(y);
            self.highest[i] = self.highest[i].max(y);
            self.carved += 1;
        }
    }

    /// The changed block of column `i` at `y`, or none where the plan's block stays.
    pub fn get(&self, i: usize, y: i32) -> Option<Material> {
        let s = (y - self.min_y) >> 4;
        if s < 0 || s as usize >= self.sections.len() {
            return None;
        }
        let v = self.sections[s as usize].as_ref()?[Self::index(i, y)];
        (v != 0).then(|| Material::ALL[v as usize - 1])
    }

    /// Whether column `i` is a cave at `y`.
    pub fn carved(&self, i: usize, y: i32) -> bool {
        y >= self.lowest[i] && y <= self.highest[i] && self.get(i, y).is_some_and(is_cave)
    }

    pub fn lowest(&self, i: usize) -> i32 {
        self.lowest[i]
    }

    pub fn highest(&self, i: usize) -> i32 {
        self.highest[i]
    }

    /// Y of the highest ground block of column `i` after the caves.
    pub fn solid_top(&self, i: usize) -> i32 {
        self.solid_top[i]
    }

    /// Y of the highest cave fluid above the solid top of column `i`, or `i32::MIN`.
    pub fn fluid_top(&self, i: usize) -> i32 {
        self.fluid_top[i]
    }

    fn tops(&mut self, i: usize, solid: i32, fluid: i32) {
        self.solid_top[i] = solid;
        self.fluid_top[i] = fluid;
    }

    /// Number of carved blocks (air, water and lava).
    pub fn carved_blocks(&self) -> u32 {
        self.carved
    }

    /// A cave fluid block the aquifer asked to update after generation.
    pub fn mark(&mut self, pos: [i32; 3]) {
        self.marks.push(pos);
    }

    pub fn marks(&self) -> &[[i32; 3]] {
        &self.marks
    }

    /// Every changed block: (column index, Y, material), bottom up by section.
    pub fn changes(&self) -> impl Iterator<Item = (usize, i32, Material)> + '_ {
        self.sections.iter().enumerate().filter_map(|(s, sec)| sec.as_ref().map(|sec| (s, sec))).flat_map(move |(s, sec)| {
            let y0 = self.min_y + ((s as i32) << 4);
            sec.iter().enumerate().filter(|(_, v)| **v != 0).map(move |(k, v)| (k & 255, y0 + (k >> 8) as i32, Material::ALL[*v as usize - 1]))
        })
    }

    /// The columns whose plan top the caves carved (`PolandChunkGenerator.opened`, `ChunkHabitats.caveOpened`).
    pub fn opened(&self, surface: &ChunkSurface) -> [u64; 4] {
        let mut opened = [0u64; 4];
        for i in 0..256 {
            if self.carved(i, surface.top(i)) {
                opened[i >> 6] |= 1 << (i & 63);
            }
        }
        opened
    }
}

/// `PolandCaves.dry`: air instead of the water of an aquifer above the sea level in a dry column.
pub fn dry(state: Option<Material>, dry: bool, y: i32, sea_level: i32) -> Option<Material> {
    if dry && y >= sea_level && state == Some(Material::WATER) { Some(Material::AIR) } else { state }
}

/// `PolandCaves.finish`: a sand ceiling turns to sandstone and a gravel ceiling to stone; a dirt floor open to the sky
/// under a grass or podzol top takes the top block; and the new ground and fluid tops.
pub fn finish(out: &mut CaveCarving, surface: &ChunkSurface, top: &[i32; 256]) {
    for i in 0..256 {
        let lo = out.lowest(i);
        if lo == i32::MAX {
            out.tops(i, top[i], i32::MIN);
            continue;
        }
        let hi = out.highest(i);
        for y in lo..=hi {
            if !out.carved(i, y) || out.carved(i, y + 1) || y + 1 > top[i] {
                continue;
            }
            let above = out.get(i, y + 1).unwrap_or_else(|| surface.material(i, y + 1));
            if above == Material::SAND {
                out.set(i, y + 1, Material::SANDSTONE);
            } else if above == Material::GRAVEL {
                out.set(i, y + 1, Material::STONE);
            }
        }
        if !out.carved(i, top[i]) {
            out.tops(i, top[i], i32::MIN);
            continue;
        }
        let mut fluid = i32::MIN;
        let mut open = true;
        let mut y = top[i];
        while y > lo - 1 && out.carved(i, y) {
            if out.get(i, y) != Some(Material::AIR) {
                open = false;
                fluid = fluid.max(y);
            }
            y -= 1;
        }
        let floor = out.get(i, y).unwrap_or_else(|| surface.material(i, y));
        let grass = surface.material(i, top[i]);
        if open && floor == Material::DIRT && matches!(grass, Material::GRASS_BLOCK | Material::PODZOL) {
            out.set(i, y, grass);
        }
        out.tops(i, y, fluid);
    }
}

/// The inputs of the caves of one chunk that come from the model: the tops of the plan (capped by `max_y`), the water
/// guard, the dry and the karst columns, and the highest top.
pub struct ChunkInputs {
    pub top: [i32; 256],
    pub guard: [i32; 256],
    pub dry: [bool; 256],
    pub karst: [f32; 256],
    pub highest: i32,
}

impl ChunkInputs {
    /// `samples`: the chunk's 256 model samples (index x · 16 + z).
    pub fn new(world: &PolandWorld, plan: &ChunkPlan, samples: &[ColumnSample], min_y: i32, max_y: i32) -> Self {
        let surface = &plan.surface;
        let (min_x, min_z) = (plan.min_x(), plan.min_z());
        let mut top = [0; 256];
        let mut highest = min_y;
        for (i, t) in top.iter_mut().enumerate() {
            *t = surface.top(i);
            highest = highest.max(*t);
        }
        let highest = highest.min(max_y);
        let near = edge_near(world, samples, surface, min_y, max_y);
        let mut columns = Columns::new(world, Some((samples, min_x, min_z)), min_y, max_y);
        let guard = guards(surface, &mut columns, Some(&near), min_x, min_z);
        let mut dry = [false; 256];
        let mut karst = [0.0; 256];
        for i in 0..256 {
            let (x, z) = (min_x + (i >> 4) as i32, min_z + (i & 15) as i32);
            dry[i] = columns.dry_above(x, z);
            karst[i] = columns.karst(x, z);
        }
        ChunkInputs { top, guard, dry, karst, highest }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_depth_matches_the_vanilla_sloped_cheese() {
        // 10 blocks below the top face: the vanilla threshold 1.5625 of the near-surface caves.
        assert_eq!(depth(100.0, 91), 1.5625);
        assert_eq!(depth(100.0, 101), 0.0);
        assert!(depth(100.0, 120) < 0.0);
        assert_eq!(biome_depth(100.0, 101), 0.0);
        assert_eq!(biome_depth(1000.0, -64), MAX_DEPTH);
    }

    #[test]
    fn the_guard_keeps_four_blocks_under_the_lowest_bed() {
        assert_eq!(guard_below(i32::MAX), i32::MAX);
        assert_eq!(guard_below(120), 116);
    }

    #[test]
    fn the_smoothed_top_interpolates_the_lattice() {
        let mut tops = |x: i32, z: i32| x / 64 * 10 + z / 64;
        assert_eq!(smooth_top(&mut tops, 0, 0), 0.0);
        assert_eq!(smooth_top(&mut tops, 32, 0), 5.0);
        assert_eq!(smooth_top(&mut tops, 64, 64), 11.0);
        assert_eq!(smooth_top(&mut tops, 32, 32), 5.5);
    }

    #[test]
    fn the_carving_records_caves_and_changes() {
        let mut c = CaveCarving::new(-64, 832);
        assert_eq!(c.get(5, 10), None);
        c.set(5, 10, Material::AIR);
        c.set(5, 12, Material::WATER);
        c.set(5, 13, Material::SANDSTONE);
        assert!(c.carved(5, 10) && c.carved(5, 12) && !c.carved(5, 11) && !c.carved(5, 13));
        assert_eq!((c.lowest(5), c.highest(5), c.carved_blocks()), (10, 12, 2));
        assert_eq!(c.get(5, 13), Some(Material::SANDSTONE));
        let mut changes: Vec<_> = c.changes().collect();
        changes.sort_by_key(|&(_, y, _)| y);
        assert_eq!(changes, vec![(5, 10, Material::AIR), (5, 12, Material::WATER), (5, 13, Material::SANDSTONE)]);
        assert_eq!(dry(Some(Material::WATER), true, 70, 63), Some(Material::AIR));
        assert_eq!(dry(Some(Material::WATER), true, 50, 63), Some(Material::WATER));
        assert_eq!(dry(Some(Material::LAVA), true, 70, 63), Some(Material::LAVA));
    }
}
