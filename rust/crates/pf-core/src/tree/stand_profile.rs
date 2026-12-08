//! `StandProfile`: the parameters of the stand map by forest (step F1).

use crate::habitat::{Association, HabitatBiome};

/// The parameters of the stand map of one forest (see the Java record for the meaning of each field).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandProfile {
    pub natural_factor: f64,
    pub managed_ages: [f64; 3],
    pub natural_ages: [f64; 3],
    pub merge_chance: f64,
    pub gap_chance: [f64; 3],
    pub cluster_chance: f64,
    pub gap_median: f64,
    pub gap_sigma: f64,
    pub gap_min: f64,
    pub gap_max: f64,
    pub nest_chance: [f64; 3],
    pub nest_median: f64,
    pub scattered: i32,
    pub scattered_median: f64,
}

const MERGE: f64 = super::forest_stand_map::MERGE_CHANCE;
const MANAGED_AGES: [f64; 3] = [0.20, 0.58, 0.22];
const NATURAL_AGES: [f64; 3] = [0.10, 0.35, 0.55];

#[allow(clippy::too_many_arguments)]
const fn profile(
    gap_chance: [f64; 3],
    cluster_chance: f64,
    gap_median: f64,
    gap_sigma: f64,
    gap_min: f64,
    gap_max: f64,
    nest_chance: [f64; 3],
    nest_median: f64,
    scattered: i32,
    scattered_median: f64,
) -> StandProfile {
    StandProfile {
        natural_factor: 1.0,
        managed_ages: MANAGED_AGES,
        natural_ages: NATURAL_AGES,
        merge_chance: MERGE,
        gap_chance,
        cluster_chance,
        gap_median,
        gap_sigma,
        gap_min,
        gap_max,
        nest_chance,
        nest_median,
        scattered,
        scattered_median,
    }
}

impl StandProfile {
    /// The stand map of the forests of the vertical slice (the constants of `ForestStandMap` before step F1).
    pub const DEFAULT: StandProfile = profile(
        [0.09, 0.32, 0.36],
        super::forest_stand_map::CLUSTER_CHANCE,
        super::forest_stand_map::GAP_MEDIAN,
        super::forest_stand_map::GAP_SIGMA,
        super::forest_stand_map::GAP_MIN,
        super::forest_stand_map::GAP_MAX,
        [0.0, 0.0, 0.0],
        0.0,
        0,
        0.0,
    );
    /// The lowland beech forest (step F1).
    pub const BEECH: StandProfile = profile([0.12, 0.42, 0.50], 0.5, 20.0, 0.4, 10.0, 40.0, [0.0, 0.16, 0.30], 24.0, 0, 0.0);
    /// The alder carr (step F2).
    pub const ALDER_CARR: StandProfile = profile([0.10, 0.30, 0.40], 0.4, 16.0, 0.4, 8.0, 32.0, [0.0, 0.0, 0.0], 0.0, 0, 0.0);
    /// The ash-alder forest (step F2).
    pub const ASH_ALDER: StandProfile = profile([0.10, 0.35, 0.45], 0.45, 18.0, 0.4, 8.0, 36.0, [0.0, 0.0, 0.0], 0.0, 0, 0.0);
    /// The upland fir forest (step F3).
    pub const FIR: StandProfile = profile([0.10, 0.35, 0.45], 0.4, 14.0, 0.4, 6.0, 30.0, [0.0, 0.12, 0.25], 20.0, 0, 0.0);
    /// The Carpathian beech forest (step F3).
    pub const MONTANE_BEECH: StandProfile =
        profile([0.10, 0.38, 0.48], 0.45, 18.0, 0.4, 8.0, 36.0, [0.0, 0.14, 0.28], 22.0, 0, 0.0);
    /// The elm-ash and the willow-poplar floodplain forest (step F5).
    pub const FLOODPLAIN: StandProfile = profile([0.11, 0.38, 0.48], 0.5, 18.0, 0.4, 8.0, 36.0, [0.0, 0.0, 0.0], 0.0, 0, 0.0);
    /// The montane spruce forest (step F6).
    pub const MONTANE_SPRUCE: StandProfile =
        profile([0.12, 0.42, 0.50], 0.7, 20.0, 0.45, 10.0, 40.0, [0.0, 0.10, 0.20], 20.0, 0, 0.0);
    /// The spruce-stone pine forest of the Tatras (steps TT4, C1).
    pub const STONE_PINE: StandProfile = profile([0.12, 0.42, 0.50], 0.8, 20.0, 0.4, 12.0, 36.0, [0.0, 0.0, 0.0], 0.0, 2, 16.0);

    /// All profiles of the table (the gap process draws against the highest chance of any of them).
    pub const ALL: [StandProfile; 9] = [
        Self::DEFAULT,
        Self::BEECH,
        Self::ALDER_CARR,
        Self::ASH_ALDER,
        Self::FIR,
        Self::MONTANE_BEECH,
        Self::FLOODPLAIN,
        Self::MONTANE_SPRUCE,
        Self::STONE_PINE,
    ];

    /// The profile of a forest (the forests without their own profile: [`StandProfile::DEFAULT`]).
    pub fn of(biome: Option<HabitatBiome>) -> StandProfile {
        use HabitatBiome::*;
        match biome {
            Some(LOWLAND_BEECH_FOREST) => Self::BEECH,
            Some(ALDER_CARR) => Self::ALDER_CARR,
            Some(ASH_ALDER_FOREST) => Self::ASH_ALDER,
            Some(UPLAND_FIR_FOREST) => Self::FIR,
            Some(MONTANE_BEECH_FOREST) => Self::MONTANE_BEECH,
            Some(ELM_ASH_FOREST | WILLOW_POPLAR_FOREST) => Self::FLOODPLAIN,
            Some(MONTANE_SPRUCE_FOREST) => Self::MONTANE_SPRUCE,
            Some(GRAY_ALDER_FOREST) => Self::ASH_ALDER,
            _ => Self::DEFAULT,
        }
    }

    /// Step TT4: the profile of a forest of an association (the spruce-stone pine forest variant).
    pub fn of_association(biome: Option<HabitatBiome>, association: Association) -> StandProfile {
        if biome == Some(HabitatBiome::MONTANE_SPRUCE_FOREST) && association == Association::PINO_CEMBRAE_PICEETUM {
            return Self::STONE_PINE;
        }
        Self::of(biome)
    }

    /// Whether the stands themselves (natural share, ages, size) differ from [`StandProfile::DEFAULT`].
    pub fn stands_differ(&self) -> bool {
        let d = &Self::DEFAULT;
        self.natural_factor != d.natural_factor
            || self.managed_ages != d.managed_ages
            || self.natural_ages != d.natural_ages
            || self.merge_chance != d.merge_chance
    }
}

/// The profile of the stand map at a world column (`StandProfile.Field`): a pure function of the world.
pub trait StandProfileField: Send + Sync {
    fn at(&self, x: i32, z: i32) -> StandProfile;
}

/// The same profile everywhere (`StandProfile.Field.uniform`).
#[derive(Clone, Copy, Debug)]
pub struct UniformProfile(pub StandProfile);

impl StandProfileField for UniformProfile {
    fn at(&self, _x: i32, _z: i32) -> StandProfile {
        self.0
    }
}
