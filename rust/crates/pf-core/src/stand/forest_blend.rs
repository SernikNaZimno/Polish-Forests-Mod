//! `ForestBlend`: the wide ecotones of the forests with the trees of the tree planner (step Z1, rule Z10; step F1): the
//! habitat of the world sampled on a lattice of [`SPACING`] m·k, the kernel-weighted share of each forest within
//! [`RADIUS`] m·k at each lattice point, interpolated between the points; also the stand profiles of the world's stand
//! map (the forest at the nearest lattice point). A pure function of the world seed, k and the sampler.

use super::tree_stand_plan;
use crate::habitat::{Association, ForestSiteType, Habitat, HabitatBiome, LandCover, Soil, Zone};
use crate::jmath;
use crate::memo::{MemoLongTable, MemoTable};
use crate::noise;
use crate::tree::stand_profile::{StandProfile, StandProfileField};
use std::sync::Arc;

/// `Ecotone.UNKNOWN`, `Ecotone.REACH` and `Ecotone.WARP` (the ecotones are ported with the landscape model, stage R2).
const UNKNOWN: i32 = -1;
const ECOTONE_REACH: i32 = 16;
const ECOTONE_WARP: i32 = 6;

/// The forests of the blend, the forests with the trees of the tree planner.
pub const FORESTS: [HabitatBiome; 18] = [
    HabitatBiome::FRESH_PINE_FOREST,
    HabitatBiome::MIXED_PINE_FOREST,
    HabitatBiome::MIXED_FOREST,
    HabitatBiome::OAK_HORNBEAM_FOREST,
    HabitatBiome::LOWLAND_BEECH_FOREST,
    HabitatBiome::ALDER_CARR,
    HabitatBiome::ASH_ALDER_FOREST,
    HabitatBiome::UPLAND_FIR_FOREST,
    HabitatBiome::MONTANE_BEECH_FOREST,
    HabitatBiome::DRY_PINE_FOREST,
    HabitatBiome::MOIST_PINE_FOREST,
    HabitatBiome::BOG_WOODLAND,
    HabitatBiome::COASTAL_PINE_FOREST,
    HabitatBiome::ELM_ASH_FOREST,
    HabitatBiome::WILLOW_POPLAR_FOREST,
    HabitatBiome::MONTANE_SPRUCE_FOREST,
    HabitatBiome::GRAY_ALDER_FOREST,
    HabitatBiome::DWARF_PINE_SCRUB,
];
/// The forests of the slice transect, the first four of [`FORESTS`].
pub const TRANSECT: [HabitatBiome; 4] = [FORESTS[0], FORESTS[1], FORESTS[2], FORESTS[3]];
pub const BEECH: usize = 4;
pub const ALDER_CARR: usize = 5;
pub const ASH_ALDER: usize = 6;
pub const UPLAND_FIR: usize = 7;
pub const MONTANE_BEECH: usize = 8;
pub const DRY_PINE: usize = 9;
pub const MOIST_PINE: usize = 10;
pub const BOG_WOODLAND: usize = 11;
pub const COASTAL_PINE: usize = 12;
pub const ELM_ASH: usize = 13;
pub const WILLOW_POPLAR: usize = 14;
pub const MONTANE_SPRUCE: usize = 15;
pub const GRAY_ALDER: usize = 16;
pub const DWARF_PINE: usize = 17;
/// Radius of the kernel (m·k).
pub const RADIUS: f64 = 48.0;
/// Spacing of the lattice (m·k); in blocks at least 2.
pub const SPACING: f64 = 8.0;
/// Least sum of the forests' shares by which the shares are normalized.
pub const MIN_TOTAL: f64 = 0.5;
/// Salt of the draws of the blend, mixed with each layer's ecotone salt.
pub const DRAW_SALT: i64 = 0x2B1E_7D5F_0C39;
/// Number of shares of the field: the forests of [`FORESTS`], then the other land without a zone.
pub const SHARES: usize = FORESTS.len() + 1;
/// Index of the share of the other land without a zone.
pub const OTHER: usize = FORESTS.len();
/// Step TT4: the bit of a lattice entry that marks the spruce-stone pine forest variant of the montane spruce forest.
const STONE_PINE_VARIANT: i32 = 1 << 6;

/// Forest site type of each forest's canonical code.
const SITES: [ForestSiteType; 18] = [
    ForestSiteType::FRESH_CONIFEROUS,
    ForestSiteType::FRESH_MIXED_CONIFEROUS,
    ForestSiteType::FRESH_MIXED_BROADLEAVED,
    ForestSiteType::FRESH_BROADLEAVED,
    ForestSiteType::FRESH_BROADLEAVED,
    ForestSiteType::ALDER_SWAMP,
    ForestSiteType::ASH_ALDER_SWAMP,
    ForestSiteType::UPLAND_MIXED_BROADLEAVED,
    ForestSiteType::MOUNTAIN_BROADLEAVED,
    ForestSiteType::DRY_CONIFEROUS,
    ForestSiteType::MOIST_CONIFEROUS,
    ForestSiteType::BOGGY_CONIFEROUS,
    ForestSiteType::FRESH_CONIFEROUS,
    ForestSiteType::RIPARIAN,
    ForestSiteType::RIPARIAN,
    ForestSiteType::MOUNTAIN_CONIFEROUS,
    ForestSiteType::MOUNTAIN_RIPARIAN,
    ForestSiteType::SUBALPINE_SCRUB,
];

/// Step F7: every pair of [`FORESTS`] blends.
fn blends_mask(a: usize) -> i32 {
    ((1 << FORESTS.len()) - 1) & !(1 << a)
}

/// Whether forests a and b (indices into [`FORESTS`]) mix in the blend's belt.
pub fn blends(a: usize, b: usize) -> bool {
    a != b && (blends_mask(a) >> b) & 1 != 0
}

/// Whether two codes are two different forests of [`FORESTS`] without a zone that mix in the blend's belt.
pub fn blends_codes(own: i32, other: i32) -> bool {
    let a = member(own) - 1;
    let b = member(other) - 1;
    a >= 0 && b >= 0 && blends(a as usize, b as usize)
}

/// Index (1–n) of the code's biome among [`FORESTS`] when the code has no zone, else 0 (also for -1).
pub fn member(code: i32) -> i32 {
    if code == UNKNOWN || Habitat::zone(code) != Zone::NONE {
        return 0;
    }
    let biome = HabitatBiome::of((code & 63) as usize);
    FORESTS.iter().position(|&f| f == biome).map_or(0, |i| i as i32 + 1)
}

/// The canonical code of forest `b` at a column of code `base`.
pub fn code(base: i32, b: usize) -> i32 {
    let biome = FORESTS[b];
    Habitat::pack(
        biome,
        Zone::NONE,
        SITES[b],
        Association::TYPICAL,
        LandCover::FOREST,
        Habitat::flags(base),
        Soil::for_biome(biome, Zone::NONE),
    )
}

/// Step TT4: the code a column of code `base` takes for its partner forest `b` in [`pick`].
pub fn partner(base: i32, b: usize) -> i32 {
    let c = code(base, b);
    if Habitat::association(base) == Association::PINO_CEMBRAE_PICEETUM && (b == MONTANE_SPRUCE || b == DWARF_PINE) {
        return Habitat::with_association(c, Association::PINO_CEMBRAE_PICEETUM);
    }
    c
}

/// The blended code of a column of ecotone code `code` with the forest shares `s` and the draw `v`.
pub fn pick(code: i32, s: &[f32], v: f64) -> i32 {
    let a = member(code) - 1;
    if a < 0 {
        return code;
    }
    let a = a as usize;
    let total = pick_total(a, s);
    let mut acc = 0.0;
    for b in 0..FORESTS.len() {
        if !blends(a, b) {
            continue;
        }
        acc += s[b] as f64 / total;
        if v < acc {
            return partner(code, b);
        }
    }
    code
}

/// The sum the shares of a column of forest a are normalized by in [`pick`] (floats, at least [`MIN_TOTAL`]).
pub fn pick_total(a: usize, s: &[f32]) -> f64 {
    let mut sum = 0.0f32;
    for (b, &v) in s.iter().enumerate().take(FORESTS.len()) {
        if b == a || blends(a, b) {
            sum += v;
        }
    }
    jmath::max(MIN_TOTAL, sum as f64)
}

/// Sum of the shares of all forests of [`FORESTS`] (floats, in their order).
pub fn forest_total(s: &[f32]) -> f32 {
    let mut sum = 0.0f32;
    for &v in &s[..FORESTS.len()] {
        sum += v;
    }
    sum
}

/// The draw of a column at world (x, z) for a layer (its ecotone salt), uniform in [0, 1): one per column, or one per
/// patch of `patch` blocks whose border is shifted by up to a block per column.
pub fn draw(world_seed: i64, salt: i64, x: i32, z: i32, patch: i32) -> f64 {
    let seed = noise::mix(world_seed ^ noise::mix(salt ^ DRAW_SALT));
    let h = if patch <= 1 {
        hash(seed, x, z)
    } else {
        let j = hash(seed ^ 0x3C6E_F372_FE94_F82B, x, z);
        let jx = ((j & 0xFF) % 3) as i32 - 1;
        let jz = ((((j as u64) >> 8) & 0xFF) % 3) as i32 - 1;
        hash(seed ^ 0x1F83_D9AB_FB41_BD6B, (x + jx).div_euclid(patch), (z + jz).div_euclid(patch))
    };
    tree_stand_plan::unit(h)
}

fn hash(seed: i64, x: i32, z: i32) -> i64 {
    noise::mix(
        seed ^ noise::mix(
            (x as i64).wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64).wrapping_add((z as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4Fu64 as i64)),
        ),
    )
}

/// The habitat code of a world column; must be a pure function and safe for concurrent use.
pub trait Sampler: Send + Sync {
    fn code(&self, x: i32, z: i32) -> i32;
}

impl<F: Fn(i32, i32) -> i32 + Send + Sync> Sampler for F {
    fn code(&self, x: i32, z: i32) -> i32 {
        self(x, z)
    }
}

/// A node of the shared table: the shares of lattice point (i, j).
#[derive(Clone)]
struct Node {
    i: i32,
    j: i32,
    s: [f32; SHARES],
}

const NODES_BITS: u32 = 17;
const LATTICE_BITS: u32 = 19;
const COORD_BITS: i32 = 26;
const COORD_MASK: i64 = (1i64 << COORD_BITS) - 1;
const KEY_MASK: i64 = !0xFFF;
const CATEGORY_MASK: i32 = 63;
const VALUE_MASK: i64 = 127;

/// The wide blend of the forests of a world.
pub struct ForestBlend {
    world_seed: i64,
    k: f64,
    spacing: i32,
    radius: i32,
    sampler: Box<dyn Sampler>,
    lattice: MemoLongTable,
    nodes: MemoTable<Node>,
    stencil_i: Vec<i32>,
    stencil_j: Vec<i32>,
    stencil_w: Vec<f32>,
}

impl ForestBlend {
    pub fn new(world_seed: i64, k: f64, sampler: Box<dyn Sampler>) -> Self {
        let spacing = 2i64.max(jmath::round(SPACING * k)) as i32;
        let radius = (2 * spacing as i64).max(jmath::round(RADIUS * k)) as i32;
        let reach = radius / spacing;
        let (mut si, mut sj, mut sw) = (Vec::new(), Vec::new(), Vec::new());
        let mut sum = 0.0;
        let r2 = radius as f64 * radius as f64;
        for i in -reach..=reach {
            for j in -reach..=reach {
                let d2 = (i * i + j * j) as f64 * spacing as f64 * spacing as f64;
                if d2 >= r2 {
                    continue;
                }
                let t = 1.0 - d2 / r2;
                si.push(i);
                sj.push(j);
                sw.push(t * t);
                sum += t * t;
            }
        }
        let stencil_w = sw.iter().map(|w| (w / sum) as f32).collect();
        ForestBlend {
            world_seed,
            k,
            spacing,
            radius,
            sampler,
            lattice: MemoLongTable::new(LATTICE_BITS),
            nodes: MemoTable::new(NODES_BITS),
            stencil_i: si,
            stencil_j: sj,
            stencil_w,
        }
    }

    pub fn world_seed(&self) -> i64 {
        self.world_seed
    }

    pub fn k(&self) -> f64 {
        self.k
    }

    /// Spacing of the lattice in blocks.
    pub fn spacing(&self) -> i32 {
        self.spacing
    }

    /// Radius of the kernel in blocks.
    pub fn radius(&self) -> i32 {
        self.radius
    }

    /// Number of lattice points in the kernel's stencil.
    pub fn stencil_size(&self) -> usize {
        self.stencil_w.len()
    }

    /// Category of lattice point (i, j): the forest's index 1–n of [`FORESTS`], n + 1 for other land without a zone, 0
    /// for water and the zones (memoized).
    pub fn category(&self, i: i32, j: i32) -> i32 {
        self.entry(i, j) & CATEGORY_MASK
    }

    fn entry(&self, i: i32, j: i32) -> i32 {
        let e = self.lattice_get(i, j);
        if e >= 0 {
            return e;
        }
        let half = self.spacing / 2;
        let code = self.sampler.code(i.wrapping_mul(self.spacing).wrapping_add(half), j.wrapping_mul(self.spacing).wrapping_add(half));
        let mut c = member(code);
        if c == 0 && Habitat::zone(code) == Zone::NONE && Habitat::cover(code) != LandCover::WATER {
            c = OTHER as i32 + 1;
        }
        let mut e = c;
        if c == MONTANE_SPRUCE as i32 + 1 && Habitat::association(code) == Association::PINO_CEMBRAE_PICEETUM {
            e |= STONE_PINE_VARIANT;
        }
        self.lattice_put(i, j, e);
        e
    }

    fn lattice_fits(g: i32) -> bool {
        g >= -(1 << (COORD_BITS - 1)) && g < 1 << (COORD_BITS - 1)
    }

    fn lattice_cell(i: i32, j: i32) -> i64 {
        (i as i64 & COORD_MASK) << 38 | (j as i64 & COORD_MASK) << 12
    }

    fn lattice_hash(i: i32, j: i32) -> i64 {
        noise::mix((i as i64).wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64).wrapping_add((j as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4Fu64 as i64)))
    }

    fn lattice_get(&self, i: i32, j: i32) -> i32 {
        if !Self::lattice_fits(i) || !Self::lattice_fits(j) {
            return -1;
        }
        let e = self.lattice.find(Self::lattice_hash(i, j), Self::lattice_cell(i, j), KEY_MASK);
        if e == 0 {
            return -1;
        }
        ((e as u64 >> 1) as i64 & VALUE_MASK) as i32
    }

    fn lattice_put(&self, i: i32, j: i32, category: i32) {
        if Self::lattice_fits(i) && Self::lattice_fits(j) {
            self.lattice.put(Self::lattice_hash(i, j), Self::lattice_cell(i, j) | (category as i64) << 1 | 1);
        }
    }

    /// Shares of the forests and of the other land without a zone at lattice point (i, j): the kernel sum over the
    /// lattice, each share summed in the order of the stencil.
    pub fn node(&self, i: i32, j: i32) -> [f32; SHARES] {
        let mut sum = [0.0f32; SHARES];
        for s in 0..self.stencil_w.len() {
            let c = self.category(i + self.stencil_i[s], j + self.stencil_j[s]);
            if c > 0 {
                sum[(c - 1) as usize] += self.stencil_w[s];
            }
        }
        sum
    }

    /// [`ForestBlend::node`] through the node table shared by all threads.
    fn shared_node(&self, i: i32, j: i32) -> [f32; SHARES] {
        let h = noise::mix((i as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4Fu64 as i64).wrapping_add((j as i64).wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64)));
        if let Some(n) = self.nodes.find(h, |n| n.i == i && n.j == j) {
            return n.s;
        }
        let s = self.node(i, j);
        self.nodes.put(h, Node { i, j, s });
        s
    }

    /// The forest of [`FORESTS`] at the lattice point nearest to world (x, z), or `None` for other land, water and zones.
    pub fn forest_at(&self, x: i32, z: i32) -> Option<HabitatBiome> {
        let c = self.category(x.div_euclid(self.spacing), z.div_euclid(self.spacing));
        if c >= 1 && c as usize <= FORESTS.len() { Some(FORESTS[c as usize - 1]) } else { None }
    }

    /// The stand profile of the forest at the lattice point nearest to world (x, z) (step F1; step TT4: the spruce-stone
    /// pine variant has its own).
    pub fn stand_profile(&self, x: i32, z: i32) -> StandProfile {
        let e = self.entry(x.div_euclid(self.spacing), z.div_euclid(self.spacing));
        if e & STONE_PINE_VARIANT != 0 {
            return StandProfile::STONE_PINE;
        }
        let c = e & CATEGORY_MASK;
        StandProfile::of(if c >= 1 && c as usize <= FORESTS.len() { Some(FORESTS[c as usize - 1]) } else { None })
    }

    /// The stand profiles of the world's stand map (`ForestBlend.standProfiles()`).
    pub fn stand_profiles(self: &Arc<Self>) -> BlendProfiles {
        BlendProfiles(self.clone())
    }

    /// The share field around one chunk.
    pub fn field(&self, chunk_x: i32, chunk_z: i32) -> Field<'_> {
        let margin = ECOTONE_REACH + ECOTONE_WARP;
        let s = self.spacing;
        let i0 = ((chunk_x << 4) - margin - s).div_euclid(s);
        let j0 = ((chunk_z << 4) - margin - s).div_euclid(s);
        let i1 = ((chunk_x << 4) + 15 + margin).div_euclid(s) + 1;
        let n = i1 - i0 + 1;
        Field {
            blend: self,
            i0,
            j0,
            n,
            shares: vec![0.0; (n * n) as usize * SHARES],
            done: vec![false; (n * n) as usize],
        }
    }
}

/// The stand profile field of a blend.
#[derive(Clone)]
pub struct BlendProfiles(pub Arc<ForestBlend>);

impl StandProfileField for BlendProfiles {
    fn at(&self, x: i32, z: i32) -> StandProfile {
        self.0.stand_profile(x, z)
    }
}

/// The share field of the columns a chunk's decoration reads (chunk-local −22 … 37).
pub struct Field<'a> {
    blend: &'a ForestBlend,
    i0: i32,
    j0: i32,
    n: i32,
    shares: Vec<f32>,
    done: Vec<bool>,
}

impl Field<'_> {
    /// The shares of the forests and of the other land without a zone at world (x, z), into `out[0..=OTHER]`.
    pub fn at(&mut self, x: i32, z: i32, out: &mut [f32; SHARES]) {
        let spacing = self.blend.spacing;
        let half = spacing / 2;
        let i = (x - half).div_euclid(spacing);
        let j = (z - half).div_euclid(spacing);
        let fx = (x - half - i * spacing) as f32 / spacing as f32;
        let fz = (z - half - j * spacing) as f32 / spacing as f32;
        let c00 = self.node(i, j);
        let c10 = self.node(i + 1, j);
        let c01 = self.node(i, j + 1);
        let c11 = self.node(i + 1, j + 1);
        let s = &self.shares;
        for b in 0..SHARES {
            let top = s[c00 + b] + (s[c10 + b] - s[c00 + b]) * fx;
            let bottom = s[c01 + b] + (s[c11 + b] - s[c01 + b]) * fx;
            out[b] = top + (bottom - top) * fz;
        }
    }

    /// Sum of the forests' shares at world (x, z).
    pub fn total(&mut self, x: i32, z: i32) -> f32 {
        let mut s = [0.0f32; SHARES];
        self.at(x, z, &mut s);
        forest_total(&s)
    }

    fn node(&mut self, i: i32, j: i32) -> usize {
        let a = i - self.i0;
        let b = j - self.j0;
        assert!(a >= 0 && b >= 0 && a < self.n && b < self.n, "column outside the chunk's field: lattice point {i}, {j}");
        let c = (a * self.n + b) as usize;
        if !self.done[c] {
            let s = self.blend.shared_node(i, j);
            self.shares[SHARES * c..SHARES * (c + 1)].copy_from_slice(&s);
            self.done[c] = true;
        }
        SHARES * c
    }
}
