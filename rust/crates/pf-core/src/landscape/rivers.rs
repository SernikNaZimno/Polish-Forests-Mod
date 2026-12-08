//! `RiverNetwork`: the river network of the "Poland" world, port of `RiverNetwork.java`.
//!
//! Three watercourse orders, each on its own offset node grid: 1 – streams, 2 – rivers, 3 – large rivers. From every
//! node water flows to the lowest of its eight neighbors (by smoothed terrain height); when no neighbor is lower, a
//! lower node within a few cells (a gorge), and only then a sink lake. Watercourses end in the sea, in a lake or in a
//! watercourse of a higher order. Everything is local and deterministic, cached per node (the caches never change a
//! result: every cached value is a pure function of its key).
//!
//! Port notes: the Java back-reference `model` is the `m: &LandscapeModel` parameter; the Java thread-local tile cache
//! is a [`DirectCache`] of tiles keyed by the tile indices (the Java key was `Noise.key(tx, tz, 7)`; the content is a
//! pure function of the tile either way); the per-query scratch buffers are locals. Java `float` arrays of the sweep
//! cut stay `f32`, with Java's `float - float` done in `f32`.

use super::cache::{ConcMap, DirectCache};
use super::meander;
use super::model::{self, LandscapeModel};
use super::scale::LandscapeScale;
use super::types::LandscapeType;
use crate::jmath;
use crate::landscape::NO_WATER;
use crate::noise::{self, lerp, smoothstep, Noise};
use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};

const SINK: i32 = 0;
const NODE: i32 = 1;
const CAPTURE: i32 = 2;
const SEA: i32 = 3;

const BASE_SPACING: [f64; 4] = [1.0, 1_250.0, 5_000.0, 20_000.0];
/// Smallest meander angle of a segment at which the convex bank is computed (sinuosity about 1.03).
pub(crate) const CONVEX_MIN_THETA: f64 = 0.35;
/// Width of the belt (m·k) beyond the shore of a sink lake in which a query returns its shore (alder carr ring).
pub(crate) const LAKE_RING: f64 = 150.0;
/// K5.2: largest sink lake gap (`RiverHit::lake_gap`) in m·k.
pub(crate) const LAKE_GAP_MAX: f64 = 150.0;

/// G1B: share of the segment at each end over which the slope of the valley bends is removed.
const G1B_TAU: f64 = 0.25;
/// G4: relative amplitude of the irregular edge of the valley floor.
const EDGE_AMPLITUDE: f64 = 0.3;
const EDGE_WAVE_1: f64 = 500.0;
const EDGE_WAVE_2: f64 = 1_700.0;
const EDGE_WEIGHT_1: f64 = 0.65;
const EDGE_WEIGHT_2: f64 = 0.35;
/// G3: the mouth funnel widens the margin by this share of it plus `FUNNEL_BASE` m·k.
const FUNNEL_SHARE: f64 = 0.6;
const FUNNEL_BASE: f64 = 30.0;
/// G5: height radius (m) of the smooth minimum where the sides of two valleys meet.
const SMOOTH_MIN_RADIUS: f64 = 4.0;
/// A5: floor margin right at the source, as a share of the full margin.
const HEAD_MIN: f64 = 0.15;
/// A5: the floor margin grows to full over this many (margin + 40 m·k) from the source.
const HEAD_GROWTH: f64 = 3.0;
/// Highest valley floor above the water level of its channel (m).
const FLOOR_OFFSET_MAX: f64 = 2.2;
/// K8c: largest weight of the finer octave of the floor micro-relief.
const FLOOR_FINE_WEIGHT: f64 = 0.5;
/// K8c: wavelength of the finer octave of the floor micro-relief (m·k).
const FLOOR_FINE_WAVE: f64 = 35.0;

const SWEEP_NODES: usize = 16;
const SWEEP_TOLERANCE: f64 = 0.05;
const SWEEP_STRIDE: usize = 5;
const SWEEP_BLOCK: usize = 4;
const SWEEP_BOUND_SAMPLES: usize = 8;
const SWEEP_WANDER_BINS: usize = 128;
const SWEEP_PENALTY: f64 = 1.0;
const SWEEP_PENALTY_SOFT: f64 = 5.0;
const SWEEP_MIN_DISTINCTNESS: f64 = 1.0;
const SWEEP_MIN_SPEED: f64 = 0.4;
const SWEEP_FLOOR_MARGIN: f64 = 1.0;
const SWEEP_TWIN: f64 = 10.0;
const SWEEP_ARM_BIRTH: f64 = 0.05;

/// K8b1: spacing of the samples of the channel when looking for the mouth (m·meso).
const MOUTH_STEP: f64 = 20.0;
/// Step TT1: the largest slope of the water level between two nodes in a Tatra complex.
const TATRA_MAX_SLOPE: f64 = 0.8;
/// Margin around the reach of a Tatra complex, in node spacings of the order, within which a node is local.
const LOCAL_MARGIN: f64 = 2.0;

const ARM_FOLD: f64 = 1.0;
const END_BLEND: f64 = 40.0;

const SOFT_LEVEL_RATIO: f64 = 1.0;
const SOFT_LEVEL_BASE: f64 = 5.0;
const SOFT_LEVEL_MAX: f64 = 80.0;
const SOFT_LEVEL_DRY_FROM: f64 = 4.0;
const SOFT_LEVEL_DRY_TO: f64 = 12.0;
const SOFT_LEVEL_DRY_WEIGHT: f64 = 0.01;
const F1_TAU: f64 = 15.0;
const F1_SOFT_BAND: f64 = 8.0;
const F1_HEAD_GAP: f64 = 1.0;
/// Values per F2 candidate in the floor buffer: distance from the bank, width, level, order, gradient, index.
const FLOOR_STRIDE: usize = 6;
const FLOOR_CANDIDATES: usize = 64;

const OXBOW_TIP: f64 = 6.0;
const OXBOW_TIP_SPAN: f64 = 2.0;
const OXBOW_TIP_MIN_RATE: f64 = 2.0 / 3.0;
const OXBOW_MIN_HALF: f64 = 0.6;
const OXBOW_MIN_THETA: f64 = 0.8;
const OXBOW_FLOOR_MIN: f64 = 1.5;
const OXBOW_FLOOR_MAX: f64 = 4.2;
const OXBOW_CHANCE: f64 = 0.22;
const OXBOW_MAX_SLOPE: f64 = 0.0015;

/// Size limit of the node memo maps (Java `put`: `if (size > 250_000) clear()`).
const MAP_LIMIT: usize = 250_000;

/// Grid node: position, height smoothed for routing, ground height, belt shares (`RiverNetwork.Node`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Node {
    pub order: i32,
    pub i: i64,
    pub j: i64,
    pub x: f64,
    pub z: f64,
    pub route: f64,
    pub land: f64,
    pub sea: bool,
    pub mountains: f64,
    pub foothills: f64,
}

/// Where a node drains to (`RiverNetwork.Link`). For `CAPTURE` the target is a point on a higher-order watercourse.
#[derive(Clone)]
pub(crate) struct Link {
    pub kind: i32,
    pub di: i64,
    pub dj: i64,
    pub tx: f64,
    pub tz: f64,
    pub target: Option<Arc<Segment>>,
    pub target_t: f64,
}

/// Lake in an endorheic depression (`RiverNetwork.SinkLake`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SinkLake {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    pub level: i32,
    pub depth: f64,
    pub seed: i64,
}

/// Outflow segment and sink lake of a grid node (`NodeCandidates`).
struct NodeCandidates {
    segment: Option<Arc<Segment>>,
    lake: Option<SinkLake>,
}

/// Candidates of a 64 × 64 m tile (Java `TileCache` without the scratch): segments in the fixed order (order 3 to 1,
/// then i and j) and sink lakes.
struct Tile {
    segments: Arc<Vec<Arc<Segment>>>,
    lakes: Vec<SinkLake>,
}

/// Watercourse segment (`RiverNetwork.Segment`). The fields set by `build` after construction are plain fields set
/// before the segment is wrapped in an `Arc`; `lagoon_mouth` is lazily set.
pub(crate) struct Segment {
    pub order: i32,
    pub x0: f64,
    pub z0: f64,
    pub x1: f64,
    pub z1: f64,
    pub mx0: f64,
    pub mz0: f64,
    pub mx1: f64,
    pub mz1: f64,
    pub len: f64,
    pub level0: f64,
    pub level1: f64,
    pub width0: f64,
    pub width1: f64,
    pub wander1: f64,
    pub wander2: f64,
    /// Largest deviation of the channel from the valley axis (m).
    pub amp: f64,
    /// G2: `amp` of the segment downstream on the same watercourse.
    pub amp_end: f64,
    /// G2: share of the segment length before the node over which `amp` turns into `amp_end`.
    pub amp_blend: f64,
    /// G3: the segment joins another valley or a sink lake as a side tributary or a capture.
    pub mouth: bool,
    wander_slope0: f64,
    wander_slope1: f64,
    /// Gradient of the segment at realistic scale (K4.11).
    pub gradient: f64,
    /// Meander angle θ0 (rad) of the Kinoshita curve.
    pub theta: f64,
    pub lambda: f64,
    pub envelope: f64,
    pub envelope_start: f64,
    pub phase: f64,
    pub head_fade: f64,
    pub source: bool,
    pub noise: Noise,
    cx1: f64,
    cx2: f64,
    cx3: f64,
    cz1: f64,
    cz2: f64,
    cz3: f64,
    f5: f64,
    f4: f64,
    f3: f64,
    f2: f64,
    f1: f64,
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
    /// Largest deviation of the curve from the chord, and the reach of influence (for fast rejection).
    pub chord_deviation: f64,
    pub reach: f64,
    sweep_nodes: Vec<f32>,
    sweep_wander_max: f64,
    sweep_wander_range: Vec<f32>,
    sweep_block_sag: Vec<f32>,
    /// K8b1: where the channel enters a lagoon from the land, computed on the first request.
    lagoon_mouth: OnceLock<LagoonMouth>,
    /// Bound of the bends of the valley axis, |wanderAt| ≤ maxBend.
    pub max_bend: f64,
}

impl Segment {
    #[allow(clippy::too_many_arguments)]
    fn new(order: i32, x0: f64, z0: f64, x1: f64, z1: f64, t0: [f64; 2], t1: [f64; 2], level0: f64, level1: f64,
        width0: f64, width1: f64, wander1: f64, wander2: f64, theta: f64, lambda: f64, phase: f64, head_fade: f64,
        source: bool, noise: Noise) -> Segment {
        let len = jmath::max(1.0, jmath::hypot(x1 - x0, z1 - z0));
        let mx0 = t0[0] * len * 0.8;
        let mz0 = t0[1] * len * 0.8;
        let mx1 = t1[0] * len * 0.8;
        let mz1 = t1[1] * len * 0.8;
        let amp = if theta > 0.0 { meander::amplitude(jmath::min(meander::THETA_MAX, theta * 1.25)) * lambda } else { 0.0 };
        let wander_slope0 = PI * wander1 + 2.0 * PI * wander2;
        let wander_slope1 = -PI * wander1 + 2.0 * PI * wander2;
        let max_bend = 1.12 * wander1.abs() + 1.24 * wander2.abs() + 0.07 * len;
        // Hermite basis in powers of t, from the chord (x1 − x0) so that large world coordinates do not cancel.
        let vx = x1 - x0;
        let vz = z1 - z0;
        let cx1 = mx0;
        let cz1 = mz0;
        let cx2 = 3.0 * vx - 2.0 * mx0 - mx1;
        let cz2 = 3.0 * vz - 2.0 * mz0 - mz1;
        let cx3 = -2.0 * vx + mx0 + mx1;
        let cz3 = -2.0 * vz + mz0 + mz1;
        let a33 = cx3 * cx3 + cz3 * cz3;
        let a32 = cx3 * cx2 + cz3 * cz2;
        let a31 = cx3 * cx1 + cz3 * cz1;
        let a22 = cx2 * cx2 + cz2 * cz2;
        let a21 = cx2 * cx1 + cz2 * cz1;
        let a11 = cx1 * cx1 + cz1 * cz1;
        let envelope = jmath::min(0.5, 1.5 * lambda / len);
        let envelope_start =
            if source { jmath::min(0.5, jmath::max(1.5 * lambda, head_fade) / len) } else { envelope };
        Segment {
            order,
            x0,
            z0,
            x1,
            z1,
            mx0,
            mz0,
            mx1,
            mz1,
            len,
            level0,
            level1,
            width0,
            width1,
            wander1,
            wander2,
            amp,
            amp_end: amp,
            amp_blend: 0.5,
            mouth: false,
            wander_slope0,
            wander_slope1,
            gradient: 0.0,
            theta,
            lambda,
            envelope,
            envelope_start,
            phase,
            head_fade,
            source,
            noise,
            cx1,
            cx2,
            cx3,
            cz1,
            cz2,
            cz3,
            f5: 3.0 * a33,
            f4: 5.0 * a32,
            f3: 4.0 * a31 + 2.0 * a22,
            f2: 3.0 * a21,
            f1: a11,
            min_x: 0.0,
            max_x: 0.0,
            min_z: 0.0,
            max_z: 0.0,
            chord_deviation: 0.0,
            reach: 0.0,
            sweep_nodes: Vec::new(),
            sweep_wander_max: 0.0,
            sweep_wander_range: Vec::new(),
            sweep_block_sag: Vec::new(),
            lagoon_mouth: OnceLock::new(),
            max_bend,
        }
    }

    pub fn px(&self, t: f64) -> f64 {
        let t2 = t * t;
        let t3 = t2 * t;
        (2.0 * t3 - 3.0 * t2 + 1.0) * self.x0 + (t3 - 2.0 * t2 + t) * self.mx0 + (-2.0 * t3 + 3.0 * t2) * self.x1
            + (t3 - t2) * self.mx1
    }

    pub fn pz(&self, t: f64) -> f64 {
        let t2 = t * t;
        let t3 = t2 * t;
        (2.0 * t3 - 3.0 * t2 + 1.0) * self.z0 + (t3 - 2.0 * t2 + t) * self.mz0 + (-2.0 * t3 + 3.0 * t2) * self.z1
            + (t3 - t2) * self.mz1
    }

    pub fn dx(&self, t: f64) -> f64 {
        let t2 = t * t;
        (6.0 * t2 - 6.0 * t) * self.x0 + (3.0 * t2 - 4.0 * t + 1.0) * self.mx0 + (-6.0 * t2 + 6.0 * t) * self.x1
            + (3.0 * t2 - 2.0 * t) * self.mx1
    }

    pub fn dz(&self, t: f64) -> f64 {
        let t2 = t * t;
        (6.0 * t2 - 6.0 * t) * self.z0 + (3.0 * t2 - 4.0 * t + 1.0) * self.mz0 + (-6.0 * t2 + 6.0 * t) * self.z1
            + (3.0 * t2 - 2.0 * t) * self.mz1
    }

    fn ddx(&self, t: f64) -> f64 {
        (12.0 * t - 6.0) * self.x0 + (6.0 * t - 4.0) * self.mx0 + (-12.0 * t + 6.0) * self.x1 + (6.0 * t - 2.0) * self.mx1
    }

    fn ddz(&self, t: f64) -> f64 {
        (12.0 * t - 6.0) * self.z0 + (6.0 * t - 4.0) * self.mz0 + (-12.0 * t + 6.0) * self.z1 + (6.0 * t - 2.0) * self.mz1
    }

    /// Meander angle at t: varying every few bends, faded out at the ends of the segment.
    pub fn theta_at(&self, t: f64) -> f64 {
        if self.theta <= 0.0 {
            return 0.0;
        }
        let env = smoothstep(0.0, self.envelope_start, t) * smoothstep(0.0, self.envelope, 1.0 - t);
        let u = t * self.len / self.lambda;
        let f = 0.75 + 0.5 * self.noise.sample(u / 3.7 + self.phase, self.phase * 0.37 + 11.3);
        jmath::clamp(self.theta * env * f, 0.0, meander::THETA_MAX)
    }

    /// Position along the valley in meander wavelengths (with a slowly varying phase).
    pub fn meander_u(&self, t: f64) -> f64 {
        let u = t * self.len / self.lambda;
        u + self.phase + 0.6 * self.noise.sample(u / 5.0 + self.phase * 0.61, self.phase * 0.53 - 7.1)
    }

    /// Distance (m) from the channel of a point at signed distance `lat` from the curve at t.
    pub fn meander_distance(&self, t: f64, lat: f64) -> f64 {
        let v = (lat - self.wander_at(t)) / self.lambda;
        meander::distance(self.meander_u(t), v, self.theta_at(t)) * self.lambda
    }

    /// `meanderDistances(t, lat, wander, out)`: the meander distance (out[0]) and the continuous one (out[1]).
    fn meander_distances(&self, t: f64, lat: f64, wander: f64, out: &mut [f64; 4]) {
        let v = (lat - wander) / self.lambda;
        meander::distances(self.meander_u(t), v, self.theta_at(t), out);
        out[0] *= self.lambda;
        out[1] *= self.lambda;
    }

    /// Lateral offset (m) of the channel point nearest to the valley axis at t.
    pub fn channel_offset(&self, t: f64) -> f64 {
        let a = meander::amplitude(self.theta_at(t)) * self.lambda + 1.0;
        let mut best = f64::MAX;
        let mut off = 0.0;
        for q in 0..=40 {
            let l = -a + 2.0 * a * q as f64 / 40.0;
            let d = self.meander_distance(t, self.wander_at(t) + l);
            if d < best {
                best = d;
                off = l;
            }
        }
        self.wander_at(t) + off
    }

    pub fn level_at(&self, t: f64) -> f64 {
        self.level0 + (self.level1 - self.level0) * t
    }

    /// Valley bends without channel meanders (with the G1B end correction).
    pub fn wander_at(&self, t: f64) -> f64 {
        // Java Math.sin (x2)
        let mut s = self.wander1 * (PI * t).sin() + self.wander2 * (2.0 * PI * t).sin();
        if t < G1B_TAU {
            let q = 1.0 - t / G1B_TAU;
            s -= self.wander_slope0 * t * q * q;
        } else if t > 1.0 - G1B_TAU {
            let q = 1.0 - (1.0 - t) / G1B_TAU;
            s -= self.wander_slope1 * (t - 1.0) * q * q;
        }
        let env = smoothstep(0.0, 0.2, t) * smoothstep(0.0, 0.2, 1.0 - t);
        s + 0.07 * self.len * env * self.noise.sample(t * 5.0 + self.phase * 0.13, self.phase * 0.71 - 3.3)
    }

    /// Distance of a point from the segment chord.
    pub fn chord_distance(&self, x: f64, z: f64) -> f64 {
        let vx = self.x1 - self.x0;
        let vz = self.z1 - self.z0;
        let l2 = vx * vx + vz * vz;
        let t = if l2 < 1e-9 { 0.0 } else { jmath::clamp(((x - self.x0) * vx + (z - self.z0) * vz) / l2, 0.0, 1.0) };
        let dx = x - (self.x0 + vx * t);
        let dz = z - (self.z0 + vz * t);
        (dx * dx + dz * dz).sqrt()
    }

    pub fn width_at(&self, t: f64) -> f64 {
        self.width0 + (self.width1 - self.width0) * t
    }

    /// Whether a point at signed distance `lat` from the curve at t lies on the inner, convex side of a meander bend.
    pub fn convex_bank(&self, t: f64, lat: f64, wide: bool) -> bool {
        if self.theta < CONVEX_MIN_THETA && !wide {
            return false;
        }
        let th = self.theta_at(t);
        if th <= 0.0 {
            return false;
        }
        meander::inner_side(self.meander_u(t), (lat - self.wander_at(t)) / self.lambda, th)
    }

    /// Bound of the lateral offset of the valley axis and the channel from the curve.
    pub fn max_lateral(&self) -> f64 {
        1.12 * self.wander1.abs() + 1.24 * self.wander2.abs() + 0.1 * self.len + 1.1 * jmath::max(self.amp, self.amp_end)
    }

    /// G2: deviation of the meander belt for the valley floor at t.
    pub fn amp_at(&self, t: f64) -> f64 {
        if self.amp_end == self.amp {
            self.amp
        } else {
            self.amp + (self.amp_end - self.amp) * smoothstep(1.0 - self.amp_blend, 1.0, t)
        }
    }
}

/// K8b1: the mouth of a river in a lagoon, the center of its delta (`RiverNetwork.LagoonMouth`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LagoonMouth {
    pub x: f64,
    pub z: f64,
    pub dir_x: f64,
    pub dir_z: f64,
    pub half: f64,
    pub reach: f64,
    pub extent: f64,
    pub phase2: f64,
    pub phase3: f64,
    pub phase4: f64,
}

/// K8b1: a segment without a mouth in a lagoon.
pub(crate) const NO_MOUTH: LagoonMouth =
    LagoonMouth { x: 0.0, z: 0.0, dir_x: 0.0, dir_z: 0.0, half: 0.0, reach: 0.0, extent: 0.0, phase2: 0.0, phase3: 0.0, phase4: 0.0 };

/// Query result in a column (`RiverNetwork.RiverHit`); field meanings in the Java record.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RiverHit {
    pub order: i32,
    pub terrain: f64,
    pub valley_weight: f64,
    pub in_floor: bool,
    pub water_level: i32,
    pub channel_bottom: f64,
    pub bank_level: f64,
    pub source: bool,
    pub oxbow_level: i32,
    pub oxbow_depth: f64,
    pub lake_level: i32,
    pub lake_shore: f64,
    pub lake_depth: f64,
    pub lake_id: i64,
    pub lake_radius: f64,
    pub channel_dist: f64,
    pub channel_width: f64,
    pub channel_level: f64,
    pub floor_u: f64,
    pub floor_half: f64,
    pub slope: f64,
    pub convex_bank: bool,
    pub oxbow_shore: f64,
    pub oxbow_mirror: i32,
    pub oxbow_id: i64,
    pub oxbow_width: f64,
    pub ring_shore: f64,
    pub ring_level: i32,
    pub ring_id: i64,
    pub ring_radius: f64,
    pub floor_channel_dist: f64,
    pub floor_channel_width: f64,
    pub floor_channel_level: f64,
    pub floor_channel_gradient: f64,
    pub floor_gap: f64,
    pub floor_edge_gap: f64,
    pub lake_gap: f64,
    pub soft_channel_level: f64,
    pub floor_fine: f64,
}

impl RiverHit {
    pub fn in_channel(&self) -> bool {
        self.water_level != NO_WATER
    }
}

/// Oxbow lake in the column or in the 40 m·k ring around it (`RiverNetwork.Oxbow`).
#[derive(Clone, Copy, Debug)]
struct Oxbow {
    inside: bool,
    depth: f64,
    level: i32,
    shore: f64,
    id: i64,
    width: f64,
}

/// Work arrays of `projectChannel` (Java `Scratch`, minus the buffers that are locals here). Every slot is written
/// before it is read.
struct Scratch {
    bt: [f64; 6],
    bf: [f64; 6],
    bva: [f64; 6],
    bch: [f64; 6],
    bchs: [f64; 6],
    p5: [f64; 6],
    p4: [f64; 5],
    p3: [f64; 4],
    r4: [f64; 4],
    floor_fine: f64,
    arms: usize,
    criticals: usize,
}

impl Scratch {
    fn new() -> Scratch {
        Scratch {
            bt: [0.0; 6],
            bf: [0.0; 6],
            bva: [0.0; 6],
            bch: [0.0; 6],
            bchs: [0.0; 6],
            p5: [0.0; 6],
            p4: [0.0; 5],
            p3: [0.0; 4],
            r4: [0.0; 4],
            floor_fine: 0.0,
            arms: 0,
            criticals: 0,
        }
    }
}

/// The river network (`RiverNetwork`).
pub(crate) struct RiverNetwork {
    noise: Noise,
    /// Step TT1: the network of the world without the Tatras whose nodes far from them this network reuses.
    base: Option<Box<RiverNetwork>>,
    /// Whether this network runs on the terrain without the Tatras.
    base_terrain: bool,
    /// Node spacing for orders 1–3 (index = order).
    spacing: [f64; 4],
    chan: f64,
    wall_scale: f64,
    valley_scale: f64,
    meso: f64,
    tile_size: f64,
    nodes: ConcMap<i64, Node>,
    links: ConcMap<i64, Link>,
    areas: ConcMap<i64, i32>,
    levels: ConcMap<i64, f64>,
    segments: ConcMap<i64, Option<Arc<Segment>>>,
    sink_lakes: ConcMap<i64, SinkLake>,
    tiles: DirectCache<Tile>,
    node_candidates: DirectCache<NodeCandidates>,
}

impl RiverNetwork {
    /// `RiverNetwork(model, noise, scale, base, baseTerrain)` (the constructor does not touch the model).
    pub(crate) fn new(noise: Noise, scale: LandscapeScale, base: Option<Box<RiverNetwork>>, base_terrain: bool) -> Self {
        let mut spacing = [0.0; 4];
        spacing[3] = 20_000.0 * scale.meso;
        spacing[2] = 5_000.0 * jmath::max(scale.meso, 0.2);
        spacing[1] = 1_250.0 * scale.mountain_spacing;
        RiverNetwork {
            noise,
            base,
            base_terrain,
            spacing,
            chan: scale.channel,
            wall_scale: if scale == LandscapeScale::REALISTIC { 1.0 } else { 1.0 / scale.local },
            valley_scale: scale.local,
            meso: scale.meso,
            tile_size: 64.0,
            nodes: ConcMap::new(),
            links: ConcMap::new(),
            areas: ConcMap::new(),
            levels: ConcMap::new(),
            segments: ConcMap::new(),
            sink_lakes: ConcMap::new(),
            tiles: DirectCache::new(1 << 11),
            node_candidates: DirectCache::new(1 << 18),
        }
    }

    fn base(&self) -> &RiverNetwork {
        self.base.as_deref().expect("non-local node without a base network")
    }

    /// G4: noise of the irregular floor edge at (x, z), two waves, roughly in [−1, 1].
    fn edge_noise(&self, x: f64, z: f64) -> f64 {
        EDGE_WEIGHT_1 * self.noise.at(x + 731_000.0, z - 113_000.0, EDGE_WAVE_1 * self.valley_scale)
            + EDGE_WEIGHT_2 * self.noise.at(x - 310_000.0, z + 977_000.0, EDGE_WAVE_2 * self.valley_scale)
    }

    /// Height of a valley floor above the water level of its channel at (x, z), 1.2–2.2 m (`floorOffset`); the part
    /// due to the finer octave goes to `sc.floor_fine`.
    fn floor_offset(&self, x: f64, z: f64, lowland: f64, sc: &mut Scratch) -> f64 {
        let n = self.noise.at(x, z, 90.0 * self.valley_scale);
        let mut offset = 1.2 + 1.0 * (0.5 + 0.5 * n);
        let fine = FLOOR_FINE_WEIGHT * smoothstep(0.3, 0.6, lowland);
        sc.floor_fine = 0.0;
        if fine > 0.0 {
            let nf = (n + fine
                * self.noise.at(0.8 * x - 0.6 * z + 417_000.0, 0.6 * x + 0.8 * z - 263_000.0,
                    FLOOR_FINE_WAVE * self.valley_scale))
                / (1.0 + fine);
            let with_fine = 1.2 + 1.0 * (0.5 + 0.5 * nf);
            sc.floor_fine = with_fine - offset;
            offset = with_fine;
        }
        offset
    }

    /// Margin of the valley floor beyond the channel half-width at t (A5 narrowing at a source).
    fn floor_margin(&self, s: &Segment, t: f64, base: f64) -> f64 {
        if s.source { base * self.head_factor(s, t, base) } else { base }
    }

    /// A5: share of the floor margin of a source segment at t.
    fn head_factor(&self, s: &Segment, t: f64, base: f64) -> f64 {
        let grow = smoothstep(0.0, HEAD_GROWTH * (base + 40.0 * self.valley_scale), t * s.len);
        HEAD_MIN + (1.0 - HEAD_MIN) * grow
    }

    /// Meander belt of the valley floor at t (`floorBelt`).
    fn floor_belt(&self, s: &Segment, t: f64, belt_k: f64, edge: f64, base: f64) -> f64 {
        let belt = s.amp_at(t) * belt_k * edge;
        if !s.source || s.amp <= 0.0 {
            return belt;
        }
        let head = self.head_factor(s, t, base);
        if head >= 1.0 {
            return belt;
        }
        // Upper bound of the meander amplitude at t near the source: thetaAt ≤ 1.25 θ0 · (fade-in from the source).
        let fade_in = smoothstep(0.0, s.envelope_start, t);
        let local = meander::amplitude(jmath::min(meander::THETA_MAX, 1.25 * s.theta * fade_in)) * s.lambda;
        belt * jmath::max(head, jmath::min(1.0, local / s.amp))
    }

    /// G3: widening of the floor at the mouth of a side tributary or a capture (`funnelWidening`).
    fn funnel_widening(&self, s: &Segment, t: f64, base: f64) -> f64 {
        if !s.mouth {
            return 0.0;
        }
        let lf = 4.0 * (base + 40.0 * self.valley_scale);
        let extra =
            (FUNNEL_SHARE * base + FUNNEL_BASE * self.valley_scale) * smoothstep(lf, 0.25 * lf, (1.0 - t) * s.len);
        if s.source { extra * self.head_factor(s, t, base) } else { extra }
    }

    /// Bound of the floor half-width of a channel of width w (`floorHalfMax`).
    fn floor_half_max(&self, w: f64) -> f64 {
        let f = (5.0 * w + 40.0 * self.valley_scale) * (1.0 + EDGE_AMPLITUDE * 1.2);
        w / 2.0 + f + 0.6 * f + 30.0 * self.valley_scale
    }

    /// Largest width of a valley side.
    fn max_wall(&self) -> f64 {
        1_200.0 * self.valley_scale
    }

    /// K4c sweep cut of the valley of s at (x, z) (`sweepCut`): the largest cut of the cross-sections of the valley
    /// along its curve when it exceeds `limit`, otherwise 0. Reads the arms and roots of the last projection of s at
    /// (x, z) from `sc`.
    #[allow(clippy::too_many_arguments)]
    fn sweep_cut(&self, s: &Segment, x: f64, z: f64, terrain: f64, floor_offset: f64, fp_factor: f64, fp_base: f64,
        edge: f64, belt_k: f64, max_slope: f64, skel: f64, arm_fd: f64, arm_rise: f64, limit: f64, sc: &Scratch) -> f64 {
        let vs = self.valley_scale;
        let min_floor = jmath::min(s.level0, s.level1) + floor_offset;
        let depth_max = terrain - min_floor;
        if depth_max <= limit {
            return 0.0;
        }
        let wall_max = jmath::clamp(depth_max / max_slope, 20.0 * vs, self.max_wall());
        let w_max = jmath::max(s.width0, s.width1);
        let belt_max = jmath::max(s.amp, s.amp_end) * belt_k * edge;
        // Upper bound of the half-width of the terrain floor (the G3 and A5 factors are at most 1).
        let half_max = w_max / 2.0 + (fp_factor * w_max + fp_base) * edge * (1.0 + FUNNEL_SHARE) + FUNNEL_BASE * vs;
        let reach_max = half_max + wall_max;
        let slack = s.sweep_wander_max + SWEEP_PENALTY_SOFT * vs / 2.0 + w_max / 2.0 + belt_max;
        if cannot_cut(skel - slack, half_max, reach_max, depth_max, limit) {
            return 0.0;
        }
        let n = SWEEP_NODES;
        let nd = &s.sweep_nodes;
        let block_sag = &s.sweep_block_sag;
        let bx = x - s.x0;
        let bz = z - s.z0;
        let mut live: i32 = 0;
        for c in 0..block_sag.len() {
            let depth = terrain
                - jmath::min(s.level0, s.level_at((c + 1) as f64 * SWEEP_BLOCK as f64 / n as f64))
                - floor_offset;
            if depth <= limit {
                continue;
            }
            let c0 = SWEEP_STRIDE * c * SWEEP_BLOCK;
            let c1 = SWEEP_STRIDE * (c + 1) * SWEEP_BLOCK;
            // Java: float - float.
            let cx = (nd[c1] - nd[c0]) as f64;
            let cz = (nd[c1 + 1] - nd[c0 + 1]) as f64;
            let cpx = bx - nd[c0] as f64;
            let cpz = bz - nd[c0 + 1] as f64;
            let cl2 = cx * cx + cz * cz;
            let cu = if cl2 > 1e-12 { jmath::clamp((cpx * cx + cpz * cz) / cl2, 0.0, 1.0) } else { 0.0 };
            let cdx = cpx - cu * cx;
            let cdz = cpz - cu * cz;
            let wall = jmath::clamp(depth / max_slope, 20.0 * vs, self.max_wall());
            if !cannot_cut((cdx * cdx + cdz * cdz).sqrt() - block_sag[c] as f64 - slack, half_max, half_max + wall, depth,
                limit)
            {
                live |= 1 << c;
            }
        }
        if live == 0 {
            return 0.0;
        }
        let mut q = Section::new(self, s, bx, bz, terrain, floor_offset, fp_factor, fp_base, edge, belt_k, max_slope,
            w_max, belt_max, half_max, reach_max, depth_max);
        if !arm_fd.is_nan() {
            q.arm_t = sc.bt[0];
            q.arm_fd = arm_fd;
            q.arm_rise = arm_rise;
        }
        let last_block = block_sag.len() as i32 - 1;
        let mut best = limit;
        let arms = if sc.arms > 1 { sc.arms } else { 0 };
        let f2 = &sc.p3;
        for j in 0..arms + sc.criticals {
            let t = if j < arms { sc.bt[j] } else { sc.r4[j - arms] };
            if t > 0.0
                && t < 1.0
                && ((live >> last_block.min((t * n as f64) as i32 / SWEEP_BLOCK as i32)) & 1) != 0
            {
                // ξ = f''² / (2 |f'''| |P''|), f'' from the coefficients sc.p3 of distanceMinima (f' in sc.p4).
                let ff = eval(f2, 3, t);
                let fff = f2[1] + t * (2.0 * f2[2] + 3.0 * t * f2[3]);
                let ax = 2.0 * s.cx2 + 6.0 * t * s.cx3;
                let az = 2.0 * s.cz2 + 6.0 * t * s.cz3;
                let xi = ff * ff / (2.0 * jmath::max(1e-300, fff.abs() * (ax * ax + az * az).sqrt()));
                let mut weight = smoothstep(0.0, SWEEP_TWIN * vs, xi);
                if j < arms {
                    let vx = s.cx1 + t * (2.0 * s.cx2 + 3.0 * t * s.cx3);
                    let vz = s.cz1 + t * (2.0 * s.cz2 + 3.0 * t * s.cz3);
                    let g = eval(&sc.p4, 4, t) / jmath::max(1e-300, vx * vx + vz * vz);
                    weight = 1.0 - (1.0 - weight) * (1.0 - smoothstep(0.0, SWEEP_ARM_BIRTH, g));
                }
                if weight > 0.0 {
                    best = jmath::max(best, weight * q.at(t, best / weight));
                }
            }
        }
        // The nodes: the ends in full, the interior nodes with the bounds of Section.cut before the bend inline.
        if (live & 1) != 0 {
            best = jmath::max(best, q.cut(0.0, bx - nd[0] as f64, bz - nd[1] as f64, nd[2] as f64, nd[3] as f64,
                nd[4] as f64, true, best));
        }
        if ((live >> last_block) & 1) != 0 {
            let e = SWEEP_STRIDE * n;
            best = jmath::max(best, q.cut(1.0, bx - nd[e] as f64, bz - nd[e + 1] as f64, nd[e + 2] as f64,
                nd[e + 3] as f64, nd[e + 4] as f64, true, best));
        }
        // fdMin of Section.cut: |lat| − |wander| + SWEEP_PENALTY · (|along| − c / 2) − w / 2 − belt.
        let fd_slack = slack + (SWEEP_PENALTY - 1.0) * SWEEP_PENALTY_SOFT * vs / 2.0;
        let min_wall = 20.0 * vs;
        let max_wall = self.max_wall();
        let inv_slope = 1.0 / max_slope;
        for k in 1..n {
            if ((live >> last_block.min((k / SWEEP_BLOCK) as i32)) & 1) == 0 {
                continue;
            }
            let i = SWEEP_STRIDE * k;
            let ex = bx - nd[i] as f64;
            let ez = bz - nd[i + 1] as f64;
            let tx = nd[i + 2] as f64;
            let tz = nd[i + 3] as f64;
            let along = ex * tx + ez * tz;
            let lat = tx * ez - tz * ex;
            let aa = along.abs();
            let fd_min = lat.abs() + SWEEP_PENALTY * aa - fd_slack;
            if fd_min >= reach_max {
                continue;
            }
            let t = k as f64 / n as f64;
            let depth_t = terrain - jmath::min(s.level0, s.level_at(t)) - floor_offset;
            if depth_t <= best
                || cannot_cut(fd_min, half_max, half_max + jmath::clamp(depth_t * inv_slope, min_wall, max_wall), depth_t,
                    best)
            {
                continue;
            }
            best = jmath::max(best, q.from_foot(t, ex, ez, nd[i + 4] as f64, along, lat, best));
        }
        if best > limit { best } else { 0.0 }
    }

    // ------------------------------------------------------------------ lagoon mouths

    /// K8b1: the segments whose influence reaches the tile of (x, z) (the candidates of `query`).
    pub(crate) fn segments_near(&self, m: &LandscapeModel, x: f64, z: f64) -> Arc<Vec<Arc<Segment>>> {
        self.candidates(m, x, z).segments.clone()
    }

    /// K8b1: the mouth of segment `s` in a lagoon ([`NO_MOUTH`] if its channel does not enter one from land).
    pub(crate) fn lagoon_mouth(&self, m: &LandscapeModel, s: &Segment) -> LagoonMouth {
        // As in Java (a volatile field set after the computation, no lock held while computing): a race only computes
        // the same value twice.
        if let Some(v) = s.lagoon_mouth.get() {
            return *v;
        }
        let v = self.find_lagoon_mouth(m, s);
        let _ = s.lagoon_mouth.set(v);
        v
    }

    /// K8b1: whether (x, z) is lagoon water of `landElevation` (land side of the coast, below 0 m).
    fn lagoon_water(&self, m: &LandscapeModel, x: f64, z: f64) -> bool {
        m.lagoon_strength(x, z) > 0.0 && m.coast_distance(x, z) >= 0.0 && self.land(m, x, z) < 0.0
    }

    /// K8b1: `lagoonMouth` computed (`findLagoonMouth`).
    fn find_lagoon_mouth(&self, m: &LandscapeModel, s: &Segment) -> LagoonMouth {
        let n = jmath::max(8.0, (s.len / (MOUTH_STEP * self.meso)).ceil()) as i32;
        let lat = channel_lateral_bound(s);
        let band = m.lagoon_band() + lat;
        let mut prev_t = 0.0;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let ax = s.px(t);
            let az = s.pz(t);
            if !m.lagoon_possible(ax, az, lat) {
                prev_t = t;
                continue;
            }
            let ad = m.coast_distance(ax, az);
            if ad > band || ad < -lat {
                if ad < -lat {
                    // The channel reached the sea before any lagoon.
                    return NO_MOUTH;
                }
                prev_t = t;
                continue;
            }
            let p = channel_point(s, t);
            if m.coast_distance(p[0], p[1]) < 0.0 {
                return NO_MOUTH;
            }
            if self.lagoon_water(m, p[0], p[1]) {
                if i == 0 {
                    // The segment starts in the lagoon: its mouth (if any) belongs to the segment upstream.
                    return NO_MOUTH;
                }
                let mut lo = prev_t;
                let mut hi = t;
                for _ in 0..14 {
                    let mid = 0.5 * (lo + hi);
                    let p = channel_point(s, mid);
                    if self.lagoon_water(m, p[0], p[1]) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                return self.mouth_at(m, s, hi, lat);
            }
            prev_t = t;
        }
        NO_MOUTH
    }

    fn mouth_at(&self, m: &LandscapeModel, s: &Segment, t: f64, lat: f64) -> LagoonMouth {
        let p = channel_point(s, t);
        let tx = s.dx(t);
        let tz = s.dz(t);
        let tl = jmath::max(1e-9, (tx * tx + tz * tz).sqrt());
        // Seaward normal of the coast (the coast distance falls towards the sea).
        let e = jmath::max(5.0, 20.0 * self.meso);
        let nx = m.coast_distance(p[0] - e, p[1]) - m.coast_distance(p[0] + e, p[1]);
        let nz = m.coast_distance(p[0], p[1] - e) - m.coast_distance(p[0], p[1] + e);
        let nl = (nx * nx + nz * nz).sqrt();
        let mut dx = tx / tl + if nl > 0.0 { nx / nl } else { 0.0 };
        let mut dz = tz / tl + if nl > 0.0 { nz / nl } else { 0.0 };
        let mut dl = (dx * dx + dz * dz).sqrt();
        if !(dl > 1e-6) {
            dx = tx / tl;
            dz = tz / tl;
            dl = 1.0;
        }
        let w = s.width_at(t);
        let floor_half = w / 2.0 + 5.0 * w + 40.0 * self.valley_scale;
        let mut half = model::DELTA_HALF * floor_half;
        let mut reach =
            jmath::min(model::DELTA_REACH * floor_half, model::DELTA_WIDTH_SHARE * m.lagoon_width_at(p[0], p[1]));
        if !(reach > 0.0) {
            return NO_MOUTH;
        }
        half = jmath::min(half, model::DELTA_ASPECT * reach);
        // Keep the influence within the bounding box of the segment and within the belt where the columns look for deltas.
        let room = jmath::min(s.reach - lat - 1.0, m.delta_extent_max());
        let k = model::delta_scale_to_fit(half, reach, room);
        if !(k > 0.25) {
            return NO_MOUTH;
        }
        half *= k;
        reach *= k;
        let extent = jmath::min(room, model::delta_extent(half, reach));
        // Phases of the lobes from the start of the segment (fixed per segment).
        let i = jmath::floor_long(s.x0);
        let j = jmath::floor_long(s.z0);
        let tau = 2.0 * PI;
        LagoonMouth {
            x: p[0],
            z: p[1],
            dir_x: dx / dl,
            dir_z: dz / dl,
            half,
            reach,
            extent,
            phase2: tau * self.noise.unit(i, j, 811),
            phase3: tau * self.noise.unit(i, j, 812),
            phase4: tau * self.noise.unit(i, j, 813),
        }
    }

    // ------------------------------------------------------------------ nodes and drainage

    /// Ground height for the network: with or without the Tatras.
    fn land(&self, m: &LandscapeModel, x: f64, z: f64) -> f64 {
        if self.base_terrain { m.land_elevation_base(x, z) } else { m.land_elevation(x, z) }
    }

    /// Step TT1: whether the node is computed by this network (true without a base).
    fn local(&self, m: &LandscapeModel, order: i32, i: i64, j: i64) -> bool {
        if self.base.is_none() {
            return true;
        }
        let a = self.spacing[order as usize];
        let x = (i as f64 + 0.2 + 0.6 * self.noise.unit(i, j, 10 + order as i64)) * a;
        let z = (j as f64 + 0.2 + 0.6 * self.noise.unit(i, j, 20 + order as i64)) * a;
        let mm = LOCAL_MARGIN * a;
        m.tatra_near(x - mm, z - mm, x + mm, z + mm)
    }

    /// Whether the node lies in a massif core (no springs, no outflow across it).
    fn core(&self, m: &LandscapeModel, x: f64, z: f64) -> bool {
        m.river_core(x, z, self.base_terrain)
    }

    pub(crate) fn node(&self, m: &LandscapeModel, order: i32, i: i64, j: i64) -> Node {
        let k = node_key(order, i, j);
        if let Some(n) = self.nodes.get(&k) {
            return n;
        }
        if !self.local(m, order, i, j) {
            return self.base().node(m, order, i, j);
        }
        let a = self.spacing[order as usize];
        let x = (i as f64 + 0.2 + 0.6 * self.noise.unit(i, j, 10 + order as i64)) * a;
        let z = (j as f64 + 0.2 + 0.6 * self.noise.unit(i, j, 20 + order as i64)) * a;
        let land = self.land(m, x, z);
        let r = 0.3 * a;
        let mut route = land;
        for q in 0..4 {
            let ang = q as f64 * PI / 2.0 + 0.4;
            // Java Math.cos, Math.sin
            route += self.land(m, x + r * ang.cos(), z + r * ang.sin());
        }
        route /= 5.0;
        let sea = m.coast_distance(x, z) < 0.0;
        // Step TT1: the Tatra weights count as mountains (TATRA) and foothills (PODHALE); 0 without the Tatras.
        let w = m.type_weights_base(x, z, self.base_terrain);
        let n = Node {
            order,
            i,
            j,
            x,
            z,
            route,
            land,
            sea,
            mountains: w[LandscapeType::BESKIDS.ordinal()] + w[LandscapeType::TATRA.ordinal()],
            foothills: w[LandscapeType::FOOTHILLS.ordinal()] + w[LandscapeType::PODHALE.ordinal()],
        };
        self.nodes.put_limited(k, n, MAP_LIMIT);
        n
    }

    /// Where a node drains to.
    pub(crate) fn link(&self, m: &LandscapeModel, n: &Node) -> Link {
        let k = node_key(n.order, n.i, n.j);
        if let Some(l) = self.links.get(&k) {
            return l;
        }
        if !self.local(m, n.order, n.i, n.j) {
            return self.base().link(m, n);
        }
        let result;
        if n.sea {
            result = Link { kind: SEA, di: n.i, dj: n.j, tx: n.x, tz: n.z, target: None, target_t: 0.0 };
        } else {
            // Large massifs (M2-8) and Tatra massifs: a node outside the core does not drain straight across it.
            let strict = !self.core(m, n.x, n.z);
            let mut best = self.lowest_neighbor(m, n, 1, strict);
            if best.is_none() {
                // Gorge: a lower node in a farther ring.
                let mut ring = 2;
                while ring <= 4 && best.is_none() {
                    best = self.lowest_neighbor(m, n, ring, strict);
                    ring += 1;
                }
            }
            if best.is_none() && strict {
                best = self.least_crossing_neighbor(m, n);
            }
            let mut r = None;
            if n.order < 3 {
                let tx = best.map_or(n.x, |b| b.x);
                let tz = best.map_or(n.z, |b| b.z);
                r = self.capture(m, n, tx, tz);
            }
            result = match r {
                Some(l) => l,
                None => match best {
                    None => Link { kind: SINK, di: n.i, dj: n.j, tx: n.x, tz: n.z, target: None, target_t: 0.0 },
                    Some(b) => Link {
                        kind: if b.sea { SEA } else { NODE },
                        di: b.i,
                        dj: b.j,
                        tx: b.x,
                        tz: b.z,
                        target: None,
                        target_t: 0.0,
                    },
                },
            };
        }
        self.links.put_limited(k, result.clone(), MAP_LIMIT);
        result
    }

    /// Lowest node lower than `n` on the ring of radius `ring`; with `strict` only nodes whose straight path does not
    /// cross the core of a large massif.
    fn lowest_neighbor(&self, m: &LandscapeModel, n: &Node, ring: i64, strict: bool) -> Option<Node> {
        let mut best: Option<Node> = None;
        for di in -ring..=ring {
            for dj in -ring..=ring {
                if di.abs().max(dj.abs()) != ring {
                    continue;
                }
                let o = self.node(m, n.order, n.i.wrapping_add(di), n.j.wrapping_add(dj));
                if o.route < n.route - 1e-6
                    && best.is_none_or(|b| o.route < b.route)
                    && !(strict && self.crosses_massif_core(m, n.x, n.z, o.x, o.z))
                {
                    best = Some(o);
                }
            }
        }
        best
    }

    /// Lower node in the rings 1–4 whose straight path has the smallest largest strength of a large massif, the
    /// lower one on a tie; None when there is no lower node.
    fn least_crossing_neighbor(&self, m: &LandscapeModel, n: &Node) -> Option<Node> {
        let mut best: Option<Node> = None;
        let mut best_g = f64::MAX;
        for ring in 1i64..=4 {
            for di in -ring..=ring {
                for dj in -ring..=ring {
                    if di.abs().max(dj.abs()) != ring {
                        continue;
                    }
                    let o = self.node(m, n.order, n.i.wrapping_add(di), n.j.wrapping_add(dj));
                    if o.route >= n.route - 1e-6 {
                        continue;
                    }
                    let mut g = 0.0;
                    let parts = self.massif_path_parts(m, n.x, n.z, o.x, o.z);
                    for q in 1..parts {
                        let f = q as f64 / parts as f64;
                        g = jmath::max(g, m.river_core_strength(n.x + (o.x - n.x) * f, n.z + (o.z - n.z) * f,
                            self.base_terrain));
                    }
                    if best.is_none_or(|b| g < best_g || g == best_g && o.route < b.route) {
                        best = Some(o);
                        best_g = g;
                    }
                }
            }
        }
        best
    }

    /// Whether the straight path between two nodes crosses the core of a large massif.
    fn crosses_massif_core(&self, m: &LandscapeModel, x0: f64, z0: f64, x1: f64, z1: f64) -> bool {
        if !m.river_core_near(jmath::min(x0, x1), jmath::min(z0, z1), jmath::max(x0, x1), jmath::max(z0, z1),
            self.base_terrain)
        {
            return false;
        }
        let parts = self.massif_path_parts(m, x0, z0, x1, z1);
        for q in 1..parts {
            let f = q as f64 / parts as f64;
            if self.core(m, x0 + (x1 - x0) * f, z0 + (z1 - z0) * f) {
                return true;
            }
        }
        false
    }

    /// Number of parts of a path checked against the massif cores: at least 8, each at most 0.25 Rc long.
    fn massif_path_parts(&self, m: &LandscapeModel, x0: f64, z0: f64, x1: f64, z1: f64) -> i32 {
        8.max(jmath::ceil_int(jmath::hypot(x1 - x0, z1 - z0) / (0.25 * m.great_massif_rc())))
    }

    /// Looks for a higher-order watercourse on the way from the node to the target; a link to its axis or None.
    fn capture(&self, m: &LandscapeModel, n: &Node, tx: f64, tz: f64) -> Option<Link> {
        let mut best_seg: Option<Arc<Segment>> = None;
        let mut best_t = 0.0;
        let mut best_score = f64::MAX;
        let mut best_px = 0.0;
        let mut best_pz = 0.0;
        let reach_low = 0.35 * self.spacing[n.order as usize];
        for order in n.order + 1..=3 {
            let a = self.spacing[order as usize];
            let gi = jmath::floor_long(n.x / a);
            let gj = jmath::floor_long(n.z / a);
            for i in gi - 2..=gi + 2 {
                for j in gj - 2..=gj + 2 {
                    let Some(s) = self.segment(m, order, i, j) else {
                        continue;
                    };
                    let lx = jmath::min(n.x, tx) - reach_low;
                    let hx = jmath::max(n.x, tx) + reach_low;
                    let lz = jmath::min(n.z, tz) - reach_low;
                    let hz = jmath::max(n.z, tz) + reach_low;
                    if hx < s.min_x || lx > s.max_x || hz < s.min_z || lz > s.max_z {
                        continue;
                    }
                    for q in 0..=6 {
                        let f = q as f64 / 6.0;
                        let px = n.x + (tx - n.x) * f;
                        let pz = n.z + (tz - n.z) * f;
                        let pr = project(&s, px, pz);
                        let d = (pr[1] - s.wander_at(pr[0])).abs();
                        if d < reach_low + 0.5 * s.width_at(pr[0]) {
                            let score = d + f * self.spacing[n.order as usize];
                            if score < best_score {
                                best_score = score;
                                // The confluence is where the channel crosses the valley axis.
                                best_t = axis_crossing(&s, pr[0]);
                                best_px = channel_x(&s, best_t);
                                best_pz = channel_z(&s, best_t);
                                best_seg = Some(s.clone());
                            }
                        }
                    }
                }
            }
        }
        best_seg.map(|s| Link { kind: CAPTURE, di: 0, dj: 0, tx: best_px, tz: best_pz, target: Some(s), target_t: best_t })
    }

    /// Whether a spring rises at the node.
    pub(crate) fn is_spring(&self, m: &LandscapeModel, n: &Node) -> bool {
        if !self.local(m, n.order, n.i, n.j) {
            return self.base().is_spring(m, n);
        }
        if n.sea {
            return false;
        }
        // No springs on the core of a large massif (M2-8).
        if self.core(m, n.x, n.z) {
            return false;
        }
        // Step TT1: in a Tatra massif only first-order streams rise.
        if n.order > 1 && !self.base_terrain && m.tatra_massif_share(n.x, n.z) > 0.5 {
            return false;
        }
        if n.order > 1 {
            return true;
        }
        let chance = 0.06 + 0.94 * jmath::min(1.0, n.mountains + n.foothills);
        self.noise.unit(n.i, n.j, 31) < chance
    }

    /// Number of springs in the catchment of the same order draining through the node (without gorges).
    pub(crate) fn area(&self, m: &LandscapeModel, n: &Node) -> i32 {
        let k = node_key(n.order, n.i, n.j);
        if let Some(a) = self.areas.get(&k) {
            return a;
        }
        if !self.local(m, n.order, n.i, n.j) {
            return self.base().area(m, n);
        }
        let mut a: i32 = if self.is_spring(m, n) { 1 } else { 0 };
        for di in -1i64..=1 {
            for dj in -1i64..=1 {
                if di == 0 && dj == 0 {
                    continue;
                }
                let o = self.node(m, n.order, n.i.wrapping_add(di), n.j.wrapping_add(dj));
                let l = self.link(m, &o);
                if l.kind == NODE && l.di == n.i && l.dj == n.j {
                    a = a.wrapping_add(self.area(m, &o));
                }
            }
        }
        self.areas.put_limited(k, a, MAP_LIMIT);
        a
    }

    /// Sink lake of the node (or None if the node has an outflow).
    pub(crate) fn sink_lake(&self, m: &LandscapeModel, n: &Node) -> Option<SinkLake> {
        if !self.local(m, n.order, n.i, n.j) {
            return self.base().sink_lake(m, n);
        }
        if self.link(m, n).kind != SINK {
            return None;
        }
        let k = node_key(n.order, n.i, n.j);
        if let Some(l) = self.sink_lakes.get(&k) {
            return Some(l);
        }
        let a = self.spacing[n.order as usize];
        let radius = jmath::clamp(0.12 * a * (1.max(self.area(m, n)) as f64).sqrt(), 25.0 * self.valley_scale, 0.4 * a);
        let mut min = self.land(m, n.x, n.z);
        for q in 0..16 {
            let ang = q as f64 * PI / 8.0;
            // Java Math.cos, Math.sin
            min = jmath::min(min, self.land(m, n.x + 1.3 * radius * ang.cos(), n.z + 1.3 * radius * ang.sin()));
        }
        let level = jmath::floor_int(min).wrapping_sub(1);
        let depth = 2.0 + 8.0 * self.noise.unit(n.i, n.j, 81 + n.order as i64);
        let lake = SinkLake { x: n.x, z: n.z, radius, level, depth, seed: noise::key(n.i, n.j, 90 + n.order as i64) };
        self.sink_lakes.put_limited(k, lake, MAP_LIMIT);
        Some(lake)
    }

    /// Water level at the node, computed upstream from the mouth.
    pub(crate) fn level(&self, m: &LandscapeModel, n: &Node) -> f64 {
        let k = node_key(n.order, n.i, n.j);
        if let Some(v) = self.levels.get(&k) {
            return v;
        }
        if !self.local(m, n.order, n.i, n.j) {
            return self.base().level(m, n);
        }
        let l = self.link(m, n);
        let incision = match n.order {
            3 => 8.0,
            2 => 4.0,
            _ => 2.0,
        };
        let mut max_slope = match n.order {
            3 => 0.004,
            2 => 0.03,
            _ => 0.15,
        };
        let lvl;
        if l.kind == SINK {
            lvl = self.sink_lake(m, n).expect("sink node without a sink lake").level as f64;
        } else if l.kind == SEA && n.sea {
            lvl = 0.0;
        } else {
            let down = if l.kind == SEA {
                0.0
            } else if l.kind == CAPTURE {
                l.target.as_ref().expect("capture without a target").level_at(l.target_t)
            } else {
                self.level(m, &self.node(m, n.order, l.di, l.dj))
            };
            let len = jmath::hypot(l.tx - n.x, l.tz - n.z);
            // Lowest terrain on the way to the target: a watercourse cannot flow above a depression.
            let mut path_land = n.land;
            // Step TT1: the largest Tatra weight on the way, and the bound of a level falling linearly to the target.
            let mut tw = if self.base_terrain { 0.0 } else { m.tatra_weight(n.x, n.z) };
            let mut linear = n.land - incision;
            for q in 1..=7 {
                let f = q as f64 / 8.0;
                let px = n.x + (l.tx - n.x) * f;
                let pz = n.z + (l.tz - n.z) * f;
                let h = self.land(m, px, pz);
                path_land = jmath::min(path_land, h);
                if !self.base_terrain {
                    tw = jmath::max(tw, m.tatra_weight(px, pz));
                    linear = jmath::min(linear, (h - incision - down * f) / (1.0 - f));
                }
            }
            if !self.base_terrain {
                tw = jmath::max(tw, m.tatra_weight(l.tx, l.tz));
            }
            if tw > 0.0 {
                // The level falls along the way instead of taking the lowest point of the whole way.
                max_slope += (TATRA_MAX_SLOPE - max_slope) * tw;
                path_land = linear + incision;
            }
            lvl = jmath::max(down + 1e-4 * len + 0.01, jmath::min(path_land - incision, down + max_slope * len));
        }
        self.levels.put_limited(k, lvl, MAP_LIMIT);
        lvl
    }

    pub(crate) fn width(&self, m: &LandscapeModel, n: &Node) -> f64 {
        let base = match n.order {
            3 => 12.0,
            2 => 4.0,
            _ => 1.5,
        };
        jmath::clamp(base * (1.max(self.area(m, n)) as f64).sqrt() * self.chan, 1.5, 400.0)
    }

    /// Whether `mn` is the main tributary (with the largest catchment) of node `d`.
    fn is_main_upstream(&self, m: &LandscapeModel, mn: &Node, d: &Node) -> bool {
        let mut best: i32 = -1;
        let mut bi = 0i64;
        let mut bj = 0i64;
        for di in -1i64..=1 {
            for dj in -1i64..=1 {
                if di == 0 && dj == 0 {
                    continue;
                }
                let u = self.node(m, d.order, d.i.wrapping_add(di), d.j.wrapping_add(dj));
                let ul = self.link(m, &u);
                if ul.kind == NODE && ul.di == d.i && ul.dj == d.j {
                    let a = self.area(m, &u);
                    if a > best {
                        best = a;
                        bi = u.i;
                        bj = u.j;
                    }
                }
            }
        }
        best >= 0 && bi == mn.i && bj == mn.j
    }

    /// Outflow direction from the node, smoothed with the inflow direction of the main tributary.
    fn tangent(&self, m: &LandscapeModel, n: &Node) -> [f64; 2] {
        let l = self.link(m, n);
        let mut ox = l.tx - n.x;
        let mut oz = l.tz - n.z;
        let ol = jmath::hypot(ox, oz);
        if ol < 1e-9 {
            return [1.0, 0.0];
        }
        ox /= ol;
        oz /= ol;
        let mut main: Option<Node> = None;
        let mut main_area = 0;
        for di in -1i64..=1 {
            for dj in -1i64..=1 {
                if di == 0 && dj == 0 {
                    continue;
                }
                let o = self.node(m, n.order, n.i.wrapping_add(di), n.j.wrapping_add(dj));
                let ml = self.link(m, &o);
                if ml.kind == NODE && ml.di == n.i && ml.dj == n.j {
                    let a = self.area(m, &o);
                    if a > main_area {
                        main_area = a;
                        main = Some(o);
                    }
                }
            }
        }
        if let Some(mn) = main {
            let ix = n.x - mn.x;
            let iz = n.z - mn.z;
            let il = jmath::hypot(ix, iz);
            ox += ix / il;
            oz += iz / il;
            let s = jmath::hypot(ox, oz);
            if s > 1e-9 {
                ox /= s;
                oz /= s;
            }
        }
        [ox, oz]
    }

    // ------------------------------------------------------------------ segments

    /// Segment flowing out of the node, or None (sea node, sink node or no springs in the catchment).
    pub(crate) fn segment(&self, m: &LandscapeModel, order: i32, i: i64, j: i64) -> Option<Arc<Segment>> {
        let k = node_key(order, i, j);
        if let Some(s) = self.segments.get(&k) {
            return s;
        }
        if !self.local(m, order, i, j) {
            return self.base().segment(m, order, i, j);
        }
        let n = self.node(m, order, i, j);
        let l = self.link(m, &n);
        let s = if !n.sea && l.kind != SINK && self.area(m, &n) > 0 { Some(Arc::new(self.build(m, &n, &l))) } else { None };
        self.segments.put_limited(k, s.clone(), MAP_LIMIT);
        s
    }

    fn build(&self, m: &LandscapeModel, n: &Node, l: &Link) -> Segment {
        let ord = n.order as usize;
        let mut x1 = l.tx;
        let mut z1 = l.tz;
        let mut len = jmath::max(1.0, jmath::hypot(x1 - n.x, z1 - n.z));
        let t0 = self.tangent(m, n);
        let down0 = if l.kind == NODE { Some(self.node(m, n.order, l.di, l.dj)) } else { None };
        // A segment ending in a sink lake near a large massif (M2-8) arrives along its chord.
        let sink_end = match &down0 {
            Some(d0) => {
                self.link(m, d0).kind == SINK
                    && m.river_core_near(
                        jmath::min(n.x, d0.x) - self.spacing[ord],
                        jmath::min(n.z, d0.z) - self.spacing[ord],
                        jmath::max(n.x, d0.x) + self.spacing[ord],
                        jmath::max(n.z, d0.z) + self.spacing[ord],
                        self.base_terrain,
                    )
            }
            None => false,
        };
        let mut t1 = match &down0 {
            Some(d0) if !sink_end => self.tangent(m, d0),
            _ => [(x1 - n.x) / len, (z1 - n.z) / len],
        };
        let level0 = self.level(m, n);
        let width0 = self.width(m, n);
        let level1;
        let width1;
        if l.kind == NODE && !self.is_main_upstream(m, n, &self.node(m, n.order, l.di, l.dj)) {
            // A side tributary joins the channel below the node, at a place depending on the node.
            let d = self.node(m, n.order, l.di, l.dj);
            if let Some(down) = self.segment(m, n.order, d.i, d.j) {
                let tj = axis_crossing(&down, 0.1 + 0.3 * self.noise.unit(n.i, n.j, 91 + n.order as i64));
                x1 = channel_x(&down, tj);
                z1 = channel_z(&down, tj);
                len = jmath::max(1.0, jmath::hypot(x1 - n.x, z1 - n.z));
                let dl = jmath::max(1e-9, jmath::hypot(down.dx(tj), down.dz(tj)));
                let ex = (x1 - n.x) / len + down.dx(tj) / dl;
                let ez = (z1 - n.z) / len + down.dz(tj) / dl;
                let el = jmath::max(1e-9, jmath::hypot(ex, ez));
                t1 = [ex / el, ez / el];
                level1 = jmath::min(self.level(m, &d), down.level_at(tj));
            } else {
                level1 = self.level(m, &d);
            }
            width1 = width0;
        } else if l.kind == NODE {
            let d = self.node(m, n.order, l.di, l.dj);
            level1 = self.level(m, &d);
            width1 = self.width(m, &d);
        } else if l.kind == CAPTURE {
            level1 = l.target.as_ref().expect("capture without a target").level_at(l.target_t);
            width1 = width0;
        } else {
            level1 = 0.0;
            width1 = width0 * 1.3;
        }
        let r1 = self.noise.unit(n.i, n.j, 41 + n.order as i64) * 2.0 - 1.0;
        let r2 = self.noise.unit(n.i, n.j, 51 + n.order as i64) * 2.0 - 1.0;
        let wander1 = 0.12 * len * r1;
        let wander2 = 0.05 * len * r2;
        // Meanders: wavelength about 11 channel widths; large amplitude when the gradient is small.
        let w = 0.5 * (width0 + width1);
        let slope = jmath::max(0.0, level0 - level1) / len;
        // Gradient converted to realistic scale.
        let s_eff = slope * self.spacing[ord] / BASE_SPACING[ord];
        let sinuosity = 1.02
            + 1.0 * (1.0 - smoothstep(0.0002, 0.003, s_eff)) * (0.8 + 0.4 * self.noise.unit(n.i, n.j, 61 + n.order as i64));
        let theta = meander::theta_for_sinuosity(sinuosity);
        let lambda = 11.0 * jmath::max(w, 2.0);
        let phase = self.noise.unit(n.i, n.j, 71 + n.order as i64) * 1_000.0;
        let source = self.area(m, n) == 1 && self.is_spring(m, n);
        // Length (m) over which the channel near the source grows from zero to full width.
        let head_fade = if source { 400.0 * self.valley_scale } else { 0.0 };
        let mut s = Segment::new(n.order, n.x, n.z, x1, z1, t0, t1, level0, level1, width0, width1, wander1, wander2,
            theta, lambda, phase, head_fade, source, self.noise);
        s.gradient = jmath::max(0.0, level0 - level1) / s.len * self.spacing[ord] / BASE_SPACING[ord];
        let main_down = l.kind == NODE && self.is_main_upstream(m, n, &self.node(m, n.order, l.di, l.dj));
        if main_down {
            // G2: the meander belt passes into the belt of the next segment of the same watercourse before the node.
            if let Some(down) = self.segment(m, n.order, l.di, l.dj) {
                s.amp_end = down.amp;
                s.amp_blend = jmath::min(0.5, (3.0 * (down.amp - s.amp).abs() + 2.0 * s.lambda) / s.len);
            }
        }
        // G3: funnel only at the mouths of side tributaries and captures.
        s.mouth = !main_down && l.kind != SEA;
        // Bounding box of influence from the actual curve, enlarged by the meanders, valley floor and slopes.
        let mut min_x = f64::MAX;
        let mut max_x = -f64::MAX;
        let mut min_z = f64::MAX;
        let mut max_z = -f64::MAX;
        for q in 0..=24 {
            let t = q as f64 / 24.0;
            min_x = jmath::min(min_x, s.px(t));
            max_x = jmath::max(max_x, s.px(t));
            min_z = jmath::min(min_z, s.pz(t));
            max_z = jmath::max(max_z, s.pz(t));
        }
        let mut dev = 0.0;
        for q in 0..=24 {
            dev = jmath::max(dev, s.chord_distance(s.px(q as f64 / 24.0), s.pz(q as f64 / 24.0)));
        }
        // K4.9: 2.2 more amplitudes keep the frame from relying on the slack of maxWall.
        let reach = s.max_lateral()
            + 2.2 * jmath::max(s.amp, s.amp_end)
            + self.floor_half_max(jmath::max(width0, width1))
            + self.max_wall()
            + jmath::max(width0, width1);
        s.chord_deviation = dev;
        s.reach = reach;
        // K4c sweep cut: per node the curve point, tangent and speed; per block the bounds from dense samples.
        let mut nodes = vec![0f32; SWEEP_STRIDE * (SWEEP_NODES + 1)];
        for k in 0..=SWEEP_NODES {
            let t = k as f64 / SWEEP_NODES as f64;
            let tx = s.dx(t);
            let tz = s.dz(t);
            let tl = jmath::max(1e-9, (tx * tx + tz * tz).sqrt());
            let i = SWEEP_STRIDE * k;
            nodes[i] = (s.px(t) - s.x0) as f32;
            nodes[i + 1] = (s.pz(t) - s.z0) as f32;
            nodes[i + 2] = (tx / tl) as f32;
            nodes[i + 3] = (tz / tl) as f32;
            nodes[i + 4] = tl as f32;
        }
        // The bend at the dense samples t = j / (SWEEP_NODES · SWEEP_BOUND_SAMPLES), shared by the bounds below.
        let dense = SWEEP_NODES * SWEEP_BOUND_SAMPLES;
        let mut wanders = vec![0.0f64; dense + 1];
        for (j, wa) in wanders.iter_mut().enumerate() {
            *wa = s.wander_at(j as f64 / dense as f64);
        }
        let blocks = SWEEP_NODES / SWEEP_BLOCK;
        let mut block_sag = vec![0f32; blocks];
        let mut wander_max = 0.0;
        for c in 0..blocks {
            let i0 = SWEEP_STRIDE * c * SWEEP_BLOCK;
            let i1 = SWEEP_STRIDE * (c + 1) * SWEEP_BLOCK;
            // Java: float - float.
            let ex = (nodes[i1] - nodes[i0]) as f64;
            let ez = (nodes[i1 + 1] - nodes[i0 + 1]) as f64;
            let l2 = jmath::max(1e-12, ex * ex + ez * ez);
            let mut sag = 0.0;
            let mut wm = 0.0;
            let samples = SWEEP_BLOCK * SWEEP_BOUND_SAMPLES;
            for q in 0..=samples {
                let t = ((c * SWEEP_BLOCK) as f64 + q as f64 / SWEEP_BOUND_SAMPLES as f64) / SWEEP_NODES as f64;
                let px = s.px(t) - s.x0 - nodes[i0] as f64;
                let pz = s.pz(t) - s.z0 - nodes[i0 + 1] as f64;
                let u = jmath::clamp((px * ex + pz * ez) / l2, 0.0, 1.0);
                let dx = px - u * ex;
                let dz = pz - u * ez;
                sag = jmath::max(sag, (dx * dx + dz * dz).sqrt());
                wm = jmath::max(wm, wanders[c * samples + q].abs());
            }
            // Margins for the curve and the bend between the samples (1/128 of the segment apart).
            let spacing = s.len / (SWEEP_NODES * SWEEP_BOUND_SAMPLES) as f64;
            block_sag[c] = (1.02 * sag + 0.05 * spacing + 0.01) as f32;
            wander_max = jmath::max(wander_max, 1.05 * wm + 0.05 * spacing + 1.0);
        }
        // K4c: range of the bend per interval of t (dense samples, with the same margin).
        let mut wander_range = vec![0f32; 2 * SWEEP_WANDER_BINS];
        let per_bin = dense / SWEEP_WANDER_BINS;
        let bin_margin = 0.05 * s.len / dense as f64 + 1.0;
        for c in 0..SWEEP_WANDER_BINS {
            let mut lo = f64::MAX;
            let mut hi = -f64::MAX;
            for q in 0..=per_bin {
                let wa = wanders[c * per_bin + q];
                lo = jmath::min(lo, wa);
                hi = jmath::max(hi, wa);
            }
            let grow = 0.05 * (hi - lo) + bin_margin;
            wander_range[2 * c] = (lo - grow) as f32;
            wander_range[2 * c + 1] = (hi + grow) as f32;
        }
        s.sweep_nodes = nodes;
        s.sweep_block_sag = block_sag;
        s.sweep_wander_max = wander_max;
        s.sweep_wander_range = wander_range;
        s.min_x = min_x - reach;
        s.max_x = max_x + reach;
        s.min_z = min_z - reach;
        s.max_z = max_z + reach;
        s
    }

    // ------------------------------------------------------------------ column query

    /// Candidates of the tile containing (x, z), in the fixed order of the tile list.
    fn candidates(&self, m: &LandscapeModel, x: f64, z: f64) -> Arc<Tile> {
        let tx = jmath::floor_long(x / self.tile_size);
        let tz = jmath::floor_long(z / self.tile_size);
        self.tiles.get(tx, tz, || self.build_tile(m, tx, tz))
    }

    fn build_tile(&self, m: &LandscapeModel, tx: i64, tz: i64) -> Tile {
        let ts = self.tile_size;
        let lx = tx as f64 * ts;
        let lz = tz as f64 * ts;
        let hx = lx + ts;
        let hz = lz + ts;
        let ring = LAKE_RING * self.valley_scale;
        let mut segments = Vec::new();
        let mut lakes = Vec::new();
        self.tile_radius_nodes(lx, lz, |order, i, j| {
            let nc = self.node_candidates.get(i, j.wrapping_mul(4).wrapping_add(order as i64), || NodeCandidates {
                segment: self.segment(m, order, i, j),
                lake: self.sink_lake(m, &self.node(m, order, i, j)),
            });
            if let Some(s) = &nc.segment {
                if !(hx < s.min_x || lx > s.max_x || hz < s.min_z || lz > s.max_z) {
                    segments.push(s.clone());
                }
            }
            // The M1 filter (lake.radius * 1.6 + tile) widened by the habitat ring.
            if let Some(lake) = nc.lake {
                if (lake.x - (lx + ts / 2.0)).abs() < lake.radius * 1.6 + ring + ts
                    && (lake.z - (lz + ts / 2.0)).abs() < lake.radius * 1.6 + ring + ts
                {
                    lakes.push(lake);
                }
            }
        });
        Tile { segments: Arc::new(segments), lakes }
    }

    /// Visits the grid nodes within `tile_radius` of the tile with the corner (lx, lz), in the fixed order of the tile
    /// list (order 3 to 1, then i and j).
    fn tile_radius_nodes(&self, lx: f64, lz: f64, mut v: impl FnMut(i32, i64, i64)) {
        for order in (1..=3).rev() {
            let a = self.spacing[order as usize];
            let gi = jmath::floor_long((lx + self.tile_size / 2.0) / a);
            let gj = jmath::floor_long((lz + self.tile_size / 2.0) / a);
            let r = self.tile_radius(order) as i64;
            for i in gi - r..=gi + r {
                for j in gj - r..=gj + r {
                    v(order, i, j);
                }
            }
        }
    }

    /// Radius (in grid cells of the order) around the tile center within which `candidates` looks for segments.
    fn tile_radius(&self, order: i32) -> i32 {
        let a = self.spacing[order as usize];
        7.min(jmath::ceil_int((4.5 * a + self.max_wall() + 600.0 * self.valley_scale) / a).wrapping_add(1))
    }

    /// Influence of the watercourses on a column (the package-visible Java `query`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn query(&self, m: &LandscapeModel, x: f64, z: f64, terrain: f64, lowland: f64, foothills: f64,
        mountains: f64) -> RiverHit {
        let c = self.candidates(m, x, z);
        self.query_impl(m, x, z, terrain, lowland, foothills, mountains, &c.lakes, &c.segments, true, true, true)
    }

    /// Review of K5: the smallest of |p − center| − 1.2 R over the sink lakes of the nodes around the tile of (x, z).
    pub(crate) fn sink_lake_clearance(&self, m: &LandscapeModel, x: f64, z: f64) -> f64 {
        let lx = (x / self.tile_size).floor() * self.tile_size;
        let lz = (z / self.tile_size).floor() * self.tile_size;
        let mut min = f64::INFINITY;
        self.tile_radius_nodes(lx, lz, |order, i, j| {
            if let Some(lake) = self.sink_lake(m, &self.node(m, order, i, j)) {
                min = jmath::min(min, jmath::hypot(x - lake.x, z - lake.z) - 1.2 * lake.radius);
            }
        });
        min
    }

    /// Whether the lake passes the M1 candidate filter for the tile centered at (cx, cz).
    fn near_tile(&self, lake: &SinkLake, cx: f64, cz: f64) -> bool {
        (lake.x - cx).abs() < lake.radius * 1.6 + self.tile_size && (lake.z - cz).abs() < lake.radius * 1.6 + self.tile_size
    }

    /// K5.5: distance from the shore of a sink lake at the offset (dx, dz) from its center, negative inside.
    fn sink_lake_shore(&self, lake: &SinkLake, dx: f64, dz: f64) -> f64 {
        let d = (dx * dx + dz * dz).sqrt();
        let r = lake.radius;
        let ca = if d > 1e-9 { dx / d } else { 1.0 };
        let sa = if d > 1e-9 { dz / d } else { 0.0 };
        let off = 1_000.0 * self.noise.unit(lake.seed, 0, 92);
        let n = &self.noise;
        let lobes = 0.75 * n.sample(off + 1.1 * ca, 1.1 * sa - off)
            + 0.35 * n.sample(2.3 * ca - off, off + 2.3 * sa)
            + 0.2 * n.sample(4.6 * ca + off, off - 4.6 * sa);
        d - r * (1.0 + 0.2 * jmath::clamp(lobes, -1.0, 1.0) * smoothstep(0.0, 0.5 * r, d))
    }

    /// The private Java `query(..., c, segments, cull, sweep, prune)`.
    #[allow(clippy::too_many_arguments)]
    fn query_impl(&self, m: &LandscapeModel, x: f64, z: f64, terrain: f64, lowland: f64, foothills: f64,
        mountains: f64, lakes: &[SinkLake], segments: &[Arc<Segment>], cull: bool, sweep: bool, prune: bool) -> RiverHit {
        let vs = self.valley_scale;
        let fp_factor = 5.0 * lowland + 1.5 * foothills + 0.3 * mountains;
        let fp_base = (40.0 * lowland + 10.0 * foothills + 2.0 * mountains) * vs;
        // Largest steepness of the valley sides (tangent) before the terrain returns to the original relief.
        let mut max_slope = (0.12 * lowland + 0.35 * foothills + 0.7 * mountains) * self.wall_scale;
        max_slope = jmath::max(max_slope, 0.05);

        let mut result = terrain;
        let mut bank = f64::NEG_INFINITY;
        let belt_k = meander_belt_factor(lowland);
        // Dominant valley (F1): index into `segments`.
        let mut best: Option<usize> = None;
        let mut best_key = f64::NEG_INFINITY;
        let mut vw_max = 0.0;
        let mut u_min = f64::INFINITY;
        let mut in_funnel = false;
        let tau = F1_TAU * vs;
        let soft_band = F1_SOFT_BAND * tau;
        let mut sum_w = 0.0;
        let mut sum_fh = 0.0;
        let mut sum_sl = 0.0;
        let mut best_floor_half = 0.0;
        let mut best_floor_dist = 0.0;
        let mut best_t = 0.0;
        let mut best_lat = 0.0;
        let mut best_fade = 1.0;
        let mut key2 = f64::NEG_INFINITY;
        let mut seg2: Option<usize> = None;
        let mut key3 = f64::NEG_INFINITY;
        let mut water = NO_WATER;
        let mut channel_bottom = 0.0;
        // Nearby channels: {half-width, distance, level, depth, own}; evaluated after cutting the valleys.
        let mut channel_count = 0usize;
        let mut ch_half = [0.0f64; 8];
        let mut ch_dist = [0.0f64; 8];
        let mut ch_level = [0.0f64; 8];
        let mut ch_depth = [0.0f64; 8];
        let mut ch_own = [0.0f64; 8];
        let mut sc = Scratch::new();
        // Nearest channel among all segments in range (habitat fields).
        let mut near_dist = f64::INFINITY;
        let mut near_seg: Option<usize> = None;
        let mut near_width = f64::NAN;
        let mut near_level = f64::NAN;
        let mut near_t = 0.0;
        let mut near_lat = 0.0;
        // F2 candidates (Java `Scratch.floor`), FLOOR_STRIDE values each.
        let mut floor_buf: Vec<f64> = Vec::with_capacity(FLOOR_CANDIDATES * FLOOR_STRIDE);
        let mut edge = f64::NAN;
        let mut mask_acc = 0.0;
        let mut floor_offset = f64::NAN;
        let mut floor_fine = 0.0;
        let mut floor_gap = f64::INFINITY;
        let mut floor_edge_gap = f64::INFINITY;

        for (index, s) in segments.iter().enumerate() {
            let s: &Segment = s;
            if cull && !in_frame(s, x, z) {
                continue;
            }
            if edge.is_nan() {
                edge = 1.0 + EDGE_AMPLITUDE * self.edge_noise(x, z);
            }
            let pr = project_channel(s, x, z, &mut sc);
            let t = pr[0];
            let d = pr[1];
            let w = s.width_at(t);
            let level = s.level_at(t);
            let sl = s.gradient;
            floor_buf.extend_from_slice(&[pr[5] - 0.5 * w, w, level, s.order as f64, sl, index as f64]);
            // The d field from the continuous distance (pr[5]); the terrain still from pr[1], as in M1.
            if pr[5] - 0.5 * w < near_dist {
                near_dist = pr[5] - 0.5 * w;
                near_seg = Some(index);
                near_width = w;
                near_level = level;
                near_t = pr[6];
                near_lat = pr[7];
            }
            let base = (fp_factor * w + fp_base) * edge;
            let floor_half = w / 2.0 + self.floor_margin(s, t, base);
            // G3: the floor of the terrain with the mouth funnel.
            let terrain_half = floor_half + self.funnel_widening(s, t, base);
            let arm_fd = pr[2] - w / 2.0 - self.floor_belt(s, t, belt_k, edge, base);
            let floor_dist = jmath::max(0.0, arm_fd);
            let from_source = t * s.len;
            let fade = if s.head_fade > 0.0 { smoothstep(0.0, s.head_fade, from_source) } else { 1.0 };
            if floor_offset.is_nan() {
                floor_offset = self.floor_offset(x, z, lowland, &mut sc);
                floor_fine = sc.floor_fine;
            }
            let mut floor = level + floor_offset;
            let wall = jmath::clamp((terrain - floor) / max_slope, 20.0 * vs, self.max_wall());
            let mut rise = f64::INFINITY;
            if s.source {
                // Valley head (A5): the floor rises upstream at most at half the steepness of the sides.
                rise = head_rise(s, t, pr[2], w / 2.0 + base);
                floor = jmath::max(floor, terrain - 0.5 * max_slope * rise);
            }
            let mask = 1.0 - smoothstep(terrain_half, terrain_half + wall, floor_dist);
            floor_gap = jmath::min(floor_gap, floor_dist - terrain_half - 0.5 * wall);
            floor_edge_gap = jmath::min(floor_edge_gap, floor_dist - terrain_half);
            let mut own = if mask > 0.0 { lerp(mask, terrain, floor) } else { terrain };
            // K4b/K4c (D4, D4a): the cut is at least the sweep cut minus SWEEP_TOLERANCE.
            let arms_cut = jmath::max(0.0, terrain - own);
            let limit = jmath::max(arms_cut, terrain - result - SMOOTH_MIN_RADIUS) + SWEEP_TOLERANCE;
            let single = prune && sc.arms == 1 && s.level1 <= s.level0 && s.width1 >= s.width0;
            let deeper = if sweep {
                self.sweep_cut(s, x, z, terrain, floor_offset, fp_factor, fp_base, edge, belt_k, max_slope, pr[8],
                    if single { arm_fd } else { f64::NAN }, rise, limit, &sc)
                    - SWEEP_TOLERANCE
                    - arms_cut
            } else {
                0.0
            };
            if deeper > 0.0 {
                own -= deeper;
            }
            // G5: rounded junctions of the sides of two valleys.
            let mut ka = SMOOTH_MIN_RADIUS * jmath::min(1.0, 2.0 * jmath::min(mask, mask_acc) * (1.0 - mask * mask_acc));
            if ka > 0.0 {
                ka = jmath::min(ka, 4.0 * jmath::max(0.0, jmath::min(result, own) - (jmath::max(level, 0.0) + 0.3)));
            }
            result = smooth_min(result, own, ka);
            mask_acc = jmath::max(mask_acc, mask);
            // F1. A dry valley head (fade ≤ 0.5) never wins against a floor (f1Key).
            let key = f1_key(floor_half, floor_dist, fade, vs);
            if floor_dist < terrain_half + 200.0 * vs {
                if floor_dist < floor_half + 200.0 * vs {
                    vw_max = jmath::max(vw_max, (1.0 - smoothstep(floor_half, floor_half + 200.0 * vs, floor_dist)) * fade);
                }
                if floor_dist < terrain_half && fade > 0.5 {
                    u_min = jmath::min(u_min, floor_dist / terrain_half);
                    in_funnel |= floor_dist >= floor_half;
                }
            }
            // Soft maximum only within softBand of the deepest valley so far.
            if key > best_key - soft_band {
                if key > best_key {
                    // Java Math.exp
                    let r = if sum_w > 0.0 && key < best_key + soft_band { ((best_key - key) / tau).exp() } else { 0.0 };
                    sum_w *= r;
                    sum_fh *= r;
                    sum_sl *= r;
                }
                // Java Math.exp
                let wgt = if key >= best_key { 1.0 } else { ((key - best_key) / tau).exp() };
                sum_w += wgt;
                sum_fh += wgt * terrain_half;
                sum_sl += wgt * sl;
            }
            // Ties: the wider floor, then the earlier segment of the tile list.
            if key > best_key || key == best_key && floor_half > best_floor_half {
                key3 = key2;
                key2 = best_key;
                seg2 = best;
                best_key = key;
                best = Some(index);
                best_floor_half = floor_half;
                best_floor_dist = floor_dist;
                best_t = pr[3];
                best_lat = pr[4];
                best_fade = fade;
            } else if key > key2 {
                key3 = key2;
                key2 = key;
                seg2 = Some(index);
            } else if key > key3 {
                key3 = key;
            }
            // Channel (evaluated after the loop, when the terrain after cutting all valleys is known).
            let half = 0.5 * w * fade;
            if half > 0.3 && d < half + 12.0 && channel_count < ch_half.len() {
                ch_half[channel_count] = half;
                ch_dist[channel_count] = d;
                ch_level[channel_count] = level;
                ch_depth[channel_count] = (1.0 + jmath::min(7.0, 0.02 * w)) * fade;
                ch_own[channel_count] = own;
                channel_count += 1;
            }
        }
        // A watercourse entering the deeper valley of another descends along that valley's side (rapids).
        for q in 0..channel_count {
            let mut level = ch_level[q];
            let mut cascade = result < level + 1.0 && result < ch_own[q] - 0.5;
            // Step TT1 (stage 2): in a Tatra complex the water descends to the ground as a cascade.
            if !cascade && self.base.is_some() && result < level + 1.0 && m.tatra_weight(x, z) > 0.0 {
                cascade = true;
            }
            if cascade {
                level = jmath::min(level, jmath::max(result - 2.5, 0.0));
            }
            let lvl = jmath::floor_int(level);
            // A channel only where the valley has already come down close to the water level.
            if !cascade && result - lvl as f64 > 3.0 && result - level > FLOOR_OFFSET_MAX + 0.05 {
                continue;
            }
            if ch_dist[q] < ch_half[q] {
                // The bottom is measured from the rounded water level, so every channel column has water.
                let bottom = lvl as f64 - 0.3 - ch_depth[q] * (1.0 - ch_dist[q] / ch_half[q]).sqrt();
                if water == NO_WATER || lvl < water {
                    water = lvl;
                    channel_bottom = bottom;
                }
            } else {
                bank = jmath::max(bank, lvl as f64 + 1.0);
            }
        }

        // Sink lakes: terrain from the lakes of the M1 filter, the habitat ring from all candidates.
        let mut lake_level = NO_WATER;
        let mut lake_shore = f64::INFINITY;
        let mut lake_depth = 0.0;
        let mut lake_id = 0i64;
        let mut lake_radius = f64::NAN;
        let mut ring_shore = f64::INFINITY;
        let mut ring_level = NO_WATER;
        let mut ring_id = 0i64;
        let mut ring_radius = f64::NAN;
        let tcx = ((x / self.tile_size).floor() + 0.5) * self.tile_size;
        let tcz = ((z / self.tile_size).floor() + 0.5) * self.tile_size;
        let ring_max = LAKE_RING * vs;
        let lake_gap_max = LAKE_GAP_MAX * vs;
        let mut lake_gap = lake_gap_max;
        for lake in lakes {
            let terrain_lake = self.near_tile(lake, tcx, tcz);
            if !terrain_lake {
                // A lake from the habitat ring only: skip the noise beyond the ring width (and the lake gap).
                let ex = x - lake.x;
                let ez = z - lake.z;
                let reach = jmath::max(ring_max, lake_gap_max) + 1.3 * lake.radius;
                if ex * ex + ez * ez > 1.000001 * reach * reach {
                    continue;
                }
            }
            let shore = self.sink_lake_shore(lake, x - lake.x, z - lake.z);
            lake_gap = jmath::min(lake_gap, shore);
            if shore < ring_shore {
                ring_shore = shore;
                ring_level = lake.level;
                ring_id = lake.seed;
                ring_radius = lake.radius;
            }
            if shore < lake_shore && terrain_lake {
                lake_shore = shore;
                lake_level = lake.level;
                lake_depth = lake.depth;
                lake_id = lake.seed;
                lake_radius = lake.radius;
            }
        }
        if ring_shore > ring_max {
            ring_shore = f64::INFINITY;
            ring_level = NO_WATER;
            ring_id = 0;
            ring_radius = f64::NAN;
        }

        let Some(best_i) = best else {
            return RiverHit {
                order: 0,
                terrain: result,
                valley_weight: 0.0,
                in_floor: false,
                water_level: NO_WATER,
                channel_bottom: 0.0,
                bank_level: bank,
                source: false,
                oxbow_level: NO_WATER,
                oxbow_depth: 0.0,
                lake_level,
                lake_shore,
                lake_depth,
                lake_id,
                lake_radius,
                channel_dist: f64::INFINITY,
                channel_width: f64::NAN,
                channel_level: f64::NAN,
                floor_u: f64::NAN,
                floor_half: f64::NAN,
                slope: f64::NAN,
                convex_bank: false,
                oxbow_shore: f64::INFINITY,
                oxbow_mirror: NO_WATER,
                oxbow_id: 0,
                oxbow_width: f64::NAN,
                ring_shore,
                ring_level,
                ring_id,
                ring_radius,
                floor_channel_dist: f64::INFINITY,
                floor_channel_width: f64::NAN,
                floor_channel_level: f64::NAN,
                floor_channel_gradient: f64::NAN,
                floor_gap,
                floor_edge_gap,
                lake_gap,
                soft_channel_level: f64::NAN,
                floor_fine: 0.0,
            };
        };
        let best_s: &Segment = &segments[best_i];
        // In the floor of some valley exactly when in the floor of the dominant one, or in a mouth funnel (G3).
        let in_floor = best_floor_dist < best_floor_half && best_fade > 0.5 || in_funnel;
        let valley_weight = vw_max;
        let mut oxbow_level = NO_WATER;
        let mut oxbow_depth = 0.0;
        let mut oxbow_shore = f64::INFINITY;
        let mut oxbow_mirror = NO_WATER;
        let mut oxbow_id = 0i64;
        let mut oxbow_width = f64::NAN;
        // K5.1: the gradient of the soft maximum instead of the gradient of the dominant segment.
        let soft_slope = sum_sl / sum_w;
        if in_floor && water == NO_WATER && bank == f64::NEG_INFINITY && lowland > 0.6 && soft_slope < OXBOW_MAX_SLOPE {
            // The margin of the dominant valley over its nearest rival that is not its own continuation across a node.
            let rival = match seg2 {
                Some(i2) if continues(best_s, &segments[i2]) => key3,
                _ => key2,
            };
            let ox = self.oxbow(best_s, best_t, best_lat, x, z, best_floor_half - best_floor_dist, lowland, terrain,
                result, best_key - rival, soft_slope, segments, &floor_buf, &mut sc);
            if let Some(ox) = ox {
                if ox.inside {
                    oxbow_depth = ox.depth;
                    oxbow_level = ox.level;
                }
                oxbow_shore = ox.shore;
                oxbow_mirror = ox.level;
                oxbow_id = ox.id;
                oxbow_width = ox.width;
            }
        }
        // Convex bank only near the channel, in the belt of point bars and willow scrub.
        let convex = near_dist <= jmath::max(near_width, 15.0 * vs)
            && near_seg.is_some_and(|i| segments[i].convex_bank(near_t, near_lat, near_width >= 6.0 * self.chan));
        // Channel of the dominant valley (F2): ties go to the earlier segment of the tile list.
        let mut floor_channel_dist = f64::INFINITY;
        let mut floor_channel_width = f64::NAN;
        let mut floor_channel_level = f64::NAN;
        let mut floor_channel_gradient = f64::NAN;
        let min_width = 0.5 * best_s.width_at(best_t);
        let f = &floor_buf;
        // Step H (G3): the soft channel level.
        let soft_range =
            jmath::min(SOFT_LEVEL_RATIO * jmath::max(0.0, near_dist) + SOFT_LEVEL_BASE * vs, SOFT_LEVEL_MAX * vs);
        let soft_end = near_dist + soft_range;
        let soft_inv = 1.0 / soft_range;
        let mut soft_sum = 0.0;
        let mut soft_weight = 0.0;
        let best_order = best_s.order as f64;
        for q in (0..f.len()).step_by(FLOOR_STRIDE) {
            if f[q + 3] == best_order && f[q + 1] >= min_width && f[q] < floor_channel_dist {
                floor_channel_dist = f[q];
                floor_channel_width = f[q + 1];
                floor_channel_level = f[q + 2];
                floor_channel_gradient = f[q + 4] * 1_000.0;
            }
            if f[q] < soft_end {
                let a = (soft_end - f[q]) * soft_inv;
                let above = result - f[q + 2];
                let wet = if above <= SOFT_LEVEL_DRY_FROM {
                    1.0
                } else {
                    SOFT_LEVEL_DRY_WEIGHT
                        + (1.0 - SOFT_LEVEL_DRY_WEIGHT) * (1.0 - smoothstep(SOFT_LEVEL_DRY_FROM, SOFT_LEVEL_DRY_TO, above))
                };
                let weight = a * a * wet;
                soft_sum += weight * f[q + 2];
                soft_weight += weight;
            }
        }
        let soft_channel_level = if soft_weight > 0.0 { soft_sum / soft_weight } else { near_level };
        RiverHit {
            order: best_s.order,
            terrain: result,
            valley_weight,
            in_floor,
            water_level: water,
            channel_bottom,
            bank_level: bank,
            source: best_s.source && best_t < 0.5,
            oxbow_level,
            oxbow_depth,
            lake_level,
            lake_shore,
            lake_depth,
            lake_id,
            lake_radius,
            channel_dist: near_dist,
            channel_width: near_width,
            channel_level: near_level,
            floor_u: if in_floor { u_min } else { f64::NAN },
            floor_half: sum_fh / sum_w,
            slope: sum_sl / sum_w * 1_000.0,
            convex_bank: convex,
            oxbow_shore,
            oxbow_mirror,
            oxbow_id,
            oxbow_width,
            ring_shore,
            ring_level,
            ring_id,
            ring_radius,
            floor_channel_dist,
            floor_channel_width,
            floor_channel_level,
            floor_channel_gradient,
            floor_gap,
            floor_edge_gap,
            lake_gap,
            soft_channel_level,
            floor_fine: floor_fine * mask_acc,
        }
    }

    /// K5.1: oxbow lake, a cut-off meander loop, in the column or in the 40 m·k ring around it (`oxbow`).
    #[allow(clippy::too_many_arguments)]
    fn oxbow(&self, s: &Segment, t: f64, lat: f64, x: f64, z: f64, floor_room: f64, lowland: f64, terrain: f64,
        floor: f64, margin: f64, slope: f64, segments: &[Arc<Segment>], floor_buf: &[f64], sc: &mut Scratch)
        -> Option<Oxbow> {
        if s.theta * 1.25 < OXBOW_MIN_THETA {
            return None;
        }
        let vs = self.valley_scale;
        let lambda = s.lambda;
        let u = s.meander_u(t);
        let v = (lat - s.wander_at(t)) / lambda;
        let seed = noise::key((s.x0 * 7.0) as i64, (s.z0 * 7.0) as i64, 70);
        let m0 = jmath::floor_long(u * 2.0 + 0.5);
        let ring = 40.0 * vs;
        let low_fade =
            smoothstep(0.6, 0.75, lowland) * (1.0 - smoothstep(0.8 * OXBOW_MAX_SLOPE, OXBOW_MAX_SLOPE, slope));
        let mut arc = [0.0f64; 4];
        // K8c: the distance from the bank of the own channel and of the nearest other channel at the column.
        let mut own_dist = f64::NAN;
        let mut other_dist = f64::INFINITY;
        let mut best: Option<Oxbow> = None;
        let unit = |mm: i64, salt: i64| self.noise.unit(seed, mm, salt);
        for dm in -1i64..=1 {
            let mm = m0.wrapping_add(dm);
            // Whole loops have about twice the area of the former ring sectors, hence 0.22 instead of 0.3.
            if unit(mm, 71) > OXBOW_CHANCE {
                continue;
            }
            // Everything from the number of the bend: the place on the segment, the angle, the width, the water level.
            let tc = jmath::clamp((mm as f64 * 0.5 - s.phase) * lambda / s.len, 0.0, 1.0);
            let th_c = s.theta_at(tc);
            if th_c < OXBOW_MIN_THETA {
                continue;
            }
            // Water level one meter below the river at the bend; no oxbow lake at a mouth (level below 1 m).
            let level = (s.level_at(tc).floor() - 1.0) as i32;
            if level < 1 {
                continue;
            }
            let th_old = jmath::min(meander::THETA_MAX, th_c + 0.5 + 0.5 * unit(mm, 75));
            let side = if (mm & 1) == 1 { 1.0 } else { -1.0 };
            // The loop shifted slightly down or up the valley (migration of the bends).
            let du = u - mm as f64 * 0.5 - 0.08 * (unit(mm, 76) - 0.5);
            let w = s.width_at(tc);
            let ow_max = 0.5 * w + 3.0 * vs;
            // Moved outwards by the bank belt of the channel (12 m) and the half-width.
            let dv = side * v - (12.0 + ow_max) / lambda;
            let pad = (ow_max + ring) / lambda;
            let bb = meander::arc_bounds(th_old);
            if du < bb.lo - pad || du > bb.hi + pad || dv < -pad || dv > bb.top + pad {
                continue;
            }
            // A part of the former loop (from 2/3 to the whole), asymmetric.
            let a0 = 0.03 + 0.17 * unit(mm, 77);
            let a1 = 0.97 - 0.17 * unit(mm, 78);
            meander::arc_distance(du, dv, th_old, a0, a1, &mut arc);
            let d = arc[0] * lambda;
            let a = jmath::clamp((arc[1] - a0) / (a1 - a0), 0.0, 1.0);
            // Java Math.sin
            let horn = (PI * a).sin().sqrt();
            if d - ow_max * horn > ring || best.is_some_and(|b| d - ow_max * horn >= b.shore) {
                // The shore is at least d − owMax · horn: this bend cannot give the result.
                continue;
            }
            if own_dist.is_nan() {
                own_dist = f64::INFINITY;
                for q in (0..floor_buf.len()).step_by(FLOOR_STRIDE) {
                    let o: &Segment = &segments[floor_buf[q + 5] as usize];
                    if std::ptr::eq(o, s) || continues(s, o) {
                        own_dist = jmath::min(own_dist, floor_buf[q]);
                    } else {
                        other_dist = jmath::min(other_dist, floor_buf[q]);
                    }
                }
            }
            // Plugged ends: at the present channel, at the edge of the floor and of the lowlands; a tip at others (K8c).
            let plug = 12.5 + 0.2 * w;
            let lv = level as f64;
            let mut ow = ow_max
                * horn
                * smoothstep(plug, plug + ow_max + 5.0, own_dist)
                * self.other_channel_fade(s, t, x, z, du, dv, side, th_old, a0, a1, plug, ow_max, other_dist, segments,
                    floor_buf, &arc, sc)
                * smoothstep(0.0, 0.5 * ow_max + 10.0 * vs, jmath::min(floor_room, margin))
                * low_fade
                // Terrain before the valleys low above the water level (coast): the oxbow lake narrows to zero.
                * smoothstep(lv + 1.5, lv + 3.5, terrain)
                // Review of K5: the floor at the column must lie about 2.5–4 m above the water level.
                * smoothstep(lv + OXBOW_FLOOR_MIN, lv + OXBOW_FLOOR_MIN + 1.0, floor)
                * (1.0 - smoothstep(lv + OXBOW_FLOOR_MAX, lv + OXBOW_FLOOR_MAX + 1.3, floor));
            // Review of K8c, round 1: no hairline water.
            ow *= smoothstep((OXBOW_MIN_HALF - 0.1) * vs, (OXBOW_MIN_HALF + 0.1) * vs, ow);
            let shore = d - ow;
            if shore > ring || best.is_some_and(|b| shore >= b.shore) {
                continue;
            }
            let inside = shore <= 0.0 && ow > 0.0;
            let depth = if inside { (1.0 + 2.0 * unit(mm, 73)) * horn * (1.0 - d / ow) } else { 0.0 };
            best = Some(Oxbow { inside, depth, level, shore, id: noise::key(seed, mm, 74), width: ow_max });
        }
        best
    }

    /// K8c: narrowing of an oxbow lake by the channels other than its own, at the foot of the column on the arc
    /// (`otherChannelFade`); `arc` is the result of the last `arcDistance`.
    #[allow(clippy::too_many_arguments)]
    fn other_channel_fade(&self, s: &Segment, t: f64, x: f64, z: f64, du: f64, dv: f64, side: f64, th_old: f64, a0: f64,
        a1: f64, plug: f64, ow_max: f64, other_dist: f64, segments: &[Arc<Segment>], floor_buf: &[f64], arc: &[f64; 4],
        sc: &mut Scratch) -> f64 {
        if other_dist == f64::INFINITY {
            return 1.0;
        }
        let len = OXBOW_TIP * ow_max;
        let o = foot_offset(s, t, du - arc[2], side * (dv - arc[3]));
        let fx = o[0];
        let fz = o[1];
        let shift = (fx * fx + fz * fz).sqrt();
        // Up to the Lipschitz constant of the distance field: D ≥ otherDist − |foot − column|.
        if other_dist - shift >= plug + len {
            return 1.0;
        }
        let dist = self.other_channel_distance(s, x + fx, z + fz, shift, plug + len, segments, floor_buf, sc);
        if dist >= plug + len {
            return 1.0;
        }
        // The rate of change of D along the arc: the larger of the one-sided slopes.
        let a_foot = arc[1];
        let mut ap = [0.0f64; 2];
        meander::arc_point(th_old, a_foot + 0.01, &mut ap);
        let per_step = jmath::hypot(ap[0] - arc[2], ap[1] - arc[3]) * s.lambda;
        let da = jmath::min(0.25, 0.01 * OXBOW_TIP_SPAN * ow_max / jmath::max(1e-9, per_step));
        let mut g = 0.0;
        for side2 in [-1.0f64, 1.0] {
            meander::arc_point(th_old, jmath::clamp(a_foot + side2 * da, a0, a1), &mut ap);
            let o = foot_offset(s, t, du - ap[0], side * (dv - ap[1]));
            let qx = o[0];
            let qz = o[1];
            let gap = jmath::hypot(qx - fx, qz - fz);
            if gap > 1e-6 {
                // D changes by at most the distance between the points, so the cap is never reached.
                let dq = self.other_channel_distance(s, x + qx, z + qz, jmath::hypot(qx, qz), dist + gap + 1.0, segments,
                    floor_buf, sc);
                g = jmath::max(g, (dq - dist).abs() / gap);
            }
        }
        g = jmath::clamp(g, OXBOW_TIP_MIN_RATE, 1.0);
        let r = jmath::clamp((dist - plug) / (len * g), 0.0, 1.0);
        r * (2.0 - r)
    }

    /// K8c: distance of (px, pz), `shift` away from the column, from the bank of the nearest channel other than the
    /// own one of s, at most `cap` (`otherChannelDistance`).
    #[allow(clippy::too_many_arguments)]
    fn other_channel_distance(&self, s: &Segment, px: f64, pz: f64, shift: f64, cap: f64, segments: &[Arc<Segment>],
        floor_buf: &[f64], sc: &mut Scratch) -> f64 {
        let mut dist = cap;
        for q in (0..floor_buf.len()).step_by(FLOOR_STRIDE) {
            if floor_buf[q] - shift >= dist {
                continue;
            }
            let o: &Segment = &segments[floor_buf[q + 5] as usize];
            if std::ptr::eq(o, s) || continues(s, o) {
                continue;
            }
            let pf = project_channel(o, px, pz, sc);
            dist = jmath::min(dist, pf[5] - 0.5 * o.width_at(pf[0]));
        }
        dist
    }
}

/// Test and tool entry points of the Java class (not used by the model).
#[allow(dead_code)]
impl RiverNetwork {
    /// Grid spacing of the nodes of the given order 1–3 (m).
    pub(crate) fn spacing(&self, order: i32) -> f64 {
        self.spacing[order as usize]
    }

    /// Number of segments that pass the culling frame of `query` at (x, z).
    pub(crate) fn frame_candidates(&self, m: &LandscapeModel, x: f64, z: f64) -> usize {
        self.candidates(m, x, z).segments.iter().filter(|s| in_frame(s, x, z)).count()
    }

    /// Floor of the valley of one segment at (x, z): {floorDist, floorHalf, terrainHalf with the mouth funnel}.
    pub(crate) fn floor_geometry(&self, s: &Segment, x: f64, z: f64, lowland: f64, foothills: f64, mountains: f64)
        -> [f64; 3] {
        let fp_factor = 5.0 * lowland + 1.5 * foothills + 0.3 * mountains;
        let fp_base = (40.0 * lowland + 10.0 * foothills + 2.0 * mountains) * self.valley_scale;
        let edge = 1.0 + EDGE_AMPLITUDE * self.edge_noise(x, z);
        let pr = project_channel(s, x, z, &mut Scratch::new());
        let t = pr[0];
        let w = s.width_at(t);
        let base = (fp_factor * w + fp_base) * edge;
        let floor_half = w / 2.0 + self.floor_margin(s, t, base);
        let floor_dist = jmath::max(0.0, pr[2] - w / 2.0 - self.floor_belt(s, t, meander_belt_factor(lowland), edge, base));
        [floor_dist, floor_half, floor_half + self.funnel_widening(s, t, base)]
    }

    /// Geometry of every segment of the given order that passes the culling frame at (x, z): {distance from the bank,
    /// W, water level, floorDist, floorHalf, head fade, gradient in ‰}.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn segments_at(&self, m: &LandscapeModel, order: i32, x: f64, z: f64, lowland: f64, foothills: f64,
        mountains: f64) -> Vec<[f64; 7]> {
        let fp_factor = 5.0 * lowland + 1.5 * foothills + 0.3 * mountains;
        let fp_base = (40.0 * lowland + 10.0 * foothills + 2.0 * mountains) * self.valley_scale;
        let mut sc = Scratch::new();
        let mut out = Vec::new();
        let edge = 1.0 + EDGE_AMPLITUDE * self.edge_noise(x, z);
        for s in self.candidates(m, x, z).segments.iter() {
            if s.order != order || !in_frame(s, x, z) {
                continue;
            }
            let pr = project_channel(s, x, z, &mut sc);
            let t = pr[0];
            let w = s.width_at(t);
            let base = (fp_factor * w + fp_base) * edge;
            let floor_half = w / 2.0 + self.floor_margin(s, t, base);
            let floor_dist =
                jmath::max(0.0, pr[2] - w / 2.0 - self.floor_belt(s, t, meander_belt_factor(lowland), edge, base));
            let fade = if s.head_fade > 0.0 { smoothstep(0.0, s.head_fade, t * s.len) } else { 1.0 };
            let slope = s.gradient;
            out.push([pr[5] - 0.5 * w, w, s.level_at(t), floor_dist, floor_half, fade, slope * 1_000.0]);
        }
        out
    }

    /// `query` without the sweep cut (test code only).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn query_without_sweep(&self, m: &LandscapeModel, x: f64, z: f64, terrain: f64, lowland: f64,
        foothills: f64, mountains: f64) -> RiverHit {
        let c = self.candidates(m, x, z);
        self.query_impl(m, x, z, terrain, lowland, foothills, mountains, &c.lakes, &c.segments, true, false, false)
    }

    /// `query` with the sweep cut but without the prune (test code only).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn query_without_prune(&self, m: &LandscapeModel, x: f64, z: f64, terrain: f64, lowland: f64,
        foothills: f64, mountains: f64) -> RiverHit {
        let c = self.candidates(m, x, z);
        self.query_impl(m, x, z, terrain, lowland, foothills, mountains, &c.lakes, &c.segments, true, true, false)
    }

    /// Segments that pass the culling frame of `query` at (x, z), in the order of the tile list.
    pub(crate) fn frame_segments(&self, m: &LandscapeModel, x: f64, z: f64) -> Vec<Arc<Segment>> {
        self.candidates(m, x, z).segments.iter().filter(|s| in_frame(s, x, z)).cloned().collect()
    }

    /// Conditioning of the projection of (x, z) on s: {arms, g of the dominant arm, its share, end flag, distance
    /// behind the end, its t, distance from the curve}.
    pub(crate) fn arm_info(&self, s: &Segment, x: f64, z: f64) -> [f64; 7] {
        let mut sc = Scratch::new();
        let pr = project_channel(s, x, z, &mut sc);
        let n = distance_minima(s, x, z, &mut sc);
        let sigma = 10.0 + 0.3 * jmath::max(0.0, pr[8] - s.max_bend);
        let mut va_min = f64::MAX;
        for b in 0..n {
            va_min = jmath::min(va_min, sc.bva[b]);
        }
        let mut sum = 0.0;
        let mut top = -1.0;
        let mut dom = 0;
        for b in 0..n {
            // Java Math.exp
            let wv = (-(sc.bva[b] - va_min) / sigma).exp() * sc.bf[b];
            sum += wv;
            if wv > top {
                top = wv;
                dom = b;
            }
        }
        let t = sc.bt[dom];
        let tx = s.dx(t);
        let tz = s.dz(t);
        let tl = jmath::max(1e-12, (tx * tx + tz * tz).sqrt());
        let ex = x - s.px(t);
        let ez = z - s.pz(t);
        let g = 1.0 - (ex * s.ddx(t) + ez * s.ddz(t)) / (tl * tl);
        let along = (ex * tx + ez * tz) / tl;
        let end = t <= 0.0 && along < 0.0 || t >= 1.0 && along > 0.0;
        [n as f64, g, if sum > 0.0 { top / sum } else { 0.0 }, if end { 1.0 } else { 0.0 },
            if end { along.abs() } else { 0.0 }, t, pr[8]]
    }

    /// Every segment of the tile radius of `candidates` at (x, z), without the box of influence.
    pub(crate) fn tile_radius_segments(&self, m: &LandscapeModel, x: f64, z: f64) -> Vec<Arc<Segment>> {
        let mut all = Vec::new();
        let lx = (x / self.tile_size).floor() * self.tile_size;
        let lz = (z / self.tile_size).floor() * self.tile_size;
        self.tile_radius_nodes(lx, lz, |order, i, j| {
            if let Some(s) = self.segment(m, order, i, j) {
                all.push(s);
            }
        });
        all
    }

    /// `query` over the given segments only, without culling them (`querySegments`, test code only).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn query_segments(&self, m: &LandscapeModel, x: f64, z: f64, terrain: f64, lowland: f64, foothills: f64,
        mountains: f64, segments: &[Arc<Segment>], sweep: bool) -> RiverHit {
        let c = self.candidates(m, x, z);
        self.query_impl(m, x, z, terrain, lowland, foothills, mountains, &c.lakes, segments, false, sweep, true)
    }
}

/// Cache key of a node (`key(order, i, j)`).
#[inline]
fn node_key(order: i32, i: i64, j: i64) -> i64 {
    noise::key(i, j, 100 + order as i64)
}

/// A5 (step K4c) `headArc`: r (1 − exp(−va² / (2 r²))).
fn head_arc(va: f64, r: f64) -> f64 {
    // Java Math.exp
    r * (1.0 - (-va * va / (2.0 * r * r)).exp())
}

/// A5 `headRise`: distance from the source of a source segment at t over which its floor has risen.
fn head_rise(s: &Segment, t: f64, va: f64, r: f64) -> f64 {
    let from_source = t * s.len;
    jmath::max(0.0, from_source - head_arc(va, r) * (1.0 - smoothstep(r, 3.0 * r, from_source)))
}

/// Whether no cross-section with the floor distance at least `fd_min` can cut deeper than `best` (`cannotCut`).
fn cannot_cut(fd_min: f64, half_max: f64, reach_max: f64, depth_max: f64, best: f64) -> bool {
    fd_min >= reach_max || (1.0 - smoothstep(half_max, reach_max, fd_min)) * depth_max <= best
}

/// G5: polynomial smooth minimum of a and b with radius k (k ≤ 0: the ordinary minimum).
fn smooth_min(a: f64, b: f64, k: f64) -> f64 {
    if !(k > 0.0) {
        return jmath::min(a, b);
    }
    let h = jmath::max(k - (a - b).abs(), 0.0) / k;
    jmath::min(a, b) - h * h * k * 0.25
}

/// F1 key of a segment (`f1Key`).
fn f1_key(floor_half: f64, floor_dist: f64, fade: f64, valley_scale: f64) -> f64 {
    let kh = floor_half - floor_dist;
    if fade > 0.5 {
        return kh;
    }
    let gap = F1_HEAD_GAP * valley_scale;
    if kh > 0.0 { -gap * gap / (gap + kh) } else { kh - gap }
}

/// Share of the meander belt in the valley floor, as a multiple of the meander amplitude (TE).
fn meander_belt_factor(lowland: f64) -> f64 {
    1.0 + 1.4 * lowland * smoothstep(0.2, 0.4, lowland)
}

/// K8b1: lateral offset bound of the channel from the curve of segment `s` (bends and meanders, m).
fn channel_lateral_bound(s: &Segment) -> f64 {
    1.12 * s.wander1.abs() + 1.24 * s.wander2.abs() + 1.1 * jmath::max(s.amp, s.amp_end) + 2.0
}

/// K8b1: the channel point of segment `s` at t ({x, z}).
fn channel_point(s: &Segment, t: f64) -> [f64; 2] {
    let tx = s.dx(t);
    let tz = s.dz(t);
    let tl = jmath::max(1e-9, (tx * tx + tz * tz).sqrt());
    let off = s.channel_offset(t);
    [s.px(t) - tz / tl * off, s.pz(t) + tx / tl * off]
}

/// Valley axis point at t (the channel crosses the axis here when t comes from `axis_crossing`).
fn channel_x(s: &Segment, t: f64) -> f64 {
    let tl = jmath::max(1e-12, jmath::hypot(s.dx(t), s.dz(t)));
    s.px(t) - s.dz(t) / tl * s.wander_at(t)
}

fn channel_z(s: &Segment, t: f64) -> f64 {
    let tl = jmath::max(1e-12, jmath::hypot(s.dx(t), s.dz(t)));
    s.pz(t) + s.dx(t) / tl * s.wander_at(t)
}

/// Place near t where the channel crosses the valley axis (a tributary joins there).
fn axis_crossing(s: &Segment, t: f64) -> f64 {
    if s.theta <= 0.0 {
        return t;
    }
    let span = s.lambda / s.len;
    let mut best = f64::MAX;
    let mut best_t = t;
    for q in -16..=16 {
        let tk = jmath::clamp(t + span * q as f64 / 16.0, 0.02, 0.98);
        let d = s.meander_distance(tk, s.wander_at(tk));
        if d < best {
            best = d;
            best_t = tk;
        }
    }
    best_t
}

/// Culling frame of `query`: whether the segment can influence the column (x, z).
fn in_frame(s: &Segment, x: f64, z: f64) -> bool {
    !(x < s.min_x || x > s.max_x || z < s.min_z || z > s.max_z || s.chord_distance(x, z) - s.chord_deviation > s.reach)
}

/// K5.1: whether b is the continuation of a across a node (the same order, an end of one is the start of the other).
fn continues(a: &Segment, b: &Segment) -> bool {
    a.order == b.order && (a.x1 == b.x0 && a.z1 == b.z0 || b.x1 == a.x0 && b.z1 == a.z0)
}

/// K8c `footOffset`: offset in x and z from the column to the point that is (−eu, −ev) away from it in the frame of
/// the meanders of s, linearized at the column.
fn foot_offset(s: &Segment, t: f64, eu: f64, ev: f64) -> [f64; 2] {
    let h = 1e-4;
    let dudt = (s.meander_u(t + h) - s.meander_u(t - h)) / (2.0 * h);
    let dt = -eu / dudt;
    let tx = s.dx(t);
    let tz = s.dz(t);
    let tl = jmath::max(1e-9, (tx * tx + tz * tz).sqrt());
    let d_lat = -ev * s.lambda + (s.wander_at(t + h) - s.wander_at(t - h)) / (2.0 * h) * dt;
    [dt * tx - d_lat * tz / tl, dt * tz + d_lat * tx / tl]
}

/// Projection of a point onto the segment curve: {t, signed lateral distance} (`project`).
fn project(s: &Segment, px: f64, pz: f64) -> [f64; 2] {
    let mut best_t = 0.0;
    let mut best_d = f64::MAX;
    for q in 0..=16 {
        let t = q as f64 / 16.0;
        let dx = s.px(t) - px;
        let dz = s.pz(t) - pz;
        let d = dx * dx + dz * dz;
        if d < best_d {
            best_d = d;
            best_t = t;
        }
    }
    let mut t = best_t;
    for _ in 0..5 {
        let ex = s.px(t) - px;
        let ez = s.pz(t) - pz;
        let tx = s.dx(t);
        let tz = s.dz(t);
        let g = ex * tx + ez * tz;
        let h = tx * tx + tz * tz;
        if h < 1e-12 {
            break;
        }
        t = jmath::clamp(t - g / h, 0.0, 1.0);
    }
    let tx = s.dx(t);
    let tz = s.dz(t);
    let tl = jmath::hypot(tx, tz);
    let ex = px - s.px(t);
    let ez = pz - s.pz(t);
    let along = if tl < 1e-12 { 0.0 } else { (ex * tx + ez * tz) / tl };
    let mut lateral = if tl < 1e-12 { jmath::hypot(ex, ez) } else { (tx * ez - tz * ex) / tl };
    // Beyond the ends of the segment the distance also grows along the axis.
    if (t <= 0.0 && along < 0.0) || (t >= 1.0 && along > 0.0) {
        lateral = jmath::hypot(lateral, along).copysign(if lateral == 0.0 { 1.0 } else { lateral });
    }
    [t, lateral]
}

/// Position of a point relative to the watercourse (`projectChannel`): {t, distance from the channel, distance from
/// the valley axis, t of the nearest arm, lateral distance on it, continuous distance from the channel, t and lateral
/// distance of the arm that gives it, distance from the curve}. The arms go to `sc.bt` (their number to `sc.arms`)
/// and the roots of f' to `sc.r4`.
fn project_channel(s: &Segment, px: f64, pz: f64, sc: &mut Scratch) -> [f64; 9] {
    let mut best_skel = f64::MAX;
    let mut d_channel = f64::MAX;
    let mut t_near = 0.0;
    let mut lat_near = 0.0;
    let mut d_smooth = f64::MAX;
    let mut t_smooth = 0.0;
    let mut lat_smooth = 0.0;
    let mut md = [0.0f64; 4];
    let branches = distance_minima(s, px, pz, sc);
    sc.arms = branches;
    for b in 0..branches {
        let t = sc.bt[b];
        let tx = s.dx(t);
        let tz = s.dz(t);
        let tl = jmath::max(1e-12, (tx * tx + tz * tz).sqrt());
        let ex = px - s.px(t);
        let ez = pz - s.pz(t);
        let along = (ex * tx + ez * tz) / tl;
        let lat = (tx * ez - tz * ex) / tl;
        let wander = s.wander_at(t);
        let skel;
        let ch;
        let chs;
        let va;
        // Weight of the arm: its distinctness, from g = ½ D''(t) / |P'|².
        let g = 1.0 - (ex * s.ddx(t) + ez * s.ddz(t)) / (tl * tl);
        let mut fold = smoothstep(0.0, ARM_FOLD, g);
        if (t <= 0.0 && along < 0.0) || (t >= 1.0 && along > 0.0) {
            // Beyond the end of the segment: distance from the end of the axis.
            skel = (lat * lat + along * along).sqrt();
            let lw = lat - wander;
            va = (lw * lw + along * along).sqrt();
            ch = va;
            chs = va;
            fold += (1.0 - fold) * smoothstep(0.0, END_BLEND, along.abs());
        } else {
            skel = lat.abs();
            va = (lat - wander).abs();
            s.meander_distances(t, lat, wander, &mut md);
            ch = md[0];
            chs = md[1];
        }
        if ch < d_channel {
            d_channel = ch;
            t_near = t;
            lat_near = lat;
        }
        if chs < d_smooth {
            d_smooth = chs;
            t_smooth = t;
            lat_smooth = lat;
        }
        best_skel = jmath::min(best_skel, skel);
        sc.bf[b] = fold;
        sc.bva[b] = va;
        sc.bch[b] = ch;
        sc.bchs[b] = chs;
    }
    let mut t_soft = if branches > 0 { sc.bt[0] } else { 0.0 };
    let mut d_valley = if branches > 0 { sc.bva[0] } else { f64::MAX };
    if branches > 1 {
        // Soft averages over the arms, each weighted by exp(−(its distance − the smallest) / σ) times its distinctness.
        let sigma = 10.0 + 0.3 * jmath::max(0.0, best_skel - s.max_bend);
        let mut va_min = f64::MAX;
        let mut ch_min = f64::MAX;
        let mut chs_min = f64::MAX;
        for b in 0..branches {
            va_min = jmath::min(va_min, sc.bva[b]);
            ch_min = jmath::min(ch_min, sc.bch[b]);
            chs_min = jmath::min(chs_min, sc.bchs[b]);
        }
        let mut swv = 0.0;
        let mut st = 0.0;
        let mut sva = 0.0;
        let mut swc = 0.0;
        let mut sch = 0.0;
        let mut sws = 0.0;
        let mut schs = 0.0;
        for b in 0..branches {
            let f = sc.bf[b];
            // Java Math.exp (x3)
            let wv = (-(sc.bva[b] - va_min) / sigma).exp() * f;
            let wc = (-(sc.bch[b] - ch_min) / sigma).exp() * f;
            let ws = (-(sc.bchs[b] - chs_min) / sigma).exp() * f;
            swv += wv;
            st += wv * sc.bt[b];
            sva += wv * sc.bva[b];
            swc += wc;
            sch += wc * sc.bch[b];
            sws += ws;
            schs += ws * sc.bchs[b];
        }
        if swv > 1e-300 && swc > 1e-300 && sws > 1e-300 {
            t_soft = st / swv;
            d_valley = sva / swv;
            d_channel = sch / swc;
            d_smooth = schs / sws;
        } else {
            // Every arm at a fold (measure zero): the arm nearest to the axis.
            let mut nearest = 0;
            for b in 1..branches {
                if sc.bva[b] < sc.bva[nearest] {
                    nearest = b;
                }
            }
            t_soft = sc.bt[nearest];
            d_valley = sc.bva[nearest];
            d_channel = sc.bch[nearest];
            d_smooth = sc.bchs[nearest];
        }
    }
    [t_soft, d_channel, d_valley, t_near, lat_near, d_smooth, t_smooth, lat_smooth, best_skel]
}

/// Exact local minima of the squared distance between (px, pz) and the segment curve on [0, 1], in increasing order
/// of t into `sc.bt`; returns their number (`distanceMinima`).
fn distance_minima(s: &Segment, px: f64, pz: f64, sc: &mut Scratch) -> usize {
    let bx = s.x0 - px;
    let bz = s.z0 - pz;
    let mut p5 = [0.0f64; 6];
    let mut p4 = [0.0f64; 5];
    let mut p3 = [0.0f64; 4];
    p5[0] = bx * s.cx1 + bz * s.cz1;
    p5[1] = s.f1 + 2.0 * (bx * s.cx2 + bz * s.cz2);
    p5[2] = s.f2 + 3.0 * (bx * s.cx3 + bz * s.cz3);
    p5[3] = s.f3;
    p5[4] = s.f4;
    p5[5] = s.f5;
    for i in 0..5 {
        p4[i] = (i + 1) as f64 * p5[i + 1];
    }
    for i in 0..4 {
        p3[i] = (i + 1) as f64 * p4[i + 1];
    }
    // f''' = p3[1] + 2 p3[2] t + 3 p3[3] t², then the roots of f'', f' and f, each between the roots of its derivative.
    let mut r2 = [0.0f64; 2];
    let n2 = quadratic_roots(p3[1], 2.0 * p3[2], 3.0 * p3[3], &mut r2);
    let mut r3 = [0.0f64; 3];
    let n3 = roots_between(&p3, 3, &r2, n2, &mut r3);
    let mut r4 = [0.0f64; 4];
    let n4 = roots_between(&p4, 4, &r3, n3, &mut r4);
    sc.p5 = p5;
    sc.p4 = p4;
    sc.p3 = p3;
    sc.r4 = r4;
    sc.criticals = n4;
    // Roots of f itself in order: minima of the distance where f rises.
    let bt = &mut sc.bt;
    let mut n = 0;
    let mut lo = 0.0;
    let mut flo = p5[0];
    if flo > 0.0 {
        bt[n] = 0.0;
        n += 1;
    }
    for k in 0..=n4 {
        let hi = if k < n4 { r4[k] } else { 1.0 };
        let fhi = eval(&p5, 5, hi);
        if flo < 0.0 && fhi > 0.0 {
            bt[n] = solve(&p5, 5, lo, hi, flo);
            n += 1;
        }
        lo = hi;
        flo = fhi;
    }
    if flo < 0.0 {
        bt[n] = 1.0;
        n += 1;
    }
    if n == 0 {
        // Only when f is exactly 0 at an end or at a double root (measure zero): the nearer end.
        let ex1 = s.px(1.0) - px;
        let ez1 = s.pz(1.0) - pz;
        bt[n] = if bx * bx + bz * bz <= ex1 * ex1 + ez1 * ez1 { 0.0 } else { 1.0 };
        n += 1;
    }
    n
}

/// Value of the polynomial c[0] + c[1] t + … + c[deg] t^deg (Horner).
fn eval(c: &[f64], deg: usize, t: f64) -> f64 {
    let mut v = c[deg];
    for i in (0..deg).rev() {
        v = v * t + c[i];
    }
    v
}

/// Roots in (0, 1) of the polynomial c (degree deg) whose derivative has the roots `crit[0..nc)` in (0, 1).
fn roots_between(c: &[f64], deg: usize, crit: &[f64], nc: usize, out: &mut [f64]) -> usize {
    let mut n = 0;
    let mut lo = 0.0;
    let mut flo = c[0];
    for k in 0..=nc {
        let hi = if k < nc { crit[k] } else { 1.0 };
        let fhi = eval(c, deg, hi);
        if flo < 0.0 && fhi > 0.0 || flo > 0.0 && fhi < 0.0 {
            out[n] = solve(c, deg, lo, hi, flo);
            n += 1;
        }
        lo = hi;
        flo = fhi;
    }
    n
}

/// Root of the polynomial c in (lo, hi), where it is monotone and changes sign: safeguarded Newton (`solve`).
fn solve(c: &[f64], deg: usize, mut lo: f64, mut hi: f64, flo: f64) -> f64 {
    let neg = flo < 0.0;
    let mut t = 0.5 * (lo + hi);
    for _ in 0..60 {
        let mut v = c[deg];
        let mut d = 0.0;
        for i in (0..deg).rev() {
            d = d * t + v;
            v = v * t + c[i];
        }
        if v == 0.0 {
            return t;
        }
        if (v < 0.0) == neg {
            lo = t;
        } else {
            hi = t;
        }
        let mut nt = t - v / d;
        if !(nt > lo && nt < hi) {
            nt = 0.5 * (lo + hi);
        }
        if (nt - t).abs() <= 1e-12 || hi - lo <= 1e-12 {
            return nt;
        }
        t = nt;
    }
    t
}

/// Roots in (0, 1) of a0 + a1 t + a2 t², in increasing order (`quadraticRoots`).
fn quadratic_roots(a0: f64, a1: f64, a2: f64, out: &mut [f64; 2]) -> usize {
    let mut n = 0;
    if a2.abs() <= 1e-12 * (a1.abs() + a0.abs()) {
        if a1 != 0.0 {
            let r = -a0 / a1;
            if r > 0.0 && r < 1.0 {
                out[n] = r;
                n += 1;
            }
        }
        return n;
    }
    let disc = a1 * a1 - 4.0 * a2 * a0;
    if disc <= 0.0 {
        return 0;
    }
    let q = -0.5 * (a1 + disc.sqrt().copysign(a1));
    let ra = q / a2;
    let rb = if q != 0.0 { a0 / q } else { ra };
    let lo = jmath::min(ra, rb);
    let hi = jmath::max(ra, rb);
    if lo > 0.0 && lo < 1.0 {
        out[n] = lo;
        n += 1;
    }
    if hi > 0.0 && hi < 1.0 && hi != lo {
        out[n] = hi;
        n += 1;
    }
    n
}

/// K4c sweep cut: the cross-sections of one segment at one column (`RiverNetwork.Section`).
struct Section<'a> {
    net: &'a RiverNetwork,
    s: &'a Segment,
    /// The column relative to the start of the segment.
    bx: f64,
    bz: f64,
    terrain: f64,
    floor_offset: f64,
    fp_factor: f64,
    fp_base: f64,
    edge: f64,
    belt_k: f64,
    max_slope: f64,
    w_max: f64,
    belt_max: f64,
    half_max: f64,
    reach_max: f64,
    depth_max: f64,
    inv_slope: f64,
    min_wall: f64,
    max_wall: f64,
    /// The single arm of the projection, its t and floor distance (NaN: none).
    arm_t: f64,
    arm_fd: f64,
    arm_rise: f64,
}

impl<'a> Section<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(net: &'a RiverNetwork, s: &'a Segment, bx: f64, bz: f64, terrain: f64, floor_offset: f64, fp_factor: f64,
        fp_base: f64, edge: f64, belt_k: f64, max_slope: f64, w_max: f64, belt_max: f64, half_max: f64, reach_max: f64,
        depth_max: f64) -> Section<'a> {
        Section {
            net,
            s,
            bx,
            bz,
            terrain,
            floor_offset,
            fp_factor,
            fp_base,
            edge,
            belt_k,
            max_slope,
            w_max,
            belt_max,
            half_max,
            reach_max,
            depth_max,
            inv_slope: 1.0 / max_slope,
            min_wall: 20.0 * net.valley_scale,
            max_wall: net.max_wall(),
            arm_t: f64::NAN,
            arm_fd: 0.0,
            arm_rise: 0.0,
        }
    }

    /// Whether the cross-section provably cuts no deeper than the single arm of the projection.
    fn not_deeper_than_arm(&self, t_lo: f64, t_hi: f64, fd_min: f64) -> bool {
        t_lo <= self.arm_t && self.arm_t <= t_hi && fd_min >= self.arm_fd && t_lo * self.s.len <= self.arm_rise
    }

    /// `cut` at any t, with the curve point, tangent and speed computed exactly.
    fn at(&self, t: f64, best: f64) -> f64 {
        let s = self.s;
        let vx = s.cx1 + t * (2.0 * s.cx2 + 3.0 * t * s.cx3);
        let vz = s.cz1 + t * (2.0 * s.cz2 + 3.0 * t * s.cz3);
        let speed = jmath::max(1e-9, (vx * vx + vz * vz).sqrt());
        self.cut(t, self.bx - t * (s.cx1 + t * (s.cx2 + t * s.cx3)), self.bz - t * (s.cz1 + t * (s.cz2 + t * s.cz3)),
            vx / speed, vz / speed, speed, t <= 0.0 || t >= 1.0, best)
    }

    /// The cut of the cross-section at t, for the point (ex, ez) relative to P(t), or −∞ when a bound shows that it is
    /// not deeper than `best`.
    #[allow(clippy::too_many_arguments)]
    fn cut(&self, t: f64, ex: f64, ez: f64, tx: f64, tz: f64, speed: f64, end: bool, best: f64) -> f64 {
        let s = self.s;
        let along = ex * tx + ez * tz;
        let lat = tx * ez - tz * ex;
        if end && (if t <= 0.0 { along < 0.0 } else { along > 0.0 }) {
            let lw = lat - s.wander_at(t);
            return self.section_cut(t, t, (lw * lw + along * along).sqrt(), best);
        }
        // Bounds before the bend (noise).
        let soft = SWEEP_PENALTY_SOFT * self.net.valley_scale;
        let aa = along.abs();
        let fd_min =
            lat.abs() - s.sweep_wander_max + SWEEP_PENALTY * (aa - soft / 2.0) - self.w_max / 2.0 - self.belt_max;
        if fd_min >= self.reach_max {
            return f64::NEG_INFINITY;
        }
        let depth_t = self.terrain - jmath::min(s.level0, s.level_at(t)) - self.floor_offset;
        if depth_t <= best
            || cannot_cut(fd_min, self.half_max,
                self.half_max + jmath::clamp(depth_t * self.inv_slope, self.min_wall, self.max_wall), depth_t, best)
        {
            return f64::NEG_INFINITY;
        }
        self.from_foot(t, ex, ez, speed, along, lat, best)
    }

    /// The rest of `cut` for an interior cross-section that passed the bounds before the bend (`fromFoot`).
    #[allow(clippy::too_many_arguments)]
    fn from_foot(&self, t: f64, ex: f64, ez: f64, speed: f64, along: f64, lat: f64, best: f64) -> f64 {
        let s = self.s;
        let vs = self.net.valley_scale;
        let soft = SWEEP_PENALTY_SOFT * vs;
        let aa = along.abs();
        let pen = SWEEP_PENALTY * (if aa < soft { aa * aa / (2.0 * soft) } else { aa - soft / 2.0 });
        // Newton estimate of the foot of the perpendicular (one step).
        let ax = 2.0 * s.cx2 + 6.0 * t * s.cx3;
        let az = 2.0 * s.cz2 + 6.0 * t * s.cz3;
        let g = jmath::max(SWEEP_MIN_DISTINCTNESS, 1.0 - (ex * ax + ez * az) / (speed * speed));
        let tf = jmath::clamp(t + along / (jmath::max(speed, SWEEP_MIN_SPEED * s.len) * g), 0.0, 1.0);
        let reach = (1.0 + SWEEP_FLOOR_MARGIN) * (tf - t);
        let t_lo = jmath::clamp(t + jmath::min(0.0, reach), 0.0, 1.0);
        let t_hi = jmath::clamp(t + jmath::max(0.0, reach), 0.0, 1.0);
        // Bound with the range of the bend near the estimated foot, the width and the floor at tLo.
        let depth = self.terrain - s.level_at(t_lo) - self.floor_offset;
        if depth <= best {
            return f64::NEG_INFINITY;
        }
        let bin = (SWEEP_WANDER_BINS as i32 - 1).min((tf * SWEEP_WANDER_BINS as f64) as i32) as usize;
        let w_lo = s.sweep_wander_range[2 * bin] as f64;
        let w_hi = s.sweep_wander_range[2 * bin + 1] as f64;
        let off = if lat < w_lo {
            w_lo - lat
        } else if lat > w_hi {
            lat - w_hi
        } else {
            0.0
        };
        let w = s.width_at(t_lo);
        let fd_min2 = off + pen - w / 2.0 - self.belt_max;
        if !self.arm_t.is_nan() && self.not_deeper_than_arm(t_lo, t_hi, fd_min2) {
            return f64::NEG_INFINITY;
        }
        let wall = jmath::clamp(depth * self.inv_slope, self.min_wall, self.max_wall);
        if fd_min2 >= self.half_max + wall {
            return f64::NEG_INFINITY;
        }
        // The half-width of the floor at tLo, bounded without the smoothsteps of the head and the funnel (A5, G3).
        let base = (self.fp_factor * w + self.fp_base) * self.edge;
        let half = w / 2.0 + base + if s.mouth { FUNNEL_SHARE * base + FUNNEL_BASE * vs } else { 0.0 };
        if fd_min2 >= half + wall || (1.0 - smoothstep(half, half + wall, fd_min2)) * depth <= best {
            return f64::NEG_INFINITY;
        }
        let lw = lat - s.wander_at(tf);
        let mut d = lw.abs() + pen;
        // Round 2 of the review of K4c: within 1 / SWEEP_NODES of an end the distance passes into that of the end arm.
        let blend = if along > 0.0 {
            smoothstep(1.0 - 1.0 / SWEEP_NODES as f64, 1.0, t)
        } else if along < 0.0 {
            1.0 - smoothstep(0.0, 1.0 / SWEEP_NODES as f64, t)
        } else {
            0.0
        };
        if blend > 0.0 {
            let d_end = (lw * lw + along * along).sqrt();
            if d_end > d {
                d += blend * (d_end - d);
            }
        }
        self.section_cut(t_lo, t_hi, d, best)
    }

    /// The cut of the cross-section of s at distance d from the valley axis (`sectionCut`).
    fn section_cut(&self, t_lo: f64, t_hi: f64, d: f64, best: f64) -> f64 {
        let s = self.s;
        let net = self.net;
        if cannot_cut(d - self.w_max / 2.0 - self.belt_max, self.half_max, self.reach_max, self.depth_max, best) {
            return f64::NEG_INFINITY;
        }
        let w = s.width_at(t_lo);
        let base = (self.fp_factor * w + self.fp_base) * self.edge;
        let mut floor = s.level_at(t_lo) + self.floor_offset;
        let wall = jmath::clamp((self.terrain - floor) * self.inv_slope, self.min_wall, self.max_wall);
        if s.source {
            floor = jmath::max(floor, self.terrain - 0.5 * self.max_slope * head_rise(s, t_lo, d, w / 2.0 + base));
        }
        let depth = self.terrain - floor;
        // Bound of this cross-section (widest floor and meander belt of the segment) before the exact one.
        if depth <= best
            || (1.0 - smoothstep(self.half_max, self.half_max + wall, d - w / 2.0 - self.belt_max)) * depth <= best
        {
            return f64::NEG_INFINITY;
        }
        let half = w / 2.0 + net.floor_margin(s, t_lo, base) + net.funnel_widening(s, t_lo, base);
        let mut belt = net.floor_belt(s, t_lo, self.belt_k, self.edge, base);
        if t_hi > t_lo {
            belt = jmath::min(belt, net.floor_belt(s, t_hi, self.belt_k, self.edge, base));
        }
        let fd = jmath::max(0.0, d - w / 2.0 - belt);
        if fd < half + wall { (1.0 - smoothstep(half, half + wall, fd)) * depth } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn straight() -> Segment {
        Segment::new(1, 0.0, 0.0, 1000.0, 0.0, [1.0, 0.0], [1.0, 0.0], 10.0, 5.0, 4.0, 4.0, 0.0, 0.0, 0.0, 44.0, 0.0,
            0.0, false, Noise::new(1))
    }

    #[test]
    fn straight_segment_projection() {
        let s = straight();
        let p = project(&s, 400.0, 30.0);
        assert!((s.px(p[0]) - 400.0).abs() < 1e-6);
        assert!((p[1] - 30.0).abs() < 1e-9);
        let mut sc = Scratch::new();
        let n = distance_minima(&s, 400.0, 30.0, &mut sc);
        assert_eq!(n, 1);
        assert!((sc.bt[0] - p[0]).abs() < 1e-9);
        // Behind the start: the end is the minimum.
        let n = distance_minima(&s, -50.0, 10.0, &mut sc);
        assert_eq!(n, 1);
        assert_eq!(sc.bt[0], 0.0);
    }

    #[test]
    fn network_is_thread_safe() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<RiverNetwork>();
        assert_send_sync::<Segment>();
    }

    #[test]
    fn quadratic_roots_in_unit_interval() {
        let mut out = [0.0; 2];
        // (t − 0.25)(t − 0.75) = t² − t + 0.1875
        assert_eq!(quadratic_roots(0.1875, -1.0, 1.0, &mut out), 2);
        assert!((out[0] - 0.25).abs() < 1e-12 && (out[1] - 0.75).abs() < 1e-12);
    }

    #[test]
    fn smooth_min_and_keys() {
        assert_eq!(smooth_min(1.0, 2.0, 0.0), 1.0);
        assert!(smooth_min(1.0, 1.0, 4.0) < 1.0);
        assert!(f1_key(10.0, 2.0, 0.2, 1.0) < 0.0);
        assert_eq!(f1_key(10.0, 2.0, 0.9, 1.0), 8.0);
    }
}
