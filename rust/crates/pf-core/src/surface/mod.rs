//! The surface plan (`pl.polishforests.worldgen.surface`, pure part) and the vertical frame of the "Poland" world
//! (`chunk/VerticalScale`, `chunk/PolandDimension`, `chunk/LooseCover`). Blocks are abstract [`Material`]s; the Horizon
//! adapter maps them to block states.

pub mod bank_shelf;
pub mod chunk_surface;
pub mod column_cache;
pub mod material;
pub mod microrelief;
pub mod soil_blend;
pub mod soil_blocks;
pub mod structure_ground;
pub mod surface_builder;
pub mod vertical;

pub use chunk_surface::ChunkSurface;
pub use material::Material;
pub use surface_builder::SurfaceBuilder;
pub use vertical::{LooseCover, VerticalScale};
