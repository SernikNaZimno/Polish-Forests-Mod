//! `PolandClimate`: the temperature of a "Poland" world, T = T_base - Γ·max(0, m(y)) + 0.011·n(x, z), with m the meters
//! above sea of block Y in the world's vertical mapping and n a noise with a fixed seed (the client computes it too).
//! T = 0.20 + 0.05·t[°C]; the vanilla snow threshold 0.15 is -1 °C.

use crate::jmath;
use crate::noise::Noise;
use crate::surface::vertical::VerticalScale;
use std::sync::OnceLock;

/// Γ: temperature drop per meter of altitude (0.55 °C/100 m · 0.05 per °C).
pub const GRADIENT: f64 = 0.000275;
/// Amplitude of the temperature noise (about ±40 m shift of the snow line).
pub const NOISE_AMPLITUDE: f64 = 0.011;
/// Noise wavelength in meters.
pub const NOISE_WAVELENGTH: f64 = 150.0;
/// Vanilla threshold: below it snow falls and water freezes (`Biome.warmEnoughToRain`).
pub const SNOW_THRESHOLD: f32 = 0.15;
/// Rivers and streams freeze only below this temperature (about -3 °C).
pub const RIVER_FREEZE_THRESHOLD: f32 = 0.05;
/// Biomes with a base temperature above this value get no seasonal adjustment.
pub const MAX_BASE_TEMPERATURE: f32 = 0.8;

fn temperature_noise() -> &'static Noise {
    static NOISE: OnceLock<Noise> = OnceLock::new();
    NOISE.get_or_init(|| Noise::new(0x7E3B_C1A1_5EA5))
}

/// Temperature of a biome with base temperature `base` at block (x, y, z) of a world with the vertical mapping `scale`.
pub fn temperature(base: f32, scale: VerticalScale, x: i32, y: i32, z: i32) -> f32 {
    let m = scale.meters_above_sea(y);
    (base as f64 - GRADIENT * jmath::max(0.0, m) + NOISE_AMPLITUDE * noise(x, z)) as f32
}

/// Temperature noise in the range [-1, 1].
pub fn noise(x: i32, z: i32) -> f64 {
    jmath::clamp(temperature_noise().at(x as f64, z as f64, NOISE_WAVELENGTH), -1.0, 1.0)
}

/// Mean annual temperature in °C of a Minecraft temperature.
pub fn celsius(t: f64) -> f64 {
    (t - 0.20) / 0.05
}
