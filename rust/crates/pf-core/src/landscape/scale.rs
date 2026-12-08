//! `LandscapeScale`: the horizontal scale of the landscape.

/// Horizontal scale of the landscape (the model always computes in meters).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandscapeScale {
    pub id: &'static str,
    /// Mean macroregion size in meters.
    pub region_size: f64,
    /// Multiplier of medium landforms.
    pub meso: f64,
    /// Multiplier of local landforms ("·k").
    pub local: f64,
    /// Multiplier of ridge and valley spacing in the mountains.
    pub mountain_spacing: f64,
    /// Multiplier of river channel width.
    pub channel: f64,
}

const REAL_KNEE: f64 = 1_200.0;
const REAL_KNEE_SOFTNESS: f64 = 80.0;
const REAL_COMPRESSION: f64 = 1.7626;

impl LandscapeScale {
    pub const REALISTIC: LandscapeScale =
        LandscapeScale { id: "realistic", region_size: 64_000.0, meso: 1.0, local: 1.0, mountain_spacing: 1.0, channel: 1.0 };
    pub const GAMEPLAY: LandscapeScale =
        LandscapeScale { id: "gameplay", region_size: 1_400.0, meso: 0.15, local: 0.5, mountain_spacing: 0.3, channel: 0.2 };

    /// Blocks per meter of height in the realistic scale (derivative of the realistic vertical curve).
    pub fn real_blocks_per_meter(meters: f64) -> f64 {
        if meters <= REAL_KNEE - 4.0 * REAL_KNEE_SOFTNESS {
            return 1.0;
        }
        let x = (meters - REAL_KNEE) / REAL_KNEE_SOFTNESS;
        1.0 - (1.0 - 1.0 / REAL_COMPRESSION) / (1.0 + (-x).exp())
    }

    /// Ratio of the region size to the real one.
    pub fn zone(&self) -> f64 {
        self.region_size / Self::REALISTIC.region_size
    }

    pub fn is_realistic(&self) -> bool {
        self.id == "realistic"
    }
}
