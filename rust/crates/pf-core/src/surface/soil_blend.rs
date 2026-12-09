//! `SoilBlend`: the soil ecotones (rule Z10, step S8b): the top blocks of two soils mix in a belt at a soil border.

use super::surface_builder::SurfaceBuilder;
use crate::stand::ecotone::{self, Layer, Region};

/// Salt of the soil ecotone vectors.
pub const SALT: i64 = 0x5011_B1E0;
/// Patch size of the soil ecotone vectors (blocks).
pub const PATCH: i32 = 3;
/// Packed value of a column whose top stays.
pub const KEEP: i32 = -1;

/// Top blocks of the chunk's columns: [`KEEP`] or `own << 8 | taken` (ordinals of
/// [`Material`](super::material::Material)); `skip`: columns to leave alone.
pub fn tops(region: &Region, world_seed: i64, builder: &SurfaceBuilder, skip: Option<&[bool]>) -> Vec<i32> {
    let mut out = vec![KEEP; 256];
    let own = region.own();
    let codes = ecotone::effective(region, Layer::SOIL, world_seed, SALT, PATCH);
    let x0 = region.chunk_x() << 4;
    let z0 = region.chunk_z() << 4;
    for i in 0..256 {
        if codes[i] == own[i] || skip.is_some_and(|s| s[i]) {
            continue;
        }
        let tops = builder.soil_tops(own[i], codes[i], x0 + (i >> 4) as i32, z0 + (i & 15) as i32);
        if tops >= 0 {
            out[i] = tops;
        }
    }
    out
}
