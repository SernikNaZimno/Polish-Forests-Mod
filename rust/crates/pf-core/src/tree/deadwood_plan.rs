//! `DeadwoodPlan` and `DeadwoodVoxels`: the dead wood objects of a stand (logs, snags, broken trees, windthrows with
//! their root plate and pit, stumps), cut from the planned tree of the species. A line-by-line port; `Math.cos`/`sin`
//! of the windthrow plate are fdlibm here.

use super::root_plan::{self, SplitMix};
use super::species_shape::SpeciesShape;
use super::stand_map::{AgeClass, CrownLayer, StandMap, UniformStandMap};
use super::tree_form::{TreeForm, TreeFormKind, TreeSize};
use super::tree_request::{Ground, TreeRequest, UNKNOWN};
use super::tree_shape_plan;
use super::tree_voxels::{self as tv, TreeVoxels};
use crate::fdlibm;
use crate::habitat::Species;
use crate::jmath;
use crate::noise::{self, Noise};
use std::collections::HashSet;

/// Salt of the dead wood hash.
pub const SALT: &str = "feature.deadwood.objects";

crate::landscape::types::java_enum!(
    /// Kind of a dead wood object.
    Kind { LOG, SNAG, BROKEN, WINDTHROW, STUMP }
);

impl Kind {
    pub fn standing(self) -> bool {
        self == Kind::SNAG || self == Kind::BROKEN || self == Kind::STUMP
    }
}

pub const MANAGED_KEEP: f64 = 0.12;
pub const MANAGED_KEEP_CONIFER: f64 = 0.22;
pub const MIN_RESTING: f64 = 0.8;
pub const MAX_GAP_RUN: i32 = 1;
pub const MIN_LOG: i32 = 3;
pub const SOIL_CORE: i8 = 0;
pub const SOIL_RIM: i8 = 1;
pub const SOIL_RIM_DIRT: i8 = 2;
pub const COVER_MOSS: i8 = 0;
pub const COVER_LITTER: i8 = 1;
pub const BIRCH_STAND_SHARE: f64 = 0.65;
const BIRCH_SALT: i64 = 0x4B1E_C0DE_77A3;
const MANAGED_FORMS: [f64; 4] = [0.65, 0.30, 0.05, 0.0];

/// Share of the dead trees a managed stand keeps.
pub fn managed_keep(species: Species) -> f64 {
    if conifer(species) { MANAGED_KEEP_CONIFER } else { MANAGED_KEEP }
}

pub fn conifer(species: Species) -> bool {
    matches!(species, Species::SCOTS_PINE | Species::SPRUCE | Species::FIR | Species::STONE_PINE | Species::LARCH)
}

fn natural_forms(species: Species) -> [f64; 4] {
    use Species as S;
    match species {
        S::OAK => [0.45, 0.30, 0.17, 0.08],
        S::ASH => [0.40, 0.35, 0.17, 0.08],
        S::BEECH => [0.45, 0.10, 0.30, 0.15],
        S::SCOTS_PINE => [0.40, 0.25, 0.22, 0.13],
        S::SPRUCE => [0.30, 0.30, 0.05, 0.35],
        S::BIRCH => [0.40, 0.20, 0.35, 0.05],
        S::NORWAY_MAPLE => [0.55, 0.20, 0.15, 0.10],
        S::BLACK_ALDER => [0.45, 0.25, 0.20, 0.10],
        S::ELM => [0.35, 0.40, 0.15, 0.10],
        S::FIR => [0.35, 0.35, 0.12, 0.18],
        S::SYCAMORE_MAPLE => [0.50, 0.20, 0.18, 0.12],
        S::WHITE_WILLOW => [0.35, 0.10, 0.27, 0.28],
        S::POPLAR => [0.45, 0.18, 0.25, 0.12],
        S::GRAY_ALDER => [0.40, 0.25, 0.22, 0.13],
        S::ROWAN => [0.50, 0.15, 0.25, 0.10],
        S::STONE_PINE => [0.30, 0.38, 0.25, 0.07],
        S::LARCH => [0.40, 0.30, 0.20, 0.10],
        _ => [0.60, 0.15, 0.15, 0.10],
    }
}

fn natural_forms_of(form: TreeFormKind) -> Option<[f64; 4]> {
    match form {
        TreeFormKind::SLENDER => Some([0.25, 0.50, 0.20, 0.05]),
        TreeFormKind::STUNTED | TreeFormKind::MULTI_STEM => Some([0.45, 0.35, 0.15, 0.05]),
        TreeFormKind::MONTANE => Some([0.22, 0.28, 0.05, 0.45]),
        TreeFormKind::DWARF => Some([0.35, 0.40, 0.20, 0.05]),
        _ => None,
    }
}

fn dw_noise(world_seed: i64) -> Noise {
    Noise::new(world_seed).derive(SALT)
}

/// The kind of the dead tree at a trunk site, `None` when a managed stand removed it.
pub fn dead_tree(world_seed: i64, species: Species, form: TreeFormKind, natural: bool, x: i32, z: i32) -> Option<Kind> {
    let n = dw_noise(world_seed);
    if !natural && n.unit(x as i64, z as i64, 1) >= managed_keep(species) {
        return None;
    }
    let forms = if natural { natural_forms_of(form).unwrap_or_else(|| natural_forms(species)) } else { MANAGED_FORMS };
    let mut u = n.unit(x as i64, z as i64, 2);
    let kinds = [Kind::LOG, Kind::SNAG, Kind::BROKEN, Kind::WINDTHROW];
    for i in 0..forms.len() {
        u -= forms[i];
        if u < 0.0 {
            return Some(kinds[i]);
        }
    }
    Some(Kind::LOG)
}

/// The layer of the tree a dead wood object is cut from.
pub fn layer(world_seed: i64, species: Species, natural: bool, x: i32, z: i32) -> CrownLayer {
    let canopy = if natural {
        if conifer(species) { 0.8 } else { 0.5 }
    } else {
        0.7
    };
    if dw_noise(world_seed).unit(x as i64, z as i64, 3) < canopy { CrownLayer::CANOPY } else { CrownLayer::SUBCANOPY }
}

/// Age class of a dead tree in a stand of an age class.
pub fn dead_age(stand: AgeClass, natural: bool) -> AgeClass {
    if natural {
        AgeClass::OLD_GROWTH
    } else if stand == AgeClass::POLE_STAGE {
        AgeClass::MATURE
    } else {
        stand
    }
}

/// Whether a dead birch stands at a site of a birch stand.
pub fn birch_draw(seed: i64, x: i32, z: i32) -> bool {
    let h = noise::mix(seed ^ noise::mix((((x as i64) << 32) | (z as i64 & 0xFFFF_FFFF)) ^ BIRCH_SALT));
    ((h as u64) >> 11) as f64 * (1.0 / 9007199254740992.0) < BIRCH_STAND_SHARE
}

/// The request of the dead wood planner.
#[derive(Clone, Copy)]
pub struct DeadwoodRequest<'a> {
    pub species: Species,
    pub kind: Kind,
    pub layer: CrownLayer,
    pub age: AgeClass,
    pub natural: bool,
    pub world_seed: i64,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub ground: &'a dyn Ground,
    pub form: TreeFormKind,
}

impl<'a> DeadwoodRequest<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        species: Species,
        kind: Kind,
        layer: CrownLayer,
        age: AgeClass,
        natural: bool,
        world_seed: i64,
        x: i32,
        y: i32,
        z: i32,
        ground: &'a dyn Ground,
        form: TreeFormKind,
    ) -> Self {
        assert!(SpeciesShape::supported(species), "no tree shape for {}", species.name());
        DeadwoodRequest { species, kind, layer, age, natural, world_seed, x, y, z, ground, form }
    }
}

/// The request at a trunk site of a stand, `None` when nothing lies there (`DeadwoodPlan.request`).
#[allow(clippy::too_many_arguments)]
pub fn request<'a>(
    world_seed: i64,
    species: Species,
    form: TreeFormKind,
    stump: bool,
    stands: &dyn StandMap,
    x: i32,
    y: i32,
    z: i32,
    ground: &'a dyn Ground,
) -> Option<DeadwoodRequest<'a>> {
    let natural = stands.natural(x, z);
    let kind = if stump {
        if natural { None } else { Some(Kind::STUMP) }
    } else {
        dead_tree(world_seed, species, form, natural, x, z)
    }?;
    let layer = if kind == Kind::STUMP { CrownLayer::CANOPY } else { layer(world_seed, species, natural, x, z) };
    Some(DeadwoodRequest::new(species, kind, layer, dead_age(stands.age_class(x, z), natural), natural, world_seed, x, y, z, ground, form))
}

/// Output of the dead wood planner.
#[derive(Clone, Debug)]
pub struct DeadwoodVoxels {
    pub kind: Kind,
    pub species: Species,
    pub direction: i32,
    pub wood: TreeVoxels,
    pub soil: Vec<i32>,
    pub soil_type: Vec<i8>,
    pub pit: Vec<i32>,
    pub cover: Vec<i32>,
    pub cover_type: Vec<i8>,
    pub cover_wood: Vec<i32>,
}

impl DeadwoodVoxels {
    pub fn empty(&self) -> bool {
        self.wood.wood_count() == 0
    }

    /// The wood blocks written when `free` says which may be written (a block needs its parent written).
    pub fn writable(&self, free: impl Fn(usize) -> bool) -> Vec<bool> {
        let n = self.wood.wood_count();
        let mut written = vec![false; n];
        for i in 0..n {
            let p = self.wood.parent_index(i);
            written[i] = (p < 0 || written[p as usize]) && free(i);
        }
        written
    }

    pub fn cover_kept(&self, i: usize, written: &[bool]) -> bool {
        written[self.cover_wood[i] as usize]
    }

    /// The blocks of the lying stem from the base outwards.
    pub fn lying_stem(&self) -> Vec<usize> {
        if self.direction < 0 {
            return vec![];
        }
        let f = tv::STEP[self.direction as usize];
        let back = self.direction ^ 1;
        let w = &self.wood;
        let mut v: Vec<usize> = (0..w.wood_count()).filter(|&i| w.wood_y(i) == 0 && w.parent(i) == back).collect();
        v.sort_by_key(|&i| w.wood_x(i) * f[0] + w.wood_z(i) * f[2]);
        v
    }
}

/// Plans the dead wood object of the request.
pub fn plan(r: &DeadwoodRequest) -> DeadwoodVoxels {
    let v = plan_once(r);
    if v.empty() && r.kind != Kind::STUMP && r.layer == CrownLayer::SUBCANOPY {
        return plan_once(&DeadwoodRequest { layer: CrownLayer::CANOPY, ..*r });
    }
    v
}

fn plan_once(r: &DeadwoodRequest) -> DeadwoodVoxels {
    let mut rnd = SplitMix::new(dw_noise(r.world_seed).hash_salt(r.x as i64, r.z as i64, 7 + r.kind.ordinal() as i64));
    let mut b = Builder::new(r);
    if r.kind == Kind::STUMP {
        stump(r, &mut b, &mut rnd);
        return b.build(-1);
    }
    let stands = UniformStandMap { age: r.age, natural: r.natural };
    let tree = tree_shape_plan::plan(
        &TreeRequest::new(r.species, r.layer, r.age, r.world_seed, r.x, r.y, r.z)
            .with_stands(Some(&stands))
            .with_size(TreeSize::ONE)
            .with_form(TreeForm::of(r.form)),
    );
    if tree.wood_count() == 0 {
        return b.build(-1);
    }
    let s = Skeleton::new(tree);
    let dir = match r.kind {
        Kind::SNAG => {
            snag(r, &mut b, &s, &mut rnd);
            -1
        }
        Kind::BROKEN => broken(r, &mut b, &s, &mut rnd),
        Kind::WINDTHROW => windthrow(r, &mut b, &s, &mut rnd),
        _ => log(r, &mut b, &s, &mut rnd),
    };
    b.build(dir)
}

fn stump(r: &DeadwoodRequest, b: &mut Builder, rnd: &mut SplitMix) {
    let shape = SpeciesShape::expect(r.species);
    let dbh = shape.dbh.get(r.age) as f64 * (0.7 + 0.4 * rnd.next()) * r.form.dbh() as f64;
    let radius = jmath::clamp_long(jmath::round(dbh * 0.08 * 1.15) as i32 as i64, 2, 7);
    b.wood(0, 0, 0, radius, tv::DOWN, -1, tv::LOWER);
}

fn unit_of(h: i64) -> f64 {
    ((h as u64) >> 11) as f64 * (1.0 / 9007199254740992.0)
}

fn snag(r: &DeadwoodRequest, b: &mut Builder, s: &Skeleton, rnd: &mut SplitMix) {
    use Species as S;
    let range = match r.species {
        S::OAK => [0.6, 0.85],
        S::SCOTS_PINE => [0.35, 0.8],
        S::SPRUCE | S::FIR | S::LARCH => [0.5, 0.9],
        S::STONE_PINE => [0.35, 0.75],
        S::BIRCH => [0.25, 0.5],
        S::ASH => [0.6, 0.85],
        S::ELM => [0.5, 0.8],
        S::WHITE_WILLOW => [0.2, 0.5],
        S::POPLAR => [0.35, 0.7],
        _ => [0.3, 0.65],
    };
    let frac = range[0] + (range[1] - range[0]) * rnd.next();
    let top = 3.max(jmath::round(frac * s.height() as f64) as i32);
    let b0 = s.chain_index_at_height(top);
    let keep_radius = match r.species {
        S::SCOTS_PINE | S::SPRUCE | S::FIR | S::STONE_PINE | S::LARCH => 1,
        _ => 2,
    };
    let max_depth = match r.species {
        S::OAK => 6,
        S::ASH => 4,
        S::SPRUCE | S::FIR | S::STONE_PINE | S::LARCH => 2,
        S::SCOTS_PINE | S::BIRCH => 1,
        _ => 3,
    };
    let stag_head = r.species == S::OAK || r.species == S::ASH;
    let t = &s.tree;
    let snag_top = t.wood_y(s.chain[b0 as usize] as usize);
    let limb_top = snag_top + if stag_head { 5 } else { 0 };
    let stub_chance = match r.species {
        S::SCOTS_PINE => 0.3,
        S::SPRUCE | S::FIR | S::STONE_PINE | S::LARCH => 0.55,
        _ => 1.0,
    };
    let mut kept = vec![-1i32; t.wood_count()];
    for i in 0..t.wood_count() {
        let p = t.parent_index(i);
        let on_chain = s.chain_pos[i] >= 0;
        let skip = if on_chain {
            s.chain_pos[i] > b0
        } else {
            s.depth[i] > max_depth || t.radius(i) < keep_radius || s.attach[i] >= b0 || t.wood_y(i) > limb_top
        };
        if skip {
            continue;
        }
        if p >= 0 && kept[p as usize] < 0 {
            continue;
        }
        if !on_chain
            && s.depth[i] == 1
            && stub_chance < 1.0
            && unit_of(noise::mix(
                r.world_seed ^ noise::key((r.x + t.wood_x(i)) as i64, (r.z + t.wood_z(i)) as i64, t.wood_y(i) as i64),
            )) >= stub_chance
        {
            continue;
        }
        let at = b.wood_if_free(
            t.wood_x(i),
            t.wood_y(i),
            t.wood_z(i),
            7.min(t.radius(i)),
            t.parent(i),
            if p < 0 { -1 } else { kept[p as usize] },
            t.bark(i),
        );
        kept[i] = at;
    }
    let top_node = s.chain[b0 as usize];
    splinter(b, s, kept[top_node as usize], top_node, rnd);
}

fn splinter(b: &mut Builder, s: &Skeleton, at: i32, node: i32, rnd: &mut SplitMix) {
    if at < 0 {
        return;
    }
    let t = &s.tree;
    let n = node as usize;
    let r = t.radius(n);
    let x = t.wood_x(n);
    let y = t.wood_y(n);
    let z = t.wood_z(n);
    let first = b.wood_if_free(x, y + 1, z, 1.max(r / 2), tv::DOWN, at, t.bark(n));
    if first >= 0 && r >= 3 && rnd.next() < 0.5 {
        b.wood_if_free(x, y + 2, z, 1.max(r / 3), tv::DOWN, first, t.bark(n));
    }
}

fn broken(r: &DeadwoodRequest, b: &mut Builder, s: &Skeleton, rnd: &mut SplitMix) -> i32 {
    let height = 2 + (rnd.next() * 7.0) as i32;
    let b0 = s.chain_index_at_height(height - 1);
    let t = &s.tree;
    let mut prev = -1;
    for k in 0..=b0 {
        let i = s.chain[k as usize] as usize;
        prev = b.wood_if_free(t.wood_x(i), t.wood_y(i), t.wood_z(i), 7.min(t.radius(i)), t.parent(i), prev, t.bark(i));
        if prev < 0 {
            return -1;
        }
    }
    splinter(b, s, prev, s.chain[b0 as usize], rnd);
    let from = b0 + 1;
    let count = s.thick_end() - from;
    if count < MIN_LOG {
        return -1;
    }
    let dir = direction(r, rnd, 2, count, false);
    if dir < 0 {
        return -1;
    }
    let fit = fit(r, dir, 2, count);
    lying(r, b, s, from, fit, dir, 2, -1, opposite(dir), 2, 4, rnd);
    dir
}

fn windthrow(r: &DeadwoodRequest, b: &mut Builder, s: &Skeleton, rnd: &mut SplitMix) -> i32 {
    let count = s.thick_end();
    if count < MIN_LOG + 1 {
        return log(r, b, s, rnd);
    }
    let dir = direction(r, rnd, 1, count, true);
    if dir < 0 {
        return -1;
    }
    let fit = fit(r, dir, 1, count);
    let t = &s.tree;
    let f = tv::STEP[dir as usize];
    let l = lateral(dir);
    let r0 = 7.min(t.radius(0) + 1);
    let hub = b.wood(0, 0, 0, r0, opposite(dir), -1, tv::LOWER);
    lying(r, b, s, 0, fit, dir, 1, hub, opposite(dir), 2, 5, rnd);
    let dbh = t.radius(0) as f64 / 0.08 / 100.0;
    let plate = jmath::clamp(0.9 + 2.2 * dbh, 1.2, 3.0) * if r.species == Species::SPRUCE { 1.25 } else { 1.0 };
    let reach = plate.ceil() as i32;
    let cy = plate - 0.5;
    let collar = b.wood_grounded(-f[0], 0, -f[2], 1.max(r0 - 1), dir, hub, tv::LOWER);
    let laterals = root_plan::laterals(r.species, CrownLayer::CANOPY, r.age, r.world_seed, r.x, r.z, t.radius(0));
    let along: Vec<f64> =
        laterals.iter().map(|lat| fdlibm::cos(lat[0]) * f[0] as f64 + fdlibm::sin(lat[0]) * f[2] as f64).collect();
    let mut order: Vec<usize> = (0..laterals.len()).collect();
    order.sort_by(|&x, &y| along[x].total_cmp(&along[y]));
    let mut k = 0;
    while k < order.len() && collar >= 0 {
        let i = order[k];
        if along[i] > 0.35 && k >= 3 {
            break;
        }
        let side = fdlibm::cos(laterals[i][0]) * l[0] as f64 + fdlibm::sin(laterals[i][0]) * l[2] as f64;
        let up = jmath::max(0.0, -along[i]);
        let norm = jmath::hypot(side, up);
        if norm < 1e-6 {
            k += 1;
            continue;
        }
        let length = jmath::round(jmath::min(laterals[i][1], plate + 0.3) - 0.3 + 0.6 * rnd.next()) as i32;
        plate_root(b, collar, side / norm, up / norm, length, laterals[i][2] as i32, f, l);
        k += 1;
    }
    for u in -reach..=reach {
        for v in 0..=2 * reach {
            let rho = ((u * u) as f64 + (v as f64 - cy) * (v as f64 - cy)).sqrt();
            if rho > plate + 0.2 || u == 0 && v == 0 {
                continue;
            }
            let rel = rho / plate;
            let h = noise::mix(
                r.world_seed
                    ^ noise::key(
                        (r.x as i64).wrapping_add((u as i64).wrapping_mul(31)),
                        (r.z as i64).wrapping_add((v as i64).wrapping_mul(17)),
                        0x5011,
                    ),
            );
            let hv = unit_of(h);
            if rel > 0.85 && hv < 0.35 {
                continue;
            }
            let ty = if rel < 0.55 {
                SOIL_CORE
            } else if hv < 0.65 {
                SOIL_RIM
            } else {
                SOIL_RIM_DIRT
            };
            b.soil(u * l[0], v, u * l[2], ty);
        }
    }
    let base_top = r.ground.top(r.x, r.z);
    for a in -reach..=-1 {
        for u in -reach..=reach {
            let e = (a * a + u * u) as f64 / ((plate + 0.25) * (plate + 0.25));
            if e > 1.0 {
                continue;
            }
            let dx = a * f[0] + u * l[0];
            let dz = a * f[2] + u * l[2];
            let top = r.ground.top(r.x + dx, r.z + dz);
            if top == UNKNOWN || (top - base_top).abs() > 1 || !known(r.ground, r.x + dx, r.z + dz) {
                continue;
            }
            b.pit(dx, dz, if e <= 0.35 && plate >= 2.0 { 2 } else { 1 });
        }
    }
    dir
}

#[allow(clippy::too_many_arguments)]
fn plate_root(b: &mut Builder, collar: i32, su: f64, sv: f64, length: i32, radius: i32, f: [i32; 3], l: [i32; 3]) {
    let cu = 0.5;
    let cv = 0.5;
    let mut u = 0;
    let mut v = 0;
    let mut t_max_u = if su > 0.0 {
        (1.0 - cu) / su
    } else if su < 0.0 {
        cu / -su
    } else {
        f64::MAX
    };
    let mut t_max_v = if sv > 0.0 { (1.0 - cv) / sv } else { f64::MAX };
    let t_du = if su == 0.0 { f64::MAX } else { 1.0 / su.abs() };
    let t_dv = if sv == 0.0 { f64::MAX } else { 1.0 / sv };
    let mut parent = collar;
    let mut k = 0;
    while k < length && parent >= 0 {
        let mut du = 0;
        let mut dv = 0;
        if t_max_u <= t_max_v {
            du = if su > 0.0 { 1 } else { -1 };
            t_max_u += t_du;
        } else {
            dv = 1;
            t_max_v += t_dv;
        }
        u += du;
        v += dv;
        let pdir = if du != 0 { dir_of(-du * l[0], 0, -du * l[2]) } else { tv::DOWN };
        let rad = if k < 2 { radius.clamp(1, 2) } else { 1 };
        parent = b.wood_grounded(u * l[0] - f[0], v, u * l[2] - f[2], rad, pdir, parent, tv::ROOT);
        k += 1;
    }
}

fn log(r: &DeadwoodRequest, b: &mut Builder, s: &Skeleton, rnd: &mut SplitMix) -> i32 {
    let thick = s.thick_end();
    if thick < MIN_LOG {
        return -1;
    }
    let from_base = rnd.next() < 0.35;
    let from = if from_base { 0 } else { (thick - MIN_LOG).min(((0.15 + 0.35 * rnd.next()) * thick as f64) as i32) };
    let conifer = conifer(r.species);
    let share = if !r.natural {
        0.8 + 0.2 * rnd.next()
    } else if conifer {
        0.55 + 0.45 * rnd.next()
    } else {
        0.3 + 0.45 * rnd.next()
    };
    let count = jmath::clamp_long(jmath::round(share * (thick - from) as f64) as i32 as i64, MIN_LOG, thick - from);
    let dir = direction(r, rnd, 0, count, false);
    if dir < 0 {
        return -1;
    }
    let mut fit_n = fit(r, dir, 0, count);
    let mut start = 0;
    let mut back = 1;
    while !from_base && fit_n < count && back <= count - MIN_LOG {
        let f = fit(r, dir, -back, count);
        if f > fit_n {
            fit_n = f;
            start = -back;
        }
        back += 1;
    }
    let first = lying(r, b, s, from, fit_n, dir, start, -1, opposite(dir), 2, 2, rnd);
    if from_base && first >= 0 {
        let t = &s.tree;
        let r0 = 7.min(t.radius(0));
        let f = tv::STEP[dir as usize];
        let l = lateral(dir);
        b.wood_grounded(-f[0], 0, -f[2], 1.max(r0 - 1), dir, first, tv::LOWER);
        let mut side = -1;
        while side <= 1 {
            let len = 1 + (rnd.next() * 2.0) as i32;
            let mut parent = first;
            for k in 1..=len {
                parent = b.wood_grounded(
                    side * k * l[0],
                    0,
                    side * k * l[2],
                    1.max(r0 / 2 - k + 1),
                    dir_of(-side * l[0], 0, -side * l[2]),
                    parent,
                    tv::LOWER,
                );
                if parent < 0 {
                    break;
                }
            }
            side += 2;
        }
        b.wood_grounded(0, 1, 0, 1.max(r0 / 2), tv::DOWN, first, tv::LOWER);
    }
    if first < 0 { -1 } else { dir }
}

#[allow(clippy::too_many_arguments)]
fn lying(
    r: &DeadwoodRequest,
    b: &mut Builder,
    s: &Skeleton,
    from: i32,
    count: i32,
    dir: i32,
    start: i32,
    parent_index: i32,
    parent_dir: i32,
    min_radius: i32,
    max_depth: i32,
    rnd: &mut SplitMix,
) -> i32 {
    let t = &s.tree;
    let f = tv::STEP[dir as usize];
    let l = lateral(dir);
    let mut first = -1;
    let mut prev = parent_index;
    let mut placed_at = vec![-1i32; t.wood_count()];
    let conifer = conifer(r.species);
    for k in 0..count {
        let node = s.chain[(from + k) as usize] as usize;
        let a = start + k;
        let at = b.wood(
            a * f[0],
            0,
            a * f[2],
            7.min(t.radius(node)),
            if k == 0 { parent_dir } else { opposite(dir) },
            prev,
            t.bark(node),
        );
        if at < 0 {
            break;
        }
        if k == 0 {
            first = at;
        }
        prev = at;
        placed_at[node] = at;
        let mut side = -1;
        while side <= 1 {
            let h = rnd.next();
            if h < 0.4 {
                let ty = if conifer {
                    if h < 0.32 { COVER_MOSS } else { COVER_LITTER }
                } else if h < 0.24 {
                    COVER_LITTER
                } else {
                    COVER_MOSS
                };
                b.cover(a * f[0] + side * l[0], a * f[2] + side * l[2], ty, at);
            }
            side += 2;
        }
    }
    let end = from + count;
    let mut heading = vec![0i32; t.wood_count()];
    for i in 1..t.wood_count() {
        if s.chain_pos[i] >= 0 {
            continue;
        }
        let p = t.parent_index(i) as usize;
        if s.attach[i] < from || s.attach[i] >= end || placed_at[p] < 0 || t.radius(i) < min_radius || s.depth[i] > max_depth {
            continue;
        }
        let c = s.chain[s.attach[i] as usize] as usize;
        let ox = t.wood_x(i) - t.wood_x(c);
        let oy = t.wood_y(i) - t.wood_y(c);
        let oz = t.wood_z(i) - t.wood_z(c);
        let a = ox * f[0] + oz * f[2];
        let bl = ox * l[0] + oz * l[2];
        let along = start + (s.attach[i] - from) + oy;
        let up = -a;
        let pv = tv::STEP[t.parent(i) as usize];
        let pa = pv[0] * f[0] + pv[2] * f[2];
        let pb = pv[0] * l[0] + pv[2] * l[2];
        let pdir = dir_of(pv[1] * f[0] + pb * l[0], -pa, pv[1] * f[2] + pb * l[2]);
        if up < 0 || up == 0 && (pdir == tv::UP || pdir == tv::DOWN) || s.chain_pos[p] < 0 && pdir != heading[p] {
            continue;
        }
        if up == 0 && bl == 0 && SpeciesShape::low_fork(r.species) {
            continue;
        }
        let at = b.wood_grounded(along * f[0] + bl * l[0], up, along * f[2] + bl * l[2], 7.min(t.radius(i)), pdir, placed_at[p], t.bark(i));
        placed_at[i] = at;
        heading[i] = pdir;
    }
    first
}

fn direction(r: &DeadwoodRequest, rnd: &mut SplitMix, start: i32, count: i32, windthrow: bool) -> i32 {
    use tv::{EAST, NORTH, SOUTH, WEST};
    let g = r.ground;
    let gx = slope(g, r.x + 2, r.z, r.x - 2, r.z);
    let gz = slope(g, r.x, r.z + 2, r.x, r.z - 2);
    let flip = rnd.next() < 0.5;
    let order: [i32; 4] = if gx.abs() + gz.abs() >= 2 {
        if gx.abs() > gz.abs() {
            if flip { [NORTH, SOUTH, EAST, WEST] } else { [SOUTH, NORTH, WEST, EAST] }
        } else if flip {
            [EAST, WEST, NORTH, SOUTH]
        } else {
            [WEST, EAST, SOUTH, NORTH]
        }
    } else if windthrow {
        let u = rnd.next();
        if u < 0.5 {
            [EAST, NORTH, SOUTH, WEST]
        } else if u < 0.7 {
            [NORTH, EAST, SOUTH, WEST]
        } else if u < 0.9 {
            [SOUTH, EAST, NORTH, WEST]
        } else {
            [WEST, NORTH, SOUTH, EAST]
        }
    } else {
        let mut o = [NORTH, SOUTH, WEST, EAST];
        for i in (1..o.len()).rev() {
            let j = (rnd.next() * (i + 1) as f64) as usize;
            o.swap(i, j);
        }
        o
    };
    let mut best = -1;
    let mut best_fit = MIN_LOG - 1;
    let mut best_gaps = i32::MAX;
    for d in order {
        let fit = fit(r, d, start, count);
        if fit < MIN_LOG {
            continue;
        }
        let gaps = gaps(r, d, start, fit);
        if fit > best_fit || fit == best_fit && gaps < best_gaps {
            best = d;
            best_fit = fit;
            best_gaps = gaps;
        }
    }
    best
}

fn known(g: &dyn Ground, x: i32, z: i32) -> bool {
    g.top(x + 1, z) != UNKNOWN && g.top(x - 1, z) != UNKNOWN && g.top(x, z + 1) != UNKNOWN && g.top(x, z - 1) != UNKNOWN
}

fn slope(g: &dyn Ground, x1: i32, z1: i32, x0: i32, z0: i32) -> i32 {
    let a = g.top(x1, z1);
    let b = g.top(x0, z0);
    if a == UNKNOWN || b == UNKNOWN { 0 } else { a - b }
}

/// Longest lying length from `start` towards `dir` resting on the ground.
pub fn fit(r: &DeadwoodRequest, dir: i32, start: i32, count: i32) -> i32 {
    let f = tv::STEP[dir as usize];
    let mut gap = Vec::with_capacity(count.max(0) as usize);
    for k in 0..count {
        let top = r.ground.top(r.x + (start + k) * f[0], r.z + (start + k) * f[2]);
        if top == UNKNOWN || top >= r.y {
            break;
        }
        let air = r.y - 1 - top;
        if air > 1 {
            break;
        }
        gap.push(air);
    }
    let n = gap.len() as i32;
    let mut best = 0;
    let mut ones = 0;
    let mut run = 0;
    for len in 1..=n {
        if gap[(len - 1) as usize] == 1 {
            ones += 1;
            run += 1;
            if run > MAX_GAP_RUN {
                break;
            }
            continue;
        }
        run = 0;
        if ones as f64 <= (1.0 - MIN_RESTING) * len as f64 + 1e-9 {
            best = len;
        }
    }
    best
}

/// Count of the blocks of one air gap under a lying length.
pub fn gaps(r: &DeadwoodRequest, dir: i32, start: i32, len: i32) -> i32 {
    let f = tv::STEP[dir as usize];
    let mut n = 0;
    for k in 0..len {
        let top = r.ground.top(r.x + (start + k) * f[0], r.z + (start + k) * f[2]);
        if top != UNKNOWN && r.y - 1 - top == 1 {
            n += 1;
        }
    }
    n
}

pub fn lateral(dir: i32) -> [i32; 3] {
    let f = tv::STEP[dir as usize];
    [-f[2], 0, f[0]]
}

pub fn opposite(dir: i32) -> i32 {
    dir ^ 1
}

pub fn dir_of(dx: i32, dy: i32, dz: i32) -> i32 {
    for d in 0..6 {
        let s = tv::STEP[d];
        if s[0] == dx && s[1] == dy && s[2] == dz {
            return d as i32;
        }
    }
    panic!("not a unit vector: {dx}, {dy}, {dz}");
}

struct Skeleton {
    tree: TreeVoxels,
    chain: Vec<i32>,
    chain_pos: Vec<i32>,
    attach: Vec<i32>,
    depth: Vec<i32>,
}

impl Skeleton {
    fn new(t: TreeVoxels) -> Self {
        let n = t.wood_count();
        let mut best = vec![-1i32; n];
        for i in 1..n {
            let p = t.parent_index(i) as usize;
            let c = best[p];
            if c < 0
                || t.radius(i) > t.radius(c as usize)
                || t.radius(i) == t.radius(c as usize) && t.parent(i) == tv::DOWN && t.parent(c as usize) != tv::DOWN
            {
                best[p] = i as i32;
            }
        }
        let mut chain = Vec::new();
        let mut i = 0i32;
        while i >= 0 {
            chain.push(i);
            i = best[i as usize];
        }
        let mut chain_pos = vec![-1i32; n];
        for (k, &c) in chain.iter().enumerate() {
            chain_pos[c as usize] = k as i32;
        }
        let mut attach = vec![0i32; n];
        let mut depth = vec![0i32; n];
        for i in 0..n {
            if chain_pos[i] >= 0 {
                attach[i] = chain_pos[i];
                depth[i] = 0;
            } else {
                let p = t.parent_index(i) as usize;
                attach[i] = attach[p];
                depth[i] = depth[p] + 1;
            }
        }
        Skeleton { tree: t, chain, chain_pos, attach, depth }
    }

    fn height(&self) -> i32 {
        self.tree.wood_y(*self.chain.last().expect("a chain") as usize) + 1
    }

    fn chain_index_at_height(&self, dy: i32) -> i32 {
        let mut k = 0;
        while k + 1 < self.chain.len() && self.tree.wood_y(self.chain[k + 1] as usize) <= dy {
            k += 1;
        }
        k as i32
    }

    fn thick_end(&self) -> i32 {
        let mut k = 0;
        while k < self.chain.len() && self.tree.radius(self.chain[k] as usize) >= 2 {
            k += 1;
        }
        k as i32
    }
}

struct Builder<'r, 'a> {
    r: &'r DeadwoodRequest<'a>,
    wood: Vec<i32>,
    radius: Vec<i8>,
    parent: Vec<i8>,
    parent_index: Vec<i32>,
    bark: Vec<i8>,
    soil: Vec<i32>,
    soil_type: Vec<i8>,
    pit: Vec<i32>,
    cover: Vec<i32>,
    cover_type: Vec<i8>,
    cover_wood: Vec<i32>,
    taken: HashSet<i32>,
}

impl<'r, 'a> Builder<'r, 'a> {
    fn new(r: &'r DeadwoodRequest<'a>) -> Self {
        Builder {
            r,
            wood: Vec::new(),
            radius: Vec::new(),
            parent: Vec::new(),
            parent_index: Vec::new(),
            bark: Vec::new(),
            soil: Vec::new(),
            soil_type: Vec::new(),
            pit: Vec::new(),
            cover: Vec::new(),
            cover_type: Vec::new(),
            cover_wood: Vec::new(),
            taken: HashSet::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn wood(&mut self, dx: i32, dy: i32, dz: i32, rad: i32, dir: i32, parent_idx: i32, bark_type: i32) -> i32 {
        if dy < 0 || !(-64..=63).contains(&dx) || !(-64..=63).contains(&dz) || !self.taken.insert(tv::pack(dx, dy, dz)) {
            return -1;
        }
        let i = self.wood.len() as i32;
        self.wood.push(tv::pack(dx, dy, dz));
        self.radius.push(rad.clamp(1, 7) as i8);
        self.parent.push(dir as i8);
        self.parent_index.push(parent_idx);
        self.bark.push(bark_type as i8);
        i
    }

    #[allow(clippy::too_many_arguments)]
    fn wood_grounded(&mut self, dx: i32, dy: i32, dz: i32, rad: i32, dir: i32, parent_idx: i32, bark_type: i32) -> i32 {
        if parent_idx < 0 || !self.above(dx, dy, dz) {
            return -1;
        }
        self.wood(dx, dy, dz, rad, dir, parent_idx, bark_type)
    }

    #[allow(clippy::too_many_arguments)]
    fn wood_if_free(&mut self, dx: i32, dy: i32, dz: i32, rad: i32, dir: i32, parent_idx: i32, bark_type: i32) -> i32 {
        if !self.above(dx, dy, dz) {
            return -1;
        }
        self.wood(dx, dy, dz, rad, dir, parent_idx, bark_type)
    }

    fn above(&self, dx: i32, dy: i32, dz: i32) -> bool {
        let top = self.r.ground.top(self.r.x + dx, self.r.z + dz);
        top != UNKNOWN && self.r.y + dy > top
    }

    fn soil(&mut self, dx: i32, dy: i32, dz: i32, ty: i8) {
        if !self.above(dx, dy, dz) || !self.taken.insert(tv::pack(dx, dy, dz)) {
            return;
        }
        self.soil.push(tv::pack(dx, dy, dz));
        self.soil_type.push(ty);
    }

    fn pit(&mut self, dx: i32, dz: i32, depth: i32) {
        self.pit.push(tv::pack(dx, depth, dz));
    }

    fn cover(&mut self, dx: i32, dz: i32, ty: i8, wood_index: i32) {
        let top = self.r.ground.top(self.r.x + dx, self.r.z + dz);
        let p = tv::pack(dx, 0, dz);
        if top == UNKNOWN || top != self.r.y - 1 || self.taken.contains(&p) {
            return;
        }
        if self.cover.contains(&p) {
            return;
        }
        self.cover.push(p);
        self.cover_wood.push(wood_index);
        self.cover_type.push(ty);
    }

    fn build(mut self, dir: i32) -> DeadwoodVoxels {
        let mut cover = Vec::new();
        let mut cover_wood = Vec::new();
        let mut cover_type = Vec::new();
        for i in 0..self.cover.len() {
            if !self.taken.contains(&self.cover[i]) {
                cover.push(self.cover[i]);
                cover_wood.push(self.cover_wood[i]);
                cover_type.push(self.cover_type[i]);
            }
        }
        let r = self.r;
        let height = if self.wood.is_empty() { 0.0 } else { 1.0 };
        let t = TreeVoxels::new(
            r.x,
            r.y,
            r.z,
            std::mem::take(&mut self.wood),
            std::mem::take(&mut self.radius),
            std::mem::take(&mut self.parent),
            std::mem::take(&mut self.parent_index),
            std::mem::take(&mut self.bark),
            vec![],
            vec![],
            height,
        );
        DeadwoodVoxels {
            kind: r.kind,
            species: r.species,
            direction: dir,
            wood: t,
            soil: self.soil,
            soil_type: self.soil_type,
            pit: self.pit,
            cover,
            cover_type,
            cover_wood,
        }
    }
}
