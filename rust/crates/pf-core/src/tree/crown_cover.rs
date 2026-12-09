//! `CrownCover`: the bare wood of a planned tree's crown, from its voxels alone (review of V9, round 2), and the open
//! stem of review V10.

use super::tree_voxels::{DOWN, TreeVoxels};
use std::collections::HashSet;

/// Length of the side rays (blocks).
pub const REACH: i32 = 6;
/// Reach of the side check of an open stem.
pub const STEM_REACH: i32 = 3;
pub const SPARSE_MIN_WOOD: i32 = 8;
pub const SPARSE_SHARE: f64 = 0.3;
const SIDES: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// Counts of the crown wood of a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrownCover {
    pub crown_wood: i32,
    pub bare: i32,
    pub exposed: i32,
    pub sparse: i32,
}

/// Leaves of the other trees of a stand, by world position.
pub trait Leaves {
    fn leaf(&self, x: i32, y: i32, z: i32) -> bool;
}

fn leaf_at(leaf: &[bool], sx: i32, sy: i32, sz: i32, x: i32, y: i32, z: i32) -> bool {
    x >= 0 && y >= 0 && z >= 0 && x < sx && y < sy && z < sz && leaf[((y * sx + x) * sz + z) as usize]
}

fn key(x: i32, y: i32, z: i32) -> i64 {
    ((x as i64 + 512) << 40) | ((y as i64 + 512) << 20) | (z as i64 + 512)
}

impl CrownCover {
    pub fn of(v: &TreeVoxels) -> CrownCover {
        let leaves = v.leaf_count();
        if leaves == 0 {
            return CrownCover { crown_wood: 0, bare: 0, exposed: 0, sparse: 0 };
        }
        let (mut min_x, mut min_y, mut min_z) = (i32::MAX, i32::MAX, i32::MAX);
        let (mut max_x, mut max_y, mut max_z) = (i32::MIN, i32::MIN, i32::MIN);
        for i in 0..leaves {
            min_x = min_x.min(v.leaf_x(i));
            min_y = min_y.min(v.leaf_y(i));
            min_z = min_z.min(v.leaf_z(i));
            max_x = max_x.max(v.leaf_x(i));
            max_y = max_y.max(v.leaf_y(i));
            max_z = max_z.max(v.leaf_z(i));
        }
        for i in 0..v.wood_count() {
            min_x = min_x.min(v.wood_x(i));
            min_z = min_z.min(v.wood_z(i));
            max_x = max_x.max(v.wood_x(i));
            max_y = max_y.max(v.wood_y(i));
            max_z = max_z.max(v.wood_z(i));
        }
        let crown_base = min_y;
        let x0 = min_x - 1;
        let z0 = min_z - 1;
        let y0 = crown_base - 1;
        let sx = max_x - min_x + 3;
        let sz = max_z - min_z + 3;
        let sy = max_y + 2 - y0;
        let mut leaf = vec![false; (sx * sy * sz) as usize];
        for i in 0..leaves {
            leaf[(((v.leaf_y(i) - y0) * sx + v.leaf_x(i) - x0) * sz + v.leaf_z(i) - z0) as usize] = true;
        }
        let (mut crown, mut bare, mut exposed, mut sparse) = (0, 0, 0, 0);
        for i in 0..v.wood_count() {
            let x = v.wood_x(i) - x0;
            let y = v.wood_y(i) - y0;
            let z = v.wood_z(i) - z0;
            if v.wood_y(i) < crown_base {
                continue;
            }
            crown += 1;
            let mut around = 0;
            let mut dy = -1;
            while dy <= 1 && around < 3 {
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        if leaf_at(&leaf, sx, sy, sz, x + dx, y + dy, z + dz) {
                            around += 1;
                        }
                    }
                }
                dy += 1;
            }
            if around <= 2 {
                sparse += 1;
            }
            if around > 1 {
                continue;
            }
            bare += 1;
            for d in SIDES {
                let mut open = true;
                let mut s = 1;
                while s <= REACH && open {
                    open = !leaf_at(&leaf, sx, sy, sz, x + d[0] * s, y, z + d[1] * s)
                        && !leaf_at(&leaf, sx, sy, sz, x + d[0] * s, y + 1, z + d[1] * s);
                    s += 1;
                }
                if open {
                    exposed += 1;
                    break;
                }
            }
        }
        CrownCover { crown_wood: crown, bare, exposed, sparse }
    }

    /// A bare pole: a tree of at least 12 blocks with fewer than 12 leaves or fewer than one per two blocks of height.
    pub fn pole(v: &TreeVoxels) -> bool {
        let mut top = 0;
        for i in 0..v.wood_count() {
            top = top.max(v.wood_y(i));
        }
        let height = top + 1;
        v.wood_count() > 0 && height >= 12 && (v.leaf_count() as i32) < 12.max(height / 2)
    }

    /// A sparse crown of a tall broad-leaved canopy tree (step V10).
    pub fn sparse_crown(&self) -> bool {
        self.crown_wood >= SPARSE_MIN_WOOD && self.sparse as f64 >= SPARSE_SHARE * self.crown_wood as f64
    }

    /// The longest run of stem blocks open to one side within the crown; `others` closes a side by the leaves of the
    /// other trees of a stand too.
    pub fn open_stem(v: &TreeVoxels, others: Option<&dyn Leaves>) -> i32 {
        let woods = v.wood_count();
        if woods == 0 || v.leaf_count() == 0 {
            return 0;
        }
        let mut lowest = i32::MAX;
        let mut own = HashSet::new();
        for i in 0..v.leaf_count() {
            lowest = lowest.min(v.leaf_y(i));
            own.insert(key(v.leaf_x(i), v.leaf_y(i), v.leaf_z(i)));
        }
        let mut root: i32 = -1;
        let mut above = vec![-1i32; woods];
        for i in 0..woods {
            own.insert(key(v.wood_x(i), v.wood_y(i), v.wood_z(i)));
            let p = v.parent_index(i);
            if p < 0 {
                root = if root < 0 { i as i32 } else { root };
            } else if v.parent(i) == DOWN {
                above[p as usize] = i as i32;
            }
        }
        let mut run = 0;
        let mut best = 0;
        let mut i = root;
        while i >= 0 {
            let iu = i as usize;
            let x = v.wood_x(iu);
            let y = v.wood_y(iu);
            let z = v.wood_z(iu);
            if y >= lowest {
                let mut open = false;
                for d in SIDES {
                    let mut side = true;
                    let mut s = 1;
                    while s <= STEM_REACH && side {
                        let mut up = 0;
                        while up <= 1 && side {
                            let ax = x + d[0] * s;
                            let az = z + d[1] * s;
                            side = !own.contains(&key(ax, y + up, az))
                                && others.is_none_or(|o| !o.leaf(v.x() + ax, v.y() + y + up, v.z() + az));
                            up += 1;
                        }
                        s += 1;
                    }
                    open |= side;
                }
                run = if open { run + 1 } else { 0 };
                best = best.max(run);
            }
            i = above[iu];
        }
        best
    }
}
