//! Deterministic 2D gradient noise and hashes: port of `pl.polishforests.worldgen.landscape.Noise`.

use crate::jmath;

/// Java's `GRAD_X`/`GRAD_Z` (cos/sin of (i + 0.5)·2π/16) as computed by `java.lang.Math`, bit for bit: the platform
/// libm differs from Java in the last bit for some entries, so the table is copied from the Java dump (golden test
/// `gradient_table_is_bit_exact`).
fn grads() -> &'static ([f64; 16], [f64; 16]) {
    static G: ([f64; 16], [f64; 16]) = (GRAD_X, GRAD_Z);
    &G
}

const GRAD_X: [f64; 16] = [
        f64::from_bits(0x3FEF6297CFF75CB0), // 0.9807852804032304
        f64::from_bits(0x3FEA9B66290EA1A3), // 0.8314696123025452
        f64::from_bits(0x3FE1C73B39AE68C9), // 0.5555702330196023
        f64::from_bits(0x3FC8F8B83C69A60D), // 0.19509032201612833
        f64::from_bits(0xBFC8F8B83C69A608), // -0.1950903220161282
        f64::from_bits(0xBFE1C73B39AE68C6), // -0.555570233019602
        f64::from_bits(0xBFEA9B66290EA1A4), // -0.8314696123025453
        f64::from_bits(0xBFEF6297CFF75CB0), // -0.9807852804032304
        f64::from_bits(0xBFEF6297CFF75CB0), // -0.9807852804032304
        f64::from_bits(0xBFEA9B66290EA1A5), // -0.8314696123025455
        f64::from_bits(0xBFE1C73B39AE68C8), // -0.5555702330196022
        f64::from_bits(0xBFC8F8B83C69A619), // -0.19509032201612866
        f64::from_bits(0x3FC8F8B83C69A60C), // 0.1950903220161283
        f64::from_bits(0x3FE1C73B39AE68C5), // 0.5555702330196018
        f64::from_bits(0x3FEA9B66290EA1A3), // 0.8314696123025452
        f64::from_bits(0x3FEF6297CFF75CAF), // 0.9807852804032303
    ];

const GRAD_Z: [f64; 16] = [
        f64::from_bits(0x3FC8F8B83C69A60A), // 0.19509032201612825
        f64::from_bits(0x3FE1C73B39AE68C8), // 0.5555702330196022
        f64::from_bits(0x3FEA9B66290EA1A3), // 0.8314696123025452
        f64::from_bits(0x3FEF6297CFF75CB0), // 0.9807852804032304
        f64::from_bits(0x3FEF6297CFF75CB0), // 0.9807852804032304
        f64::from_bits(0x3FEA9B66290EA1A5), // 0.8314696123025455
        f64::from_bits(0x3FE1C73B39AE68C8), // 0.5555702330196022
        f64::from_bits(0x3FC8F8B83C69A617), // 0.1950903220161286
        f64::from_bits(0xBFC8F8B83C69A60E), // -0.19509032201612836
        f64::from_bits(0xBFE1C73B39AE68C6), // -0.555570233019602
        f64::from_bits(0xBFEA9B66290EA1A3), // -0.8314696123025452
        f64::from_bits(0xBFEF6297CFF75CAF), // -0.9807852804032303
        f64::from_bits(0xBFEF6297CFF75CB0), // -0.9807852804032304
        f64::from_bits(0xBFEA9B66290EA1A5), // -0.8314696123025455
        f64::from_bits(0xBFE1C73B39AE68C8), // -0.5555702330196022
        f64::from_bits(0xBFC8F8B83C69A61B), // -0.19509032201612872
    ];

/// Gradient table, for the golden test.
pub fn gradient_table() -> ([f64; 16], [f64; 16]) {
    *grads()
}

const SQRT2: f64 = std::f64::consts::SQRT_2;

/// Deterministic noise field. Immutable and cheap to copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noise {
    seed: i64,
}

impl Noise {
    pub fn new(seed: i64) -> Self {
        Noise { seed: mix(seed) }
    }

    /// Derived instance with an independent seed (`Noise.derive(String)`): the salt is hashed with Java's
    /// `String.hashCode()`, so salts are frozen.
    pub fn derive(&self, salt: &str) -> Self {
        let h = jmath::string_hash(salt) as i64;
        Noise::new(self.seed ^ mix(h.wrapping_mul(0x9E3779B97F4A7C15u64 as i64)))
    }

    pub fn seed(&self) -> i64 {
        self.seed
    }

    pub fn hash(&self, x: i64, z: i64) -> i64 {
        mix(self.seed ^ mix(x.wrapping_mul(0x632BE59BD9B4E019u64 as i64).wrapping_add(z.wrapping_mul(0x85157AF5))))
    }

    pub fn hash_salt(&self, x: i64, z: i64, salt: i64) -> i64 {
        mix(self.hash(x, z) ^ mix(salt))
    }

    /// Number in [0, 1) determined by the cell hash.
    pub fn unit(&self, x: i64, z: i64, salt: i64) -> f64 {
        ((self.hash_salt(x, z, salt) as u64) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }

    /// Noise roughly in [−1, 1]; the period is 1 input unit.
    pub fn sample(&self, x: f64, z: f64) -> f64 {
        let x0 = jmath::floor_long(x);
        let z0 = jmath::floor_long(z);
        let fx = x - x0 as f64;
        let fz = z - z0 as f64;
        let n00 = self.grad(x0, z0, fx, fz);
        let n10 = self.grad(x0.wrapping_add(1), z0, fx - 1.0, fz);
        let n01 = self.grad(x0, z0.wrapping_add(1), fx, fz - 1.0);
        let n11 = self.grad(x0.wrapping_add(1), z0.wrapping_add(1), fx - 1.0, fz - 1.0);
        let u = fade(fx);
        let v = fade(fz);
        let nx0 = n00 + u * (n10 - n00);
        let nx1 = n01 + u * (n11 - n01);
        (nx0 + v * (nx1 - nx0)) * SQRT2
    }

    /// Noise with analytic derivatives: returns the value and the partial derivatives along x and z.
    pub fn sample_d(&self, x: f64, z: f64) -> (f64, [f64; 2]) {
        let (gx, gz) = grads();
        let x0 = jmath::floor_long(x);
        let z0 = jmath::floor_long(z);
        let fx = x - x0 as f64;
        let fz = z - z0 as f64;
        let h00 = ((self.hash(x0, z0) as u64) >> 60) as usize;
        let h10 = ((self.hash(x0.wrapping_add(1), z0) as u64) >> 60) as usize;
        let h01 = ((self.hash(x0, z0.wrapping_add(1)) as u64) >> 60) as usize;
        let h11 = ((self.hash(x0.wrapping_add(1), z0.wrapping_add(1)) as u64) >> 60) as usize;
        let a = gx[h00] * fx + gz[h00] * fz;
        let b = gx[h10] * (fx - 1.0) + gz[h10] * fz;
        let c = gx[h01] * fx + gz[h01] * (fz - 1.0);
        let e = gx[h11] * (fx - 1.0) + gz[h11] * (fz - 1.0);
        let u = fade(fx);
        let v = fade(fz);
        let du = 30.0 * fx * fx * (fx - 1.0) * (fx - 1.0);
        let dv = 30.0 * fz * fz * (fz - 1.0) * (fz - 1.0);
        let k1 = b - a;
        let k2 = c - a;
        let k3 = a - b - c + e;
        let k1x = gx[h10] - gx[h00];
        let k2x = gx[h01] - gx[h00];
        let k3x = gx[h00] - gx[h10] - gx[h01] + gx[h11];
        let k1z = gz[h10] - gz[h00];
        let k2z = gz[h01] - gz[h00];
        let k3z = gz[h00] - gz[h10] - gz[h01] + gz[h11];
        let s = SQRT2;
        let d0 = s * (gx[h00] + du * k1 + u * k1x + v * k2x + du * v * k3 + u * v * k3x);
        let d1 = s * (gz[h00] + u * k1z + dv * k2 + v * k2z + u * dv * k3 + u * v * k3z);
        (s * (a + u * k1 + v * k2 + u * v * k3), [d0, d1])
    }

    /// fBm damped by slope ("erosion noise"), result roughly in [−1, 1].
    pub fn eroded(&self, x: f64, z: f64, wavelength: f64, octaves: i32, persistence: f64) -> f64 {
        self.eroded_sharp(x, z, wavelength, octaves, persistence, 1.0)
    }

    /// [`Noise::eroded`] with a `sharpness` that strengthens the slope damping.
    pub fn eroded_sharp(&self, x: f64, z: f64, wavelength: f64, octaves: i32, persistence: f64, sharpness: f64) -> f64 {
        let mut sum = 0.0;
        let mut amp = 1.0;
        let mut norm = 0.0;
        let mut sx = 0.0;
        let mut sz = 0.0;
        let mut px = x / wavelength;
        let mut pz = z / wavelength;
        for _ in 0..octaves {
            let (n, d) = self.sample_d(px, pz);
            sx += d[0];
            sz += d[1];
            sum += amp * n / (1.0 + sharpness * (sx * sx + sz * sz));
            norm += amp;
            amp *= persistence;
            let nx = 1.6 * px - 1.2 * pz + 13.1;
            let nz = 1.2 * px + 1.6 * pz - 7.7;
            px = nx;
            pz = nz;
        }
        sum / norm
    }

    /// Noise with the given wavelength in meters.
    #[inline]
    pub fn at(&self, x: f64, z: f64, wavelength: f64) -> f64 {
        self.sample(x / wavelength, z / wavelength)
    }

    /// Sum of octaves (fBm), roughly in [−1, 1].
    pub fn fbm(&self, x: f64, z: f64, wavelength: f64, octaves: i32, persistence: f64) -> f64 {
        let mut sum = 0.0;
        let mut amp = 1.0;
        let mut norm = 0.0;
        let mut f = 1.0 / wavelength;
        for i in 0..octaves {
            let i = i as f64;
            sum += amp * self.sample(x * f + i * 17.31, z * f - i * 9.73);
            norm += amp;
            amp *= persistence;
            f *= 2.03;
        }
        sum / norm
    }

    /// Ridged noise in [0, 1]: 1 on ridges, 0 in valleys.
    pub fn ridged(&self, x: f64, z: f64, wavelength: f64, octaves: i32, persistence: f64) -> f64 {
        let mut sum = 0.0;
        let mut amp = 1.0;
        let mut norm = 0.0;
        let mut f = 1.0 / wavelength;
        let mut weight = 1.0;
        for i in 0..octaves {
            let i = i as f64;
            let mut n = 1.0 - self.sample(x * f + i * 31.7, z * f + i * 11.3).abs();
            n *= n;
            n *= weight;
            weight = jmath::clamp(n * 1.6, 0.0, 1.0);
            sum += amp * n;
            norm += amp;
            amp *= persistence;
            f *= 2.07;
        }
        sum / norm
    }

    #[inline]
    fn grad(&self, ix: i64, iz: i64, dx: f64, dz: f64) -> f64 {
        let (gx, gz) = grads();
        let h = ((self.hash(ix, iz) as u64) >> 60) as usize;
        gx[h] * dx + gz[h] * dz
    }
}

/// SplitMix64 finaliser.
#[inline]
pub fn mix(z: i64) -> i64 {
    let mut z = z as u64;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    (z ^ (z >> 31)) as i64
}

/// Cache key for a pair of integers (`Noise.key`).
#[inline]
pub fn key(a: i64, b: i64, salt: i64) -> i64 {
    mix(mix(a.wrapping_mul(0x9E3779B97F4A7C15u64 as i64).wrapping_add(b)).wrapping_add(salt))
}

#[inline]
fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// `Noise.smoothstep`.
pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = jmath::clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `Noise.lerp`.
#[inline]
pub fn lerp(t: f64, a: f64, b: f64) -> f64 {
    a + t * (b - a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analytic_derivatives_match_finite_differences() {
        let n = Noise::new(42);
        let h = 1e-6;
        for i in 0..2000 {
            let x = i as f64 * 0.7317 - 300.0;
            let z = i as f64 * -0.4131 + 125.0;
            let (v, d) = n.sample_d(x, z);
            assert!((n.sample(x, z) - v).abs() < 1e-12);
            let fx = (n.sample(x + h, z) - n.sample(x - h, z)) / (2.0 * h);
            let fz = (n.sample(x, z + h) - n.sample(x, z - h)) / (2.0 * h);
            assert!((fx - d[0]).abs() < 1e-5);
            assert!((fz - d[1]).abs() < 1e-5);
        }
    }

    #[test]
    fn key_does_not_collide_for_mirrored_cells() {
        assert_ne!(key(1, -21, 1), key(-1, 21, 1));
        assert_ne!(key(0, 1, 1), key(1, 0, 1));
    }
}
