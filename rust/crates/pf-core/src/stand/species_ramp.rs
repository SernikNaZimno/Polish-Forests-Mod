//! `SpeciesRamp`: the range ramp of the tree stand (docs/03 §9): the weight of a species with a range flag grows from 0
//! at its threshold on O and P to the full weight over [`WIDTH`], shifted by a noise; step DR1: the range of the larch.

use super::tree_stand_plan::RangeField;
use crate::habitat::calibration as cal;
use crate::jmath;
use crate::noise::{self, Noise};

/// Width of the ramp in units of O and P.
pub const WIDTH: f64 = 0.10;
/// Amplitude of the noise shift of the ramp.
pub const JITTER: f64 = 0.05;
/// Wavelength of the shift noise in meters at the realistic scale.
pub const WAVELENGTH: f64 = 2_000.0;
/// Width of the ramp of the elevation H at a range limit (m; step DR1).
pub const H_WIDTH: f64 = 100.0;

/// Factors of the four flag bits (beech, fir, spruce, hornbeam) for a chunk of O `o` and P `p`, with the ramp noise at
/// the chunk center `shift`.
pub fn factors(o: f64, p: f64, shift: f64) -> [f32; 4] {
    let s = JITTER * shift;
    [
        ramp(jmath::max(o - cal::BEECH_O, p - cal::BEECH_P) + s),
        ramp(p - cal::FIR_P + s),
        ramp(jmath::max(cal::SPRUCE_O - o, p - cal::SPRUCE_P) + s),
        1.0,
    ]
}

/// Factors for a chunk at block (x, z) with the shift noise of the world.
pub fn factors_at(o: f64, p: f64, shift: &Noise, x: f64, z: f64, k: f64) -> [f32; 4] {
    factors(o, p, shift.at(x, z, WAVELENGTH * k))
}

/// Step DR1: the O and P part of the range of the larch (P within 0.50–0.80), both edges ramped and shifted.
pub fn larch(p: f64, shift: f64) -> f64 {
    let s = JITTER * shift;
    min_f32(ramp(p - cal::LARCH_P_FROM + s), ramp(cal::LARCH_P_TO - p + s)) as f64
}

/// Step DR1: the H part of the range of the larch per column of elevation `h` (m a.s.l.).
pub fn larch_height(h: f64) -> f64 {
    jmath::min(
        noise::smoothstep(0.0, H_WIDTH, h - cal::LARCH_H_FROM + H_WIDTH / 2.0),
        noise::smoothstep(0.0, H_WIDTH, cal::LARCH_H_TO + H_WIDTH / 2.0 - h),
    )
}

/// Step DR1: the range factor of the larch by column of one chunk: the chunk's O and P part times the H part of the
/// column (`larch_height` of `meters(top[i])`); 0 outside the chunk.
pub fn larch_field(part: f64, top: &[i16; 256], meters: impl Fn(i32) -> f64, min_x: i32, min_z: i32) -> LarchField {
    if part <= 0.0 {
        return LarchField { values: None, min_x, min_z };
    }
    let mut f = Box::new([0.0; 256]);
    for i in 0..256 {
        f[i] = part * larch_height(meters(top[i] as i32));
    }
    LarchField { values: Some(f), min_x, min_z }
}

/// The range field of [`larch_field`].
#[derive(Clone, Debug)]
pub struct LarchField {
    values: Option<Box<[f64; 256]>>,
    min_x: i32,
    min_z: i32,
}

impl RangeField for LarchField {
    fn at(&self, x: i32, z: i32) -> f64 {
        let Some(f) = &self.values else {
            return 0.0;
        };
        let lx = x - self.min_x;
        let lz = z - self.min_z;
        if (0..16).contains(&lx) && (0..16).contains(&lz) { f[(lx << 4 | lz) as usize] } else { 0.0 }
    }
}

/// Smooth ramp from 0 at a margin of 0 to 1 at a margin of [`WIDTH`].
pub fn ramp(margin: f64) -> f32 {
    noise::smoothstep(0.0, WIDTH, margin) as f32
}

/// `Math.min(float, float)`.
fn min_f32(a: f32, b: f32) -> f32 {
    if a.is_nan() {
        return a;
    }
    if a == 0.0 && b == 0.0 && b.to_bits() == (-0.0f32).to_bits() {
        return b;
    }
    if a <= b { a } else { b }
}
