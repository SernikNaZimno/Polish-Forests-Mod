//! `TreeShapePlan`: the tree shape planner (step V6 and later), a pure function [`TreeRequest`] → [`TreeVoxels`]:
//! allometry, layer split surfaces, a parametric skeleton by archetype, the pipe model, voxelization by a 3D DDA, leaf
//! clusters, pruning and the leaf distances. A line-by-line port of the Java class: node coordinates, radii and leaf
//! radii are `f32` as in Java, the trigonometry is `StrictMath` (fdlibm), and the random draws keep their order.
//!
//! The thread-local first-level memo of the split surfaces (Java `splitKeys`) is left out: it is a pure cache keyed by
//! the identity of the stand map. The memo shared by the threads ([`SplitMemo`]) is used for a world's stand map.

use super::crown_cover::CrownCover;
use super::crown_territories::MAX_REACH;
use super::species_shape::{Archetype, Profile, SpeciesShape};
use super::stand_map::{AgeClass, CrownLayer};
use super::split_memo;
use super::tree_form::TreeFormKind;
use super::tree_request::TreeRequest;
use super::tree_voxels::{self as tv, TreeVoxels};
use crate::fdlibm;
use crate::jmath;
use crate::noise::{self, Noise};
use std::cell::RefCell;
use std::f64::consts::PI;
use std::sync::OnceLock;

/// Salt of the tree shape hash.
pub const SALT: &str = "feature.tree.shape";
/// Salt of the noise of the split surface between the canopy and the subcanopy.
pub const UPPER_SALT: &str = "feature.tree.layers.upper";
/// Salt of the noise of the split surface between the subcanopy and the regeneration.
pub const LOWER_SALT: &str = "feature.tree.layers.lower";
/// Salt of the short wave of the upper split surface.
pub const SHORT_SALT: &str = "feature.tree.layers.upper_short";
/// Salt of the short wave of the lower split surface.
pub const LOWER_SHORT_SALT: &str = "feature.tree.layers.lower_short";
/// Salt of the stool draw (step F2).
pub const STOOL_SALT: i64 = 0x7A1D_3C55_9E0B_42F1;
/// Salt of the lean of a tree of a growth form (step F4).
pub const FORM_SALT: i64 = 0x3E5B_91C7_0D24_6AF8;
/// Largest horizontal distance of a block from the trunk column.
pub const REACH: i32 = MAX_REACH;
/// Largest height of a block above the trunk base (exclusive).
pub const MAX_HEIGHT: i32 = 48;
/// Pixels of the trunk radius per centimeter of the diameter.
pub const PX_PER_CM: f64 = 0.08;
pub const UPPER_WOBBLE: i32 = 3;
pub const LOWER_WOBBLE: f64 = 1.5;
pub const SHORT_WOBBLE: f64 = 1.0;
pub const SHORT_WAVELENGTH: f64 = 7.0;
/// A suppressed canopy tree of a stand: at least this tall with fewer leaves is not planned.
pub const SUPPRESSED_HEIGHT: i32 = 12;
pub const SUPPRESSED_LEAVES: i32 = 12;

const SIDE: i32 = 2 * REACH + 1;
const CELLS: usize = (SIDE * SIDE * MAX_HEIGHT) as usize;
const COLS: usize = (SIDE * SIDE) as usize;
const STAND_TOP: [f64; 3] = [14.0, 25.0, 29.0];
const LOW_FORK_REACH: i32 = 4;
const UPPER_SHARE: f64 = 0.44;
const LOWER_SHARE: f64 = 0.2;
const WOBBLE_WAVELENGTH: f64 = 13.0;
const GRID: i32 = 4;
const EDGE_THIN: f64 = 0.45;
const SUBCANOPY_HEIGHT: f64 = 0.62;
const SUBCANOPY_DBH: f64 = 0.55;
const SUBCANOPY_CROWN: f64 = 0.7;
const REGENERATION_HEIGHT: [f64; 3] = [3.0, 4.5, 5.0];
const OPEN_RATIO: f64 = 0.15;
const OPEN_RADIUS: f64 = 1.25;
const DIAGONAL_RADIUS: i32 = 2;
const SKIRT_FROM: f64 = 0.2;
const MIN_BRANCH_LEAVES: i32 = 6;
const MIN_TIP_COVER: f64 = 0.6;
const COVER_LEAVES: i32 = 2;
const SKIRT_SPACING: f64 = 1.3;
const SLEEVE_FROM: f64 = 0.5;
const SPROUTS_FROM: f64 = 0.1;
const SPROUTS_RADIUS: i32 = 4;
const STEM_REACH: i32 = super::crown_cover::STEM_REACH;
const TIP_DEPTH: i32 = 4;
const MIRROR: [f64; 3] = [0.45, 0.5, 0.55];
const AZIMUTH_BINS: usize = 32;
const CURVE_MAX: usize = 48;
const GRID_SIDE: i32 = 2 * REACH / GRID + 3;

const WOOD: u8 = 1;
const LEAF: u8 = 2;
const TRUNK: u8 = 0;
const LIMB: u8 = 1;
const BRANCH: u8 = 2;
const TWIG: u8 = 3;
const STUB: u8 = 4;

fn golden() -> f64 {
    jmath::to_radians(137.5)
}

fn diagonal() -> f64 {
    static D: OnceLock<f64> = OnceLock::new();
    *D.get_or_init(|| fdlibm::cos(jmath::to_radians(25.0)))
}

fn bins() -> &'static ([f64; AZIMUTH_BINS], [f64; AZIMUTH_BINS]) {
    static B: OnceLock<([f64; AZIMUTH_BINS], [f64; AZIMUTH_BINS])> = OnceLock::new();
    B.get_or_init(|| {
        let mut c = [0.0; AZIMUTH_BINS];
        let mut s = [0.0; AZIMUTH_BINS];
        for b in 0..AZIMUTH_BINS {
            let a = 2.0 * PI * b as f64 / AZIMUTH_BINS as f64;
            c[b] = fdlibm::cos(a);
            s[b] = fdlibm::sin(a);
        }
        (c, s)
    })
}

/// `Math.signum(double)` (0 and NaN stay themselves; Rust's `signum` gives ±1 for zeros).
fn signum(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// Size of a planned tree: total height, crown base, crown radius (blocks) and the trunk radius at the base (px).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub height: f64,
    pub crown_base: f64,
    pub crown_radius: f64,
    pub base_radius: f64,
}

/// Height of a split surface at the world column (x, z), in blocks above the trunk base (`TreeShapePlan.split`):
/// [`CrownLayer::SUBCANOPY`] gives the surface between the canopy and the subcanopy, [`CrownLayer::REGENERATION`] the
/// one between the subcanopy and the regeneration (panics for the canopy).
pub fn split(world_seed: i64, lower: CrownLayer, age: AgeClass, x: i32, z: i32) -> i32 {
    assert!(lower != CrownLayer::CANOPY, "the canopy has no layer above it");
    let world = Noise::new(world_seed);
    let upper = world.derive(UPPER_SALT);
    let low = world.derive(LOWER_SALT);
    let gx = jmath::floor_div(x as i64, GRID as i64);
    let gz = jmath::floor_div(z as i64, GRID as i64);
    let fx = (x as i64 - gx * GRID as i64) as f64 / GRID as f64;
    let fz = (z as i64 - gz * GRID as i64) as f64 / GRID as f64;
    let w1 = bilinear(corner(&upper, gx, gz), corner(&upper, gx + 1, gz), corner(&upper, gx, gz + 1), corner(&upper, gx + 1, gz + 1), fx, fz);
    let w2 = bilinear(corner(&low, gx, gz), corner(&low, gx + 1, gz), corner(&low, gx, gz + 1), corner(&low, gx + 1, gz + 1), fx, fz);
    let s2 = lower_split(age, w2 + lower_short_wave(&world.derive(LOWER_SHORT_SALT), x, z));
    if lower == CrownLayer::REGENERATION { s2 } else { upper_split(age, w1 + short_wave(&world.derive(SHORT_SALT), x, z), s2) }
}

fn short_wave(n: &Noise, x: i32, z: i32) -> f64 {
    SHORT_WOBBLE / UPPER_WOBBLE as f64 * jmath::clamp(1.6 * n.at(x as f64, z as f64, SHORT_WAVELENGTH), -1.0, 1.0)
}

fn lower_short_wave(n: &Noise, x: i32, z: i32) -> f64 {
    SHORT_WOBBLE / LOWER_WOBBLE * jmath::clamp(1.6 * n.at(x as f64, z as f64, SHORT_WAVELENGTH), -1.0, 1.0)
}

fn corner(n: &Noise, gx: i64, gz: i64) -> f64 {
    jmath::clamp(
        1.8 * n.fbm(gx.wrapping_mul(GRID as i64) as f64, gz.wrapping_mul(GRID as i64) as f64, WOBBLE_WAVELENGTH, 2, 0.5),
        -1.0,
        1.0,
    )
}

fn bilinear(v00: f64, v10: f64, v01: f64, v11: f64, fx: f64, fz: f64) -> f64 {
    let a = v00 + (v10 - v00) * fx;
    let b = v01 + (v11 - v01) * fx;
    a + (b - a) * fz
}

fn lower_split(age: AgeClass, w: f64) -> i32 {
    3.max(jmath::round(LOWER_SHARE * STAND_TOP[age.ordinal()] + LOWER_WOBBLE * w) as i32)
}

fn upper_split(age: AgeClass, w: f64, lower: i32) -> i32 {
    (lower + 3).max(jmath::round(UPPER_SHARE * STAND_TOP[age.ordinal()] + UPPER_WOBBLE as f64 * w) as i32)
}

thread_local! {
    static WORKSPACE: RefCell<Workspace> = RefCell::new(Workspace::new());
}

/// Plans the tree of the request (thread-local working arrays).
pub fn plan(request: &TreeRequest) -> TreeVoxels {
    WORKSPACE.with(|w| w.borrow_mut().plan(request))
}

/// Size of the tree of a request (the allometry step alone).
pub fn size(request: &TreeRequest) -> Size {
    WORKSPACE.with(|w| {
        let mut w = w.borrow_mut();
        w.begin(request);
        w.size
    })
}

fn col(dx: i64, dz: i64) -> usize {
    ((dx + REACH as i64) * SIDE as i64 + dz + REACH as i64) as usize
}

fn cell_of(x: i32, y: i32, z: i32) -> usize {
    ((y * SIDE + x + REACH) * SIDE + z + REACH) as usize
}

fn in_box(x: i32, y: i32, z: i32) -> bool {
    (-REACH..=REACH).contains(&x) && (-REACH..=REACH).contains(&z) && y >= 0 && y < MAX_HEIGHT
}

fn lerp(t: f64, a: f64, b: f64) -> f64 {
    let t = jmath::clamp(t, 0.0, 1.0);
    a + (b - a) * t
}

fn voxel_angle(degrees: f64, steep: bool) -> f64 {
    if steep {
        return degrees;
    }
    if degrees < 52.0 {
        return jmath::max(45.0, degrees);
    }
    if degrees < 70.0 {
        return if degrees < 61.0 { 47.0 } else { 72.0 };
    }
    if degrees <= 110.0 {
        return degrees;
    }
    if degrees < 128.0 {
        return if degrees < 119.0 { 108.0 } else { 133.0 };
    }
    jmath::min(135.0, degrees)
}

fn keep_signs(azimuth: f64, reference: f64) -> f64 {
    if reference.is_nan() {
        return azimuth;
    }
    let mut c = fdlibm::cos(azimuth);
    let mut s = fdlibm::sin(azimuth);
    let rc = fdlibm::cos(reference);
    let rs = fdlibm::sin(reference);
    if c * rc < 0.0 {
        c = 0.0;
    }
    if s * rs < 0.0 {
        s = 0.0;
    }
    if c == 0.0 && s == 0.0 { reference } else { jmath::atan2(s, c) }
}

/// The least integer q ≥ 0 with √q ≥ limit (0 when none is below it; -1 for NaN, no core).
pub fn hollow_square(limit: f64) -> i64 {
    if limit.is_nan() {
        return -1;
    }
    if !(limit > 0.0) {
        return 0;
    }
    let mut q = jmath::min(limit * limit, 1e12).ceil() as i64;
    while q > 0 && ((q - 1) as f64).sqrt() >= limit {
        q -= 1;
    }
    while (q as f64).sqrt() < limit {
        q += 1;
    }
    q
}

/// The working arrays of one thread.
pub struct Workspace {
    stamp: Vec<i32>,
    cell: Vec<u8>,
    cell_index: Vec<i32>,
    cell_dist: Vec<i8>,
    current: i32,
    leaf_column: Vec<bool>,
    wood_column: Vec<bool>,
    branch_column: Vec<bool>,
    floor_y: Vec<i32>,
    cap_y: Vec<i32>,
    upper_grid: Vec<f64>,
    lower_grid: Vec<f64>,
    grid_stamp: Vec<i32>,
    grid_plan: i32,
    reach: [f32; AZIMUTH_BINS],
    skirt_bin: [bool; AZIMUTH_BINS],
    skirt_bins: i32,
    skirt_first: usize,
    skirt_end: usize,
    stool_first: usize,
    stool_end: usize,
    // Skeleton nodes.
    nx: Vec<f32>,
    ny: Vec<f32>,
    nz: Vec<f32>,
    n_parent: Vec<i32>,
    n_kind: Vec<u8>,
    n_radius: Vec<f32>,
    n_leaf_h: Vec<f32>,
    n_leaf_v: Vec<f32>,
    n_end: Vec<i32>,
    n_cut: Vec<bool>,
    curve_nodes: [usize; CURVE_MAX],
    curve_count: usize,
    // Wood blocks.
    w_pos: Vec<i32>,
    w_radius: Vec<i32>,
    w_parent: Vec<i32>,
    w_parent_index: Vec<i32>,
    w_owner: Vec<usize>,
    w_bark: Vec<i32>,
    w_children: Vec<i32>,
    w_gone: Vec<bool>,
    root: Vec<i32>,
    branch_leaves: Vec<i32>,
    tip_blocks: Vec<i32>,
    tip_covered: Vec<i32>,
    depth_max: Vec<i32>,
    w_depth: Vec<i32>,
    order: Vec<usize>,
    leaf_seen: Vec<i32>,
    root_start: Vec<usize>,
    l_pos: Vec<i32>,
    queue: Vec<usize>,
    hollow_sq: [Option<i64>; MAX_HEIGHT as usize],
    // The request.
    noise: Noise,
    upper_noise: Noise,
    lower_noise: Noise,
    short_noise: Noise,
    lower_short_noise: Noise,
    rng: i64,
    cell_seed: i64,
    shape: &'static SpeciesShape,
    size: Size,
    top: f64,
    crown_length: f64,
    leaf_h: f64,
    leaf_v: f64,
    profile: Profile,
    edge: bool,
    old_pine: bool,
    old_fir: bool,
    spire_from: f64,
    form: TreeFormKind,
    split_scale: f64,
    low_fork: bool,
    lean_top: f64,
    banner: bool,
    lee_x: f64,
    lee_z: f64,
    grid_x0: i32,
    grid_z0: i32,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

impl Workspace {
    /// A working state for one thread (for callers that want their own).
    pub fn new() -> Self {
        let n0 = Noise::new(0);
        let gs = (GRID_SIDE * GRID_SIDE) as usize;
        let shape = SpeciesShape::expect(crate::habitat::Species::SCOTS_PINE);
        Workspace {
            stamp: vec![0; CELLS],
            cell: vec![0; CELLS],
            cell_index: vec![0; CELLS],
            cell_dist: vec![0; CELLS],
            current: 0,
            leaf_column: vec![false; COLS],
            wood_column: vec![false; COLS],
            branch_column: vec![false; COLS],
            floor_y: vec![0; COLS],
            cap_y: vec![0; COLS],
            upper_grid: vec![0.0; gs],
            lower_grid: vec![0.0; gs],
            grid_stamp: vec![0; gs],
            grid_plan: 0,
            reach: [0.0; AZIMUTH_BINS],
            skirt_bin: [false; AZIMUTH_BINS],
            skirt_bins: 0,
            skirt_first: 0,
            skirt_end: 0,
            stool_first: 0,
            stool_end: 0,
            nx: Vec::with_capacity(256),
            ny: Vec::with_capacity(256),
            nz: Vec::with_capacity(256),
            n_parent: Vec::with_capacity(256),
            n_kind: Vec::with_capacity(256),
            n_radius: Vec::with_capacity(256),
            n_leaf_h: Vec::with_capacity(256),
            n_leaf_v: Vec::with_capacity(256),
            n_end: Vec::with_capacity(256),
            n_cut: Vec::with_capacity(256),
            curve_nodes: [0; CURVE_MAX],
            curve_count: 0,
            w_pos: Vec::with_capacity(512),
            w_radius: Vec::with_capacity(512),
            w_parent: Vec::with_capacity(512),
            w_parent_index: Vec::with_capacity(512),
            w_owner: Vec::with_capacity(512),
            w_bark: Vec::with_capacity(512),
            w_children: Vec::with_capacity(512),
            w_gone: Vec::with_capacity(512),
            root: Vec::new(),
            branch_leaves: Vec::new(),
            tip_blocks: Vec::new(),
            tip_covered: Vec::new(),
            depth_max: Vec::new(),
            w_depth: Vec::new(),
            order: Vec::new(),
            leaf_seen: Vec::new(),
            root_start: Vec::new(),
            l_pos: Vec::with_capacity(2048),
            queue: Vec::with_capacity(4096),
            hollow_sq: [None; MAX_HEIGHT as usize],
            noise: n0,
            upper_noise: n0,
            lower_noise: n0,
            short_noise: n0,
            lower_short_noise: n0,
            rng: 0,
            cell_seed: 0,
            shape,
            size: Size { height: 0.0, crown_base: 0.0, crown_radius: 0.0, base_radius: 0.0 },
            top: 0.0,
            crown_length: 0.0,
            leaf_h: 0.0,
            leaf_v: 0.0,
            profile: shape.profile,
            edge: false,
            old_pine: false,
            old_fir: false,
            spire_from: f64::INFINITY,
            form: TreeFormKind::NORMAL,
            split_scale: 1.0,
            low_fork: false,
            lean_top: 0.0,
            banner: false,
            lee_x: 1.0,
            lee_z: 0.0,
            grid_x0: 0,
            grid_z0: 0,
        }
    }

    // ------------------------------------------------------------------ request and allometry

    fn begin(&mut self, r: &TreeRequest) {
        self.shape = SpeciesShape::expect(r.species);
        let shape = self.shape;
        self.form = r.form.kind();
        self.split_scale = self.form.split() as f64;
        self.low_fork = SpeciesShape::low_fork(r.species);
        self.banner = self.form.windward() > 0.0 && r.layer != CrownLayer::REGENERATION;
        self.lee_x = fdlibm::cos(r.form.lee_azimuth() as f64);
        self.lee_z = fdlibm::sin(r.form.lee_azimuth() as f64);
        let world = Noise::new(r.world_seed);
        self.noise = world.derive(SALT);
        self.upper_noise = world.derive(UPPER_SALT);
        self.lower_noise = world.derive(LOWER_SALT);
        self.short_noise = world.derive(SHORT_SALT);
        self.lower_short_noise = world.derive(LOWER_SHORT_SALT);
        let salt = ((r.species.ordinal() as i64) << 8) | ((r.layer.ordinal() as i64) << 4) | r.age.ordinal() as i64;
        let h = self.noise.hash_salt(r.x as i64, r.z as i64, salt);
        self.rng = h;
        self.cell_seed = noise::mix(h ^ 0x5DEECE66D);
        self.split_grid(r);
        let age = r.age;
        let jh = self.range(0.9, 1.1);
        let jd = self.range(0.85, 1.15);
        let jr = self.range(0.85, 1.15);
        let jc = self.range(0.92, 1.08);
        let ts = r.size;
        let mut height = shape.height.get(age) as f64 * jh * ts.height as f64;
        let mut dbh = shape.dbh.get(age) as f64 * jd * ts.dbh as f64;
        let mut crown_r = shape.crown_radius.get(age) as f64 * jr * ts.crown as f64;
        let form = self.form;
        let formed = form != TreeFormKind::NORMAL && r.layer != CrownLayer::REGENERATION;
        if formed {
            height *= form.height() as f64;
            dbh *= form.dbh() as f64;
            crown_r *= form.crown() as f64;
        }
        let mut ratio = jmath::min(0.85, shape.crown_ratio.get(age) as f64 * jc);
        self.profile = shape.profile;
        self.old_pine = shape.archetype == Archetype::PINE && age == AgeClass::OLD_GROWTH && r.layer == CrownLayer::CANOPY;
        if self.old_pine {
            ratio = self.range(0.22, 0.27);
            crown_r *= 1.3;
            self.profile = Profile::new(0.75, 0.7, 0.6, 3.0);
        }
        self.old_fir = shape.archetype == Archetype::FIR && age == AgeClass::OLD_GROWTH && r.layer == CrownLayer::CANOPY;
        if self.old_fir {
            crown_r *= 1.12;
            self.profile = Profile::new(0.8, 0.4, 0.82, 3.0);
        }
        if formed && r.layer == CrownLayer::CANOPY {
            ratio = jmath::min(0.85, ratio + form.ratio() as f64);
        }
        if r.open_grown() && r.layer == CrownLayer::CANOPY {
            ratio = jmath::min(0.8, ratio + OPEN_RATIO);
            crown_r *= OPEN_RADIUS;
        }
        let hs = jmath::clamp(0.55 + 0.15 * crown_r, 0.7, 1.2);
        self.leaf_h = shape.cluster_h as f64 * hs;
        self.leaf_v = shape.cluster_v as f64 * jmath::clamp(0.6 + 0.12 * crown_r, 0.75, 1.15);
        if shape.archetype == Archetype::BROAD {
            self.leaf_v = jmath::max(self.leaf_v, 0.8 * self.leaf_h);
        }
        let mut crown_base;
        let cap = self.cap_at(r, 0, 0);
        match r.layer {
            CrownLayer::CANOPY => crown_base = height * (1.0 - ratio),
            CrownLayer::SUBCANOPY => {
                let drop = self.range(0.0, 1.5);
                let floor = self.floor_at(r, 0, 0);
                height = jmath::max(
                    floor as f64 + 2.5,
                    jmath::min(height * SUBCANOPY_HEIGHT, (cap + 1) as f64 - 0.5 * self.leaf_v - drop),
                );
                dbh *= SUBCANOPY_DBH;
                crown_r *= SUBCANOPY_CROWN;
                let a = height * (1.0 - jmath::min(0.75, ratio * 1.2));
                let floor = self.floor_at(r, 0, 0);
                let b = floor as f64 + self.range(0.0, 3.0);
                crown_base = jmath::max(a, b);
            }
            CrownLayer::REGENERATION => {
                let most = jmath::min(REGENERATION_HEIGHT[age.ordinal()] * jh, (cap + 1) as f64 - 0.2);
                height = jmath::max(2.0, most * self.range(0.6, 1.0));
                dbh = jmath::max(2.0, height * 0.8);
                crown_r = jmath::min(crown_r * 0.35, 1.5) * self.range(0.75, 1.05);
                self.leaf_h = jmath::min(self.leaf_h, jmath::max(1.4, crown_r + 0.6));
                self.leaf_v = jmath::min(self.leaf_v, 0.45 * height + 0.4);
                crown_base = height * self.range(0.2, 0.4);
            }
        }
        let _ = dbh;
        height = jmath::max(2.0, height);
        self.top = height - 1.0;
        crown_base = jmath::min(crown_base, self.top - 1.5);
        crown_base = jmath::max(crown_base, 0.5);
        self.crown_length = self.top - crown_base;
        self.size = Size { height, crown_base, crown_radius: crown_r, base_radius: jmath::max(1.0, dbh * PX_PER_CM) };
    }

    fn split_grid(&mut self, r: &TreeRequest) {
        self.grid_x0 = jmath::floor_div((r.x - REACH) as i64, GRID as i64) as i32;
        self.grid_z0 = jmath::floor_div((r.z - REACH) as i64, GRID as i64) as i32;
        self.grid_plan = self.grid_plan.wrapping_add(1);
        if self.grid_plan == 0 {
            self.grid_stamp.fill(0);
            self.grid_plan = 1;
        }
    }

    fn corners(&mut self, i: usize) {
        self.grid_corner(i);
        self.grid_corner(i + 1);
        self.grid_corner(i + GRID_SIDE as usize);
        self.grid_corner(i + GRID_SIDE as usize + 1);
    }

    fn grid_corner(&mut self, i: usize) {
        if self.grid_stamp[i] != self.grid_plan {
            let gi = i as i32 / GRID_SIDE;
            let gj = i as i32 % GRID_SIDE;
            self.upper_grid[i] = corner(&self.upper_noise, (self.grid_x0 + gi) as i64, (self.grid_z0 + gj) as i64);
            self.lower_grid[i] = corner(&self.lower_noise, (self.grid_x0 + gi) as i64, (self.grid_z0 + gj) as i64);
            self.grid_stamp[i] = self.grid_plan;
        }
    }

    /// The split surfaces at a column relative to the trunk: (upper, lower), shifted by the ground.
    fn splits_at(&mut self, r: &TreeRequest, dx: i32, dz: i32) -> (i32, i32) {
        let x = r.x + dx;
        let z = r.z + dz;
        let shift = r.ground_shift(x, z);
        if let Some(stands) = r.stands
            && self.split_scale == 1.0
            && let Some(shared) = stands.split_memo(r.world_seed)
        {
            let mut v = shared.get(x, z);
            if v == split_memo::MISS {
                let (u, l) = self.splits_of(r, x, z);
                v = (u as i64) << 32 | (l as i64 & 0xFFFF_FFFF);
                shared.put(x, z, u, l);
            }
            return (((v >> 32) as i32) + shift, (v as i32) + shift);
        }
        let (u, l) = self.splits_of(r, x, z);
        (u + shift, l + shift)
    }

    /// The split surfaces of world column (x, z) within the tree's grid, before the shift of the ground.
    fn splits_of(&mut self, r: &TreeRequest, x: i32, z: i32) -> (i32, i32) {
        let gx = jmath::floor_div(x as i64, GRID as i64) as i32;
        let gz = jmath::floor_div(z as i64, GRID as i64) as i32;
        let fx = (x - gx * GRID) as f64 / GRID as f64;
        let fz = (z - gz * GRID) as f64 / GRID as f64;
        let i = ((gx - self.grid_x0) * GRID_SIDE + gz - self.grid_z0) as usize;
        self.corners(i);
        let gs = GRID_SIDE as usize;
        let ug = &self.upper_grid;
        let lg = &self.lower_grid;
        let w1 = bilinear(ug[i], ug[i + gs], ug[i + 1], ug[i + gs + 1], fx, fz);
        let w2 = bilinear(lg[i], lg[i + gs], lg[i + 1], lg[i + gs + 1], fx, fz);
        let age = r.age_at(x, z);
        let mut lower = lower_split(age, w2 + lower_short_wave(&self.lower_short_noise, x, z));
        let mut upper = upper_split(age, w1 + short_wave(&self.short_noise, x, z), lower);
        if self.split_scale != 1.0 {
            lower = 2.max(jmath::round(lower as f64 * self.split_scale) as i32);
            upper = (lower + 2).max(jmath::round(upper as f64 * self.split_scale) as i32);
        }
        (upper, lower)
    }

    /// Lowest block of the tree's layer at the column (dx, dz).
    fn floor_at(&mut self, r: &TreeRequest, dx: i32, dz: i32) -> i32 {
        match r.layer {
            CrownLayer::CANOPY => {
                if r.open_grown() {
                    0
                } else if SpeciesShape::long_crown(r.species) {
                    1.max(self.splits_at(r, dx, dz).1)
                } else {
                    self.splits_at(r, dx, dz).0
                }
            }
            CrownLayer::SUBCANOPY => self.splits_at(r, dx, dz).1,
            CrownLayer::REGENERATION => 0,
        }
    }

    fn floor_cap(&mut self, r: &TreeRequest, dx: i32, dz: i32, c: usize) {
        match r.layer {
            CrownLayer::CANOPY => {
                self.floor_y[c] = self.floor_at(r, dx, dz);
                self.cap_y[c] = MAX_HEIGHT - 1;
            }
            CrownLayer::SUBCANOPY => {
                let s = self.splits_at(r, dx, dz);
                self.floor_y[c] = s.1;
                self.cap_y[c] = s.0 - 1;
            }
            CrownLayer::REGENERATION => {
                self.floor_y[c] = 0;
                self.cap_y[c] = self.splits_at(r, dx, dz).1 - 1;
            }
        }
    }

    /// Highest block of the tree's layer at the column (dx, dz).
    fn cap_at(&mut self, r: &TreeRequest, dx: i32, dz: i32) -> i32 {
        match r.layer {
            CrownLayer::CANOPY => MAX_HEIGHT - 1,
            CrownLayer::SUBCANOPY => self.splits_at(r, dx, dz).0 - 1,
            CrownLayer::REGENERATION => self.splits_at(r, dx, dz).1 - 1,
        }
    }

    fn next(&mut self) -> f64 {
        self.rng = self.rng.wrapping_add(0x9E3779B97F4A7C15u64 as i64);
        let mut z = self.rng as u64;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^= z >> 31;
        (z >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }

    /// A hash of a cell of this tree in [0, 1).
    fn cell_unit(&self, x: i32, y: i32, z: i32, salt: i64) -> f64 {
        let h = noise::mix(self.cell_seed ^ (tv::pack(x, y, z) as i64).wrapping_mul(0x9E3779B97F4A7C15u64 as i64) ^ salt);
        ((h as u64) >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    // ------------------------------------------------------------------ plan

    /// Plans the tree of the request with this workspace.
    pub fn plan(&mut self, request: &TreeRequest) -> TreeVoxels {
        let r0 = *request;
        let r = if r0.layer == CrownLayer::CANOPY && !r0.open_grown() && SpeciesShape::understory(r0.species) {
            r0.with_layer(CrownLayer::SUBCANOPY)
        } else {
            r0
        };
        let r = &r;
        self.begin(r);
        self.current = self.current.wrapping_add(1);
        if self.current == 0 {
            self.stamp.fill(0);
            self.current = 1;
        }
        self.hollow_sq = [None; MAX_HEIGHT as usize];
        self.nx.clear();
        self.ny.clear();
        self.nz.clear();
        self.n_parent.clear();
        self.n_kind.clear();
        self.n_radius.clear();
        self.n_leaf_h.clear();
        self.n_leaf_v.clear();
        self.n_end.clear();
        self.n_cut.clear();
        self.w_pos.clear();
        self.w_radius.clear();
        self.w_parent.clear();
        self.w_parent_index.clear();
        self.w_owner.clear();
        self.w_bark.clear();
        self.w_children.clear();
        self.w_gone.clear();
        self.l_pos.clear();
        self.columns(r);
        self.skeleton(r);
        self.pipe();
        self.voxelize();
        self.bark(r);
        self.foliage(r);
        self.prune();
        self.drop_bare_branches();
        self.cover();
        self.stem_sleeve(r);
        self.sprouts();
        self.trim_bare_tips(r);
        self.distances();
        self.result(r)
    }

    fn nodes(&self) -> usize {
        self.nx.len()
    }

    fn woods(&self) -> usize {
        self.w_pos.len()
    }

    fn columns(&mut self, r: &TreeRequest) {
        let t = r.territory;
        self.edge = t.is_some_and(|t| t.edge());
        for dz in -REACH..=REACH {
            for dx in -REACH..=REACH {
                let inside = dx * dx + dz * dz <= REACH * REACH && t.is_none_or(|t| t.contains(r.x + dx, r.z + dz));
                let c = col(dx as i64, dz as i64);
                self.leaf_column[c] = inside;
                self.wood_column[c] = inside;
                if inside || dx == 0 && dz == 0 {
                    self.floor_cap(r, dx, dz, c);
                }
            }
        }
        let trunks = if r.layer == CrownLayer::CANOPY { None } else { r.trunks };
        if let Some(trunks) = trunks {
            let x0 = r.x;
            let z0 = r.z;
            let wood_column = &mut self.wood_column;
            trunks.for_each(x0 - REACH, z0 - REACH, x0 + REACH, z0 + REACH, &mut |tx, tz| {
                let dx = tx - x0;
                let dz = tz - z0;
                if dx != 0 || dz != 0 {
                    for ez in (-REACH).max(dz - 1)..=REACH.min(dz + 1) {
                        for ex in (-REACH).max(dx - 1)..=REACH.min(dx + 1) {
                            if ex != 0 || ez != 0 {
                                wood_column[col(ex as i64, ez as i64)] = false;
                            }
                        }
                    }
                }
            });
        }
        if self.banner {
            for dz in -REACH..=REACH {
                for dx in -REACH..=REACH {
                    if -(dx as f64 * self.lee_x + dz as f64 * self.lee_z) > 1.0 {
                        self.leaf_column[col(dx as i64, dz as i64)] = false;
                    }
                }
            }
        }
        self.wood_column[col(0, 0)] = true;
        self.leaf_column[col(0, 0)] = true;
        for dz in -REACH..=REACH {
            for dx in -REACH..=REACH {
                let c = col(dx as i64, dz as i64);
                let (dx, dz) = (dx as i64, dz as i64);
                self.branch_column[c] = self.wood_column[c]
                    && (dx.abs().max(dz.abs()) <= 1
                        || self.leaf(dx + 1, dz) && self.leaf(dx - 1, dz) && self.leaf(dx, dz + 1) && self.leaf(dx, dz - 1));
            }
        }
        self.open_land(r);
        let (bc, bs) = bins();
        for b in 0..AZIMUTH_BINS {
            let c = bc[b];
            let s = bs[b];
            let mut d = 0.0f32;
            let mut step = 0.5;
            while step <= REACH as f64 {
                if !self.leaf(jmath::round(step * c), jmath::round(step * s)) {
                    break;
                }
                d = step as f32;
                step += 0.5;
            }
            self.reach[b] = d;
        }
    }

    fn open_land(&mut self, r: &TreeRequest) {
        self.skirt_bins = 0;
        self.skirt_first = 0;
        self.skirt_end = 0;
        let Some(open) = r.open else { return };
        if !self.edge || r.layer != CrownLayer::CANOPY || r.open_grown() {
            return;
        }
        let mut count = [0i32; AZIMUTH_BINS];
        for dz in -REACH..=REACH {
            for dx in -REACH..=REACH {
                let c = col(dx as i64, dz as i64);
                if !self.leaf_column[c] || dx * dx + dz * dz < 4 || !open.open(r.x + dx, r.z + dz) {
                    continue;
                }
                let lower = self.splits_at(r, dx, dz).1;
                self.floor_y[c] = self.floor_y[c].min(1.max(lower));
                let turns = jmath::atan2(dz as f64, dx as f64) / (2.0 * PI);
                let b = jmath::floor_mod(jmath::round((turns - turns.floor()) * AZIMUTH_BINS as f64), AZIMUTH_BINS as i64);
                count[b as usize] += 1;
            }
        }
        for b in 0..AZIMUTH_BINS {
            self.skirt_bin[b] = count[b] >= 2;
            self.skirt_bins += if self.skirt_bin[b] { 1 } else { 0 };
        }
    }

    fn leaf(&self, dx: i64, dz: i64) -> bool {
        let r = REACH as i64;
        dx >= -r && dx <= r && dz >= -r && dz <= r && self.leaf_column[col(dx, dz)]
    }

    fn branch_at(&self, x: f64, z: f64) -> bool {
        let dx = jmath::round(x);
        let dz = jmath::round(z);
        let r = REACH as i64;
        dx >= -r && dx <= r && dz >= -r && dz <= r && self.branch_column[col(dx, dz)]
    }

    fn wood_at(&self, x: f64, z: f64) -> bool {
        let dx = jmath::round(x);
        let dz = jmath::round(z);
        let r = REACH as i64;
        dx >= -r && dx <= r && dz >= -r && dz <= r && self.wood_column[col(dx, dz)]
    }

    fn reach_at(&self, azimuth: f64) -> f32 {
        let turns = azimuth / (2.0 * PI);
        let b = jmath::floor_mod(jmath::round((turns - turns.floor()) * AZIMUTH_BINS as f64), AZIMUTH_BINS as i64);
        self.reach[b as usize]
    }

    /// Crown envelope radius at height y above the base, towards the azimuth.
    fn envelope(&self, y: f64, azimuth: f64) -> f64 {
        let t = (y - self.size.crown_base) / jmath::max(0.5, self.crown_length);
        let mut e = self.size.crown_radius * self.profile.at(t);
        if self.edge {
            let free = self.reach_at(azimuth) as f64 / jmath::max(1.0, self.size.crown_radius);
            e *= 1.0 + 0.3 * jmath::clamp((free - 1.2) / 0.8, 0.0, 1.0);
        }
        if self.banner {
            let lee = 0.5 + 0.5 * (fdlibm::cos(azimuth) * self.lee_x + fdlibm::sin(azimuth) * self.lee_z);
            let w = self.form.windward() as f64;
            e *= w + (1.15 - w) * lee;
        }
        e
    }

    // ------------------------------------------------------------------ skeleton

    fn node(&mut self, parent: i32, x: f64, y: f64, z: f64, kind: u8) -> usize {
        let i = self.nx.len();
        self.nx.push(x as f32);
        self.ny.push(y as f32);
        self.nz.push(z as f32);
        self.n_parent.push(parent);
        self.n_kind.push(kind);
        self.n_radius.push(0.0);
        self.n_leaf_h.push(0.0);
        self.n_leaf_v.push(0.0);
        self.n_end.push(-1);
        self.n_cut.push(false);
        i
    }

    fn leaf_at(&mut self, node: usize, h: f64, v: f64) {
        self.n_leaf_h[node] = h as f32;
        self.n_leaf_v[node] = v as f32;
    }

    fn skeleton(&mut self, r: &TreeRequest) {
        let trunk_top = self.trunk(r);
        match self.shape.archetype {
            Archetype::PINE | Archetype::SPRUCE | Archetype::FIR | Archetype::STONE_PINE | Archetype::LARCH => self.conifer(),
            Archetype::SLENDER => self.slender(),
            Archetype::BROAD => self.broad(r, trunk_top),
        }
        self.skirt();
        self.stubs(r);
        self.stool(r);
    }

    fn stool(&mut self, r: &TreeRequest) {
        self.stool_first = self.nodes();
        self.stool_end = self.nodes();
        let chance = jmath::max(SpeciesShape::stool_chance(r.species), self.form.stool() as f64);
        if chance <= 0.0 || r.open_grown() || r.layer == CrownLayer::REGENERATION {
            return;
        }
        let u = ((self.noise.hash_salt(r.x as i64, r.z as i64, STOOL_SALT) as u64) >> 11) as f64 * (1.0 / 9007199254740992.0);
        if u >= chance {
            return;
        }
        let stems = if u < 0.35 * chance { 2 } else { 1 };
        let phase = self.range(0.0, 2.0 * PI);
        let mut azimuth = self.range(0.0, 2.0 * PI);
        let mut used: i64 = -1;
        for j in 0..stems {
            let a = phase + j as f64 * PI * self.range(0.8, 1.2);
            let c = fdlibm::cos(a);
            let sn = fdlibm::sin(a);
            let dx = if c.abs() >= sn.abs() { signum(c) as i32 } else { 0 };
            let dz = if dx == 0 { signum(sn) as i32 } else { 0 };
            let side = col(dx as i64, dz as i64) as i64;
            if side == used || !self.wood_at(dx as f64, dz as f64) || !self.stool_ground(r, dx, dz) {
                continue;
            }
            used = side;
            let first = self.nodes();
            let mut x = dx as f64;
            let mut z = dz as f64;
            let mut parent = self.node(0, x, 0.0, z, LIMB);
            let end = jmath::max(2.0, self.top * self.range(0.75, 0.92));
            let jog_at = self.range(3.0, 6.0);
            let mut jogged = false;
            let mut y = 0.0;
            while y < end {
                y = jmath::min(y + 1.0, end);
                parent = self.node(parent as i32, x, y, z, LIMB);
                if !jogged && y >= jog_at && y < end && self.wood_at(x + dx as f64, z + dz as f64) {
                    x += dx as f64;
                    z += dz as f64;
                    parent = self.node(parent as i32, x, y, z, LIMB);
                    jogged = true;
                }
            }
            self.leaf_at(parent, self.leaf_h * 0.85, self.leaf_v * 1.1);
            azimuth = self.laterals(first, parent, azimuth, a);
        }
        self.stool_end = self.nodes();
    }

    fn stool_ground(&self, r: &TreeRequest, dx: i32, dz: i32) -> bool {
        let x = r.x + dx;
        let z = r.z + dz;
        r.ground_shift(x, z) == 0 && !r.water(x, z)
    }

    fn skirt(&mut self) {
        self.skirt_first = self.nodes();
        self.skirt_end = self.nodes();
        if self.skirt_bins == 0 {
            return;
        }
        let conifer = self.shape.archetype.conifer();
        let mut y = jmath::max(2.0, SKIRT_FROM * self.size.height) + self.range(0.0, 1.0);
        let end = self.size.crown_base - 0.5;
        while y < end {
            let mut pick = (self.next() * self.skirt_bins as f64) as i32;
            let mut bin = 0;
            for b in 0..AZIMUTH_BINS {
                if self.skirt_bin[b] {
                    if pick == 0 {
                        bin = b;
                        break;
                    }
                    pick -= 1;
                }
            }
            let azimuth = 2.0 * PI * (bin as f64 + self.range(-0.4, 0.4)) / AZIMUTH_BINS as f64;
            let at = self.trunk_node(y.floor());
            if conifer {
                let length = self.size.crown_radius * self.range(0.7, 1.0);
                self.branch(at, azimuth, length, 0.0, self.shape.archetype);
            } else {
                self.lateral(at, azimuth, 0.0, f64::NAN);
            }
            let a = y.floor() + 1.0;
            let b = self.ny[at] as f64 + self.shape.spacing as f64 * SKIRT_SPACING * self.range(0.8, 1.2);
            y = jmath::max(a, b);
        }
        self.skirt_end = self.nodes();
    }

    fn trunk(&mut self, r: &TreeRequest) -> usize {
        let mut phi = self.range(0.0, 2.0 * PI);
        let mut lean = self.shape.lean as f64 * self.range(0.3, 1.0);
        let mut wobble = 0.12 * self.next();
        if self.shape.archetype.conifer() {
            lean = jmath::min(lean, 0.42);
            wobble = 0.0;
        }
        let phase = self.range(0.0, 2.0 * PI);
        if self.form.lean() > 0.0 && r.layer != CrownLayer::REGENERATION {
            let u = self.cell_unit(0, 0, 0, FORM_SALT);
            lean = jmath::min(self.form.lean() as f64 * (0.55 + 0.45 * u), jmath::max(1.0, 0.12 * self.top));
            wobble = self.form.wobble() as f64;
            if self.banner {
                phi = r.form.lee_azimuth() as f64;
            }
        }
        let forks = self.forks(r);
        let mut end = if forks { self.size.crown_base + 0.15 * self.crown_length } else { self.top };
        if self.low_fork && forks {
            let floor = self.floor_at(r, 0, 0);
            end = jmath::max(end, jmath::min(self.top - 4.0, (floor + 1) as f64));
        }
        self.lean_top = if self.low_fork && forks { end } else { self.top };
        let count = end.ceil() as i32;
        for _attempt in 0..2 {
            let mut ok = true;
            let mut k = 0;
            while k <= count && ok {
                let y = jmath::min(k as f64, end);
                ok = self.wood_at(self.trunk_x(y, phi, lean, wobble, phase), self.trunk_z(y, phi, lean, wobble, phase));
                k += 1;
            }
            if ok {
                break;
            }
            lean = 0.0;
            wobble = 0.0;
        }
        let mut parent: i32 = -1;
        for k in 0..=count {
            let y = jmath::min(k as f64, end);
            let tx = self.trunk_x(y, phi, lean, wobble, phase);
            let tz = self.trunk_z(y, phi, lean, wobble, phase);
            parent = self.node(parent, tx, y, tz, TRUNK) as i32;
            if y >= end {
                break;
            }
        }
        let parent = parent as usize;
        let spire =
            self.shape.archetype == Archetype::SPRUCE || self.shape.archetype == Archetype::FIR && !self.old_fir;
        self.spire_from = if spire && self.top > 8.0 { self.top - 2.2 } else { f64::INFINITY };
        if self.old_fir {
            self.leaf_at(parent, self.leaf_h * 1.5, self.leaf_v * 0.7);
        } else if !forks && self.spire_from == f64::INFINITY {
            self.leaf_at(parent, self.leaf_h * 0.85, self.leaf_v * 1.2);
        }
        parent
    }

    fn trunk_x(&self, y: f64, phi: f64, lean: f64, wobble: f64, phase: f64) -> f64 {
        let u = y / jmath::max(1.0, self.lean_top);
        lean * u * u.sqrt() * fdlibm::cos(phi) - wobble * fdlibm::sin(y * 0.45 + phase) * fdlibm::sin(phi)
    }

    fn trunk_z(&self, y: f64, phi: f64, lean: f64, wobble: f64, phase: f64) -> f64 {
        let u = y / jmath::max(1.0, self.lean_top);
        lean * u * u.sqrt() * fdlibm::sin(phi) + wobble * fdlibm::sin(y * 0.45 + phase) * fdlibm::cos(phi)
    }

    fn forks(&self, r: &TreeRequest) -> bool {
        self.shape.limbs > 0 && r.age != AgeClass::POLE_STAGE && r.layer == CrownLayer::CANOPY
    }

    fn trunk_node(&self, y: f64) -> usize {
        let k = jmath::floor_int(y);
        let mut i = jmath::clamp_i(k, 0, self.nodes() as i32 - 1) as usize;
        while i > 0 && (self.n_kind[i] != TRUNK || self.ny[i] as f64 > y) {
            i -= 1;
        }
        i
    }

    fn curve(&mut self, at: usize, azimuth: f64, reach_h: f64, a0: f64, a1: f64, kind: u8) -> usize {
        let c = fdlibm::cos(azimuth);
        let s = fdlibm::sin(azimuth);
        let mut x = self.nx[at] as f64;
        let mut y = self.ny[at] as f64;
        let mut z = self.nz[at] as f64;
        let mut h = 0.0;
        let mut parent = at;
        self.curve_count = 0;
        let steep = jmath::max(a0, a1) < 45.0;
        while reach_h - h > 0.3 && self.curve_count < CURVE_MAX {
            let th = jmath::to_radians(voxel_angle(a0 + (a1 - a0) * (h / reach_h), steep));
            let sin = jmath::max(0.26, fdlibm::sin(th));
            let cos = fdlibm::cos(th);
            let step = jmath::min(1.0, (reach_h - h) / sin);
            h += step * sin;
            x += step * sin * c;
            z += step * sin * s;
            y += step * cos;
            if y > self.top + 0.5 {
                break;
            }
            parent = self.node(parent as i32, x, jmath::max(0.5, y), z, kind);
            self.curve_nodes[self.curve_count] = parent;
            self.curve_count += 1;
        }
        parent
    }

    fn conifer(&mut self) {
        let kind = self.shape.archetype;
        let pine = kind == Archetype::PINE || kind == Archetype::STONE_PINE;
        let mut phase = self.range(0.0, 2.0 * PI);
        let mut y = self.size.crown_base;
        let end = jmath::min(self.spire_from, self.top - 0.6);
        while y < end {
            let at = self.trunk_node(y.floor());
            let ay = self.ny[at] as f64;
            let t = (ay - self.size.crown_base) / jmath::max(0.5, self.crown_length);
            let k = if self.old_pine {
                2 + if self.next() < 0.45 { 1 } else { 0 }
            } else {
                let plus = if self.next() < 0.35 { 1 } else { 0 };
                let minus = if self.next() < 0.3 { 1 } else { 0 };
                self.shape.per_whorl + plus - minus
            };
            phase += golden() + self.range(-0.3, 0.3);
            if pine && t >= 0.4 && self.n_leaf_h[at] <= 0.0 {
                self.leaf_at(at, self.leaf_h * 0.6, self.leaf_v * 0.7);
            }
            for j in 0..k {
                let azimuth = phase + (j * 2) as f64 * PI / k as f64 + self.range(-0.4, 0.4);
                let mut from = at;
                let u = self.next();
                if u < (if kind == Archetype::FIR { 0.15 } else { 0.35 }) && ay + 1.0 < end {
                    from = self.trunk_node(ay + 1.0);
                }
                let length = self.envelope(self.ny[from] as f64, azimuth) * self.range(0.72, 1.1);
                self.branch(from, azimuth, length, t, kind);
            }
            y = ay + self.shape.spacing as f64 * (if self.old_pine { 1.4 } else { 1.0 }) * self.range(0.85, 1.15);
            if y.floor() <= ay {
                y = ay + 1.0;
            }
        }
    }

    fn branch(&mut self, at: usize, azimuth: f64, length: f64, t: f64, kind: Archetype) {
        let spruce = kind == Archetype::SPRUCE;
        let fir = kind == Archetype::FIR;
        let stone_pine = kind == Archetype::STONE_PINE;
        let larch = kind == Archetype::LARCH;
        let c = fdlibm::cos(azimuth);
        let s = fdlibm::sin(azimuth);
        let length = self.fit(self.nx[at] as f64, self.nz[at] as f64, c, s, length, 0.6 * self.leaf_h);
        if length < 0.9 {
            let n = self.node(
                at as i32,
                self.nx[at] as f64 + 0.6 * c,
                self.ny[at] as f64,
                self.nz[at] as f64 + 0.6 * s,
                STUB,
            );
            self.leaf_at(n, self.leaf_h * 0.75, self.leaf_v * 0.85);
            return;
        }
        let shape = self.shape;
        let mut a0 = lerp(t, shape.angle_low as f64, shape.angle_high as f64) + self.range(-5.0, 5.0);
        let a1;
        if fir {
            if self.old_fir && t > 0.6 {
                a0 = self.range(80.0, 88.0);
            }
            a1 = a0 - (shape.bend * 110.0) as f64 * self.range(0.7, 1.3);
        } else if larch {
            let p = fdlibm::pow(1.0 - t, 1.2);
            a1 = a0 + (-shape.bend * 160.0) as f64 * p * self.range(0.7, 1.3) - 10.0 * t;
        } else if spruce {
            let p = fdlibm::pow(1.0 - t, 1.5);
            a1 = a0 + (-shape.bend * 220.0) as f64 * p * self.range(0.6, 1.3) - 8.0 * t;
        } else if self.old_pine {
            a0 = lerp(t, 74.0, 62.0) + self.range(-5.0, 5.0);
            a1 = a0 - self.range(28.0, 40.0);
        } else {
            a1 = a0 - (shape.bend * 110.0) as f64 * self.range(0.7, 1.3);
        }
        let tip = self.curve(at, azimuth, length, a0, a1, BRANCH);
        if tip == at {
            return;
        }
        let scale = jmath::clamp(0.75 + 0.15 * length, 0.75, 1.15);
        let (lh, lv) = (self.leaf_h, self.leaf_v);
        if self.old_pine {
            self.leaf_at(tip, lh * scale * 1.15, lv * 0.7);
        } else if fir {
            self.leaf_at(tip, lh * scale * 1.05, lv * 0.8);
        } else if stone_pine {
            self.leaf_at(tip, lh * scale * 1.1, lv * 1.05);
        } else if larch {
            self.leaf_at(tip, lh * scale * 0.9, lv * 0.9);
            if length >= 2.0 {
                let hang = self.node(tip as i32, self.nx[tip] as f64, self.ny[tip] as f64 - 1.0, self.nz[tip] as f64, TWIG);
                self.leaf_at(hang, lh * 0.6, lv * 1.0);
            }
        } else {
            self.leaf_at(tip, lh * scale, lv);
        }
        let n = self.curve_count;
        for i in 0..n.saturating_sub(1) {
            let node = self.curve_nodes[i];
            if fir {
                if i >= 1 {
                    self.leaf_at(node, lh * 0.75, lv * 0.65);
                }
            } else if spruce {
                if i >= 1 {
                    self.leaf_at(node, lh * 0.7, lv * 0.8);
                }
            } else if stone_pine {
                if i as f64 >= (if n <= 3 { 0.0 } else { n as f64 * 0.3 }) {
                    self.leaf_at(node, lh * 0.8, lv * 0.85);
                }
            } else if larch {
                if i >= 1 && i % 2 == 1 {
                    self.leaf_at(node, lh * 0.6, lv * 0.6);
                    if n >= 4 && i >= n / 2 && self.next() < 0.5 {
                        let hang =
                            self.node(node as i32, self.nx[node] as f64, self.ny[node] as f64 - 1.0, self.nz[node] as f64, TWIG);
                        self.leaf_at(hang, lh * 0.5, lv * 0.9);
                    }
                }
            } else if i as f64 >= (if n <= 3 { 0.0 } else { n as f64 * 0.45 }) {
                let op = self.old_pine;
                self.leaf_at(node, lh * (if op { 0.8 } else { 0.65 }), lv * (if op { 0.6 } else { 0.75 }));
            }
        }
    }

    fn fit(&self, x0: f64, z0: f64, c: f64, s: f64, length: f64, margin: f64) -> f64 {
        let reach_limit = REACH as f64 - 0.5 - margin;
        let mut length = jmath::min(length, reach_limit);
        while length > 0.6 && !self.branch_at(x0 + length * c, z0 + length * s) {
            length -= 0.5;
        }
        length
    }

    fn slender(&mut self) {
        let mut azimuth = self.range(0.0, 2.0 * PI);
        let mut y = self.size.crown_base;
        while y < self.top - 0.8 {
            let at = self.trunk_node(y.floor());
            let ay = self.ny[at] as f64;
            let t = (ay - self.size.crown_base) / jmath::max(0.5, self.crown_length);
            azimuth += golden() + self.range(-0.3, 0.3);
            let c = fdlibm::cos(azimuth);
            let s = fdlibm::sin(azimuth);
            let want = self.envelope(ay, azimuth) * self.range(0.8, 1.1);
            let length = self.fit(self.nx[at] as f64, self.nz[at] as f64, c, s, want, 0.5 * self.leaf_h);
            if length >= 0.9 {
                let shape = self.shape;
                let a0 = lerp(t, shape.angle_low as f64, shape.angle_high as f64) + self.range(-5.0, 5.0);
                let a1 = a0 - (shape.bend * 160.0) as f64 * self.range(0.8, 1.2);
                let tip = self.curve(at, azimuth, length, a0, a1, BRANCH);
                if tip != at {
                    let n = self.curve_count;
                    let (lh, lv) = (self.leaf_h, self.leaf_v);
                    for i in n / 2..n.saturating_sub(1) {
                        self.leaf_at(self.curve_nodes[i], lh * 0.75, lv * 0.9);
                    }
                    self.leaf_at(tip, lh, lv * 1.1);
                    if length >= 2.0 {
                        let hang =
                            self.node(tip as i32, self.nx[tip] as f64, self.ny[tip] as f64 - 1.2, self.nz[tip] as f64, TWIG);
                        self.leaf_at(hang, lh * 0.8, lv * 1.2);
                    }
                }
            }
            y = ay + self.shape.spacing as f64 * self.range(0.8, 1.2);
            if y.floor() <= ay {
                y = ay + 1.0;
            }
        }
    }

    fn broad(&mut self, r: &TreeRequest, trunk_top: usize) {
        let mut azimuth = self.range(0.0, 2.0 * PI);
        azimuth = self.laterals(0, trunk_top, azimuth, f64::NAN);
        if !self.forks(r) {
            return;
        }
        let less = if r.age == AgeClass::MATURE && self.next() < 0.5 { 1 } else { 0 };
        let limbs = self.shape.limbs - less;
        let phase = self.range(0.0, 2.0 * PI);
        for j in 0..limbs {
            let a = phase + (j * 2) as f64 * PI / limbs as f64 + self.range(-0.4, 0.4);
            let first = self.nodes();
            let share = self.range(0.45, 0.6);
            let last = self.limb(trunk_top, a, share);
            if last == trunk_top {
                continue;
            }
            azimuth = self.laterals(first, last, azimuth, a);
            let mut forks = 0;
            for k in 0..2 {
                let sign = if k == 0 { 1.0 } else { -1.0 };
                let b = keep_signs(a + sign * self.range(0.3, 0.75), a);
                let start = self.nodes();
                let share = self.range(0.85, 1.0);
                let end = self.limb(last, b, share);
                if end != last {
                    forks += 1;
                    self.leaf_at(end, self.leaf_h, self.leaf_v * 1.1);
                    azimuth = self.laterals(start, end, azimuth, b);
                }
            }
            if forks == 0 {
                self.leaf_at(last, self.leaf_h, self.leaf_v * 1.1);
            }
        }
    }

    fn limb(&mut self, from: usize, azimuth: f64, share: f64) -> usize {
        let c = fdlibm::cos(azimuth);
        let s = fdlibm::sin(azimuth);
        let slope = fdlibm::tan(jmath::to_radians(self.range(30.0, 48.0)));
        let mut x = self.nx[from] as f64;
        let mut y = self.ny[from] as f64;
        let mut z = self.nz[from] as f64;
        let y_end = self.top - self.range(0.5, 2.0);
        let h_reach = jmath::max(1.5, self.envelope(y + 0.5 * (y_end - y), azimuth) * share);
        let line_x = x;
        let line_z = z;
        let mut along = 0.0;
        let mut parent = from;
        let mut guard = 0;
        while guard < 64 && y < y_end - 0.5 {
            let run = jmath::clamp_long(jmath::round(self.range(0.7, 1.3) / slope), 1, 3);
            y += (run as i64).min(1i64.max(jmath::round(y_end - y))) as f64;
            parent = self.node(parent as i32, x, y, z, LIMB);
            if y >= y_end {
                break;
            }
            along += 1.0;
            let tx = line_x + along * c;
            let tz = line_z + along * s;
            let ex = (tx - x).abs();
            let ez = (tz - z).abs();
            let along_x = s == 0.0 || c != 0.0 && ex >= ez;
            let gx = x + if along_x { signum(c) } else { 0.0 };
            let gz = z + if along_x { 0.0 } else { signum(s) };
            let h = jmath::hypot(gx, gz);
            if h > h_reach || !self.wood_at(gx, gz) {
                break;
            }
            x = gx;
            z = gz;
            parent = self.node(parent as i32, x, y, z, LIMB);
            guard += 1;
        }
        parent
    }

    fn laterals(&mut self, from: usize, to: usize, mut azimuth: f64, outward: f64) -> f64 {
        let limb = from > 0;
        let mut next = self.size.crown_base;
        for i in from..=to {
            let yi = self.ny[i] as f64;
            if yi < next || yi > self.top - 0.7 {
                continue;
            }
            let ay = yi;
            let t = (ay - self.size.crown_base) / jmath::max(0.5, self.crown_length);
            if limb {
                azimuth = keep_signs(outward + self.range(-1.2, 1.2), outward);
            } else {
                azimuth += golden() + self.range(-0.35, 0.35);
            }
            self.lateral(i, azimuth, t, if limb { outward } else { f64::NAN });
            next = ay + self.shape.spacing as f64 * self.range(0.75, 1.25);
        }
        azimuth
    }

    fn lateral(&mut self, at: usize, azimuth: f64, t: f64, limb_azimuth: f64) {
        let c = fdlibm::cos(azimuth);
        let s = fdlibm::sin(azimuth);
        let x0 = self.nx[at] as f64;
        let z0 = self.nz[at] as f64;
        let ay = self.ny[at] as f64;
        let e = self.envelope(ay, azimuth) * self.range(0.85, 1.05);
        let su = x0 * c + z0 * s;
        let disc = su * su - (x0 * x0 + z0 * z0) + e * e;
        let mut length = if disc > 0.0 { -su + disc.sqrt() } else { 0.0 };
        length = self.fit(x0, z0, c, s, length, 0.5 * self.leaf_h);
        if length < 1.0 {
            return;
        }
        let shape = self.shape;
        let a0 = lerp(t, shape.angle_low as f64, shape.angle_high as f64) + self.range(-6.0, 6.0);
        let a1 = a0 - (shape.bend * 150.0) as f64 * self.range(0.6, 1.4);
        let tip = self.curve(at, azimuth, length, a0, a1, BRANCH);
        if tip == at {
            return;
        }
        self.leaf_at(tip, self.leaf_h, self.leaf_v);
        let n = self.curve_count as i32;
        let a = self.curve_nodes[0.max((0.35 * n as f64) as i32) as usize];
        let b = self.curve_nodes[0.max((n - 2).min((0.7 * n as f64) as i32)) as usize];
        if length >= 2.5 && n >= 3 {
            let turn = self.range(0.5, 0.9);
            let az = self.side(azimuth, limb_azimuth, turn);
            let len = length * self.range(0.3, 0.45);
            self.twig(a, az, len, t);
            let turn = self.range(0.45, 0.8);
            let az = self.side(azimuth, limb_azimuth, turn);
            let len = length * self.range(0.25, 0.4);
            self.twig(b, az, len, t);
        } else if b != tip {
            self.leaf_at(b, self.leaf_h * 0.8, self.leaf_v * 0.9);
        }
    }

    fn side(&mut self, azimuth: f64, limb_azimuth: f64, turn: f64) -> f64 {
        let a = keep_signs(azimuth + if self.next() < 0.5 { turn } else { -turn }, azimuth);
        keep_signs(a, limb_azimuth)
    }

    fn twig(&mut self, at: usize, azimuth: f64, length: f64, _t: f64) {
        let c = fdlibm::cos(azimuth);
        let s = fdlibm::sin(azimuth);
        let x0 = self.nx[at] as f64;
        let z0 = self.nz[at] as f64;
        let e = self.envelope(self.ny[at] as f64, azimuth) * 1.05;
        let mut length = jmath::max(1.2, length);
        while length > 1.0 && jmath::hypot(x0 + length * c, z0 + length * s) > e {
            length -= 0.4;
        }
        length = self.fit(x0, z0, c, s, length, 0.4 * self.leaf_h);
        if length < 1.0 {
            self.leaf_at(at, self.leaf_h * 0.8, self.leaf_v * 0.85);
            return;
        }
        let a0 = self.range(58.0, 75.0);
        let tip = self.curve(at, azimuth, length, a0, a0 - (self.shape.bend * 150.0) as f64, TWIG);
        if tip == at {
            self.leaf_at(at, self.leaf_h * 0.8, self.leaf_v * 0.85);
            return;
        }
        self.leaf_at(tip, self.leaf_h * 0.85, self.leaf_v * 0.9);
    }

    fn stubs(&mut self, r: &TreeRequest) {
        if r.layer == CrownLayer::REGENERATION || self.shape.stubs <= 0.0 {
            return;
        }
        let broad = self.shape.archetype == Archetype::BROAD;
        let mut y = jmath::max(2.0, 0.25 * self.size.height);
        let end = self.size.crown_base - 0.8;
        while y < end {
            if self.next() < self.shape.stubs as f64 {
                let at = self.trunk_node(y.floor());
                let dir = (self.next() * 4.0) as i32;
                let dx = if dir == 0 { 1.0 } else if dir == 1 { -1.0 } else { 0.0 };
                let dz = if dir == 2 { 1.0 } else if dir == 3 { -1.0 } else { 0.0 };
                if !broad && self.wood_at(self.nx[at] as f64 + dx, self.nz[at] as f64 + dz) {
                    self.node(at as i32, self.nx[at] as f64 + dx, self.ny[at] as f64, self.nz[at] as f64 + dz, STUB);
                }
            }
            y += self.range(1.2, 2.2);
        }
    }

    // ------------------------------------------------------------------ pipe model

    fn pipe(&mut self) {
        let n = self.shape.pipe as f64;
        let nodes = self.nodes();
        for i in 0..nodes {
            self.n_radius[i] = 0.0;
        }
        for i in (0..nodes).rev() {
            if self.n_kind[i] == STUB {
                continue;
            }
            if self.n_radius[i] == 0.0 {
                self.n_radius[i] = 1.0;
            }
            let p = self.n_parent[i];
            if p >= 0 {
                let a = self.n_radius[i];
                self.n_radius[p as usize] += a;
            }
        }
        let base = self.trunk_node(self.size.crown_base);
        let r_base = self.size.base_radius;
        let r_crown = r_base * self.shape.crown_base_radius as f64;
        let scale = r_crown / fdlibm::pow(self.n_radius[base] as f64, 1.0 / n);
        let r_crown_n = fdlibm::pow(r_crown, n);
        let r_base_n = fdlibm::pow(r_base, n);
        let hb = jmath::max_f(1.0, self.ny[base]) as f64;
        for i in 0..nodes {
            let r = if self.n_kind[i] == STUB {
                1.0
            } else if self.n_kind[i] == TRUNK && i <= base {
                let u = jmath::clamp((hb - self.ny[i] as f64) / hb, 0.0, 1.0);
                fdlibm::pow(r_crown_n + (r_base_n - r_crown_n) * u, 1.0 / n)
            } else {
                jmath::min(r_crown, scale * fdlibm::pow(self.n_radius[i] as f64, 1.0 / n))
            };
            self.n_radius[i] = jmath::max(1.0, r) as f32;
        }
    }

    fn quantized(&self, i: usize) -> i32 {
        let r = self.n_radius[i] as f64;
        let mut q = if r >= 7.5 { tv::FULL } else { jmath::clamp_long(jmath::round(r), 1, 7) };
        let p = self.n_parent[i];
        if p >= 0 && q > DIAGONAL_RADIUS {
            let p = p as usize;
            let dx = (self.nx[i] - self.nx[p]) as f64;
            let dy = (self.ny[i] - self.ny[p]) as f64;
            let dz = (self.nz[i] - self.nz[p]) as f64;
            let len = (dx * dx + dy * dy + dz * dz).sqrt();
            let axis = jmath::max(dx.abs(), jmath::max(dy.abs(), dz.abs()));
            if len > 0.0 && axis / len < diagonal() {
                q = DIAGONAL_RADIUS;
            }
        }
        q
    }

    // ------------------------------------------------------------------ voxelization

    #[allow(clippy::too_many_arguments)]
    fn add_wood(&mut self, x: i32, y: i32, z: i32, radius: i32, parent_dir: i32, parent_index: i32, owner: usize) -> i32 {
        let i = self.woods();
        self.w_pos.push(tv::pack(x, y, z));
        self.w_radius.push(radius as i8 as i32);
        self.w_parent.push(parent_dir);
        self.w_parent_index.push(parent_index);
        self.w_owner.push(owner);
        self.w_bark.push(tv::LOWER);
        self.w_children.push(0);
        self.w_gone.push(false);
        if parent_index >= 0 {
            self.w_children[parent_index as usize] += 1;
        }
        let c = cell_of(x, y, z);
        self.stamp[c] = self.current;
        self.cell[c] = WOOD;
        self.cell_index[c] = i as i32;
        i as i32
    }

    fn voxelize(&mut self) {
        let q = self.quantized(0);
        self.n_end[0] = self.add_wood(0, 0, 0, q, tv::DOWN, -1, 0);
        for i in 1..self.nodes() {
            let p = self.n_parent[i] as usize;
            if self.n_cut[p] || self.n_end[p] < 0 {
                self.n_cut[i] = true;
                continue;
            }
            self.segment(i, p);
        }
    }

    fn wood_cell(&self, i: usize, x: i32, y: i32, z: i32) -> bool {
        let kind = self.n_kind[i];
        if !in_box(x, y, z) {
            return false;
        }
        let c = col(x as i64, z as i64);
        let allowed = if kind == BRANCH || kind == TWIG { self.branch_column[c] } else { self.wood_column[c] };
        if !allowed {
            return false;
        }
        if y > self.cap_y[c] {
            return false;
        }
        if i >= self.skirt_first && i < self.skirt_end && x.abs().max(z.abs()) <= 2 {
            return true;
        }
        if kind == LIMB && i >= self.stool_first && i < self.stool_end {
            return true;
        }
        if self.low_fork && kind == LIMB && x.abs().max(z.abs()) <= LOW_FORK_REACH {
            return true;
        }
        kind == TRUNK || kind == STUB || y >= self.floor_y[c]
    }

    fn segment(&mut self, i: usize, p: usize) {
        let mut cursor = self.n_end[p];
        let pos = self.w_pos[cursor as usize];
        let mut x = tv::unpack_x(pos);
        let mut y = tv::unpack_y(pos);
        let mut z = tv::unpack_z(pos);
        let ax = self.nx[p] as f64 + 0.5;
        let ay = self.ny[p] as f64 + 0.5;
        let az = self.nz[p] as f64 + 0.5;
        let dx = (self.nx[i] - self.nx[p]) as f64;
        let dy = (self.ny[i] - self.ny[p]) as f64;
        let dz = (self.nz[i] - self.nz[p]) as f64;
        let sx = if dx > 0.0 { 1 } else { -1 };
        let sy = if dy > 0.0 { 1 } else { -1 };
        let sz = if dz > 0.0 { 1 } else { -1 };
        let inf = f64::INFINITY;
        let tdx = if dx != 0.0 { 1.0 / dx.abs() } else { inf };
        let tdy = if dy != 0.0 { 1.0 / dy.abs() } else { inf };
        let tdz = if dz != 0.0 { 1.0 / dz.abs() } else { inf };
        let mut tx = if dx != 0.0 { (if sx > 0 { (x + 1) as f64 - ax } else { ax - x as f64 }) * tdx } else { inf };
        let mut ty = if dy != 0.0 { (if sy > 0 { (y + 1) as f64 - ay } else { ay - y as f64 }) * tdy } else { inf };
        let mut tz = if dz != 0.0 { (if sz > 0 { (z + 1) as f64 - az } else { az - z as f64 }) * tdz } else { inf };
        let q = self.quantized(i);
        let mut fresh = true;
        for _guard in 0..4 * MAX_HEIGHT {
            let dir;
            if tx <= ty && tx <= tz {
                if tx > 1.0 {
                    break;
                }
                x += sx;
                tx += tdx;
                dir = if sx > 0 { tv::WEST } else { tv::EAST };
            } else if ty <= tz {
                if ty > 1.0 {
                    break;
                }
                y += sy;
                ty += tdy;
                dir = if sy > 0 { tv::DOWN } else { tv::UP };
            } else {
                if tz > 1.0 {
                    break;
                }
                z += sz;
                tz += tdz;
                dir = if sz > 0 { tv::NORTH } else { tv::SOUTH };
            }
            if !self.wood_cell(i, x, y, z) {
                self.n_cut[i] = true;
                break;
            }
            let c = cell_of(x, y, z);
            if self.stamp[c] == self.current && self.cell[c] == WOOD {
                let owner = self.w_owner[self.cell_index[c] as usize];
                if self.ancestor(owner, i) || fresh && self.ancestor(p, owner) {
                    cursor = self.cell_index[c];
                    continue;
                }
                self.n_cut[i] = true;
                break;
            }
            let r = q.min(self.w_radius[cursor as usize]);
            cursor = self.add_wood(x, y, z, r, dir, cursor, i);
            fresh = false;
        }
        self.n_end[i] = cursor;
    }

    /// Whether node a is node n or one of its ancestors.
    fn ancestor(&self, a: usize, n: usize) -> bool {
        let mut j = n as i32;
        while j >= 0 {
            if j as usize == a {
                return true;
            }
            j = self.n_parent[j as usize];
        }
        false
    }

    fn bark(&mut self, r: &TreeRequest) {
        if self.shape.archetype != Archetype::PINE {
            return;
        }
        let mirror = (MIRROR[r.age.ordinal()] + self.range(-0.02, 0.02)) * self.size.height;
        let start = 1.max(jmath::round(mirror) as i32 - 1);
        let mut zone = 0;
        for i in 0..self.woods() {
            let y = tv::unpack_y(self.w_pos[i]);
            let owner = self.w_owner[i];
            if self.n_kind[owner] == TRUNK {
                if zone == 0 && y >= start {
                    self.w_bark[i] = tv::TRANSITION;
                    zone = 1;
                } else if zone == 1 {
                    self.w_bark[i] = tv::TRANSITION_UPPER;
                    zone = 2;
                } else {
                    self.w_bark[i] = if zone == 0 { tv::LOWER } else { tv::UPPER };
                }
            } else if self.n_kind[owner] == STUB && self.n_leaf_h[owner] <= 0.0 {
                self.w_bark[i] = tv::LOWER;
            } else {
                self.w_bark[i] = if y > start + 1 { tv::UPPER } else { tv::LOWER };
            }
        }
    }

    // ------------------------------------------------------------------ foliage

    fn foliage(&mut self, r: &TreeRequest) {
        let hollow = self.shape.hollow > 0.0 && self.size.crown_radius >= 3.5;
        for i in 0..self.nodes() {
            if self.n_leaf_h[i] <= 0.0 {
                continue;
            }
            let (cx, mut cy, cz);
            let mut h = self.n_leaf_h[i] as f64;
            let mut v = self.n_leaf_v[i] as f64;
            if self.n_cut[i] {
                if self.n_end[i] < 0 {
                    continue;
                }
                let pos = self.w_pos[self.n_end[i] as usize];
                cx = tv::unpack_x(pos) as f64;
                cy = tv::unpack_y(pos) as f64;
                cz = tv::unpack_z(pos) as f64;
                h *= 0.8;
                v *= 0.9;
            } else {
                cx = self.nx[i] as f64;
                cy = self.ny[i] as f64;
                cz = self.nz[i] as f64;
            }
            v *= self.range(0.85, 1.2);
            cy += self.range(-0.4, 0.4);
            self.cluster(cx, cy, cz, h, v, hollow);
        }
        let pine = self.shape.archetype == Archetype::PINE || self.shape.archetype == Archetype::STONE_PINE;
        if self.spire_from < self.top || pine && !self.forks(r) {
            let from = if pine { jmath::floor_int(self.top) } else { jmath::floor_int(self.spire_from) - 1 };
            for i in 0..self.woods() {
                let pos = self.w_pos[i];
                let y = tv::unpack_y(pos);
                let owner = self.w_owner[i];
                if y < from || self.w_radius[i] > DIAGONAL_RADIUS || self.n_kind[owner] == STUB && self.n_leaf_h[owner] <= 0.0 {
                    continue;
                }
                let x = tv::unpack_x(pos);
                let z = tv::unpack_z(pos);
                for side in 0..4 {
                    let lx = x + if side == 0 { 1 } else if side == 1 { -1 } else { 0 };
                    let lz = z + if side == 2 { 1 } else if side == 3 { -1 } else { 0 };
                    if self.leaf_cell(lx, y, lz) && self.stamp[cell_of(lx, y, lz)] != self.current {
                        self.add_leaf(lx, y, lz);
                    }
                }
            }
        }
        self.cover();
    }

    fn cover(&mut self) {
        let pine = self.shape.archetype == Archetype::PINE || self.shape.archetype == Archetype::STONE_PINE;
        let crown_base = self.size.crown_base;
        for i in 0..self.woods() {
            if self.w_gone[i] {
                continue;
            }
            let owner = self.w_owner[i];
            let kind = self.n_kind[owner];
            let shoot = kind != STUB || self.n_leaf_h[owner] > 0.0;
            let branch = kind == BRANCH || kind == TWIG;
            let pos = self.w_pos[i];
            let y = tv::unpack_y(pos) + 1;
            if !shoot || self.w_radius[i] > DIAGONAL_RADIUS && !branch || (y as f64) < crown_base && !branch {
                continue;
            }
            let x = tv::unpack_x(pos);
            let z = tv::unpack_z(pos);
            if self.leaf_cell(x, y, z) && self.free(x, y, z) {
                self.add_leaf(x, y, z);
            }
            if branch && self.leaf_cell(x, y - 2, z) && self.free(x, y - 2, z) {
                self.add_leaf(x, y - 2, z);
            }
        }
        let sleeve_from = crown_base + SLEEVE_FROM * self.crown_length;
        for i in 0..self.woods() {
            if self.w_gone[i] {
                continue;
            }
            let owner = self.w_owner[i];
            let kind = self.n_kind[owner];
            let leader = pine && kind == TRUNK && self.w_radius[i] <= DIAGONAL_RADIUS + 1;
            let parent = self.w_parent[i];
            let up = parent == tv::DOWN;
            let branch = kind == BRANCH || kind == TWIG;
            let shoot = !up && parent != tv::UP && branch;
            if self.w_radius[i] > DIAGONAL_RADIUS && !leader && !branch
                || !up && !shoot
                || kind == STUB && self.n_leaf_h[owner] <= 0.0
            {
                continue;
            }
            let pos = self.w_pos[i];
            let y = tv::unpack_y(pos);
            let below = (y as f64) < (if leader { crown_base } else { sleeve_from });
            if below && (y as f64) < crown_base {
                continue;
            }
            let x = tv::unpack_x(pos);
            let z = tv::unpack_z(pos);
            let along_x = parent == tv::WEST || parent == tv::EAST;
            for side in 0..4 {
                if shoot && (side < 2) == along_x {
                    continue;
                }
                let lx = x + if side == 0 { 1 } else if side == 1 { -1 } else { 0 };
                let lz = z + if side == 2 { 1 } else if side == 3 { -1 } else { 0 };
                if self.leaf_cell(lx, y, lz) && self.free(lx, y, lz) && (!below || self.own_leaf_column(lx, lz)) {
                    self.add_leaf(lx, y, lz);
                }
            }
        }
    }

    fn stem_sleeve(&mut self, r: &TreeRequest) {
        if !self.stem_sleeves(r) || self.l_pos.is_empty() {
            return;
        }
        let lowest = self.l_pos.iter().map(|&p| tv::unpack_y(p)).min().unwrap_or(i32::MAX);
        for i in 0..self.woods() {
            if self.w_gone[i] || self.n_kind[self.w_owner[i]] != TRUNK {
                continue;
            }
            let pos = self.w_pos[i];
            let x = tv::unpack_x(pos);
            let y = tv::unpack_y(pos);
            let z = tv::unpack_z(pos);
            if y < lowest {
                continue;
            }
            for side in 0..4 {
                let dx = if side == 0 { 1 } else if side == 1 { -1 } else { 0 };
                let dz = if side == 2 { 1 } else if side == 3 { -1 } else { 0 };
                if self.open_side_dir(x, y, z, dx, dz) && self.leaf_cell(x + dx, y, z + dz) && self.free(x + dx, y, z + dz) {
                    self.add_leaf(x + dx, y, z + dz);
                }
            }
        }
    }

    fn stem_sleeves(&self, r: &TreeRequest) -> bool {
        r.layer == CrownLayer::CANOPY && r.territory.is_some() && !self.shape.archetype.conifer()
    }

    fn open_side(&self, x: i32, y: i32, z: i32) -> bool {
        self.open_side_dir(x, y, z, 1, 0)
            || self.open_side_dir(x, y, z, -1, 0)
            || self.open_side_dir(x, y, z, 0, 1)
            || self.open_side_dir(x, y, z, 0, -1)
    }

    fn open_side_dir(&self, x: i32, y: i32, z: i32, dx: i32, dz: i32) -> bool {
        for s in 1..=STEM_REACH {
            for up in 0..=1 {
                let ax = x + dx * s;
                let ay = y + up;
                let az = z + dz * s;
                if in_box(ax, ay, az) && !self.free(ax, ay, az) {
                    return false;
                }
            }
        }
        true
    }

    fn own_leaf_column(&self, x: i32, z: i32) -> bool {
        for y in 0..MAX_HEIGHT {
            if in_box(x, y, z) {
                let c = cell_of(x, y, z);
                if self.stamp[c] == self.current && self.cell[c] == LEAF {
                    return true;
                }
            }
        }
        false
    }

    fn sprouts(&mut self) {
        let from = self.size.crown_base + SPROUTS_FROM * self.crown_length;
        for i in 0..self.woods() {
            let kind = self.n_kind[self.w_owner[i]];
            if self.w_gone[i] || kind != TRUNK && kind != LIMB || self.w_radius[i] > SPROUTS_RADIUS {
                continue;
            }
            let pos = self.w_pos[i];
            let x = tv::unpack_x(pos);
            let y = tv::unpack_y(pos);
            let z = tv::unpack_z(pos);
            if (y as f64) < from || self.leaves_around(x, y, z) > 1 {
                continue;
            }
            for side in 0..4 {
                let lx = x + if side == 0 { 1 } else if side == 1 { -1 } else { 0 };
                let lz = z + if side == 2 { 1 } else if side == 3 { -1 } else { 0 };
                if self.leaf_cell(lx, y, lz) && self.free(lx, y, lz) {
                    self.add_leaf(lx, y, lz);
                }
            }
        }
    }

    fn trim_bare_tips(&mut self, r: &TreeRequest) {
        let mut tip_from = i32::MAX;
        if self.stem_sleeves(r) {
            let mut top = 0;
            for i in 0..self.woods() {
                top = if self.w_gone[i] { top } else { top.max(tv::unpack_y(self.w_pos[i])) };
            }
            tip_from = top - TIP_DEPTH;
        }
        let mut i = self.woods() as i32 - 1;
        while i > 0 {
            let iu = i as usize;
            i -= 1;
            let kind = self.n_kind[self.w_owner[iu]];
            if self.w_gone[iu] || self.w_children[iu] > 0 || kind != BRANCH && kind != TWIG {
                continue;
            }
            let p = self.w_pos[iu];
            let x = tv::unpack_x(p);
            let y = tv::unpack_y(p);
            let z = tv::unpack_z(p);
            if self.leaves_around(x, y, z) <= 1 || y >= tip_from && self.w_parent[iu] == tv::DOWN && self.open_side(x, y, z) {
                self.w_gone[iu] = true;
                let pi = self.w_parent_index[iu] as usize;
                self.w_children[pi] -= 1;
                self.cell[cell_of(x, y, z)] = 0;
            }
        }
    }

    fn leaves_around(&self, x: i32, y: i32, z: i32) -> i32 {
        let mut n = 0;
        let mut dx = -1;
        while dx <= 1 && n < 2 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if in_box(x + dx, y + dy, z + dz) {
                        let c = cell_of(x + dx, y + dy, z + dz);
                        if self.stamp[c] == self.current && self.cell[c] == LEAF {
                            n += 1;
                        }
                    }
                }
            }
            dx += 1;
        }
        n
    }

    fn free(&self, x: i32, y: i32, z: i32) -> bool {
        let c = cell_of(x, y, z);
        self.stamp[c] != self.current || self.cell[c] == 0
    }

    fn leaf_cell(&self, x: i32, y: i32, z: i32) -> bool {
        if !in_box(x, y, z) {
            return false;
        }
        let c = col(x as i64, z as i64);
        if !self.leaf_column[c] {
            return false;
        }
        y >= self.floor_y[c] && y <= self.cap_y[c]
    }

    fn add_leaf(&mut self, x: i32, y: i32, z: i32) {
        let c = cell_of(x, y, z);
        self.stamp[c] = self.current;
        self.cell[c] = LEAF;
        self.cell_index[c] = self.l_pos.len() as i32;
        self.cell_dist[c] = i8::MAX;
        self.l_pos.push(tv::pack(x, y, z));
    }

    fn cluster(&mut self, cx: f64, cy: f64, cz: f64, h: f64, v: f64, hollow: bool) {
        let x0 = jmath::floor_int(cx - h + 0.5);
        let x1 = jmath::floor_int(cx + h + 0.5);
        let y0 = jmath::floor_int(cy - v + 0.5);
        let y1 = jmath::floor_int(cy + v + 0.5);
        let z0 = jmath::floor_int(cz - h + 0.5);
        let z1 = jmath::floor_int(cz + h + 0.5);
        let fill = self.shape.fill as f64;
        for y in y0.max(0)..=y1 {
            let ey = (y as f64 - cy) / v;
            for x in x0..=x1 {
                let ex = (x as f64 - cx) / h;
                for z in z0..=z1 {
                    let ez = (z as f64 - cz) / h;
                    let e = ex * ex + ey * ey + ez * ez;
                    if e > 1.0 || !self.leaf_cell(x, y, z) {
                        continue;
                    }
                    let c = cell_of(x, y, z);
                    if self.stamp[c] == self.current {
                        continue;
                    }
                    if e > 1.0 - 0.35 * self.cell_unit(x, y, z, 1) {
                        continue;
                    }
                    if e > 0.2 && self.cell_unit(x, y, z, 2) > fill {
                        continue;
                    }
                    if hollow && self.hollow_at_square(x, y, z) {
                        continue;
                    }
                    if self.near_split(x, y, z) && self.cell_unit(x, y, z, 3) < EDGE_THIN {
                        continue;
                    }
                    self.add_leaf(x, y, z);
                }
            }
        }
    }

    fn near_split(&self, x: i32, y: i32, z: i32) -> bool {
        let c = col(x as i64, z as i64);
        y == self.floor_y[c] && self.floor_y[c] > 0 || y == self.cap_y[c] && self.cap_y[c] < MAX_HEIGHT - 1
    }

    fn hollow_at(&self, x: i32, y: i32, z: i32) -> bool {
        let limit = self.hollow_limit(y);
        if limit.is_nan() {
            return false;
        }
        let rho = (x as f64 * x as f64 + z as f64 * z as f64).sqrt();
        rho < limit
    }

    fn hollow_at_square(&mut self, x: i32, y: i32, z: i32) -> bool {
        if !(0..MAX_HEIGHT).contains(&y) {
            return self.hollow_at(x, y, z);
        }
        let q = match self.hollow_sq[y as usize] {
            Some(q) => q,
            None => {
                let q = hollow_square(self.hollow_limit(y));
                self.hollow_sq[y as usize] = Some(q);
                q
            }
        };
        q > 0 && (x as i64) * (x as i64) + (z as i64) * (z as i64) < q
    }

    fn hollow_limit(&self, y: i32) -> f64 {
        let t = (y as f64 - self.size.crown_base) / jmath::max(0.5, self.crown_length);
        if t >= 0.8 {
            return f64::NAN;
        }
        self.shape.hollow as f64 * self.size.crown_radius * self.profile.at(t)
    }

    fn prune(&mut self) {
        let sleeve_from = self.size.crown_base + SLEEVE_FROM * self.crown_length;
        let mut i = self.woods() as i32 - 1;
        while i > 0 {
            let iu = i as usize;
            i -= 1;
            let kind = self.n_kind[self.w_owner[iu]];
            let leader_top = kind == TRUNK && self.w_radius[iu] <= DIAGONAL_RADIUS + 1;
            if self.w_gone[iu] || self.w_children[iu] > 0 || self.w_radius[iu] > DIAGONAL_RADIUS && !leader_top && kind != LIMB {
                continue;
            }
            if kind == STUB {
                continue;
            }
            let p = self.w_pos[iu];
            let x = tv::unpack_x(p);
            let y = tv::unpack_y(p);
            let z = tv::unpack_z(p);
            if kind == LIMB {
                if !self.leaf_around(x, y, z) {
                    self.gone(iu, x, y, z);
                }
                continue;
            }
            if kind == TRUNK {
                if y as f64 > self.size.crown_base && !self.leaf_around(x, y, z) {
                    self.gone(iu, x, y, z);
                }
                continue;
            }
            let mut covered = false;
            let upright = self.w_parent[iu] == tv::DOWN && y as f64 >= sleeve_from;
            for s in tv::STEP {
                if upright && s[1] != 0 {
                    continue;
                }
                let (x2, y2, z2) = (x + s[0], y + s[1], z + s[2]);
                if in_box(x2, y2, z2) {
                    let c = cell_of(x2, y2, z2);
                    if self.stamp[c] == self.current && self.cell[c] == LEAF {
                        covered = true;
                        break;
                    }
                }
            }
            if !covered {
                self.gone(iu, x, y, z);
            }
        }
    }

    fn gone(&mut self, i: usize, x: i32, y: i32, z: i32) {
        self.w_gone[i] = true;
        let pi = self.w_parent_index[i] as usize;
        self.w_children[pi] -= 1;
        self.cell[cell_of(x, y, z)] = 0;
    }

    fn drop_bare_branches(&mut self) {
        let nodes = self.nodes();
        let woods = self.woods();
        self.root.resize(nodes.max(self.root.len()), 0);
        self.branch_leaves.resize(self.root.len(), 0);
        self.tip_blocks.resize(self.root.len(), 0);
        self.tip_covered.resize(self.root.len(), 0);
        self.depth_max.resize(self.root.len(), 0);
        for i in 0..nodes {
            let kind = self.n_kind[i];
            self.branch_leaves[i] = 0;
            self.tip_blocks[i] = 0;
            self.tip_covered[i] = 0;
            self.depth_max[i] = 0;
            let parent = self.n_parent[i];
            if kind == TRUNK || kind == LIMB || kind == STUB {
                self.root[i] = -1;
                continue;
            }
            self.root[i] = if parent < 0 || self.n_kind[parent as usize] == TRUNK || self.n_kind[parent as usize] == LIMB {
                i as i32
            } else {
                self.root[parent as usize]
            };
        }
        self.w_depth.resize(woods.max(self.w_depth.len()), 0);
        self.order.resize(self.w_depth.len(), 0);
        let leaves = self.l_pos.len();
        self.leaf_seen.resize(leaves.max(self.leaf_seen.len()), 0);
        for i in 0..woods {
            let r = self.root[self.w_owner[i]];
            let parent = self.w_parent_index[i];
            self.w_depth[i] = if r < 0 || parent < 0 || self.root[self.w_owner[parent as usize]] != r {
                0
            } else {
                self.w_depth[parent as usize] + 1
            };
            if r >= 0 && !self.w_gone[i] {
                let ru = r as usize;
                self.depth_max[ru] = self.depth_max[ru].max(self.w_depth[i]);
            }
        }
        self.count_leaves();
        for i in 0..woods {
            let owner = self.w_owner[i];
            let r = self.root[owner];
            let parent = self.w_parent_index[i];
            let orphan = parent >= 0 && self.w_gone[parent as usize];
            let bare_branch = r >= 0 && {
                let ru = r as usize;
                self.branch_leaves[ru] < MIN_BRANCH_LEAVES || (self.tip_covered[ru] as f64) < MIN_TIP_COVER * self.tip_blocks[ru] as f64
            };
            if self.w_gone[i] || !orphan && !bare_branch {
                continue;
            }
            self.w_gone[i] = true;
            if parent >= 0 {
                self.w_children[parent as usize] -= 1;
            }
            let pos = self.w_pos[i];
            self.cell[cell_of(tv::unpack_x(pos), tv::unpack_y(pos), tv::unpack_z(pos))] = 0;
        }
    }

    fn count_leaves(&mut self) {
        let nodes = self.nodes();
        let woods = self.woods();
        self.root_start.resize((nodes + 1).max(self.root_start.len()), 0);
        for v in &mut self.root_start[..=nodes] {
            *v = 0;
        }
        for i in 0..woods {
            let r = self.root[self.w_owner[i]];
            if !self.w_gone[i] && r >= 0 {
                self.root_start[r as usize + 1] += 1;
            }
        }
        for r in 0..nodes {
            self.root_start[r + 1] += self.root_start[r];
        }
        let n = self.root_start[nodes];
        for i in 0..woods {
            let r = self.root[self.w_owner[i]];
            if !self.w_gone[i] && r >= 0 {
                let ru = r as usize;
                self.order[self.root_start[ru]] = i;
                self.root_start[ru] += 1;
            }
        }
        let leaves = self.l_pos.len();
        for v in &mut self.leaf_seen[..leaves] {
            *v = -1;
        }
        for k in 0..n {
            let i = self.order[k];
            let r = self.root[self.w_owner[i]];
            let ru = r as usize;
            let pos = self.w_pos[i];
            let x = tv::unpack_x(pos);
            let y = tv::unpack_y(pos);
            let z = tv::unpack_z(pos);
            let mut around = 0;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        if !in_box(x + dx, y + dy, z + dz) {
                            continue;
                        }
                        let c = cell_of(x + dx, y + dy, z + dz);
                        if self.stamp[c] != self.current || self.cell[c] != LEAF {
                            continue;
                        }
                        around += 1;
                        let leaf = self.cell_index[c] as usize;
                        if self.leaf_seen[leaf] != r {
                            self.leaf_seen[leaf] = r;
                            self.branch_leaves[ru] += 1;
                        }
                    }
                }
            }
            if 2 * self.w_depth[i] >= self.depth_max[ru] {
                self.tip_blocks[ru] += 1;
                self.tip_covered[ru] += if around >= COVER_LEAVES { 1 } else { 0 };
            }
        }
    }

    fn leaf_around(&self, x: i32, y: i32, z: i32) -> bool {
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if in_box(x + dx, y + dy, z + dz) {
                        let c = cell_of(x + dx, y + dy, z + dz);
                        if self.stamp[c] == self.current && self.cell[c] == LEAF {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    fn distances(&mut self) {
        self.queue.clear();
        for i in 0..self.woods() {
            if self.w_gone[i] {
                continue;
            }
            let p = self.w_pos[i];
            let c = cell_of(tv::unpack_x(p), tv::unpack_y(p), tv::unpack_z(p));
            self.cell_dist[c] = 0;
            self.queue.push(c);
        }
        let side = SIDE as usize;
        let mut head = 0;
        while head < self.queue.len() {
            let c = self.queue[head];
            head += 1;
            let d = self.cell_dist[c] as i32 + 1;
            if d > tv::MAX_DISTANCE {
                continue;
            }
            let z = (c % side) as i32;
            let x = (c / side % side) as i32;
            let y = (c / (side * side)) as i32;
            for s in tv::STEP {
                let (nx2, ny2, nz2) = (x + s[0], y + s[1], z + s[2]);
                if nx2 < 0 || nz2 < 0 || ny2 < 0 || nx2 >= SIDE || nz2 >= SIDE || ny2 >= MAX_HEIGHT {
                    continue;
                }
                let n = ((ny2 * SIDE + nx2) * SIDE + nz2) as usize;
                if self.stamp[n] == self.current && self.cell[n] == LEAF && self.cell_dist[n] as i32 > d {
                    self.cell_dist[n] = d as i8;
                    self.queue.push(n);
                }
            }
        }
    }

    fn suppressed(&self, r: &TreeRequest, height: i32, leaf_count: i32) -> bool {
        r.layer == CrownLayer::CANOPY
            && r.territory.is_some()
            && height >= SUPPRESSED_HEIGHT
            && leaf_count < SUPPRESSED_LEAVES.max(height / 2)
    }

    fn result(&self, r: &TreeRequest) -> TreeVoxels {
        let mut lp = Vec::with_capacity(self.l_pos.len());
        let mut ld = Vec::with_capacity(self.l_pos.len());
        for &p in &self.l_pos {
            let d = self.cell_dist[cell_of(tv::unpack_x(p), tv::unpack_y(p), tv::unpack_z(p))] as i32;
            if (1..=tv::MAX_DISTANCE).contains(&d) {
                lp.push(p);
                ld.push(d as i8);
            }
        }
        let woods = self.woods();
        let mut remap = vec![-1i32; woods];
        let mut n = 0;
        let mut top_y = 0;
        for i in 0..woods {
            if !self.w_gone[i] {
                remap[i] = n;
                n += 1;
                top_y = top_y.max(tv::unpack_y(self.w_pos[i]));
            }
        }
        let height = self.size.height as f32;
        if self.suppressed(r, top_y + 1, lp.len() as i32) {
            return TreeVoxels::suppressed_plan(r.x, r.y, r.z, height);
        }
        let n = n as usize;
        let mut pos = Vec::with_capacity(n);
        let mut radius = Vec::with_capacity(n);
        let mut parents = Vec::with_capacity(n);
        let mut parent_index = Vec::with_capacity(n);
        let mut barks = Vec::with_capacity(n);
        for i in 0..woods {
            if remap[i] < 0 {
                continue;
            }
            pos.push(self.w_pos[i]);
            radius.push(self.w_radius[i] as i8);
            parents.push(self.w_parent[i] as i8);
            let pi = self.w_parent_index[i];
            parent_index.push(if pi < 0 { -1 } else { remap[pi as usize] });
            barks.push(self.w_bark[i] as i8);
        }
        let voxels = TreeVoxels::new(r.x, r.y, r.z, pos, radius, parents, parent_index, barks, lp, ld, height);
        if self.sparse(r, top_y + 1, &voxels) {
            return TreeVoxels::suppressed_plan(r.x, r.y, r.z, height);
        }
        voxels
    }

    fn sparse(&self, r: &TreeRequest, height: i32, voxels: &TreeVoxels) -> bool {
        r.layer == CrownLayer::CANOPY
            && r.territory.is_some()
            && height >= SUPPRESSED_HEIGHT
            && !self.shape.archetype.conifer()
            && CrownCover::of(voxels).sparse_crown()
    }
}
