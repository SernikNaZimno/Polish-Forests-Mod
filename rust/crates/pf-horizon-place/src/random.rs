//! The random source the Java features draw placement details from: `new WorldgenRandom(new
//! XoroshiroRandomSource(seed))`, reseeded per object with `setSeed` (step L1: `DecorationRandom`).
//!
//! Written from the published algorithm definitions, not from game sources:
//! - the generator is xoroshiro128++ (Blackman and Vigna, rotations 49/21/28, output `rotl(s0 + s1, 17) + s0`), an
//!   all-zero state replaced by the two constants below;
//! - a 64-bit seed becomes the 128-bit state as the game's `RandomSupport.upgradeSeedTo128bit` does: `lo = seed ^
//!   SILVER`, `hi = lo + GOLDEN` (the 64-bit golden ratio and the fractional part of √2), each then mixed with
//!   Stafford's variant 13 of the SplitMix64 finalizer;
//! - `WorldgenRandom` is a bit source over it: `next(bits)` is the top `bits` bits of `nextLong()`, and `nextInt(bound)`
//!   is `java.util.Random`'s bounded draw over `next(31)` (power-of-two bounds by multiplication, others by rejection).
//!
//! The features of our decoration only call `nextInt(bound)` (tree heights, foliage corners, side stems, plant heights,
//! horizontal facings), so no floating-point unit constant is involved. A check against the game's own bits needs a
//! game jar, which the golden tools never use (docs/rust-horizon/02-adapter.md lists it as an open check).

/// `0x9E3779B97F4A7C15`: 2^64 / φ.
pub const GOLDEN_RATIO_64: i64 = 0x9E37_79B9_7F4A_7C15_u64 as i64;
/// `0x6A09E667F3BCC909`: the fractional part of √2 (the first SHA-2 initial value).
pub const SILVER_RATIO_64: i64 = 0x6A09_E667_F3BC_C909_u64 as i64;

/// Stafford's mix 13 (the SplitMix64 finalizer).
pub fn mix_stafford13(z: i64) -> i64 {
    let mut z = z as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) as i64
}

/// The 128-bit state of a 64-bit seed.
pub fn upgrade_seed(seed: i64) -> (i64, i64) {
    let lo = seed ^ SILVER_RATIO_64;
    let hi = lo.wrapping_add(GOLDEN_RATIO_64);
    (mix_stafford13(lo), mix_stafford13(hi))
}

/// xoroshiro128++.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Xoroshiro128PlusPlus {
    lo: i64,
    hi: i64,
}

impl Xoroshiro128PlusPlus {
    pub fn new(lo: i64, hi: i64) -> Self {
        if lo | hi == 0 {
            Xoroshiro128PlusPlus { lo: GOLDEN_RATIO_64, hi: SILVER_RATIO_64 }
        } else {
            Xoroshiro128PlusPlus { lo, hi }
        }
    }

    pub fn next_long(&mut self) -> i64 {
        let l = self.lo;
        let mut m = self.hi;
        let n = l.wrapping_add(m).rotate_left(17).wrapping_add(l);
        m ^= l;
        self.lo = l.rotate_left(49) ^ m ^ (m << 21);
        self.hi = m.rotate_left(28);
        n
    }
}

/// `new WorldgenRandom(new XoroshiroRandomSource(seed))`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldgenRandom {
    source: Xoroshiro128PlusPlus,
}

impl WorldgenRandom {
    pub fn new(seed: i64) -> Self {
        let (lo, hi) = upgrade_seed(seed);
        WorldgenRandom { source: Xoroshiro128PlusPlus::new(lo, hi) }
    }

    /// `setSeed(seed)`: the source starts again from the seed.
    pub fn set_seed(&mut self, seed: i64) {
        *self = WorldgenRandom::new(seed);
    }

    /// `next(bits)`: the top `bits` bits of the next long (1..=32).
    pub fn next(&mut self, bits: u32) -> i32 {
        ((self.source.next_long() as u64) >> (64 - bits)) as i32
    }

    pub fn next_int(&mut self) -> i32 {
        self.next(32)
    }

    /// `nextInt(bound)` (bound > 0; Java throws otherwise, this panics).
    pub fn next_int_bound(&mut self, bound: i32) -> i32 {
        assert!(bound > 0, "bound must be positive");
        if bound & (bound - 1) == 0 {
            return ((bound as i64).wrapping_mul(self.next(31) as i64) >> 31) as i32;
        }
        loop {
            let i = self.next(31);
            let j = i % bound;
            if i.wrapping_sub(j).wrapping_add(bound - 1) >= 0 {
                return j;
            }
        }
    }

    pub fn next_long(&mut self) -> i64 {
        let i = self.next(32) as i64;
        let j = self.next(32) as i64;
        (i << 32).wrapping_add(j)
    }

    pub fn next_boolean(&mut self) -> bool {
        self.next(1) != 0
    }

    /// `nextFloat()`: 24 bits.
    pub fn next_float(&mut self) -> f32 {
        self.next(24) as f32 * 5.960_464_5e-8
    }

    /// `setDecorationSeed(seed, minX, minZ)`: the chunk's decoration seed (also set as the seed).
    pub fn set_decoration_seed(&mut self, seed: i64, x: i32, z: i32) -> i64 {
        self.set_seed(seed);
        let a = self.next_long() | 1;
        let b = self.next_long() | 1;
        let mixed = (x as i64).wrapping_mul(a).wrapping_add((z as i64).wrapping_mul(b)) ^ seed;
        self.set_seed(mixed);
        mixed
    }

    /// `setFeatureSeed(decorationSeed, index, step)`.
    pub fn set_feature_seed(&mut self, decoration_seed: i64, index: i32, step: i32) {
        self.set_seed(decoration_seed.wrapping_add(index as i64).wrapping_add(10_000i64 * step as i64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xoroshiro128plusplus_reference_steps() {
        // State (1, 2): the first output is rotl(1 + 2, 17) + 1, and the state update follows the reference code.
        let mut x = Xoroshiro128PlusPlus::new(1, 2);
        assert_eq!(x.next_long(), (3i64 << 17) + 1);
        let m = 2i64 ^ 1;
        assert_eq!(x, Xoroshiro128PlusPlus { lo: 1i64.rotate_left(49) ^ m ^ (m << 21), hi: m.rotate_left(28) });
        assert_eq!(Xoroshiro128PlusPlus::new(0, 0), Xoroshiro128PlusPlus { lo: GOLDEN_RATIO_64, hi: SILVER_RATIO_64 });
    }

    #[test]
    fn stafford13_is_the_splitmix64_finalizer() {
        // SplitMix64 of state 0: the first output mixes 0 + golden gamma; the published first value of
        // splitmix64(seed 0) is 0xE220A8397B1DCDAF.
        assert_eq!(mix_stafford13(GOLDEN_RATIO_64) as u64, 0xE220_A839_7B1D_CDAF);
        assert_eq!(mix_stafford13(0), 0);
    }

    #[test]
    fn bounded_draws_stay_in_range_and_reseeding_repeats() {
        let mut r = WorldgenRandom::new(42);
        let first: Vec<i32> = (0..64).map(|_| r.next_int_bound(5)).collect();
        assert!(first.iter().all(|v| (0..5).contains(v)));
        assert!((0..5).all(|v| first.contains(&v)));
        r.set_seed(42);
        let again: Vec<i32> = (0..64).map(|_| r.next_int_bound(5)).collect();
        assert_eq!(first, again);
        let mut p = WorldgenRandom::new(7);
        let mut q = WorldgenRandom::new(7);
        for _ in 0..32 {
            let bits = q.next(31) as i64;
            assert_eq!(p.next_int_bound(4) as i64, (4 * bits) >> 31);
        }
        assert_ne!(WorldgenRandom::new(1), WorldgenRandom::new(2));
    }
}
