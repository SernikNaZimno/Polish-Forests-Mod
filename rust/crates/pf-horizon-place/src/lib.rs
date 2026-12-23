//! The pure half of the Polish Forests adapter for Horizon (stage R5, docs/rust-horizon/02-adapter.md).
//!
//! Everything here depends on `pf-core` only: block keys (names and properties of our content mod's and vanilla
//! blocks), the biome table, the world settings and the world preset's level stem as JSON, the chunk plan (habitat
//! codes and the surface plan of a chunk) with its block runs, and the writers that turn the core's object plans into
//! block writes through a small world trait. `pf-horizon` binds these to Horizon types (block state ids, the biome
//! mapper, the external feature, the generator).
//!
//! Source rule: no `crate::` paths, only `super::`, because the native bundle compiles these files as an inline
//! module inside Horizon's `horizon-world` (`pf-horizon/pack.py`).

pub mod anthills;
pub mod biomes;
pub mod blocks;
pub mod blocks_behavior;
pub mod cave_biomes;
pub mod caves;
pub mod columns;
pub mod commands;
pub mod customize;
pub mod data;
pub mod deadwood;
pub mod erratics;
pub mod fauna;
pub mod decoration;
pub mod forest;
pub mod freeze;
pub mod habitats;
pub mod layers;
pub mod live;
pub mod mod_preset;
pub mod plant_blocks;
pub mod preset;
pub mod pull;
pub mod random;
pub mod season;
pub mod settings;
pub mod shrubs;
pub mod soil;
pub mod stand;
pub mod tatra;
pub mod tree_extras;
pub mod trees;
pub mod vanilla_forests;
pub mod world;
pub mod world_pack;
pub mod world_pack_files;
