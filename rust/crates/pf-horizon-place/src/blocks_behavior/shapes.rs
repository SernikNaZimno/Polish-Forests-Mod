//! Block shapes as lists of boxes in 1/16 block (`Block.box` units): the thin trunks (Java `TrunkShapes`,
//! `TrunkBlock.shape`), the root flares (`RootFlareBlock`, `FlareProfile`) and the fixed shapes of the plants, the
//! climber and the anthill. A shape is the union of its boxes (Java joins and optimizes them into one `VoxelShape`;
//! the boxes here are the parts before the join, so they may overlap).
//!
//! **Trunks** (step P1). In a world (`level instanceof Level`) the outline and collision of a trunk follow its drawing:
//! the core and its own half arm towards the parent, plus the half arm of each child (a face neighbour that is a
//! `TrunkBlock` with its parent on this block and that draws an arm), [`trunk_outline`] / [`trunk_collision`]; a
//! lying twig of radius 1 does not collide. Elsewhere (vanilla's state cache with an empty getter: light, occlusion,
//! face support, heightmaps; world generation in chunk regions) and for the support shape everywhere, the shape is
//! the prism through the block along the parent axis ([`static_shape`]). Root flares keep their fin or prism in a
//! world too. A shape is a pure function of a 24-bit key ([`trunk_key`]); Java keeps the built shapes in a
//! direct-mapped table of 8192 entries (`CACHE_SIZE`), a hook may cache [`TrunkShape::of_key`] the same way.

use super::super::blocks::BlockKey;
use super::trunk::{TrunkFamily, TrunkState, MAX_RADIUS, MIN_RADIUS};
use super::{Axis, Direction};

/// A box `[x0, y0, z0, x1, y1, z1]` in 1/16 block.
pub type PxBox = [f64; 6];

/// `Block.box`; `None` for an empty box (vanilla's `Shapes.box` gives `Shapes.empty()` when a side is shorter than
/// 1e-7 block).
fn px(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> Option<PxBox> {
    let e = 1.0e-7 * 16.0;
    (x1 - x0 >= e && y1 - y0 >= e && z1 - z0 >= e).then_some([x0, y0, z0, x1, y1, z1])
}

/// `Block.column(size, minY, maxY)`: a box of `size` around the centre in x and z.
pub fn column(size: f64, min_y: f64, max_y: f64) -> Vec<PxBox> {
    px(8.0 - size / 2.0, min_y, 8.0 - size / 2.0, 8.0 + size / 2.0, max_y, 8.0 + size / 2.0).into_iter().collect()
}

/// The boxes moved by an offset in blocks (`VoxelShape.move(state.getOffset(pos))`).
pub fn moved(boxes: &[PxBox], offset: [f64; 3]) -> Vec<PxBox> {
    let o = offset.map(|v| v * 16.0);
    boxes.iter().map(|b| [b[0] + o[0], b[1] + o[1], b[2] + o[2], b[3] + o[0], b[4] + o[1], b[5] + o[2]]).collect()
}

/// `Mth.getSeed(x, y, z)`.
pub fn position_seed(x: i32, y: i32, z: i32) -> i64 {
    let mut seed = (x.wrapping_mul(3_129_871) as i64) ^ (z as i64).wrapping_mul(116_129_781) ^ y as i64;
    seed = seed.wrapping_mul(seed).wrapping_mul(42_317_861).wrapping_add(seed.wrapping_mul(11));
    seed >> 16
}

/// Vanilla's `BlockBehaviour.OffsetType.XZ` with the default largest offset 0.25 (blocks): the random shift of the
/// herbs, the tall herbs and the bracken (`offsetType(XZ)` in `ModBlocks`). Both halves of a double plant shift alike
/// (the seed ignores y).
pub fn xz_offset(x: i32, z: i32) -> [f64; 3] {
    let l = position_seed(x, 0, z);
    let max = 0.25f32 as f64;
    let d = (((l & 15) as f32 / 15.0f32) as f64 - 0.5) * 0.5;
    let e = ((((l >> 8) & 15) as f32 / 15.0f32) as f64 - 0.5) * 0.5;
    [d.clamp(-max, max), 0.0, e.clamp(-max, max)]
}

// ---------------------------------------------------------------------------------------------------------- trunks

/// `TrunkBlock.shape(parent, radius)`: the prism of the radius through the whole block along the parent axis (north
/// and south give the same box). The support shape of every trunk, and its outline and collision outside a world.
pub fn prism(parent: Direction, radius: i32) -> PxBox {
    let r = radius as f64;
    let (lo, hi) = (8.0 - r, 8.0 + r);
    match parent.axis() {
        Axis::X => [0.0, lo, lo, 16.0, hi, hi],
        Axis::Y => [lo, 0.0, lo, hi, 16.0, hi],
        Axis::Z => [lo, lo, 0.0, hi, hi, 16.0],
    }
}

/// `TrunkShapes.part(d, radius, past)`: a box of the radius around the axis of `d` from the face of the block on side
/// `d` to `past` px beyond the centre (0: a child's half arm; the radius: the own half arm with the core).
pub fn part(d: Direction, radius: i32, past: i32) -> PxBox {
    let r = radius as f64;
    let mut lo = [8.0 - r; 3];
    let mut hi = [8.0 + r; 3];
    let a = d.axis().index();
    if d.positive() {
        lo[a] = 8.0 - past as f64;
        hi[a] = 16.0;
    } else {
        lo[a] = 0.0;
        hi[a] = 8.0 + past as f64;
    }
    [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]]
}

/// `TrunkShapes.collides`: every part collides but the twigs of radius 1 that are not upright (P1-h).
pub fn collides(d: Direction, radius: i32) -> bool {
    radius > MIN_RADIUS || d.axis() == Axis::Y
}

/// `TrunkShapes.key(radius, parent, children)`: radius − 1 (bits 0–2), the parent's 3D data value (bits 3–5) and for
/// each side d other than the parent the radius of its child, clamped to 0–7 (3 bits from bit 6 + 3·d).
pub fn trunk_key(radius: i32, parent: Direction, children: [i32; 6]) -> u32 {
    let mut key = (radius - 1) as u32 | (parent.data3d() as u32) << 3;
    for d in Direction::ALL {
        if d != parent {
            key |= (children[d.data3d() as usize].clamp(0, MAX_RADIUS) as u32) << (6 + 3 * d.data3d());
        }
    }
    key
}

/// The radius of the arm the neighbour on side `d` draws into this block (`TrunkShapes.key(state, level, pos)`): a
/// `TrunkBlock` whose parent is this block (`parent == d.opposite()`) and that draws an arm; else 0.
pub fn child_radius(neighbor: &BlockKey, d: Direction) -> i32 {
    match TrunkState::of(neighbor) {
        Some(t) if t.parent == d.opposite() && t.draws_arm() => t.radius,
        _ => 0,
    }
}

/// `TrunkShapes.key(state, level, pos)`: the key of a trunk in a world. `neighbor(d)` is the block on side `d`, or
/// `None` when it lies in a chunk that is not loaded (it counts as no child); the parent's side is not asked.
pub fn live_key<E>(t: &TrunkState, mut neighbor: impl FnMut(Direction) -> Result<Option<BlockKey>, E>) -> Result<u32, E> {
    let mut children = [0; 6];
    for d in Direction::ALL {
        if d == t.parent {
            continue;
        }
        if let Some(n) = neighbor(d)? {
            children[d.data3d() as usize] = child_radius(&n, d);
        }
    }
    Ok(trunk_key(t.radius, t.parent, children))
}

/// The outline and collision of a key (`TrunkShapes.build`).
#[derive(Clone, Debug, PartialEq)]
pub struct TrunkShape {
    pub outline: Vec<PxBox>,
    pub collision: Vec<PxBox>,
}

impl TrunkShape {
    /// `TrunkShapes.build(key)`: the own part (core and half arm to the parent), then each child's half arm in the
    /// order of the directions.
    pub fn of_key(key: u32) -> TrunkShape {
        let radius = (key & 7) as i32 + 1;
        let parent = Direction::from_data3d((key >> 3 & 7) as i32);
        let mut outline = Vec::with_capacity(7);
        let mut collision = Vec::with_capacity(7);
        let own = part(parent, radius, radius);
        outline.push(own);
        if collides(parent, radius) {
            collision.push(own);
        }
        for d in Direction::ALL {
            let r = (key >> (6 + 3 * d.data3d()) & 7) as i32;
            if r == 0 {
                continue;
            }
            let arm = part(d, r, 0);
            outline.push(arm);
            if collides(d, r) {
                collision.push(arm);
            }
        }
        TrunkShape { outline, collision }
    }
}

/// `TrunkBlock.shapeOf(parent, radius)`: the prism of a trunk, the fin or prism of a root flare
/// ([`flare_shape`]). The support shape of every `TrunkBlock` (`getBlockSupportShape`), and its outline and collision
/// outside a world and for the root flares.
pub fn static_shape(t: &TrunkState) -> Vec<PxBox> {
    match t.family {
        TrunkFamily::Flare(f) => flare_shape(f.flat(), t.parent, t.radius),
        _ => vec![prism(t.parent, t.radius)],
    }
}

/// `TrunkBlock.getShape` in a world (`level instanceof Level`): the drawn trunk with its children for a trunk with a
/// live shape, the static shape for a root flare. The neighbours as in [`live_key`].
pub fn trunk_outline<E>(t: &TrunkState, neighbor: impl FnMut(Direction) -> Result<Option<BlockKey>, E>) -> Result<Vec<PxBox>, E> {
    if !t.family.live_shape() {
        return Ok(static_shape(t));
    }
    Ok(TrunkShape::of_key(live_key(t, neighbor)?).outline)
}

/// `TrunkBlock.getCollisionShape` in a world: as [`trunk_outline`] without the lying twigs of radius 1.
pub fn trunk_collision<E>(t: &TrunkState, neighbor: impl FnMut(Direction) -> Result<Option<BlockKey>, E>) -> Result<Vec<PxBox>, E> {
    if !t.family.live_shape() {
        return Ok(static_shape(t));
    }
    Ok(TrunkShape::of_key(live_key(t, neighbor)?).collision)
}

// ----------------------------------------------------------------------------------------------------- root flares

/// `FlareProfile.MAX_STAGE`.
pub const FLARE_MAX_STAGE: i32 = MAX_RADIUS;
/// `FlareProfile.FOOT_SHARE`: the share of the fin's height the foot reaches.
pub const FOOT_SHARE: f64 = 0.4;
const RIDGE: [f64; 8] = [0.0, 5.0, 10.0, 13.0, 15.0, 16.0, 16.0, 16.0];
const FLAT: [f64; 8] = [0.0, 2.0, 3.0, 4.0, 5.0, 6.0, 6.0, 6.0];
const RIDGE_FIN: [f64; 8] = [0.0, 2.0, 2.5, 3.0, 3.5, 4.0, 4.0, 4.0];
const RIDGE_FOOT: [f64; 8] = [0.0, 4.0, 5.0, 6.0, 6.5, 7.0, 7.0, 7.0];
const FLAT_FOOT: [f64; 8] = [0.0, 3.0, 3.5, 4.0, 4.5, 5.0, 5.0, 5.0];

/// `FlareProfile.height`: the top of a flare at the far side of a block of stage s (s 0: the ground), px.
pub fn flare_height(flat: bool, stage: i32) -> f64 {
    (if flat { FLAT } else { RIDGE })[stage.clamp(0, FLARE_MAX_STAGE) as usize]
}

/// `FlareProfile.heightAt`: the top of a flare of stage s at z px from the parent's side of the block, linear.
pub fn flare_height_at(flat: bool, stage: i32, z: f64) -> f64 {
    let h0 = flare_height(flat, stage);
    let h1 = flare_height(flat, stage - 1);
    h0 + (h1 - h0) * z / 16.0
}

/// `FlareProfile.finWidth` (a flat flare is its foot alone).
pub fn fin_width(flat: bool, stage: i32) -> f64 {
    (if flat { FLAT_FOOT } else { RIDGE_FIN })[stage.clamp(1, FLARE_MAX_STAGE) as usize]
}

/// `FlareProfile.footWidth`.
pub fn foot_width(flat: bool, stage: i32) -> f64 {
    (if flat { FLAT_FOOT } else { RIDGE_FOOT })[stage.clamp(1, FLARE_MAX_STAGE) as usize]
}

/// `RootFlareBlock.box`: a box given in the frame of a parent to the north (z 0 = the parent's side), turned to the
/// parent `d`. Arguments in the Java order `x0, y0, x1, y1, z0, z1`.
#[allow(clippy::too_many_arguments)]
fn turned(d: Direction, x0: f64, y0: f64, x1: f64, y1: f64, z0: f64, z1: f64) -> Option<PxBox> {
    match d {
        Direction::South => px(16.0 - x1, y0, 16.0 - z1, 16.0 - x0, y1, 16.0 - z0),
        Direction::East => px(16.0 - z1, y0, x0, 16.0 - z0, y1, x1),
        Direction::West => px(z0, y0, 16.0 - x1, z1, y1, 16.0 - x0),
        _ => px(x0, y0, z0, x1, y1, z1),
    }
}

/// `RootFlareBlock.lyingShape`: the foot over the whole block and (not flat) the fin in two halves, their heights at
/// the parent's end of each half, turned to the horizontal parent `d`.
pub fn lying_shape(flat: bool, d: Direction, stage: i32) -> Vec<PxBox> {
    let fin = fin_width(flat, stage);
    let foot = foot_width(flat, stage);
    let high = flare_height(flat, stage);
    let share = if flat { 1.0 } else { FOOT_SHARE };
    let foot_high = (share * high).max(1.0);
    let mut out: Vec<PxBox> = turned(d, 8.0 - foot / 2.0, 0.0, 8.0 + foot / 2.0, foot_high, 0.0, 16.0).into_iter().collect();
    if !flat {
        out.extend(turned(d, 8.0 - fin / 2.0, 0.0, 8.0 + fin / 2.0, high, 0.0, 8.0));
        out.extend(turned(d, 8.0 - fin / 2.0, 0.0, 8.0 + fin / 2.0, flare_height_at(false, stage, 8.0).max(1.0), 8.0, 16.0));
    }
    out
}

/// `RootFlareBlock.flareShape`: the fin for a horizontal parent, else a thin trunk's prism (the stage as radius).
pub fn flare_shape(flat: bool, parent: Direction, stage: i32) -> Vec<PxBox> {
    if parent.axis() == Axis::Y { vec![prism(parent, stage)] } else { lying_shape(flat, parent, stage) }
}

// ---------------------------------------------------------------------------------------------------------- plants

/// `SeasonalHerbBlock.SHAPE`: as vanilla's short grass, 12 px wide and 13 px high (moved by [`xz_offset`]).
pub fn herb() -> Vec<PxBox> {
    column(12.0, 0.0, 13.0)
}

/// `SeasonalTallHerbBlock.LOWER` / `UPPER`: 14 px wide, the whole lower block, 14 px of the upper (moved by
/// [`xz_offset`]).
pub fn tall_herb(upper: bool) -> Vec<PxBox> {
    if upper { column(14.0, 0.0, 14.0) } else { column(14.0, 0.0, 16.0) }
}

/// `BerryShrubBlock.SHAPE`: the outline of a low shrub (no collision).
pub fn berry_shrub() -> Vec<PxBox> {
    column(14.0, 0.0, 9.0)
}

/// `ClimberBlock.SHAPES`: a plane of 1 px on the face towards the support (`Shapes.rotateAll(Block.boxZ(16, 0, 1))`;
/// no collision). `facing` is horizontal (the property has no vertical values; they give the north plane).
pub fn climber(facing: Direction) -> Vec<PxBox> {
    let b = match facing {
        Direction::South => [0.0, 0.0, 15.0, 16.0, 16.0, 16.0],
        Direction::East => [15.0, 0.0, 0.0, 16.0, 16.0, 16.0],
        Direction::West => [0.0, 0.0, 0.0, 1.0, 16.0, 16.0],
        _ => [0.0, 0.0, 0.0, 16.0, 16.0, 1.0],
    };
    vec![b]
}

/// `AnthillBlock.SHAPES[layers]`: 2 px per layer (outline, collision, support and visual shape alike; layers 0 is
/// empty, 8 a full block).
pub fn anthill(layers: i32) -> Vec<PxBox> {
    column(16.0, 0.0, (layers.clamp(0, 8) * 2) as f64)
}

/// `FloorCulling.MOSS_LAYER`: the occlusion shape of a plant with the mossy underside, as vanilla's carpet.
pub fn moss_layer() -> Vec<PxBox> {
    vec![[0.0, 0.0, 0.0, 16.0, 1.0, 16.0]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tip_ends_its_radius_past_the_centre() {
        let s = TrunkShape::of_key(trunk_key(3, Direction::Down, [0; 6]));
        assert_eq!(s.outline, vec![[5.0, 0.0, 5.0, 11.0, 11.0, 11.0]]);
        assert_eq!(s.collision, s.outline);
        let twig = TrunkShape::of_key(trunk_key(1, Direction::East, [0; 6]));
        assert_eq!(twig.outline, vec![[7.0, 7.0, 7.0, 16.0, 9.0, 9.0]]);
        assert!(twig.collision.is_empty(), "a lying twig does not collide");
    }

    #[test]
    fn flare_profile() {
        assert_eq!(flare_height_at(false, 2, 8.0), 7.5);
        assert_eq!(lying_shape(true, Direction::North, 3), vec![[6.0, 0.0, 0.0, 10.0, 4.0, 16.0]]);
        let fin = lying_shape(false, Direction::North, 2);
        assert_eq!(fin, vec![[5.5, 0.0, 0.0, 10.5, 4.0, 16.0], [6.75, 0.0, 0.0, 9.25, 10.0, 8.0], [6.75, 0.0, 8.0, 9.25, 7.5, 16.0]]);
        assert_eq!(lying_shape(false, Direction::South, 2)[1], [6.75, 0.0, 8.0, 9.25, 10.0, 16.0]);
        assert_eq!(lying_shape(false, Direction::East, 2)[1], [8.0, 0.0, 6.75, 16.0, 10.0, 9.25]);
        assert_eq!(lying_shape(false, Direction::West, 2)[1], [0.0, 0.0, 6.75, 8.0, 10.0, 9.25]);
    }

    #[test]
    fn offsets_stay_within_a_quarter_block() {
        for (x, z) in [(0, 0), (1, 0), (-17, 33), (123_456, -987_654)] {
            let o = xz_offset(x, z);
            assert!(o[0].abs() <= 0.25 && o[2].abs() <= 0.25 && o[1] == 0.0);
        }
        assert_eq!(position_seed(0, 0, 0), 0);
    }
}
