//! The tree stand planner: port of the pure part of `pl.polishforests.worldgen.feature.plan` used by the tree stand
//! (`TreeStandPlan`, `HabitatMatch`, `SpeciesRamp`, `ForestBlend`) and the palette of the configured feature
//! `polishforests:tree_stand` read from the mod's generated JSON, the ecotones of the decoration layers (`Ecotone`), the
//! vacancies of the crown territories (`StandVacancies`), the palette transitions of a transect (`TransectPalettes`), the
//! column plans of the plant layers (`ColumnPlan`, with the layers' own decisions in `plant_layer`) and the anthill
//! plan (`AnthillPlan`).

pub mod anthill_plan;
pub mod column_plan;
pub mod ecotone;
pub mod forest_blend;
pub mod habitat_match;
pub mod palette;
pub mod plant_layer;
pub mod species_ramp;
pub mod stand_vacancies;
pub mod transect_palettes;
pub mod tree_stand_plan;

pub use forest_blend::ForestBlend;
pub use habitat_match::HabitatMatch;
pub use palette::TreePalette;
pub use tree_stand_plan::{Admixture, Candidates, Highest, Layers, Palette, RangeField, Rule, Stand};
