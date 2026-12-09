//! `RootPlan` and `RootVoxels` (step I1): the root flares over the ground and the root system in the soil of one tree,
//! a pure function of the request. A line-by-line port; `Math.cos`/`sin` of the Java code are fdlibm here (see
//! [`crate::fdlibm`]), `Math.atan2` and `Math.IEEEremainder` are `StrictMath` in Java too.

use super::species_shape::SpeciesShape;
use super::stand_map::{AgeClass, CrownLayer};
use super::tree_request::{Ground, Trunks, UNKNOWN};
use super::tree_voxels::{self as tv};
use crate::fdlibm;
use crate::habitat::Species;
use crate::jmath;
use crate::noise::{self, Noise};
use std::cell::RefCell;
use std::f64::consts::PI;

/// Salt of the root hash.
pub const SALT: &str = "feature.tree.roots";
/// Largest horizontal distance of a root from the trunk column, blocks.
pub const REACH: i32 = 8;
/// Longest root flare, blocks.
pub const FLARE_LENGTH: i32 = 4;
pub const MAX_FLARE_STAGE: i32 = FLARE_LENGTH;
/// Least trunk base radius (px) of a tree with root flares.
pub const FLARE_BASE: i32 = 4;
/// Blocks of ground above every root cell outside the trunk column.
pub const COVER: i32 = 2;
/// Deepest root cell below the top of its column.
pub const MAX_DEPTH: i32 = 6;
/// Largest difference of the ground of a root's column from the trunk's ground, blocks.
pub const MAX_STEP: i32 = 6;
/// Share of the soil cells next to a root that become rooted dirt (step O2).
pub const DIRT_SHARE: f64 = 0.15;
/// The share of rooted dirt before step O2.
pub const LEGACY_DIRT_SHARE: f64 = 0.3;

fn lateral_jitter() -> f64 {
    jmath::to_radians(30.0)
}

fn wander() -> f64 {
    jmath::to_radians(15.0)
}

fn outward() -> f64 {
    jmath::to_radians(60.0)
}

/// Root habit of a species.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Habit {
    pub flares_min: i32,
    pub flares_max: i32,
    pub flare_length: i32,
    pub laterals_min: i32,
    pub laterals_max: i32,
    pub spread: f64,
    pub lateral_depth: i32,
    pub depth: i32,
    pub tap: i32,
    pub sinkers: bool,
}

#[allow(clippy::too_many_arguments)]
const fn hb(a: i32, b: i32, c: i32, d: i32, e: i32, spread: f64, f: i32, g: i32, tap: i32, sinkers: bool) -> Habit {
    Habit {
        flares_min: a,
        flares_max: b,
        flare_length: c,
        laterals_min: d,
        laterals_max: e,
        spread,
        lateral_depth: f,
        depth: g,
        tap,
        sinkers,
    }
}

/// Step F4: the root habit on the peat of a bog.
pub fn on_peat(h: Habit) -> Habit {
    Habit { lateral_depth: h.lateral_depth.min(COVER), depth: h.depth.min(COVER + 1), tap: 0, sinkers: false, ..h }
}

/// The root habit of a species (panics for a species without one, as Java throws).
pub fn habit(species: Species) -> Habit {
    use Species as S;
    match species {
        S::OAK => hb(4, 6, 3, 4, 6, 0.8, 3, 5, 4, true),
        S::BEECH => hb(4, 6, 3, 5, 7, 0.85, 3, 4, 0, true),
        S::LINDEN => hb(4, 6, 3, 5, 7, 0.8, 3, 4, 0, true),
        S::HORNBEAM => hb(4, 6, 2, 5, 6, 0.75, 3, 4, 0, true),
        S::NORWAY_MAPLE => hb(3, 5, 2, 4, 6, 0.75, 3, 4, 2, true),
        S::ASH => hb(3, 5, 2, 4, 6, 0.8, 3, 4, 3, false),
        S::SPRUCE => hb(4, 6, 4, 6, 8, 1.0, 2, 2, 0, false),
        S::SCOTS_PINE => hb(0, 3, 1, 3, 5, 0.75, 3, 3, 5, false),
        S::BIRCH => hb(0, 3, 1, 4, 5, 0.65, 2, 3, 0, false),
        S::BLACK_ALDER => hb(3, 5, 2, 5, 7, 0.75, 2, 3, 0, false),
        S::ELM => hb(4, 6, 3, 4, 6, 0.85, 3, 4, 3, true),
        S::FIR => hb(4, 6, 3, 5, 7, 0.9, 3, 5, 4, true),
        S::SYCAMORE_MAPLE => hb(4, 6, 3, 5, 7, 0.8, 3, 4, 2, true),
        S::WHITE_WILLOW => hb(4, 6, 3, 5, 7, 0.9, 2, 3, 0, false),
        S::POPLAR => hb(5, 7, 4, 5, 7, 1.0, 2, 4, 2, true),
        S::GRAY_ALDER => hb(2, 4, 2, 5, 7, 0.8, 2, 3, 0, false),
        S::ROWAN => hb(2, 4, 1, 4, 6, 0.7, 2, 3, 0, false),
        S::STONE_PINE => hb(3, 5, 2, 4, 6, 0.85, 3, 4, 3, true),
        S::LARCH => hb(3, 5, 3, 4, 6, 0.85, 3, 5, 4, true),
        _ => panic!("no root habit for {}", species.name()),
    }
}

/// What may grow at a trunk candidate (`RootPlan.Kinds`).
pub trait RootKinds {
    fn kind(&self, x: i32, z: i32) -> i32;
}

pub const NO_ROOTS: i32 = 0;
pub const ROOTS: i32 = 1;
pub const FLARES: i32 = 2;

/// The kind of a tree of a layer and age class.
pub fn kind_of(layer: CrownLayer, age: AgeClass) -> i32 {
    if layer == CrownLayer::REGENERATION {
        NO_ROOTS
    } else if layer == CrownLayer::CANOPY && age != AgeClass::POLE_STAGE {
        FLARES
    } else {
        ROOTS
    }
}

/// The request of the root planner.
#[derive(Clone, Copy)]
pub struct RootRequest<'a> {
    pub species: Species,
    pub layer: CrownLayer,
    pub age: AgeClass,
    pub world_seed: i64,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub base_radius: i32,
    pub ground: &'a dyn Ground,
    pub trunks: Option<&'a dyn Trunks>,
    pub kinds: Option<&'a dyn RootKinds>,
    pub peat: bool,
}

/// Whether a species has a root habit.
pub fn supported(species: Species) -> bool {
    SpeciesShape::supported(species)
}

fn salt(species: Species, layer: CrownLayer, age: AgeClass) -> i64 {
    ((species.ordinal() as i64) << 8) | ((layer.ordinal() as i64) << 4) | age.ordinal() as i64
}

fn root_noise(world_seed: i64) -> Noise {
    Noise::new(world_seed).derive(SALT)
}

fn collar_radius(layer: CrownLayer, base_radius: i32) -> i32 {
    jmath::clamp_i(base_radius.min(7), 1, if layer == CrownLayer::CANOPY { 5 } else { 2 })
}

/// SplitMix random numbers from a seed (`RootPlan.Random`, also the dead wood planner's sequence).
#[derive(Clone, Copy, Debug)]
pub struct SplitMix {
    state: i64,
}

impl SplitMix {
    pub fn new(seed: i64) -> Self {
        SplitMix { state: seed }
    }

    pub fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15u64 as i64);
        ((noise::mix(self.state) as u64) >> 11) as f64 * (1.0 / 9007199254740992.0)
    }
}

/// The lateral roots of a tree: per lateral its azimuth (radians), horizontal length (blocks) and first radius (px).
pub fn laterals(species: Species, layer: CrownLayer, age: AgeClass, world_seed: i64, x: i32, z: i32, base_radius: i32) -> Vec<[f64; 3]> {
    let h = habit(species);
    let mut rnd = SplitMix::new(root_noise(world_seed).hash_salt(x as i64, z as i64, salt(species, layer, age) ^ 0x1A7E_0000_0000));
    let young = age == AgeClass::POLE_STAGE || layer != CrownLayer::CANOPY;
    let n = if young {
        2 + (rnd.next() * 2.0) as i32
    } else {
        h.laterals_min + (rnd.next() * (h.laterals_max - h.laterals_min + 1) as f64) as i32
    };
    let crown = SpeciesShape::expect(species).crown_radius.get(age) as f64 * if layer == CrownLayer::CANOPY { 1.0 } else { 0.7 };
    let collar = collar_radius(layer, base_radius);
    let a0 = rnd.next() * 2.0 * PI;
    let mut out = Vec::with_capacity(n as usize);
    for i in 0..n {
        let azimuth = a0 + 2.0 * PI * i as f64 / n as f64 + lateral_jitter() * (2.0 * rnd.next() - 1.0);
        let length = jmath::clamp(
            h.spread * crown * (0.6 + 0.6 * rnd.next()) * if young { 0.6 } else { 1.0 },
            2.0,
            REACH as f64,
        );
        let radius = jmath::clamp_i(collar - 1 - (i % 2), 1, if young { 1 } else { 3 });
        out.push([azimuth, length, radius as f64]);
    }
    out
}

/// Directions as [`tv::DOWN`] … [`tv::EAST`] from a unit step (`RootPlan.TreeVoxelsDirs`).
fn dir_of(dx: i32, dy: i32, dz: i32) -> i32 {
    if dy < 0 {
        tv::DOWN
    } else if dy > 0 {
        tv::UP
    } else if dz < 0 {
        tv::NORTH
    } else if dz > 0 {
        tv::SOUTH
    } else if dx < 0 {
        tv::WEST
    } else {
        tv::EAST
    }
}

/// Packs a root offset (`RootVoxels.pack`: dy shifted by [`DY`]).
pub fn pack(dx: i32, dy: i32, dz: i32) -> i32 {
    tv::pack(dx, dy + DY, dz)
}

pub fn unpack_x(p: i32) -> i32 {
    tv::unpack_x(p)
}

pub fn unpack_y(p: i32) -> i32 {
    tv::unpack_y(p) - DY
}

pub fn unpack_z(p: i32) -> i32 {
    tv::unpack_z(p)
}

/// Offset of dy in the packed positions of the roots.
pub const DY: i32 = 512;
/// Kinds of a root block.
pub const ROOT: i32 = 0;
pub const EXPOSED: i32 = 1;

/// Output of the root planner: flares, roots and rooted dirt, relative to the trunk base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootVoxels {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub flare: Vec<i32>,
    pub flare_radius: Vec<i8>,
    pub flare_parent: Vec<i8>,
    pub flare_parent_index: Vec<i32>,
    pub root: Vec<i32>,
    pub root_radius: Vec<i8>,
    pub root_parent: Vec<i8>,
    pub root_parent_index: Vec<i32>,
    pub root_kind: Vec<i8>,
    pub dirt: Vec<i32>,
}

impl RootVoxels {
    fn empty(x: i32, y: i32, z: i32) -> Self {
        RootVoxels {
            x,
            y,
            z,
            flare: vec![],
            flare_radius: vec![],
            flare_parent: vec![],
            flare_parent_index: vec![],
            root: vec![],
            root_radius: vec![],
            root_parent: vec![],
            root_parent_index: vec![],
            root_kind: vec![],
            dirt: vec![],
        }
    }

    pub fn is_empty(&self) -> bool {
        self.flare.is_empty() && self.root.is_empty() && self.dirt.is_empty()
    }
}

thread_local! {
    static WORKSPACE: RefCell<Workspace> = RefCell::new(Workspace::new());
}

/// Plans the roots of the request (share of rooted dirt [`DIRT_SHARE`]).
pub fn plan(r: &RootRequest) -> RootVoxels {
    plan_with_share(r, DIRT_SHARE)
}

/// Plans the roots of the request with another share of rooted dirt.
pub fn plan_with_share(r: &RootRequest, dirt_share: f64) -> RootVoxels {
    WORKSPACE.with(|w| w.borrow_mut().plan(r, dirt_share))
}

const SIDE: i32 = 2 * REACH + 1;
const DEPTH_OFF: i32 = 16;
const HEIGHT: i32 = 24;
const CELLS: usize = (SIDE * SIDE * HEIGHT) as usize;
const NONE: u8 = 0;
const C_ROOT: u8 = 1;
const C_DIRT: u8 = 2;
const C_FLARE: u8 = 3;
const FACES: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];
const SIX: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

fn col(dx: i32, dz: i32) -> usize {
    ((dx + REACH) * SIDE + dz + REACH) as usize
}

fn in_reach(dx: i32, dz: i32) -> bool {
    dx.abs() <= REACH && dz.abs() <= REACH
}

fn in_disc(dx: i32, dz: i32) -> bool {
    dx * dx + dz * dz <= REACH * REACH
}

fn cell_of(dx: i32, dy: i32, dz: i32) -> usize {
    col(dx, dz) * HEIGHT as usize + (dy + DEPTH_OFF) as usize
}

fn in_box(dx: i32, dy: i32, dz: i32) -> bool {
    in_reach(dx, dz) && dy >= -DEPTH_OFF && dy < HEIGHT - DEPTH_OFF
}

struct Workspace {
    stamp: Vec<i32>,
    cell: Vec<u8>,
    index: Vec<i32>,
    current: i32,
    column_stamp: Vec<i32>,
    column_top: Vec<i32>,
    owned: Vec<u8>,
    kx: Vec<i32>,
    kz: Vec<i32>,
    kd: Vec<i32>,
    kk: Vec<i32>,
    f_pos: Vec<i32>,
    f_radius: Vec<i8>,
    f_parent: Vec<i8>,
    f_parent_index: Vec<i32>,
    r_pos: Vec<i32>,
    r_radius: Vec<i32>,
    r_parent: Vec<i8>,
    r_parent_index: Vec<i32>,
    r_kind: Vec<i8>,
    d_pos: Vec<i32>,
    top0: i32,
    rnd: SplitMix,
    cell_seed: i64,
    dirt_share: f64,
    path: Vec<i32>,
    sx: i32,
    sz: i32,
    sy: i32,
    s_prev: i32,
    last_dx: i32,
    last_dz: i32,
}

impl Workspace {
    fn new() -> Self {
        let cols = (SIDE * SIDE) as usize;
        Workspace {
            stamp: vec![0; CELLS],
            cell: vec![0; CELLS],
            index: vec![0; CELLS],
            current: 0,
            column_stamp: vec![0; cols],
            column_top: vec![0; cols],
            owned: vec![0; cols],
            kx: Vec::new(),
            kz: Vec::new(),
            kd: Vec::new(),
            kk: Vec::new(),
            f_pos: Vec::new(),
            f_radius: Vec::new(),
            f_parent: Vec::new(),
            f_parent_index: Vec::new(),
            r_pos: Vec::new(),
            r_radius: Vec::new(),
            r_parent: Vec::new(),
            r_parent_index: Vec::new(),
            r_kind: Vec::new(),
            d_pos: Vec::new(),
            top0: 0,
            rnd: SplitMix::new(0),
            cell_seed: 0,
            dirt_share: DIRT_SHARE,
            path: Vec::new(),
            sx: 0,
            sz: 0,
            sy: 0,
            s_prev: 0,
            last_dx: 0,
            last_dz: 0,
        }
    }

    fn plan(&mut self, r: &RootRequest, share: f64) -> RootVoxels {
        self.dirt_share = share;
        self.current = self.current.wrapping_add(1);
        if self.current == 0 {
            self.stamp.fill(0);
            self.column_stamp.fill(0);
            self.current = 1;
        }
        self.f_pos.clear();
        self.f_radius.clear();
        self.f_parent.clear();
        self.f_parent_index.clear();
        self.r_pos.clear();
        self.r_radius.clear();
        self.r_parent.clear();
        self.r_parent_index.clear();
        self.r_kind.clear();
        self.d_pos.clear();
        if r.layer == CrownLayer::REGENERATION || !supported(r.species) {
            return RootVoxels::empty(r.x, r.y, r.z);
        }
        self.top0 = r.y - 1;
        if self.top(r, 0, 0) != self.top0 {
            return RootVoxels::empty(r.x, r.y, r.z);
        }
        let h = root_noise(r.world_seed).hash_salt(r.x as i64, r.z as i64, salt(r.species, r.layer, r.age));
        self.rnd = SplitMix::new(h);
        self.cell_seed = noise::mix(h ^ 0x2545F4914F6CDD1D);
        self.candidates(r);
        let habit = if r.peat { on_peat(habit(r.species)) } else { habit(r.species) };
        let base = r.base_radius.min(7);
        self.flares(r, &habit, base);
        self.underground(r, &habit, base);
        self.exposure(r);
        self.rooted_dirt(r);
        RootVoxels {
            x: r.x,
            y: r.y,
            z: r.z,
            flare: self.f_pos.clone(),
            flare_radius: self.f_radius.clone(),
            flare_parent: self.f_parent.clone(),
            flare_parent_index: self.f_parent_index.clone(),
            root: self.r_pos.clone(),
            root_radius: self.r_radius.iter().map(|&v| v as i8).collect(),
            root_parent: self.r_parent.clone(),
            root_parent_index: self.r_parent_index.clone(),
            root_kind: self.r_kind.clone(),
            dirt: self.d_pos.clone(),
        }
    }

    // ------------------------------------------------------------------ columns

    fn top(&mut self, r: &RootRequest, dx: i32, dz: i32) -> i32 {
        let c = col(dx, dz);
        if self.column_stamp[c] != self.current {
            self.column_stamp[c] = self.current;
            self.column_top[c] = r.ground.top(r.x + dx, r.z + dz);
            self.owned[c] = 0;
        }
        let t = self.column_top[c];
        if t == UNKNOWN || (t - (r.y - 1)).abs() > MAX_STEP {
            return UNKNOWN;
        }
        t
    }

    fn candidates(&mut self, r: &RootRequest) {
        self.kx.clear();
        self.kz.clear();
        self.kd.clear();
        self.kk.clear();
        let Some(trunks) = r.trunks else { return };
        let reach = 2 * REACH + 1;
        // The kinds are asked after the visit (a session view cannot answer them inside its own visit); they are pure.
        let (kx, kz, kd) = (&mut self.kx, &mut self.kz, &mut self.kd);
        trunks.for_each(r.x - reach, r.z - reach, r.x + reach, r.z + reach, &mut |cx, cz| {
            if cx == r.x && cz == r.z {
                return;
            }
            kx.push(cx - r.x);
            kz.push(cz - r.z);
            kd.push((cx - r.x) * (cx - r.x) + (cz - r.z) * (cz - r.z));
        });
        for i in 0..self.kx.len() {
            self.kk.push(match r.kinds {
                None => FLARES,
                Some(k) => k.kind(r.x + self.kx[i], r.z + self.kz[i]) as i8 as i32,
            });
        }
        let n = self.kx.len();
        for i in 1..n {
            let x = self.kx[i];
            let z = self.kz[i];
            let d = self.kd[i];
            let k = self.kk[i];
            let mut j = i as i32 - 1;
            while j >= 0 {
                let ju = j as usize;
                if !(self.kd[ju] > d || self.kd[ju] == d && (self.kx[ju] > x || self.kx[ju] == x && self.kz[ju] > z)) {
                    break;
                }
                self.kx[ju + 1] = self.kx[ju];
                self.kz[ju + 1] = self.kz[ju];
                self.kd[ju + 1] = self.kd[ju];
                self.kk[ju + 1] = self.kk[ju];
                j -= 1;
            }
            let t = (j + 1) as usize;
            self.kx[t] = x;
            self.kz[t] = z;
            self.kd[t] = d;
            self.kk[t] = k;
        }
    }

    fn own(&mut self, r: &RootRequest, dx: i32, dz: i32) -> bool {
        let c = col(dx, dz);
        self.top(r, dx, dz);
        if (self.owned[c] & 3) == 0 {
            self.owned[c] |= if self.nearer(dx, dz, ROOTS) { 1 } else { 2 };
        }
        (self.owned[c] & 3) == 1
    }

    fn own_flare(&mut self, r: &RootRequest, dx: i32, dz: i32) -> bool {
        let c = col(dx, dz);
        self.top(r, dx, dz);
        if (self.owned[c] & 12) == 0 {
            self.owned[c] |= if self.nearer(dx, dz, FLARES) { 4 } else { 8 };
        }
        (self.owned[c] & 12) == 4
    }

    fn nearer(&self, dx: i32, dz: i32, kind: i32) -> bool {
        let dt = dx * dx + dz * dz;
        for i in 0..self.kx.len() {
            if self.kd[i] > 4 * dt {
                break;
            }
            if self.kk[i] < kind {
                continue;
            }
            let ex = dx - self.kx[i];
            let ez = dz - self.kz[i];
            let dk = ex * ex + ez * ez;
            if dk < dt || dk == dt && (self.kx[i] < 0 || self.kx[i] == 0 && self.kz[i] < 0) {
                return false;
            }
        }
        true
    }

    fn next_to_candidate(&self, dx: i32, dz: i32) -> bool {
        for i in 0..self.kx.len() {
            let m = dx.abs() + dz.abs() + 2;
            if self.kd[i] > m * m {
                break;
            }
            if (self.kx[i] - dx).abs() <= 1 && (self.kz[i] - dz).abs() <= 1 {
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------------ cells

    fn at(&self, dx: i32, dy: i32, dz: i32) -> u8 {
        if !in_box(dx, dy, dz) {
            return NONE;
        }
        let c = cell_of(dx, dy, dz);
        if self.stamp[c] == self.current { self.cell[c] } else { NONE }
    }

    fn mark(&mut self, dx: i32, dy: i32, dz: i32, kind: u8, i: i32) {
        let c = cell_of(dx, dy, dz);
        self.stamp[c] = self.current;
        self.cell[c] = kind;
        self.index[c] = i;
    }

    fn cell_unit(&self, dx: i32, dy: i32, dz: i32, salt: i64) -> f64 {
        let k = noise::mix(self.cell_seed ^ noise::key((dx as i64).wrapping_mul(73856093).wrapping_add(dz as i64), dy as i64, salt));
        ((k as u64) >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    // ------------------------------------------------------------------ flares

    fn flares(&mut self, r: &RootRequest, h: &Habit, base: i32) {
        if r.layer != CrownLayer::CANOPY || r.age == AgeClass::POLE_STAGE || base < FLARE_BASE {
            return;
        }
        let old = r.age == AgeClass::OLD_GROWTH;
        let drawn = h.flares_min as f64 + self.rnd.next() * (h.flares_max - h.flares_min + 1) as f64;
        let mut count = 4.min((if old { drawn } else { 0.35 * drawn }).floor() as i32);
        if count == 4 && self.rnd.next() < 0.35 {
            count = 3;
        }
        let longest = if old { h.flare_length } else { 1.max(h.flare_length - 1) };
        let mut order = [0usize, 1, 2, 3];
        for i in (1..=3).rev() {
            let j = (self.rnd.next() * (i + 1) as f64) as usize;
            order.swap(i, j);
        }
        for &face in order.iter().take(count.max(0) as usize) {
            let length = longest - (self.rnd.next() * 2.min(longest) as f64) as i32;
            self.flare(r, face, length);
        }
    }

    fn flare(&mut self, r: &RootRequest, face: usize, length: i32) {
        let fx = FACES[face][0];
        let fz = FACES[face][1];
        let mut fit = 0;
        while fit < length && self.flare_cell(r, fx * (fit + 1), fz * (fit + 1), fx * fit, fz * fit) {
            fit += 1;
        }
        let dir = dir_of(-fx, 0, -fz);
        let mut prev = -1;
        for k in 1..=fit {
            prev = self.add_flare(fx * k, fz * k, fit - k + 1, dir, prev);
        }
    }

    fn flare_cell(&mut self, r: &RootRequest, x: i32, z: i32, px: i32, pz: i32) -> bool {
        if x.abs() > FLARE_LENGTH + 1 || z.abs() > FLARE_LENGTH + 1 || (x == 0 && z == 0) {
            return false;
        }
        if self.top(r, x, z) != self.top0 || self.at(x, 0, z) != NONE {
            return false;
        }
        if self.next_to_candidate(x, z) {
            return false;
        }
        for ox in -1..=1 {
            for oz in -1..=1 {
                let nx = x + ox;
                let nz = z + oz;
                if !(nx == 0 && nz == 0) && (!in_reach(nx, nz) || !self.own_flare(r, nx, nz)) {
                    return false;
                }
            }
        }
        for f in FACES {
            let nx = x + f[0];
            let nz = z + f[1];
            if nx == px && nz == pz {
                continue;
            }
            if nx == 0 && nz == 0 || self.at(nx, 0, nz) == C_FLARE {
                return false;
            }
        }
        true
    }

    fn add_flare(&mut self, x: i32, z: i32, radius: i32, dir: i32, parent: i32) -> i32 {
        let i = self.f_pos.len() as i32;
        self.f_pos.push(pack(x, 0, z));
        self.f_radius.push(radius as i8);
        self.f_parent.push(dir as i8);
        self.f_parent_index.push(parent);
        self.mark(x, 0, z, C_FLARE, i);
        i
    }

    // ------------------------------------------------------------------ roots in the soil

    fn underground(&mut self, r: &RootRequest, h: &Habit, base: i32) {
        let young = r.age == AgeClass::POLE_STAGE || r.layer != CrownLayer::CANOPY;
        let collar_r = collar_radius(r.layer, base);
        let collar = self.add_root(0, -2, 0, collar_r, tv::UP, -1);
        let tap = if young { h.tap.min(2) } else { h.tap };
        let mut parent = collar;
        for k in 1..=tap {
            let dy = -2 - k;
            if self.top0 - (r.y + dy) > MAX_DEPTH {
                break;
            }
            parent = self.add_root(0, dy, 0, 1.max(collar_r - k), tv::UP, parent);
        }
        let laterals = laterals(r.species, r.layer, r.age, r.world_seed, r.x, r.z, base);
        let depth = if young { h.depth.min(3) } else { h.depth };
        for (i, lat) in laterals.iter().enumerate() {
            let azimuth = lat[0];
            let length = lat[1];
            let radius = lat[2] as i32;
            let mut w = SplitMix::new(noise::mix(self.cell_seed ^ (0x7A1Ei64 + 31 * i as i64)));
            let d0 = if h.lateral_depth > COVER && w.next() < 0.5 { COVER + 1 } else { COVER };
            let end = self.strand(r, collar, 0, 0, azimuth, length, radius, d0, h.lateral_depth, &mut w);
            if end < 0 {
                continue;
            }
            if !young || i % 2 == 0 {
                let path = self.path.clone();
                self.branch_off(r, &path, i as i64, azimuth, h, depth);
            }
        }
    }

    fn branch_off(&mut self, r: &RootRequest, lateral: &[i32], i: i64, azimuth: f64, h: &Habit, depth: i32) {
        if lateral.is_empty() {
            return;
        }
        let len = lateral.len();
        let mut b = SplitMix::new(noise::mix(self.cell_seed ^ (0x51DEi64 + i)));
        let from = lateral[(len - 1).min((len as f64 * (0.3 + 0.25 * b.next())) as usize)];
        let turn = jmath::to_radians(25.0 + 20.0 * b.next()) * if b.next() < 0.5 { -1.0 } else { 1.0 };
        if len >= 4 {
            let fp = self.r_pos[from as usize];
            self.strand(r, from, unpack_x(fp), unpack_z(fp), azimuth + turn, len as f64 * 0.45, 1, COVER, h.lateral_depth, &mut b);
        }
        if h.sinkers {
            for share in [0.35, 0.7] {
                let si = lateral[(len - 1).min((len as f64 * share) as usize)];
                let p = self.r_pos[si as usize];
                let x = unpack_x(p);
                let y = unpack_y(p);
                let z = unpack_z(p);
                let top = self.top(r, x, z);
                let mut prev = si;
                let mut dy = y - 1;
                while top.wrapping_sub(r.y + dy) <= depth && prev >= 0 {
                    prev = self.root_cell(r, x, dy, z, 1, tv::UP, prev);
                    dy -= 1;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn strand(
        &mut self,
        r: &RootRequest,
        from: i32,
        fx: i32,
        fz: i32,
        azimuth: f64,
        length: f64,
        radius: i32,
        d0: i32,
        d1: i32,
        w: &mut SplitMix,
    ) -> i32 {
        let mut px = fx as f64 + 0.5;
        let mut pz = fz as f64 + 0.5;
        self.sx = fx;
        self.sz = fz;
        self.sy = unpack_y(self.r_pos[from as usize]);
        self.s_prev = from;
        self.path.clear();
        self.last_dx = 0;
        self.last_dz = 0;
        let mut heading = azimuth;
        let mut travelled = 0.0;
        while travelled < length - 1e-9 {
            heading += 0.5 * wander() * (2.0 * w.next() - 1.0);
            if px != 0.5 || pz != 0.5 {
                let out = jmath::atan2(pz - 0.5, px - 0.5);
                heading = out + jmath::clamp(fdlibm::ieee_remainder(heading - out, 2.0 * PI), -outward(), outward());
            }
            let nx = px + 0.5 * fdlibm::cos(heading);
            let nz = pz + 0.5 * fdlibm::sin(heading);
            travelled += 0.5;
            let t = jmath::min(1.0, travelled / length);
            let cx = jmath::floor_int(nx);
            let cz = jmath::floor_int(nz);
            let mut go = true;
            if cx != self.sx && cz != self.sz {
                let tx = ((if cx > self.sx { self.sx + 1 } else { self.sx }) as f64 - px) / (nx - px);
                let tz = ((if cz > self.sz { self.sz + 1 } else { self.sz }) as f64 - pz) / (nz - pz);
                go = if tx <= tz {
                    let sz = self.sz;
                    self.step(r, cx, sz, length - travelled, t, radius, d0, d1)
                } else {
                    let sx = self.sx;
                    self.step(r, sx, cz, length - travelled, t, radius, d0, d1)
                };
            }
            if !go || (cx != self.sx || cz != self.sz) && !self.step(r, cx, cz, length - travelled, t, radius, d0, d1) {
                break;
            }
            px = nx;
            pz = nz;
        }
        if self.path.is_empty() { -1 } else { self.s_prev }
    }

    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, r: &RootRequest, x: i32, z: i32, left: f64, t: f64, radius: i32, d0: i32, d1: i32) -> bool {
        let dx = x - self.sx;
        let dz = z - self.sz;
        if left < 1.0 && self.path.len() >= 2 && (dx != self.last_dx || dz != self.last_dz) {
            return false;
        }
        self.last_dx = dx;
        self.last_dz = dz;
        self.step_to(r, x, z, t, radius, d0, d1)
    }

    #[allow(clippy::too_many_arguments)]
    fn step_to(&mut self, r: &RootRequest, x: i32, z: i32, t: f64, radius: i32, d0: i32, d1: i32) -> bool {
        let px = self.sx;
        let pz = self.sz;
        if !in_disc(x, z) {
            return false;
        }
        let top = self.top(r, x, z);
        if top == UNKNOWN || !self.own(r, x, z) {
            return false;
        }
        let d = jmath::round(d0 as f64 + (d1 - d0) as f64 * t) as i32;
        let want = top - d - r.y;
        let rr = 1.max(jmath::round(radius as f64 * (1.0 - 0.7 * t)) as i32);
        let mut prev = self.s_prev;
        if want < self.sy {
            let mut dy = self.sy - 1;
            while dy >= want && prev >= 0 {
                prev = self.root_cell(r, px, dy, pz, rr, tv::UP, prev);
                dy -= 1;
            }
            self.sy = want;
        }
        if prev < 0 {
            return false;
        }
        prev = self.root_cell(r, x, self.sy, z, rr, dir_of(px - x, 0, pz - z), prev);
        if prev < 0 {
            return false;
        }
        self.path.push(prev);
        if want > self.sy {
            let mut dy = self.sy + 1;
            while dy <= want && prev >= 0 {
                prev = self.root_cell(r, x, dy, z, rr, tv::DOWN, prev);
                dy += 1;
            }
            self.sy = want;
        }
        if prev < 0 {
            return false;
        }
        self.sx = x;
        self.sz = z;
        self.s_prev = prev;
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn root_cell(&mut self, r: &RootRequest, dx: i32, dy: i32, dz: i32, radius: i32, dir: i32, parent: i32) -> i32 {
        if !in_box(dx, dy, dz) || !in_disc(dx, dz) {
            return -1;
        }
        let k = self.at(dx, dy, dz);
        if k == C_ROOT {
            return self.index[cell_of(dx, dy, dz)];
        }
        let top = self.top(r, dx, dz);
        if top == UNKNOWN {
            return -1;
        }
        let y = r.y + dy;
        let trunk_column = dx == 0 && dz == 0;
        if y > top - if trunk_column { 1 } else { COVER } || top - y > MAX_DEPTH || !trunk_column && !self.own(r, dx, dz) {
            return -1;
        }
        let rad = radius.min(self.r_radius[parent as usize]);
        self.add_root(dx, dy, dz, rad, dir, parent)
    }

    fn add_root(&mut self, dx: i32, dy: i32, dz: i32, radius: i32, dir: i32, parent: i32) -> i32 {
        let i = self.r_pos.len() as i32;
        self.r_pos.push(pack(dx, dy, dz));
        self.r_radius.push(jmath::clamp_i(radius, 1, 7));
        self.r_parent.push(dir as i8);
        self.r_parent_index.push(parent);
        self.r_kind.push(ROOT as i8);
        self.mark(dx, dy, dz, C_ROOT, i);
        i
    }

    // ------------------------------------------------------------------ walls of the ground and rooted dirt

    fn exposure(&mut self, r: &RootRequest) {
        let n = self.r_pos.len();
        for i in 0..n {
            let x = unpack_x(self.r_pos[i]);
            let dy = unpack_y(self.r_pos[i]);
            let z = unpack_z(self.r_pos[i]);
            let y = r.y + dy;
            let mut exposed = false;
            for f in FACES {
                let nx = x + f[0];
                let nz = z + f[1];
                let top = if in_reach(nx, nz) { self.top(r, nx, nz) } else { UNKNOWN };
                if top == UNKNOWN || y > top {
                    exposed = true;
                }
            }
            if exposed {
                self.r_kind[i] = EXPOSED as i8;
            }
        }
    }

    fn rooted_dirt(&mut self, r: &RootRequest) {
        for i in 0..self.r_pos.len() {
            if self.r_kind[i] as i32 != ROOT {
                continue;
            }
            let x = unpack_x(self.r_pos[i]);
            let dy = unpack_y(self.r_pos[i]);
            let z = unpack_z(self.r_pos[i]);
            for s in SIX {
                let nx = x + s[0];
                let ny = dy + s[1];
                let nz = z + s[2];
                if !in_box(nx, ny, nz)
                    || !in_disc(nx, nz)
                    || self.at(nx, ny, nz) != NONE
                    || self.cell_unit(nx, ny, nz, 0xD127) >= self.dirt_share
                {
                    continue;
                }
                let top = self.top(r, nx, nz);
                let y = r.y + ny;
                if top == UNKNOWN || y > top - COVER || top - y > MAX_DEPTH || !(nx == 0 && nz == 0) && !self.own(r, nx, nz) {
                    continue;
                }
                self.d_pos.push(pack(nx, ny, nz));
                self.mark(nx, ny, nz, C_DIRT, -1);
            }
        }
    }
}
