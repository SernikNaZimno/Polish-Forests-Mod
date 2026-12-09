//! The part of `pl.polishforests.worldgen.norms` the planners use: the logistic fit of `ForestCensus` (the width of a
//! transition along a transect, `TransectPalettes`). The rest of the package (the norms card, the census of block
//! snapshots for the game tests) is a test tool of the Java mod and is not ported.

use std::sync::OnceLock;

/// Scales of the logistic curve tried by [`fit_logistic`], steps: 0.25 to 2 by 0.25, to 10 by 0.5, to 60 by 1.
pub fn scales() -> &'static [f64] {
    static SCALES: OnceLock<Vec<f64>> = OnceLock::new();
    SCALES.get_or_init(|| {
        let mut s = Vec::new();
        let mut w = 0.25;
        while w <= 2.0 {
            s.push(w);
            w += 0.25;
        }
        let mut w = 2.5;
        while w <= 10.0 {
            s.push(w);
            w += 0.5;
        }
        let mut w = 11.0;
        while w <= 60.0 {
            s.push(w);
            w += 1.0;
        }
        s
    })
}

/// `ForestCensus.fitLogistic`: the scale w and center c (steps) of the logistic curve from `a` to `b` that fits
/// `score[from..=to]` best in the least squares (NaN entries skipped), c on a grid of half steps; `[NaN, NaN]` when no
/// fit improves on +∞.
///
/// Java's `Math.exp` is a HotSpot intrinsic; `f64::exp` may differ in the last bit, which can only change the choice
/// between two grid points whose sums of squares tie within an ulp.
pub fn fit_logistic(score: &[f64], from: usize, to: usize, a: f64, b: f64) -> [f64; 2] {
    let mut best = f64::MAX;
    let mut out = [f64::NAN, f64::NAN];
    let mut c = from as f64;
    while c <= to as f64 {
        for &w in scales() {
            let mut sse = 0.0;
            for (i, &s) in score.iter().enumerate().take(to + 1).skip(from) {
                if s.is_nan() {
                    continue;
                }
                let g = 1.0 / (1.0 + (-(i as f64 - c) / w).exp());
                let e = s - (a + (b - a) * g);
                sse += e * e;
            }
            if sse < best - 1e-9 {
                best = sse;
                out = [w, c];
            }
        }
        c += 0.5;
    }
    out
}
