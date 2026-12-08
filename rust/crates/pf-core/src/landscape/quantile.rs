//! `LandscapeModel.noiseQuantile`: maps a noise value to its quantile with a fixed CDF table.

use crate::jmath;
use crate::noise::Noise;
use std::sync::OnceLock;

const CDF_BINS: usize = 512;

fn cdf() -> &'static [f64; CDF_BINS + 1] {
    static T: OnceLock<[f64; CDF_BINS + 1]> = OnceLock::new();
    T.get_or_init(|| {
        let n = Noise::new(0x5A4D_1E5A);
        let mut hist = [0i64; CDF_BINS];
        let mut total: i32 = 0;
        for i in 0..512 {
            for j in 0..512 {
                let v = n.sample(i as f64 * 0.1731 + 0.37, j as f64 * 0.1469 - 0.11);
                let k = jmath::clamp_long(jmath::floor_long((v + 1.0) * 0.5 * CDF_BINS as f64), 0, CDF_BINS as i32 - 1);
                hist[k as usize] += 1;
                total += 1;
            }
        }
        let mut cdf = [0.0; CDF_BINS + 1];
        let mut acc: i64 = 0;
        for k in 0..CDF_BINS {
            acc += hist[k];
            cdf[k + 1] = acc as f64 / total as f64;
        }
        cdf
    })
}

/// Quantile of a noise value in [0, 1] (uniform distribution over the noise's values).
pub fn noise_quantile(v: f64) -> f64 {
    let t = cdf();
    let f = jmath::clamp((v + 1.0) * 0.5 * CDF_BINS as f64, 0.0, CDF_BINS as f64);
    let k = (CDF_BINS - 1).min(f as i32 as usize);
    t[k] + (t[k + 1] - t[k]) * (f - k as f64)
}
