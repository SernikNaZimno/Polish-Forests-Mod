//! The vertical mappings of the "Poland" world (`chunk/VerticalScale`, `chunk/PolandDimension`) and the loose cover
//! setting (`chunk/LooseCover`): elevation in model meters to blocks, the dimension frame.

use crate::landscape::types::java_enum;
use std::sync::OnceLock;

pub const MIN_Y: i32 = -64;
pub const HEIGHT: i32 = 2096;
pub const SEA_LEVEL_Y: i32 = 63;
pub const DEEP_ROCK_Y: i32 = 0;
pub const KNEE_METERS: f64 = 1_200.0;
const KNEE_SOFTNESS: f64 = 80.0;
pub const COMPRESSION: f64 = 1.7626;
const IDENTITY_BELOW: f64 = KNEE_METERS - 4.0 * KNEE_SOFTNESS;
const SQUEEZE: f64 = 1.0 - 1.0 / COMPRESSION;

java_enum!(
    /// Thickness of the loose cover above the rock in the lowland (world setting `loose_cover`, step K1).
    LooseCover { REALISTIC, THIN }
);

impl LooseCover {
    /// The serialized name.
    pub fn id(self) -> &'static str {
        match self {
            LooseCover::REALISTIC => "realistic",
            LooseCover::THIN => "thin",
        }
    }
}

/// `Math.log1p(Math.exp(x))`: `log1p` is fdlibm in Java ([`crate::fdlibm::log1p`]), `exp` a HotSpot intrinsic (here
/// the platform's `exp`, as elsewhere in the crate).
fn softplus(x: f64) -> f64 {
    if x > 30.0 { x } else { crate::fdlibm::log1p(x.exp()) }
}

fn softplus_at_identity_end() -> f64 {
    static V: OnceLock<f64> = OnceLock::new();
    *V.get_or_init(|| softplus(-4.0))
}

/// `PolandDimension.blocksForMeters`: 1:1 up to about 900 m, smoothly compressed above.
pub fn real_blocks_for_meters(meters: f64) -> f64 {
    if meters <= IDENTITY_BELOW {
        return meters;
    }
    let x = (meters - KNEE_METERS) / KNEE_SOFTNESS;
    meters - SQUEEZE * KNEE_SOFTNESS * (softplus(x) - softplus_at_identity_end())
}

/// `PolandDimension.metersForBlocks` (bisection).
pub fn real_meters_for_blocks(blocks: f64) -> f64 {
    if blocks <= IDENTITY_BELOW {
        return blocks;
    }
    let mut lo = blocks;
    let mut hi = blocks * COMPRESSION + 1.0;
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if real_blocks_for_meters(mid) < blocks {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// `PolandDimension.metersAboveSea`: elevation of the top face of the block at y (a table over the frame).
pub fn real_meters_above_sea(y: i32) -> f64 {
    static TABLE: OnceLock<Vec<f64>> = OnceLock::new();
    let t = TABLE.get_or_init(|| (0..=HEIGHT).map(|i| real_meters_for_blocks((MIN_Y + i - SEA_LEVEL_Y) as f64)).collect());
    let i = y as i64 + 1 - MIN_Y as i64;
    if i >= 0 && (i as usize) < t.len() {
        return t[i as usize];
    }
    real_meters_for_blocks((y + 1 - SEA_LEVEL_Y) as f64)
}

java_enum!(
    /// Mapping of the elevation a.s.l. (model meters) to the height in blocks, plus the dimension frame.
    VerticalScale { REAL, GAMEPLAY }
);

const A: f64 = 1.89;
const P: f64 = 0.742;

impl VerticalScale {
    pub fn min_y(self) -> i32 {
        match self {
            VerticalScale::REAL => MIN_Y,
            VerticalScale::GAMEPLAY => -64,
        }
    }

    pub fn height(self) -> i32 {
        match self {
            VerticalScale::REAL => HEIGHT,
            VerticalScale::GAMEPLAY => 832,
        }
    }

    pub fn sea_level_y(self) -> i32 {
        SEA_LEVEL_Y
    }

    pub fn max_y(self) -> i32 {
        self.min_y() + self.height() - 1
    }

    /// Number of blocks above sea level for an elevation of `meters` a.s.l. (gameplay: 1.89 · m^0.742; Java's
    /// `Math.pow` is a HotSpot intrinsic, here the platform's `pow` as elsewhere in the crate; fdlibm differs from
    /// HotSpot in the last bit at about one in seven arguments).
    pub fn blocks_for_meters(self, meters: f64) -> f64 {
        match self {
            VerticalScale::REAL => real_blocks_for_meters(meters),
            VerticalScale::GAMEPLAY => {
                let m = meters.abs();
                let b = if m < 1.0 { A * m } else { A * m.powf(P) };
                b.copysign(meters)
            }
        }
    }

    /// Inverse of [`VerticalScale::blocks_for_meters`].
    pub fn meters_for_blocks(self, blocks: f64) -> f64 {
        match self {
            VerticalScale::REAL => real_meters_for_blocks(blocks),
            VerticalScale::GAMEPLAY => {
                let b = blocks.abs();
                let m = if b < A { b / A } else { (b / A).powf(1.0 / P) };
                m.copysign(blocks)
            }
        }
    }

    /// Y of the topmost ground block for a surface at an elevation of `meters` a.s.l.
    pub fn top_block_y(self, meters: f64) -> i32 {
        (self.sea_level_y() as f64 + self.blocks_for_meters(meters)).floor() as i32 - 1
    }

    /// Elevation a.s.l. of the top face of the block at y.
    pub fn meters_above_sea(self, y: i32) -> f64 {
        match self {
            VerticalScale::REAL => real_meters_above_sea(y),
            VerticalScale::GAMEPLAY => self.meters_for_blocks((y + 1 - self.sea_level_y()) as f64),
        }
    }
}
