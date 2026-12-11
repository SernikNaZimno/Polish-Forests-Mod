//! The Polish Forests adapter for Horizon (stage R5, docs/rust-horizon/02-adapter.md), pinned to Horizon revision
//! 62e533e009eb2fa58cbe10948f2e453fa00b94f2.
//!
//! The parts that only need Horizon's public API live here and type-check against the pinned source: block state
//! resolution, the terrain fill and far-terrain columns, the biome mapper, the external feature with its decoder and
//! the world preset's NBT stem. The glue that needs Horizon's private generator types (the pipeline that replaces the
//! vanilla one) is `rust/horizon-bundle/polish_forests/pipeline.rs`, compiled together with these modules inside a
//! staged copy of `horizon-world` by `stage-check.sh`.
//!
//! Source rule: no `crate::` and no `horizon_world::` paths in the modules, only `super::hw::` (Horizon's world crate)
//! and `super::place::` (the pure half), because `pack.py` inlines them into the bundle module, where `hw` is
//! `horizon-world`'s own crate root.

// pack: hw
mod hw {
    pub use horizon_world::*;
}
// pack: place
pub use pf_horizon_place as place;

pub mod biome_mapper;
pub mod blocks;
pub mod caves;
pub mod feature;
pub mod live;
pub mod preset;
pub mod structures;
pub mod terrain;
pub mod vanilla_forests;
