//! `SplitMemo` (step OP1): the split surfaces of the world columns before the shift of the ground, shared by the
//! generation threads. One `u64` per slot, read and written whole; the slot is given by the low [`WINDOW_BITS`] bits of
//! x and z, the entry holds the rest of x and z, the two surfaces and a valid bit. The surfaces are a pure function of
//! the world seed, the stand map and the column, so a memoized value is the computed one.

use std::sync::atomic::{AtomicU64, Ordering};

/// Bits of x and z that pick the slot (a window of 512 × 512 columns).
pub const WINDOW_BITS: i32 = 9;
const WINDOW_MASK: i32 = (1 << WINDOW_BITS) - 1;
const TAG_BITS: i32 = 18;
const TAG_MASK: i64 = (1 << TAG_BITS) - 1;
const VALUE_BITS: i32 = 13;
const VALUE_MASK: i64 = (1 << VALUE_BITS) - 1;
const UPPER_SHIFT: i32 = 1 + VALUE_BITS;
const TAG_X_SHIFT: i32 = 1 + 2 * VALUE_BITS;
const TAG_Z_SHIFT: i32 = TAG_X_SHIFT + TAG_BITS;
const KEY_MASK: i64 = TAG_MASK << TAG_X_SHIFT | TAG_MASK << TAG_Z_SHIFT;
/// No memoized value.
pub const MISS: i64 = -1;

/// The memo of one world seed.
pub struct SplitMemo {
    world_seed: i64,
    slots: Box<[AtomicU64]>,
}

impl SplitMemo {
    pub fn new(world_seed: i64) -> Self {
        SplitMemo { world_seed, slots: (0..1usize << (2 * WINDOW_BITS)).map(|_| AtomicU64::new(0)).collect() }
    }

    /// The world seed the memoized surfaces belong to.
    pub fn world_seed(&self) -> i64 {
        self.world_seed
    }

    fn fits(c: i32) -> bool {
        c >= -(1 << (TAG_BITS + WINDOW_BITS - 1)) && c < 1 << (TAG_BITS + WINDOW_BITS - 1)
    }

    fn slot(x: i32, z: i32) -> usize {
        ((x & WINDOW_MASK) << WINDOW_BITS | z & WINDOW_MASK) as usize
    }

    fn key(x: i32, z: i32) -> i64 {
        (((x >> WINDOW_BITS) as i64) & TAG_MASK) << TAG_X_SHIFT | (((z >> WINDOW_BITS) as i64) & TAG_MASK) << TAG_Z_SHIFT
    }

    /// The memoized surfaces of column (x, z) packed as `upper << 32 | lower`, or [`MISS`].
    pub fn get(&self, x: i32, z: i32) -> i64 {
        if !Self::fits(x) || !Self::fits(z) {
            return MISS;
        }
        let e = self.slots[Self::slot(x, z)].load(Ordering::Relaxed) as i64;
        if (e & 1) == 0 || (e & KEY_MASK) != Self::key(x, z) {
            return MISS;
        }
        let lower = ((e as u64) >> 1) as i64 & VALUE_MASK;
        let upper = ((e as u64) >> UPPER_SHIFT) as i64 & VALUE_MASK;
        upper << 32 | lower
    }

    /// Memoizes the surfaces of column (x, z), unless the column or a value does not fit.
    pub fn put(&self, x: i32, z: i32, upper: i32, lower: i32) {
        if !Self::fits(x) || !Self::fits(z) || upper < 0 || upper as i64 > VALUE_MASK || lower < 0 || lower as i64 > VALUE_MASK
        {
            return;
        }
        let e = Self::key(x, z) | (upper as i64) << UPPER_SHIFT | (lower as i64) << 1 | 1;
        self.slots[Self::slot(x, z)].store(e as u64, Ordering::Relaxed);
    }
}
