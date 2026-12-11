//! The random sources of the fauna (Java `RandomSource`): the draws of every decision go through [`FaunaRandom`], so
//! the game side passes the entity's own random or the level's, and the tests a seeded one.
//!
//! Two sources are given, written from the published algorithm definitions (as `super::super::random`):
//! - [`JavaRandom`]: `java.util.Random`'s 48-bit linear congruential generator, which is also the game's
//!   `LegacyRandomSource` (the random of an entity and of a level, `RandomSource.create()`), and the
//!   `new java.util.Random(seed)` of the spawner's shuffle;
//! - [`XoroshiroSource`]: the game's `XoroshiroRandomSource` (xoroshiro128++), the random of the spawn at generation
//!   ([`super::spawn::generation_random`]); its bounded draw is Lemire's multiply-shift with rejection.
//!
//! Both draw their Gaussians with the Marsaglia polar method (Java `Random.nextGaussian`, the game's
//! `MarsagliaPolarGaussian`); Rust's `ln`/`sqrt` may differ from `StrictMath` in the last bit.

use super::super::random::Xoroshiro128PlusPlus;

/// The draws the fauna makes (Java `RandomSource`).
pub trait FaunaRandom {
    /// `nextInt(bound)`: uniform in `0..bound` (`bound > 0`).
    fn next_int(&mut self, bound: i32) -> i32;
    fn next_long(&mut self) -> i64;
    fn next_float(&mut self) -> f32;
    fn next_double(&mut self) -> f64;
    fn next_boolean(&mut self) -> bool;
    fn next_gaussian(&mut self) -> f64;
}

/// `Mth.nextInt(random, min, max)`: `min` when `min >= max` (no draw), else uniform in `min..=max`.
pub fn next_int_between(r: &mut dyn FaunaRandom, min: i32, max: i32) -> i32 {
    if min >= max { min } else { r.next_int(max - min + 1) + min }
}

/// `Collections.shuffle(list, rnd)`: from the last index down, each swapped with a drawn one at or below it.
pub fn shuffle<T>(list: &mut [T], rnd: &mut dyn FaunaRandom) {
    for i in (2..=list.len()).rev() {
        let j = rnd.next_int(i as i32) as usize;
        list.swap(i - 1, j);
    }
}

const MULTIPLIER: i64 = 0x5_DEEC_E66D;
const MASK: i64 = (1 << 48) - 1;

/// `java.util.Random` / the game's `LegacyRandomSource`.
#[derive(Clone, Debug, PartialEq)]
pub struct JavaRandom {
    seed: i64,
    next_gaussian: Option<f64>,
}

impl JavaRandom {
    /// `new Random(seed)`.
    pub fn new(seed: i64) -> JavaRandom {
        JavaRandom { seed: (seed ^ MULTIPLIER) & MASK, next_gaussian: None }
    }

    /// `next(bits)`.
    pub fn next_bits(&mut self, bits: u32) -> i32 {
        self.seed = self.seed.wrapping_mul(MULTIPLIER).wrapping_add(0xB) & MASK;
        (self.seed >> (48 - bits)) as i32
    }
}

impl FaunaRandom for JavaRandom {
    fn next_int(&mut self, bound: i32) -> i32 {
        assert!(bound > 0, "bound must be positive");
        if bound & (bound - 1) == 0 {
            return ((bound as i64 * self.next_bits(31) as i64) >> 31) as i32;
        }
        loop {
            let bits = self.next_bits(31);
            let val = bits % bound;
            if bits.wrapping_sub(val).wrapping_add(bound - 1) >= 0 {
                return val;
            }
        }
    }

    fn next_long(&mut self) -> i64 {
        ((self.next_bits(32) as i64) << 32).wrapping_add(self.next_bits(32) as i64)
    }

    fn next_float(&mut self) -> f32 {
        self.next_bits(24) as f32 * 5.960_464_5e-8_f32
    }

    fn next_double(&mut self) -> f64 {
        let hi = (self.next_bits(26) as i64) << 27;
        (hi + self.next_bits(27) as i64) as f64 * 1.110_223_024_625_156_5e-16
    }

    fn next_boolean(&mut self) -> bool {
        self.next_bits(1) != 0
    }

    fn next_gaussian(&mut self) -> f64 {
        if let Some(g) = self.next_gaussian.take() {
            return g;
        }
        let (g, next) = polar(self);
        self.next_gaussian = Some(next);
        g
    }
}

/// The game's `XoroshiroRandomSource`.
#[derive(Clone, Debug, PartialEq)]
pub struct XoroshiroSource {
    rng: Xoroshiro128PlusPlus,
    next_gaussian: Option<f64>,
}

impl XoroshiroSource {
    /// `new XoroshiroRandomSource(lo, hi)`.
    pub fn new(lo: i64, hi: i64) -> XoroshiroSource {
        XoroshiroSource { rng: Xoroshiro128PlusPlus::new(lo, hi), next_gaussian: None }
    }

    fn next_int_raw(&mut self) -> i32 {
        self.rng.next_long() as i32
    }

    fn next_bits(&mut self, bits: u32) -> i64 {
        ((self.rng.next_long() as u64) >> (64 - bits)) as i64
    }
}

impl FaunaRandom for XoroshiroSource {
    fn next_int(&mut self, bound: i32) -> i32 {
        assert!(bound > 0, "bound must be positive");
        let bound64 = bound as u64;
        let mut m = (self.next_int_raw() as u32 as u64).wrapping_mul(bound64);
        let mut n = m & 0xFFFF_FFFF;
        if n < bound64 {
            let i = ((!bound).wrapping_add(1) as u32 % bound as u32) as u64;
            while n < i {
                m = (self.next_int_raw() as u32 as u64).wrapping_mul(bound64);
                n = m & 0xFFFF_FFFF;
            }
        }
        (m >> 32) as i32
    }

    fn next_long(&mut self) -> i64 {
        self.rng.next_long()
    }

    fn next_float(&mut self) -> f32 {
        self.next_bits(24) as f32 * 5.960_464_5e-8_f32
    }

    fn next_double(&mut self) -> f64 {
        self.next_bits(53) as f64 * 1.110_223_024_625_156_5e-16
    }

    fn next_boolean(&mut self) -> bool {
        self.rng.next_long() & 1 != 0
    }

    fn next_gaussian(&mut self) -> f64 {
        if let Some(g) = self.next_gaussian.take() {
            return g;
        }
        let (g, next) = polar(self);
        self.next_gaussian = Some(next);
        g
    }
}

/// The Marsaglia polar method: the Gaussian and the next one.
fn polar(r: &mut dyn FaunaRandom) -> (f64, f64) {
    loop {
        let a = 2.0 * r.next_double() - 1.0;
        let b = 2.0 * r.next_double() - 1.0;
        let s = a * a + b * b;
        if s < 1.0 && s != 0.0 {
            let m = (-2.0 * s.ln() / s).sqrt();
            return (a * m, b * m);
        }
    }
}
