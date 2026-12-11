//! The random draws of the season and ambience rules (the methods of the game's `RandomSource` they call) and a source
//! over xoroshiro128++ for the per-player schedules of the forest ambience (Java `ForestAmbience.Listener`:
//! `new XoroshiroRandomSource(lo, hi)`).
//!
//! The rules take any [`GameRandom`], so the game side can pass the level's own random source (the random tick of a
//! block) or the player's [`XoroshiroSource`]. The source is written from the published definitions, not from game
//! sources: xoroshiro128++ ([`super::super::random::Xoroshiro128PlusPlus`]), `nextInt(bound)` by Lemire's multiply-shift
//! with rejection over the low 32 bits of a draw, `nextFloat` from the top 24 bits, `nextDouble` from the top 53 bits. A
//! check against the game's own bits needs a game jar (open check, as `random.rs`).

use super::super::random::Xoroshiro128PlusPlus;

/// The draws of a `RandomSource` the rules make.
pub trait GameRandom {
    /// `nextInt(bound)`, 0 … bound − 1 (bound > 0).
    fn next_int(&mut self, bound: i32) -> i32;
    /// `nextFloat()`, [0, 1).
    fn next_float(&mut self) -> f32;
    /// `nextDouble()`, [0, 1).
    fn next_double(&mut self) -> f64;
    /// `nextLong()`.
    fn next_long(&mut self) -> i64;
}

/// `XoroshiroRandomSource` over a 128-bit state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XoroshiroSource {
    source: Xoroshiro128PlusPlus,
}

impl XoroshiroSource {
    /// `new XoroshiroRandomSource(lo, hi)` (an all-zero state takes the generator's two constants).
    pub fn new(lo: i64, hi: i64) -> XoroshiroSource {
        XoroshiroSource { source: Xoroshiro128PlusPlus::new(lo, hi) }
    }

    fn bits(&mut self, n: u32) -> i64 {
        ((self.source.next_long() as u64) >> (64 - n)) as i64
    }
}

impl GameRandom for XoroshiroSource {
    fn next_int(&mut self, bound: i32) -> i32 {
        assert!(bound > 0, "bound must be positive");
        let bound64 = bound as u64;
        let mut l = self.source.next_long() as u32 as u64;
        let mut m = l * bound64;
        let mut n = m & 0xFFFF_FFFF;
        if n < bound64 {
            let i = (bound as u32).wrapping_neg() % bound as u32;
            while n < i as u64 {
                l = self.source.next_long() as u32 as u64;
                m = l * bound64;
                n = m & 0xFFFF_FFFF;
            }
        }
        (m >> 32) as i32
    }

    fn next_float(&mut self) -> f32 {
        self.bits(24) as i32 as f32 * 5.960_464_5e-8
    }

    fn next_double(&mut self) -> f64 {
        self.bits(53) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    fn next_long(&mut self) -> i64 {
        self.source.next_long()
    }
}
