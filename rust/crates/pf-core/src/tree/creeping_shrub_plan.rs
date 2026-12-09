//! `CreepingShrubPlan`: the planner of a creeping shrub (dwarf mountain pine) over the ground, a pure function of the
//! request. A line-by-line port; the random numbers are `java.util.SplittableRandom` ([`JavaSplittableRandom`]) and
//! `Math.cos`/`sin` are fdlibm here.

use super::tree_request::{self, Ground as TopGround};
use super::tree_voxels::{self as tv, TreeVoxels};
use crate::fdlibm;
use crate::noise::Noise;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

/// Salt of the shrub hash.
pub const SALT: &str = "tree.creeping_shrub";
const BASE_RADIUS: i32 = 2;
const MIN_STEMS: i32 = 3;
const MAX_STEMS: i32 = 6;
const MIN_LENGTH: i32 = 3;
const MAX_LENGTH: i32 = 6;
const FILL: f64 = 0.7;
/// A column without a known ground.
pub const UNKNOWN: i32 = i32::MIN;

/// `java.util.SplittableRandom` (the parts the planners use).
#[derive(Clone, Copy, Debug)]
pub struct JavaSplittableRandom {
    seed: i64,
}

const GOLDEN_GAMMA: i64 = 0x9e3779b97f4a7c15u64 as i64;

impl JavaSplittableRandom {
    pub fn new(seed: i64) -> Self {
        JavaSplittableRandom { seed }
    }

    fn next_seed(&mut self) -> i64 {
        self.seed = self.seed.wrapping_add(GOLDEN_GAMMA);
        self.seed
    }

    fn mix64(z: i64) -> i64 {
        let mut z = z as u64;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        (z ^ (z >> 31)) as i64
    }

    fn mix32(z: i64) -> i32 {
        let mut z = z as u64;
        z = (z ^ (z >> 33)).wrapping_mul(0x62a9d9ed799705f5);
        ((z ^ (z >> 28)).wrapping_mul(0xcb24d0a5c88c35b3) >> 32) as i32
    }

    pub fn next_long(&mut self) -> i64 {
        let s = self.next_seed();
        Self::mix64(s)
    }

    pub fn next_int(&mut self) -> i32 {
        let s = self.next_seed();
        Self::mix32(s)
    }

    /// `nextInt(bound)` (bound > 0).
    pub fn next_int_bound(&mut self, bound: i32) -> i32 {
        assert!(bound > 0, "bound must be positive");
        let mut r = self.next_int();
        let m = bound - 1;
        if bound & m == 0 {
            r &= m;
        } else {
            let mut u = ((r as u32) >> 1) as i32;
            loop {
                r = u % bound;
                if u.wrapping_add(m).wrapping_sub(r) >= 0 {
                    break;
                }
                u = ((self.next_int() as u32) >> 1) as i32;
            }
        }
        r
    }

    pub fn next_double(&mut self) -> f64 {
        ((self.next_long() as u64) >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    pub fn next_boolean(&mut self) -> bool {
        self.next_int() < 0
    }
}

/// Free height of a column relative to the shrub base (`CreepingShrubPlan.Ground`).
pub trait ShrubGround {
    fn free(&self, dx: i32, dz: i32) -> i32;
}

impl<F: Fn(i32, i32) -> i32> ShrubGround for F {
    fn free(&self, dx: i32, dz: i32) -> i32 {
        self(dx, dz)
    }
}

/// Flat ground (`Ground.FLAT`).
pub struct Flat;

impl ShrubGround for Flat {
    fn free(&self, _dx: i32, _dz: i32) -> i32 {
        0
    }
}

/// The ground from the tops of the columns (`Ground.ofTops`).
pub struct OfTops<'a> {
    pub tops: &'a dyn TopGround,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub reach: i32,
}

impl ShrubGround for OfTops<'_> {
    fn free(&self, dx: i32, dz: i32) -> i32 {
        let top = self.tops.top(self.x + dx, self.z + dz);
        if top == tree_request::UNKNOWN {
            return UNKNOWN;
        }
        let free = top + 1 - self.y;
        if free.abs() > self.reach { UNKNOWN } else { free }
    }
}

/// The request of the shrub planner.
#[derive(Clone, Copy)]
pub struct ShrubRequest<'a> {
    pub seed: i64,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub size: f32,
    pub ground: &'a dyn ShrubGround,
}

/// Plans the shrub of the request.
pub fn plan(r: &ShrubRequest) -> TreeVoxels {
    Builder::new(r).build()
}

/// `Math.round(float)`.
fn round_f(x: f32) -> i32 {
    if x.is_nan() {
        return 0;
    }
    let f = x.floor();
    let v = if x - f >= 0.5 { f + 1.0 } else { f };
    v as i32
}

struct Builder<'a, 'b> {
    r: &'b ShrubRequest<'a>,
    random: JavaSplittableRandom,
    wood: Vec<i32>,
    radius: Vec<i32>,
    parent: Vec<i32>,
    parent_index: Vec<i32>,
    wood_at: HashMap<i32, i32>,
    leaves: Vec<i32>,
    leaf_set: HashSet<i32>,
    top: i32,
}

impl<'a, 'b> Builder<'a, 'b> {
    fn new(r: &'b ShrubRequest<'a>) -> Self {
        Builder {
            r,
            random: JavaSplittableRandom::new(Noise::new(r.seed).derive(SALT).hash(r.x as i64, r.z as i64)),
            wood: Vec::new(),
            radius: Vec::new(),
            parent: Vec::new(),
            parent_index: Vec::new(),
            wood_at: HashMap::new(),
            leaves: Vec::new(),
            leaf_set: HashSet::new(),
            top: 0,
        }
    }

    fn build(mut self) -> TreeVoxels {
        self.add(0, 0, 0, BASE_RADIUS, tv::DOWN, -1);
        let size = 0.3f32.max(self.r.size);
        let drawn = (MIN_STEMS + self.random.next_int_bound(MAX_STEMS - MIN_STEMS + 1)) as f32;
        let stems = 2.max(round_f(drawn * 1.0f32.min(size)));
        let start = self.random.next_double() * 2.0 * PI;
        for s in 0..stems {
            let azimuth = start
                + s as f64 * 2.0 * PI / stems as f64
                + (self.random.next_double() - 0.5) * 0.9 * PI / stems as f64;
            let len_drawn = (MIN_LENGTH + self.random.next_int_bound(MAX_LENGTH - MIN_LENGTH + 1)) as f32;
            let length = 1.max(round_f(len_drawn * size));
            let rise = 1 + self.random.next_int_bound(2);
            let side = self.random.next_double() < 0.5;
            let side_turn = if self.random.next_boolean() { 0.9 } else { -0.9 };
            let end = self.stem(0, azimuth, length, rise);
            if side && end >= 0 {
                let mid = self.middle(end, length / 2);
                if mid > 0 {
                    self.stem(mid, azimuth + side_turn, 1.max(length / 2), 1);
                }
            }
        }
        self.needles(0, 0, 0, 0.5);
        self.voxels()
    }

    fn middle(&self, index: i32, steps: i32) -> i32 {
        let mut i = index;
        let mut k = 0;
        while k < steps && i > 0 {
            i = self.parent_index[i as usize];
            k += 1;
        }
        i
    }

    fn stem(&mut self, from: i32, azimuth: f64, length: i32, rise: i32) -> i32 {
        let ax = fdlibm::cos(azimuth);
        let az = fdlibm::sin(azimuth);
        let mut cur = from;
        let fp = self.wood[from as usize];
        let mut cx = tv::unpack_x(fp);
        let mut cy = tv::unpack_y(fp);
        let mut cz = tv::unpack_z(fp);
        let sx = cx;
        let sz = cz;
        let step_x = if ax >= 0.0 { 1 } else { -1 };
        let step_z = if az >= 0.0 { 1 } else { -1 };
        let mut laid = 0;
        let mut last = -1;
        let half = 1.max(length / 2);
        while laid < length {
            let off_x = ((cx + step_x - sx) as f64 * az - (cz - sz) as f64 * ax).abs();
            let off_z = ((cx - sx) as f64 * az - (cz + step_z - sz) as f64 * ax).abs();
            let tx = if off_x <= off_z { cx + step_x } else { cx };
            let tz = if off_x <= off_z { cz } else { cz + step_z };
            if tx.abs() > 60 || tz.abs() > 60 {
                break;
            }
            let g = self.r.ground.free(tx, tz);
            if g == UNKNOWN || g > cy + 1 {
                break;
            }
            let rad = if laid < half { BASE_RADIUS } else { 1 };
            if g == cy + 1 {
                let rr = rad.min(self.radius[cur as usize]);
                cur = self.add(cx, cy + 1, cz, rr, tv::DOWN, cur);
                if cur < 0 {
                    break;
                }
                cy += 1;
            }
            let dir = if tx > cx {
                tv::WEST
            } else if tx < cx {
                tv::EAST
            } else if tz > cz {
                tv::NORTH
            } else {
                tv::SOUTH
            };
            let rr = rad.min(self.radius[cur as usize]);
            let next = self.add(tx, cy, tz, rr, dir, cur);
            if next < 0 {
                break;
            }
            cur = next;
            cx = tx;
            cz = tz;
            while g < cy - 1 && cy > 0 {
                let down = self.add(cx, cy - 1, cz, 1, tv::UP, cur);
                if down < 0 {
                    break;
                }
                cur = down;
                cy -= 1;
            }
            laid += 1;
            last = cur;
            if laid > length / 3 {
                self.needles(cx, cy, cz, FILL);
            }
        }
        if last < 0 {
            return -1;
        }
        for _ in 0..rise {
            let up = self.add(cx, cy + 1, cz, 1, tv::DOWN, cur);
            if up < 0 {
                break;
            }
            cur = up;
            cy += 1;
            self.needles(cx, cy, cz, 0.85);
        }
        self.tuft(cx, cy, cz);
        cur
    }

    fn needles(&mut self, x: i32, y: i32, z: i32, fill: f64) {
        self.leaf(x, y + 1, z, 1.0);
        self.leaf(x + 1, y, z, fill);
        self.leaf(x - 1, y, z, fill);
        self.leaf(x, y, z + 1, fill);
        self.leaf(x, y, z - 1, fill);
        self.leaf(x + 1, y + 1, z, fill * 0.6);
        self.leaf(x - 1, y + 1, z, fill * 0.6);
        self.leaf(x, y + 1, z + 1, fill * 0.6);
        self.leaf(x, y + 1, z - 1, fill * 0.6);
    }

    fn tuft(&mut self, x: i32, y: i32, z: i32) {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let corner = if dx != 0 && dz != 0 { 0.55 } else { 0.95 };
                self.leaf(x + dx, y, z + dz, corner);
                self.leaf(x + dx, y + 1, z + dz, corner * 0.8);
            }
        }
        self.leaf(x, y + 2, z, 0.7);
    }

    fn leaf(&mut self, x: i32, y: i32, z: i32, chance: f64) {
        let u = self.random.next_double();
        if u >= chance || y < 0 || x.abs() > 63 || z.abs() > 63 {
            return;
        }
        let g = self.r.ground.free(x, z);
        if g == UNKNOWN || y < g {
            return;
        }
        let p = tv::pack(x, y, z);
        if self.wood_at.contains_key(&p) || !self.leaf_set.insert(p) {
            return;
        }
        self.leaves.push(p);
        self.top = self.top.max(y + 1);
    }

    fn add(&mut self, x: i32, y: i32, z: i32, rad: i32, dir: i32, from: i32) -> i32 {
        let p = tv::pack(x, y, z);
        if self.wood_at.contains_key(&p) {
            return -1;
        }
        if self.leaf_set.remove(&p)
            && let Some(k) = self.leaves.iter().position(|&l| l == p)
        {
            self.leaves.remove(k);
        }
        let i = self.wood.len() as i32;
        self.wood.push(p);
        self.radius.push(rad);
        self.parent.push(dir);
        self.parent_index.push(from);
        self.wood_at.insert(p, i);
        self.top = self.top.max(y + 1);
        i
    }

    fn voxels(self) -> TreeVoxels {
        let r = self.r;
        let n = self.wood.len();
        let rad: Vec<i8> = self.radius.iter().map(|&v| v as i8).collect();
        let par: Vec<i8> = self.parent.iter().map(|&v| v as i8).collect();
        let bark = vec![0i8; n];
        let height = self.top as f32;
        let l = self.leaves;
        let raw = TreeVoxels::new(
            r.x,
            r.y,
            r.z,
            self.wood.clone(),
            rad.clone(),
            par.clone(),
            self.parent_index.clone(),
            bark.clone(),
            l.clone(),
            vec![0; l.len()],
            height,
        );
        let all = vec![true; n];
        let d = raw.leaf_distances(&all, None);
        let mut kept_leaves = Vec::new();
        let mut kept_distance = Vec::new();
        for i in 0..l.len() {
            if d[i] > 0 {
                kept_leaves.push(l[i]);
                kept_distance.push(d[i]);
            }
        }
        TreeVoxels::new(r.x, r.y, r.z, self.wood, rad, par, self.parent_index, bark, kept_leaves, kept_distance, height)
    }
}
