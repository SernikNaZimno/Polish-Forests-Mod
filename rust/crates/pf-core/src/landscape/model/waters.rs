//! L3 waters of `LandscapeModel` outside the river network: glacial tunnel valleys with chains of lakes (traced contours,
//! gap grids), kettle ponds and bogs, and the lake basin profile (`applyLake`).

use super::{KETTLE_BANK, LandscapeModel};
use crate::jmath;
use crate::landscape::rivers::{self, RiverHit};
use crate::landscape::sample::StandingWaterKind;
use crate::landscape::types::LandscapeType;
use crate::noise::{self, lerp, smoothstep};
use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};

const TUNNEL_ROUND: f64 = 30.0;
const TUNNEL_FILL_SLACK: f64 = 0.5;
const TUNNEL_NARROW: f64 = 40.0;
const TUNNEL_GRID_MAX: f64 = 100_000.0;
const TUNNEL_GAP_STEP: f64 = 20.0;
const TUNNEL_GAP_LOW: f64 = 10.0;
const TUNNEL_GAP_MIX: f64 = 0.5;
const TUNNEL_LAKE_CACHE: usize = 4096;
const TUNNEL_GAP_CACHE: usize = 256;
const CHAMFER: [[i32; 2]; 8] = [[0, -1], [-1, -2], [-1, -1], [-1, 0], [-1, 1], [-1, 2], [-2, -1], [-2, 1]];
const TUNNEL_TIP: f64 = 60.0;
const TUNNEL_APEX: f64 = 4.0;
const TUNNEL_KEEP: f64 = 40.0;
const TUNNEL_SPLIT: f64 = 40.0;
const TUNNEL_BANK_MAX: f64 = 3.0;
const TUNNEL_BANK_PER_CUT: f64 = 1.2;
pub(crate) const TUNNEL_COS: f64 = 0.6;
const TUNNEL_TRACE_SLOPE: f64 = 2.5;
pub(crate) const TUNNEL_END_GAP: f64 = 30.0;
pub(crate) const TUNNEL_END_MAX: f64 = 570.0;
const KETTLE_CHANNEL_GAP: f64 = 2.0;
const KETTLE_SLOPE: f64 = 0.25;
const KETTLE_MAX_CHANCE: f64 = 0.45;
const KETTLE_NONE: u8 = 0;
const KETTLE_MINEROTROPHIC: u8 = 1;
const KETTLE_OMBROTROPHIC: u8 = 2;

/// `LandscapeModel.LakeHit`: a lake basin at a column.
#[derive(Clone, Copy, Debug)]
pub(super) struct LakeHit {
    pub level: i32,
    pub depth_below_level: f64,
    pub shore_distance: f64,
    pub peat: bool,
    pub slope: f64,
    pub bank: f64,
    pub kind: StandingWaterKind,
    pub id: i64,
    pub radius: f64,
    pub ombrotrophic: bool,
}

/// `LandscapeModel.TunnelShape`.
struct TunnelShape {
    shore: f64,
    half: f64,
    lens: f64,
    gate: f64,
    k: i64,
    anchor: i64,
    key: i64,
    lake: Arc<TunnelLake>,
}

/// `LandscapeModel.TunnelLake`: water level and basin reach of the lake of a traced contour, with its node arrays.
pub(crate) struct TunnelLake {
    level: i32,
    bank: f64,
    lo: i32,
    half: Vec<f32>,
    gate: Vec<f32>,
    narrow: Vec<f32>,
    tip: Vec<f32>,
}

impl TunnelLake {
    fn at(&self, a: &[f32], u: f64) -> f64 {
        spline(a, u - self.lo as f64)
    }
}

/// `LandscapeModel.spline`: a node array at t as a uniform quadratic B-spline.
pub(crate) fn spline(a: &[f32], t: f64) -> f64 {
    let n = a.len();
    if n == 1 {
        return a[0] as f64;
    }
    let c = jmath::clamp(t, 0.0, n as f64 - 1.0);
    let i = jmath::floor_int(c + 0.5);
    let f = c - i as f64;
    let w0 = 0.5 * (0.5 - f) * (0.5 - f);
    let w2 = 0.5 * (0.5 + f) * (0.5 + f);
    let iu = i as usize;
    w0 * a[(i - 1).max(0) as usize] as f64 + (1.0 - w0 - w2) * a[iu] as f64 + w2 * a[(n - 1).min(iu + 1)] as f64
}

/// `LandscapeModel.smoothMax`.
pub(crate) fn smooth_max(a: f64, b: f64, r: f64) -> f64 {
    let m = jmath::max(a, b);
    let d = (a - b).abs();
    if d < r { m + (r - d) * (r - d) / (4.0 * r) } else { m }
}

/// `LandscapeModel.smoothMin`.
pub(crate) fn smooth_min(a: f64, b: f64, r: f64) -> f64 {
    let m = jmath::min(a, b);
    let d = (a - b).abs();
    if d < r { m - (r - d) * (r - d) / (4.0 * r) } else { m }
}

/// `LandscapeModel.ellipticEnd`: 0 for t ≤ 0, 1 for t ≥ 1, a quarter ellipse in between.
pub(crate) fn elliptic_end(t: f64) -> f64 {
    let c = jmath::clamp(t, 0.0, 1.0);
    (c * (2.0 - c)).sqrt()
}

/// `LandscapeModel.TunnelGaps`: limits of the shore distance of a tunnel valley lake around the axis of its contour.
pub(crate) struct TunnelGaps {
    lo: i32,
    nq: usize,
    no: usize,
    step: f64,
    bound: Vec<f32>,
    fill: Vec<f32>,
    end: Vec<f32>,
}

impl TunnelGaps {
    fn end(&self, u: f64) -> f64 {
        spline(&self.end, u - self.lo as f64)
    }

    fn bound(&self, u: f64, o: f64) -> f64 {
        self.grid(&self.bound, u, o, -1.0)
    }

    fn fill(&self, u: f64, o: f64) -> f64 {
        self.grid(&self.fill, u, o, 0.0)
    }

    fn grid(&self, a: &[f32], u: f64, o: f64, slope: f64) -> f64 {
        let no = self.no as f64;
        let w = 2 * self.no + 1;
        let t = jmath::clamp(u - self.lo as f64, 0.0, self.nq as f64 - 1.0);
        let mut jo = o / self.step + no;
        let mut extra = 0.0;
        if jo < 0.0 {
            extra = -jo * self.step;
            jo = 0.0;
        } else if jo > 2.0 * no {
            extra = (jo - 2.0 * no) * self.step;
            jo = 2.0 * no;
        }
        let i = jmath::floor_int(t + 0.5);
        let f = t - i as f64;
        let fi0 = 0.5 * (0.5 - f) * (0.5 - f);
        let fi2 = 0.5 * (0.5 + f) * (0.5 + f);
        let j = jmath::floor_int(jo + 0.5);
        let g = jo - j as f64;
        let gj0 = 0.5 * (0.5 - g) * (0.5 - g);
        let gj2 = 0.5 * (0.5 + g) * (0.5 + g);
        let j0 = (j - 1).max(0) as usize;
        let j2 = (w as i32 - 1).min(j + 1) as usize;
        let j = j as usize;
        let mut sum = 0.0;
        for d in -1..=1i32 {
            let r = jmath::clamp_i(i + d, 0, self.nq as i32 - 1) as usize * w;
            let row = gj0 * a[r + j0] as f64 + (1.0 - gj0 - gj2) * a[r + j] as f64 + gj2 * a[r + j2] as f64;
            sum += (if d < 0 {
                fi0
            } else if d > 0 {
                fi2
            } else {
                1.0 - fi0 - fi2
            }) * row;
        }
        sum + slope * extra
    }
}

/// `LandscapeModel.TunnelContour`: a contour of the tunnel field traced through a section.
pub(crate) struct TunnelContour {
    z0: f64,
    dz: f64,
    xs: Vec<f64>,
    slopes: Vec<f64>,
    lo: i32,
    hi: i32,
    anchor: i64,
    key: i64,
    lake: bool,
    level_key: i64,
    runs: Vec<f64>,
    lake_data: OnceLock<Arc<TunnelLake>>,
}

impl TunnelContour {
    #[allow(clippy::too_many_arguments)]
    fn new(z0: f64, dz: f64, xs: Vec<f64>, slopes: Vec<f64>, lo: i32, hi: i32, anchor: i64, key: i64, lake: bool, level_key: i64) -> Self {
        let mut runs = vec![0.0; xs.len()];
        let mut last = lo as f64;
        for q in lo..=hi {
            let qu = q as usize;
            if q == lo || 1.0 / (1.0 + slopes[qu] * slopes[qu]).sqrt() < TUNNEL_COS {
                last = q as f64;
            }
            runs[qu] = (q as f64 - last) * dz;
        }
        last = hi as f64;
        let mut q = hi;
        while q >= lo {
            let qu = q as usize;
            if q == hi || 1.0 / (1.0 + slopes[qu] * slopes[qu]).sqrt() < TUNNEL_COS {
                last = q as f64;
            }
            runs[qu] = jmath::min(runs[qu], (last - q as f64) * dz);
            q -= 1;
        }
        TunnelContour { z0, dz, xs, slopes, lo, hi, anchor, key, lake, level_key, runs, lake_data: OnceLock::new() }
    }

    fn distance(&self, x: f64, z: f64) -> f64 {
        let u = (z - self.z0) / self.dz;
        let (lo, hi) = (self.lo as f64, self.hi as f64);
        if u <= lo {
            return jmath::hypot(x - self.xs[self.lo as usize], (lo - u) * self.dz);
        }
        if u >= hi {
            return jmath::hypot(x - self.xs[self.hi as usize], (u - hi) * self.dz);
        }
        let i = jmath::floor_int(u) as usize;
        let f = u - i as f64;
        (x - (self.xs[i] + f * (self.xs[i + 1] - self.xs[i]))).abs()
    }

    /// Interpolates a node array at u in [lo, hi] (`x`, `run`, `slope`).
    fn interp(&self, a: &[f64], u: f64) -> f64 {
        let i = jmath::floor_int(u).min(self.hi - 1);
        if i < self.lo {
            return a[self.lo as usize];
        }
        let f = u - i as f64;
        let i = i as usize;
        a[i] + f * (a[i + 1] - a[i])
    }

    fn x(&self, u: f64) -> f64 {
        self.interp(&self.xs, u)
    }

    fn run(&self, u: f64) -> f64 {
        self.interp(&self.runs, u)
    }

    fn slope(&self, u: f64) -> f64 {
        self.interp(&self.slopes, u)
    }

    fn cosine(&self, z: f64) -> f64 {
        let s = self.slope(jmath::clamp((z - self.z0) / self.dz, self.lo as f64, self.hi as f64));
        1.0 / (1.0 + s * s).sqrt()
    }
}

/// `LandscapeModel.TunnelBlock`: the traced contours of one section and one block of x.
pub(crate) struct TunnelBlock {
    contours: Vec<TunnelContour>,
}

/// `LandscapeModel.applyLake`: carves the lake basin into the surface.
pub(super) fn apply_lake(surface: f64, lake: &LakeHit) -> f64 {
    let s = lake.shore_distance;
    if s < 0.0 {
        let inner = smoothstep(0.0, 60.0, -s);
        let bottom = lake.level as f64 - 0.5 - lake.depth_below_level * inner;
        return jmath::min(surface, bottom);
    }
    let base = if lake.peat { lake.level as f64 - 0.5 } else { lake.level as f64 + 1.0 };
    let flank = base + lake.slope * jmath::max(0.0, s - 5.0);
    let mut result = lerp(smoothstep(0.4 * lake.bank, lake.bank, s), jmath::min(surface, flank), surface);
    let raise = if lake.peat { 0.0 } else { 1.0 - smoothstep(15.0, 40.0, s) };
    if result < lake.level as f64 + 1.0 && raise > 0.0 {
        result = jmath::max(result, lerp(raise, result, lake.level as f64 + 1.0));
    }
    result
}

/// The sink lake of a query result as a basin for `apply_lake`.
pub(super) fn sink_lake_hit(r: &RiverHit) -> LakeHit {
    LakeHit {
        level: r.lake_level,
        depth_below_level: r.lake_depth,
        shore_distance: r.lake_shore,
        peat: false,
        slope: 0.25,
        bank: KETTLE_BANK,
        kind: StandingWaterKind::SINK_LAKE,
        id: r.lake_id,
        radius: r.lake_radius,
        ombrotrophic: false,
    }
}

fn envelope(a: &mut [f32], nq: usize, w: usize, xw: &[f64], dz: f64, lower: bool) {
    let total = nq * w;
    for pass in 0..2 {
        let sign: i32 = if pass == 0 { 1 } else { -1 };
        for s in 0..total {
            let i = if pass == 0 { s } else { total - 1 - s };
            let q = (i / w) as i32;
            let j = (i % w) as i32;
            let mut v = a[i];
            for m in CHAMFER {
                let qq = q + sign * m[0];
                let jj = j + sign * m[1];
                if qq < 0 || qq >= nq as i32 || jj < 0 || jj >= w as i32 {
                    continue;
                }
                let o = qq as usize * w + jj as usize;
                let dx = xw[o] - xw[i];
                let dzz = m[0] as f64 * dz;
                let d = (dx * dx + dzz * dzz).sqrt() as f32;
                v = if lower { jmath::min_f(v, a[o] + d) } else { jmath::max_f(v, a[o] - d) };
            }
            a[i] = v;
        }
    }
}

fn heap_push(heap: &mut [usize], size: usize, i: usize, key: &[f32]) -> usize {
    let mut c = size;
    while c > 0 {
        let p = (c - 1) >> 1;
        if key[heap[p]] <= key[i] {
            break;
        }
        heap[c] = heap[p];
        c = p;
    }
    heap[c] = i;
    size + 1
}

fn heap_pop(heap: &mut [usize], size: usize, key: &[f32]) -> usize {
    let size = size - 1;
    let last = heap[size];
    let mut c = 0;
    loop {
        let mut l = 2 * c + 1;
        if l >= size {
            break;
        }
        if l + 1 < size && key[heap[l + 1]] < key[heap[l]] {
            l += 1;
        }
        if key[heap[l]] >= key[last] {
            break;
        }
        heap[c] = heap[l];
        c = l;
    }
    if size > 0 {
        heap[c] = last;
    }
    size
}

fn tunnel_tip_lens(h: f64, e: f64) -> f64 {
    if h > 0.0 { elliptic_end(e / (1.5 * h)) } else { 1.0 }
}

impl LandscapeModel {
    /// Tunnel valley geometry at a point: {gate, distance from the axis, half-width} (`tunnelChannel`).
    pub(super) fn tunnel_channel(&self, x: f64, z: f64, presence: f64) -> Option<[f64; 3]> {
        let gate = smoothstep(0.10, 0.35, self.tunnel.at(x, z, 50_000.0 * self.meso)) * smoothstep(0.2, 0.7, presence);
        if gate <= 0.0 {
            return None;
        }
        let e = 40.0;
        let gx = (self.tunnel_field(x + e, z) - self.tunnel_field(x - e, z)) / (2.0 * e);
        let gz = (self.tunnel_field(x, z + e) - self.tunnel_field(x, z - e)) / (2.0 * e);
        let grad = (gx * gx + gz * gz).sqrt();
        if grad < 1e-12 {
            return None;
        }
        let dist = self.tunnel_field(x, z).abs() / grad;
        let half = gate * self.local * (200.0 + 500.0 * (0.5 + 0.5 * self.tunnel.at(x, z, 9_000.0 * self.meso)));
        Some([gate, dist, half])
    }

    fn tunnel_field(&self, x: f64, z: f64) -> f64 {
        let wx = x + 1_500.0 * self.meso * self.tunnel.at(x, z, 6_000.0 * self.meso);
        self.tunnel.sample(wx / (22_000.0 * self.meso), z / (60_000.0 * self.meso))
    }

    fn tunnel_boundary(&self, k: i64, x: f64) -> f64 {
        k as f64 * self.tunnel_cell + 0.3 * self.tunnel_cell * self.tunnel.sample(x / (15_000.0 * self.meso), k as f64 * 0.618_034)
    }

    fn tunnel_presence(&self, young: f64, coast_d: f64) -> f64 {
        young * smoothstep(0.0, 1_500.0 * self.meso, coast_d)
    }

    /// A tunnel valley lake at the column (`tunnelLakeAt`), with the river query `r` of the column.
    pub(super) fn tunnel_lake_at(&self, x: f64, z: f64, young: f64, r: &RiverHit) -> Option<LakeHit> {
        let lake_gap = r.lake_gap;
        let t = self.tunnel_shape(
            x,
            z,
            young,
            lake_gap,
            r.floor_edge_gap,
            jmath::max(self.tunnel_bank_max(), 150.0 * self.local),
            true,
        )?;
        if t.shore > jmath::max(t.lake.bank, 150.0 * self.local) {
            return None;
        }
        let depth = t.lens * t.gate * (18.0 + 45.0 * self.tunnel.unit(t.anchor, t.k, 7));
        let bank = jmath::clamp(t.lake.bank + lake_gap - TUNNEL_END_GAP * self.local, self.tunnel_bank, t.lake.bank);
        Some(LakeHit {
            level: t.lake.level,
            depth_below_level: depth,
            shore_distance: t.shore,
            peat: false,
            slope: 0.35,
            bank,
            kind: StandingWaterKind::TUNNEL_VALLEY_LAKE,
            id: t.key,
            radius: t.half * t.lens,
            ombrotrophic: false,
        })
    }

    fn tunnel_gaps(&self, c: &TunnelContour, k: i64, lake: &TunnelLake) -> Arc<TunnelGaps> {
        if let Some(g) = self.tunnel_gap_grids.get(&c.level_key) {
            return g;
        }
        let g = Arc::new(self.build_tunnel_gaps(c, k, lake));
        self.tunnel_gap_grids.put_limited(c.level_key, g.clone(), TUNNEL_GAP_CACHE - 1);
        g
    }

    fn build_tunnel_gaps(&self, c: &TunnelContour, k: i64, lake: &TunnelLake) -> TunnelGaps {
        let local = self.local;
        let bank = lake.bank;
        let valley_end = TUNNEL_END_GAP * local + bank - 0.5 * self.tunnel_bank;
        let step = TUNNEL_GAP_STEP * local;
        let reach = 700.0 * local + self.tunnel_out_reach() + step;
        let no = jmath::ceil_int(reach / step) as usize;
        let w = 2 * no + 1;
        let nq = (c.hi - c.lo + 1) as usize;
        let mut low = vec![0f32; nq * w];
        let mut high = vec![0f32; nq * w];
        let mut floor = vec![0f32; nq * w];
        let mut inside = vec![0f32; nq * w];
        let mut xw = vec![0f64; nq * w];
        let mut sink_gap = vec![0f32; nq * w];
        let lowest = valley_end - bank - TUNNEL_GAP_LOW * local;
        let highest = valley_end + TUNNEL_END_MAX * local;
        for q in 0..nq {
            let n = c.lo as usize + q;
            let z = c.z0 + n as f64 * c.dz;
            let across = (1.0 + c.slopes[n] * c.slopes[n]).sqrt();
            let widest = jmath::max_f(lake.half[q], jmath::max_f(lake.half[q.saturating_sub(1)], lake.half[(nq - 1).min(q + 1)])) as f64;
            let span = jmath::min(no as f64, ((1.2 * widest + self.tunnel_out_reach() + step) / step).ceil()) as i32;
            for j in 0..w {
                let i = q * w + j;
                xw[i] = c.xs[n] + (j as i32 - no as i32) as f64 * step * across;
                if (j as i32 - no as i32).abs() > span {
                    low[i] = f32::INFINITY;
                    high[i] = f32::NEG_INFINITY;
                    inside[i] = f32::INFINITY;
                    floor[i] = f32::INFINITY;
                    sink_gap[i] = f32::INFINITY;
                    continue;
                }
                let x = c.xs[n] + (j as i32 - no as i32) as f64 * step * across;
                let b = self.blend(x, z);
                let coast_d = self.coast_distance(x, z);
                let young = b.weight(LandscapeType::OUTWASH_PLAIN) + b.weight(LandscapeType::MORAINE_PLATEAU);
                let inn = young > 0.0 && coast_d > 0.0 && self.tunnel.at(x, z, 50_000.0 * self.meso) > 0.0;
                inside[i] = if inn { f32::INFINITY } else { 0.0 };
                let surface = if inn { self.shape_coast(self.elevation(&b, x, z), coast_d, x, z, self.cliff_shore(x, z, &b)) } else { -1.0 };
                let mut g = f64::INFINITY;
                let mut e = f64::INFINITY;
                let mut lg = f64::INFINITY;
                if inn && coast_d >= 0.0 && surface >= 0.0 {
                    let r = self.rivers.query(
                        self,
                        x,
                        z,
                        surface,
                        young + b.weight(LandscapeType::OLD_GLACIAL_PLAIN) + b.weight(LandscapeType::COASTLAND),
                        b.weight(LandscapeType::FOOTHILLS),
                        b.weight(LandscapeType::BESKIDS),
                    );
                    g = r.floor_gap;
                    e = r.floor_edge_gap;
                    lg = r.lake_gap;
                }
                sink_gap[i] = lg as f32;
                low[i] = if inn { jmath::clamp(g, lowest, highest) as f32 } else { f32::INFINITY };
                high[i] = if inn { low[i] } else { f32::NEG_INFINITY };
                floor[i] = e as f32;
            }
        }
        envelope(&mut low, nq, w, &xw, c.dz, true);
        envelope(&mut high, nq, w, &xw, c.dz, false);
        envelope(&mut inside, nq, w, &xw, c.dz, true);
        for v in inside.iter_mut() {
            *v = jmath::min_f(*v, TUNNEL_GRID_MAX as f32);
        }
        let mut gap = vec![0f32; nq * w];
        for i in 0..gap.len() {
            gap[i] = if low[i] == f32::INFINITY {
                highest as f32
            } else {
                (low[i] as f64 + TUNNEL_GAP_MIX * (high[i] - low[i]) as f64) as f32
            };
        }
        let mut end = vec![0f32; nq];
        for q in 0..nq {
            let span = jmath::min(no as f64, (1.2 * lake.half[q] as f64 / step).ceil()) as usize;
            let mut best = gap[q * w + no];
            for j in no - span..=no + span {
                best = jmath::max_f(best, gap[q * w + j]);
            }
            end[q] = best;
        }
        for q in 1..nq {
            end[q] = jmath::min(end[q] as f64, end[q - 1] as f64 + c.dz) as f32;
        }
        for q in (0..nq.saturating_sub(1)).rev() {
            end[q] = jmath::min(end[q] as f64, end[q + 1] as f64 + c.dz) as f32;
        }
        let out_reach = self.tunnel_out_reach();
        let round = TUNNEL_ROUND * local;
        let mut bound = vec![0f32; nq * w];
        for i in 0..bound.len() {
            bound[i] = jmath::max(valley_end - gap[i] as f64, out_reach - inside[i] as f64) as f32;
        }
        let mut g = TunnelGaps { lo: c.lo, nq, no, step, bound, fill: Vec::new(), end };
        let mut shore = vec![0f32; nq * w];
        for q in 0..nq {
            let n = c.lo as usize + q;
            let nf = n as f64;
            let z = c.z0 + nf * c.dz;
            let half = lake.at(&lake.half, nf);
            let tip_e = lake.at(&lake.tip, nf);
            let h = self.tunnel_tip_half(half, tip_e);
            let valley_beyond = valley_end - g.end(nf);
            let end_length = self.tunnel_end_length(half, bank);
            let lake_end = jmath::min(
                jmath::clamp(1.5 * half, 150.0 * local, TUNNEL_END_MAX * local),
                (rivers::LAKE_GAP_MAX - TUNNEL_END_GAP) * local,
            );
            let fade = smoothstep(0.0, 1.5 * bank, c.run(nf)) * smoothstep(0.0, 1.5 * bank, lake.at(&lake.narrow, nf));
            let lens_node = elliptic_end(-valley_beyond / end_length) * tunnel_tip_lens(h, tip_e);
            for j in 0..w {
                let o = (j as i32 - no as i32) as f64 * step;
                let i = q * w + j;
                let b0 = self.tunnel_boundary(k, xw[i]);
                let b1 = self.tunnel_boundary(k + 1, xw[i]);
                let edge = jmath::min(z - b0, b1 - z);
                let lg = sink_gap[i] as f64;
                let beyond = jmath::max(jmath::max(valley_beyond, self.tunnel_sill - edge), TUNNEL_END_GAP * local - lg);
                let lens_end = lens_node
                    * elliptic_end((edge - self.tunnel_sill) / (0.35 * (b1 - b0)))
                    * elliptic_end((lg - TUNNEL_END_GAP * local) / lake_end);
                let mut s = if beyond > 0.0 {
                    (o * o + h * h).sqrt() - h + beyond
                } else {
                    (o * o + h * h * (1.0 - lens_end * lens_end)).sqrt() - h
                };
                s += (1.0 - fade) * bank;
                shore[i] = smooth_max(smooth_max(s, g.bound(nf, o), round), bank - floor[i] as f64, round) as f32;
            }
        }
        let mut level = vec![f32::INFINITY; nq * w];
        let mut heap = vec![0usize; nq * w];
        let mut size = 0;
        for i in 0..shore.len() {
            if shore[i] < 0.0 {
                level[i] = shore[i];
                size = heap_push(&mut heap, size, i, &level);
            }
        }
        while size > 0 {
            let p = heap[0];
            size = heap_pop(&mut heap, size, &level);
            let q = (p / w) as i32;
            let j = (p % w) as i32;
            for d in 0..4 {
                let qq = q + if d == 0 { -1 } else if d == 1 { 1 } else { 0 };
                let jj = j + if d == 2 { -1 } else if d == 3 { 1 } else { 0 };
                if qq < 0 || qq >= nq as i32 || jj < 0 || jj >= w as i32 {
                    continue;
                }
                let o = qq as usize * w + jj as usize;
                if level[o] == f32::INFINITY {
                    level[o] = jmath::max_f(shore[o], level[p]);
                    size = heap_push(&mut heap, size, o, &level);
                }
            }
        }
        for i in 0..level.len() {
            level[i] = (shore[i] as f64 + jmath::min((level[i] - shore[i]) as f64, TUNNEL_GRID_MAX)) as f32;
        }
        g.fill = level;
        g
    }

    /// Shape of the tunnel valley lake at (x, z), or `None` when the shore distance exceeds `limit` (`tunnelShape`).
    #[allow(clippy::too_many_arguments)]
    fn tunnel_shape(&self, x: f64, z: f64, young: f64, lake_gap: f64, edge_gap: f64, limit: f64, valleys: bool) -> Option<TunnelShape> {
        let local = self.local;
        let mut beyond = TUNNEL_END_GAP * local - lake_gap;
        if beyond > limit || valleys && self.tunnel_bank - edge_gap > limit {
            return None;
        }
        if young <= 0.0 || self.tunnel.at(x, z, 50_000.0 * self.meso) <= 0.0 {
            return None;
        }
        let mut k = jmath::floor_long(z / self.tunnel_cell);
        if z < self.tunnel_boundary(k, x) {
            k -= 1;
        } else if z >= self.tunnel_boundary(k + 1, x) {
            k += 1;
        }
        let bx = jmath::floor_div(jmath::floor_long(x), self.tunnel_block_width() as i64);
        let block = self.tunnel_blocks.get(k, bx, || self.build_tunnel_block(k, bx));
        let mut e1 = f64::INFINITY;
        let mut e2 = f64::INFINITY;
        let mut c1: Option<&TunnelContour> = None;
        let mut c2: Option<&TunnelContour> = None;
        for c in &block.contours {
            let e = c.distance(x, z);
            if e < e1 {
                e2 = e1;
                c2 = c1;
                e1 = e;
                c1 = Some(c);
            } else if e < e2 {
                e2 = e;
                c2 = Some(c);
            }
        }
        let c1 = c1?;
        if !c1.lake || e1 > self.tunnel_relevant() {
            return None;
        }
        let u = (z - c1.z0) / c1.dz;
        if u < c1.lo as f64 || u > c1.hi as f64 {
            return None;
        }
        let lake = self.tunnel_lake(c1, k);
        if lake.level < 1 {
            return None;
        }
        let bank = lake.bank;
        let valley_end = TUNNEL_END_GAP * local + bank - 0.5 * self.tunnel_bank;
        let slope = c1.slope(u);
        let cos_a = 1.0 / (1.0 + slope * slope).sqrt();
        let dist = e1 * cos_a;
        let half = lake.at(&lake.half, u);
        if dist - half + beyond > limit {
            return None;
        }
        let b0 = self.tunnel_boundary(k, x);
        let b1 = self.tunnel_boundary(k + 1, x);
        let edge = jmath::min(z - b0, b1 - z);
        beyond = jmath::max(beyond, self.tunnel_sill - edge);
        let tunnel_fade = c1.run(u);
        let narrow = lake.at(&lake.narrow, u);
        let gap = match c2 {
            None => f64::INFINITY,
            Some(c2) => e2 * c2.cosine(z) - dist,
        };
        let gap_fade = smoothstep(TUNNEL_SPLIT, TUNNEL_SPLIT + 3.0 * bank, gap);
        let trace_fade = smoothstep(0.0, 1.5 * bank, tunnel_fade);
        let narrow_fade = smoothstep(0.0, 1.5 * bank, narrow);
        let lens_fade = narrow_fade * gap_fade * trace_fade;
        let tip_e = lake.at(&lake.tip, u);
        let h = jmath::min(self.tunnel_tip_half(half, tip_e), 0.5 * jmath::max(0.0, gap - TUNNEL_SPLIT));
        if dist - h + jmath::max(0.0, beyond) + (1.0 - lens_fade) * bank > limit {
            return None;
        }
        let grid = if valleys { Some(self.tunnel_gaps(c1, k, &lake)) } else { None };
        let valley_beyond = match &grid {
            None => f64::NEG_INFINITY,
            Some(g) => valley_end - g.end(u),
        };
        beyond = jmath::max(beyond, valley_beyond);
        let end_length = self.tunnel_end_length(half, bank);
        let lake_end =
            jmath::min(jmath::clamp(1.5 * half, 150.0 * local, TUNNEL_END_MAX * local), (rivers::LAKE_GAP_MAX - TUNNEL_END_GAP) * local);
        let lens_end = elliptic_end((edge - self.tunnel_sill) / (0.35 * (b1 - b0)))
            * elliptic_end(-valley_beyond / end_length)
            * elliptic_end((lake_gap - TUNNEL_END_GAP * local) / lake_end)
            * tunnel_tip_lens(h, tip_e);
        let tau2 = 1.0 - lens_end * lens_end;
        let mut shore = if beyond > 0.0 { (dist * dist + h * h).sqrt() - h + beyond } else { (dist * dist + h * h * tau2).sqrt() - h };
        shore += (1.0 - lens_fade) * bank;
        if let Some(grid) = &grid {
            let o = (x - c1.x(u)) * cos_a;
            let round = TUNNEL_ROUND * local;
            shore = jmath::max(
                smooth_max(smooth_max(shore, grid.bound(u, o), round), bank - edge_gap, round),
                grid.fill(u, o) - TUNNEL_FILL_SLACK,
            );
        }
        if shore > limit {
            return None;
        }
        Some(TunnelShape {
            shore,
            half,
            lens: if half > 0.0 { lens_end * jmath::min(lens_fade, h / half) } else { 0.0 },
            gate: lake.at(&lake.gate, u),
            k,
            anchor: c1.anchor,
            key: c1.key,
            lake,
        })
    }

    fn tunnel_tip_half(&self, half: f64, e: f64) -> f64 {
        let tip = TUNNEL_TIP * self.local;
        jmath::max(0.0, smooth_min(half, e + tip, tip))
    }

    fn tunnel_tip_node(&self, c: &TunnelContour, q: usize, half: f64) -> bool {
        let n = c.lo as usize + q;
        half < TUNNEL_NARROW * self.local || 1.0 / (1.0 + c.slopes[n] * c.slopes[n]).sqrt() < TUNNEL_COS
    }

    fn tunnel_end_length(&self, half: f64, bank: f64) -> f64 {
        jmath::clamp(1.5 * half, 150.0 * self.local, TUNNEL_END_MAX * self.local - (bank - 0.5 * self.tunnel_bank))
    }

    fn tunnel_out_reach(&self) -> f64 {
        jmath::max(self.tunnel_bank_max(), 150.0 * self.local) + 2.0 * TUNNEL_GAP_STEP * self.local
    }

    fn kettle_touches_tunnel_lake(&self, kx: f64, kz: f64, reach: f64) -> bool {
        let step = 10.0 * self.local;
        if self.tunnel_shape(kx, kz, 1.0, f64::INFINITY, f64::INFINITY, TUNNEL_KEEP + 3.0 * (reach + step), false).is_none() {
            return false;
        }
        let limit = TUNNEL_KEEP + 2.2 * step;
        let n = jmath::ceil_int((reach + step) / step);
        for j in -n..=n {
            for i in -n..=n {
                let dx = i as f64 * step;
                let dz = j as f64 * step;
                if dx * dx + dz * dz <= (reach + step) * (reach + step)
                    && self.tunnel_shape(kx + dx, kz + dz, 1.0, f64::INFINITY, f64::INFINITY, limit, false).is_some()
                {
                    return true;
                }
            }
        }
        false
    }

    fn tunnel_bank_max(&self) -> f64 {
        jmath::min(TUNNEL_BANK_MAX * self.tunnel_bank, 0.9 * self.tunnel_sill)
    }

    fn tunnel_block_width(&self) -> f64 {
        2.0 * self.tunnel_cell
    }

    fn tunnel_relevant(&self) -> f64 {
        let local = self.local;
        let across = 700.0 * local
            + jmath::max(self.tunnel_bank_max(), 150.0 * local)
            + TUNNEL_SPLIT
            + jmath::max(3.0 * self.tunnel_bank_max(), 1_400.0 * local)
            + 50.0 * local;
        across * (1.0 + TUNNEL_TRACE_SLOPE * TUNNEL_TRACE_SLOPE).sqrt()
    }

    fn build_tunnel_block(&self, k: i64, bx: i64) -> TunnelBlock {
        let local = self.local;
        let zc = (k as f64 + 0.5) * self.tunnel_cell;
        let drift = self.tunnel_cell;
        let margin = self.tunnel_relevant() + drift;
        let w = self.tunnel_block_width();
        let grid = 20.0 * local;
        let i0 = jmath::floor_long((bx as f64 * w - margin) / grid);
        let i1 = ((bx + 1) as f64 * w + margin) / grid;
        let i1 = i1.ceil() as i64;
        let dz = 20.0 * local;
        let n_half = jmath::ceil_int(0.8 * self.tunnel_cell / dz) as usize;
        let n = 2 * n_half + 1;
        let z0 = zc - n_half as f64 * dz;
        let mut out = Vec::new();
        let mut f_prev = self.tunnel_field(i0 as f64 * grid, zc);
        for i in i0 + 1..=i1 {
            let f = self.tunnel_field(i as f64 * grid, zc);
            if (f < 0.0) != (f_prev < 0.0) {
                let mut lo = (i - 1) as f64 * grid;
                let mut hi = i as f64 * grid;
                let lo_neg = f_prev < 0.0;
                for _ in 0..40 {
                    let mid = 0.5 * (lo + hi);
                    if (self.tunnel_field(mid, zc) < 0.0) == lo_neg {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let root = 0.5 * (lo + hi);
                let mut xs = vec![0.0; n];
                let mut slopes = vec![0.0; n];
                xs[n_half] = root;
                slopes[n_half] = self.contour_slope(root, zc);
                let mut a = n_half;
                let mut b = n_half;
                if slopes[n_half].abs() <= TUNNEL_TRACE_SLOPE {
                    for dir in [-1i32, 1] {
                        let mut x = root;
                        let mut s = slopes[n_half];
                        let mut q = n_half as i32 + dir;
                        while q >= 0 && q < n as i32 {
                            let z = z0 + q as f64 * dz;
                            let xn = self.contour_root(x + s * dz * dir as f64, z);
                            if xn.is_nan() || (xn - x).abs() > TUNNEL_TRACE_SLOPE * dz || (xn - root).abs() > drift {
                                break;
                            }
                            let sn = self.contour_slope(xn, z);
                            if sn.abs() > TUNNEL_TRACE_SLOPE {
                                break;
                            }
                            x = xn;
                            s = sn;
                            xs[q as usize] = x;
                            slopes[q as usize] = s;
                            if dir < 0 {
                                a = q as usize;
                            } else {
                                b = q as usize;
                            }
                            q += dir;
                        }
                    }
                }
                let anchor = jmath::round(self.tunnel_axis(root, k)[0] / (200.0 * local));
                let lake = a < b && self.tunnel.unit(anchor, k, 8) >= 0.3;
                out.push(TunnelContour::new(
                    z0,
                    dz,
                    xs,
                    slopes,
                    a as i32,
                    b as i32,
                    anchor,
                    noise::key(anchor, k, 2),
                    lake,
                    noise::key(root.to_bits() as i64, k, 12),
                ));
            }
            f_prev = f;
        }
        TunnelBlock { contours: out }
    }

    fn tunnel_axis(&self, x0: f64, k: i64) -> [f64; 2] {
        let e = 40.0;
        let mut ax = x0;
        let mut az = 0.5 * (self.tunnel_boundary(k, ax) + self.tunnel_boundary(k + 1, ax));
        for _ in 0..3 {
            for _ in 0..12 {
                let f = self.tunnel_field(ax, az);
                let d = (self.tunnel_field(ax + e, az) - self.tunnel_field(ax - e, az)) / (2.0 * e);
                if d.abs() < 1e-15 {
                    break;
                }
                let step = jmath::clamp(f / d, -2_000.0, 2_000.0);
                ax -= step;
                if step.abs() < 1e-4 {
                    break;
                }
            }
            az = 0.5 * (self.tunnel_boundary(k, ax) + self.tunnel_boundary(k + 1, ax));
        }
        [ax, az]
    }

    fn contour_root(&self, x0: f64, z: f64) -> f64 {
        let e = self.local;
        let mut x = x0;
        for _ in 0..12 {
            let f = self.tunnel_field(x, z);
            let d = (self.tunnel_field(x + e, z) - self.tunnel_field(x - e, z)) / (2.0 * e);
            if d.abs() < 1e-15 {
                return f64::NAN;
            }
            let step = jmath::clamp(f / d, -500.0 * self.local, 500.0 * self.local);
            x -= step;
            if step.abs() < 1e-3 {
                return x;
            }
        }
        f64::NAN
    }

    fn contour_slope(&self, x: f64, z: f64) -> f64 {
        let e = self.local;
        let fx = (self.tunnel_field(x + e, z) - self.tunnel_field(x - e, z)) / (2.0 * e);
        let fz = (self.tunnel_field(x, z + e) - self.tunnel_field(x, z - e)) / (2.0 * e);
        if fx.abs() < 1e-15 {
            return f64::INFINITY;
        }
        -fz / fx
    }

    /// Kettle pond or bog at the column (`kettleAt`).
    pub(super) fn kettle_at(&self, x: f64, z: f64) -> Option<LakeHit> {
        let local = self.local;
        let cell = 700.0 * local;
        let cx = jmath::floor_long(x / cell);
        let cz = jmath::floor_long(z / cell);
        let roll = self.kettle.unit(cx, cz, 1);
        if roll > KETTLE_MAX_CHANCE {
            return None;
        }
        let u2 = self.kettle.unit(cx, cz, 2);
        // Java Math.pow(u, 2): HotSpot computes it as u * u.
        let r = local * (20.0 + 130.0 * (u2 * u2));
        let margin = 1.3 * r + KETTLE_BANK + 5.0;
        let kx = cx as f64 * cell + margin + (cell - 2.0 * margin) * self.kettle.unit(cx, cz, 3);
        let kz = cz as f64 * cell + margin + (cell - 2.0 * margin) * self.kettle.unit(cx, cz, 4);
        let dx = x - kx;
        let dz = z - kz;
        let d = (dx * dx + dz * dz).sqrt();
        if d - 1.25 * r > KETTLE_BANK {
            return None;
        }
        let ca = if d > 1e-9 { dx / d } else { 1.0 };
        let sa = if d > 1e-9 { dz / d } else { 0.0 };
        let off = 1_000.0 * self.kettle.unit(cx, cz, 7);
        let lobes = 0.75 * self.kettle.sample(off + 1.1 * ca, 1.1 * sa - off) + 0.35 * self.kettle.sample(2.3 * ca - off, off + 2.3 * sa);
        let shore = d - r * (1.0 + 0.25 * jmath::clamp(lobes, -1.0, 1.0) * smoothstep(0.0, 0.5 * r, d));
        if shore > KETTLE_BANK {
            return None;
        }
        let key = noise::key(cx, cz, 3);
        let state = self.kettle_state(key, roll, kx, kz, r);
        if state == KETTLE_NONE {
            return None;
        }
        let level = self.kettle_level(key, kx, kz, r * 1.3 + 25.0);
        if level < 1 {
            return None;
        }
        let depth = 2.0 + 8.0 * self.kettle.unit(cx, cz, 5);
        let peat = self.kettle.unit(cx, cz, 6) < 0.4;
        Some(LakeHit {
            level,
            depth_below_level: depth,
            shore_distance: shore,
            peat,
            slope: KETTLE_SLOPE,
            bank: KETTLE_BANK,
            kind: if peat { StandingWaterKind::KETTLE_BOG } else { StandingWaterKind::KETTLE_POND },
            id: key,
            radius: r,
            ombrotrophic: peat && state == KETTLE_OMBROTROPHIC,
        })
    }

    fn kettle_touches_tatra(&self, kx: f64, kz: f64, reach: f64) -> bool {
        if !self.tatra.as_ref().is_some_and(|t| t.near(self, kx - reach, kz - reach, kx + reach, kz + reach)) {
            return false;
        }
        if self.tatra_weight(kx, kz) > 0.0 {
            return true;
        }
        for i in 0..16 {
            let a = i as f64 * (PI * 2.0 / 16.0);
            // Java Math.cos / Math.sin
            if self.tatra_weight(kx + reach * a.cos(), kz + reach * a.sin()) > 0.0 {
                return true;
            }
        }
        false
    }

    fn kettle_state(&self, key: i64, roll: f64, kx: f64, kz: f64, r: f64) -> u8 {
        if let Some(s) = self.kettle_existence.get(&key) {
            return s;
        }
        let local = self.local;
        let cb = self.blend(kx, kz);
        let chance = KETTLE_MAX_CHANCE * cb.weight(LandscapeType::MORAINE_PLATEAU) + 0.15 * cb.weight(LandscapeType::OUTWASH_PLAIN);
        let mut exists = roll <= chance && !self.kettle_touches_tatra(kx, kz, 1.25 * r + KETTLE_BANK + 1.0);
        let mut ombrotrophic = false;
        if exists {
            let lowland =
                cb.weight(LandscapeType::OUTWASH_PLAIN) + cb.weight(LandscapeType::MORAINE_PLATEAU) + cb.weight(LandscapeType::OLD_GLACIAL_PLAIN);
            let river = self.rivers.query(
                self,
                kx,
                kz,
                self.land_elevation(kx, kz),
                lowland,
                cb.weight(LandscapeType::FOOTHILLS),
                cb.weight(LandscapeType::BESKIDS),
            );
            let reach = 1.25 * r + KETTLE_BANK + 1.0;
            exists = river.valley_weight < 0.3
                && self.coast_distance(kx, kz) > 500.0 * local
                && self.rivers.sink_lake_clearance(self, kx, kz) > reach + KETTLE_BANK
                && !self.kettle_touches_tunnel_lake(kx, kz, reach);
            if exists && river.channel_dist <= reach + KETTLE_CHANNEL_GAP {
                let level = self.kettle_level(key, kx, kz, r * 1.3 + 25.0);
                let bank_shore = river.channel_dist - 1.25 * r - KETTLE_CHANNEL_GAP;
                exists = bank_shore > 5.0
                    && river.channel_level.floor() + KETTLE_CHANNEL_GAP <= level as f64 + KETTLE_SLOPE * (bank_shore - 5.0);
            }
            ombrotrophic = river.channel_dist - 1.3 * r > 300.0 * local;
        }
        let state = if !exists {
            KETTLE_NONE
        } else if ombrotrophic {
            KETTLE_OMBROTROPHIC
        } else {
            KETTLE_MINEROTROPHIC
        };
        self.kettle_existence.put_limited(key, state, 500_000);
        state
    }

    /// Water level and basin reach of the lake of a traced contour (`tunnelLake`), computed once per contour.
    fn tunnel_lake(&self, c: &TunnelContour, k: i64) -> Arc<TunnelLake> {
        if let Some(l) = c.lake_data.get() {
            return l.clone();
        }
        if let Some(l) = self.tunnel_lakes.get(&c.level_key) {
            let _ = c.lake_data.set(l.clone());
            return l;
        }
        let local = self.local;
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut offsets = [0.0f64; 8];
        let nq = (c.hi - c.lo + 1) as usize;
        let mut halves = vec![0f32; nq];
        let mut gates = vec![0f32; nq];
        let mut tatra_touch = false;
        for q in c.lo..=c.hi {
            let qu = q as usize;
            let x = c.xs[qu];
            let z = c.z0 + q as f64 * c.dz;
            let b = self.blend(x, z);
            let young = b.weight(LandscapeType::OUTWASH_PLAIN) + b.weight(LandscapeType::MORAINE_PLATEAU);
            let gate = smoothstep(0.10, 0.35, self.tunnel.at(x, z, 50_000.0 * self.meso))
                * smoothstep(0.2, 0.7, self.tunnel_presence(young, self.coast_distance(x, z)));
            let half = gate * local * (200.0 + 500.0 * (0.5 + 0.5 * self.tunnel.at(x, z, 9_000.0 * self.meso)));
            gates[qu - c.lo as usize] = gate as f32;
            halves[qu - c.lo as usize] = half as f32;
            if let Some(t) = &self.tatra
                && !tatra_touch
            {
                let reach = (half + 1.5 * self.tunnel_bank_max()) * (1.0 + c.slopes[qu] * c.slopes[qu]).sqrt();
                tatra_touch = t.near(self, x - reach, z - reach, x + reach, z + reach)
                    && (self.tatra_weight(x, z) > 0.0 || self.tatra_weight(x - reach, z) > 0.0 || self.tatra_weight(x + reach, z) > 0.0);
            }
            let b0 = self.tunnel_boundary(k, x);
            let b1 = self.tunnel_boundary(k + 1, x);
            let edge = jmath::min(z - b0, b1 - z);
            if edge < self.tunnel_sill - TUNNEL_KEEP {
                continue;
            }
            let across = (1.0 + c.slopes[qu] * c.slopes[qu]).sqrt();
            min = jmath::min(min, self.land_elevation(x, z));
            offsets[0] = 15.0;
            offsets[1] = 35.0;
            offsets[2] = 0.25 * half;
            offsets[3] = 0.5 * half;
            offsets[4] = 0.75 * half;
            offsets[5] = half;
            offsets[6] = half + 15.0;
            offsets[7] = half + 35.0;
            for off in offsets {
                min = jmath::min(min, self.land_elevation(x - off * across, z));
                min = jmath::min(min, self.land_elevation(x + off * across, z));
            }
            let far = (half + 1.5 * self.tunnel_bank) * across;
            max = jmath::max(max, jmath::max(self.land_elevation(x - far, z), self.land_elevation(x + far, z)));
        }
        if min == f64::INFINITY {
            let mid = (c.lo + c.hi) / 2;
            min = self.land_elevation(c.xs[mid as usize], c.z0 + mid as f64 * c.dz);
        }
        let level = if tatra_touch { 0 } else { jmath::floor_int(min).wrapping_sub(1) };
        let bank = jmath::clamp(
            TUNNEL_BANK_PER_CUT * (jmath::max(max, min) - (level as f64 + 1.0)),
            self.tunnel_bank,
            self.tunnel_bank_max(),
        );
        let halves0 = halves.clone();
        let narrow_limit = TUNNEL_NARROW * local;
        let mut narrow = vec![0f32; nq];
        let mut last = f64::NEG_INFINITY;
        for q in 0..nq {
            if (halves[q] as f64) < narrow_limit {
                last = q as f64;
            }
            narrow[q] = jmath::min(nq as f64 * c.dz, (q as f64 - last) * c.dz) as f32;
        }
        last = f64::INFINITY;
        for q in (0..nq).rev() {
            if (halves[q] as f64) < narrow_limit {
                last = q as f64;
            }
            narrow[q] = jmath::min(narrow[q] as f64, (last - q as f64) * c.dz) as f32;
        }
        for q in 1..nq {
            halves[q] = jmath::min(halves[q] as f64, halves[q - 1] as f64 + c.dz) as f32;
        }
        for q in (0..nq.saturating_sub(1)).rev() {
            halves[q] = jmath::min(halves[q] as f64, halves[q + 1] as f64 + c.dz) as f32;
        }
        let mut tip = vec![0f32; nq];
        let mut last_lo = f64::NEG_INFINITY;
        for q in 0..nq {
            if q == 0 || self.tunnel_tip_node(c, q, halves0[q] as f64) {
                last_lo = q as f64;
            }
            tip[q] = ((q as f64 - last_lo) * c.dz) as f32;
        }
        let mut last_hi = f64::INFINITY;
        let apex = TUNNEL_APEX * TUNNEL_TIP * local;
        for q in (0..nq).rev() {
            if q == nq - 1 || self.tunnel_tip_node(c, q, halves0[q] as f64) {
                last_hi = q as f64;
            }
            tip[q] = jmath::max(0.0, smooth_min(tip[q] as f64, (last_hi - q as f64) * c.dz, apex)) as f32;
        }
        let lake = Arc::new(TunnelLake { level, bank, lo: c.lo, half: halves, gate: gates, narrow, tip });
        self.tunnel_lakes.put_limited(c.level_key, lake.clone(), TUNNEL_LAKE_CACHE);
        let _ = c.lake_data.set(lake.clone());
        lake
    }

    fn kettle_level(&self, key: i64, cx: f64, cz: f64, radius: f64) -> i32 {
        if let Some(l) = self.lake_levels.get(&key) {
            return l;
        }
        let mut min = self.surface_before_kettle(cx, cz);
        for i in 0..12 {
            let a = i as f64 * (PI * 2.0 / 12.0);
            // Java Math.cos / Math.sin
            min = jmath::min(min, self.surface_before_kettle(cx + radius * a.cos(), cz + radius * a.sin()));
        }
        let level = jmath::floor_int(min).wrapping_sub(1);
        self.lake_levels.put_limited(key, level, 500_000);
        level
    }

    fn surface_before_kettle(&self, x: f64, z: f64) -> f64 {
        let b = self.blend(x, z);
        let coast_d = self.coast_distance(x, z);
        let mut surface = self.shape_coast(self.elevation(&b, x, z), coast_d, x, z, self.cliff_shore(x, z, &b));
        if coast_d < 0.0 || surface < 0.0 {
            return surface;
        }
        let young = b.weight(LandscapeType::OUTWASH_PLAIN) + b.weight(LandscapeType::MORAINE_PLATEAU);
        let lowland = young + b.weight(LandscapeType::OLD_GLACIAL_PLAIN);
        let r = self.rivers.query(
            self,
            x,
            z,
            surface,
            lowland + b.weight(LandscapeType::COASTLAND),
            b.weight(LandscapeType::FOOTHILLS),
            b.weight(LandscapeType::BESKIDS),
        );
        surface = r.terrain;
        if young > 0.0
            && let Some(lake) = self.tunnel_lake_at(x, z, young, &r)
            && lake.shore_distance <= lake.bank
        {
            surface = apply_lake(surface, &lake);
        }
        surface
    }

    /// The shore distance of the tunnel valley lake at (x, z) less the reach of its basin (tests).
    pub fn tunnel_basin_margin(&self, x: f64, z: f64) -> f64 {
        let b = self.blend(x, z);
        let coast_d = self.coast_distance(x, z);
        let surface = self.shape_coast(self.elevation(&b, x, z), coast_d, x, z, self.cliff_shore(x, z, &b));
        if coast_d < 0.0 || surface < 0.0 {
            return f64::INFINITY;
        }
        let young = b.weight(LandscapeType::OUTWASH_PLAIN) + b.weight(LandscapeType::MORAINE_PLATEAU);
        let lowland = young + b.weight(LandscapeType::OLD_GLACIAL_PLAIN);
        if young <= 0.0 {
            return f64::INFINITY;
        }
        let r = self.rivers.query(
            self,
            x,
            z,
            surface,
            lowland + b.weight(LandscapeType::COASTLAND),
            b.weight(LandscapeType::FOOTHILLS),
            b.weight(LandscapeType::BESKIDS),
        );
        match self.tunnel_lake_at(x, z, young, &r) {
            None => f64::INFINITY,
            Some(lake) => lake.shore_distance - lake.bank,
        }
    }
}
