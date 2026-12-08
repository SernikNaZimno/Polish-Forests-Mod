//! `TatraWaters`: port of `pl.polishforests.worldgen.landscape.TatraWaters` (stage R2).
//!
//! Step TT2: the tarns of the Tatra massifs and their outlet brooks. A valley of a massif holds up to two tarns (one in
//! the bowl of its cirque, one behind its frontal moraine), each with a whole-meter level, an elliptic basin in the
//! valley-local frame and a bank ring; a tarn with an outlet has a sill and a brook running down the steepest slope
//! (step TT7) to a lower tarn or into the river network. Everything is a pure function of the world seed, cached per
//! valley side.
//!
//! Java holds back-references to the model and the field; here every method takes `m: &LandscapeModel` and reaches the
//! field with `m.tatra_field()`. The two `HashMap`s of the Java class (`Brook.cells`, the `visited` map of the brook
//! search) are only probed by key, never iterated, and every probe result is order-independent (a lexicographic minimum
//! over (distance, index), or an any-match), so the Rust `HashMap` gives the same results.

use super::cache::DirectCache;
use super::model::LandscapeModel;
use super::rivers::RiverHit;
use super::tatra_field::{Column, Massif, TatraField};
use crate::jmath::{atan2, clamp, floor_div, floor_int, floor_long, floor_mod, hypot, max, min, round, to_radians};
use crate::landscape::NO_WATER;
use crate::noise::{key, lerp, mix};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::Arc;

/// Width of the bank ring around a basin (m).
pub(crate) const RING: f64 = 3.0;
/// Half width of the outlet sill (m).
pub(crate) const SILL: f64 = 1.5;
/// Brook: half width of the channel, width of the bank kept at its level, step of its course (m).
pub(crate) const BROOK_HALF: f64 = 1.6;
pub(crate) const BROOK_BANK: f64 = 5.0;
/// Slope of the bank of a brook cut into the ground (m per m).
pub(crate) const BANK_SLOPE: f64 = 5.0;
pub(crate) const BROOK_STEP: f64 = 0.5;
/// Largest fall of the brook level between two steps (m) and the longest brook (steps; times the form scale).
pub(crate) const MAX_DROP: i32 = 2;
pub(crate) const MAX_STEPS: i32 = 6_000;
/// Step TT7: the steepest descent of a brook.
pub(crate) const FAN: [f64; 7] = [0.0, -20.0, 20.0, -40.0, 40.0, -60.0, 60.0];
pub(crate) const LOOK: f64 = 8.0;
pub(crate) const LOOK_EVERY: i32 = 4;
pub(crate) const TURN: f64 = 4.0;
pub(crate) const SELF_GAP: i32 = 40;
pub(crate) const NEAR_RIVER: f64 = 30.0;
/// Step TT7: the share of the cirque tarns and of the moraine tarns that try an outlet.
pub(crate) const OUTLET_CIRQUE: f64 = 0.95;
pub(crate) const OUTLET_MORAINE: f64 = 1.0;
/// Step TT7: the most points of the ring an outlet brook is tried from, and how far apart they are.
pub(crate) const OUTLET_TRIES: usize = 8;
pub(crate) const OUTLET_GAP: i32 = 2;
/// Step TT7: points on the ring searched for the outlet.
pub(crate) const RING_POINTS: i32 = 48;
/// Deepest cut of a brook below the ground (m) and the shortest brook (steps).
pub(crate) const GORGE: i32 = 30;
pub(crate) const MIN_STEPS: usize = 40;
/// Width of the belt around a tarn in which the columns record it as their standing water (m).
pub(crate) const BELT: f64 = 40.0;
/// Largest cut of a basin into the ground above its level at its center (m).
pub(crate) const MAX_CUT: f64 = 30.0;
/// Slope of the shore wall above the basin edge and of the outer face of the ring (m per m).
pub(crate) const WALL: f64 = 3.0;
pub(crate) const DAM: f64 = 1.5;
/// The shore wall steepens away from the edge (its slope doubles every WALL_BEND m).
pub(crate) const WALL_BEND: f64 = 8.0;
/// Depth of the brook channel under its level (blocks).
pub(crate) const BROOK_DEPTH: f64 = 1.2;
/// Round 1 of the review of TT2: the deepest ground under the bed and the highest raise of the ring (blocks).
pub(crate) const DEEPER: f64 = 2.5;
pub(crate) const RAISE: f64 = 5.0;

/// Java `Double.compare`.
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

/// Outlet brook (`TatraWaters.Brook`): the course (q across the valley axis, un from the main ridge, BROOK_STEP m apart)
/// and the level of each step, with a lattice of the steps for the columns.
#[derive(Debug)]
pub(crate) struct Brook {
    pub q: Vec<f64>,
    pub un: Vec<f64>,
    pub level: Vec<i32>,
    /// Whether the brook ends in the river network or a lower tarn (else in a closed pool above a steep step).
    pub joined: bool,
    #[allow(dead_code)] // part of the Java API, not read by the landscape model itself
    pub into_tarn: bool,
    pub width: f64,
    cells: HashMap<i64, Vec<i32>>,
}

impl Brook {
    /// Side of the lattice cells of the steps (m).
    const CELL: f64 = 7.0;

    fn new(q: Vec<f64>, un: Vec<f64>, level: Vec<i32>, joined: bool, into_tarn: bool, width: f64) -> Brook {
        let mut cells: HashMap<i64, Vec<i32>> = HashMap::new();
        for i in 0..q.len() {
            let k = Self::cell(q[i], un[i] * width);
            cells.entry(k).or_default().push(i as i32);
        }
        Brook { q, un, level, joined, into_tarn, width, cells }
    }

    fn cell(q: f64, along: f64) -> i64 {
        key(floor_long(q / Self::CELL), floor_long(along / Self::CELL), 0)
    }

    pub fn steps(&self) -> usize {
        self.q.len()
    }

    #[allow(dead_code)] // part of the Java API, not read by the landscape model itself
    pub fn joined(&self) -> bool {
        self.joined
    }

    /// The step nearest the valley-local point within `reach` m, as (index, distance, beyond), or None (`nearest`).
    pub fn nearest(&self, pq: f64, pun: f64, reach: f64) -> Option<(usize, f64, f64)> {
        let width = self.width;
        let pa = pun * width;
        let cq = floor_long(pq / Self::CELL);
        let ca = floor_long(pa / Self::CELL);
        let mut best: i64 = -1;
        let mut bd = reach;
        for dq in -1i64..=1 {
            for da in -1i64..=1 {
                let Some(a) = self.cells.get(&key(cq.wrapping_add(dq), ca.wrapping_add(da), 0)) else {
                    continue;
                };
                for &i in a {
                    let iu = i as usize;
                    let d = hypot(pq - self.q[iu], pa - self.un[iu] * width);
                    if d < bd || d == bd && (i as i64) < best {
                        bd = d;
                        best = i as i64;
                    }
                }
            }
        }
        if best < 0 {
            return None;
        }
        let best = best as usize;
        let n = self.q.len();
        let mut beyond = 0.0;
        if n > 1 && (best == n - 1 || best == 0) {
            let o = if best == 0 { 1 } else { n - 2 };
            let tq = self.q[best] - self.q[o];
            let ta = (self.un[best] - self.un[o]) * width;
            let tl = hypot(tq, ta);
            if tl > 1e-9 && ((pq - self.q[best]) * tq + (pa - self.un[best] * width) * ta) / tl > 0.5 * BROOK_STEP {
                beyond = 1.0;
            }
        }
        Some((best, bd, beyond))
    }
}

/// A tarn (`TatraWaters.Tarn`).
#[derive(Debug)]
pub(crate) struct Tarn {
    pub id: i64,
    #[allow(dead_code)] // part of the Java API, not read by the landscape model itself
    pub massif: Arc<Massif>,
    #[allow(dead_code)]
    pub north: bool,
    #[allow(dead_code)]
    pub valley: i64,
    pub moraine: bool,
    pub morskie: bool,
    pub un0: f64,
    pub aq: f64,
    pub bu: f64,
    pub level: i32,
    pub depth: f64,
    pub brook: Option<Arc<Brook>>,
    pub x: f64,
    pub z: f64,
    pub out_q: f64,
    pub out_a: f64,
}

impl Tarn {
    /// Step TT7: whether the valley-local offset (q, a) at the normalized radius r lies on the sill.
    pub fn on_sill(&self, q: f64, a: f64, r: f64) -> bool {
        if self.brook.is_none() || r <= 0.85 || r >= self.ring() {
            return false;
        }
        q * self.out_q + a * self.out_a > 0.0 && (q * self.out_a - a * self.out_q).abs() < SILL
    }

    /// Normalized radius of the basin ellipse at the valley-local point (1 on its edge).
    pub fn r(&self, q: f64, un: f64, width: f64) -> f64 {
        hypot(q / self.aq, (un - self.un0) * width / self.bu)
    }

    /// Normalized radius of the outer edge of the ring.
    pub fn ring(&self) -> f64 {
        1.0 + RING / min(self.aq, self.bu)
    }

    /// Distance from the basin edge at the normalized radius r (m, negative inside).
    pub fn edge(&self, r: f64) -> f64 {
        (r - 1.0) * min(self.aq, self.bu)
    }

    /// Bed of the basin at the normalized radius r below 1.
    pub fn bed(&self, r: f64) -> f64 {
        self.level as f64 - self.depth * max(0.0, 1.0 - r * r)
    }

    pub fn outlet(&self) -> bool {
        self.brook.is_some()
    }
}

/// The tarns of one valley side, down the valley, and the un range they and their brooks and belts touch.
#[derive(Debug)]
pub(crate) struct Valley {
    pub tarns: Vec<Arc<Tarn>>,
    pub un_min: f64,
    pub un_max: f64,
}

impl Valley {
    fn empty() -> Valley {
        Valley { tarns: Vec::new(), un_min: 0.0, un_max: -1.0 }
    }
}

/// What a column has of the tarns (`TatraWaters.Hit`).
#[derive(Clone, Debug)]
pub(crate) struct Hit {
    pub tarn: Option<Arc<Tarn>>,
    pub r: f64,
    pub sill: bool,
    /// Distance from the basin edge of the tarn (m).
    pub belt_distance: f64,
    pub brook_level: i32,
    pub brook_channel: bool,
    /// Distance across the brook from its axis relative to its half width.
    pub brook_q: f64,
}

impl Default for Hit {
    fn default() -> Self {
        Hit {
            tarn: None,
            r: f64::INFINITY,
            sill: false,
            belt_distance: f64::INFINITY,
            brook_level: NO_WATER,
            brook_channel: false,
            brook_q: 0.0,
        }
    }
}

impl Hit {
    /// The ground after the brook channel or bank and the tarn (`surface(double, double)`).
    pub fn surface(&self, surface: f64, brook_depth: f64) -> f64 {
        let mut s = surface;
        let brook = self.brook_level != NO_WATER;
        if brook && self.brook_channel {
            s = min(s, self.brook_level as f64 - brook_depth * max(0.0, 1.0 - self.brook_q * self.brook_q));
        }
        if self.tarn.is_some() {
            s = self.tarn_surface(s);
        }
        if brook && !self.brook_channel && !self.in_ring() {
            s = max(min(s, self.brook_level as f64 + BANK_SLOPE * BROOK_HALF * (self.brook_q - 1.0)), self.brook_level as f64);
        }
        s
    }

    /// Java private `tarn(double)`.
    fn tarn_surface(&self, mut s: f64) -> f64 {
        let tarn = self.tarn.as_ref().unwrap();
        let level = tarn.level;
        if self.r < 1.0 {
            return if self.sill { min(s, level as f64) } else { min(s, tarn.bed(self.r)) };
        }
        if self.sill {
            return level as f64;
        }
        let e = tarn.edge(self.r);
        s = min(s, self.wall(e));
        if self.in_ring() {
            return max(s, level as f64 + 0.5);
        }
        let dam = level as f64 + 0.5 - DAM * (e - RING);
        if dam <= s { s } else { min(dam, s + DAM * max(0.0, BELT - e)) }
    }

    /// The shore wall above the basin edge at the distance e from it (m).
    fn wall(&self, e: f64) -> f64 {
        self.tarn.as_ref().unwrap().level as f64 + 0.5 + WALL * e * (1.0 + e / WALL_BEND)
    }

    /// Whether the column lies in the basin or ring of its tarn or its ground is the shore wall.
    #[allow(dead_code)] // part of the Java API, not read by the landscape model itself
    pub fn steep_part(&self, surface: f64) -> bool {
        match &self.tarn {
            None => false,
            Some(t) => self.in_ring() || !self.sill && (surface - self.wall(t.edge(self.r))).abs() < 1e-6,
        }
    }

    /// Whether the column is inside the basin of its tarn.
    pub fn in_basin(&self) -> bool {
        self.tarn.is_some() && self.r < 1.0
    }

    /// Whether the column is in the basin or the ring of its tarn.
    pub fn in_ring(&self) -> bool {
        match &self.tarn {
            None => false,
            Some(t) => self.r < t.ring(),
        }
    }
}

pub(crate) struct TatraWaters {
    valleys: DirectCache<Valley>,
}

impl Default for TatraWaters {
    fn default() -> Self {
        Self::new()
    }
}

fn valley_i(m: &Massif, j: i64) -> i64 {
    m.i.wrapping_mul(4_096).wrapping_add(j)
}

fn valley_j(m: &Massif, north: bool) -> i64 {
    m.j.wrapping_mul(2).wrapping_add(if north { 0 } else { 1 })
}

/// Index of the first valley of a side whose axis may cross the massif proper.
pub(crate) fn first_valley(m: &Massif, north: bool) -> i64 {
    let phase = if north { m.phase_n } else { m.phase_s };
    floor_long(-m.half_length / m.spacing + phase - 1.0)
}

/// Index of the last valley of a side whose axis may cross the massif proper.
pub(crate) fn last_valley(m: &Massif, north: bool) -> i64 {
    let phase = if north { m.phase_n } else { m.phase_s };
    (m.half_length / m.spacing + phase + 1.0).ceil() as i64
}

/// The ground of a river probe: the terrain, raised to the bank level near a channel, the bed in it.
fn ground_of(r: &RiverHit) -> f64 {
    let mut g = r.terrain;
    if r.order > 0 && !r.in_channel() && g < r.bank_level {
        g = r.bank_level;
    }
    if r.order > 0 && r.in_channel() {
        g = min(g, r.channel_bottom);
    }
    g
}

/// The tarn of the list whose ring holds the valley-local point, or None.
fn ring_of(tarns: &[Arc<Tarn>], q: f64, un: f64, width: f64) -> Option<&Arc<Tarn>> {
    tarns.iter().find(|o| o.r(q, un, width) < o.ring())
}

fn self_key(q: f64, along: f64, cell: f64) -> i64 {
    key(floor_long(q / cell), floor_long(along / cell), 1)
}

/// Whether a step before `before` of the course lies within `reach` m of the valley-local point.
fn self_near(visited: &HashMap<i64, Vec<i32>>, steps: &[[f64; 5]], q: f64, along: f64, before: i32, reach: f64) -> bool {
    if before <= 0 {
        return false;
    }
    let cq = floor_long(q / reach);
    let ca = floor_long(along / reach);
    for a in -1i64..=1 {
        for b in -1i64..=1 {
            let Some(l) = visited.get(&key(cq.wrapping_add(a), ca.wrapping_add(b), 1)) else {
                continue;
            };
            for &i in l {
                let st = &steps[i as usize];
                if i < before && hypot(q - st[0], along - st[4]) < reach {
                    return true;
                }
            }
        }
    }
    false
}

impl TatraWaters {
    pub(crate) fn new() -> Self {
        TatraWaters { valleys: DirectCache::new(4_096) }
    }

    fn field<'a>(&self, m: &'a LandscapeModel) -> &'a TatraField {
        m.tatra_field().expect("TatraWaters without a TatraField")
    }

    /// The tarns of valley j of a side of the massif (cached).
    pub(crate) fn valley(&self, m: &LandscapeModel, massif: &Massif, north: bool, j: i64) -> Arc<Valley> {
        let vi = valley_i(massif, j);
        let vj = valley_j(massif, north);
        self.valleys.get(vi, vj, || self.build(m, vi, vj))
    }

    /// What the column of the massif has of the tarns and brooks of its valley, or None.
    pub(crate) fn hit(&self, m: &LandscapeModel, c: &Column) -> Option<Hit> {
        if c.un.is_nan() {
            return None;
        }
        let val = self.valley(m, &c.massif, c.north, c.valley);
        if c.un < val.un_min || c.un > val.un_max {
            return None;
        }
        let width = if c.north { c.massif.wn } else { c.massif.ws };
        let mut hit: Option<Hit> = None;
        for t in &val.tarns {
            let r = t.r(c.q, c.un, width);
            let edge = t.edge(r);
            if edge < BELT {
                let h = hit.get_or_insert_with(Hit::default);
                if edge < h.belt_distance {
                    h.tarn = Some(t.clone());
                    h.r = r;
                    h.belt_distance = edge;
                    h.sill = t.on_sill(c.q, (c.un - t.un0) * width, r);
                }
            }
            if let Some(b) = &t.brook {
                if let Some((at, dq, beyond)) = b.nearest(c.q, c.un, BROOK_HALF + BROOK_BANK) {
                    if !(at == 0 && beyond > 0.0) {
                        let h = hit.get_or_insert_with(Hit::default);
                        if h.brook_level == NO_WATER || b.level[at] > h.brook_level {
                            h.brook_level = b.level[at];
                            h.brook_channel = !(at == b.steps() - 1 && beyond > 0.0) && dq < BROOK_HALF;
                            h.brook_q = dq / BROOK_HALF;
                        }
                    }
                }
            }
        }
        hit
    }

    /// The tarns of a massif, both sides, in the order of the valleys.
    pub(crate) fn tarns(&self, m: &LandscapeModel, massif: &Massif) -> Vec<Arc<Tarn>> {
        let mut out = Vec::new();
        for north in [true, false] {
            let mut j = first_valley(massif, north);
            let last = last_valley(massif, north);
            while j <= last {
                out.extend(self.valley(m, massif, north, j).tarns.iter().cloned());
                j += 1;
            }
        }
        out
    }

    // ------------------------------------------------------------------ building

    fn build(&self, model: &LandscapeModel, vi: i64, vj: i64) -> Valley {
        let field = self.field(model);
        let mi = floor_div(vi.wrapping_add(2_048), 4_096);
        let j = vi.wrapping_sub(mi.wrapping_mul(4_096));
        let mj = floor_div(vj, 2);
        let north = floor_mod(vj, 2) == 0;
        let Some(m) = field.cell(model, mi, mj) else {
            return Valley::empty();
        };
        let width = if north { m.wn } else { m.ws };
        let mut tarns: Vec<Arc<Tarn>> = Vec::with_capacity(2);
        let mut cirque = self.cirque_tarn(model, field, &m, north, j, width, vi, vj);
        let moraine = self.moraine_tarn(model, field, &m, north, j, width, vi, vj);
        if let (Some(ci), Some(mo)) = (&cirque, &moraine) {
            if mo.un0 - mo.bu * mo.ring() / width < ci.un0 + (ci.bu * ci.ring() + 2.0 * BELT) / width {
                // Two basins of one valley never touch (their belts may): the moraine tarn holds the valley.
                cirque = None;
            }
        }
        if let Some(ci) = cirque {
            if self.dry(model, field, &m, north, j, width, &ci) && self.on_ground(model, field, &m, north, j, width, &ci) {
                tarns.push(Arc::new(ci));
            }
        }
        if let Some(mo) = moraine {
            if self.dry(model, field, &m, north, j, width, &mo) && self.on_ground(model, field, &m, north, j, width, &mo) {
                tarns.push(Arc::new(mo));
            }
        }
        if tarns.is_empty() {
            return Valley::empty();
        }
        // The outlet brooks (step TT7, TT2-o). `plain` holds the tarns without brooks (Java List.copyOf).
        let plain: Vec<Arc<Tarn>> = tarns.clone();
        for t in 0..tarns.len() {
            let tn = tarns[t].clone();
            let outlet = tn.morskie
                || field.draw(vi, vj, if tn.moraine { 69 } else { 68 })
                    < (if tn.moraine { OUTLET_MORAINE } else { OUTLET_CIRQUE });
            if outlet {
                let mut b: Option<Brook> = None;
                let mut oq = f64::NAN;
                let mut oa = f64::NAN;
                for theta in self.lowest_ring_points(model, field, &m, north, j, width, &tn) {
                    let ex = tn.aq * theta.cos(); // Java Math.cos
                    let ea = tn.bu * theta.sin(); // Java Math.sin
                    let len = hypot(ex, ea);
                    let tried = self.brook(model, field, &m, north, j, width, &tn, ex / len, ea / len, len, &plain);
                    if let Some(tr) = tried {
                        if b.is_none() || tr.joined {
                            b = Some(tr);
                            oq = ex / len;
                            oa = ea / len;
                        }
                    }
                    if b.as_ref().is_some_and(|b| b.joined) {
                        break;
                    }
                }
                tarns[t] = Arc::new(Tarn {
                    id: tn.id,
                    massif: m.clone(),
                    north,
                    valley: j,
                    moraine: tn.moraine,
                    morskie: tn.morskie,
                    un0: tn.un0,
                    aq: tn.aq,
                    bu: tn.bu,
                    level: tn.level,
                    depth: tn.depth,
                    brook: b.map(Arc::new),
                    x: tn.x,
                    z: tn.z,
                    out_q: oq,
                    out_a: oa,
                });
            }
        }
        let mut un_min = f64::INFINITY;
        let mut un_max = f64::NEG_INFINITY;
        let pad = (BROOK_HALF + BROOK_BANK + BROOK_STEP) / width;
        for t in &tarns {
            let reach = (t.bu + BELT + RING) / width;
            un_min = min(un_min, t.un0 - reach);
            un_max = max(un_max, t.un0 + reach);
            if let Some(b) = &t.brook {
                for &un in &b.un {
                    un_min = min(un_min, un - pad);
                    un_max = max(un_max, un + pad);
                }
            }
        }
        Valley { tarns, un_min, un_max }
    }

    /// The column of the massif at a valley-local point, or None when it lies off the valley (or the massif proper).
    fn column_at(
        &self,
        model: &LandscapeModel,
        field: &TatraField,
        m: &Massif,
        north: bool,
        j: i64,
        p: [f64; 2],
    ) -> Option<Column> {
        let c = field.column(model, p[0], p[1])?;
        // Java `c.massif != m` (reference equality of the cached record): compared by grid cell.
        if !c.massif.same(m) || c.north != north || c.valley != j || c.un.is_nan() || c.weight < 0.95 {
            return None;
        }
        Some(c)
    }

    /// The tarn in the bowl of the cirque of the valley, or None.
    #[allow(clippy::too_many_arguments)]
    fn cirque_tarn(
        &self,
        model: &LandscapeModel,
        field: &TatraField,
        m: &Arc<Massif>,
        north: bool,
        j: i64,
        width: f64,
        vi: i64,
        vj: i64,
    ) -> Option<Tarn> {
        if !field.valley_has_cirque(m, north, j) || field.draw(vi, vj, 61) >= lerp(field.valley_high(m, north, j), 0.5, 0.9) {
            return None;
        }
        let un_c = field.valley_cirque(m, north, j);
        let center = field.world(m, north, j, 0.0, un_c);
        self.column_at(model, field, m, north, j, center)?;
        let aq = 0.5 * 0.17 * m.spacing;
        let bu = 0.5 * 0.075 * width;
        let lip = field.world(m, north, j, 0.0, un_c + 0.6 * bu / width);
        let level = floor_int(min(
            model.land_elevation(lip[0], lip[1]),
            self.rim(model, field, m, north, j, 0.0, un_c, aq, bu, width) + 6.0,
        ));
        let cut = model.land_elevation(center[0], center[1]) - level as f64;
        if cut > MAX_CUT {
            return None;
        }
        let depth = (2.5 + 1.5 * field.draw(vi, vj, 66)) * field.form_scale() / field.blocks_per_meter(level as f64);
        Some(Tarn {
            id: mix(vi.wrapping_mul(31).wrapping_add(vj.wrapping_mul(17)).wrapping_add(1)),
            massif: m.clone(),
            north,
            valley: j,
            moraine: false,
            morskie: false,
            un0: un_c,
            aq,
            bu,
            level,
            depth,
            brook: None,
            x: center[0],
            z: center[1],
            out_q: f64::NAN,
            out_a: f64::NAN,
        })
    }

    /// The tarn behind the frontal moraine of the valley, or None.
    #[allow(clippy::too_many_arguments)]
    fn moraine_tarn(
        &self,
        model: &LandscapeModel,
        field: &TatraField,
        m: &Arc<Massif>,
        north: bool,
        j: i64,
        width: f64,
        vi: i64,
        vj: i64,
    ) -> Option<Tarn> {
        let mo = field.moraine(m, north, j)?;
        if !mo.morskie && field.draw(vi, vj, 63) >= lerp(field.valley_high(m, north, j), 0.3, 0.65) {
            return None;
        }
        let crest = field.world(m, north, j, 0.0, mo.un_m);
        self.column_at(model, field, m, north, j, crest)?;
        let mut level = floor_int(model.land_elevation(crest[0], crest[1]))
            .wrapping_sub(if mo.morskie { 3 } else { 2i32.wrapping_add((3.0 * field.draw(vi, vj, 64)) as i32) });
        let near = mo.un_m - 0.8 * mo.half_width / width;
        let mx = (if mo.morskie { 1_200.0 } else { 400.0 }) * field.k();
        let floor = field.valley_cirque(m, north, j) + 0.09;
        let mut far = near;
        let mut s = 3.0;
        while s <= mx {
            let un = near - s / width;
            if un < floor {
                break;
            }
            far = un;
            let p = field.world(m, north, j, 0.0, un);
            if model.land_elevation(p[0], p[1]) >= (level.wrapping_add(1)) as f64 {
                break;
            }
            s += 3.0;
        }
        far = max(floor, min(far, near - 120.0 * field.k() / width));
        let bu = (mo.un_m - far) * width / 2.0;
        if bu < 40.0 * field.k() {
            return None;
        }
        let un0 = (mo.un_m + far) / 2.0;
        let center = field.world(m, north, j, 0.0, un0);
        let c = self.column_at(model, field, m, north, j, center)?;
        let aq = (if mo.morskie { 1.6 } else { 1.1 }) * c.floor_half;
        level = level.min(floor_int(self.rim(model, field, m, north, j, 0.0, un0, aq, bu, width)).wrapping_add(2));
        let cut = model.land_elevation(center[0], center[1]) - level as f64;
        if cut > MAX_CUT {
            return None;
        }
        let depth = (if mo.morskie { 6.0 } else { 2.0 + 1.5 * field.draw(vi, vj, 67) }) * field.form_scale()
            / field.blocks_per_meter(level as f64);
        Some(Tarn {
            id: mix(vi.wrapping_mul(31).wrapping_add(vj.wrapping_mul(17)).wrapping_add(2)),
            massif: m.clone(),
            north,
            valley: j,
            moraine: true,
            morskie: mo.morskie,
            un0,
            aq,
            bu,
            level,
            depth,
            brook: None,
            x: center[0],
            z: center[1],
            out_q: f64::NAN,
            out_a: f64::NAN,
        })
    }

    /// Whether the basin with its ring lies off the channels of the river network.
    #[allow(clippy::too_many_arguments)]
    fn dry(&self, model: &LandscapeModel, field: &TatraField, m: &Massif, north: bool, j: i64, width: f64, t: &Tarn) -> bool {
        for a in -1i32..16 {
            let rr = if a < 0 { 0.0 } else { t.ring() };
            let th = 2.0 * PI * a.max(0) as f64 / 16.0;
            let p = field.world(m, north, j, t.aq * rr * th.cos(), t.un0 + t.bu * rr * th.sin() / width); // Java Math.cos, Math.sin
            let r = model.river_probe(p[0], p[1]);
            if r.order > 0 && (r.in_channel() || r.channel_dist < r.channel_width + 2.0 * RING) {
                return false;
            }
        }
        true
    }

    /// The ground of a column before the tarns (`ground(double, double)`).
    pub(crate) fn ground(&self, m: &LandscapeModel, x: f64, z: f64) -> f64 {
        ground_of(&m.river_probe(x, z))
    }

    /// Round 1 of the review of TT2: whether the basin lies on the ground, not over an incised river valley.
    #[allow(clippy::too_many_arguments)]
    fn on_ground(
        &self,
        model: &LandscapeModel,
        field: &TatraField,
        m: &Massif,
        north: bool,
        j: i64,
        width: f64,
        t: &Tarn,
    ) -> bool {
        let bpm = field.blocks_per_meter(t.level as f64);
        let low = t.level as f64 - t.depth - DEEPER / bpm;
        let raise = RAISE / bpm;
        let side = min(t.aq, t.bu);
        if self.ground(model, t.x, t.z) < low {
            return false;
        }
        let rs = [0.25, 0.5, 0.75, 1.0, t.ring()];
        let es = [6.0, 14.0, 24.0, 34.0];
        for a in 0..24 {
            let th = 2.0 * PI * a as f64 / 24.0;
            let cos = th.cos(); // Java Math.cos
            let sin = th.sin(); // Java Math.sin
            for &rr in &rs {
                let p = field.world(m, north, j, t.aq * rr * cos, t.un0 + t.bu * rr * sin / width);
                if self.ground(model, p[0], p[1]) < low {
                    return false;
                }
            }
            for &e in &es {
                let rr = 1.0 + e / side;
                let p = field.world(m, north, j, t.aq * rr * cos, t.un0 + t.bu * rr * sin / width);
                if t.level as f64 + 0.5 - DAM * (e - RING) - self.ground(model, p[0], p[1]) > raise {
                    return false;
                }
            }
        }
        true
    }

    /// The lowest ground on the edge of the basin ellipse (24 points).
    #[allow(clippy::too_many_arguments)]
    fn rim(
        &self,
        model: &LandscapeModel,
        field: &TatraField,
        m: &Massif,
        north: bool,
        j: i64,
        q0: f64,
        un0: f64,
        aq: f64,
        bu: f64,
        width: f64,
    ) -> f64 {
        let mut mn = f64::INFINITY;
        for a in 0..24 {
            let th = 2.0 * PI * a as f64 / 24.0;
            let p = field.world(m, north, j, q0 + aq * th.cos(), un0 + bu * th.sin() / width); // Java Math.cos, Math.sin
            mn = min(mn, model.land_elevation(p[0], p[1]));
        }
        mn
    }

    /// Step TT7 (TT2-o): the ellipse angles of the lowest points of the outer edge of the ring on its down-valley half.
    #[allow(clippy::too_many_arguments)]
    fn lowest_ring_points(
        &self,
        model: &LandscapeModel,
        field: &TatraField,
        m: &Massif,
        north: bool,
        j: i64,
        width: f64,
        t: &Tarn,
    ) -> Vec<f64> {
        let rr = t.ring();
        let half = (RING_POINTS / 2) as usize;
        let mut g = vec![0.0f64; half];
        let mut order: Vec<usize> = Vec::with_capacity(half - 1);
        for (a, ga) in g.iter_mut().enumerate().skip(1) {
            let th = 2.0 * PI * a as f64 / RING_POINTS as f64;
            let p = field.world(m, north, j, t.aq * rr * th.cos(), t.un0 + t.bu * rr * th.sin() / width); // Java Math.cos, Math.sin
            *ga = self.ground(model, p[0], p[1]);
            order.push(a);
        }
        // Java Arrays.sort (stable) with the comparator `x == y ? 0 : g[x] != g[y] ? Double.compare : Integer.compare`.
        order.sort_by(|&x, &y| {
            if x == y {
                Ordering::Equal
            } else if g[x] != g[y] {
                dcmp(g[x], g[y])
            } else {
                x.cmp(&y)
            }
        });
        let mut out: Vec<f64> = Vec::with_capacity(OUTLET_TRIES);
        let mut taken = [0i32; OUTLET_TRIES];
        for &a in &order {
            let a = a as i32;
            let mut far = true;
            for &tk in taken.iter().take(out.len()) {
                far &= (a - tk).abs() >= OUTLET_GAP;
            }
            if far {
                taken[out.len()] = a;
                out.push(2.0 * PI * a as f64 / RING_POINTS as f64);
                if out.len() == OUTLET_TRIES {
                    break;
                }
            }
        }
        out
    }

    /// The outlet brook of the tarn (step TT7, TT2-o), or None.
    #[allow(clippy::too_many_arguments)]
    fn brook(
        &self,
        model: &LandscapeModel,
        field: &TatraField,
        m: &Massif,
        north: bool,
        j: i64,
        width: f64,
        t: &Arc<Tarn>,
        dq: f64,
        da: f64,
        len: f64,
        tarns: &[Arc<Tarn>],
    ) -> Option<Brook> {
        let mut q = dq * len * t.ring() + 0.5 * dq;
        let mut along = t.un0 * width + da * len * t.ring() + 0.5 * da;
        let mut heading = atan2(da, dq);
        let mut target = heading;
        let half_valley = 0.5 * m.spacing;
        let max_steps = round(MAX_STEPS as f64 * field.form_scale()) as i32;
        // Each step: q, un, the level so far, the floor of the ground less a meter, the along coordinate (m).
        let mut steps: Vec<[f64; 5]> = Vec::new();
        let mut visited: HashMap<i64, Vec<i32>> = HashMap::new();
        let self_reach = 2.0 * BROOK_HALF + BROOK_BANK;
        let mut last: i32 = t.level.wrapping_sub(1);
        let mut joined = false;
        let mut into_tarn = false;
        let mut floor_level: i32 = NO_WATER;
        let turn = to_radians(TURN);
        let mut i: i32 = 0;
        while i < max_steps {
            let un = along / width;
            if un > 0.97 || un < 0.0 || q.abs() > half_valley {
                break;
            }
            if let Some(other) = ring_of(tarns, q, un, width) {
                // Java `other != t`: reference equality (`tarns` holds the same Arcs as the tarn list).
                if !Arc::ptr_eq(other, t) && other.level < t.level {
                    joined = true;
                    into_tarn = true;
                    floor_level = other.level;
                }
                break;
            }
            let p = field.world(m, north, j, q, un);
            let c = self.column_at(model, field, m, north, j, p);
            if c.is_none() || self_near(&visited, &steps, q, along, i - SELF_GAP, self_reach) {
                break;
            }
            let r = model.river_probe(p[0], p[1]);
            let mut ground = r.terrain;
            if r.order > 0 && !r.in_channel() && ground < r.bank_level {
                ground = r.bank_level;
            }
            if r.order > 0 && r.in_channel() {
                ground = min(ground, r.channel_bottom);
            }
            last = last.min(floor_int(ground).wrapping_sub(1));
            steps.push([q, un, last as f64, ground.floor() - 1.0, along]);
            visited.entry(self_key(q, along, self_reach)).or_default().push(i);
            if r.order > 0 && r.in_channel() {
                joined = true;
                floor_level = r.water_level;
                break;
            }
            if r.order > 0 && r.channel_dist < NEAR_RIVER {
                // The river is near: head for its channel.
                let mut best_d = r.channel_dist;
                for f in FAN {
                    let h = heading + to_radians(f);
                    let pq = field.world(m, north, j, q + LOOK * h.cos(), (along + LOOK * h.sin()) / width); // Java Math.cos, Math.sin
                    let hh = model.river_probe(pq[0], pq[1]);
                    let d = if hh.order <= 0 {
                        f64::INFINITY
                    } else if hh.in_channel() {
                        -1.0
                    } else {
                        hh.channel_dist
                    };
                    if d < best_d && ground_of(&hh) <= last.wrapping_add(GORGE) as f64 {
                        best_d = d;
                        target = h;
                    }
                }
            } else if i % LOOK_EVERY == 0 {
                // The steepest descent: the lowest ground a look ahead among the headings of the fan.
                let mut lowest = f64::INFINITY;
                let own = t.r(q, un, width);
                target = heading;
                for f in FAN {
                    let h = heading + to_radians(f);
                    let lq = q + LOOK * h.cos(); // Java Math.cos
                    let lun = (along + LOOK * h.sin()) / width; // Java Math.sin
                    if lq.abs() > half_valley || t.r(lq, lun, width) < own || ring_of(tarns, lq, lun, width).is_some() {
                        continue;
                    }
                    let pq = field.world(m, north, j, lq, lun);
                    let g = self.ground(model, pq[0], pq[1]);
                    if g < lowest && g <= last.wrapping_add(GORGE) as f64 {
                        lowest = g;
                        target = h;
                    }
                }
                if lowest == f64::INFINITY {
                    // A dead end: every way on rises more than it could cut through.
                    break;
                }
            }
            let diff = atan2((target - heading).sin(), (target - heading).cos()); // Java Math.sin, Math.cos
            heading += clamp(diff, -turn, turn);
            q += BROOK_STEP * heading.cos(); // Java Math.cos
            along += BROOK_STEP * heading.sin(); // Java Math.sin
            i += 1;
        }
        if steps.is_empty() || !joined || floor_level >= t.level {
            return None;
        }
        let n = steps.len();
        let mut qs = vec![0.0f64; n];
        let mut uns = vec![0.0f64; n];
        let mut levels = vec![0i32; n];
        for i in 0..n {
            qs[i] = steps[i][0];
            uns[i] = steps[i][1];
            // Never below the water the brook enters (a river or the next tarn).
            levels[i] = (steps[i][2] as i32).max(floor_level);
        }
        levels[n - 1] = levels[n - 1].min(floor_level.wrapping_add(MAX_DROP));
        for i in (0..n - 1).rev() {
            levels[i] = levels[i].min(levels[i + 1].wrapping_add(MAX_DROP));
        }
        let mut end = n;
        for i in 0..n {
            if steps[i][3] - levels[i] as f64 > GORGE as f64 {
                end = i;
                break;
            }
        }
        if end < n {
            if end < MIN_STEPS {
                return None;
            }
            qs.truncate(end);
            uns.truncate(end);
            levels.truncate(end);
            return Some(Brook::new(qs, uns, levels, false, false, width));
        }
        Some(Brook::new(qs, uns, levels, joined, into_tarn, width))
    }
}
