//! The game-independent rules of the mod's blocks (Java package `pl.polishforests.block`), for the Horizon hooks:
//! shapes, axe work, sapling growth, leaf decay, the ground plants, the seasonal plants, the berry shrub, the climber,
//! the anthill and the floor culling. Nothing here touches the game: block states are [`BlockKey`]s, the world is
//! [`ObjectWorld`](super::decoration::ObjectWorld) where a rule reads or writes blocks, and what only the game knows
//! (light, the season, the item in hand, a random source) comes in as arguments.
//!
//! - [`shapes`]: `TrunkShapes`, `TrunkBlock.shape`, `RootFlareBlock`/`FlareProfile`, and the fixed shapes of the plants,
//!   the climber and the anthill, as boxes in 1/16 block.
//! - [`trunk`]: `TreeTrunk`, `StrippedTrunk`, `RootFlare`, `WoodSet`/`WoodBlocks`/`WoodParts`, `TrunkAxe` and the axe
//!   stripping, `TrunkBlock.getStateForPlacement`, `TrunkBaseCondition`.
//! - [`sapling`]: `SaplingSize`, `SpeciesSaplingBlock` (stages, random tick, bone meal, room check, growth through the
//!   worldgen tree writers).
//! - [`leaves`]: vanilla `LeavesBlock` distances, `SpeciesLeavesBlock` (quick fall, `reach`), `MarcescentLeavesBlock`,
//!   `TreeFoliage`.
//! - [`plants`]: `GroundPlant`, `GroundCoverBlock`, `SeasonalPlantBlock`, `SeasonalHerbBlock`, `SeasonalTallHerbBlock`,
//!   `BerryShrubBlock`, `ClimberBlock`, `AnthillBlock`, `FloorCulling`.
//!
//! Source rule (packing, `pf-content/src/native.rs`): only `super::` paths.

pub mod leaves;
pub mod plants;
pub mod sapling;
pub mod shapes;
pub mod trunk;

use super::blocks::BlockKey;

/// The namespace of the mod's blocks.
pub const NAMESPACE: &str = "polishforests";

/// `net.minecraft.core.Direction`, in the order of `Direction.values()` (= `get3DDataValue()`, the order of
/// `pf_core::tree::tree_voxels::DOWN` … `EAST`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

/// `Direction.Axis` (ordinal X 0, Y 1, Z 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub fn index(self) -> usize {
        self as usize
    }

    /// The `axis` property value of a log.
    pub fn name(self) -> &'static str {
        match self {
            Axis::X => "x",
            Axis::Y => "y",
            Axis::Z => "z",
        }
    }
}

impl Direction {
    /// `Direction.values()`.
    pub const ALL: [Direction; 6] =
        [Direction::Down, Direction::Up, Direction::North, Direction::South, Direction::West, Direction::East];
    /// `Direction.Plane.HORIZONTAL` (north, east, south, west).
    pub const HORIZONTAL: [Direction; 4] = [Direction::North, Direction::East, Direction::South, Direction::West];

    /// `get3DDataValue()`.
    pub fn data3d(self) -> i32 {
        self as i32
    }

    /// `from3DDataValue(i)` (Java takes the absolute value modulo 6).
    pub fn from_data3d(i: i32) -> Direction {
        Self::ALL[(i.unsigned_abs() % 6) as usize]
    }

    /// The serialized name (`parent`, `facing` property values).
    pub fn name(self) -> &'static str {
        match self {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
        }
    }

    pub fn from_name(name: &str) -> Option<Direction> {
        Self::ALL.into_iter().find(|d| d.name() == name)
    }

    pub fn opposite(self) -> Direction {
        match self {
            Direction::Down => Direction::Up,
            Direction::Up => Direction::Down,
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
            Direction::East => Direction::West,
        }
    }

    pub fn axis(self) -> Axis {
        match self {
            Direction::Down | Direction::Up => Axis::Y,
            Direction::North | Direction::South => Axis::Z,
            Direction::West | Direction::East => Axis::X,
        }
    }

    /// `getAxisDirection() == POSITIVE`.
    pub fn positive(self) -> bool {
        matches!(self, Direction::Up | Direction::South | Direction::East)
    }

    /// The unit step (`getUnitVec3i()`).
    pub fn step(self) -> [i32; 3] {
        pf_core::tree::tree_voxels::STEP[self as usize]
    }

    /// `pos.relative(this)`.
    pub fn relative(self, pos: [i32; 3]) -> [i32; 3] {
        let s = self.step();
        [pos[0] + s[0], pos[1] + s[1], pos[2] + s[2]]
    }

    /// `Rotation.rotate(direction)` by `quarter_turns` clockwise seen from above (0 `NONE`, 1 `CLOCKWISE_90`, 2
    /// `CLOCKWISE_180`, 3 `COUNTERCLOCKWISE_90`); up and down stay.
    pub fn rotate(self, quarter_turns: u8) -> Direction {
        let mut d = self;
        for _ in 0..quarter_turns % 4 {
            d = match d {
                Direction::North => Direction::East,
                Direction::East => Direction::South,
                Direction::South => Direction::West,
                Direction::West => Direction::North,
                v => v,
            };
        }
        d
    }

    /// `Mirror.mirror(direction)`: `LEFT_RIGHT` (`front_back` false) turns north and south, `FRONT_BACK` east and west.
    pub fn mirror(self, front_back: bool) -> Direction {
        match (front_back, self.axis()) {
            (true, Axis::X) | (false, Axis::Z) => self.opposite(),
            _ => self,
        }
    }
}

/// The Java block class behind one of the mod's block ids, for dispatching the game hooks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behavior {
    /// `TrunkBlock` / `RootFlareBlock` ([`trunk`], [`shapes`]).
    Trunk(trunk::TrunkFamily),
    /// `SpeciesLeavesBlock` / `MarcescentLeavesBlock` ([`leaves`]).
    Leaves(pf_core::habitat::Species),
    /// `SpeciesSaplingBlock` ([`sapling`]).
    Sapling(pf_core::habitat::Species),
    /// A `GroundPlant` block ([`plants`]).
    Plant(plants::GroundPlant),
    /// `AnthillBlock` ([`plants`]).
    Anthill,
}

impl Behavior {
    /// The behaviour of a block id, or `None` for a block with only vanilla behaviour (the wood sets' blocks, the
    /// carpets, the rocks, vanilla's blocks).
    pub fn of(name: &str) -> Option<Behavior> {
        if let Some(t) = trunk::TrunkFamily::of(name) {
            return Some(Behavior::Trunk(t));
        }
        if let Some(s) = leaves::leaves_species(name) {
            return Some(Behavior::Leaves(s));
        }
        if let Some(s) = sapling::sapling_species(name) {
            return Some(Behavior::Sapling(s));
        }
        if let Some(p) = plants::GroundPlant::of(name) {
            return Some(Behavior::Plant(p));
        }
        (name == plants::ANTHILL).then_some(Behavior::Anthill)
    }
}

/// An integer property of a state (`None` when it is missing or not a number).
pub fn int_property(k: &BlockKey, name: &str) -> Option<i32> {
    k.property(name).and_then(|v| v.parse().ok())
}

/// A boolean property of a state (`false` when missing, as the default states of these blocks).
pub fn bool_property(k: &BlockKey, name: &str) -> bool {
    k.property(name) == Some("true")
}

/// A direction property of a state.
pub fn direction_property(k: &BlockKey, name: &str) -> Option<Direction> {
    k.property(name).and_then(Direction::from_name)
}

/// The path of one of the mod's blocks (`None` for another namespace).
pub fn own_path(name: &str) -> Option<&str> {
    name.strip_prefix("polishforests:")
}

/// The id of one of the mod's blocks.
pub fn own(path: &str) -> String {
    format!("{NAMESPACE}:{path}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_follow_the_java_order() {
        for (i, d) in Direction::ALL.iter().enumerate() {
            assert_eq!(d.data3d(), i as i32);
            assert_eq!(Direction::from_data3d(i as i32), *d);
            assert_eq!(Direction::from_name(d.name()), Some(*d));
            assert_eq!(d.opposite().opposite(), *d);
            assert_eq!(super::super::trees::direction_name(i as i32), d.name());
        }
        assert_eq!(Direction::North.rotate(1), Direction::East);
        assert_eq!(Direction::West.rotate(3), Direction::South);
        assert_eq!(Direction::Up.rotate(1), Direction::Up);
        assert_eq!(Direction::North.mirror(false), Direction::South);
        assert_eq!(Direction::North.mirror(true), Direction::North);
        assert_eq!(Direction::East.mirror(true), Direction::West);
    }
}
