//! Cached grids of the model: `CoarseTerrainField`, `RegionalField`, `ChannelReliefField` and `PeakField`.
//!
//! Each grid is a pure function of the model, so the cache path (tile, single cell) never changes a value.

use super::cache::DirectCache;
use super::model::LandscapeModel;
use super::quantile::noise_quantile;
use super::sample::Region;
use crate::jmath;
use crate::noise::{self, Noise, smoothstep};
use std::sync::atomic::{AtomicI64, Ordering};

/// `CoarseTerrainField.CoarseSample`: smoothed height, slope (degrees) and aspect (degrees, NaN on flat ground).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CoarseSample {
    pub s_bar: f64,
    pub slope: f64,
    pub aspect: f64,
}

/// Remembers the tiles touched once, so a single sample computes one cell instead of a whole tile (`firstTouch`).
struct Seen(Box<[AtomicI64]>);

impl Seen {
    fn new(slots: usize) -> Self {
        Seen((0..slots).map(|_| AtomicI64::new(0)).collect())
    }

    fn first_touch(&self, salt: i64, tx: i64, tz: i64) -> bool {
        let h = noise::mix(tx.wrapping_mul(salt).wrapping_add(tz)) | 1;
        let i = (h as i32 as usize) & (self.0.len() - 1);
        if self.0[i].load(Ordering::Relaxed) == h {
            return false;
        }
        self.0[i].store(h, Ordering::Relaxed);
        true
    }
}

const TILE: i64 = 8;
const N: usize = 9;
const R: usize = 11;

/// `CoarseTerrainField`: the terrain smoothed 3 × 3 on a grid with slope and aspect.
pub(crate) struct CoarseTerrainField {
    spacing: f64,
    inv: f64,
    tiles: DirectCache<Vec<f32>>,
    seen: Seen,
}

impl CoarseTerrainField {
    pub(crate) fn new(spacing: f64) -> Self {
        CoarseTerrainField { spacing, inv: 1.0 / spacing, tiles: DirectCache::new(4096), seen: Seen::new(4096) }
    }

    pub(crate) fn sample(&self, m: &LandscapeModel, x: f64, z: f64) -> CoarseSample {
        let gx = x * self.inv;
        let gz = z * self.inv;
        let cx = jmath::floor_long(gx);
        let cz = jmath::floor_long(gz);
        let fx = gx - cx as f64;
        let fz = gz - cz as f64;
        let tx = jmath::floor_div(cx, TILE);
        let tz = jmath::floor_div(cz, TILE);
        let t = match self.tiles.peek(tx, tz) {
            Some(t) => t,
            None => {
                if self.seen.first_touch(0x632BE59BD9B4E019u64 as i64, tx, tz) {
                    return interpolate(&self.cell(m, cx, cz), 0, 3, 6, 9, fx, fz);
                }
                self.tiles.get(tx, tz, || self.build(m, tx, tz))
            }
        };
        let i00 = (((cz - tz * TILE) as i32 as usize) * N + (cx - tx * TILE) as i32 as usize) * 3;
        interpolate(&t, i00, i00 + 3, i00 + 3 * N, i00 + 3 * N + 3, fx, fz)
    }

    fn build(&self, m: &LandscapeModel, tx: i64, tz: i64) -> Vec<f32> {
        let ix0 = tx * TILE - 1;
        let iz0 = tz * TILE - 1;
        let mut raw = vec![0.0; R * R];
        for j in 0..R {
            for i in 0..R {
                raw[j * R + i] = m.land_elevation((ix0 + i as i64) as f64 * self.spacing, (iz0 + j as i64) as f64 * self.spacing);
            }
        }
        let mut out = vec![0f32; 3 * N * N];
        for b in 0..N {
            for a in 0..N {
                self.node(&raw, (b + 1) * R + a + 1, R, &mut out, (b * N + a) * 3);
            }
        }
        out
    }

    fn cell(&self, m: &LandscapeModel, cx: i64, cz: i64) -> [f32; 12] {
        let mut raw = [0.0; 16];
        for j in 0..4i64 {
            for i in 0..4i64 {
                raw[(j * 4 + i) as usize] = m.land_elevation((cx - 1 + i) as f64 * self.spacing, (cz - 1 + j) as f64 * self.spacing);
            }
        }
        let mut out = [0f32; 12];
        self.node(&raw, 5, 4, &mut out, 0);
        self.node(&raw, 6, 4, &mut out, 3);
        self.node(&raw, 9, 4, &mut out, 6);
        self.node(&raw, 10, 4, &mut out, 9);
        out
    }

    fn node(&self, raw: &[f64], c: usize, row: usize, out: &mut [f32], k: usize) {
        let mut sum = 0.0;
        for dj in [c - row, c, c + row] {
            sum += raw[dj - 1] + raw[dj] + raw[dj + 1];
        }
        let inv2 = 0.5 * self.inv;
        out[k] = (sum / 9.0) as f32;
        out[k + 1] = ((raw[c + 1] - raw[c - 1]) * inv2) as f32;
        out[k + 2] = ((raw[c + row] - raw[c - row]) * inv2) as f32;
    }
}

fn interpolate(t: &[f32], i00: usize, i10: usize, i01: usize, i11: usize, fx: f64, fz: f64) -> CoarseSample {
    let w00 = (1.0 - fx) * (1.0 - fz);
    let w10 = fx * (1.0 - fz);
    let w01 = (1.0 - fx) * fz;
    let w11 = fx * fz;
    let s = w00 * t[i00] as f64 + w10 * t[i10] as f64 + w01 * t[i01] as f64 + w11 * t[i11] as f64;
    let dx = w00 * t[i00 + 1] as f64 + w10 * t[i10 + 1] as f64 + w01 * t[i01 + 1] as f64 + w11 * t[i11 + 1] as f64;
    let dz = w00 * t[i00 + 2] as f64 + w10 * t[i10 + 2] as f64 + w01 * t[i01 + 2] as f64 + w11 * t[i11 + 2] as f64;
    let mm = (dx * dx + dz * dz).sqrt();
    let slope = jmath::to_degrees(if mm <= 1.0 { atan01(mm) } else { std::f64::consts::PI / 2.0 - atan01(1.0 / mm) });
    let aspect = if mm > 0.0 { azimuth(-dx, dz) } else { f64::NAN };
    CoarseSample { s_bar: s, slope, aspect }
}

/// `CoarseTerrainField.azimuth`: degrees clockwise from north of the direction (east, north).
pub(crate) fn azimuth(east: f64, north: f64) -> f64 {
    let ae = east.abs();
    let an = north.abs();
    let mut a = if ae <= an { atan01(ae / an) } else { std::f64::consts::PI / 2.0 - atan01(an / ae) };
    if north < 0.0 {
        a = std::f64::consts::PI - a;
    }
    let deg = jmath::to_degrees(a);
    if east >= 0.0 {
        return deg;
    }
    let r = 360.0 - deg;
    if r >= 360.0 { 0.0 } else { r }
}

/// `CoarseTerrainField.atan01`: polynomial arctangent on [0, 1].
pub(crate) fn atan01(t: f64) -> f64 {
    let t2 = t * t;
    t * (0.9999993329
        + t2 * (-0.3332985605
            + t2 * (0.1994653599
                + t2 * (-0.1390853351 + t2 * (0.0964200441 + t2 * (-0.0559098861 + t2 * (0.0218612288 - 0.0040540580 * t2)))))))
}

const REG_SPACING: f64 = 16_000.0;
const PROVINCE_WAVELENGTH: f64 = 900_000.0;
const WEST_STEP: f64 = 60_000.0;
const WEST_POINTS: i32 = 8;
const SEA_REACH: f64 = 150_000.0;
pub(crate) const P0: f64 = 0.465;
pub(crate) const P1: f64 = 0.915;
const P_RADIUS: usize = 2;

fn west_weight_sum() -> f64 {
    let mut s = 0.0;
    for k in 1..=WEST_POINTS {
        s += 1.0 / k as f64;
    }
    s
}

/// `RegionalField`: oceanicity O and mountain influence P on a 16 km·zs grid.
pub(crate) struct RegionalField {
    provinces: Noise,
    zs: f64,
    spacing: f64,
    inv: f64,
    tiles: DirectCache<Vec<f32>>,
}

impl RegionalField {
    pub(crate) fn new(provinces: Noise, zs: f64) -> Self {
        let spacing = REG_SPACING * zs;
        RegionalField { provinces, zs, spacing, inv: 1.0 / spacing, tiles: DirectCache::new(1024) }
    }

    pub(crate) fn sample(&self, m: &LandscapeModel, x: f64, z: f64) -> Region {
        let gx = x * self.inv;
        let gz = z * self.inv;
        let cx = jmath::floor_long(gx);
        let cz = jmath::floor_long(gz);
        let fx = gx - cx as f64;
        let fz = gz - cz as f64;
        let tx = jmath::floor_div(cx, TILE);
        let tz = jmath::floor_div(cz, TILE);
        let t = self.tiles.get(tx, tz, || self.build(m, tx, tz));
        let i00 = (((cz - tz * TILE) as i32 as usize) * N + (cx - tx * TILE) as i32 as usize) * 2;
        let i10 = i00 + 2;
        let i01 = i00 + 2 * N;
        let i11 = i01 + 2;
        let w00 = (1.0 - fx) * (1.0 - fz);
        let w10 = fx * (1.0 - fz);
        let w01 = (1.0 - fx) * fz;
        let w11 = fx * fz;
        let o = w00 * t[i00] as f64 + w10 * t[i10] as f64 + w01 * t[i01] as f64 + w11 * t[i11] as f64;
        let p = w00 * t[i00 + 1] as f64 + w10 * t[i10 + 1] as f64 + w01 * t[i01 + 1] as f64 + w11 * t[i11 + 1] as f64;
        Region { oceanicity: jmath::clamp(o, 0.0, 1.0), mountain_influence: jmath::clamp(p, 0.0, 1.0) }
    }

    pub(crate) fn oceanicity(&self, m: &LandscapeModel, x: f64, z: f64) -> f64 {
        let n = smoothstep(0.0, 1.0, noise_quantile(self.provinces.at(x, z, PROVINCE_WAVELENGTH * self.zs)));
        let mut wz = 0.0;
        for k in 1..=WEST_POINTS {
            let sea = 1.0 - smoothstep(-0.02, 0.02, m.sea_field(x - k as f64 * WEST_STEP * self.zs, z));
            wz += sea / k as f64;
        }
        wz /= west_weight_sum();
        let s = 1.0 - smoothstep(0.0, SEA_REACH * self.zs, m.coast_distance(x, z));
        jmath::clamp(0.15 + 0.45 * n + 0.25 * wz + 0.15 * s, 0.0, 1.0)
    }

    pub(crate) fn mountain_influence(&self, m: &LandscapeModel, x: f64, z: f64) -> f64 {
        smoothstep(P0, P1, m.mountain_linear(x, z))
    }

    fn build(&self, m: &LandscapeModel, tx: i64, tz: i64) -> Vec<f32> {
        let ix0 = tx * TILE;
        let iz0 = tz * TILE;
        let r = P_RADIUS;
        let w = N + 2 * r;
        let mut p = vec![0.0; w * w];
        for j in 0..w {
            for i in 0..w {
                p[j * w + i] = self.mountain_influence(
                    m,
                    (ix0 + i as i64 - r as i64) as f64 * self.spacing,
                    (iz0 + j as i64 - r as i64) as f64 * self.spacing,
                );
            }
        }
        let norm = 1.0 / ((2 * r + 1) * (2 * r + 1)) as f64;
        let mut out = vec![0f32; 2 * N * N];
        for b in 0..N {
            for a in 0..N {
                let mut sum = 0.0;
                for j in b..=b + 2 * r {
                    for i in a..=a + 2 * r {
                        sum += p[j * w + i];
                    }
                }
                let k = (b * N + a) * 2;
                out[k] = self.oceanicity(m, (ix0 + a as i64) as f64 * self.spacing, (iz0 + b as i64) as f64 * self.spacing) as f32;
                out[k + 1] = jmath::clamp(sum * norm, 0.0, 1.0) as f32;
            }
        }
        out
    }
}

/// `ChannelReliefField`: steepness of the ground above the soft channel level on a 64 m·k grid.
pub(crate) struct ChannelReliefField {
    spacing: f64,
    inv: f64,
    tiles: DirectCache<Vec<f32>>,
    seen: Seen,
}

impl ChannelReliefField {
    pub(crate) fn new(spacing: f64) -> Self {
        ChannelReliefField { spacing, inv: 1.0 / spacing, tiles: DirectCache::new(4096), seen: Seen::new(4096) }
    }

    pub(crate) fn gradient(&self, m: &LandscapeModel, x: f64, z: f64) -> f64 {
        let gx = x * self.inv;
        let gz = z * self.inv;
        let cx = jmath::floor_long(gx);
        let cz = jmath::floor_long(gz);
        let fx = gx - cx as f64;
        let fz = gz - cz as f64;
        let tx = jmath::floor_div(cx, TILE);
        let tz = jmath::floor_div(cz, TILE);
        let t = match self.tiles.peek(tx, tz) {
            Some(t) => t,
            None => {
                if self.seen.first_touch(0x2545F4914F6CDD1D, tx, tz) {
                    return interpolate1(&self.cell(m, cx, cz), 0, 1, 2, 3, fx, fz);
                }
                self.tiles.get(tx, tz, || self.build(m, tx, tz))
            }
        };
        let i00 = ((cz - tz * TILE) as i32 as usize) * N + (cx - tx * TILE) as i32 as usize;
        interpolate1(&t, i00, i00 + 1, i00 + N, i00 + N + 1, fx, fz)
    }

    fn raw(&self, m: &LandscapeModel, i: i64, j: i64) -> f64 {
        let x = i as f64 * self.spacing;
        let z = j as f64 * self.spacing;
        let s = m.sample(x, z);
        let w = &s.waters;
        let level = w.soft_channel_level;
        if w.stream_order <= 0 || level.is_nan() {
            return f64::NAN;
        }
        let top = if s.has_water() { s.water_level as f64 } else { s.surface - w.floor_fine };
        top - level
    }

    fn build(&self, m: &LandscapeModel, tx: i64, tz: i64) -> Vec<f32> {
        let ix0 = tx * TILE - 1;
        let iz0 = tz * TILE - 1;
        let mut raw = vec![0.0; R * R];
        for j in 0..R {
            for i in 0..R {
                let corner = (i == 0 || i == R - 1) && (j == 0 || j == R - 1);
                raw[j * R + i] = if corner { f64::NAN } else { self.raw(m, ix0 + i as i64, iz0 + j as i64) };
            }
        }
        let mut out = vec![0f32; N * N];
        for b in 0..N {
            for a in 0..N {
                out[b * N + a] = self.node(&raw, (b + 1) * R + a + 1, R);
            }
        }
        out
    }

    fn cell(&self, m: &LandscapeModel, cx: i64, cz: i64) -> [f32; 4] {
        let mut raw = [0.0; 16];
        for j in 0..4i64 {
            for i in 0..4i64 {
                let corner = (i == 0 || i == 3) && (j == 0 || j == 3);
                raw[(j * 4 + i) as usize] = if corner { f64::NAN } else { self.raw(m, cx - 1 + i, cz - 1 + j) };
            }
        }
        [self.node(&raw, 5, 4), self.node(&raw, 6, 4), self.node(&raw, 9, 4), self.node(&raw, 10, 4)]
    }

    fn node(&self, raw: &[f64], c: usize, row: usize) -> f32 {
        let v = raw[c];
        if v.is_nan() {
            return 0.0;
        }
        let gx = steeper(v, raw[c - 1], raw[c + 1]);
        let gz = steeper(v, raw[c - row], raw[c + row]);
        ((gx * gx + gz * gz).sqrt() * self.inv) as f32
    }
}

fn interpolate1(t: &[f32], i00: usize, i10: usize, i01: usize, i11: usize, fx: f64, fz: f64) -> f64 {
    (1.0 - fx) * (1.0 - fz) * t[i00] as f64 + fx * (1.0 - fz) * t[i10] as f64 + (1.0 - fx) * fz * t[i01] as f64
        + fx * fz * t[i11] as f64
}

fn steeper(v: f64, a: f64, b: f64) -> f64 {
    let da = if a.is_nan() { 0.0 } else { (v - a).abs() };
    let db = if b.is_nan() { 0.0 } else { (b - v).abs() };
    jmath::max(da, db)
}

const T1: i64 = 32;
const T2: i64 = 8;

/// `PeakField`: the highest terrain within a radius, on a coarse grid.
pub(crate) struct PeakField {
    step: f64,
    cell_size: f64,
    r1: i32,
    r1sq: f64,
    nodes_per_cell: i32,
    level1: DirectCache<Vec<f32>>,
    level2: DirectCache<Vec<f32>>,
}

impl PeakField {
    pub(crate) fn new(radius: f64, step: f64, nodes_per_cell: i32) -> Self {
        let cell_size = step * nodes_per_cell as f64;
        let node_radius = radius - cell_size * 2f64.sqrt();
        PeakField {
            step,
            cell_size,
            r1: jmath::floor_int(node_radius / step),
            r1sq: (node_radius / step) * (node_radius / step),
            nodes_per_cell,
            level1: DirectCache::new(1024),
            level2: DirectCache::new(1024),
        }
    }

    pub(crate) fn sample(&self, m: &LandscapeModel, x: f64, z: f64) -> f64 {
        let gx = x / self.cell_size;
        let gz = z / self.cell_size;
        let cx = jmath::floor_long(gx);
        let cz = jmath::floor_long(gz);
        let fx = gx - cx as f64;
        let fz = gz - cz as f64;
        let v00 = self.node(m, cx, cz);
        let v10 = self.node(m, cx + 1, cz);
        let v01 = self.node(m, cx, cz + 1);
        let v11 = self.node(m, cx + 1, cz + 1);
        (1.0 - fz) * ((1.0 - fx) * v00 + fx * v10) + fz * ((1.0 - fx) * v01 + fx * v11)
    }

    fn node(&self, m: &LandscapeModel, ix: i64, iz: i64) -> f64 {
        let tx = jmath::floor_div(ix, T2);
        let tz = jmath::floor_div(iz, T2);
        let t = self.level2.get(tx, tz, || self.build_level2(m, tx, tz));
        t[((iz - tz * T2) * T2 + (ix - tx * T2)) as usize] as f64
    }

    fn build_level1(&self, m: &LandscapeModel, tx: i64, tz: i64) -> Vec<f32> {
        let mut out = vec![0f32; (T1 * T1) as usize];
        for j in 0..T1 {
            for i in 0..T1 {
                out[(j * T1 + i) as usize] = m.land_elevation((tx * T1 + i) as f64 * self.step, (tz * T1 + j) as f64 * self.step) as f32;
            }
        }
        out
    }

    fn build_level2(&self, m: &LandscapeModel, tx: i64, tz: i64) -> Vec<f32> {
        let npc = self.nodes_per_cell as i64;
        let r1 = self.r1 as i64;
        let i0 = tx * T2 * npc - r1;
        let j0 = tz * T2 * npc - r1;
        let side = ((T2 - 1) * npc + 2 * r1 + 1) as usize;
        let mut window = vec![0f32; side * side];
        for j in 0..side {
            for i in 0..side {
                window[j * side + i] = self.level1_at(m, i0 + i as i64, j0 + j as i64);
            }
        }
        let mut half_widths = vec![0i64; (2 * r1 + 1) as usize];
        for dj in -r1..=r1 {
            half_widths[(dj + r1) as usize] = jmath::floor_int(jmath::max(0.0, self.r1sq - dj as f64 * dj as f64).sqrt()) as i64;
        }
        let mut out = vec![0f32; (T2 * T2) as usize];
        for b in 0..T2 {
            for a in 0..T2 {
                let ci = r1 + a * npc;
                let cj = r1 + b * npc;
                let mut max = f32::NEG_INFINITY;
                for dj in -r1..=r1 {
                    let hw = half_widths[(dj + r1) as usize];
                    let row = (cj + dj) * side as i64;
                    for di in -hw..=hw {
                        let v = window[(row + ci + di) as usize];
                        if v > max {
                            max = v;
                        }
                    }
                }
                out[(b * T2 + a) as usize] = max;
            }
        }
        out
    }

    fn level1_at(&self, m: &LandscapeModel, i: i64, j: i64) -> f32 {
        let tx = jmath::floor_div(i, T1);
        let tz = jmath::floor_div(j, T1);
        let t = self.level1.get(tx, tz, || self.build_level1(m, tx, tz));
        t[((j - tz * T1) * T1 + (i - tx * T1)) as usize]
    }
}
