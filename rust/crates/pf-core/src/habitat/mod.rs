//! Habitat classifier: port of `pl.polishforests.worldgen.habitat`.
//!
//! A pure function of a column sample, its position and the world seed, returning a packed habitat code
//! ([`Habitat`]). One Rust file per Java file; enum orders and `derive()` salts are frozen (the code packs ordinals).

pub mod altitudinal_belts;
pub mod association;
pub mod belt_profile;
pub mod calibration;
mod coast;
pub mod fertility;
mod forest_cover;
pub mod forest_site_type;
#[allow(clippy::module_inception)]
pub mod habitat;
pub mod habitat_biome;
pub mod habitat_classifier;
pub mod land_cover;
pub mod moisture;
mod open_water;
pub mod soil;
pub mod species;
pub mod species_ranges;
mod tatra_zones;
mod waterside_zones;
pub mod zone;

pub use altitudinal_belts::Belt;
pub use association::Association;
pub use belt_profile::BeltProfile;
pub use fertility::Fertility;
pub use forest_site_type::ForestSiteType;
pub use habitat::Habitat;
pub use habitat_biome::HabitatBiome;
pub use habitat_classifier::{HabitatClassifier, Mode, ReliefSource};
pub use land_cover::LandCover;
pub use moisture::Moisture;
pub use soil::Soil;
pub use species::Species;
pub use zone::Zone;

#[cfg(test)]
mod tests;
