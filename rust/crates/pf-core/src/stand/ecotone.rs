//! `Ecotone`: ecotones between biomes and habitats (rule Z10, docs/03-m2-biomy.md §1 and §8.8, step S8b): the
//! decoration does not switch palettes on the line where the habitat code changes, but in a transition belt whose width
//! depends on the pair of habitats. A pure function of the habitat codes of a chunk and its 8 neighbors, the world seed
//! and a layer salt; no new samples of the landscape model.
//!
//! Each column takes a random vector u (the horizontal part of a uniform point on the unit sphere) and the code of the
//! column at u·w for the largest width class w at which that code differs from its own and the half-width of the pair is
//! at least w; the columns first move by a smooth meander field of at most [`WARP`] blocks. Water, the beach, the white
//! dunes against forests and the narrow zones keep their own code; the waterside zones of the land are taken by their
//! land neighbors one-sided. With a [`ForestBlend`] the pairs of its forests mix in the blend's belt instead (step Z1).
//! [`edges`] gives the forest edges: the mantle of shrubs and the fringe of tall herbs.

use super::forest_blend::{self, Field, ForestBlend, SHARES};
use super::tree_stand_plan;
use crate::habitat::{Habitat, HabitatBiome, Zone};
use crate::jmath;
use crate::landscape::types::java_enum;
use crate::landscape::LandscapeModel;
use crate::noise::{self, Noise};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Greatest distance (blocks) of a column whose code a column may take: one chunk.
pub const REACH: i32 = 16;
/// Side of the region of codes read around a chunk: the chunk and its 8 neighbors.
pub const SPAN: i32 = 16 + 2 * REACH;
/// Code of a column whose habitats are not known.
pub const UNKNOWN: i32 = -1;
/// Width classes in blocks, from the widest.
pub const WIDTHS: [i32; 12] = [16, 14, 12, 10, 8, 7, 6, 5, 4, 3, 2, 1];

/// Salt of the ecotone vectors of the tree stand.
pub const TREES_SALT: i64 = 0x3E07_7EE5_EC07;
/// Salt of the ecotone vectors of the deadwood and the understory.
pub const PLANTS_SALT: i64 = 0x9A1D_E77E;
/// Salt and patch size of the ecotone vectors of the ground layer.
pub const GROUND_SALT: i64 = 0x6B0D_1A7E;
pub const GROUND_PATCH: i32 = 3;

/// Largest displacement of the meander field (blocks).
pub const WARP: i32 = 6;
/// Wavelength of the meander field (m·k), and its least value in blocks.
pub const WARP_WAVELENGTH: f64 = 48.0;
pub const WARP_MIN_WAVELENGTH: i32 = 32;
pub const WARP_SALT: &str = "feature.ecotone.warp";

/// Half-widths (m·k: trees, plants, soil) of the one-sided belt of the waterside zones of the land.
pub const ZONE_TREES: f64 = 4.0;
pub const ZONE_PLANTS: f64 = 4.0;
pub const ZONE_SOIL: f64 = 2.0;
/// Half-width of the trees of the alder row (m·k).
pub const TREE_ROW_TREES: f64 = 2.0;
/// Least half-widths (blocks) of the trees and of the soil at a forest edge.
pub const EDGE_TREES_MIN: i32 = 5;
pub const EDGE_SOIL_MIN: i32 = 3;

pub const MANTLE: f64 = 4.0;
pub const MANTLE_MIN: f64 = 2.0;
pub const MANTLE_OUT: f64 = 1.5;
pub const FRINGE: f64 = 6.0;
pub const FRINGE_MIN: f64 = 3.0;
pub const FRINGE_IN: f64 = 1.5;
pub const EDGE_WAVELENGTH: f64 = 16.0;
pub const GAP_WAVELENGTH: f64 = 12.0;
pub const GAP_MIN_WAVELENGTH: f64 = 8.0;
pub const GAP_SHARE: f64 = 0.4;
pub const PATCH_WAVELENGTH: f64 = 5.0;
pub const PATCH_MIN_WAVELENGTH: f64 = 4.0;
pub const SPORADIC: f64 = 0.3;
pub const GAP_CHANCE: f64 = 0.1;
pub const EDGE_SALT: &str = "feature.ecotone.edges";
pub const EDGE_PATCH_SALT: &str = "feature.ecotone.edge_patches";

java_enum!(
    /// Decoration layer, each with its own half-widths.
    Layer { TREES, PLANTS, SOIL }
);

java_enum!(
    /// Forest edge class of a column (palettes store the names).
    Edge { NONE, MANTLE, FRINGE }
);

java_enum!(
    /// Kind of a biome for the ecotone widths.
    Kind { DRY_WOODLAND, WET_WOODLAND, SCRUB, OPEN_DRY, OPEN_WET, SAND, WATER }
);

fn kind_of_biome(b: HabitatBiome) -> Kind {
    use HabitatBiome::*;
    match b {
        BOG_WOODLAND | ALDER_CARR | ASH_ALDER_FOREST | WILLOW_POPLAR_FOREST | ELM_ASH_FOREST | GRAY_ALDER_FOREST => {
            Kind::WET_WOODLAND
        }
        DWARF_PINE_SCRUB | WILLOW_SCRUB => Kind::SCRUB,
        HEATH | HAY_MEADOW | ARABLE_LAND | GRAY_DUNE | ALPINE_GRASSLAND | SUBNIVAL_ROCKS => Kind::OPEN_DRY,
        WET_MEADOW | FEN | RAISED_BOG | REEDBED => Kind::OPEN_WET,
        BEACH | WHITE_DUNE => Kind::SAND,
        _ if b.is_water() => Kind::WATER,
        _ => Kind::DRY_WOODLAND,
    }
}

fn mask(biomes: &[HabitatBiome]) -> i64 {
    biomes.iter().fold(0i64, |m, b| m | 1i64 << b.ordinal())
}

fn zones(zones: &[Zone]) -> i32 {
    zones.iter().fold(0i32, |m, z| m | 1 << z.ordinal())
}

/// Biomes of the density rule of §4.6.
fn dense_mask() -> i64 {
    use HabitatBiome::*;
    mask(&[ALDER_CARR, ASH_ALDER_FOREST, WILLOW_POPLAR_FOREST, ELM_ASH_FOREST, GRAY_ALDER_FOREST, WILLOW_SCRUB, REEDBED])
}

/// Waterside zones of the land and the alder row.
pub fn soft_zones() -> i32 {
    use Zone::*;
    zones(&[
        SHORE_REEDBED,
        WILLOW_SCRUB,
        HERB_FRINGE,
        TALL_HERBS,
        RIVERSIDE_WILLOWS,
        WILLOW_CARR,
        MONTANE_TALL_HERBS,
        SPRING_AREA,
        SHORE_ALDERS,
        TREE_ROW,
    ])
}

/// The kind of a code's biome.
pub fn kind(code: i32) -> Kind {
    kind_of_biome(HabitatBiome::of((code & 63) as usize))
}

/// Whether a code is open land: a meadow, a field, a heath, a fen or a bog. False for [`UNKNOWN`].
pub fn open_land(code: i32) -> bool {
    code != UNKNOWN && open(kind(code))
}

fn woodland(k: Kind) -> bool {
    k == Kind::DRY_WOODLAND || k == Kind::WET_WOODLAND
}

fn open(k: Kind) -> bool {
    k == Kind::OPEN_DRY || k == Kind::OPEN_WET
}

/// Whether the code's biome follows the density rule of §4.6.
pub fn dense(code: i32) -> bool {
    ((dense_mask() as u64) >> (code & 63) & 1) != 0
}

fn land_zone(code: i32) -> bool {
    let z = Habitat::zone(code);
    z == Zone::NONE || z == Zone::TIMBERLINE
}

fn soft_zone(code: i32) -> bool {
    ((soft_zones() as u32) >> Habitat::zone(code).ordinal() & 1) != 0
}

/// Whether a column of this code may take another code at all: a land code, not water.
fn takes(code: i32) -> bool {
    code != UNKNOWN && land_zone(code) && kind(code) != Kind::WATER
}

/// Whether the pair is a forest edge: a forest and open land, both without a zone.
pub fn edge_pair(a: i32, b: i32) -> bool {
    let x = kind(a);
    let y = kind(b);
    (woodland(x) && open(y) || open(x) && woodland(y)) && land_zone(a) && land_zone(b)
}

/// Half-width (meters at the realistic scale, times k in the world) of the ecotone between the code `own` of a column
/// and the code `other` beyond the border, for a layer; 0: a sharp border.
pub fn half_width(own: i32, other: i32, layer: Layer) -> f64 {
    let a = kind(own);
    let b = kind(other);
    if a == Kind::WATER || b == Kind::WATER {
        return 0.0;
    }
    let t = layer.ordinal();
    if !land_zone(own) || !land_zone(other) {
        if !land_zone(own) || !soft_zone(other) || a == Kind::SAND {
            return 0.0;
        }
        let trees = if Habitat::zone(other) == Zone::TREE_ROW { TREE_ROW_TREES } else { ZONE_TREES };
        return pick_layer(t, trees, ZONE_PLANTS, ZONE_SOIL);
    }
    if layer == Layer::PLANTS && dense(own) && (own & 63) != (other & 63) && !dense(other) {
        return 0.0;
    }
    if a == Kind::SAND || b == Kind::SAND {
        let x = Habitat::biome(own);
        let y = Habitat::biome(other);
        let dunes = (x == HabitatBiome::WHITE_DUNE || x == HabitatBiome::GRAY_DUNE)
            && (y == HabitatBiome::WHITE_DUNE || y == HabitatBiome::GRAY_DUNE);
        return if dunes { pick_layer(t, 4.0, 4.0, 2.0) } else { 0.0 };
    }
    if woodland(a) && woodland(b) {
        return if a == b { pick_layer(t, 24.0, 24.0, 8.0) } else { pick_layer(t, 12.0, 12.0, 6.0) };
    }
    if woodland(a) && b == Kind::SCRUB || a == Kind::SCRUB && woodland(b) {
        return pick_layer(t, 12.0, 8.0, 4.0);
    }
    if woodland(a) && open(b) || open(a) && woodland(b) {
        let wet = a == Kind::OPEN_WET || b == Kind::OPEN_WET;
        return if wet { pick_layer(t, 6.0, 0.0, 3.0) } else { pick_layer(t, 8.0, 0.0, 4.0) };
    }
    if open(a) && open(b) {
        return if a == b { pick_layer(t, 12.0, 12.0, 6.0) } else { pick_layer(t, 8.0, 8.0, 4.0) };
    }
    pick_layer(t, 8.0, 8.0, 4.0)
}

fn pick_layer(layer: usize, trees: f64, plants: f64, soil: f64) -> f64 {
    if layer == 0 {
        trees
    } else if layer == 1 {
        plants
    } else {
        soil
    }
}

/// Half-width in blocks: [`half_width`] times k, at a forest edge at least [`EDGE_TREES_MIN`] blocks for the trees and
/// [`EDGE_SOIL_MIN`] for the soil, at most [`REACH`].
pub fn half_width_blocks(own: i32, other: i32, layer: Layer, k: f64) -> i32 {
    let mut h = half_width(own, other, layer) * k;
    if h <= 0.0 {
        return 0;
    }
    if layer != Layer::PLANTS && edge_pair(own, other) {
        let least = if layer == Layer::TREES { EDGE_TREES_MIN } else { EDGE_SOIL_MIN };
        h = jmath::max(h, least as f64);
    }
    (REACH as i64).min(1i64.max(jmath::round(h))) as i32
}

const BLOCKS: i32 = 31;
const STICKY: i32 = 1 << 5;
const SYMMETRIC: i32 = 1 << 6;
const FOLLOWS: i32 = 1 << 7;
const KNOWN: i32 = 1 << 8;
const MATRIX: usize = 256;

fn pair_info(own: i32, other: i32, layer: Layer, k: f64, blended: bool) -> i32 {
    if blended && layer != Layer::SOIL && forest_blend::blends_codes(own, other) {
        return KNOWN;
    }
    half_width_blocks(own, other, layer, k)
        | if sticky(own, other, layer) { STICKY } else { 0 }
        | if symmetric(own, other, layer) { SYMMETRIC } else { 0 }
        | if follows(own, other, layer) { FOLLOWS } else { 0 }
        | KNOWN
}

/// Whether the other side's code is taken in a one-sided belt.
pub fn sticky(own: i32, other: i32, layer: Layer) -> bool {
    half_width(own, other, layer) > 0.0 && half_width(other, own, layer) <= 0.0
}

fn symmetric(own: i32, other: i32, layer: Layer) -> bool {
    half_width(own, other, layer) > 0.0 && half_width(other, own, layer) > 0.0
}

fn follows(own: i32, c: i32, layer: Layer) -> bool {
    if layer == Layer::PLANTS {
        if dense(own) && !dense(c) && (own & 63) != (c & 63) {
            return false;
        }
        if edge_pair(own, c) {
            return true;
        }
    }
    symmetric(own, c, layer)
}

/// Noises of the ecotones of one world seed (meander, edge widths, clumps and patches of the edges).
#[derive(Clone, Copy, Debug)]
pub struct Noises {
    pub seed: i64,
    pub warp: Noise,
    pub widths: Noise,
    pub patches: Noise,
}

impl Noises {
    pub fn of(seed: i64) -> Noises {
        let root = Noise::new(seed);
        Noises { seed, warp: root.derive(WARP_SALT), widths: root.derive(EDGE_SALT), patches: root.derive(EDGE_PATCH_SALT) }
    }
}

const NOT_PROVED_YET: i32 = i32::MIN;
const WARP_CORNERS: i32 = SPAN / 4 + 1;

/// Codes of a chunk and its 8 neighbors, with the derived values all layers of the chunk share (lazily, one thread).
pub struct Region<'a> {
    chunk_x: i32,
    chunk_z: i32,
    codes: Vec<i32>,
    k: f64,
    borders: OnceCell<Vec<i32>>,
    sticky_state: Cell<i8>,
    warp: RefCell<Option<(i64, [i8; 512])>>,
    blend: Option<&'a ForestBlend>,
    blend_field: RefCell<Option<Field<'a>>>,
    provable: RefCell<Option<(i64, i64, Vec<i32>)>>,
    warp_corners: RefCell<Option<(i64, Vec<f64>)>>,
    index: OnceCell<(Vec<i16>, Vec<i32>)>,
    pairs: [RefCell<Option<Vec<i32>>>; 3],
    reaches: [RefCell<Option<Vec<i32>>>; 3],
}

impl<'a> Region<'a> {
    /// `codes`: index `(x + REACH) * SPAN + z + REACH` for chunk-local x, z in [−REACH, 15 + REACH], [`UNKNOWN`] where
    /// not known.
    pub fn new(chunk_x: i32, chunk_z: i32, codes: Vec<i32>, k: f64) -> Region<'a> {
        assert_eq!(codes.len(), (SPAN * SPAN) as usize);
        Region {
            chunk_x,
            chunk_z,
            codes,
            k,
            borders: OnceCell::new(),
            sticky_state: Cell::new(-1),
            warp: RefCell::new(None),
            blend: None,
            blend_field: RefCell::new(None),
            provable: RefCell::new(None),
            warp_corners: RefCell::new(None),
            index: OnceCell::new(),
            pairs: Default::default(),
            reaches: Default::default(),
        }
    }

    /// Region from the codes of the chunk and its neighbors: `chunks[(dx + 1) * 3 + dz + 1]` are the 256 codes (index
    /// `x * 16 + z`) of the chunk at offset (dx, dz), or `None`.
    pub fn of(chunk_x: i32, chunk_z: i32, chunks: &[Option<&[i32]>; 9], k: f64) -> Region<'a> {
        let mut codes = vec![UNKNOWN; (SPAN * SPAN) as usize];
        for dx in -1..=1i32 {
            for dz in -1..=1i32 {
                let Some(c) = chunks[((dx + 1) * 3 + dz + 1) as usize] else { continue };
                for x in 0..16i32 {
                    let rx = dx * 16 + x + REACH;
                    let at = (rx * SPAN + dz * 16 + REACH) as usize;
                    codes[at..at + 16].copy_from_slice(&c[(x * 16) as usize..(x * 16 + 16) as usize]);
                }
            }
        }
        Region::new(chunk_x, chunk_z, codes, k)
    }

    /// Gives the region the wide blend of the forests of the slice (step Z1); panics on a blend of another scale.
    pub fn with_blend(mut self, blend: Option<&'a ForestBlend>) -> Region<'a> {
        if let Some(b) = blend {
            assert!(b.k() == self.k, "blend of another scale: k {} vs {}", b.k(), self.k);
        }
        self.blend = blend;
        self.blend_field = RefCell::new(None);
        self.provable = RefCell::new(None);
        self.pairs = Default::default();
        self.reaches = Default::default();
        self
    }

    pub fn blend(&self) -> Option<&'a ForestBlend> {
        self.blend
    }

    /// The blend's shares at world (x, z) (only with a blend).
    pub fn blend_shares(&self, x: i32, z: i32, out: &mut [f32; SHARES]) {
        let mut f = self.blend_field.borrow_mut();
        let field = f.get_or_insert_with(|| self.blend.expect("no blend").field(self.chunk_x, self.chunk_z));
        field.at(x, z, out);
    }

    /// Sum of the shares of the forests of the slice at chunk-local (x, z): 0 without a blend.
    pub fn blend_total(&self, x: i32, z: i32) -> f32 {
        if self.blend.is_none() {
            return 0.0;
        }
        let mut s = [0.0f32; SHARES];
        self.blend_shares((self.chunk_x << 4) + x, (self.chunk_z << 4) + z, &mut s);
        forest_blend::forest_total(&s)
    }

    pub fn chunk_x(&self) -> i32 {
        self.chunk_x
    }

    pub fn chunk_z(&self) -> i32 {
        self.chunk_z
    }

    pub fn k(&self) -> f64 {
        self.k
    }

    /// Code at chunk-local (x, z), or [`UNKNOWN`].
    pub fn at(&self, x: i32, z: i32) -> i32 {
        if !(-REACH..16 + REACH).contains(&x) || !(-REACH..16 + REACH).contains(&z) {
            return UNKNOWN;
        }
        self.codes[((x + REACH) * SPAN + z + REACH) as usize]
    }

    /// Codes of the chunk itself (index `x * 16 + z`).
    pub fn own(&self) -> Vec<i32> {
        let mut out = vec![0; 256];
        for x in 0..16i32 {
            let at = ((x + REACH) * SPAN + REACH) as usize;
            out[(x * 16) as usize..(x * 16 + 16) as usize].copy_from_slice(&self.codes[at..at + 16]);
        }
        out
    }

    fn borders(&self) -> &Vec<i32> {
        self.borders.get_or_init(|| {
            let w = (SPAN + 1) as usize;
            let n = SPAN as usize;
            let c = &self.codes;
            let mut s = vec![0i32; w * w];
            for a in 0..n {
                let mut row = 0;
                for b in 0..n {
                    let v = c[a * n + b];
                    let d = a + 1 < n && c[(a + 1) * n + b] != v || b + 1 < n && c[a * n + b + 1] != v;
                    row += d as i32;
                    s[(a + 1) * w + b + 1] = s[a * w + b + 1] + row;
                }
            }
            s
        })
    }

    /// Whether all cells within `r` blocks (square) of the chunk-local column hold one code.
    pub fn uniform_at(&self, x: i32, z: i32, r: i32) -> bool {
        let s = self.borders();
        let a0 = 0.max(x - r + REACH) as usize;
        let a1 = (SPAN - 1).min(x + r + REACH) as usize;
        let b0 = 0.max(z - r + REACH) as usize;
        let b1 = (SPAN - 1).min(z + r + REACH) as usize;
        let w = (SPAN + 1) as usize;
        s[(a1 + 1) * w + b1 + 1] - s[a0 * w + b1 + 1] - s[(a1 + 1) * w + b0] + s[a0 * w + b0] == 0
    }

    /// Whether the whole region holds one code.
    pub fn uniform(&self) -> bool {
        *self.borders().last().unwrap() == 0
    }

    fn any_sticky(&self) -> bool {
        if self.sticky_state.get() < 0 {
            let any = self.codes.iter().any(|&c| c != UNKNOWN && (soft_zone(c) || dense(c)));
            self.sticky_state.set(any as i8);
        }
        self.sticky_state.get() == 1
    }

    /// Meander of the chunk's columns (blocks; x at index 2i, z at 2i + 1).
    pub fn warp(&self, world_seed: i64) -> [i8; 512] {
        if let Some((s, w)) = *self.warp.borrow() {
            if s == world_seed {
                return w;
            }
        }
        let mut w = [0i8; 512];
        let n = Noises::of(world_seed).warp;
        let wavelength = jmath::max(WARP_MIN_WAVELENGTH as f64, WARP_WAVELENGTH * self.k);
        let mut gx = [0.0f64; 25];
        let mut gz = [0.0f64; 25];
        let x0 = self.chunk_x << 4;
        let z0 = self.chunk_z << 4;
        for a in 0..5 {
            for b in 0..5 {
                let mut c = [0.0; 2];
                warp_corner(&n, wavelength, x0 + 4 * a, z0 + 4 * b, &mut c, 0);
                gx[(a * 5 + b) as usize] = c[0];
                gz[(a * 5 + b) as usize] = c[1];
            }
        }
        for i in 0..256usize {
            let x = (i >> 4) as i32;
            let z = (i & 15) as i32;
            let a = x >> 2;
            let b = z >> 2;
            let fx = (x & 3) as f64 / 4.0;
            let fz = (z & 3) as f64 / 4.0;
            let c = (a * 5 + b) as usize;
            w[2 * i] = jmath::round(bilinear(&gx, c, fx, fz)) as i8;
            w[2 * i + 1] = jmath::round(bilinear(&gz, c, fx, fz)) as i8;
        }
        *self.warp.borrow_mut() = Some((world_seed, w));
        w
    }

    /// The meander of world column (x, z) ([`warp_at`]), the corners of the region's grid computed once.
    fn warp_at_region(&self, world_seed: i64, x: i32, z: i32) -> [i32; 2] {
        let gx = x.div_euclid(4) * 4;
        let gz = z.div_euclid(4) * 4;
        let ox = (self.chunk_x << 4) - REACH;
        let oz = (self.chunk_z << 4) - REACH;
        let i = (gx - ox) / 4;
        let j = (gz - oz) / 4;
        if gx < ox || gz < oz || i + 1 >= WARP_CORNERS || j + 1 >= WARP_CORNERS {
            return warp_at(world_seed, self.k, x, z);
        }
        let mut guard = self.warp_corners.borrow_mut();
        if guard.as_ref().is_none_or(|(s, _)| *s != world_seed) {
            *guard = Some((world_seed, vec![f64::NAN; (2 * WARP_CORNERS * WARP_CORNERS) as usize]));
        }
        let c = &mut guard.as_mut().unwrap().1;
        let mut cx = [0.0f64; 4];
        let mut cz = [0.0f64; 4];
        let mut n: Option<Noise> = None;
        let wavelength = jmath::max(WARP_MIN_WAVELENGTH as f64, WARP_WAVELENGTH * self.k);
        for a in 0..2 {
            for b in 0..2 {
                let at = (2 * ((i + a) * WARP_CORNERS + j + b)) as usize;
                if c[at].is_nan() {
                    let noise = *n.get_or_insert_with(|| Noises::of(world_seed).warp);
                    warp_corner(&noise, wavelength, gx + 4 * a, gz + 4 * b, c, at);
                }
                cx[(a * 2 + b) as usize] = c[at];
                cz[(a * 2 + b) as usize] = c[at + 1];
            }
        }
        let fx = (x - gx) as f64 / 4.0;
        let fz = (z - gz) as f64 / 4.0;
        [jmath::round(corners(&cx, fx, fz)) as i32, jmath::round(corners(&cz, fx, fz)) as i32]
    }

    fn index(&self) -> &(Vec<i16>, Vec<i32>) {
        self.index.get_or_init(|| {
            let mut ix = vec![-1i16; self.codes.len()];
            let mut slots: HashMap<i32, i16> = HashMap::new();
            let mut distinct = Vec::new();
            for (c, &code) in self.codes.iter().enumerate() {
                if code == UNKNOWN {
                    continue;
                }
                let id = *slots.entry(code).or_insert_with(|| {
                    distinct.push(code);
                    (distinct.len() - 1) as i16
                });
                ix[c] = id;
            }
            (ix, distinct)
        })
    }

    /// Index of the code at chunk-local (x, z) among the distinct codes, or -1 ([`UNKNOWN`]).
    fn index_at(&self, x: i32, z: i32) -> i32 {
        if !(-REACH..16 + REACH).contains(&x) || !(-REACH..16 + REACH).contains(&z) {
            return -1;
        }
        self.index().0[((x + REACH) * SPAN + z + REACH) as usize] as i32
    }

    fn code_of(&self, i: i32) -> i32 {
        self.index().1[i as usize]
    }

    fn pair(&self, a: i32, b: i32, layer: Layer) -> i32 {
        let distinct = &self.index().1;
        let n = distinct.len();
        if n > MATRIX {
            return pair_info(distinct[a as usize], distinct[b as usize], layer, self.k, self.blend.is_some());
        }
        let mut m = self.pairs[layer.ordinal()].borrow_mut();
        let m = m.get_or_insert_with(|| vec![0; n * n]);
        let at = a as usize * n + b as usize;
        if m[at] == 0 {
            m[at] = pair_info(distinct[a as usize], distinct[b as usize], layer, self.k, self.blend.is_some());
        }
        m[at]
    }

    fn sticky_reach(&self, a: i32, layer: Layer) -> i32 {
        self.reach(a, layer) & 0xFF
    }

    fn symmetric_reach(&self, a: i32, layer: Layer) -> i32 {
        ((self.reach(a, layer) as u32) >> 8) as i32
    }

    fn reach(&self, a: i32, layer: Layer) -> i32 {
        let count = self.index().1.len();
        {
            let r = self.reaches[layer.ordinal()].borrow();
            if let Some(r) = r.as_ref() {
                if r[a as usize] >= 0 {
                    return r[a as usize];
                }
            }
        }
        let mut sticky = 0;
        let mut symmetric = 0;
        for b in 0..count as i32 {
            if b == a {
                continue;
            }
            let info = self.pair(a, b, layer);
            if info & STICKY != 0 {
                sticky = sticky.max(info & BLOCKS);
            }
            if info & SYMMETRIC != 0 {
                symmetric = symmetric.max(info & BLOCKS);
            }
        }
        let v = sticky | symmetric << 8;
        let mut r = self.reaches[layer.ordinal()].borrow_mut();
        r.get_or_insert_with(|| vec![-1; count])[a as usize] = v;
        v
    }
}

fn bilinear(g: &[f64; 25], c: usize, fx: f64, fz: f64) -> f64 {
    let top = g[c] + (g[c + 5] - g[c]) * fx;
    let bottom = g[c + 1] + (g[c + 6] - g[c + 1]) * fx;
    top + (bottom - top) * fz
}

/// Effective codes of the 256 columns of the chunk for a layer, with the meander.
pub fn effective(region: &Region, layer: Layer, world_seed: i64, salt: i64, patch: i32) -> Vec<i32> {
    effective_with(region, layer, world_seed, salt, patch, true)
}

/// [`effective`] with or without the meander.
pub fn effective_with(region: &Region, layer: Layer, world_seed: i64, salt: i64, patch: i32, meander: bool) -> Vec<i32> {
    let mut out = region.own();
    let blended = region.blend().is_some() && layer != Layer::SOIL;
    let uniform = region.uniform();
    if uniform && (!blended || forest_blend::member(out[0]) == 0) {
        return out;
    }
    let seed = noise::mix(world_seed ^ noise::mix(salt ^ 0xEC07_0E5A));
    let warp = if meander { Some(region.warp(world_seed)) } else { None };
    let sticky = !uniform && region.any_sticky();
    let x0 = region.chunk_x() << 4;
    let z0 = region.chunk_z() << 4;
    let mut shares = [0.0f32; SHARES];
    for i in 0..256usize {
        let own = out[i];
        let x = (i >> 4) as i32;
        let z = (i & 15) as i32;
        let wx = warp.map_or(0, |w| w[2 * i] as i32);
        let wz = warp.map_or(0, |w| w[2 * i + 1] as i32);
        let mut code = own;
        if !uniform && takes(own) && !region.uniform_at(x, z, REACH) {
            let u = vector(seed, x0 + x, z0 + z, patch);
            code = pick(region, layer, x, z, u[0], u[1], wx, wz, sticky);
        }
        if blended && forest_blend::member(code) > 0 {
            region.blend_shares(x0 + x + wx, z0 + z + wz, &mut shares);
            let picked = forest_blend::pick(code, &shares, forest_blend::draw(world_seed, salt, x0 + x, z0 + z, patch));
            code = if layer == Layer::PLANTS && dense(code) && !dense(picked) { code } else { picked };
        }
        out[i] = code;
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn pick(region: &Region, layer: Layer, x: i32, z: i32, ux: f64, uz: f64, wx: i32, wz: i32, any_sticky: bool) -> i32 {
    let this = region.index_at(x, z);
    let sticky_limit = if any_sticky { region.sticky_reach(this, layer) } else { 0 };
    if sticky_limit > 0 {
        let f = 1.0 + 0.4 * wx as f64 / WARP as f64;
        let limit = 1i64.max(jmath::round(sticky_limit as f64 * 1.41));
        for w in WIDTHS {
            if w as i64 > limit {
                continue;
            }
            let mut s = 1i32;
            while s >= -1 {
                let dx = jmath::round(s as f64 * ux * w as f64) as i32;
                let dz = jmath::round(s as f64 * uz * w as f64) as i32;
                s -= 2;
                if dx == 0 && dz == 0 {
                    continue;
                }
                let other = region.index_at(x + dx, z + dz);
                if other < 0 || other == this {
                    continue;
                }
                let info = region.pair(this, other, layer);
                if info & STICKY == 0 {
                    continue;
                }
                if 1i64.max(jmath::round((info & BLOCKS) as f64 * f)) >= w as i64 {
                    return region.code_of(other);
                }
            }
        }
    }
    let mut bx = x;
    let mut bz = z;
    let mut base = this;
    let mut cap = REACH;
    if wx != 0 || wz != 0 {
        let c = region.index_at(x + wx, z + wz);
        if c >= 0 && (c == this || region.pair(this, c, layer) & FOLLOWS != 0) {
            bx += wx;
            bz += wz;
            base = c;
            cap = REACH - wx.abs().max(wz.abs());
        }
    }
    cap = cap.min(region.symmetric_reach(base, layer));
    for w in WIDTHS {
        if w > cap {
            continue;
        }
        let dx = jmath::round(ux * w as f64) as i32;
        let dz = jmath::round(uz * w as f64) as i32;
        if dx == 0 && dz == 0 {
            continue;
        }
        let other = region.index_at(bx + dx, bz + dz);
        if other < 0 || other == base {
            continue;
        }
        let info = region.pair(base, other, layer);
        if info & SYMMETRIC != 0 && (info & BLOCKS) >= w {
            let follow = other == this || region.pair(this, other, layer) & FOLLOWS != 0;
            return region.code_of(if follow { other } else { base });
        }
    }
    region.code_of(base)
}

/// The effective tree code (as [`effective`] with a patch of 1 gives it in the column's own chunk) of the column at
/// chunk-local (x, z) of the region (x, z in −16…31), or [`UNKNOWN`] when it cannot be proved from the region.
pub fn provable_trees(region: &Region, world_seed: i64, salt: i64, x: i32, z: i32) -> i32 {
    if (-REACH..16 + REACH).contains(&x) && (-REACH..16 + REACH).contains(&z) {
        let i = ((x + REACH) * SPAN + z + REACH) as usize;
        {
            let mut m = region.provable.borrow_mut();
            if m.as_ref().is_none_or(|(s, t, _)| *s != world_seed || *t != salt) {
                *m = Some((world_seed, salt, vec![NOT_PROVED_YET; (SPAN * SPAN) as usize]));
            }
            let known = m.as_ref().unwrap().2[i];
            if known != NOT_PROVED_YET {
                return known;
            }
        }
        let known = provable_trees_of(region, world_seed, salt, x, z);
        region.provable.borrow_mut().as_mut().unwrap().2[i] = known;
        return known;
    }
    provable_trees_of(region, world_seed, salt, x, z)
}

/// [`provable_trees`] without the memo of the region.
pub fn provable_trees_of(region: &Region, world_seed: i64, salt: i64, x: i32, z: i32) -> i32 {
    let world_x = (region.chunk_x() << 4) + x;
    let world_z = (region.chunk_z() << 4) + z;
    let w = region.warp_at_region(world_seed, world_x, world_z);
    let mut code = provable_ramp(region, world_seed, salt, x, z, w);
    if region.blend().is_some() && forest_blend::member(code) > 0 {
        let mut shares = [0.0f32; SHARES];
        region.blend_shares(world_x + w[0], world_z + w[1], &mut shares);
        code = forest_blend::pick(code, &shares, forest_blend::draw(world_seed, salt, world_x, world_z, 1));
    }
    code
}

fn provable_ramp(region: &Region, world_seed: i64, salt: i64, x: i32, z: i32, w: [i32; 2]) -> i32 {
    let own = region.at(x, z);
    if own == UNKNOWN || !takes(own) {
        return own;
    }
    let blended = region.blend().is_some();
    let layer = Layer::TREES;
    let seed = noise::mix(world_seed ^ noise::mix(salt ^ 0xEC07_0E5A));
    let world_x = (region.chunk_x() << 4) + x;
    let world_z = (region.chunk_z() << 4) + z;
    let u = vector(seed, world_x, world_z, 1);
    let (ux, uz) = (u[0], u[1]);
    let (wx, wz) = (w[0], w[1]);
    let k = region.k();
    let sticky_limit = if kind(own) == Kind::SAND {
        0
    } else {
        (REACH as i64).min(1i64.max(jmath::round(jmath::max(ZONE_TREES, TREE_ROW_TREES) * k))) as i32
    };
    if sticky_limit > 0 {
        let f = 1.0 + 0.4 * wx as f64 / WARP as f64;
        let limit = 1i64.max(jmath::round(sticky_limit as f64 * 1.41));
        for width in WIDTHS {
            if width as i64 > limit {
                continue;
            }
            let mut sgn = 1i32;
            while sgn >= -1 {
                let dx = jmath::round(sgn as f64 * ux * width as f64) as i32;
                let dz = jmath::round(sgn as f64 * uz * width as f64) as i32;
                sgn -= 2;
                if dx == 0 && dz == 0 {
                    continue;
                }
                let other = region.at(x + dx, z + dz);
                if other == UNKNOWN {
                    return UNKNOWN;
                }
                if other == own {
                    continue;
                }
                let info = pair_info(own, other, layer, k, blended);
                if info & STICKY == 0 {
                    continue;
                }
                if 1i64.max(jmath::round((info & BLOCKS) as f64 * f)) >= width as i64 {
                    return other;
                }
            }
        }
    }
    let mut bx = x;
    let mut bz = z;
    let mut base = own;
    let mut cap = REACH;
    if wx != 0 || wz != 0 {
        let c = region.at(x + wx, z + wz);
        if c == UNKNOWN {
            return UNKNOWN;
        }
        if c == own || pair_info(own, c, layer, k, blended) & FOLLOWS != 0 {
            bx += wx;
            bz += wz;
            base = c;
            cap = REACH - wx.abs().max(wz.abs());
        }
    }
    cap = (cap as i64).min((REACH as i64).min(1i64.max(jmath::round(24.0 * k)))) as i32;
    for width in WIDTHS {
        if width > cap {
            continue;
        }
        let dx = jmath::round(ux * width as f64) as i32;
        let dz = jmath::round(uz * width as f64) as i32;
        if dx == 0 && dz == 0 {
            continue;
        }
        let other = region.at(bx + dx, bz + dz);
        if other == UNKNOWN {
            return UNKNOWN;
        }
        if other == base {
            continue;
        }
        let info = pair_info(base, other, layer, k, blended);
        if info & SYMMETRIC != 0 && (info & BLOCKS) >= width {
            return if other == own || pair_info(own, other, layer, k, blended) & FOLLOWS != 0 { other } else { base };
        }
    }
    base
}

/// The meander (blocks, x and z) of the world column (x, z), as [`Region::warp`] gives it for the columns of its chunk.
pub fn warp_at(world_seed: i64, k: f64, x: i32, z: i32) -> [i32; 2] {
    let n = Noises::of(world_seed).warp;
    let wavelength = jmath::max(WARP_MIN_WAVELENGTH as f64, WARP_WAVELENGTH * k);
    let gx = x.div_euclid(4) * 4;
    let gz = z.div_euclid(4) * 4;
    let mut cx = [0.0f64; 4];
    let mut cz = [0.0f64; 4];
    let mut corner = [0.0f64; 2];
    for a in 0..2 {
        for b in 0..2 {
            warp_corner(&n, wavelength, gx + 4 * a, gz + 4 * b, &mut corner, 0);
            cx[(a * 2 + b) as usize] = corner[0];
            cz[(a * 2 + b) as usize] = corner[1];
        }
    }
    let fx = (x - gx) as f64 / 4.0;
    let fz = (z - gz) as f64 / 4.0;
    [jmath::round(corners(&cx, fx, fz)) as i32, jmath::round(corners(&cz, fx, fz)) as i32]
}

fn warp_corner(n: &Noise, wavelength: f64, cx: i32, cz: i32, out: &mut [f64], at: usize) {
    let w = WARP as f64;
    let mut wx = w * jmath::clamp(n.at(cx as f64, cz as f64, wavelength) / 0.5, -1.0, 1.0);
    let mut wz = w * jmath::clamp(n.at(cx as f64 + 5_003.0, cz as f64 - 3_001.0, wavelength) / 0.5, -1.0, 1.0);
    let len = (wx * wx + wz * wz).sqrt();
    if len > w {
        wx *= w / len;
        wz *= w / len;
    }
    out[at] = wx;
    out[at + 1] = wz;
}

fn corners(g: &[f64; 4], fx: f64, fz: f64) -> f64 {
    let top = g[0] + (g[2] - g[0]) * fx;
    let bottom = g[1] + (g[3] - g[1]) * fx;
    top + (bottom - top) * fz
}

const ANGLES: usize = 1024;

/// HotSpot's `Math.cos/sin(2π i / 1024)` where they differ from fdlibm (bit patterns from `ecotone_angles.txt`).
const HOTSPOT_ANGLES: [(usize, u64, u64); 75] = [
    (9, 0x3FEFF3830F8D575C, 0x3FAC428D12C0D7E2),
    (27, 0x3FEF8FD5FFAE41DB, 0x3FC51BDF8597C5F1),
    (41, 0x3FEEFE220C0B95ED, 0x3FCFDCDC1ADFEDF8),
    (62, 0x3FEDB6526238A09B, 0x3FD7C3A9311DCCE7),
    (65, 0x3FED7D0B02B8ECFA, 0x3FD8DAA52EC8A4AF),
    (85, 0x3FEBBED7C49380EA, 0x3FDFE2F64BE71210),
    (86, 0x3FEBA5AA673590D3, 0x3FE01CFC874C3EB7),
    (119, 0x3FE7D7836CC33DB3, 0x3FE5581038975137),
    (120, 0x3FE7B5DF226AAFAF, 0x3FE57D69348CEC9F),
    (121, 0x3FE79400574F55E5, 0x3FE5A28D2A5D7250),
    (125, 0x3FE70A42B3176D7A, 0x3FE63503A31C1BE9),
    (136, 0x3FE57D69348CEC9F, 0x3FE7B5DF226AAFAF),
    (139, 0x3FE50CC09F59A09B, 0x3FE81A1B33B57ACB),
    (140, 0x3FE4E6CABBE3E5E9, 0x3FE83B0E0BFF976D),
    (144, 0x3FE44CF325091DD6, 0x3FE8BC806B151741),
    (149, 0x3FE3884185DFEB22, 0x3FE958EFE48E6DD7),
    (150, 0x3FE36058B10659F3, 0x3FE9777EF4C7D741),
    (169, 0x3FE0485626AE221A, 0x3FEB8C38D27504E9),
    (186, 0x3FDAA6C82B6D3FCC, 0x3FED17E7743E35DB),
    (193, 0x3FD820E3B04EAAC5, 0x3FEDA383A9668987),
    (194, 0x3FD7C3A9311DCCE8, 0x3FEDB6526238A09A),
    (297, 0xBFCFDCDC1ADFEDF7, 0x3FEEFE220C0B95ED),
    (329, 0xBFDBB7CF2304BD00, 0x3FECD7D9898B32F6),
    (334, 0xBFDD79775B86E38A, 0x3FEC678B3488739B),
    (344, 0xBFE073879922FFED, 0x3FEB728345196E3E),
    (352, 0xBFE1C73B39AE68C6, 0x3FEA9B66290EA1A5),
    (387, 0xBFE70A42B3176D7A, 0x3FE63503A31C1BE9),
    (391, 0xBFE79400574F55E5, 0x3FE5A28D2A5D7250),
    (396, 0xBFE83B0E0BFF976E, 0x3FE4E6CABBE3E5E8),
    (406, 0xBFE9777EF4C7D741, 0x3FE36058B10659F4),
    (425, 0xBFEB8C38D27504E7, 0x3FE0485626AE221D),
    (427, 0xBFEBBED7C49380EB, 0x3FDFE2F64BE7120E),
    (477, 0xBFEF43D085FF92DD, 0x3FCB4732EF3D6724),
    (482, 0xBFEF7599A3A12077, 0x3FC76DD9DE50BF2F),
    (486, 0xBFEF97F924C9099B, 0x3FC45576B1293E5B),
    (549, 0xBFEF2DC9C9089A9D, 0xBFCCCF8CB312B27E),
    (563, 0xBFEE7227DB6A9745, 0xBFD3B3CEFA0414B6),
    (568, 0xBFEE212104F686E5, 0xBFD58F9A75AB1FDE),
    (593, 0xBFEC20DE3FA971B1, 0xBFDE83E0EAF8510F),
    (601, 0xBFEB5889FE921405, 0xBFE09E907417C5E1),
    (609, 0xBFEA7F58529FE69D, 0xBFE1F0F08BBC861A),
    (629, 0xBFE81A1B33B57ACD, 0xBFE50CC09F59A09A),
    (646, 0xBFE5C77BBE65018E, 0xBFE771E75F03725F),
    (673, 0xBFE19D5A09F2B9B9, 0xBFEAB7325916C0D4),
    (676, 0xBFE11EB3541B4B23, 0xBFEB090A581501FF),
    (679, 0xBFE09E907417C5DF, 0xBFEB5889FE921406),
    (682, 0xBFE01CFC874C3EBB, 0xBFEBA5AA673590D0),
    (688, 0xBFDE2B5D3806F63F, 0xBFEC38B2F180BDB0),
    (719, 0xBFD2F422DAEC0384, 0xBFEE9084361DF7F3),
    (749, 0xBFBDC70ECBAE9FC9, 0xBFEFC8646CFEB721),
    (801, 0x3FC9BDCBF2DC435F, 0xBFEF58A2B1789E85),
    (818, 0x3FD35410C2E18153, 0xBFEE817BAB4CD10D),
    (841, 0x3FDBB7CF2304BCFE, 0xBFECD7D9898B32F7),
    (846, 0x3FDD79775B86E381, 0xBFEC678B3488739D),
    (849, 0x3FDE83E0EAF8510F, 0xBFEC20DE3FA971B1),
    (863, 0x3FE19D5A09F2B9B7, 0xBFEAB7325916C0D5),
    (868, 0x3FE26D054CDD12DB, 0xBFEA29A7A0462785),
    (872, 0x3FE30FF7FCE17031, 0xBFE9B3E047F38744),
    (877, 0x3FE3D78238C58343, 0xBFE91B166FD49DA2),
    (878, 0x3FE3FED9534556D2, 0xBFE8FBCCA3EF940E),
    (886, 0x3FE5328292A35593, 0xBFE7F8ECE3571773),
    (889, 0x3FE5A28D2A5D724E, 0xBFE79400574F55E7),
    (893, 0x3FE63503A31C1BE7, 0xBFE70A42B3176D7C),
    (899, 0x3FE70A42B3176D79, 0xBFE63503A31C1BE9),
    (905, 0x3FE7D7836CC33DAE, 0xBFE558103897513C),
    (912, 0x3FE8BC806B15173E, 0xBFE44CF325091DDA),
    (913, 0x3FE8DC45331698CD, 0xBFE425FF178E6BB1),
    (915, 0x3FE91B166FD49DA0, 0xBFE3D78238C58347),
    (922, 0x3FE9EF43EF29AF93, 0xBFE2BEDB25FAF3EC),
    (925, 0x3FEA4678C8119AC7, 0xBFE243D5FB98AC20),
    (931, 0x3FEAEE04B43C1474, 0xBFE14915AF336CEA),
    (951, 0x3FECD7D9898B32F5, 0xBFDBB7CF2304BD05),
    (955, 0x3FED2CB220E0EF9D, 0xBFDA4B4127DEA1EA),
    (973, 0x3FEE7227DB6A9744, 0xBFD3B3CEFA0414BC),
    (979, 0x3FEEC9B2D3C3BF84, 0xBFD172A0D7765177),
];

/// The cosine and sine table of the vectors (`Math.cos/sin(2π i / 1024)` in Java): computed with fdlibm, then the
/// 75 entries where HotSpot's intrinsics give another last bit are set to HotSpot's values; the golden test compares the
/// whole table with HotSpot's bit for bit.
pub fn angle_table() -> &'static ([f64; ANGLES], [f64; ANGLES]) {
    static TABLE: OnceLock<([f64; ANGLES], [f64; ANGLES])> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut c = [0.0; ANGLES];
        let mut s = [0.0; ANGLES];
        for i in 0..ANGLES {
            let a = 2.0 * std::f64::consts::PI * i as f64 / ANGLES as f64;
            c[i] = crate::fdlibm::cos(a);
            s[i] = crate::fdlibm::sin(a);
        }
        for (i, cos, sin) in HOTSPOT_ANGLES {
            c[i] = f64::from_bits(cos);
            s[i] = f64::from_bits(sin);
        }
        (c, s)
    })
}

/// Random vector of the column at world (x, z): the horizontal part of a uniform point on the unit sphere.
pub fn vector(seed: i64, x: i32, z: i32, patch: i32) -> [f64; 2] {
    let h = if patch <= 1 {
        hash(seed, x, z)
    } else {
        let j = hash(seed ^ 0x2545_F491_4F6C_DD1D, x, z);
        let jx = ((j & 0xFF) % 3) as i32 - 1;
        let jz = ((((j as u64) >> 8) & 0xFF) % 3) as i32 - 1;
        hash(seed ^ 0x7A7C_4E5B, (x + jx).div_euclid(patch), (z + jz).div_euclid(patch))
    };
    let s = 2.0 * tree_stand_plan::unit(h) - 1.0;
    let phi = ((noise::mix(h) as u64) >> 54) as usize;
    let r = jmath::max(0.0, 1.0 - s * s).sqrt();
    let (cos, sin) = angle_table();
    [r * cos[phi], r * sin[phi]]
}

fn hash(seed: i64, x: i32, z: i32) -> i64 {
    noise::mix(
        seed ^ noise::mix(
            (x as i64).wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64).wrapping_add((z as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4Fu64 as i64)),
        ),
    )
}

/// Forest edge classes of a chunk, per layer ([`Edge`] ordinals): the mantle for the understory, the fringe for the
/// ground layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edges {
    pub shrubs: [u8; 256],
    pub ground: [u8; 256],
}

impl Edges {
    pub const NONE: Edges = Edges { shrubs: [0; 256], ground: [0; 256] };
}

/// Forest edges of the 256 columns of the chunk (see the module description); an open column of the mantle takes the
/// code of the nearest forest column in `shrub_codes`, the fringe and the forest floor exchange codes in `ground_codes`.
///
/// `noises`: the world's noises, or `None` for the nominal widths without the meander, clumps and patches.
pub fn edges(region: &Region, noises: Option<&Noises>, shrub_codes: &mut [i32], ground_codes: &mut [i32]) -> Edges {
    let k = region.k();
    let depth = jmath::max(MANTLE_MIN, MANTLE * k);
    let out = jmath::max(1.0, MANTLE_OUT * k);
    let fringe = jmath::max(FRINGE_MIN, FRINGE * k);
    let inner = jmath::max(1.0, FRINGE_IN * k);
    let widest = 1.5 * jmath::max(2.0 * depth, jmath::max(fringe, out + 3.0)) + 2.0;
    let warp_reach = if noises.is_none() { 0 } else { WARP };
    let reach = REACH.min(widest.ceil() as i32 + warp_reach + 1);
    let lo = -reach;
    let n = 16 + 2 * reach;
    if region.uniform() {
        return Edges::NONE;
    }
    let mut any_forest = false;
    let mut any_open = false;
    let mut a = 0;
    while a < n && !(any_forest && any_open) {
        for b in 0..n {
            let code = region.at(lo + a, lo + b);
            if code != UNKNOWN && land_zone(code) {
                let kd = kind(code);
                any_forest |= woodland(kd);
                any_open |= open(kd);
            }
        }
        a += 1;
    }
    if !any_forest || !any_open {
        return Edges::NONE;
    }
    let nn = (n * n) as usize;
    let mut to_forest = vec![0i32; nn];
    let mut forest = vec![0i32; nn];
    let mut to_open = vec![0i32; nn];
    let mut open_src = vec![0i32; nn];
    let far = i32::MAX / 4;
    for a in 0..n {
        for b in 0..n {
            let code = region.at(lo + a, lo + b);
            let kd = if code == UNKNOWN || !land_zone(code) { Kind::WATER } else { kind(code) };
            let c = (a * n + b) as usize;
            to_forest[c] = if woodland(kd) { 0 } else { far };
            forest[c] = if woodland(kd) { c as i32 } else { -1 };
            to_open[c] = if open(kd) { 0 } else { far };
            open_src[c] = if open(kd) { c as i32 } else { -1 };
        }
    }
    chamfer(&mut to_forest, &mut forest, n);
    chamfer(&mut to_open, &mut open_src, n);
    let mut shrubs = [0u8; 256];
    let mut ground = [0u8; 256];
    let warp = noises.map(|ns| region.warp(ns.seed));
    let seed = noises.map_or(0, |ns| noise::mix(ns.seed ^ 0x5B0B_ED6E));
    let x0 = region.chunk_x() << 4;
    let z0 = region.chunk_z() << 4;
    let gap_wave = jmath::max(GAP_MIN_WAVELENGTH, GAP_WAVELENGTH * k);
    let patch_wave = jmath::max(PATCH_MIN_WAVELENGTH, PATCH_WAVELENGTH * k);
    let src_code = |src: i32| region.at(lo + src / n, lo + src % n);
    for i in 0..256usize {
        let x = (i >> 4) as i32;
        let z = (i & 15) as i32;
        let own = region.at(x, z);
        if !takes(own) {
            continue;
        }
        let mut qx = x;
        let mut qz = z;
        let mut code = own;
        if let Some(w) = warp {
            if w[2 * i] != 0 || w[2 * i + 1] != 0 {
                let c = region.at(x + w[2 * i] as i32, z + w[2 * i + 1] as i32);
                if c != UNKNOWN && land_zone(c) && (c == own || edge_pair(own, c) || symmetric(own, c, Layer::TREES)) {
                    qx += w[2 * i] as i32;
                    qz += w[2 * i + 1] as i32;
                    code = c;
                }
            }
        }
        let kd = kind(code);
        let is_forest = woodland(kd);
        if !is_forest && !open(kd) {
            continue;
        }
        let c = ((qx - lo) * n + qz - lo) as usize;
        let d = (if is_forest { to_open[c] } else { to_forest[c] }) as f64 / 3.0;
        if d > widest {
            continue;
        }
        let wx = x0 + x;
        let wz = z0 + z;
        let mut f = 1.0;
        let mut clump = true;
        let mut patch = 0.5;
        let mut chance = 1.0;
        if let Some(ns) = noises {
            f = 1.0 + 0.5 * jmath::clamp(ns.widths.at(wx as f64, wz as f64, EDGE_WAVELENGTH * k) / 0.7, -1.0, 1.0);
            clump = LandscapeModel::noise_quantile(ns.patches.at(wx as f64, wz as f64, gap_wave)) >= GAP_SHARE;
            patch = LandscapeModel::noise_quantile(ns.patches.at(wx as f64 + 7_717.0, wz as f64 - 2_903.0, patch_wave));
            chance = tree_stand_plan::unit(hash(seed, wx, wz));
        }
        let s = if is_forest { -d } else { d };
        let mut floor_edge = inner * (2.0 * patch - 1.0);
        if noises.is_none() {
            floor_edge = -inner;
        }
        let mantle_in = depth * f;
        let mantle_out = out * f;
        let mantle = if s <= 0.0 {
            if d <= mantle_in { clump || chance < GAP_CHANCE } else { chance < SPORADIC * (2.0 - d / mantle_in) }
        } else if d <= mantle_out {
            clump || chance < GAP_CHANCE
        } else {
            chance < SPORADIC * (1.0 - (d - mantle_out) / 3.0)
        };
        if mantle {
            shrubs[i] = Edge::MANTLE.ordinal() as u8;
            if !is_forest {
                shrub_codes[i] = src_code(forest[c]);
            }
        }
        if s >= floor_edge && s <= fringe * f {
            ground[i] = Edge::FRINGE.ordinal() as u8;
            if is_forest {
                ground_codes[i] = src_code(open_src[c]);
            }
        } else if !is_forest && s < floor_edge {
            ground_codes[i] = src_code(forest[c]);
        }
    }
    Edges { shrubs, ground }
}

/// Two-pass 3-4 chamfer distance transform in place (thirds of a block), carrying the nearest source cell along.
fn chamfer(d: &mut [i32], src: &mut [i32], n: i32) {
    const OFFSETS: [[i32; 3]; 4] = [[-1, 0, 3], [-1, -1, 4], [-1, 1, 4], [0, -1, 3]];
    for pass in 0..2 {
        let sign = if pass == 0 { 1 } else { -1 };
        for s in 0..n * n {
            let c = if pass == 0 { s } else { n * n - 1 - s };
            let a = c / n;
            let b = c % n;
            for o in OFFSETS {
                let na = a + sign * o[0];
                let nb = b + sign * o[1];
                if na < 0 || na >= n || nb < 0 || nb >= n {
                    continue;
                }
                let nc = (na * n + nb) as usize;
                let c = c as usize;
                if d[nc] + o[2] < d[c] {
                    d[c] = d[nc] + o[2];
                    src[c] = src[nc];
                }
            }
        }
    }
}
