//! `TreeVoxels`: the output of the tree planner, the wood and leaf blocks of one tree relative to the trunk base, with
//! the packed positions of the Java class (`pack`: dx and dz in -64..63, dy in the low 16 bits).

/// Directions to the parent, as `Direction.get3DDataValue()`.
pub const DOWN: i32 = 0;
pub const UP: i32 = 1;
pub const NORTH: i32 = 2;
pub const SOUTH: i32 = 3;
pub const WEST: i32 = 4;
pub const EAST: i32 = 5;
/// Offsets of the six directions: x, y, z.
pub const STEP: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
/// Radius of a full log.
pub const FULL: i32 = 8;
/// Barks.
pub const LOWER: i32 = 0;
pub const TRANSITION: i32 = 1;
pub const TRANSITION_UPPER: i32 = 2;
pub const UPPER: i32 = 3;
/// Step I1: the root block (used by the root plate of a windthrow; the tree planner never sets it).
pub const ROOT: i32 = 4;
/// Largest leaf distance that does not decay.
pub const MAX_DISTANCE: i32 = 6;

/// Packs a relative position: dx and dz in -64..63, dy in 0..1023 (Java int arithmetic).
#[inline]
pub fn pack(dx: i32, dy: i32, dz: i32) -> i32 {
    (dx + 64) << 24 | (dz + 64) << 16 | dy
}

#[inline]
pub fn unpack_x(p: i32) -> i32 {
    ((p as u32) >> 24) as i32 - 64
}

#[inline]
pub fn unpack_y(p: i32) -> i32 {
    p & 0xFFFF
}

#[inline]
pub fn unpack_z(p: i32) -> i32 {
    (((p as u32) >> 16) & 0xFF) as i32 - 64
}

/// The wood and leaves of one tree. Immutable.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeVoxels {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) z: i32,
    pub(crate) wood: Vec<i32>,
    pub(crate) radius: Vec<i8>,
    pub(crate) parent: Vec<i8>,
    pub(crate) parent_index: Vec<i32>,
    pub(crate) bark: Vec<i8>,
    pub(crate) leaves: Vec<i32>,
    pub(crate) distance: Vec<i8>,
    pub(crate) height: f32,
    pub(crate) suppressed: bool,
}

impl TreeVoxels {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        x: i32,
        y: i32,
        z: i32,
        wood: Vec<i32>,
        radius: Vec<i8>,
        parent: Vec<i8>,
        parent_index: Vec<i32>,
        bark: Vec<i8>,
        leaves: Vec<i32>,
        distance: Vec<i8>,
        height: f32,
    ) -> Self {
        TreeVoxels { x, y, z, wood, radius, parent, parent_index, bark, leaves, distance, height, suppressed: false }
    }

    /// Step DR0: the empty plan of a canopy tree the planner leaves out as suppressed or sparse.
    pub(crate) fn suppressed_plan(x: i32, y: i32, z: i32, height: f32) -> Self {
        TreeVoxels { suppressed: true, ..TreeVoxels::new(x, y, z, vec![], vec![], vec![], vec![], vec![], vec![], vec![], height) }
    }

    /// Whether this is the empty plan of a suppressed tree.
    pub fn suppressed(&self) -> bool {
        self.suppressed
    }

    /// World position of the trunk base.
    pub fn x(&self) -> i32 {
        self.x
    }

    pub fn y(&self) -> i32 {
        self.y
    }

    pub fn z(&self) -> i32 {
        self.z
    }

    /// Planned height of the tree (blocks), before clipping.
    pub fn height(&self) -> f32 {
        self.height
    }

    pub fn wood_count(&self) -> usize {
        self.wood.len()
    }

    /// Packed offset of wood block i.
    pub fn wood_packed(&self, i: usize) -> i32 {
        self.wood[i]
    }

    pub fn wood_x(&self, i: usize) -> i32 {
        unpack_x(self.wood[i])
    }

    pub fn wood_y(&self, i: usize) -> i32 {
        unpack_y(self.wood[i])
    }

    pub fn wood_z(&self, i: usize) -> i32 {
        unpack_z(self.wood[i])
    }

    /// Radius of wood block i: 1–7 px of a thin trunk or [`FULL`].
    pub fn radius(&self, i: usize) -> i32 {
        self.radius[i] as i32
    }

    /// Direction from wood block i to its parent ([`DOWN`] … [`EAST`]).
    pub fn parent(&self, i: usize) -> i32 {
        self.parent[i] as i32
    }

    /// Index of the parent of wood block i, -1 for the root.
    pub fn parent_index(&self, i: usize) -> i32 {
        self.parent_index[i]
    }

    /// Bark of wood block i.
    pub fn bark(&self, i: usize) -> i32 {
        self.bark[i] as i32
    }

    pub fn leaf_count(&self) -> usize {
        self.leaves.len()
    }

    pub fn leaf_packed(&self, i: usize) -> i32 {
        self.leaves[i]
    }

    pub fn leaf_x(&self, i: usize) -> i32 {
        unpack_x(self.leaves[i])
    }

    pub fn leaf_y(&self, i: usize) -> i32 {
        unpack_y(self.leaves[i])
    }

    pub fn leaf_z(&self, i: usize) -> i32 {
        unpack_z(self.leaves[i])
    }

    /// Distance of leaf i to the wood, 1–6.
    pub fn leaf_distance(&self, i: usize) -> i32 {
        self.distance[i] as i32
    }

    /// Leaf distances when only some wood blocks exist and only some leaves can be placed: the search runs from the
    /// written wood through the placeable leaves only; 0 for a leaf that must not be placed.
    pub fn leaf_distances(&self, written: &[bool], placeable: Option<&[bool]>) -> Vec<i8> {
        assert_eq!(written.len(), self.wood.len(), "one flag per wood block");
        if let Some(p) = placeable {
            assert_eq!(p.len(), self.leaves.len(), "one flag per leaf");
        }
        let (mut min_x, mut max_x, mut min_y, mut max_y, mut min_z, mut max_z) = (0, 0, 0, 0, 0, 0);
        for &p in self.wood.iter().chain(self.leaves.iter()) {
            min_x = min_x.min(unpack_x(p));
            max_x = max_x.max(unpack_x(p));
            min_y = min_y.min(unpack_y(p));
            max_y = max_y.max(unpack_y(p));
            min_z = min_z.min(unpack_z(p));
            max_z = max_z.max(unpack_z(p));
        }
        let sx = max_x - min_x + 1;
        let sy = max_y - min_y + 1;
        let sz = max_z - min_z + 1;
        let n = (sx * sy * sz) as usize;
        let mut cell = vec![0i8; n];
        let mut index = vec![0usize; n];
        let at = |p: i32| (((unpack_x(p) - min_x) * sy + unpack_y(p) - min_y) * sz + unpack_z(p) - min_z) as usize;
        for (i, &p) in self.leaves.iter().enumerate() {
            if placeable.is_some_and(|f| !f[i]) {
                continue;
            }
            let c = at(p);
            cell[c] = 1;
            index[c] = i;
        }
        let mut queue = Vec::with_capacity(n);
        for (i, &p) in self.wood.iter().enumerate() {
            if written[i] {
                let c = at(p);
                cell[c] = 2;
                queue.push(c);
            }
        }
        let mut out = vec![0i8; self.leaves.len()];
        let mut head = 0;
        while head < queue.len() {
            let c = queue[head];
            head += 1;
            let d = cell[c] as i32 - 2 + 1;
            if d > MAX_DISTANCE {
                continue;
            }
            let ci = c as i32;
            let cx = ci / (sy * sz);
            let cy = ci / sz % sy;
            let cz = ci % sz;
            for s in STEP {
                let (nx, ny, nz) = (cx + s[0], cy + s[1], cz + s[2]);
                if nx < 0 || ny < 0 || nz < 0 || nx >= sx || ny >= sy || nz >= sz {
                    continue;
                }
                let nn = ((nx * sy + ny) * sz + nz) as usize;
                if cell[nn] == 1 {
                    cell[nn] = (2 + d) as i8;
                    out[index[nn]] = d as i8;
                    queue.push(nn);
                }
            }
        }
        out
    }
}
