//! The decoration random of pf-horizon-place (`WorldgenRandom` over Xoroshiro128++, used by the glacial erratics with
//! the vanilla decoration seed) draws exactly what Horizon's `WorldgenRandom<XoroshiroRandom>` draws.

use horizon_core::random::{RandomSource, WorldgenRandom as HorizonRandom, XoroshiroRandom};
use pf_horizon_place::random::WorldgenRandom;

#[test]
fn decoration_and_feature_seeds_match_horizon() {
    for seed in [0i64, 1, -1, 20_260_927, i64::MIN, i64::MAX, 0x0123_4567_89ab_cdef] {
        for (cx, cz) in [(0, 0), (-1, 3), (1_234, -5_678), (-200_000, 200_000)] {
            let mut ours = WorldgenRandom::new(0);
            let mut theirs = HorizonRandom::new(XoroshiroRandom::new(0));
            let a = ours.set_decoration_seed(seed, cx * 16, cz * 16);
            let b = theirs.set_decoration_seed(seed, cx * 16, cz * 16);
            assert_eq!(a, b, "decoration seed {seed} {cx} {cz}");
            for (index, step) in [(0, 2), (1, 2), (3, 6), (25, 6)] {
                ours.set_feature_seed(a, index, step);
                theirs.set_feature_seed(b, index, step);
                for _ in 0..20 {
                    assert_eq!(ours.next_float().to_bits(), theirs.next_float().to_bits());
                    assert_eq!(ours.next_int_bound(16), theirs.next_int_bound(16).unwrap());
                    assert_eq!(ours.next_int_bound(10), theirs.next_int_bound(10).unwrap());
                    assert_eq!(ours.next_int_bound(2), theirs.next_int_bound(2).unwrap());
                }
            }
        }
    }
}
