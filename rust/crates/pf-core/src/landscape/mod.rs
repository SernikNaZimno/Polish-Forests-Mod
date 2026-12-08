//! Landscape model: port of `pl.polishforests.worldgen.landscape`.
//!
//! Stage R1 ports the types the habitat classifier reads (column sample, scale, enums) and the noise quantile.
//! The model itself (`LandscapeModel`, `RiverNetwork`, Tatra fields) follows in stage R2.

mod quantile;
mod sample;
mod scale;
pub(crate) mod types;

pub use quantile::noise_quantile;
pub use sample::{ColumnSample, Region, StandingWaterKind, Terrain, Waters, NO_WATER};
pub use scale::LandscapeScale;
pub use types::{Belt, Landform, LandscapeType, Substrate, TatraPart, WaterKind};
