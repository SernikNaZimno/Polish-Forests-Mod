//! `AgeClass`, `CrownLayer` and the `StandMap` interface of `pl.polishforests.worldgen.tree`.

use super::split_memo::SplitMemo;
use super::stand_composition::StandComposition;

crate::landscape::types::java_enum!(
    /// Age class of a stand (decision PW-4 b): the three classes of the lite stand map.
    AgeClass { POLE_STAGE, MATURE, OLD_GROWTH }
);

crate::landscape::types::java_enum!(
    /// Layer of a tree in the stand: the main canopy (a1), the lower layer (a2) and the regeneration.
    CrownLayer { CANOPY, SUBCANOPY, REGENERATION }
);

/// Lite stand map (decision PW-4 b, step V9): stands with a managed or natural flag, an age class and canopy gaps; a
/// pure function of the world seed and the position, without habitat codes.
pub trait StandMap: Send + Sync {
    /// Age class of the stand at column (x, z).
    fn age_class(&self, x: i32, z: i32) -> AgeClass;

    /// Whether the stand at column (x, z) is natural (otherwise managed).
    fn natural(&self, x: i32, z: i32) -> bool;

    /// Whether column (x, z) lies in a canopy gap.
    fn canopy_gap(&self, x: i32, z: i32) -> bool;

    /// How deep column (x, z) lies inside a canopy gap (blocks to its outline; 0 or less outside). By default 1 in a gap
    /// and 0 elsewhere.
    fn gap_depth(&self, x: i32, z: i32) -> f64 {
        if self.canopy_gap(x, z) { 1.0 } else { 0.0 }
    }

    /// Step DR1: the composition type of the stand at column (x, z) under the column's habitat code. By default basic.
    fn composition(&self, _x: i32, _z: i32, _code: i32) -> StandComposition {
        StandComposition::BASIC
    }

    /// Step DR1: the admixture draw of the stand at column (x, z) in [0, 1). By default one half.
    fn admixture_draw(&self, _x: i32, _z: i32) -> f64 {
        0.5
    }

    /// Step OP1: the memo of the tree planner's split surfaces of a world's stand map for the seed, shared by the
    /// threads (`ForestStandMap.splitMemo`); none for the maps made per request.
    fn split_memo(&self, _world_seed: i64) -> Option<&SplitMemo> {
        None
    }
}

/// One stand everywhere, without gaps (`StandMap.uniform`: tree previews, tests).
#[derive(Clone, Copy, Debug)]
pub struct UniformStandMap {
    pub age: AgeClass,
    pub natural: bool,
}

impl StandMap for UniformStandMap {
    fn age_class(&self, _x: i32, _z: i32) -> AgeClass {
        self.age
    }

    fn natural(&self, _x: i32, _z: i32) -> bool {
        self.natural
    }

    fn canopy_gap(&self, _x: i32, _z: i32) -> bool {
        false
    }
}
