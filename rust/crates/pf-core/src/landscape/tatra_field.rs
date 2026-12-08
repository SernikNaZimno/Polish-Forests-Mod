//! `TatraField`: port of `pl.polishforests.worldgen.landscape.TatraField` (stage R2).
//!
//! The Tatra complex: a rare high massif of the Tatra type with the Podhale basin and (step TT7) the foreland on one side,
//! placed deep in a mountain range, one candidate per cell of a grid with the side [`TatraField::spacing`]. Relief in
//! model meters, horizontal sizes in "real" meters times `mspace` (`k`).
//!
//! Java holds a back-reference to the model; here every method that needs it takes `m: &LandscapeModel`. Java `Massif`
//! identity (`c.massif != m`) is compared by the grid cell (i, j), which equals the Java result whenever the massif
//! cache keeps the instance (and makes the result independent of cache evictions).

use super::cache::DirectCache;
use super::model::LandscapeModel;
use super::scale::LandscapeScale;
use super::types::{Landform, LandscapeType, Substrate, TatraPart};
use crate::jmath::{clamp, floor_long, hypot, max, min, to_radians};
use crate::noise::{lerp, smoothstep, Noise};
use std::cmp::Ordering;
use std::f64::consts::PI;
use std::sync::Arc;

/// A candidate is drawn with this probability per grid cell.
pub(crate) const P: f64 = 0.7;
/// Anchor points tried per candidate.
pub(crate) const TRIES: i32 = 64;
/// Anchor lattice per side over the middle half of a cell.
pub(crate) const GRID: i32 = 24;
/// The anchor (the middle of the basin) lies deep in the range: mountain field and Beskids weight (as M2-8).
pub(crate) const MIN_FIELD: f64 = 0.90;
pub(crate) const MIN_WEIGHT: f64 = 0.98;
/// The range continues along the massif: mountain field at the anchor ± ALONG_CHECK · L.
pub(crate) const ALONG_CHECK: f64 = 0.45;
pub(crate) const ALONG_FIELD: f64 = 0.70;

/// Half-length of the massif along the range (real m).
pub(crate) const L_MIN: f64 = 22_500.0;
pub(crate) const L_MAX: f64 = 30_000.0;
/// Main ridge to the northern (Podhale side) and southern foot.
pub(crate) const WN: f64 = 7_000.0;
pub(crate) const WS: f64 = 8_000.0;
/// Widths north of the massif: trough, foothills, the slope to the basin, the basin.
pub(crate) const TROUGH: f64 = 1_000.0;
pub(crate) const FOOTHILLS: f64 = 2_000.0;
pub(crate) const SLOPE: f64 = 1_200.0;
pub(crate) const BASIN: f64 = 4_000.0;
/// Main ridge to the middle of the basin (the anchor).
pub(crate) const BASIN_CENTER: f64 = WN + TROUGH + FOOTHILLS + SLOPE + BASIN / 2.0;
/// Step TT7: the foreland: the rise, the crest belt and the outer slope.
pub(crate) const FL_RISE: f64 = 1_800.0;
pub(crate) const FL_CREST: f64 = 2_400.0;
pub(crate) const FL_OUTER: f64 = 4_300.0;
pub(crate) const FORELAND: f64 = FL_RISE + FL_CREST + FL_OUTER;
/// Main ridge to the outer foot of the foreland.
pub(crate) const NORTH_EDGE: f64 = WN + TROUGH + FOOTHILLS + SLOPE + BASIN + FORELAND;
/// Mean crest of the foreland (m) with its spread and knobs, and the mean outer foot (m).
pub(crate) const FL_CREST_H: f64 = 1_150.0;
pub(crate) const FL_CREST_SPREAD: f64 = 95.0;
pub(crate) const FL_KNOBS: f64 = 55.0;
pub(crate) const FL_FOOT_H: f64 = 480.0;
/// Further fall of the complex height beyond the outer foot, over the northern fade (m).
pub(crate) const FL_TAIL: f64 = 60.0;
/// Step TT7: the gorges of the basin rivers through the foreland.
pub(crate) const GORGE_FLOOR: f64 = 350.0;
pub(crate) const GORGE_WALL: f64 = 1_400.0;
pub(crate) const GORGE_MOUTH: f64 = 900.0;
pub(crate) const GORGE_MEANDER: f64 = 450.0;
pub(crate) const GORGE_MOUTH_DEPTH: f64 = 12.0;
/// Step TT7: the floor of a closed basin (m) with the amplitudes of its noise and hills.
pub(crate) const BASIN_FLOOR: f64 = 612.0;
pub(crate) const BASIN_FLOOR_NOISE: f64 = 12.0;
pub(crate) const BASIN_FLOOR_HILLS: f64 = 3.0;
/// The lowest floor of a gorge at its mouth (m) before the raise of the basin.
pub(crate) const MOUTH_FLOOR_MIN: f64 = BASIN_FLOOR - BASIN_FLOOR_NOISE - BASIN_FLOOR_HILLS - GORGE_MOUTH_DEPTH;
/// Step TT7-r: the outlet search of a gorge.
pub(crate) const OUTLET_MIN: f64 = FL_RISE + FL_CREST + 0.25 * FL_OUTER;
pub(crate) const OUTLET_MAX: f64 = FORELAND + 0.7 * FADE_NORTH;
pub(crate) const OUTLET_STEP: f64 = 500.0;
pub(crate) const OUTLET_FADE: f64 = 1_000.0;
pub(crate) const OUTLET_DROP: f64 = 20.0;
pub(crate) const OUTLET_GRADE: f64 = 0.002;
pub(crate) const OUTLET_RISE: f64 = 5.0;
/// Step TT7: the floor of a closed basin rises away from its gorges and from its north edge.
pub(crate) const BASIN_TILT: f64 = 68.0;
pub(crate) const BASIN_TILT_NORTH: f64 = 30.0;
/// Fade belts into the old terrain.
pub(crate) const FADE_NORTH: f64 = 10_000.0;
pub(crate) const FADE_SOUTH0: f64 = 2_000.0;
pub(crate) const FADE_SOUTH1: f64 = 10_000.0;
pub(crate) const FADE_END0: f64 = 1_500.0;
pub(crate) const FADE_END1: f64 = 10_000.0;
/// Amplitude of the edge noise of the fades.
pub(crate) const EDGE: f64 = 700.0;
/// Valley spacing along the ridge (± 12%).
pub(crate) const VALLEY_SPACING: f64 = 3_000.0;
/// Arc of the main ridge towards the Podhale and its warp.
pub(crate) const BOW: f64 = 1_200.0;
pub(crate) const RIDGE_WARP: f64 = 600.0;
/// Range of the target summit (m a.s.l.).
pub(crate) const SUMMIT_LO: f64 = 2_462.0;
pub(crate) const SUMMIT_HI: f64 = 2_518.0;
/// Amplitude of the fine roughness (m).
pub(crate) const ROUGH: f64 = 6.0;
/// Hanging valleys begin above this share of the side width.
pub(crate) const HANG_IN: f64 = 0.17;
/// Step TT5: the hanging valleys fade in between these shares of the High Tatras.
pub(crate) const HANG_HIGH0: f64 = 0.5;
pub(crate) const HANG_HIGH1: f64 = 0.8;
/// Core of the massif for the river network.
pub(crate) const CORE: f64 = 0.3;
/// Fade of a complex towards the shore (coast distance in m·mspace).
pub(crate) const COAST_FADE0: f64 = 1_500.0;
pub(crate) const COAST_FADE1: f64 = 6_000.0;

// Step TT2: the fine relief.
pub(crate) const GULLY_SPACING: f64 = 220.0;
pub(crate) const GULLY_HALF_WIDTH: f64 = 18.0;
pub(crate) const GULLY_SLOPE_LO: f64 = 34.0;
pub(crate) const GULLY_SLOPE_HI: f64 = 42.0;
pub(crate) const CONE_APEX: f64 = 60.0;
pub(crate) const CONE_SLOPE_LO: f64 = 31.0;
pub(crate) const CONE_SLOPE_HI: f64 = 35.0;
pub(crate) const PIN_MAIN: f64 = 110.0;
pub(crate) const PIN_SIDE: f64 = 140.0;
pub(crate) const PIN_RADIUS: f64 = 16.0;
pub(crate) const MORAINE_HALF_WIDTH: f64 = 55.0;
pub(crate) const MORAINE_ARC: f64 = 150.0;
pub(crate) const MORAINE_LATERAL: f64 = 500.0;
pub(crate) const PINNACLE_FORM: f64 = 4.0;
pub(crate) const GULLY_FORM: f64 = 2.0;
pub(crate) const SCREE_FORM: f64 = 1.0;
pub(crate) const MORAINE_FORM: f64 = 3.0;

/// Step TT5: horizontal scale of the gameplay massif (its `mountainSpacing`).
pub(crate) const GAMEPLAY_K: f64 = 0.3;

/// Java `Double.compare` (total order: −0.0 below +0.0, NaN above everything and equal to itself).
fn dcmp(a: f64, b: f64) -> Ordering {
    if a < b {
        Ordering::Less
    } else if a > b {
        Ordering::Greater
    } else {
        let ab = if a.is_nan() { 0x7ff8_0000_0000_0000u64 as i64 } else { a.to_bits() as i64 };
        let bb = if b.is_nan() { 0x7ff8_0000_0000_0000u64 as i64 } else { b.to_bits() as i64 };
        ab.cmp(&bb)
    }
}

/// Step TT2: blocks per meter of height at `h` m a.s.l. in the gameplay scale (`gameplayBlocksPerMeter`).
pub(crate) fn gameplay_blocks_per_meter(h: f64) -> f64 {
    1.89 * 0.742 * max(h, 100.0).powf(-0.258) // Java Math.pow
}

/// Tatra massif of one grid cell (`TatraField.Massif`).
#[derive(Clone, Debug)]
pub(crate) struct Massif {
    pub i: i64,
    pub j: i64,
    pub anchor_x: f64,
    pub anchor_z: f64,
    pub x: f64,
    pub z: f64,
    pub cos: f64,
    pub sin: f64,
    pub half_length: f64,
    pub wn: f64,
    pub ws: f64,
    pub summit: f64,
    pub west: f64,
    pub spacing: f64,
    pub phase_n: f64,
    pub phase_s: f64,
    pub peak_t: f64,
    pub giewont_t: f64,
    pub reach: f64,
    pub coastal: bool,
    pub foreland: bool,
    pub gorge_a: f64,
    pub gorge_b: f64,
    pub out_a: f64,
    pub floor_a: f64,
    pub out_b: f64,
    pub floor_b: f64,
    pub basin_raise: f64,
}

impl Massif {
    /// Step TT7: distance along the range from the nearest gorge of the foreland (m; infinite without one).
    pub fn gorge_distance(&self, v: f64) -> f64 {
        let mut d = f64::INFINITY;
        if !self.gorge_a.is_nan() {
            d = (v - self.gorge_a).abs();
        }
        if !self.gorge_b.is_nan() {
            d = min(d, (v - self.gorge_b).abs());
        }
        d
    }

    /// Local coordinate across the range (towards the Podhale) of a point.
    pub fn u(&self, px: f64, pz: f64) -> f64 {
        (px - self.x) * self.cos + (pz - self.z) * self.sin
    }

    /// Local coordinate along the range.
    pub fn v(&self, px: f64, pz: f64) -> f64 {
        -(px - self.x) * self.sin + (pz - self.z) * self.cos
    }

    /// World x of the local point (u, v).
    pub fn world_x(&self, u: f64, v: f64) -> f64 {
        self.x + u * self.cos - v * self.sin
    }

    pub fn world_z(&self, u: f64, v: f64) -> f64 {
        self.z + u * self.sin + v * self.cos
    }

    /// Whether this is the massif of the same grid cell (Java reference equality of the cached record).
    pub fn same(&self, o: &Massif) -> bool {
        self.i == o.i && self.j == o.j
    }
}

/// Result of the field in a column (`TatraField.Column`).
#[derive(Clone, Debug)]
pub(crate) struct Column {
    /// Weight of the complex 0–1 (blend with the old terrain).
    pub weight: f64,
    /// Height of the complex (m a.s.l.), before the blend.
    pub height: f64,
    /// Step TT7: share 0–1 of the outer side of the foreland.
    pub outer: f64,
    /// Step TT7-r: the gorge floor (NaN: none), the strength of its cut and fill.
    pub gorge_floor: f64,
    pub gorge_cut: f64,
    pub gorge_fill: f64,
    pub tatra: f64,
    pub podhale: f64,
    pub beskids: f64,
    pub part: TatraPart,
    /// Bedrock of the massif, or None (flysch).
    pub rock: Option<Substrate>,
    /// Valley profile (NaN off the massif).
    pub profile: f64,
    pub landforms: i32,
    pub core: f64,
    pub massif_share: f64,
    pub pass: bool,
    pub hanging: bool,
    pub massif: Arc<Massif>,
    pub north: bool,
    pub valley: i64,
    pub q: f64,
    /// NaN off the massif proper.
    pub un: f64,
    pub floor_half: f64,
    pub sharp: f64,
    pub spike: f64,
    pub scree: f64,
    pub moraine: f64,
    pub gully: f64,
}

impl Column {
    fn new(massif: Arc<Massif>) -> Column {
        Column {
            weight: 0.0,
            height: 0.0,
            outer: 0.0,
            gorge_floor: f64::NAN,
            gorge_cut: 0.0,
            gorge_fill: 0.0,
            tatra: 0.0,
            podhale: 0.0,
            beskids: 0.0,
            part: TatraPart::NONE,
            rock: None,
            profile: f64::NAN,
            landforms: 0,
            core: 0.0,
            massif_share: 0.0,
            pass: false,
            hanging: false,
            massif,
            north: false,
            valley: 0,
            q: 0.0,
            un: f64::NAN,
            floor_half: 0.0,
            sharp: 0.0,
            spike: 0.0,
            scree: 0.0,
            moraine: 0.0,
            gully: 0.0,
        }
    }

    /// `Column.height(double)`: the height over the old terrain, raised to it on the outer side of the foreland.
    pub fn height_over(&self, old: f64) -> f64 {
        if self.outer > 0.0 && old > self.height { self.height + self.outer * (old - self.height) } else { self.height }
    }

    /// `Column.over(double)`: the old terrain with the complex over it, then cut (and filled) by a gorge.
    pub fn over(&self, old: f64) -> f64 {
        let mut b = old + self.weight * (self.height_over(old) - old);
        if self.gorge_cut > 0.0 && b > self.gorge_floor {
            b = self.gorge_floor + (b - self.gorge_floor) * (1.0 - self.gorge_cut);
        } else if self.gorge_fill > 0.0 && b < self.gorge_floor {
            b = self.gorge_floor + (b - self.gorge_floor) * (1.0 - self.gorge_fill);
        }
        b
    }
}

/// Step TT2: a frontal moraine of a valley (`TatraField.Moraine`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moraine {
    pub un_m: f64,
    pub height: f64,
    pub half_width: f64,
    pub arc: f64,
    pub lateral: f64,
    pub morskie: bool,
}

/// Step TT2: a gully of a valley wall (`TatraField.Gully`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Gully {
    pub center: f64,
    pub half_width: f64,
    pub slope: f64,
    pub depth: f64,
    pub apex: f64,
    pub cone_slope: f64,
}

pub(crate) struct TatraField {
    place: Noise,
    relief: Noise,
    geology: Noise,
    /// Step TT6: the patches of the karst.
    karst: Noise,
    /// Step TT7: the relief of the foreland and the meanders of its gorges.
    foreland: Noise,
    scale: LandscapeScale,
    k: f64,
    spacing: f64,
    zs: f64,
    /// Massif per grid cell (None: Java `NONE`).
    cells: DirectCache<Option<Arc<Massif>>>,
}

/// Smooth staircase on [0, 1] (`TatraField.stair`).
pub(crate) fn stair(x: f64) -> f64 {
    let s = x - (6.0 * PI * x).sin() / (6.0 * PI); // Java Math.sin
    max(0.0, s - (6.0 * PI * s).sin() / (6.0 * PI)) // Java Math.sin
}

/// Bump 1 at c, 0 from |x − c| ≥ half (smooth).
fn bump(x: f64, c: f64, half: f64) -> f64 {
    let r = (x - c) / half;
    if r <= -1.0 || r >= 1.0 {
        return 0.0;
    }
    let a = 1.0 - r * r;
    a * a
}

fn high_share(t: f64) -> f64 {
    smoothstep(-0.07, 0.03, t)
}

fn belianske_share(t: f64) -> f64 {
    smoothstep(0.74, 0.84, t)
}

/// Step TT2: height of the moraine over the valley floor at the valley-local point (m), 0 off it.
pub(crate) fn moraine_height(mo: &Moraine, q: f64, un: f64, width: f64, fw: f64) -> f64 {
    let a = (un - mo.un_m) * width;
    let mut front = 0.0;
    let qq = q / (1.3 * fw);
    if qq.abs() < 1.25 {
        let a_rel = a + mo.arc * min(1.0, qq * qq);
        front = mo.height * bump(a_rel, 0.0, mo.half_width) * (1.0 - smoothstep(0.95, 1.25, qq.abs()));
    }
    let mut lat = 0.0;
    let lq = q.abs() - 1.05 * fw;
    if lq.abs() < 0.8 * mo.half_width {
        lat = 0.55 * mo.height * bump(lq, 0.0, 0.8 * mo.half_width)
            * smoothstep(-mo.arc - mo.lateral, -mo.arc - 0.6 * mo.lateral, a)
            * (1.0 - smoothstep(-0.6 * mo.arc, 0.0, a));
    }
    max(front, lat)
}

/// Step TT2: the window of the gullies along a valley.
pub(crate) fn gully_window(un: f64, un_c: f64, rock_w: f64) -> f64 {
    smoothstep(0.75 * un_c, 1.15 * un_c, un) * (1.0 - smoothstep(0.6, 0.78, un)) * rock_w
}

/// Step TT2: a pinnacle (tower) profile.
fn tower(hp: f64, r: f64, dist: f64) -> f64 {
    if dist >= r { 0.0 } else { hp * (1.0 - smoothstep(0.1, 1.0, dist / r)) }
}

/// Step TT7: the distance past the basin edge (warped by the edge noise).
fn foreland_a(u: f64, basin_edge: f64, edge: f64) -> f64 {
    u - basin_edge + 0.5 * edge
}

/// Index of the lowest value in `a[from..=to]` (the first on a tie).
fn best(a: &[f64], from: usize, to: usize) -> usize {
    let mut b = from;
    for q in from + 1..=to {
        if a[q] < a[b] {
            b = q;
        }
    }
    b
}

impl TatraField {
    pub(crate) fn new(root: &Noise, scale: LandscapeScale, zs: f64) -> Self {
        let k = scale.mountain_spacing;
        let spacing = 213_000.0 * k;
        let along = (L_MAX + FADE_END1 + EDGE) * k;
        let mut across = max(BASIN_CENTER + WS + FADE_SOUTH1, NORTH_EDGE + 0.06 * WN - BASIN_CENTER + FADE_NORTH)
            + EDGE
            + BOW
            + RIDGE_WARP;
        across *= k;
        if hypot(along, across) >= 0.25 * spacing {
            panic!("Tatra reach exceeds a quarter of the grid cell");
        }
        TatraField {
            place: root.derive("mountain.tatra"),
            relief: root.derive("mountain.tatra.relief"),
            geology: root.derive("mountain.tatra.geology"),
            karst: root.derive("mountain.tatra.karst"),
            foreland: root.derive("mountain.tatra.foreland"),
            scale,
            k,
            spacing,
            zs,
            cells: DirectCache::new(1_024),
        }
    }

    /// Step TT5: blocks per meter of height at `h` m a.s.l. in the scale (`blocksPerMeter(LandscapeScale, double)`).
    pub(crate) fn blocks_per_meter_static(scale: LandscapeScale, h: f64) -> f64 {
        if scale == LandscapeScale::REALISTIC {
            LandscapeScale::real_blocks_per_meter(h)
        } else {
            gameplay_blocks_per_meter(h)
        }
    }

    /// Step TT5: blocks per meter of height in the scale of this field (`blocksPerMeter(double)`).
    pub(crate) fn blocks_per_meter(&self, h: f64) -> f64 {
        Self::blocks_per_meter_static(self.scale, h)
    }

    /// Step TT5: how many times the horizontal sizes of the forms exceed those of the gameplay massif.
    pub(crate) fn form_scale(&self) -> f64 {
        max(1.0, self.k / GAMEPLAY_K)
    }

    pub(crate) fn spacing(&self) -> f64 {
        self.spacing
    }

    /// Step TT6: share of the karst caves of a column of the massif.
    pub(crate) fn karst(&self, _m: &LandscapeModel, c: &Column, x: f64, z: f64) -> f64 {
        if c.rock != Some(Substrate::LIMESTONE) && c.rock != Some(Substrate::DOLOMITE) {
            return 0.0;
        }
        let w = smoothstep(0.5, 0.8, c.weight);
        if w <= 0.0 {
            return 0.0;
        }
        let patch = clamp(self.karst.fbm(x + 777.0, z - 555.0, 700.0 * self.k, 2, 0.5) * 1.6, -1.0, 1.0);
        w * (0.7 + 0.3 * patch)
    }

    /// Step TT2: the horizontal scale of the mountains.
    pub(crate) fn k(&self) -> f64 {
        self.k
    }

    /// Step TT2: a uniform draw 0–1 of the placement noise for the key (i, j) and a salt.
    pub(crate) fn draw(&self, i: i64, j: i64, salt: i64) -> f64 {
        self.place.unit(i, j, salt)
    }

    /// Largest distance from the center of a massif at which it changes the terrain.
    pub(crate) fn max_reach(&self) -> f64 {
        let k = self.k;
        let along = (L_MAX + FADE_END1 + EDGE) * k;
        let across = (NORTH_EDGE + 0.06 * WN + FADE_NORTH + EDGE + BOW + RIDGE_WARP) * k;
        hypot(along, max(across, (WS + 0.06 * WS + FADE_SOUTH1 + EDGE + BOW + RIDGE_WARP) * k))
    }

    // ------------------------------------------------------------------ placement

    /// The massif of the grid cell, or None.
    pub(crate) fn cell(&self, m: &LandscapeModel, i: i64, j: i64) -> Option<Arc<Massif>> {
        (*self.cells.get(i, j, || self.build(m, i, j))).clone()
    }

    fn build(&self, model: &LandscapeModel, i: i64, j: i64) -> Option<Arc<Massif>> {
        let place = &self.place;
        if place.unit(i, j, 1) >= P {
            return None;
        }
        let e = max(50.0, 2_000.0 * self.zs);
        let spacing = self.spacing;
        let mut anchors: Vec<[f64; 3]> = Vec::new();
        let jx = place.unit(i, j, 101);
        let jz = place.unit(i, j, 102);
        for a in 0..GRID {
            for b in 0..GRID {
                let ax = (i as f64 + 0.25 + 0.5 * (a as f64 + jx) / GRID as f64) * spacing;
                let az = (j as f64 + 0.25 + 0.5 * (b as f64 + jz) / GRID as f64) * spacing;
                if model.mountain_field(ax, az) >= MIN_FIELD
                    && model.blend(ax, az).weight(LandscapeType::BESKIDS) >= MIN_WEIGHT
                {
                    anchors.push([
                        ax,
                        az,
                        place.unit(
                            i.wrapping_mul(GRID as i64).wrapping_add(a as i64),
                            j.wrapping_mul(GRID as i64).wrapping_add(b as i64),
                            103,
                        ),
                    ]);
                }
            }
        }
        // Java List.sort: stable.
        anchors.sort_by(|p, q| dcmp(p[2], q[2]));
        let tries = (TRIES as usize).min(anchors.len());
        for anchor in anchors.iter().take(tries) {
            let ax = anchor[0];
            let az = anchor[1];
            let gx = model.mountain_raw(ax + e, az) - model.mountain_raw(ax - e, az);
            let gz = model.mountain_raw(ax, az + e) - model.mountain_raw(ax, az - e);
            let len = hypot(gx, gz);
            #[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN fails too, as in Java
            if !(len > 1e-12) {
                continue;
            }
            let half = (L_MIN + (L_MAX - L_MIN) * place.unit(i, j, 3)) * self.k;
            let off = ALONG_CHECK * half;
            if model.mountain_field(ax - off * gz / len, az + off * gx / len) < ALONG_FIELD
                || model.mountain_field(ax + off * gz / len, az - off * gx / len) < ALONG_FIELD
            {
                continue;
            }
            let first = if place.unit(i, j, 2) < 0.5 { 1.0 } else { -1.0 };
            for side in [first, -first] {
                if let Some(mm) = self.candidate(model, i, j, ax, az, side * gx / len, side * gz / len, half) {
                    return Some(Arc::new(mm));
                }
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    fn massif_record(
        &self,
        i: i64,
        j: i64,
        ax: f64,
        az: f64,
        cx: f64,
        cz: f64,
        cos: f64,
        sin: f64,
        half: f64,
        wn: f64,
        ws: f64,
        summit: f64,
        west: f64,
        d: f64,
        peak_t: f64,
        giewont_t: f64,
        reach: f64,
        coastal: bool,
        foreland: bool,
    ) -> Massif {
        Massif {
            i,
            j,
            anchor_x: ax,
            anchor_z: az,
            x: cx,
            z: cz,
            cos,
            sin,
            half_length: half,
            wn,
            ws,
            summit,
            west,
            spacing: d,
            phase_n: self.place.unit(i, j, 9),
            phase_s: self.place.unit(i, j, 10),
            peak_t,
            giewont_t,
            reach,
            coastal,
            foreland,
            gorge_a: f64::NAN,
            gorge_b: f64::NAN,
            out_a: f64::NAN,
            floor_a: f64::NAN,
            out_b: f64::NAN,
            floor_b: f64::NAN,
            basin_raise: 0.0,
        }
    }

    /// The massif with the anchor (ax, az) and the direction (cos, sin) towards Podhale, or None when it does not fit.
    #[allow(clippy::too_many_arguments)]
    fn candidate(
        &self,
        model: &LandscapeModel,
        i: i64,
        j: i64,
        ax: f64,
        az: f64,
        cos: f64,
        sin: f64,
        half: f64,
    ) -> Option<Massif> {
        let k = self.k;
        let place = &self.place;
        let cx = ax - BASIN_CENTER * k * cos;
        let cz = az - BASIN_CENTER * k * sin;
        let wn = WN * k * (0.94 + 0.12 * place.unit(i, j, 4));
        let ws = WS * k * (0.94 + 0.12 * place.unit(i, j, 5));
        let summit = SUMMIT_LO + (SUMMIT_HI - SUMMIT_LO) * place.unit(i, j, 6);
        let west = if place.unit(i, j, 7) < 0.5 { 1.0 } else { -1.0 };
        let d = VALLEY_SPACING * k * (0.88 + 0.24 * place.unit(i, j, 8));
        let peak_t = 0.22 + 0.3 * place.unit(i, j, 11);
        let giewont_t = -0.16 + 0.1 * place.unit(i, j, 12);
        let along = half + (FADE_END1 + EDGE) * k;
        let north = wn + (TROUGH + FOOTHILLS + SLOPE + BASIN + FADE_NORTH + EDGE + BOW + RIDGE_WARP) * k;
        let south = ws + (FADE_SOUTH1 + EDGE + BOW + RIDGE_WARP) * k;
        let mut reach = hypot(along, max(north, south));
        let m0 = self.massif_record(
            i, j, ax, az, cx, cz, cos, sin, half, wn, ws, summit, west, d, peak_t, giewont_t, reach, false, false,
        );
        if self.min_coast(model, &m0, half, wn, ws) < (COAST_FADE1 + 500.0) * k {
            return None;
        }
        let mut coastal = self.min_coast(model, &m0, along, north, south) < (COAST_FADE1 + 10_000.0) * k;
        if !self.clear_of_great_massifs(model, &m0, reach, along, north, south) {
            return None;
        }
        let north_f = north + FORELAND * k;
        let reach_f = hypot(along, max(north_f, south));
        let foreland = self.clear_of_great_massifs(model, &m0, reach_f, along, north_f, south);
        if foreland {
            // Java `|=`: the right side is always evaluated.
            let c = self.min_coast(model, &m0, along, north_f, south) < (COAST_FADE1 + 10_000.0) * k;
            coastal |= c;
            reach = reach_f;
        }
        let m1 = self.massif_record(
            i, j, ax, az, cx, cz, cos, sin, half, wn, ws, summit, west, d, peak_t, giewont_t, reach, coastal, foreland,
        );
        Some(if foreland { self.with_gorges(model, m1) } else { m1 })
    }

    /// Step TT7-r: the complex `m` (with the foreland, still without gorges) with one or two gorges and their outlets.
    fn with_gorges(&self, model: &LandscapeModel, m: Massif) -> Massif {
        let k = self.k;
        let half = m.half_length;
        let m = Arc::new(m);
        let nv: usize = 21;
        let nd = ((OUTLET_MAX - OUTLET_MIN) / OUTLET_STEP).floor() as i32 + 1;
        let nd = nd.max(0) as usize;
        let mut req = vec![0.0f64; nv];
        let mut outlets: Vec<Vec<[f64; 2]>> = Vec::with_capacity(nv);
        for q in 0..nv {
            let g = half * (-0.5 + 0.05 * q as f64);
            let u0 = self.gorge_mouth_u(&m, g);
            let mut pass = vec![0.0f64; nd];
            for (s, ps) in pass.iter_mut().enumerate() {
                *ps = self.pass_height(model, &m, u0 + (OUTLET_MIN + s as f64 * OUTLET_STEP) * k, g);
            }
            let mut out: Vec<[f64; 2]> = Vec::new();
            let mut ahead = f64::NEG_INFINITY;
            for s in (0..nd).rev() {
                if pass[s] + OUTLET_RISE >= ahead {
                    out.push([(OUTLET_MIN + s as f64 * OUTLET_STEP) * k, pass[s]]);
                }
                ahead = max(ahead, pass[s]);
            }
            out.sort_by(|p, o| dcmp(p[0], o[0]));
            req[q] = f64::INFINITY;
            for o in &out {
                req[q] = min(req[q], o[1] + self.outlet_drop(o[0]));
            }
            outlets.push(out);
        }
        let mut qa: usize;
        let mut qb: i64 = -1;
        if self.place.unit(m.i, m.j, 13) < 0.5 {
            qa = best(&req, 0, 7);
            let mut b = best(&req, 13, 20);
            if req[b] < req[qa] {
                std::mem::swap(&mut qa, &mut b);
            }
            qb = b as i64;
        } else {
            qa = best(&req, 0, nv - 1);
        }
        let mouth = max(MOUTH_FLOOR_MIN, req[qa]);
        if qb >= 0 && req[qb as usize] > mouth {
            qb = -1;
        }
        let a = self.outlet(&outlets[qa], mouth);
        let b = if qb < 0 { [f64::NAN, f64::NAN] } else { self.outlet(&outlets[qb as usize], mouth) };
        let mut r = (*m).clone();
        r.foreland = true;
        r.gorge_a = half * (-0.5 + 0.05 * qa as f64);
        r.gorge_b = if qb < 0 { f64::NAN } else { half * (-0.5 + 0.05 * qb as f64) };
        r.out_a = a[0];
        r.floor_a = a[1];
        r.out_b = b[0];
        r.floor_b = b[1];
        r.basin_raise = mouth - MOUTH_FLOOR_MIN;
        r
    }

    /// Step TT7-r: the nearest outlet {distance, floor} of a gorge (sorted by distance) under its mouth floor.
    fn outlet(&self, outlets: &[[f64; 2]], mouth: f64) -> [f64; 2] {
        for o in outlets {
            if o[1] + self.outlet_drop(o[0]) <= mouth + 1e-9 {
                return *o;
            }
        }
        panic!("no outlet under the gorge mouth");
    }

    /// Step TT7-r: the least fall of a gorge floor from its mouth to an outlet `d` m past the basin edge.
    fn outlet_drop(&self, d: f64) -> f64 {
        OUTLET_DROP + OUTLET_GRADE * d / self.k
    }

    /// Step TT7-r: the u of the nominal basin edge at the gorge `g` (the bow without its warp).
    pub(crate) fn gorge_mouth_u(&self, m: &Massif, g: f64) -> f64 {
        let k = self.k;
        let sv = g / m.half_length;
        m.wn + (TROUGH + FOOTHILLS + SLOPE + BASIN) * k + BOW * k * (1.0 - min(1.0, sv * sv))
    }

    /// Step TT7-r: the lowest terrain across the floor of the gorge `g` at `u` (five points).
    fn pass_height(&self, model: &LandscapeModel, m: &Arc<Massif>, u: f64, g: f64) -> f64 {
        let k = self.k;
        let mut v = g;
        for _ in 0..3 {
            v = g - GORGE_MEANDER * k * self.foreland.at(m.world_x(u, v) + 7_171.0, m.world_z(u, v) - 8_181.0, 4_000.0 * k);
        }
        let mut low = f64::INFINITY;
        for q in -2..=2 {
            let x = m.world_x(u, v + 0.5 * q as f64 * GORGE_FLOOR * k);
            let z = m.world_z(u, v + 0.5 * q as f64 * GORGE_FLOOR * k);
            let old = model.land_elevation_base(x, z);
            let c = self.column_of(model, m, x, z);
            low = min(low, match c {
                None => old,
                Some(c) => c.over(old),
            });
        }
        low
    }

    /// Smallest coast distance on a 5 × 5 grid over the rectangle of the complex.
    fn min_coast(&self, model: &LandscapeModel, m: &Massif, along: f64, north: f64, south: f64) -> f64 {
        let mut mn = f64::INFINITY;
        for a in -2i32..=2 {
            for b in -2i32..=2 {
                let fu = if a < 0 { a as f64 * south / 2.0 } else { a as f64 * north / 2.0 };
                let fv = b as f64 * along / 2.0;
                mn = min(mn, model.coast_distance(m.world_x(fu, fv), m.world_z(fu, fv)));
            }
        }
        mn
    }

    /// Whether no large Beskid massif (M2-8) reaches into the rectangle of the complex.
    fn clear_of_great_massifs(
        &self,
        model: &LandscapeModel,
        m: &Massif,
        reach: f64,
        along: f64,
        north: f64,
        south: f64,
    ) -> bool {
        let gr = model.great_massif_reach();
        let r = reach + gr;
        for g in model.great_massifs(m.x - r, m.z - r, m.x + r, m.z + r) {
            let u = m.u(g.x, g.z);
            let v = m.v(g.x, g.z);
            if v.abs() < along + gr && u < north + gr && u > -south - gr {
                return false;
            }
        }
        true
    }

    /// The massif whose reach can contain the point, or None.
    pub(crate) fn at(&self, m: &LandscapeModel, x: f64, z: f64) -> Option<Arc<Massif>> {
        let ms = self.cell(m, floor_long(x / self.spacing), floor_long(z / self.spacing))?;
        let dx = x - ms.x;
        let dz = z - ms.z;
        if dx * dx + dz * dz < ms.reach * ms.reach { Some(ms) } else { None }
    }

    /// Massifs with the center in the box.
    pub(crate) fn massifs(&self, m: &LandscapeModel, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Arc<Massif>> {
        let mut out = Vec::new();
        let i0 = floor_long((min_x - self.max_reach()) / self.spacing);
        let i1 = floor_long((max_x + self.max_reach()) / self.spacing);
        let j0 = floor_long((min_z - self.max_reach()) / self.spacing);
        let j1 = floor_long((max_z + self.max_reach()) / self.spacing);
        for i in i0..=i1 {
            for j in j0..=j1 {
                if let Some(ms) = self.cell(m, i, j) {
                    if ms.x >= min_x && ms.x <= max_x && ms.z >= min_z && ms.z <= max_z {
                        out.push(ms);
                    }
                }
            }
        }
        out
    }

    /// Whether the reach of any complex can intersect the box.
    pub(crate) fn near(&self, m: &LandscapeModel, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> bool {
        let i0 = floor_long(min_x / self.spacing);
        let i1 = floor_long(max_x / self.spacing);
        let j0 = floor_long(min_z / self.spacing);
        let j1 = floor_long(max_z / self.spacing);
        for i in i0..=i1 {
            for j in j0..=j1 {
                if let Some(ms) = self.cell(m, i, j) {
                    if ms.x + ms.reach > min_x
                        && ms.x - ms.reach < max_x
                        && ms.z + ms.reach > min_z
                        && ms.z - ms.reach < max_z
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    // ------------------------------------------------------------------ relief

    /// Crest of the main ridge (m) at t, before the passes.
    fn crest(&self, m: &Massif, t: f64, x: f64, z: f64) -> f64 {
        let relief = &self.relief;
        let nw = relief.fbm(x + 1_111.0, z - 2_222.0, 0.3 * m.half_length, 2, 0.5);
        let western = 2_060.0 + 150.0 * nw;
        let nh = relief.fbm(x - 3_333.0, z + 4_444.0, 0.18 * m.half_length, 2, 0.5);
        let base_high = 2_360.0 + 60.0 * nh;
        let peak = (-((t - m.peak_t) / 0.07) * ((t - m.peak_t) / 0.07)).exp(); // Java Math.exp
        let high = base_high + max(0.0, m.summit - base_high) * peak;
        let bel = 2_020.0 + 60.0 * nw;
        let mut c = lerp(high_share(t), western, high);
        c = lerp(belianske_share(t), c, bel);
        let end = smoothstep(if t < 0.0 { 0.8 } else { 0.88 }, 1.0, t.abs());
        c + (1_450.0 - c) * end
    }

    /// The arc of the main ridge towards the Podhale with its warp at the point (x, z) with the along coordinate v.
    fn bow(&self, m: &Massif, x: f64, z: f64, v: f64) -> f64 {
        let k = self.k;
        let sv = v / m.half_length;
        BOW * k * (1.0 - min(1.0, sv * sv)) + RIDGE_WARP * k * self.relief.at(x + 9_999.0, z - 9_999.0, 9_000.0 * k)
    }

    /// Step TT2: the world point {x, z} of the valley-local point (inverse of the column frame).
    pub(crate) fn world(&self, m: &Massif, north: bool, j: i64, q: f64, un: f64) -> [f64; 2] {
        let width = if north { m.wn } else { m.ws };
        let phase = if north { m.phase_n } else { m.phase_s };
        let d = m.spacing;
        let u = (if north { 1.0 } else { -1.0 }) * un * width;
        let target = (j as f64 + q / d - phase) * d;
        let mut x = m.world_x(u, target);
        let mut z = m.world_z(u, target);
        for _ in 0..8 {
            let v = target - 0.22 * d * self.relief.at(x - 777.0, z + 555.0, 1.6 * d);
            let u0 = u + self.bow(m, x, z, v);
            x = m.world_x(u0, v);
            z = m.world_z(u0, v);
        }
        [x, z]
    }

    /// Valley coordinate φ on one side at a point.
    fn phi(&self, m: &Massif, v: f64, x: f64, z: f64, phase: f64) -> f64 {
        let d = m.spacing;
        (v + 0.22 * d * self.relief.at(x - 777.0, z + 555.0, 1.6 * d)) / d + phase
    }

    /// The column of the complex at (x, z), or None outside every complex.
    pub(crate) fn column(&self, m: &LandscapeModel, x: f64, z: f64) -> Option<Column> {
        let ms = self.at(m, x, z)?;
        self.column_of(m, &ms, x, z)
    }

    /// The column of the complex `ms` at (x, z), or None where its weight is 0 (Java private `column(Massif, ...)`).
    fn column_of(&self, model: &LandscapeModel, ms: &Arc<Massif>, x: f64, z: f64) -> Option<Column> {
        let k = self.k;
        let m: &Massif = ms;
        let relief = &self.relief;
        let u0 = m.u(x, z);
        let v = m.v(x, z);
        let half = m.half_length;
        let sv = v / half;
        let u = u0 - self.bow(m, x, z, v);
        let edge = EDGE * k * relief.at(x - 4_321.0, z + 1_234.0, 4_000.0 * k);
        let basin_edge = m.wn + (TROUGH + FOOTHILLS + SLOPE + BASIN) * k;
        let north_edge = basin_edge + if m.foreland { FORELAND * k } else { 0.0 };
        let wa = 1.0 - smoothstep(half + FADE_END0 * k, half + FADE_END1 * k, v.abs() + edge);
        let wn = 1.0 - smoothstep(north_edge, north_edge + FADE_NORTH * k, u + edge);
        let ws = 1.0 - smoothstep(m.ws + FADE_SOUTH0 * k, m.ws + FADE_SOUTH1 * k, -u + edge);
        let mut w = wa * wn * ws;
        if w > 0.0 && m.coastal {
            w *= smoothstep(COAST_FADE0 * k, COAST_FADE1 * k, model.coast_distance(x, z));
        }
        if w <= 0.0 {
            return None;
        }
        let mut c = Column::new(ms.clone());
        c.weight = w;
        let t = clamp(m.west * sv, -1.0, 1.0);
        let foot_n = 880.0 + 55.0 * relief.at(x + 2_468.0, z - 1_357.0, 12_000.0 * k);
        let foot_s = 950.0 + 45.0 * relief.at(x - 8_642.0, z + 7_531.0, 12_000.0 * k);
        let hills = relief.fbm(x + 6_666.0, z + 3_333.0, 2_500.0 * k, 2, 0.5);
        let north = u >= 0.0;
        let width = if north { m.wn } else { m.ws };
        let un = u.abs() / width;
        let tg = t + 0.05 * self.geology.at(x, z, 2_500.0 * k);
        let msh = 1.0 - smoothstep(0.86, 1.0, sv.abs() + 0.03 * relief.at(x, z, 3_000.0 * k));
        let mut h;
        if un < 1.0 {
            let side_n = smoothstep(-0.3, 0.3, u / m.wn);
            let foot = lerp(side_n, foot_s + 35.0 * hills, foot_n + 20.0 * hills);
            h = self.massif_height(m, &mut c, x, z, v, t, un, north, foot, msh, tg);
        } else if north {
            h = self.north_profile(m, &mut c, x, z, u0, u, v, foot_n, hills, basin_edge, edge);
        } else {
            h = foot_s + (720.0 - foot_s) * smoothstep(m.ws, m.ws + FADE_SOUTH1 * k, -u) + 35.0 * hills;
            c.part = TatraPart::SOUTH_FOOT;
        }
        h += ROUGH * relief.fbm(x, z, 160.0 * k, 2, 0.5);
        c.height = h;
        let podhale = if north { smoothstep(m.wn + 400.0 * k, m.wn + 1_800.0 * k, u + 0.3 * edge) } else { 0.0 };
        let beskids = if north && m.foreland {
            smoothstep(0.1 * FL_RISE * k, 0.7 * FL_RISE * k, foreland_a(u, basin_edge, edge))
        } else {
            0.0
        };
        c.beskids = w * podhale * beskids;
        c.podhale = w * podhale - c.beskids;
        c.tatra = w - c.podhale - c.beskids;
        if c.part == TatraPart::NONE {
            c.part = if north { TatraPart::SUBTATRA_TROUGH } else { TatraPart::SOUTH_FOOT };
        }
        Some(c)
    }

    // ------------------------------------------------------------------ fine relief (step TT2)

    /// Step TT2: the share of the High Tatras at the axis of valley j of a side.
    pub(crate) fn valley_high(&self, m: &Massif, north: bool, j: i64) -> f64 {
        let phase = if north { m.phase_n } else { m.phase_s };
        let v = (j as f64 - phase) * m.spacing;
        high_share(clamp(m.west * v / m.half_length, -1.0, 1.0))
    }

    /// Step TT2: un of the cirque floor of valley j.
    pub(crate) fn valley_cirque(&self, m: &Massif, north: bool, j: i64) -> f64 {
        let vi = m.i.wrapping_mul(4_096).wrapping_add(j);
        let vj = m.j.wrapping_mul(2).wrapping_add(if north { 0 } else { 1 });
        lerp(self.valley_high(m, north, j), 0.15, 0.11) + 0.03 * (self.place.unit(vi, vj, 23) - 0.5) + 0.055
    }

    /// Step TT2: whether valley j of a side has a cirque.
    pub(crate) fn valley_has_cirque(&self, m: &Massif, north: bool, j: i64) -> bool {
        let vi = m.i.wrapping_mul(4_096).wrapping_add(j);
        let vj = m.j.wrapping_mul(2).wrapping_add(if north { 0 } else { 1 });
        lerp(self.valley_high(m, north, j), 0.75, 0.9) - self.place.unit(vi, vj, 21) > 0.02
    }

    /// Step TT2: the valley on the Podhale side next to the highest summit holds the Morskie Oko type tarn.
    pub(crate) fn morskie(&self, m: &Massif, north: bool, j: i64) -> bool {
        if !north {
            return false;
        }
        let v = m.peak_t * m.west * m.half_length;
        j == floor_long(v / m.spacing + m.phase_n + 0.5)
    }

    /// Step TT2: the moraine of valley j of a side, or None.
    pub(crate) fn moraine(&self, m: &Massif, north: bool, j: i64) -> Option<Moraine> {
        let k = self.k;
        let place = &self.place;
        let vi = m.i.wrapping_mul(4_096).wrapping_add(j);
        let vj = m.j.wrapping_mul(2).wrapping_add(if north { 0 } else { 1 });
        let morskie = self.morskie(m, north, j);
        let high = self.valley_high(m, north, j);
        if !morskie && place.unit(vi, vj, 31) >= lerp(high, 0.45, 0.8) {
            return None;
        }
        let un_c = self.valley_cirque(m, north, j);
        let un_m = if morskie { un_c + 0.25 } else { un_c + 0.11 + 0.2 * place.unit(vi, vj, 32) };
        let height = if morskie { 45.0 } else { 18.0 + 22.0 * place.unit(vi, vj, 33) };
        Some(Moraine {
            un_m,
            height,
            half_width: (MORAINE_HALF_WIDTH + 25.0 * place.unit(vi, vj, 34)) * k,
            arc: (MORAINE_ARC + 120.0 * place.unit(vi, vj, 35)) * k,
            lateral: (MORAINE_LATERAL + 400.0 * place.unit(vi, vj, 36)) * k,
            morskie,
        })
    }

    /// Step TT2: the gully n of the wall `sigma` (±1) of valley j, or None where there is none.
    pub(crate) fn gully(&self, m: &Massif, north: bool, j: i64, sigma: i32, n: i64) -> Option<Gully> {
        let k = self.k;
        let place = &self.place;
        let gi = m.i.wrapping_mul(4_096).wrapping_add(j).wrapping_mul(65_537).wrapping_add(n);
        let gj = m
            .j
            .wrapping_mul(2)
            .wrapping_add(if north { 0 } else { 1 })
            .wrapping_mul(2)
            .wrapping_add(if sigma > 0 { 1 } else { 0 });
        let high = self.valley_high(m, north, j);
        if place.unit(gi, gj, 41) >= lerp(high, 0.4, 0.75) {
            return None;
        }
        let sg = GULLY_SPACING * k;
        Some(Gully {
            center: (n as f64 + 0.5 + 0.5 * (place.unit(gi, gj, 42) - 0.5)) * sg,
            half_width: (GULLY_HALF_WIDTH + 10.0 * place.unit(gi, gj, 43)) * k,
            slope: GULLY_SLOPE_LO + (GULLY_SLOPE_HI - GULLY_SLOPE_LO) * place.unit(gi, gj, 44),
            depth: (12.0 + 14.0 * place.unit(gi, gj, 45)) * lerp(high, 0.6, 1.0),
            apex: (CONE_APEX + 50.0 * place.unit(gi, gj, 46)) * k,
            cone_slope: min(
                CONE_SLOPE_LO + (CONE_SLOPE_HI - CONE_SLOPE_LO) * place.unit(gi, gj, 47),
                GULLY_SLOPE_LO + (GULLY_SLOPE_HI - GULLY_SLOPE_LO) * place.unit(gi, gj, 44) - 2.0,
            ),
        })
    }

    /// Step TT2: the along-wall coordinate of the gullies at a point.
    pub(crate) fn gully_along(&self, x: f64, z: f64, un: f64, width: f64) -> f64 {
        let sg = GULLY_SPACING * self.k;
        un * width + 0.3 * sg * self.relief.at(x + 4_242.0, z - 2_424.0, 2.5 * sg)
    }

    /// Step TT2: a pinnacle cell of the main ridge: {v, u, radius, height}, or None.
    pub(crate) fn main_pinnacle(&self, m: &Massif, n: i64) -> Option<[f64; 4]> {
        let k = self.k;
        let place = &self.place;
        let pi = m.i.wrapping_mul(1_000_003).wrapping_add(n);
        if place.unit(pi, m.j, 51) >= 0.55 {
            return None;
        }
        let cell = PIN_MAIN * k;
        let r = PIN_RADIUS * k * (1.0 + 0.6 * place.unit(pi, m.j, 53));
        Some([
            (n as f64 + 0.5 + 0.6 * (place.unit(pi, m.j, 52) - 0.5)) * cell,
            0.4 * r * (place.unit(pi, m.j, 54) - 0.5),
            r,
            25.0 + 35.0 * place.unit(pi, m.j, 55),
        ])
    }

    /// Step TT2: a pinnacle cell of the side ridge `rk`: {along, offset, radius, height}, or None.
    pub(crate) fn side_pinnacle(&self, m: &Massif, north: bool, rk: i64, n: i64) -> Option<[f64; 4]> {
        let k = self.k;
        let place = &self.place;
        let pi = m.i.wrapping_mul(4_096).wrapping_add(rk).wrapping_mul(65_537).wrapping_add(n);
        let rj = m.j.wrapping_mul(2).wrapping_add(if north { 0 } else { 1 });
        if place.unit(pi, rj, 56) >= 0.45 {
            return None;
        }
        let cell = PIN_SIDE * k;
        let r = PIN_RADIUS * k * (1.0 + 0.6 * place.unit(pi, rj, 58));
        Some([
            (n as f64 + 0.5 + 0.6 * (place.unit(pi, rj, 57) - 0.5)) * cell,
            0.4 * r * (place.unit(pi, rj, 59) - 0.5),
            r,
            15.0 + 30.0 * place.unit(pi, rj, 60),
        ])
    }

    /// Step TT2: the fine relief of the massif at a column of valley j (moraines, gullies, scree cones, pinnacles).
    #[allow(clippy::too_many_arguments)]
    fn fine_relief(
        &self,
        m: &Massif,
        c: &mut Column,
        x: f64,
        z: f64,
        v: f64,
        un: f64,
        north: bool,
        high: f64,
        j: i64,
        q: f64,
        fw: f64,
        fl: f64,
        _rg: f64,
        mut h: f64,
        rock_w: f64,
    ) -> f64 {
        let k = self.k;
        let width = if north { m.wn } else { m.ws };
        let d = m.spacing;
        let hd = d / 2.0;
        let h0 = h;
        if let Some(mo) = self.moraine(m, north, j) {
            let mor = moraine_height(&mo, q, un, width, fw);
            if mor > 0.0 {
                h = max(h, fl + mor);
                c.moraine = h - h0;
            }
        }
        let window = gully_window(un, self.valley_cirque(m, north, j), rock_w);
        let mut cut = 0.0;
        let mut cone = 0.0;
        if window > 0.0 {
            let along = self.gully_along(x, z, un, width);
            let n0 = floor_long(along / (GULLY_SPACING * k));
            for sigma in [-1i32, 1] {
                let s = sigma as f64 * q - fw;
                if s < -40.0 * k {
                    continue;
                }
                let top = 1.0 - smoothstep(hd - fw - 60.0 * k, hd - fw - 15.0 * k, s);
                for n in n0.wrapping_sub(1)..=n0.wrapping_add(1) {
                    let Some(g) = self.gully(m, north, j, sigma, n) else {
                        continue;
                    };
                    let da = (along - g.center).abs();
                    let t = to_radians(g.slope).tan() / self.blocks_per_meter(fl + 200.0); // Java Math.tan
                    if s >= 0.0 && da < g.half_width {
                        let depth = h - (fl + 2.0 + t * s);
                        if depth > 0.0 {
                            let fade = 1.0 - smoothstep(0.7 * g.depth, g.depth, depth);
                            cut = max(cut, depth * bump(da, 0.0, g.half_width) * fade * window * top);
                        }
                    }
                    let apex_h = fl + 2.0 + t * g.apex;
                    let cone_w = window * top;
                    if cone_w > 0.0 {
                        let tc = to_radians(g.cone_slope).tan() / self.blocks_per_meter(fl + 100.0); // Java Math.tan
                        let cs = apex_h - tc * hypot(da, s - g.apex);
                        cone = max(cone, cone_w * (cs - fl));
                    }
                }
            }
        }
        h -= cut;
        c.gully = cut;
        if cone > 0.0 && fl + cone > h {
            c.scree = fl + cone - h;
            h = fl + cone;
        }
        let hp = smoothstep(0.5, 0.85, high) * rock_w * (1.0 - smoothstep(0.5, 0.62, un));
        let mut spike = 0.0;
        if hp > 0.0 {
            let r0 = PIN_RADIUS * k;
            let across = un * width;
            if across < 3.0 * r0 {
                let us = (if north { 1.0 } else { -1.0 }) * across;
                let p0 = floor_long(v / (PIN_MAIN * k));
                for n in p0.wrapping_sub(1)..=p0.wrapping_add(1) {
                    if let Some(p) = self.main_pinnacle(m, n) {
                        spike = max(spike, tower(p[3], p[2], hypot(v - p[0], us - p[1])));
                    }
                }
            }
            let to_ridge = hd - q.abs();
            if to_ridge < 3.0 * r0 && un > 0.04 {
                let rk = 2i64.wrapping_mul(j).wrapping_add(if q > 0.0 { 1 } else { -1 });
                let p0 = floor_long(across / (PIN_SIDE * k));
                for n in p0.wrapping_sub(1)..=p0.wrapping_add(1) {
                    if let Some(p) = self.side_pinnacle(m, north, rk, n) {
                        spike = max(spike, tower(p[3], p[2], hypot(across - p[0], to_ridge - p[1])));
                    }
                }
            }
            spike *= hp;
        }
        if spike > 0.0 {
            let hs = min(h + spike, max(h, m.summit + ROUGH));
            c.spike = hs - h;
            h = hs;
        }
        c.sharp = max(smoothstep(0.2, 1.0, c.spike), smoothstep(0.2, 1.0, cut));
        h
    }

    /// North of the massif: the trough, the foothills, the slope and the basin; step TT7 the foreland.
    #[allow(clippy::too_many_arguments)]
    fn north_profile(
        &self,
        m: &Massif,
        c: &mut Column,
        x: f64,
        z: f64,
        u0: f64,
        u: f64,
        v: f64,
        foot_n: f64,
        hills: f64,
        basin_edge: f64,
        edge: f64,
    ) -> f64 {
        let k = self.k;
        let a = u - m.wn;
        let basin;
        if m.foreland {
            let tilt = BASIN_TILT * min(1.0, m.gorge_distance(v) / m.half_length)
                + BASIN_TILT_NORTH * clamp((basin_edge - u) / (BASIN * k), 0.0, 1.0);
            basin = self.basin_floor(x, z, hills) + m.basin_raise + tilt;
        } else {
            basin = 640.0 + 45.0 * self.relief.at(x + 1_111.0, z + 2_222.0, 30_000.0 * k) + 8.0 * hills;
        }
        let top = 1_060.0 + 40.0 * hills;
        let foothills0 = TROUGH * k;
        let foothills_top = (TROUGH + 0.45 * FOOTHILLS) * k;
        let basin0 = (TROUGH + FOOTHILLS + SLOPE) * k;
        let mut h;
        if a < foothills0 {
            h = foot_n + 20.0 * hills;
            c.part = TatraPart::SUBTATRA_TROUGH;
        } else if a < foothills_top {
            h = foot_n + 20.0 * hills + (top - foot_n - 20.0 * hills) * smoothstep(foothills0, foothills_top, a);
            c.part = TatraPart::GUBALOWKA_FOOTHILLS;
        } else if a < basin0 {
            h = top + (basin - top) * smoothstep(foothills_top, basin0, a);
            c.part =
                if a < (TROUGH + FOOTHILLS) * k { TatraPart::GUBALOWKA_FOOTHILLS } else { TatraPart::PODHALE_BASIN };
        } else {
            h = basin;
            c.part = TatraPart::PODHALE_BASIN;
        }
        if m.foreland {
            h = self.foreland(m, c, x, z, u0, v, foreland_a(u, basin_edge, edge), basin, h, hills);
        }
        h
    }

    /// Step TT7: the floor of a closed basin without its tilt (m).
    fn basin_floor(&self, x: f64, z: f64, hills: f64) -> f64 {
        BASIN_FLOOR
            + BASIN_FLOOR_NOISE * self.relief.at(x + 1_111.0, z + 2_222.0, 30_000.0 * self.k)
            + BASIN_FLOOR_HILLS * hills
    }

    /// Step TT7: the foreland north of the basin at the distance `a` past its edge, with the gorges.
    #[allow(clippy::too_many_arguments)]
    fn foreland(
        &self,
        m: &Massif,
        c: &mut Column,
        x: f64,
        z: f64,
        u0: f64,
        v: f64,
        a: f64,
        basin: f64,
        h: f64,
        hills: f64,
    ) -> f64 {
        let k = self.k;
        let fo = &self.foreland;
        let rise = FL_RISE * k;
        let crest_end = (FL_RISE + FL_CREST) * k;
        let end = FORELAND * k;
        let crest = FL_CREST_H + FL_CREST_SPREAD * fo.fbm(x - 1_717.0, z + 2_929.0, 6_000.0 * k, 2, 0.5);
        let knobs = FL_KNOBS * fo.fbm(x + 3_131.0, z - 4_141.0, 1_400.0 * k, 2, 0.5);
        let foot = FL_FOOT_H + 40.0 * fo.at(x + 5_151.0, z + 6_161.0, 9_000.0 * k) + 8.0 * hills;
        let p;
        let mut fh = h;
        if a > 0.0 {
            if a < rise {
                p = smoothstep(0.0, rise, a);
                fh = basin + (crest - basin) * p;
            } else if a < crest_end {
                p = 1.0;
                fh = crest;
            } else {
                p = 1.0 - smoothstep(crest_end, end, a);
                let tail = foot - FL_TAIL * smoothstep(end, end + FADE_NORTH * k, a);
                fh = tail + (crest - tail) * p;
            }
            fh += knobs * p;
            c.outer = smoothstep(crest_end, crest_end + 0.5 * FL_OUTER * k, a);
            if a > 0.3 * rise {
                c.part = TatraPart::FORELAND;
            }
            c.profile = p;
        }
        let mouth = GORGE_MOUTH * k;
        if a > -mouth && !m.gorge_a.is_nan() {
            let sv = v + GORGE_MEANDER * k * fo.at(x + 7_171.0, z - 8_181.0, 4_000.0 * k);
            let sa = (sv - m.gorge_a).abs();
            let sb = if m.gorge_b.is_nan() { f64::INFINITY } else { (sv - m.gorge_b).abs() };
            let second = sb < sa;
            let wall = smoothstep(GORGE_FLOOR * k, (GORGE_FLOOR + GORGE_WALL) * k, min(sa, sb));
            if wall < 1.0 {
                let out = if second { m.out_b } else { m.out_a };
                let floor_out = if second { m.floor_b } else { m.floor_a };
                let d = u0 - self.gorge_mouth_u(m, if second { m.gorge_b } else { m.gorge_a });
                let floor0 = self.basin_floor(x, z, hills) + m.basin_raise - GORGE_MOUTH_DEPTH;
                c.gorge_floor = floor0 - (floor0 - floor_out) * clamp(d / out, 0.0, 1.0);
                c.gorge_cut =
                    smoothstep(-mouth, 0.0, a) * (1.0 - wall) * (1.0 - smoothstep(out, out + OUTLET_FADE * k, d));
                c.gorge_fill =
                    smoothstep(0.0, mouth, a) * (1.0 - wall) * (1.0 - smoothstep(out - OUTLET_FADE * k, out, d));
                if a > 0.0 {
                    c.profile *= wall;
                }
            }
        }
        fh
    }

    /// The massif between the main ridge (un = 0) and its foot (un = 1) on one side.
    #[allow(clippy::too_many_arguments)]
    fn massif_height(
        &self,
        m: &Massif,
        c: &mut Column,
        x: f64,
        z: f64,
        v: f64,
        t: f64,
        un: f64,
        north: bool,
        foot: f64,
        ms: f64,
        tg: f64,
    ) -> f64 {
        let place = &self.place;
        let relief = &self.relief;
        let geology = &self.geology;
        let d = m.spacing;
        let high = high_share(t);
        let crest = self.crest(m, t, x, z);
        let peak = (-((t - m.peak_t) / 0.07) * ((t - m.peak_t) / 0.07)).exp(); // Java Math.exp
        let phi_n = self.phi(m, v, x, z, m.phase_n);
        let phi_s = self.phi(m, v, x, z, m.phase_s);
        let q_n0 = phi_n - (phi_n + 0.5).floor();
        let q_s0 = phi_s - (phi_s + 0.5).floor();
        let g_n = (-(q_n0 / 0.2) * (q_n0 / 0.2)).exp(); // Java Math.exp
        let g_s = (-(q_s0 / 0.2) * (q_s0 / 0.2)).exp(); // Java Math.exp
        let pass_depth = lerp(high, 330.0, 190.0);
        let lowering = pass_depth * g_n * g_s * (1.0 - peak);
        let near = 1.0 - smoothstep(0.0, 0.3, un);
        let crest_eff = crest - lowering * near;
        c.pass = un < 0.04 && g_n * g_s > 0.5;
        let phi = if north { phi_n } else { phi_s };
        let j = floor_long(phi + 0.5);
        let q = (phi - j as f64) * d;
        let side_salt: i64 = if north { 0 } else { 1 };
        let vi = m.i.wrapping_mul(4_096).wrapping_add(j);
        let vj = m.j.wrapping_mul(2).wrapping_add(side_salt);
        let cirque = smoothstep(-0.04, 0.04, lerp(high, 0.75, 0.9) - place.unit(vi, vj, 21));
        let width_f = 0.8 + 0.4 * place.unit(vi, vj, 22);
        let uc = lerp(high, 0.15, 0.11) + 0.03 * (place.unit(vi, vj, 23) - 0.5);
        let head_drop = lerp(high, 330.0, 450.0) + 70.0 * place.unit(vi, vj, 24);
        let bowl_depth = 25.0 + 20.0 * place.unit(vi, vj, 25);
        let cf = crest_eff - head_drop;
        let mouth = foot;
        let mut fl;
        if un < uc {
            let xh = (uc - un) / uc;
            let wall_w = 0.85 * smoothstep(0.5, 0.85, high) * cirque;
            fl = cf + (crest_eff - cf) * lerp(wall_w, xh.powf(1.6), smoothstep(0.08, 0.7, xh)); // Java Math.pow
        } else {
            let xs = clamp(1.0 - (un - uc) / (1.0 - uc), 0.0, 1.0);
            fl = mouth + (cf - mouth) * stair(xs).powf(1.35); // Java Math.pow
        }
        let un_c = uc + 0.055;
        let mut fw = d * (0.045 + 0.06 * un) * width_f;
        if north {
            fw *= 1.0 - 0.45 * bump(un, 0.84, 0.12);
        }
        let fc = 0.17 * d;
        let mut r_c = f64::INFINITY;
        if cirque > 0.0 {
            fw += (fc - fw) * cirque * (-((un - un_c) / 0.08) * ((un - un_c) / 0.08)).exp(); // Java Math.exp
            r_c = hypot(q / fc, (un - un_c) / 0.075);
            if r_c < 1.0 {
                let b = 1.0 - r_c * r_c;
                fl -= cirque * bowl_depth * b * b;
            }
        }
        let hd = d / 2.0;
        let mut p = (q.abs() - fw) / max(1e-6, hd - fw);
        p = min(1.0, 0.5 * (p + (p * p + 0.0025).sqrt()));
        let wall = 1.0 - (1.0 - p) * (1.0 - p);
        let rs = (1.0 - min(un, 1.0).powf(2.5)).powf(0.8); // Java Math.pow (2x)
        let mut rg = foot + (crest_eff - foot) * rs + 200.0 * un * (1.0 - un) * relief.at(x + 3_210.0, z - 6_540.0, 1.2 * d);
        let mut giewont = 0.0;
        if north {
            let w_r = smoothstep(0.58, 0.8, un);
            let regle_top = 1_360.0 + 110.0 * relief.at(x - 1_357.0, z + 2_468.0, 0.25 * m.half_length);
            giewont = (-((t - m.giewont_t) / 0.05) * ((t - m.giewont_t) / 0.05)).exp(); // Java Math.exp
            let regle = foot
                + (regle_top - foot) * bump(un, 0.84, 0.15)
                + (1_885.0 - regle_top) * giewont * bump(un, 0.8, 0.1);
            rg = rg * (1.0 - w_r) + regle * w_r;
        }
        rg = max(rg, fl);
        let mut h = fl + (rg - fl) * wall;
        if giewont > 0.01 {
            h = max(h, foot + (1_885.0 - foot) * giewont * bump(un, 0.8, 0.1));
        }
        // Hanging valleys on part of the side ridges of the High Tatras, in the upper half.
        let phi_r = phi + 0.5;
        let jr = floor_long(phi_r + 0.5);
        let q2 = (phi_r - jr as f64) * d;
        let ri = m.i.wrapping_mul(4_096).wrapping_add(jr);
        if high > HANG_HIGH0 && place.unit(ri, vj, 26) < 0.45 && un > HANG_IN && un < 0.5 {
            let hang_depth = (150.0 + 70.0 * place.unit(ri, vj, 27))
                * smoothstep(HANG_IN, HANG_IN + 0.1, un)
                * (1.0 - smoothstep(0.3, 0.5, un))
                * smoothstep(HANG_HIGH0, HANG_HIGH1, high);
            let hf = rg - hang_depth;
            let fh = 0.035 * d;
            let mut p2 = (q2.abs() - fh) / (0.2 * d - fh);
            if p2 < 1.0 && hang_depth > 1.0 {
                p2 = min(1.0, 0.5 * (p2 + (p2 * p2 + 0.0025).sqrt()));
                let cut = hf + (rg - hf) * (1.0 - (1.0 - p2) * (1.0 - p2));
                if cut < h {
                    h = cut;
                    c.hanging = p2 < 0.15 && hang_depth > 60.0;
                }
            }
        }
        // Step TT2: the fine relief and the valley-local frame of the column.
        let rock_w = ms * (1.0 - smoothstep(0.96, 1.0, un + 0.03 * geology.at(x + 50.0, z, 800.0 * self.k)));
        c.north = north;
        c.valley = j;
        c.q = q;
        c.un = un;
        c.floor_half = fw;
        h = self.fine_relief(m, c, x, z, v, un, north, high, j, q, fw, fl, rg, h, rock_w);
        c.profile = wall * ms + 0.5 * (1.0 - ms);
        if ms > 0.5 {
            if cirque > 0.5 && r_c < 0.9 {
                c.landforms |= Landform::CIRQUE.bit();
            } else if q.abs() < fw * 1.15 && un > un_c + 0.08 && un < 0.98 {
                c.landforms |= Landform::U_VALLEY.bit();
            }
            if c.spike > PINNACLE_FORM {
                c.landforms |= Landform::PINNACLE.bit();
            }
            if c.gully > GULLY_FORM {
                c.landforms |= Landform::GULLY.bit();
            }
            if c.scree > SCREE_FORM {
                c.landforms |= Landform::SCREE.bit();
            }
            if c.moraine > MORAINE_FORM {
                c.landforms |= Landform::MORAINE.bit();
            }
        }
        let ridge = smoothstep(0.6, 0.85, wall) * (1.0 - smoothstep(0.9, 1.0, un));
        c.core = c.weight * ms * max(1.0 - smoothstep(0.45, 0.62, un), ridge);
        c.massif_share = c.weight * ms * (1.0 - smoothstep(0.92, 1.02, un));
        let rocky = rock_w > 0.5;
        if north && un > 0.66 + 0.05 * geology.at(x, z - 77.0, 1_500.0 * self.k) {
            c.part = TatraPart::REGLE;
            if rocky {
                let dolomite =
                    giewont < 0.3 && (geology.at(x + 900.0, z + 300.0, 1_200.0 * self.k) > 0.1 || h < 1_150.0);
                c.rock = Some(if dolomite { Substrate::DOLOMITE } else { Substrate::LIMESTONE });
            }
        } else if tg < -0.02 {
            c.part = TatraPart::WESTERN_TATRA;
            if rocky {
                let cover = north
                    && un > 0.25
                    && un < 0.62
                    && geology.fbm(x + 5_000.0, z, 1_800.0 * self.k, 2, 0.5) > 0.3;
                c.rock = Some(if cover { Substrate::LIMESTONE } else { Substrate::CRYSTALLINE });
            }
        } else if tg < 0.79 {
            c.part = TatraPart::HIGH_TATRA;
            if rocky {
                c.rock = Some(Substrate::GRANITE);
            }
        } else {
            c.part = TatraPart::BELIANSKE_TATRA;
            if rocky {
                c.rock = Some(Substrate::LIMESTONE);
            }
        }
        if ms < 0.5 {
            c.part = if north { TatraPart::SUBTATRA_TROUGH } else { TatraPart::SOUTH_FOOT };
        }
        foot + (h - foot) * ms
    }
}
