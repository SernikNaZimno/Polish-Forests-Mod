//! The world as the fauna reads it: a few queries the game side answers ([`FaunaWorld`]) and the facts of a block
//! ([`Block`]); on them the pure checks of Java `Thicket`, `LeaveWater`, `FaunaSpawner.check`, `TreeSpace` and
//! `JaySpace`.

use super::random::FaunaRandom;
use super::Vec3;
use pf_core::habitat::HabitatBiome;

/// The kind of a block where the fauna cares about the block itself (the boar's rooting and wallow).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BlockKind {
    #[default]
    Air,
    GrassBlock,
    Dirt,
    CoarseDirt,
    RootedDirt,
    Mud,
    /// `minecraft:snow` (a snow layer).
    SnowLayer,
    Other,
}

/// The fluid in a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fluid {
    #[default]
    None,
    Water,
    Other,
}

/// How a log lies (`TreeSpace.upright`/`lying`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogOrientation {
    /// A trunk block of the mod whose parent is below, or a vanilla log on the Y axis (or without an axis).
    Upright,
    /// A trunk block of the mod whose parent is to a side, or a vanilla log on a horizontal axis.
    Lying,
    /// A trunk block of the mod whose parent is above.
    Neither,
}

/// A block of `#minecraft:logs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Log {
    /// The radius (px, 1-7) of a trunk block of the mod (`TrunkBlock.RADIUS`), `None` for a vanilla log or wood.
    pub radius_px: Option<u8>,
    pub orientation: LogOrientation,
}

impl Log {
    /// `TreeSpace.half`: the distance (blocks) from the axis to the bark.
    pub fn half(&self) -> f64 {
        self.radius_px.map_or(super::squirrel::VANILLA_LOG_HALF, |r| r as f64 / 16.0)
    }

    /// `TreeSpace.lyingTop`: the height of the top of a lying log above the block's bottom.
    pub fn lying_top(&self) -> f64 {
        self.radius_px.map_or(1.0, |r| 0.5 + r as f64 / 16.0)
    }
}

/// The facts of one block state the fauna reads.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Block {
    pub kind: BlockKind,
    /// In `#polishforests:forest_animals_spawnable_on` (grass, podzol, coarse and rooted dirt, moss, dirt, mossy
    /// podzol, sphagnum, rendzina).
    pub spawnable_on: bool,
    /// In `#minecraft:frogs_spawnable_on` (the frogs of the frog spawner).
    pub frogs_spawnable_on: bool,
    /// In `#minecraft:leaves`.
    pub leaves: bool,
    /// In `#minecraft:saplings`.
    pub sapling: bool,
    /// In `#minecraft:climbable` (a vine, the hop).
    pub climbable: bool,
    /// In `#minecraft:logs`.
    pub log: Option<Log>,
    /// The fluid state of the block.
    pub fluid: Fluid,
    /// The top (0-1, blocks above the block's bottom) of its collision shape; `None` for an empty shape. For a trunk
    /// of the mod, the shape asked with a collision context (`TrunkShapes`).
    pub collision_top: Option<f64>,
    /// `isFaceSturdy(UP)`.
    pub sturdy_top: bool,
    /// `canBeReplaced()` (grass, ferns, herbs, flowers).
    pub replaceable: bool,
}

impl Block {
    pub const AIR: Block = Block {
        kind: BlockKind::Air,
        spawnable_on: false,
        frogs_spawnable_on: false,
        leaves: false,
        sapling: false,
        climbable: false,
        log: None,
        fluid: Fluid::None,
        collision_top: None,
        sturdy_top: false,
        replaceable: true,
    };

    pub fn is_air(&self) -> bool {
        self.kind == BlockKind::Air
    }

    /// `Thicket.undergrowth`: leaves or a sapling.
    pub fn undergrowth(&self) -> bool {
        self.leaves || self.sapling
    }

    pub fn has_fluid(&self) -> bool {
        self.fluid != Fluid::None
    }

    pub fn upright(&self) -> bool {
        self.log.is_some_and(|l| l.orientation == LogOrientation::Upright)
    }

    pub fn lying(&self) -> bool {
        self.log.is_some_and(|l| l.orientation == LogOrientation::Lying)
    }
}

/// An axis-aligned box (Java `AABB`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    /// An entity's box with its feet at a point (`EntityDimensions.makeBoundingBox`, `TreeSpace.box`).
    pub fn at_feet(feet: Vec3, width: f32, height: f32) -> Aabb {
        let h = width as f64 / 2.0;
        Aabb {
            min: Vec3::new(feet.x - h, feet.y, feet.z - h),
            max: Vec3::new(feet.x + h, feet.y + height as f64, feet.z + h),
        }
    }

    /// `AABB.intersects` (strict).
    pub fn intersects(&self, o: &Aabb) -> bool {
        self.min.x < o.max.x
            && self.max.x > o.min.x
            && self.min.y < o.max.y
            && self.max.y > o.min.y
            && self.min.z < o.max.z
            && self.max.z > o.min.z
    }

    /// `AABB.inflate(x, y, z)`.
    pub fn inflate(&self, x: f64, y: f64, z: f64) -> Aabb {
        Aabb { min: self.min.sub(Vec3::new(x, y, z)), max: self.max.add(Vec3::new(x, y, z)) }
    }
}

/// The world queries of the fauna; the game side implements them over its level (or a generation region).
pub trait FaunaWorld {
    /// Whether the chunk of the column is loaded (`hasChunk`/`hasChunkAt`).
    fn loaded(&self, x: i32, z: i32) -> bool;
    /// The first free height above the highest block that blocks motion, leaves left out
    /// (`MOTION_BLOCKING_NO_LEAVES`): the feet height of an animal on the ground.
    fn ground_y(&self, x: i32, z: i32) -> i32;
    /// The same with the leaves (`MOTION_BLOCKING`): the canopy top of the jay.
    fn canopy_y(&self, x: i32, z: i32) -> i32;
    /// The habitat biome of the mod at a position, `None` for a biome that is not one of the mod
    /// (`FaunaHabitat.of`).
    fn biome(&self, x: i32, y: i32, z: i32) -> Option<HabitatBiome>;
    fn block(&self, x: i32, y: i32, z: i32) -> Block;
    /// `getRawBrightness(pos, 0)`: the larger of the block light and the sky light in daylight.
    fn raw_brightness(&self, x: i32, y: i32, z: i32) -> i32;
    /// `containsAnyLiquid(box)`.
    fn box_has_fluid(&self, b: &Aabb) -> bool;
    /// Whether a block collides with the box (`!noCollision(box)`; `TreeSpace.collision != null`, which also counts a
    /// fluid and an unloaded chunk); the leaves skipped with `through_leaves`.
    fn box_blocked(&self, b: &Aabb, through_leaves: bool) -> bool;
    /// `LivingEntity.hasLineOfSight`: no collision shape of a block lies between two eye points (within
    /// [`SIGHT_RANGE`] blocks). The game answers with its own ray cast; this default samples the segment every
    /// [`SIGHT_STEP`] blocks against the blocks' collision tops (a block counts over its whole width).
    fn sight_clear(&self, from: Vec3, to: Vec3) -> bool {
        let way = to.sub(from);
        let length = way.length();
        if length > SIGHT_RANGE {
            return false;
        }
        let n = ((length / SIGHT_STEP).ceil() as i32).max(1);
        (0..=n).all(|k| {
            let p = from.add(way.scale(f64::from(k) / f64::from(n)));
            let [x, y, z] = p.block();
            !self.block(x, y, z).collision_top.is_some_and(|top| p.y - f64::from(y) < top)
        })
    }
}

/// The longest line of sight (blocks; `LivingEntity.hasLineOfSight`).
pub const SIGHT_RANGE: f64 = 128.0;
/// The step (blocks) of the samples of [`FaunaWorld::sight_clear`]'s default.
pub const SIGHT_STEP: f64 = 0.2;

/// `FaunaHabitat.surface`: the habitat biome at the surface of a column (the top of `MOTION_BLOCKING_NO_LEAVES`).
pub fn surface(w: &dyn FaunaWorld, x: i32, z: i32) -> Option<HabitatBiome> {
    w.biome(x, w.ground_y(x, z), z)
}

// ------------------------------------------------------------------ Thicket

/// Side of the square of columns around a place (`Thicket.SIDE`).
pub const THICKET_SIDE: i32 = 5;
/// Layers above the feet counted.
pub const THICKET_HEIGHT: i32 = 3;
/// Least score of a thicket.
pub const THICKET_MIN_SCORE: i32 = 6;
/// Places tried around the animal for a rest.
pub const THICKET_CANDIDATES: i32 = 16;

/// `Thicket.score`: the undergrowth blocks in the 5 × 5 columns around the feet, from the feet up 3 blocks.
pub fn thicket_score(w: &dyn FaunaWorld, feet: [i32; 3]) -> i32 {
    let r = THICKET_SIDE / 2;
    let mut n = 0;
    for dx in -r..=r {
        for dz in -r..=r {
            for dy in 0..THICKET_HEIGHT {
                if w.block(feet[0] + dx, feet[1] + dy, feet[2] + dz).undergrowth() {
                    n += 1;
                }
            }
        }
    }
    n
}

/// `Thicket.standable`: room for the body, firm ground that is no leaf (or a thin block with collision at the feet
/// that it lies on), no fluid.
pub fn standable(w: &dyn FaunaWorld, feet: [i32; 3]) -> bool {
    let [x, y, z] = feet;
    let ground = w.block(x, y - 1, z);
    let at = w.block(x, y, z);
    if ground.leaves || at.has_fluid() || ground.has_fluid() || w.block(x, y + 1, z).collision_top.is_some() {
        return false;
    }
    match at.collision_top {
        Some(top) => !at.leaves && top <= 0.9,
        None => ground.sturdy_top,
    }
}

/// `Thicket.find`: the best thicket among 16 places drawn within `radius` blocks (the ground under the shrubs and
/// crowns), or `None` when none scores at least [`THICKET_MIN_SCORE`].
pub fn thicket_find(w: &dyn FaunaWorld, around: [i32; 3], radius: i32, r: &mut dyn FaunaRandom) -> Option<[i32; 3]> {
    let mut best = None;
    let mut best_score = THICKET_MIN_SCORE - 1;
    for _ in 0..THICKET_CANDIDATES {
        let x = around[0] + r.next_int(2 * radius + 1) - radius;
        let z = around[2] + r.next_int(2 * radius + 1) - radius;
        if !w.loaded(x, z) {
            continue;
        }
        let feet = [x, w.ground_y(x, z), z];
        if (feet[1] - around[1]).abs() > 6 || !standable(w, feet) {
            continue;
        }
        let s = thicket_score(w, feet);
        if s > best_score {
            best = Some(feet);
            best_score = s;
        }
    }
    best
}

// ------------------------------------------------------------------ LeaveWater

/// Radius (blocks) of the search for dry land (`LeaveWater.RADIUS`; 4 blocks up and down).
pub const LEAVE_WATER_RADIUS: i32 = 10;
/// Ticks between two searches of an animal in water.
pub const LEAVE_WATER_COOLDOWN: i32 = 40;

/// `LeaveWater.dry`: no fluid at the feet, above or below, room for the body, a sturdy top below.
pub fn dry(w: &dyn FaunaWorld, p: [i32; 3]) -> bool {
    let [x, y, z] = p;
    let below = w.block(x, y - 1, z);
    let at = w.block(x, y, z);
    let above = w.block(x, y + 1, z);
    !at.has_fluid()
        && !below.has_fluid()
        && !above.has_fluid()
        && at.collision_top.is_none()
        && above.collision_top.is_none()
        && below.sturdy_top
}

/// `LeaveWater.start`: the nearest dry place (Manhattan distance, at most 10 blocks sideways and 4 up or down) that is
/// not in the animal's own column, as the walk target of an animal in water (not while it flees). Among places of one
/// distance the order is x, then y, then z ascending (Java's `withinClippedManhattan` order of ties is not kept).
pub fn leave_water_target(w: &dyn FaunaWorld, at: [i32; 3]) -> Option<[i32; 3]> {
    let (rx, ry, rz) = (LEAVE_WATER_RADIUS, 4, LEAVE_WATER_RADIUS);
    for d in 0..=(rx + ry + rz) {
        for dx in -rx..=rx {
            for dy in -ry..=ry {
                let rest = d - dx.abs() - dy.abs();
                if rest < 0 || rest > rz {
                    continue;
                }
                let dzs: &[i32] = if rest == 0 { &[0] } else { &[-rest, rest] };
                for &dz in dzs {
                    let p = [at[0] + dx, at[1] + dy, at[2] + dz];
                    if (dx != 0 || dz != 0) && dry(w, p) {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}
