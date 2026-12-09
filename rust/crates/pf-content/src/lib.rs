//! Polish Forests content mod for Horizon (stage R4 of docs/rust-horizon/00-plan.md).
//!
//! Turns the Fabric mod's datagen output (`src/main/generated`) and assets (`src/main/resources`) into a Horizon
//! content mod (`.hmod`, API 0.2): one block declaration per registered block copying the closest vanilla template
//! ([`mapping::TEMPLATES`]), item declarations, the mod's own blockstates, models, textures, sounds, lang, loot tables,
//! recipes, advancements and tags. Nothing of vanilla is copied. The repository is only read.
pub mod build;
pub mod declare;
pub mod files;
pub mod mapping;
pub mod pack;
pub mod registry;
pub mod report;
pub mod validate;
