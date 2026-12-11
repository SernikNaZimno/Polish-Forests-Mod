//! Polish Forests deterministic world-generation core.
//!
//! A port of the pure-Java parts of the Fabric mod (`pl.polishforests.worldgen.*`). The core has no game types:
//! the Horizon adapter translates its plans into blocks, biomes and features. For the same seed it gives the same
//! results as the Java mod: `derive()` salts and enum orders are frozen, and the golden tests in `tests/` compare
//! with values dumped from the Java code (`rust/golden/`).

pub mod climate;
pub mod fdlibm;
pub mod habitat;
pub mod jmath;
pub mod json;
pub mod landscape;
pub mod memo;
pub mod noise;
pub mod norms;
pub mod stand;
pub mod surface;
pub mod tatra;
pub mod tree;

pub use noise::Noise;
