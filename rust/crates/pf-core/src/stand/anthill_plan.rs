//! `AnthillPlan`: the plan of the anthills of the red wood ant (step FA8, option O4 of CP-D.2): a pure function of the
//! world seed and of what the world tells about a column ([`Site`]: its habitat code, how deep it lies in a canopy gap
//! and whether its stand is light).
//!
//! The world is cut into cells of [`CELL`] blocks; a cell holds a candidate with the chance [`cell_chance`], of a
//! drawn [`Size`], in one of its four chunks, at one of [`TRIES`] drawn positions. Of two candidates whose home chunks
//! touch only the one of the higher priority stays. A position is sited when every column of the mound lies in a forest
//! of the ant and the mound stands in a canopy gap, on a forest edge, or (pine forests, some candidates) in a light stand.

use super::ecotone;
use crate::habitat::{Habitat, HabitatBiome};
use crate::jmath;
use crate::landscape::types::java_enum;
use crate::noise::Noise;

pub const SALT: &str = "feature.ground.anthills";
pub const CELL: i32 = 32;
pub const SOURCE_DENSITY: f64 = 0.13;
pub const DENSITY_FACTOR: f64 = 5.0;
pub const DENSITY: f64 = SOURCE_DENSITY * DENSITY_FACTOR;
pub const SITED_SHARE: f64 = 0.18;
pub const WRITTEN_SHARE: f64 = 0.66;
pub const LIGHT_STAND_CHANCE: f64 = 1.0 / 3.0;
pub const TRIES: i32 = 4;
pub const WRITE_TRIES: i32 = 12;
pub const WINDOW_MIN: i32 = 2;
pub const MIN_SPACING: i32 = 20;
pub const EDGE_MIN: i32 = 3;
pub const EDGE_REACH: i32 = 12;
pub const EDGE_REACH_MIN: i32 = 6;
pub const RING: i32 = 12;
pub const GAP_MIN_DEPTH: f64 = 1.5;

const CHANCE_SALT: i64 = 0x7A11;
const X_SALT: i64 = 0x7A12;
const Z_SALT: i64 = 0x7A13;
const SIZE_SALT: i64 = 0x7A14;
const PRIORITY_SALT: i64 = 0x7A15;
const SHAPE_SALT: i64 = 0x7A16;
const LIGHT_SALT: i64 = 0x7A17;
const TRY_X_SALT: i64 = 0x7A40;
const TRY_Z_SALT: i64 = 0x7A80;

/// The chance of a cell to hold a candidate.
pub fn cell_chance() -> f64 {
    jmath::min(1.0, DENSITY * CELL as f64 * CELL as f64 / 10_000.0 / SITED_SHARE / WRITTEN_SHARE)
}

/// The forests of the red wood ant.
pub const FORESTS: [HabitatBiome; 6] = [
    HabitatBiome::DRY_PINE_FOREST,
    HabitatBiome::FRESH_PINE_FOREST,
    HabitatBiome::MOIST_PINE_FOREST,
    HabitatBiome::MIXED_PINE_FOREST,
    HabitatBiome::MIXED_FOREST,
    HabitatBiome::MONTANE_SPRUCE_FOREST,
];
/// The pine forests of the ant (light mature stands).
pub const LIGHT_FORESTS: [HabitatBiome; 4] = [
    HabitatBiome::DRY_PINE_FOREST,
    HabitatBiome::FRESH_PINE_FOREST,
    HabitatBiome::MOIST_PINE_FOREST,
    HabitatBiome::MIXED_PINE_FOREST,
];

/// What the plan reads of the world at a column.
pub trait Site {
    /// The habitat code of the column, or [`ecotone::UNKNOWN`].
    fn code(&self, x: i32, z: i32) -> i32;
    /// How deep the column lies in a canopy gap or regeneration nest (blocks; 0 or less outside).
    fn gap_depth(&self, x: i32, z: i32) -> f64;
    /// Whether the stand of the column is light (mature or old growth).
    fn light_stand(&self, x: i32, z: i32) -> bool;
}

java_enum!(
    /// The sizes of the mounds.
    Size { SMALL, MEDIUM, LARGE }
);

impl Size {
    pub fn width(self) -> i32 {
        [2, 3, 3][self.ordinal()]
    }
    fn center(self) -> i32 {
        [8, 12, 16][self.ordinal()]
    }
    fn edge(self) -> i32 {
        [7, 7, 10][self.ordinal()]
    }
    fn corner(self) -> i32 {
        [6, 4, 5][self.ordinal()]
    }
    fn share(self) -> f64 {
        [0.45, 0.35, 0.2][self.ordinal()]
    }
}

java_enum!(
    /// Why the feature or the plan did not keep a candidate.
    Reason { SPACING, HABITAT, NOT_EDGE_OR_GAP }
);

/// A planned mound: the corner of its footprint, its size, the layers of every column (`layers[dx * width + dz]`), its
/// priority and whether it may take a light stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Anthill {
    pub x: i32,
    pub z: i32,
    pub size: Size,
    pub layers: Vec<i32>,
    pub priority: f64,
    pub light: bool,
}

impl Anthill {
    pub fn width(&self) -> i32 {
        self.size.width()
    }
    pub fn center_x(&self) -> f64 {
        self.x as f64 + self.size.width() as f64 / 2.0
    }
    pub fn center_z(&self) -> f64 {
        self.z as f64 + self.size.width() as f64 / 2.0
    }
    pub fn layers_at(&self, dx: i32, dz: i32) -> i32 {
        self.layers[(dx * self.size.width() + dz) as usize]
    }
    pub fn at(&self, x: i32, z: i32) -> Anthill {
        Anthill { x, z, ..self.clone() }
    }
    pub fn chunk_x(&self) -> i32 {
        self.x >> 4
    }
    pub fn chunk_z(&self) -> i32 {
        self.z >> 4
    }
    pub fn height(&self) -> i32 {
        self.layers.iter().copied().fold(0, i32::max)
    }
}

fn noise(world_seed: i64) -> Noise {
    Noise::new(world_seed).derive(SALT)
}

fn unit(n: &Noise, i: i32, j: i32, salt: i64) -> f64 {
    n.unit(i as i64, j as i64, salt)
}

/// The candidate of cell (i, j) at its try 0, before the spacing and the sites, or `None`.
pub fn candidate(world_seed: i64, i: i32, j: i32) -> Option<Anthill> {
    let n = noise(world_seed);
    if unit(&n, i, j, CHANCE_SALT) >= cell_chance() {
        return None;
    }
    let s = unit(&n, i, j, SIZE_SALT);
    let mut size = Size::LARGE;
    let mut acc = 0.0;
    for &v in Size::ALL {
        acc += v.share();
        if s < acc {
            size = v;
            break;
        }
    }
    let w = size.width();
    let chunk_x = 2 * i + if unit(&n, i, j, X_SALT) < 0.5 { 0 } else { 1 };
    let chunk_z = 2 * j + if unit(&n, i, j, Z_SALT) < 0.5 { 0 } else { 1 };
    let x = try_coordinate(&n, i, j, TRY_X_SALT, chunk_x, w);
    let z = try_coordinate(&n, i, j, TRY_Z_SALT, chunk_z, w);
    let mut layers = vec![0; (w * w) as usize];
    let shape = n.hash_salt(i as i64, j as i64, SHAPE_SALT);
    for dx in 0..w {
        for dz in 0..w {
            let base = if w == 2 {
                let k = (shape & 3) as i32;
                let c = dx * 2 + dz;
                if c == k {
                    size.center()
                } else if c == 3 - k {
                    size.corner()
                } else {
                    size.edge()
                }
            } else {
                let cx = dx == 1;
                let cz = dz == 1;
                if cx && cz {
                    size.center()
                } else if cx || cz {
                    size.edge()
                } else {
                    size.corner()
                }
            };
            let jitter = (((shape as u64) >> (8 + 2 * (dx * w + dz))) & 3) as i32 - 1;
            layers[(dx * w + dz) as usize] = jmath::clamp_i(base + if jitter > 1 { 0 } else { jitter }, 1, 16);
        }
    }
    Some(Anthill {
        x,
        z,
        size,
        layers,
        priority: unit(&n, i, j, PRIORITY_SALT),
        light: unit(&n, i, j, LIGHT_SALT) < LIGHT_STAND_CHANCE,
    })
}

fn try_coordinate(n: &Noise, i: i32, j: i32, salt: i64, chunk: i32, w: i32) -> i32 {
    (chunk << 4) + WINDOW_MIN + (unit(n, i, j, salt) * (16 - w - WINDOW_MIN + 1) as f64) as i32
}

/// The candidate a of cell (i, j) at its try t (0 … [`WRITE_TRIES`] − 1).
pub fn tried(world_seed: i64, i: i32, j: i32, a: &Anthill, t: i32) -> Anthill {
    if t == 0 {
        return a.clone();
    }
    let n = noise(world_seed);
    let w = a.width();
    a.at(
        try_coordinate(&n, i, j, TRY_X_SALT + t as i64, a.chunk_x(), w),
        try_coordinate(&n, i, j, TRY_Z_SALT + t as i64, a.chunk_z(), w),
    )
}

/// The candidate of cell (i, j) that the spacing keeps, or `None`.
pub fn spaced(world_seed: i64, i: i32, j: i32) -> Option<Anthill> {
    let a = candidate(world_seed, i, j)?;
    for di in -1..=1 {
        for dj in -1..=1 {
            if di == 0 && dj == 0 {
                continue;
            }
            if let Some(b) = candidate(world_seed, i + di, j + dj) {
                if b.priority > a.priority && (a.chunk_x() - b.chunk_x()).abs().max((a.chunk_z() - b.chunk_z()).abs()) <= 1 {
                    return None;
                }
            }
        }
    }
    Some(a)
}

/// The edge reach at the local scale k, blocks.
pub fn edge_reach(k: f64) -> i32 {
    EDGE_REACH_MIN.max(jmath::round(EDGE_REACH as f64 * k) as i32)
}

/// Whether code is a forest of the ant.
pub fn ant_forest(code: i32) -> bool {
    code != ecotone::UNKNOWN && FORESTS.contains(&Habitat::biome(code))
}

/// Whether code is a pine forest of the ant.
pub fn light_forest(code: i32) -> bool {
    code != ecotone::UNKNOWN && LIGHT_FORESTS.contains(&Habitat::biome(code))
}

/// `None` when the mound is sited at its position, else why not.
pub fn siting(a: &Anthill, site: &dyn Site, k: f64) -> Option<Reason> {
    let w = a.width();
    for dx in 0..w {
        for dz in 0..w {
            if !ant_forest(site.code(a.x + dx, a.z + dz)) {
                return Some(Reason::HABITAT);
            }
        }
    }
    let cx = a.center_x().floor() as i32;
    let cz = a.center_z().floor() as i32;
    if site.gap_depth(cx, cz) >= GAP_MIN_DEPTH {
        return None;
    }
    if a.light && light_forest(site.code(cx, cz)) && site.light_stand(cx, cz) {
        return None;
    }
    if edge(site, a.center_x(), a.center_z(), edge_reach(k)) { None } else { Some(Reason::NOT_EDGE_OR_GAP) }
}

/// Whether the point lies on a forest edge: open land within the reach but not within [`EDGE_MIN`] blocks.
///
/// Java takes `Math.cos/sin` (HotSpot intrinsics) of the ring angles; here fdlibm, the same on this angle set as far as
/// the golden test shows (the values only pick a column through `floor`).
pub fn edge(site: &dyn Site, cx: f64, cz: f64, reach: i32) -> bool {
    let mut open = false;
    let mut r = EDGE_MIN;
    while r <= reach {
        let radius = r as f64;
        for p in 0..RING {
            let angle = (p as f64 + (r & 1) as f64 * 0.5) * 2.0 * std::f64::consts::PI / RING as f64;
            let code = site.code(
                (cx + crate::fdlibm::cos(angle) * radius).floor() as i32,
                (cz + crate::fdlibm::sin(angle) * radius).floor() as i32,
            );
            if ecotone::open_land(code) {
                if r == EDGE_MIN {
                    return false;
                }
                open = true;
            }
        }
        if open {
            return true;
        }
        r += 3;
    }
    false
}

/// The positions the feature may write the spaced candidate a of cell (i, j) at (the first is the mound of the plan),
/// or none when the plan has no mound there.
pub fn sited_tries(world_seed: i64, i: i32, j: i32, a: &Anthill, site: &dyn Site, k: f64) -> Vec<Anthill> {
    let mut out = Vec::new();
    for t in 0..WRITE_TRIES {
        if t == TRIES && out.is_empty() {
            break;
        }
        let p = tried(world_seed, i, j, a, t);
        if siting(&p, site, k).is_none() {
            out.push(p);
        }
    }
    out
}

/// Why no try of the spaced candidate a of cell (i, j) is sited, or `None` when one is.
pub fn why_not(world_seed: i64, i: i32, j: i32, a: &Anthill, site: &dyn Site, k: f64) -> Option<Reason> {
    let mut why = Reason::HABITAT;
    for t in 0..TRIES {
        match siting(&tried(world_seed, i, j, a, t), site, k) {
            None => return None,
            Some(Reason::NOT_EDGE_OR_GAP) => why = Reason::NOT_EDGE_OR_GAP,
            Some(_) => {}
        }
    }
    Some(why)
}

/// The mound of the plan of cell (i, j): the first sited try of its spaced candidate, or `None`.
pub fn sited(world_seed: i64, i: i32, j: i32, site: &dyn Site, k: f64) -> Option<Anthill> {
    let a = spaced(world_seed, i, j)?;
    (0..TRIES).map(|t| tried(world_seed, i, j, &a, t)).find(|p| siting(p, site, k).is_none())
}

/// The cell of a chunk on one axis.
pub fn cell_of_chunk(chunk: i32) -> i32 {
    chunk.div_euclid(CELL / 16)
}

/// The mounds of the plan whose home chunk is chunk (chunk_x, chunk_z).
pub fn in_chunk(world_seed: i64, chunk_x: i32, chunk_z: i32, site: &dyn Site, k: f64) -> Vec<Anthill> {
    sited(world_seed, cell_of_chunk(chunk_x), cell_of_chunk(chunk_z), site, k)
        .filter(|a| a.chunk_x() == chunk_x && a.chunk_z() == chunk_z)
        .into_iter()
        .collect()
}

/// The spaced candidates whose home chunk is chunk (chunk_x, chunk_z), before the sites.
pub fn candidates_in_chunk(world_seed: i64, chunk_x: i32, chunk_z: i32) -> Vec<Anthill> {
    spaced(world_seed, cell_of_chunk(chunk_x), cell_of_chunk(chunk_z))
        .filter(|a| a.chunk_x() == chunk_x && a.chunk_z() == chunk_z)
        .into_iter()
        .collect()
}

/// Whether the mound of the plan has its center at (cx, cz).
pub fn sited_at(world_seed: i64, site: &dyn Site, k: f64, cx: f64, cz: f64) -> bool {
    sited(world_seed, (cx / CELL as f64).floor() as i32, (cz / CELL as f64).floor() as i32, site, k)
        .is_some_and(|a| a.center_x() == cx && a.center_z() == cz)
}

/// The `limit` nearest mounds of the plan to (ox, oz) within `radius` blocks, nearest first; `None` when `cancelled`
/// turns true.
pub fn nearest(
    world_seed: i64,
    site: &dyn Site,
    k: f64,
    ox: f64,
    oz: f64,
    radius: f64,
    limit: usize,
    cancelled: &dyn Fn() -> bool,
) -> Option<Vec<Anthill>> {
    let ci = (ox / CELL as f64).floor() as i32;
    let cj = (oz / CELL as f64).floor() as i32;
    let rings = (radius / CELL as f64).ceil() as i32 + 1;
    let mut best: Vec<Anthill> = Vec::new();
    let mut distances: Vec<f64> = Vec::new();
    for ring in 0..=rings {
        let bound = if best.len() == limit { *distances.last().unwrap() } else { f64::MAX };
        if bound < ((ring - 1) * CELL) as f64 {
            break;
        }
        if cancelled() {
            return None;
        }
        for di in -ring..=ring {
            for dj in -ring..=ring {
                if di.abs().max(dj.abs()) != ring {
                    continue;
                }
                let worst = if best.len() == limit { *distances.last().unwrap() } else { f64::MAX };
                if cell_distance(ci + di, cj + dj, ox, oz) > jmath::min(worst, radius) {
                    continue;
                }
                let Some(a) = sited(world_seed, ci + di, cj + dj, site, k) else { continue };
                let d = jmath::hypot(a.center_x() - ox, a.center_z() - oz);
                if d > radius || d >= worst {
                    continue;
                }
                let at = distances.iter().take_while(|&&e| e <= d).count();
                best.insert(at, a);
                distances.insert(at, d);
                if best.len() > limit {
                    best.pop();
                    distances.pop();
                }
            }
        }
    }
    Some(best)
}

fn cell_distance(i: i32, j: i32, ox: f64, oz: f64) -> f64 {
    let c = CELL as f64;
    let dx = jmath::max(0.0, jmath::max(i as f64 * c - ox, ox - (i + 1) as f64 * c));
    let dz = jmath::max(0.0, jmath::max(j as f64 * c - oz, oz - (j + 1) as f64 * c));
    jmath::hypot(dx, dz)
}
