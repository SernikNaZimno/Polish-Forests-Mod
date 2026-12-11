//! The herb layer and the small blocks of the forest floor (Java `GroundPlant`, `GroundCoverBlock`,
//! `SeasonalPlantBlock`, `SeasonalHerbBlock`, `SeasonalTallHerbBlock`, `BerryShrubBlock`, `ClimberBlock`,
//! `AnthillBlock`, `FloorCulling`).
//!
//! The plant table (`GroundPlant`, `GroundPlant.Kind`), the season and the bilberry's season rules are the season
//! module's ([`season::ground`](super::super::season::ground): `GroundPlant`, `withdrawn`, `fruiting`, `fertile`;
//! [`season::fruit`](super::super::season::fruit): `berry_random_tick`, `berry_bonemeal_valid`;
//! [`season::calendar::ants_active`](super::super::season::calendar::ants_active)); the rules here take the season as
//! a boolean (`withdrawn`, `fruiting`, `active`) the hook gets from there. The survival of the plants on their ground
//! is [`plant_blocks::can_survive`](super::super::plant_blocks::can_survive). None of the ground plants collides
//! (`noCollision()` or an empty collision shape). Random draws take the season module's
//! [`GameRandom`](super::super::season::random::GameRandom) (the level's random source).

use super::super::blocks::{shape, BlockKey};
use super::super::decoration::{tags, ObjectWorld};
use super::super::plant_blocks;
use super::super::season::random::GameRandom;
use super::shapes::{self, PxBox};
use super::trunk::TrunkState;
use super::{bool_property, direction_property, int_property, Direction};

pub use super::super::season::ground::{GroundPlant, Kind};

// ---------------------------------------------------------------------------------------------------- GroundPlant

/// The block id of a ground plant (`polishforests:<id>`).
pub fn block(plant: GroundPlant) -> String {
    format!("polishforests:{}", plant.id())
}

/// `GroundPlant.oneBlockForm()`: the one-block form of a tall herb under leaves or a log (the nettle, the yellow iris);
/// the plant itself otherwise (the same plants as `phases()`).
pub fn one_block_form(plant: GroundPlant) -> GroundPlant {
    plant.phases()
}

/// `GroundPlant.doubleHigh()`: a double plant of two halves (the bracken, the tall herbs).
pub fn double_high(plant: GroundPlant) -> bool {
    matches!(plant.kind(), Kind::TALL | Kind::TALL_HERB)
}

/// `GroundPlant.mossy()`: the block has the mossy underside (PW-7: the dwarf shrubs and the litters).
pub fn mossy(plant: GroundPlant) -> bool {
    matches!(plant.kind(), Kind::BERRY_SHRUB | Kind::COVER)
}

/// Whether the plant's outline and replaceability follow the season (`withdrawn`, rule R12): `SeasonalPlantBlock`,
/// `SeasonalHerbBlock`, `ClimberBlock`, `SeasonalTallHerbBlock`.
pub fn seasonal(plant: GroundPlant) -> bool {
    matches!(plant.kind(), Kind::SEASONAL | Kind::HERB | Kind::CLIMBER | Kind::TALL_HERB)
}

/// `offsetType(XZ)` in `ModBlocks`: the herbs, the tall herbs and the bracken shift by [`shapes::xz_offset`].
pub fn offset(plant: GroundPlant) -> bool {
    matches!(plant.kind(), Kind::TALL | Kind::HERB | Kind::TALL_HERB)
}

/// A shape answer: empty, the given boxes, or the shape of the vanilla family the block extends (flower bed, leaf
/// litter, double plant), which the hook takes from Horizon's own block of that family.
#[derive(Clone, Debug, PartialEq)]
pub enum PlantShape {
    Empty,
    Boxes(Vec<PxBox>),
    Vanilla,
}

/// The outline (`getShape`) of a ground plant at (x, z): empty while the plant has withdrawn (`withdrawn` from the
/// season module; false outside a level: generation, meshing), else its own shape moved by its offset, or the
/// vanilla family's.
pub fn outline(plant: GroundPlant, state: &BlockKey, x: i32, z: i32, withdrawn: bool) -> PlantShape {
    if seasonal(plant) && withdrawn {
        return PlantShape::Empty;
    }
    let moved = |b: Vec<PxBox>| PlantShape::Boxes(shapes::moved(&b, shapes::xz_offset(x, z)));
    match plant.kind() {
        Kind::BERRY_SHRUB => PlantShape::Boxes(shapes::berry_shrub()),
        Kind::HERB => moved(shapes::herb()),
        Kind::TALL_HERB => moved(shapes::tall_herb(state.property("half") == Some("upper"))),
        Kind::CLIMBER => PlantShape::Boxes(shapes::climber(direction_property(state, "facing").unwrap_or(Direction::North))),
        Kind::SEASONAL | Kind::COVER | Kind::TALL => PlantShape::Vanilla,
    }
}

/// The occlusion shape (`getOcclusionShape`): the moss layer of a mossy berry shrub or litter while the floor culling
/// is on ([`plant_occlusion`]); nothing for the others (no collision, so no occlusion).
pub fn occlusion(plant: GroundPlant, state: &BlockKey, culling: bool) -> Vec<PxBox> {
    if mossy(plant) { plant_occlusion(bool_property(state, "mossy"), culling) } else { Vec::new() }
}

/// `canBeReplaced`: a withdrawn seasonal plant is replaced by any block placed there (rule R12), else the vanilla
/// answer (`vanilla`: the `replaceable()` property, the flower bed's and the leaf litter's own rules).
pub fn replaceable(plant: GroundPlant, withdrawn: bool, vanilla: bool) -> bool {
    seasonal(plant) && withdrawn || vanilla
}

// ------------------------------------------------------------------------------------------------------ tall herbs

/// `SeasonalTallHerbBlock.woodOver`: leaves or a log in the place of the upper half make the herb one block.
pub fn wood_over<W: ObjectWorld>(w: &mut W, above: [i32; 3]) -> Result<bool, W::Error> {
    Ok(w.is(above, tags::LEAVES)? || w.is(above, tags::LOGS)?)
}

/// `SeasonalTallHerbBlock.updateShape` (neighbour above) and `neighborChanged` (step PD1): the lower half of a tall herb
/// under wood turns into its one-block form, or air if that cannot stand there (no drop); `None` when nothing turns
/// (then vanilla's double plant rules apply). `updateShape` returns the state, `neighborChanged` sets it with
/// `UPDATE_ALL` on the server.
pub fn tall_herb_turn<W: ObjectWorld>(w: &mut W, pos: [i32; 3], state: &BlockKey) -> Result<Option<BlockKey>, W::Error> {
    let Some(one) = plant_blocks::one_block_form(&state.name) else {
        return Ok(None);
    };
    if state.property("half") == Some("upper") || !wood_over(w, Direction::Up.relative(pos))? {
        return Ok(None);
    }
    let stands = plant_blocks::can_survive(w, pos, &one)?.unwrap_or(false);
    Ok(Some(if stands { one } else { BlockKey::of("minecraft:air") }))
}

// ----------------------------------------------------------------------------------------------------- berry shrub

/// The fruit item (`ModBlocks.BILBERRIES`).
pub const BILBERRIES: &str = "polishforests:bilberries";
/// The picking sound (`SoundEvents.SWEET_BERRY_BUSH_PICK_BERRIES`, source `BLOCKS`, volume 1).
pub const PICK_SOUND: &str = "minecraft:block.sweet_berry_bush.pick_berries";
/// `Block.UPDATE_CLIENTS`: the flags of the berry changes.
pub const UPDATE_CLIENTS: i32 = 2;

/// What a use of an item on a berry shrub does (`BerryShrubBlock.useItemOn`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BerryItemUse {
    /// Bone meal on a shrub without fruit: `PASS`, so the bone meal's own use runs (valid in the fruiting season,
    /// `season::fruit::berry_bonemeal_valid`; it ripens the fruit, [`berry_bonemeal`]).
    Pass,
    /// Anything else: vanilla's `TRY_WITH_EMPTY_HAND`, so [`berry_pick`] runs (fruit is picked with any item).
    TryWithEmptyHand,
}

pub fn berry_item_use(state: &BlockKey, bone_meal: bool) -> BerryItemUse {
    if !bool_property(state, "berries") && bone_meal { BerryItemUse::Pass } else { BerryItemUse::TryWithEmptyHand }
}

/// The picking of the fruit on the server: pop `count` fruit, play [`PICK_SOUND`] at `pitch`, set `state` with
/// [`UPDATE_CLIENTS`], send the `BLOCK_CHANGE` game event.
#[derive(Clone, Debug, PartialEq)]
pub struct BerryPick {
    pub state: BlockKey,
    pub count: i32,
    pub pitch: f32,
}

/// `BerryShrubBlock.useWithoutItem`: without fruit `None` (vanilla's `PASS`); with fruit `SUCCESS` on both sides, and
/// on the server 1–2 fruit (`1 + nextInt(2)`) and the pitch `0.8 + nextFloat() * 0.4`, in that order. The client
/// passes no random (`None`) and gets a pick with no edit to make.
pub fn berry_pick<R: GameRandom>(state: &BlockKey, random: Option<&mut R>) -> Option<Option<BerryPick>> {
    if !bool_property(state, "berries") {
        return None;
    }
    Some(random.map(|r| {
        let count = 1 + r.next_int(2);
        let pitch = 0.8f32 + r.next_float() * 0.4f32;
        BerryPick { state: state.clone().with("berries", false), count, pitch }
    }))
}

/// `BerryShrubBlock.performBonemeal`: the fruit ripens (set with [`UPDATE_CLIENTS`]).
pub fn berry_bonemeal(state: &BlockKey) -> BlockKey {
    state.clone().with("berries", true)
}

// --------------------------------------------------------------------------------------------------------- climber

/// `ClimberBlock.MIN_TRUNK_RADIUS`: the least radius of a thin trunk that holds a climber.
pub const MIN_TRUNK_RADIUS: i32 = 5;

/// `ClimberBlock.support`: a thin trunk (any `TrunkBlock`) of radius at least 5, a log or leaves.
pub fn support<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<bool, W::Error> {
    if let Some(t) = TrunkState::of(&*w.block(pos)?) {
        return Ok(t.radius >= MIN_TRUNK_RADIUS);
    }
    Ok(w.is(pos, tags::LOGS)? || w.is(pos, tags::LEAVES)?)
}

/// `ClimberBlock.canSurvive`: its support on the side it faces.
pub fn climber_survives<W: ObjectWorld>(w: &mut W, pos: [i32; 3], state: &BlockKey) -> Result<bool, W::Error> {
    let facing = direction_property(state, "facing").unwrap_or(Direction::North);
    support(w, facing.relative(pos))
}

/// `ClimberBlock.updateShape`: air when the support on the facing side goes (`None`: no change of its own).
pub fn climber_update<W: ObjectWorld>(w: &mut W, pos: [i32; 3], state: &BlockKey, direction: Direction) -> Result<Option<BlockKey>, W::Error> {
    let facing = direction_property(state, "facing").unwrap_or(Direction::North);
    if direction == facing && !support(w, facing.relative(pos))? {
        return Ok(Some(BlockKey::of("minecraft:air")));
    }
    Ok(None)
}

/// `ClimberBlock.getStateForPlacement`: the first horizontal direction of `looking` (the context's nearest looking
/// directions) whose block holds the climber; `None` when none does.
pub fn climber_placement<W: ObjectWorld>(w: &mut W, name: &str, pos: [i32; 3], looking: &[Direction]) -> Result<Option<BlockKey>, W::Error> {
    for &d in looking {
        if d.axis() != super::Axis::Y && support(w, d.relative(pos))? {
            return Ok(Some(BlockKey::of(name).with("facing", d.name())));
        }
    }
    Ok(None)
}

/// `ClimberBlock.rotate` / `mirror`.
pub fn climber_transformed(state: &BlockKey, quarter_turns: u8, mirror: Option<bool>) -> BlockKey {
    let Some(f) = direction_property(state, "facing") else {
        return state.clone();
    };
    let mut d = f.rotate(quarter_turns);
    if let Some(front_back) = mirror {
        d = d.mirror(front_back);
    }
    state.clone().with("facing", d.name())
}

// --------------------------------------------------------------------------------------------------------- anthill

/// The anthill block id.
pub const ANTHILL: &str = "polishforests:anthill";
/// `AnthillBlock.MAX_LAYERS`.
pub const MAX_LAYERS: i32 = 8;
/// `AnthillBlock.PATHFINDABLE_BELOW`: a mob walks over fewer layers (as over snow).
pub const PATHFINDABLE_BELOW: i32 = 5;
/// The ant particle (`ModParticles.ant()`).
pub const ANT_PARTICLE: &str = "polishforests:ant";

fn layers(state: &BlockKey) -> i32 {
    int_property(state, "layers").unwrap_or(MAX_LAYERS)
}

/// `AnthillBlock.isPathfindable`: by land over fewer than [`PATHFINDABLE_BELOW`] layers.
pub fn anthill_pathfindable(state: &BlockKey, land: bool) -> bool {
    land && layers(state) < PATHFINDABLE_BELOW
}

/// `AnthillBlock.canSurvive`: on a full anthill block, or on a block whose collision shape has a full top face
/// (approximated by [`shape::sturdy_up`]; the hook may ask Horizon's collision shape instead).
pub fn anthill_survives<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<bool, W::Error> {
    let below = w.block(Direction::Down.relative(pos))?;
    if below.is(ANTHILL) {
        return Ok(layers(&below) == MAX_LAYERS);
    }
    Ok(shape::sturdy_up(&below))
}

/// `AnthillBlock.updateShape`: air when it cannot survive (`None`: no change of its own).
pub fn anthill_update<W: ObjectWorld>(w: &mut W, pos: [i32; 3]) -> Result<Option<BlockKey>, W::Error> {
    Ok((!anthill_survives(w, pos)?).then(|| BlockKey::of("minecraft:air")))
}

/// `AnthillBlock.canBeReplaced`: by another anthill item while below 8 layers, from above or not replacing the
/// clicked block (`replacing_clicked`: `context.replacingClickedOnBlock()`; `clicked_face_up`: the clicked face is
/// the top).
pub fn anthill_replaceable(state: &BlockKey, holding_anthill: bool, replacing_clicked: bool, clicked_face_up: bool) -> bool {
    if !holding_anthill || layers(state) >= MAX_LAYERS {
        return false;
    }
    !replacing_clicked || clicked_face_up
}

/// `AnthillBlock.getStateForPlacement`: one layer more on an anthill there (at most 8), else one layer.
pub fn anthill_placement(here: &BlockKey) -> BlockKey {
    if here.is(ANTHILL) {
        return here.clone().with("layers", (layers(here) + 1).min(MAX_LAYERS));
    }
    BlockKey::of(ANTHILL).with("layers", 1)
}

/// `AnthillBlock.animateTick` (client): the ant particles of the top block of a column, by day (`bright`:
/// `isBrightOutside`), without rain above, in the ants' season (`active`: `season::calendar::ants_active` of the
/// level's sub-season); `nextInt(3) == 0` (drawn unless an anthill is
/// above), then `1 + nextInt(2)` ants, each at `0.1 + 0.8 · nextDouble()` in x then z, on the top of the layers.
/// Returns the particle positions (no motion).
#[allow(clippy::too_many_arguments)]
pub fn ants(
    pos: [i32; 3],
    state: &BlockKey,
    anthill_above: bool,
    bright: bool,
    raining_above: bool,
    active: bool,
    random: &mut impl GameRandom,
) -> Vec<[f64; 3]> {
    if anthill_above || random.next_int(3) != 0 || !bright || raining_above || !active {
        return Vec::new();
    }
    let top = pos[1] as f64 + (layers(state) * 2) as f64 / 16.0 + 0.02;
    let n = 1 + random.next_int(2);
    (0..n)
        .map(|_| {
            let x = pos[0] as f64 + 0.1 + 0.8 * random.next_double();
            let z = pos[2] as f64 + 0.1 + 0.8 * random.next_double();
            [x, top, z]
        })
        .collect()
}

// --------------------------------------------------------------------------------------------------- floor culling

/// `FloorCulling.PROPERTY`: `-Dpolishforests.floorCulling=off` turns the culling off (the hook reads its own switch).
pub const FLOOR_CULLING_PROPERTY: &str = "polishforests.floorCulling";

/// `FloorCulling.plantOcclusion`: the moss layer when the plant has one and the culling is on, else nothing.
pub fn plant_occlusion(mossy: bool, culling: bool) -> Vec<PxBox> {
    if culling && mossy { shapes::moss_layer() } else { Vec::new() }
}

/// `FloorCulling.Neighbor`: what a neighbour of a root block is for its visibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Neighbor {
    /// An opaque full block.
    Solid,
    /// Another root block.
    Root,
    /// Anything else.
    Open,
}

const SIX: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

/// `FloorCulling.hiddenRoot`: a root block no camera can see: each of its six neighbours solid, or a root with no open
/// neighbour of its own (offsets up to 2 blocks). Always false with the culling off.
pub fn hidden_root(culling: bool, mut at: impl FnMut(i32, i32, i32) -> Neighbor) -> bool {
    if !culling {
        return false;
    }
    for a in SIX {
        let first = at(a[0], a[1], a[2]);
        if first == Neighbor::Open {
            return false;
        }
        if first == Neighbor::Root {
            for b in SIX {
                if b[0] == -a[0] && b[1] == -a[1] && b[2] == -a[2] {
                    continue;
                }
                if at(a[0] + b[0], a[1] + b[1], a[2] + b[2]) == Neighbor::Open {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::super::season::random::XoroshiroSource;

    #[test]
    fn the_plant_table_matches_the_survival_lists() {
        for p in GroundPlant::ALL {
            let id = p.id();
            let id = id.as_str();
            let listed = match p.kind() {
                Kind::BERRY_SHRUB => plant_blocks::BERRY_SHRUBS.contains(&id),
                Kind::SEASONAL => plant_blocks::SEASONAL.contains(&id),
                Kind::COVER => plant_blocks::COVERS.contains(&id),
                Kind::HERB => plant_blocks::HERBS.contains(&id),
                Kind::TALL | Kind::TALL_HERB => plant_blocks::TALL.contains(&id),
                Kind::CLIMBER => id == "hop",
            };
            assert!(listed, "{id}");
            assert_eq!(GroundPlant::of(&block(p)), Some(p));
            assert_eq!(plant_blocks::one_block_form(&block(p)).map(|k| k.name), double_high(p).then(|| block(one_block_form(p))).filter(|n| *n != block(p)));
        }
        let tall = GroundPlant::TALL_NETTLE;
        assert_eq!(one_block_form(tall).id(), "nettle");
        assert!(double_high(tall) && offset(tall) && seasonal(tall) && !mossy(tall));
        assert!(mossy(GroundPlant::BILBERRY) && mossy(GroundPlant::NEEDLE_LITTER) && !seasonal(GroundPlant::BILBERRY));
    }

    #[test]
    fn picking_berries() {
        let ripe = BlockKey::of("polishforests:bilberry").with("berries", true);
        let bare = BlockKey::of("polishforests:bilberry").with("berries", false);
        let mut r = XoroshiroSource::new(1, 2);
        let pick = berry_pick(&ripe, Some(&mut r)).unwrap().unwrap();
        assert!((1..=2).contains(&pick.count) && (0.8..1.2).contains(&pick.pitch));
        assert_eq!(pick.state, bare);
        assert_eq!(berry_pick(&ripe, None::<&mut XoroshiroSource>), Some(None), "the client only swings");
        assert_eq!(berry_pick(&bare, Some(&mut r)), None);
        assert_eq!(berry_item_use(&bare, true), BerryItemUse::Pass);
        assert_eq!(berry_item_use(&ripe, true), BerryItemUse::TryWithEmptyHand);
        assert_eq!(berry_bonemeal(&bare), ripe);
    }

    #[test]
    fn anthill_layers_and_ants() {
        let four = BlockKey::of(ANTHILL).with("layers", 4);
        assert!(anthill_pathfindable(&four, true) && !anthill_pathfindable(&four, false));
        assert!(!anthill_pathfindable(&four.clone().with("layers", 5), true));
        assert_eq!(anthill_placement(&four).property("layers"), Some("5"));
        assert_eq!(anthill_placement(&BlockKey::of("minecraft:air")).property("layers"), Some("1"));
        assert!(anthill_replaceable(&four, true, true, true) && !anthill_replaceable(&four, true, true, false));
        assert!(!anthill_replaceable(&four.clone().with("layers", 8), true, false, true));
        let mut r = XoroshiroSource::new(9, 10);
        let any = (0..100).map(|_| ants([0, 64, 0], &four, false, true, false, true, &mut r)).find(|v| !v.is_empty()).unwrap();
        assert!(any.iter().all(|p| p[1] == 64.0 + 0.5 + 0.02 && (0.1..0.9).contains(&p[0]) && (0.1..0.9).contains(&p[2])));
        assert!(ants([0, 64, 0], &four, true, true, false, true, &mut r).is_empty());
        assert!((0..50).all(|_| ants([0, 64, 0], &four, false, true, false, false, &mut r).is_empty()), "out of season");
    }

    #[test]
    fn buried_roots_are_hidden() {
        assert!(hidden_root(true, |_, _, _| Neighbor::Solid));
        assert!(!hidden_root(false, |_, _, _| Neighbor::Solid));
        assert!(!hidden_root(true, |x, y, z| if (x, y, z) == (0, 1, 0) { Neighbor::Open } else { Neighbor::Solid }));
        // A root next to a root that touches an open block shows; two roots deep it is hidden.
        assert!(!hidden_root(true, |x, y, z| match (x, y, z) {
            (1, 0, 0) => Neighbor::Root,
            (1, 1, 0) => Neighbor::Open,
            _ => Neighbor::Solid,
        }));
        assert!(hidden_root(true, |x, y, z| match (x, y, z) {
            (1, 0, 0) => Neighbor::Root,
            (2, 1, 0) => Neighbor::Open,
            _ => Neighbor::Solid,
        }));
    }
}
