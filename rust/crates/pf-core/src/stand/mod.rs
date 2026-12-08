//! The tree stand planner: port of the pure part of `pl.polishforests.worldgen.feature.plan` used by the tree stand
//! (`TreeStandPlan`, `HabitatMatch`, `SpeciesRamp`, `ForestBlend`) and the palette of the configured feature
//! `polishforests:tree_stand` read from the mod's generated JSON. `Ecotone` and `StandVacancies` need the landscape
//! model's region of codes and follow in stage R2.

pub mod forest_blend;
pub mod habitat_match;
pub mod palette;
pub mod species_ramp;
pub mod tree_stand_plan;

pub use forest_blend::ForestBlend;
pub use habitat_match::HabitatMatch;
pub use palette::TreePalette;
pub use tree_stand_plan::{Admixture, Candidates, Highest, Layers, Palette, RangeField, Rule, Stand};
