//! `MeanderField`: river meanders as a Kinoshita curve (sine-generated curve, Langbein and Leopold 1966; skewness and
//! flattening terms after Parker 1983): the channel direction changes along its length as
//! `θ(s) = θ0 sin(2πs) + θ0³ (Js cos 6πs − Jf sin 6πs)`.
//!
//! The curve is periodic, so for a dozen values of `θ0` a table of distances from the curve is computed once in the
//! frame of one period: `u` (along the valley, in wavelengths, mod 1) and `v` (across, in wavelengths). A query is an
//! interpolation from the table, and close to the channel the exact distance from the polyline of the curve.
//!
//! Java `float` arrays stay `f32` here, and every `float - float` of the Java code is done in `f32` before widening.

use crate::jmath;
use crate::noise;
use std::f64::consts::PI;
use std::sync::OnceLock;

/// Largest deflection angle of the channel from the valley axis (rad), sinuosity about 2.6.
pub(crate) const THETA_MAX: f64 = 1.9;
const LEVELS: usize = 12;
const NU: i32 = 64;
const NV: i32 = 161;
const VMAX: f64 = 2.0;
const POINTS: usize = 256;
const BUCKETS: i32 = 48;
const JS: f64 = 0.03;
const JF: f64 = 0.01;
/// Range of table values over which `Level::distances` blends smoothly into the exact distance.
const SMOOTH_LO: f64 = 0.12;
const SMOOTH_HI: f64 = 0.20;
/// Number of edges of the polyline of the arc of an oxbow lake (half a period of the curve, every second point).
const ARC_SEGMENTS: i32 = ((POINTS / 2) / 2) as i32;

static TABLE: [OnceLock<Level>; LEVELS] = [const { OnceLock::new() }; LEVELS];
static ARC_BOUNDS: [OnceLock<ArcBounds>; LEVELS] = [const { OnceLock::new() }; LEVELS];

/// One value of θ0: curve points (one period, normalised) and the distance table (`MeanderField.Level`).
struct Level {
    theta: f64,
    x: Vec<f32>,
    y: Vec<f32>,
    /// Point indices in buckets by `x` (with copies from the neighboring periods).
    buckets: Vec<Vec<i32>>,
    dist: Vec<f32>,
    amplitude: f64,
}

impl Level {
    fn new(theta: f64) -> Level {
        let mut x = vec![0f32; POINTS + 1];
        let mut y = vec![0f32; POINTS + 1];
        let mut px = 0.0;
        let mut py = 0.0;
        let mut xs = vec![0.0f64; POINTS + 1];
        let mut ys = vec![0.0f64; POINTS + 1];
        let ds = 1.0 / POINTS as f64;
        for i in 0..=POINTS {
            xs[i] = px;
            ys[i] = py;
            let s = (i as f64 + 0.5) * ds;
            // Java Math.sin, Math.cos
            let th = theta * (2.0 * PI * s).sin()
                + theta * theta * theta * (JS * (6.0 * PI * s).cos() - JF * (6.0 * PI * s).sin());
            // Java Math.cos, Math.sin
            px += th.cos() * ds;
            py += th.sin() * ds;
        }
        // Normalisation: one period advances by 1 along the axis, mean lateral offset 0.
        let period = xs[POINTS];
        let mut mean = 0.0;
        for &v in ys.iter().take(POINTS) {
            mean += v;
        }
        mean /= POINTS as f64;
        let mut amp = 0.0;
        for i in 0..=POINTS {
            x[i] = (xs[i] / period) as f32;
            y[i] = ((ys[i] - mean) / period) as f32;
            amp = jmath::max(amp, y[i].abs() as f64);
        }
        let mut level = Level { theta, x, y, buckets: Vec::new(), dist: Vec::new(), amplitude: amp };
        level.buckets = level.build_buckets();
        let mut dist = vec![0f32; (NU * NV) as usize];
        for i in 0..NU {
            for j in 0..NV {
                let v = -VMAX + j as f64 * (2.0 * VMAX / (NV - 1) as f64);
                let e = level.exact(i as f64 / NU as f64, v, 0.45);
                // Far from the curve accuracy is not needed (it matters only near the channel).
                dist[(i * NV + j) as usize] = (if e == f64::MAX { jmath::max(0.45, v.abs() - amp) } else { e }) as f32;
            }
        }
        level.dist = dist;
        level
    }

    fn build_buckets(&self) -> Vec<Vec<i32>> {
        // Polyline segment k (points k, k+1) goes into the buckets covering its x range, also shifted by one period
        // to the left and to the right.
        let mut lists: Vec<Vec<i32>> = vec![Vec::new(); BUCKETS as usize];
        for k in 0..POINTS {
            let lo = jmath::min_f(self.x[k], self.x[k + 1]) as f64;
            let hi = jmath::max_f(self.x[k], self.x[k + 1]) as f64;
            for shift in -1i32..=1 {
                let b0 = jmath::floor_int((lo + shift as f64) * BUCKETS as f64);
                let b1 = jmath::floor_int((hi + shift as f64) * BUCKETS as f64);
                let mut b = b0.max(0);
                while b <= b1.min(BUCKETS - 1) {
                    lists[b as usize].push(k as i32 * 3 + (shift + 1));
                    b += 1;
                }
            }
        }
        lists
    }

    /// Exact distance from the curve; `u` in [0, 1). Searches the buckets up to distance `limit`.
    fn exact(&self, u: f64, v: f64, limit: f64) -> f64 {
        let mut best = f64::MAX;
        let center = jmath::floor_int(u * BUCKETS as f64);
        for r in 0..BUCKETS {
            // Buckets at distance r from the center are at least (r - 1) / BUCKETS further along the axis.
            let gap = (r as f64 - 1.0) / BUCKETS as f64;
            if gap > 0.0 && gap * gap >= best {
                break;
            }
            if gap > limit {
                break;
            }
            for side in [-1i32, 1] {
                if r == 0 && side == 1 {
                    continue;
                }
                let b = center.wrapping_add(side * r);
                if !(0..BUCKETS).contains(&b) {
                    continue;
                }
                for &code in &self.buckets[b as usize] {
                    let k = (code / 3) as usize;
                    let shift = (code % 3 - 1) as f64;
                    best = jmath::min(best, seg_dist_sq(u, v, self.x[k] as f64 + shift, self.y[k] as f64,
                        self.x[k + 1] as f64 + shift, self.y[k + 1] as f64));
                }
            }
        }
        if best == f64::MAX { f64::MAX } else { best.sqrt() }
    }

    /// Two exact distances in one pass (`exactPair`): `out[o]` like [`Level::exact`] and `out[o + 1]` with the buckets
    /// beyond the period boundary taken modulo, with the polyline shifted by one period.
    fn exact_pair(&self, u: f64, v: f64, limit: f64, out: &mut [f64; 4], o: usize) {
        let mut best_in = f64::MAX;
        let mut best_all = f64::MAX;
        let center = jmath::floor_int(u * BUCKETS as f64);
        for r in 0..BUCKETS {
            let gap = (r as f64 - 1.0) / BUCKETS as f64;
            // bestAll ≤ bestIn, so the stop condition from exact also ends the search for bestAll.
            if gap > 0.0 && gap * gap >= best_in {
                break;
            }
            if gap > limit {
                break;
            }
            for side in [-1i32, 1] {
                if r == 0 && side == 1 {
                    continue;
                }
                let bb = center.wrapping_add(side * r);
                let inside = (0..BUCKETS).contains(&bb);
                let period = jmath::floor_div(bb as i64, BUCKETS as i64) as f64;
                for &code in &self.buckets[jmath::floor_mod(bb as i64, BUCKETS as i64) as usize] {
                    let k = (code / 3) as usize;
                    // Java: `code % 3 - 1` in int, then `+ period` in double.
                    let shift = (code % 3 - 1) as f64 + period;
                    let dd = seg_dist_sq(u, v, self.x[k] as f64 + shift, self.y[k] as f64, self.x[k + 1] as f64 + shift,
                        self.y[k + 1] as f64);
                    if inside {
                        best_in = jmath::min(best_in, dd);
                    }
                    best_all = jmath::min(best_all, dd);
                }
            }
        }
        out[o] = if best_in == f64::MAX { f64::MAX } else { best_in.sqrt() };
        out[o + 1] = if best_all == f64::MAX { f64::MAX } else { best_all.sqrt() };
    }

    /// Whether the point lies on the inner side of the curve's bend at its nearest point (`inner`).
    fn inner(&self, u: f64, v: f64, limit: f64) -> bool {
        let mut best = f64::MAX;
        let mut best_k: i32 = -1;
        let mut best_shift = 0.0;
        let center = jmath::floor_int(u * BUCKETS as f64);
        for r in 0..BUCKETS {
            let gap = (r as f64 - 1.0) / BUCKETS as f64;
            if gap > 0.0 && gap * gap >= best {
                break;
            }
            if gap > limit {
                break;
            }
            for side in [-1i32, 1] {
                if r == 0 && side == 1 {
                    continue;
                }
                let bb = center.wrapping_add(side * r);
                let period = jmath::floor_div(bb as i64, BUCKETS as i64) as f64;
                for &code in &self.buckets[jmath::floor_mod(bb as i64, BUCKETS as i64) as usize] {
                    let k = (code / 3) as usize;
                    let shift = (code % 3 - 1) as f64 + period;
                    let d = seg_dist_sq(u, v, self.x[k] as f64 + shift, self.y[k] as f64, self.x[k + 1] as f64 + shift,
                        self.y[k + 1] as f64);
                    if d < best {
                        best = d;
                        best_k = k as i32;
                        best_shift = shift;
                    }
                }
            }
        }
        if best_k < 0 {
            return false;
        }
        let bk = best_k as usize;
        let ax = self.x[bk] as f64 + best_shift;
        let ay = self.y[bk] as f64;
        let side = (self.x[bk + 1] as f64 + best_shift - ax) * (v - ay) - (self.y[bk + 1] as f64 - ay) * (u - ax);
        // Segment k has direction θ(s) at s = (k + 0.5) / POINTS (as when building the curve).
        let s = (best_k as f64 + 0.5) / POINTS as f64;
        let theta = self.theta;
        // Java Math.cos, Math.sin, Math.cos
        let curvature = theta * 2.0 * PI * (2.0 * PI * s).cos()
            - theta * theta * theta * 6.0 * PI * (JS * (6.0 * PI * s).sin() + JF * (6.0 * PI * s).cos());
        side * curvature > 0.0
    }

    fn table(&self, u: f64, v: f64) -> f64 {
        let fu = u * NU as f64;
        let mut i0 = jmath::floor_int(fu);
        let tu = fu - i0 as f64;
        let i1 = i0.wrapping_add(1) % NU;
        i0 = jmath::floor_mod(i0 as i64, NU as i64) as i32;
        let fv = (v + VMAX) / (2.0 * VMAX) * (NV - 1) as f64;
        let j0 = jmath::clamp_i(jmath::floor_int(fv), 0, NV - 2);
        let tv = jmath::clamp(fv - j0 as f64, 0.0, 1.0);
        let d = &self.dist;
        let a0 = (i0 * NV + j0) as usize;
        let b0 = (i1 * NV + j0) as usize;
        // Java: dist[k] + (dist[k + 1] - dist[k]) * tv, the difference in float.
        let a = d[a0] as f64 + (d[a0 + 1] - d[a0]) as f64 * tv;
        let b = d[b0] as f64 + (d[b0 + 1] - d[b0]) as f64 * tv;
        a + (b - a) * tu
    }

    fn distance(&self, u: f64, v: f64) -> f64 {
        if self.theta == 0.0 {
            return v.abs();
        }
        if v.abs() > VMAX {
            return self.table(u, VMAX.copysign(v)) + v.abs() - VMAX;
        }
        let d = self.table(u, v);
        // Near the channel the table is too coarse: exact distance from the polyline.
        if d < 0.15 {
            let e = self.exact(u, v, 0.3);
            return if e == f64::MAX { d } else { e };
        }
        d
    }

    /// [`Level::distance`] (into `out[o]`) and its continuous version (into `out[o + 1]`).
    fn distances(&self, u: f64, v: f64, out: &mut [f64; 4], o: usize) {
        if self.theta == 0.0 {
            out[o] = v.abs();
            out[o + 1] = v.abs();
            return;
        }
        if v.abs() > VMAX {
            let r = self.table(u, VMAX.copysign(v)) + v.abs() - VMAX;
            out[o] = r;
            out[o + 1] = r;
            return;
        }
        let d = self.table(u, v);
        if d >= SMOOTH_HI {
            out[o] = d;
            out[o + 1] = d;
            return;
        }
        // Terrain: the M1 version (exact only below 0.15). The d field: no jump where u wraps.
        self.exact_pair(u, v, 0.3, out, o);
        let e = if out[o + 1] == f64::MAX { d } else { out[o + 1] };
        out[o] = if d < 0.15 && out[o] != f64::MAX { out[o] } else { d };
        out[o + 1] = if d <= SMOOTH_LO { e } else { e + (d - e) * noise::smoothstep(SMOOTH_LO, SMOOTH_HI, d) };
    }
}

fn seg_dist_sq(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let vx = bx - ax;
    let vy = by - ay;
    let l2 = vx * vx + vy * vy;
    let t = if l2 < 1e-18 { 0.0 } else { jmath::clamp(((px - ax) * vx + (py - ay) * vy) / l2, 0.0, 1.0) };
    let dx = px - (ax + vx * t);
    let dy = py - (ay + vy * t);
    dx * dx + dy * dy
}

fn level(k: usize) -> &'static Level {
    TABLE[k].get_or_init(|| Level::new(THETA_MAX * k as f64 / (LEVELS - 1) as f64))
}

/// `(f, k, w)` of the interpolation between table levels (`f = clamp(θ / THETA_MAX) · (LEVELS − 1)`).
#[inline]
fn level_pos(theta: f64) -> (usize, f64) {
    let f = jmath::clamp(theta / THETA_MAX, 0.0, 1.0) * (LEVELS - 1) as f64;
    let k = ((LEVELS - 2) as i32).min(jmath::floor_int(f));
    (k as usize, f - k as f64)
}

/// Distance from the channel in wavelengths (`MeanderField.distance`): `u` along the valley (periodic), `v` across
/// it, `theta` the angle `θ0` (rad) from 0 (straight) to [`THETA_MAX`].
pub(crate) fn distance(u: f64, v: f64, theta: f64) -> f64 {
    let (k, w) = level_pos(theta);
    let uu = u - u.floor();
    let a = level(k).distance(uu, v);
    if w < 1e-9 {
        return a;
    }
    a + (level(k + 1).distance(uu, v) - a) * w
}

/// [`distance`] (into `out[0]`) and the continuous distance (into `out[1]`); `out[2..4]` is a buffer.
pub(crate) fn distances(u: f64, v: f64, theta: f64, out: &mut [f64; 4]) {
    let (k, w) = level_pos(theta);
    let uu = u - u.floor();
    level(k).distances(uu, v, out, 0);
    if w < 1e-9 {
        return;
    }
    level(k + 1).distances(uu, v, out, 2);
    out[0] = out[0] + (out[2] - out[0]) * w;
    out[1] = out[1] + (out[3] - out[1]) * w;
}

/// Whether the point lies on the inner (convex) side of a meander bend, in the frame of [`distance`]
/// (`innerSide`); computed on the nearest θ0 table level, false without meanders.
pub(crate) fn inner_side(u: f64, v: f64, theta: f64) -> bool {
    let k = jmath::round(jmath::clamp(theta / THETA_MAX, 0.0, 1.0) * (LEVELS - 1) as f64) as i32;
    if k == 0 {
        return false;
    }
    level(k as usize).inner(u - u.floor(), v, 0.5)
}

/// K5.1 `arcDistance`: distance from the arc of a former loop (half a period of the curve of the level nearest to
/// `theta`), trimmed to the parameter `a ∈ [a0, a1]`: `out[0]` the distance, `out[1]` the parameter a of the nearest
/// point, `out[2]`, `out[3]` its du and dv (wavelengths).
pub(crate) fn arc_distance(du: f64, dv: f64, theta: f64, a0: f64, a1: f64, out: &mut [f64; 4]) {
    let l = level(arc_level(theta));
    let i0 = POINTS / 4;
    let mut best = f64::MAX;
    let mut best_a = 0.0;
    let mut best_u = 0.0;
    let mut best_v = 0.0;
    let first = jmath::floor_int(a0 * ARC_SEGMENTS as f64);
    let last = (ARC_SEGMENTS - 1).min(jmath::ceil_int(a1 * ARC_SEGMENTS as f64).wrapping_sub(1));
    let mut q = first;
    while q <= last {
        // Edge q of the arc: the points i0 + 2q and i0 + 2q + 2, trimmed to [a0, a1].
        let qa = jmath::max(a0, q as f64 / ARC_SEGMENTS as f64);
        let qb = jmath::min(a1, (q as f64 + 1.0) / ARC_SEGMENTS as f64);
        let ax = arc_x(l, i0, qa) - 0.5;
        let ay = arc_y(l, i0, qa);
        let bx = arc_x(l, i0, qb) - 0.5;
        let by = arc_y(l, i0, qb);
        let vx = bx - ax;
        let vy = by - ay;
        let l2 = vx * vx + vy * vy;
        let t = if l2 < 1e-18 { 0.0 } else { jmath::clamp(((du - ax) * vx + (dv - ay) * vy) / l2, 0.0, 1.0) };
        let ex = du - (ax + vx * t);
        let ey = dv - (ay + vy * t);
        let d2 = ex * ex + ey * ey;
        if d2 < best {
            best = d2;
            best_a = qa + (qb - qa) * t;
            best_u = ax + vx * t;
            best_v = ay + vy * t;
        }
        q += 1;
    }
    out[0] = best.sqrt();
    out[1] = best_a;
    out[2] = best_u;
    out[3] = best_v;
}

/// K8c `arcPoint`: the point of the arc of [`arc_distance`] with the parameter `a` (clamped to [0, 1]): `out[0]` its
/// du, `out[1]` its dv (wavelengths).
pub(crate) fn arc_point(theta: f64, a: f64, out: &mut [f64; 2]) {
    let l = level(arc_level(theta));
    let i0 = POINTS / 4;
    let c = jmath::clamp(a, 0.0, 1.0) * ARC_SEGMENTS as f64;
    let q = (ARC_SEGMENTS - 1).min(jmath::floor_int(c));
    let qa = q as f64 / ARC_SEGMENTS as f64;
    let qb = (q as f64 + 1.0) / ARC_SEGMENTS as f64;
    let f = c - q as f64;
    let ax = arc_x(l, i0, qa);
    let ay = arc_y(l, i0, qa);
    out[0] = ax + (arc_x(l, i0, qb) - ax) * f - 0.5;
    out[1] = ay + (arc_y(l, i0, qb) - ay) * f;
}

/// K5.1: table level of the arc of [`arc_distance`] (the nearest level, at least 1).
fn arc_level(theta: f64) -> usize {
    1.max(jmath::round(jmath::clamp(theta / THETA_MAX, 0.0, 1.0) * (LEVELS - 1) as f64) as i32) as usize
}

/// Position of the point of the arc with the parameter a (linear interpolation between the points of the curve).
fn arc_x(l: &Level, i0: usize, a: f64) -> f64 {
    let f = i0 as f64 + a * (POINTS as f64 / 2.0);
    let i = ((POINTS - 1) as i32).min(jmath::floor_int(f)) as usize;
    // Java: x[i] + (x[i + 1] - x[i]) * (f - i), the difference in float.
    l.x[i] as f64 + (l.x[i + 1] - l.x[i]) as f64 * (f - i as f64)
}

fn arc_y(l: &Level, i0: usize, a: f64) -> f64 {
    let f = i0 as f64 + a * (POINTS as f64 / 2.0);
    let i = ((POINTS - 1) as i32).min(jmath::floor_int(f)) as usize;
    l.y[i] as f64 + (l.y[i + 1] - l.y[i]) as f64 * (f - i as f64)
}

/// K5.1 `ArcBounds`: extent of the arc of a former loop in the frame of [`arc_distance`] (wavelengths): along the
/// valley from `lo` to `hi`, across up to `top`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArcBounds {
    pub lo: f64,
    pub hi: f64,
    pub top: f64,
}

/// K5.1 `arcBounds`: [`ArcBounds`] of the arc of the level nearest to `theta`, computed once per level.
pub(crate) fn arc_bounds(theta: f64) -> ArcBounds {
    let k = arc_level(theta);
    *ARC_BOUNDS[k].get_or_init(|| {
        let l = level(k);
        let mut lo = f64::MAX;
        let mut hi = -f64::MAX;
        let mut top = -f64::MAX;
        for i in POINTS / 4..=3 * POINTS / 4 {
            lo = jmath::min(lo, l.x[i] as f64 - 0.5);
            hi = jmath::max(hi, l.x[i] as f64 - 0.5);
            top = jmath::max(top, l.y[i] as f64);
        }
        ArcBounds { lo, hi, top }
    })
}

/// Largest deviation of the channel from the valley axis in wavelengths.
pub(crate) fn amplitude(theta: f64) -> f64 {
    let (k, w) = level_pos(theta);
    level(k).amplitude + (level(k + 1).amplitude - level(k).amplitude) * w
}

/// Angle θ0 giving a sinuosity (channel length / valley length) of approximately `1 / J0(θ0)`.
pub(crate) fn theta_for_sinuosity(sinuosity: f64) -> f64 {
    let target = 1.0 / jmath::max(1.0, sinuosity);
    // J0 decreases monotonically on [0, 2.4]; bisection.
    let mut lo = 0.0;
    let mut hi = THETA_MAX;
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if bessel_j0(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn bessel_j0(x: f64) -> f64 {
    let mut sum = 0.0;
    let mut term = 1.0;
    let q = x * x / 4.0;
    for k in 0..30 {
        sum += term;
        term *= -q / ((k as f64 + 1.0) * (k as f64 + 1.0));
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_channel_distance_is_lateral_offset() {
        assert_eq!(distance(0.3, 0.25, 0.0), 0.25);
        let mut out = [0.0; 4];
        distances(0.7, -0.4, 0.0, &mut out);
        assert_eq!(out[0], 0.4);
        assert_eq!(out[1], 0.4);
    }

    #[test]
    fn sinuosity_inverts_bessel() {
        let th = theta_for_sinuosity(2.0);
        assert!((1.0 / bessel_j0(th) - 2.0).abs() < 1e-6);
        assert!(amplitude(th) > 0.0);
        let b = arc_bounds(1.5);
        assert!(b.lo < b.hi && b.top > 0.0);
    }
}
