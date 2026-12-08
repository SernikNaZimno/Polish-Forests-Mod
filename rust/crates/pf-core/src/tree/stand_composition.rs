//! `StandComposition`: the composition type of a managed stand (step DR1, decision M3-12). New constants only at the end.

use crate::habitat::HabitatBiome;

crate::landscape::types::java_enum!(
    /// Composition type of a managed stand.
    StandComposition { BASIC, BIRCH, PINE_PLANTED, SPRUCE_PLANTED }
);

impl StandComposition {
    /// Birch stands: share of the managed stands of the pine and mixed forests.
    pub const BIRCH_SHARE: f64 = 0.09;
    /// Pine stands: share of the managed stands of the mixed forest and the oak-hornbeam forest.
    pub const PINE_PLANTED_SHARE: f64 = 0.25;
    /// Planted spruce stands: share of the managed stands of the mixed pine-oak and the mixed forest.
    pub const SPRUCE_PLANTED_SHARE: f64 = 0.08;

    /// (id, present-day only, outside the spruce range only) as in the Java constructor.
    fn data(self) -> (&'static str, bool, bool) {
        match self {
            StandComposition::BASIC => ("basic", false, false),
            StandComposition::BIRCH => ("birch", false, false),
            StandComposition::PINE_PLANTED => ("pine_planted", true, false),
            StandComposition::SPRUCE_PLANTED => ("spruce_planted", true, true),
        }
    }

    /// The identifier of the type (palettes).
    pub fn id(self) -> &'static str {
        self.data().0
    }

    /// Whether the type grows only in the present-day mode.
    pub fn present_day_only(self) -> bool {
        self.data().1
    }

    /// Whether the type grows only outside the native range of the spruce.
    pub fn outside_spruce_range(self) -> bool {
        self.data().2
    }

    /// The type of an identifier (case-insensitive), or `None`.
    pub fn by_id(id: &str) -> Option<StandComposition> {
        let key = id.to_lowercase();
        Self::ALL.iter().copied().find(|c| c.id() == key)
    }

    /// The share of a type in the managed stands of a forest (`BASIC`: 0; a forest without types: all 0).
    pub fn share(forest: Option<HabitatBiome>, kind: StandComposition) -> f64 {
        let Some(forest) = forest else {
            return 0.0;
        };
        use HabitatBiome::*;
        match kind {
            StandComposition::BASIC => 0.0,
            StandComposition::BIRCH => match forest {
                FRESH_PINE_FOREST | MIXED_PINE_FOREST | MIXED_FOREST | MOIST_PINE_FOREST => Self::BIRCH_SHARE,
                _ => 0.0,
            },
            StandComposition::PINE_PLANTED => {
                if forest == MIXED_FOREST || forest == OAK_HORNBEAM_FOREST { Self::PINE_PLANTED_SHARE } else { 0.0 }
            }
            StandComposition::SPRUCE_PLANTED => {
                if forest == MIXED_PINE_FOREST || forest == MIXED_FOREST { Self::SPRUCE_PLANTED_SHARE } else { 0.0 }
            }
        }
    }

    /// Whether any type other than the basic one grows in the managed stands of a forest.
    pub fn any(forest: Option<HabitatBiome>) -> bool {
        Self::ALL.iter().any(|&c| Self::share(forest, c) > 0.0)
    }

    /// The type of a managed stand of a forest from its draw in [0, 1): the band of the draw in the order of the
    /// constants; a band of a type that cannot grow at the column and the rest of the draw: `BASIC`.
    pub fn of_draw(draw: f64, forest: Option<HabitatBiome>, present_day: bool, spruce_range: bool) -> StandComposition {
        let mut from = 0.0;
        for &c in Self::ALL {
            let share = Self::share(forest, c);
            if share <= 0.0 {
                continue;
            }
            if draw >= from && draw < from + share {
                let grows = (!c.present_day_only() || present_day) && (!c.outside_spruce_range() || !spruce_range);
                return if grows { c } else { StandComposition::BASIC };
            }
            from += share;
        }
        StandComposition::BASIC
    }
}
