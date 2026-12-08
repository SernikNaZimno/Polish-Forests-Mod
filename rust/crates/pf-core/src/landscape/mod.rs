//! Landscape model: port of `pl.polishforests.worldgen.landscape`.
//!
//! Stage R1 ported the types the habitat classifier reads (column sample, scale, enums) and the noise quantile;
//! stage R2 ports the model itself (`LandscapeModel`, `RiverNetwork`, `MeanderField`, the Tatra fields and the cached
//! grids).

pub(crate) mod cache;
mod fields;
pub(crate) mod meander;
pub mod model;
mod quantile;
pub(crate) mod rivers;
mod sample;
mod scale;
pub(crate) mod tatra_field;
pub(crate) mod tatra_waters;
pub(crate) mod types;

pub use model::{Blend, Cell, GreatMassif, LandscapeModel};
pub use quantile::noise_quantile;
pub use sample::{ColumnSample, Region, StandingWaterKind, Terrain, Waters, NO_WATER};
pub use scale::LandscapeScale;
pub use types::{Belt, Landform, LandscapeType, Substrate, TatraPart, WaterKind};
