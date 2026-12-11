//! `TatraSites`: where the Tatra details are. A grid of cells per kind, in each at most one anchor at a hashed place,
//! kept where the landscape model says the place suits the kind. Pure functions of the seed, the settings and the model.

use crate::habitat::{Habitat, HabitatBiome};
use crate::jmath;
use crate::landscape::{LandscapeModel, LandscapeScale, Substrate};
use crate::noise::mix;

/// Slope window: the model is sampled this far from the anchor (m).
const WINDOW: f64 = 3.0;
/// The anchor lies this far from the edges of its chunk (blocks) at least.
pub const MARGIN: i32 = 4;
/// Highest model ground (m) of a waterfall anchor (the source must not freeze).
pub const WATERFALL_MAX_HEIGHT: f64 = 1_850.0;
/// Greatest distance from the anchor of a block a plan of any kind reads or writes.
pub const EXTENT: i32 = MARGIN + 16;

/// The kinds of detail the anchors stand for (`TatraSites.Kind`, in this order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Waterfall,
    Spring,
    CaveMouth,
    ShepherdHut,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Waterfall, Kind::Spring, Kind::CaveMouth, Kind::ShepherdHut];

    /// Side of a grid cell in chunks at the gameplay scale.
    pub fn chunks(self) -> i32 {
        match self {
            Kind::Waterfall => 24,
            Kind::Spring => 20,
            Kind::CaveMouth => 8,
            Kind::ShepherdHut => 10,
        }
    }

    fn chance(self) -> f64 {
        match self {
            Kind::Waterfall => 0.40,
            Kind::Spring => 0.55,
            Kind::CaveMouth => 0.80,
            Kind::ShepherdHut => 0.12,
        }
    }

    fn salt(self) -> i64 {
        match self {
            Kind::Waterfall => 0x7A1F_C5E3_91B2_0D47u64 as i64,
            Kind::Spring => 0x2C94_E017_B6D5_3A8Fu64 as i64,
            Kind::CaveMouth => 0x58D0_1B6E_F3A9_C472u64 as i64,
            Kind::ShepherdHut => 0x13E7_A94C_0F82_D5B6u64 as i64,
        }
    }

    /// The Java enum name (golden files).
    pub fn name(self) -> &'static str {
        match self {
            Kind::Waterfall => "WATERFALL",
            Kind::Spring => "SPRING",
            Kind::CaveMouth => "CAVE_MOUTH",
            Kind::ShepherdHut => "SHEPHERD_HUT",
        }
    }

    /// Id of the `find` target that searches the kind.
    pub fn target_id(self) -> &'static str {
        match self {
            Kind::Waterfall => "waterfall",
            Kind::Spring => "karst_spring",
            Kind::CaveMouth => "cave_mouth",
            Kind::ShepherdHut => "shepherd_hut",
        }
    }
}

/// An anchor: the kind, the column, a seed for the plan and the rock of the column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub seed: i64,
    pub rock: Substrate,
}

/// Whether the kind exists in the mode (a hut only in the present-day one).
pub fn exists(kind: Kind, present_day: bool) -> bool {
    kind != Kind::ShepherdHut || present_day
}

/// Cell side in chunks of the kind in the model's scale.
pub fn cell_chunks(m: &LandscapeModel, kind: Kind) -> i32 {
    let scaled = jmath::round(kind.chunks() as f64 * m.scale().mountain_spacing / LandscapeScale::GAMEPLAY.mountain_spacing);
    (kind.chunks() as i64).max(scaled) as i32
}

/// The anchor of the grid cell of the kind if the place suits the kind; `codes` gives the habitat code of a column (None
/// skips the habitat test of a hut).
pub fn site(
    m: &LandscapeModel,
    kind: Kind,
    cell_x: i32,
    cell_z: i32,
    present_day: bool,
    codes: Option<&dyn Fn(f64, f64) -> i32>,
) -> Option<Site> {
    if !m.has_tatra() || !exists(kind, present_day) {
        return None;
    }
    let a = anchor(m, kind, cell_x, cell_z)?;
    suited(m, kind, a, codes)
}

/// The hashed anchor of the cell, [x, z, hash], without the test of the place.
fn anchor(m: &LandscapeModel, kind: Kind, cell_x: i32, cell_z: i32) -> Option<[i64; 3]> {
    let cell = (cell_x as i64).wrapping_mul(0x632B_E59B_D9B4_E019u64 as i64).wrapping_add((cell_z as i64).wrapping_mul(0x8515_7AF5));
    let h = mix(m.seed() ^ kind.salt() ^ mix(cell));
    if ((h as u64 >> 11) as f64) * (1.0 / (1u64 << 53) as f64) >= kind.chance() {
        return None;
    }
    let n = cell_chunks(m, kind) as i64;
    let h2 = mix(h ^ 0x6C07_8965_D1B3_F4E9u64 as i64);
    let u = h2 as u64;
    let x = (cell_x as i64 * n + jmath::floor_mod((u >> 3) as i64, n)) * 16 + MARGIN as i64 + jmath::floor_mod((u >> 40) as i64, 8);
    let z = (cell_z as i64 * n + jmath::floor_mod((u >> 22) as i64, n)) * 16 + MARGIN as i64 + jmath::floor_mod((u >> 50) as i64, 8);
    Some([x, z, h])
}

/// The site at the anchor if the model says the place suits the kind.
fn suited(m: &LandscapeModel, kind: Kind, a: [i64; 3], codes: Option<&dyn Fn(f64, f64) -> i32>) -> Option<Site> {
    let x = a[0] as i32;
    let z = a[1] as i32;
    if !m.tatra_rock(x as f64, z as f64) {
        return None;
    }
    let s = m.sample(x as f64, z as f64);
    let rock = s.terrain.rock?;
    if s.has_water() {
        return None;
    }
    let height = s.surface;
    let slope = block_slope(m, x as f64, z as f64, height);
    let carbonate = rock == Substrate::LIMESTONE || rock == Substrate::DOLOMITE;
    let ok = match kind {
        Kind::Waterfall => (800.0..=WATERFALL_MAX_HEIGHT).contains(&height) && (0.45..=1.6).contains(&slope),
        Kind::Spring => carbonate && (650.0..=1150.0).contains(&height) && slope <= 0.4,
        Kind::CaveMouth => carbonate && (800.0..=2000.0).contains(&height) && slope >= 0.8,
        Kind::ShepherdHut => (700.0..=2100.0).contains(&height) && slope <= 0.3 && open_land(codes, x, z),
    };
    ok.then(|| Site { kind, x, z, seed: mix(a[2] ^ 0x4F1B_BCDC_BCD9_5C2Du64 as i64), rock })
}

/// Whether the column is open land of the mountains (a hala or a glade); true without codes.
pub fn open_land(codes: Option<&dyn Fn(f64, f64) -> i32>, x: i32, z: i32) -> bool {
    let Some(codes) = codes else {
        return true;
    };
    let b = Habitat::biome(codes(x as f64, z as f64));
    b == HabitatBiome::ALPINE_GRASSLAND || b == HabitatBiome::HAY_MEADOW
}

/// Slope of the model ground at the point in blocks per block.
pub fn block_slope(m: &LandscapeModel, x: f64, z: f64, height: f64) -> f64 {
    let dx = m.sample(x + WINDOW, z).surface - m.sample(x - WINDOW, z).surface;
    let dz = m.sample(x, z + WINDOW).surface - m.sample(x, z - WINDOW).surface;
    jmath::hypot(dx, dz) / (2.0 * WINDOW) * m.tatra_blocks_per_meter(height)
}

/// The anchors of every kind that lie in the chunk, in the order of the kinds.
pub fn in_chunk(
    m: &LandscapeModel,
    chunk_x: i32,
    chunk_z: i32,
    present_day: bool,
    codes: Option<&dyn Fn(f64, f64) -> i32>,
) -> Vec<Site> {
    let mut out = Vec::new();
    if !m.has_tatra() {
        return out;
    }
    for kind in Kind::ALL {
        if !exists(kind, present_day) {
            continue;
        }
        let n = cell_chunks(m, kind);
        let Some(a) = anchor(m, kind, chunk_x.div_euclid(n), chunk_z.div_euclid(n)) else {
            continue;
        };
        if (a[0] as i32) >> 4 != chunk_x || (a[1] as i32) >> 4 != chunk_z {
            continue;
        }
        if let Some(s) = suited(m, kind, a, codes) {
            out.push(s);
        }
    }
    out
}

/// The anchor of any kind nearest the point within `radius` blocks, or None.
pub fn nearest(
    m: &LandscapeModel,
    x: f64,
    z: f64,
    radius: f64,
    present_day: bool,
    codes: Option<&dyn Fn(f64, f64) -> i32>,
) -> Option<Site> {
    if !m.has_tatra() {
        return None;
    }
    let mut best = None;
    let mut best_distance = radius;
    let c0x = ((x - radius) / 16.0).floor() as i32;
    let c1x = ((x + radius) / 16.0).floor() as i32;
    let c0z = ((z - radius) / 16.0).floor() as i32;
    let c1z = ((z + radius) / 16.0).floor() as i32;
    for cx in c0x..=c1x {
        for cz in c0z..=c1z {
            for s in in_chunk(m, cx, cz, present_day, codes) {
                let d = jmath::hypot(s.x as f64 - x, s.z as f64 - z);
                if d <= best_distance {
                    best_distance = d;
                    best = Some(s);
                }
            }
        }
    }
    best
}

/// The nearest anchor of the kind to the origin of the search: the massifs within `radius` by the distance of their
/// centres, each searched in square rings of cells around its centre up to its reach; [x, z] of the first found.
#[allow(clippy::too_many_arguments)]
pub fn find(
    m: &LandscapeModel,
    kind: Kind,
    ox: f64,
    oz: f64,
    radius: f64,
    present_day: bool,
    codes: Option<&dyn Fn(f64, f64) -> i32>,
    cancelled: &dyn Fn() -> bool,
) -> Option<[f64; 2]> {
    if !m.has_tatra() || !exists(kind, present_day) {
        return None;
    }
    let mut massifs = m.tatras(ox - radius, oz - radius, ox + radius, oz + radius);
    massifs.retain(|t| jmath::hypot(t.x - ox, t.z - oz) <= radius);
    // Comparator.comparingDouble: Double.compare, a stable sort.
    massifs.sort_by(|a, b| jmath::hypot(a.x - ox, a.z - oz).total_cmp(&jmath::hypot(b.x - ox, b.z - oz)));
    for t in massifs {
        let cell = cell_chunks(m, kind) * 16;
        let cx = (jmath::round(t.x) as i32).div_euclid(cell);
        let cz = (jmath::round(t.z) as i32).div_euclid(cell);
        let rings = (t.reach / cell as f64).ceil() as i32;
        for r in 0..=rings {
            if cancelled() {
                return None;
            }
            let mut best: Option<Site> = None;
            let mut best_distance = f64::MAX;
            for dx in -r..=r {
                for dz in -r..=r {
                    if dx.abs().max(dz.abs()) != r {
                        continue;
                    }
                    if let Some(s) = site(m, kind, cx + dx, cz + dz, present_day, codes) {
                        let d = jmath::hypot(s.x as f64 - t.x, s.z as f64 - t.z);
                        if d < best_distance {
                            best_distance = d;
                            best = Some(s);
                        }
                    }
                }
            }
            if let Some(b) = best {
                return Some([b.x as f64, b.z as f64]);
            }
        }
    }
    None
}
