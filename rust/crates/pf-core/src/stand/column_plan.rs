//! `ColumnPlan`: the column plan of a vegetation layer (docs/03-m2-biomy.md §8.2): deadwood, understory, waterside
//! zones, ground layer and aquatic plants walk the 256 columns of a chunk, and each column takes the first palette rule
//! that matches its habitat code, its medium, its top ground block and its forest edge class. The rule covers a share
//! of its columns with plants chosen by weight. Both random values of a column are uniform in [0, 1) and depend only
//! on the world coordinates (and, with patches, on the column's patch: square cells or rounded blobs).

use super::habitat_match::HabitatMatch;
use super::tree_stand_plan::unit;
use crate::landscape::types::java_enum;
use crate::noise;

java_enum!(
    /// Where a plant stands (the order is part of the packed placements).
    Medium { LAND, SHORE, WATER_BOTTOM, WATER_SURFACE, PUDDLE_SHORE, SEAWARD_EDGE }
);

java_enum!(
    /// Kind of the top ground block, as far as plants are concerned.
    Ground { GRASS, DIRT, PODZOL, MUD, MOSS, SAND, GRAVEL, CLAY, OTHER }
);

java_enum!(
    /// Shape of the patches of a rule.
    PatchShape { CELLS, BLOBS }
);

/// Bits of [`Columns::side`]: the model's water beside the top block.
pub const SIDE_WATER: i32 = 1;
/// A puddle of the micro-relief beside the top block.
pub const SIDE_PUDDLE: i32 = 2;
/// The wet beach or the sea within 2 blocks.
pub const SIDE_SEAWARD: i32 = 4;

/// Share of the values of a patchy rule taken from the patch rather than from the column.
pub const PATCH_SHARE: f64 = 0.6;
/// The same for the rounded patches.
pub const BLOB_SHARE: f64 = 0.75;
/// Amplitude of the warp of the rounded patches, in patch sizes.
pub const BLOB_WARP: f64 = 0.55;
pub const BLOB_SALT: i64 = 0x4F1B_6C3A_29D7_E085;
pub const SCATTER_SALT: i64 = 0x5CA7_7E2D;

/// A palette rule resolved for planning.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub matcher: HabitatMatch,
    pub medium: Medium,
    pub min_depth: i32,
    pub max_depth: i32,
    /// Mask of [`Ground`] ordinals the top block must be (0: any).
    pub grounds: i32,
    pub coverage: f64,
    pub patch: i32,
    pub plants: Vec<i32>,
    pub weights: Vec<i32>,
    /// Mask of edge ordinals the column must have (0: any).
    pub edges: i32,
    pub shape: PatchShape,
    /// Index of the first scattered plant (`plants.len()`: none).
    pub scattered_from: usize,
}

impl Rule {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        matcher: HabitatMatch,
        medium: Medium,
        min_depth: i32,
        max_depth: i32,
        grounds: i32,
        coverage: f64,
        patch: i32,
        plants: Vec<i32>,
        weights: Vec<i32>,
        edges: i32,
        shape: PatchShape,
        scattered_from: usize,
    ) -> Rule {
        assert_eq!(plants.len(), weights.len(), "plants and weights differ in length");
        assert!(scattered_from <= plants.len(), "scatteredFrom out of range");
        Rule { matcher, medium, min_depth, max_depth, grounds, coverage, patch, plants, weights, edges, shape, scattered_from }
    }

    pub fn applies(&self, code: i32, depth: i32, ground: i32, side: i32, edge: i32) -> bool {
        if self.edges != 0 && ((self.edges as u32) >> edge & 1) == 0 {
            return false;
        }
        let medium = match self.medium {
            Medium::LAND => depth == 0,
            Medium::SHORE => depth == 0 && side & SIDE_WATER != 0,
            Medium::PUDDLE_SHORE => depth == 0 && side & (SIDE_WATER | SIDE_PUDDLE) == SIDE_PUDDLE,
            Medium::SEAWARD_EDGE => depth == 0 && side & SIDE_SEAWARD != 0,
            Medium::WATER_BOTTOM | Medium::WATER_SURFACE => depth >= self.min_depth && depth <= self.max_depth && depth > 0,
        };
        medium && (self.grounds == 0 || ((self.grounds as u32) >> ground & 1) != 0) && self.matcher.matches(code)
    }
}

/// Rules in order: the first rule that applies to a column decides it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Palette {
    pub rules: Vec<Rule>,
}

impl Palette {
    pub fn new(rules: Vec<Rule>) -> Palette {
        Palette { rules }
    }

    /// Index of the first rule that applies, or -1.
    pub fn rule_for(&self, code: i32, depth: i32, ground: i32, side: i32, edge: i32) -> i32 {
        self.rules.iter().position(|r| r.applies(code, depth, ground, side, edge)).map_or(-1, |r| r as i32)
    }
}

/// Data of the 256 columns of a chunk (index `x * 16 + z`).
#[derive(Clone, Debug, PartialEq)]
pub struct Columns {
    pub codes: Vec<i32>,
    pub water_depth: Vec<i32>,
    /// [`Ground`] ordinal of the top ground block.
    pub ground: Vec<i32>,
    pub side: Vec<u8>,
    /// Forest edge class of each column, or `None` for none.
    pub edge: Option<Vec<u8>>,
}

impl Columns {
    /// The same columns with other habitat codes and forest edge classes (the ecotones of a layer).
    pub fn with(&self, codes: Vec<i32>, edge: Option<Vec<u8>>) -> Columns {
        Columns { codes, edge, ..self.clone() }
    }
}

/// Medium of a packed placement.
pub fn medium(placement: i32) -> Medium {
    Medium::of(((placement as u32) >> 13 & 7) as usize)
}

/// Column (`x * 16 + z`) of a packed placement.
pub fn column(placement: i32) -> i32 {
    ((placement as u32) >> 16) as i32
}

/// Plant index of a packed placement.
pub fn plant(placement: i32) -> i32 {
    placement & 0x1FFF
}

/// Placements of the chunk, each packed as `column << 16 | medium << 13 | plant`, in column order.
pub fn of(columns: &Columns, palette: &Palette, world_seed: i64, chunk_x: i32, chunk_z: i32, salt: i64) -> Vec<i32> {
    let mut out = Vec::new();
    let seed = noise::mix(world_seed ^ noise::mix(salt));
    let x0 = chunk_x << 4;
    let z0 = chunk_z << 4;
    for i in 0..256usize {
        let edge = columns.edge.as_ref().map_or(0, |e| e[i] as i32);
        let r = palette.rule_for(columns.codes[i], columns.water_depth[i], columns.ground[i], columns.side[i] as i32, edge);
        if r < 0 {
            continue;
        }
        let rule = &palette.rules[r as usize];
        let x = x0 + (i >> 4) as i32;
        let z = z0 + (i & 15) as i32;
        let cover_patch = if rule.shape == PatchShape::BLOBS { 1 } else { rule.patch };
        if value_shaped(seed, x, z, 0x51A7, cover_patch, rule.shape) >= rule.coverage {
            continue;
        }
        let p = pick(rule, seed, x, z);
        if p >= 0 {
            out.push((i as i32) << 16 | (rule.medium.ordinal() as i32) << 13 | p);
        }
    }
    out
}

fn pick(rule: &Rule, seed: i64, x: i32, z: i32) -> i32 {
    let n = rule.plants.len();
    let from = rule.scattered_from;
    if from < n {
        let total = weight(rule, 0, n);
        if total <= 0 {
            return -1;
        }
        let t = value(seed, x, z, SCATTER_SALT, 1) * total as f64;
        let scattered = weight(rule, from, n);
        if t < scattered as f64 || from == 0 {
            return pick_in(rule, from, n, (t / scattered as f64).min(1.0 - f64::powi(2.0, -53)));
        }
        return pick_in(rule, 0, from, value_shaped(seed, x, z, 0x9E11, rule.patch, rule.shape));
    }
    pick_in(rule, 0, n, value_shaped(seed, x, z, 0x9E11, rule.patch, rule.shape))
}

fn weight(rule: &Rule, from: usize, to: usize) -> i32 {
    rule.weights[from..to].iter().fold(0i32, |a, &w| a.wrapping_add(w))
}

fn pick_in(rule: &Rule, from: usize, to: usize, v: f64) -> i32 {
    let total = weight(rule, from, to);
    if total <= 0 {
        return -1;
    }
    let mut target = v * total as f64;
    for k in from..to {
        target -= rule.weights[k] as f64;
        if target < 0.0 {
            return rule.plants[k];
        }
    }
    rule.plants[to - 1]
}

/// Uniform value in [0, 1) of the column at world (x, z) for patches of a shape.
pub fn value_shaped(seed: i64, x: i32, z: i32, salt: i64, patch: i32, shape: PatchShape) -> f64 {
    if shape == PatchShape::BLOBS && patch > 1 { blob(seed, x, z, salt, patch) } else { value(seed, x, z, salt, patch) }
}

/// Uniform value in [0, 1) of the column at world (x, z) with rounded patches.
pub fn blob(seed: i64, x: i32, z: i32, salt: i64, patch: i32) -> f64 {
    let h = hash(seed, x, z, salt);
    let h2 = noise::mix(h ^ 0x2545_F491_4F6C_DD1D);
    if (h2 & 0xFFFF) as f64 >= BLOB_SHARE * 65536.0 {
        return unit(h);
    }
    let warp_seed = seed ^ BLOB_SALT ^ salt;
    let wave = 2.0 * patch as f64;
    let p = patch as f64;
    let wx = (x as f64 + 0.5) / p + BLOB_WARP * (2.0 * smooth(warp_seed, x as f64 / wave, z as f64 / wave) - 1.0);
    let wz = (z as f64 + 0.5) / p
        + BLOB_WARP * (2.0 * smooth(warp_seed ^ 0x6A09_E667_F3BC_C909, x as f64 / wave, z as f64 / wave) - 1.0);
    let cx = wx.floor() as i32;
    let cz = wz.floor() as i32;
    let mut best = f64::MAX;
    let mut best_hash = 0i64;
    for dx in -1..=1 {
        for dz in -1..=1 {
            let c = hash(seed, cx + dx, cz + dz, salt ^ 0x7A7C_4E5B);
            let px = (cx + dx) as f64 + unit(noise::mix(c ^ 0x1));
            let pz = (cz + dz) as f64 + unit(noise::mix(c ^ 0x2));
            let d = (px - wx) * (px - wx) + (pz - wz) * (pz - wz);
            if d < best {
                best = d;
                best_hash = c;
            }
        }
    }
    unit(noise::mix(best_hash ^ 0x3))
}

/// Smooth value noise in [0, 1] at (u, v) in lattice units.
pub fn smooth(seed: i64, u: f64, v: f64) -> f64 {
    let iu = u.floor() as i32;
    let iv = v.floor() as i32;
    let mut fu = u - iu as f64;
    let mut fv = v - iv as f64;
    fu = fu * fu * (3.0 - 2.0 * fu);
    fv = fv * fv * (3.0 - 2.0 * fv);
    let a = unit(hash(seed, iu, iv, 0x3C6E_F372));
    let b = unit(hash(seed, iu + 1, iv, 0x3C6E_F372));
    let c = unit(hash(seed, iu, iv + 1, 0x3C6E_F372));
    let d = unit(hash(seed, iu + 1, iv + 1, 0x3C6E_F372));
    a + (b - a) * fu + (c - a) * fv + (a - b - c + d) * fu * fv
}

/// Uniform value in [0, 1) of the column at world (x, z): its own value, or for a patch size above 1 with probability
/// [`PATCH_SHARE`] the value of its patch.
pub fn value(seed: i64, x: i32, z: i32, salt: i64, patch: i32) -> f64 {
    let h = hash(seed, x, z, salt);
    let own = unit(h);
    if patch <= 1 {
        return own;
    }
    let h2 = noise::mix(h ^ 0x2545_F491_4F6C_DD1D);
    if (h2 & 0xFFFF) as f64 >= PATCH_SHARE * 65536.0 {
        return own;
    }
    let u = h2 as u64;
    let jx = ((u >> 16 & 0xFF) % 3) as i32 - 1;
    let jz = ((u >> 24 & 0xFF) % 3) as i32 - 1;
    let cx = (x + jx).div_euclid(patch);
    let cz = (z + jz).div_euclid(patch);
    unit(hash(seed, cx, cz, salt ^ 0x7A7C_4E5B))
}

fn hash(seed: i64, x: i32, z: i32, salt: i64) -> i64 {
    noise::mix(
        seed ^ noise::mix(
            (x as i64)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64)
                .wrapping_add((z as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4Fu64 as i64))
                .wrapping_add(salt),
        ),
    )
}
