//! The thin trunks and the wood of the mod: the block tables (Java `TreeTrunk`, `StrippedTrunk`, `RootFlare`,
//! `WoodSet`, `WoodBlocks`, `WoodParts`), the axe (`TrunkAxe`: thinning while sneaking; the stripping that
//! `ModBlocks.registerContent` registers with vanilla's axe), the placement of a trunk by a player
//! (`TrunkBlock.getStateForPlacement`, `RootFlareBlock.defaultRadius`) and the loot condition `polishforests:trunk_base`
//! (`TrunkBaseCondition`).
//!
//! Every [`TrunkFamily`] block is a Java `TrunkBlock`: properties `radius` 1–7, `parent` (a [`Direction`]) and
//! `waterlogged`.

use super::super::blocks::BlockKey;
use super::super::trees::Trunk;
use super::{bool_property, direction_property, int_property, own, own_path, Direction};
use pf_core::habitat::Species;

/// `TrunkBlock.MIN_RADIUS`.
pub const MIN_RADIUS: i32 = 1;
/// `TrunkBlock.MAX_RADIUS`.
pub const MAX_RADIUS: i32 = 7;
/// `TrunkBlock.DEFAULT_RADIUS`: a trunk placed by a player against a block that is not a trunk, px.
pub const DEFAULT_RADIUS: i32 = 4;
/// `RootFlareBlock.defaultRadius()`: a flare placed against a block that is not a trunk lies with stage 2.
pub const FLARE_DEFAULT_RADIUS: i32 = 2;
/// `TrunkAxe.DAMAGE`: durability an axe loses per thinning (as one stripping).
pub const AXE_DAMAGE: i32 = 1;
/// The sound of thinning and stripping (`SoundEvents.AXE_STRIP`, source `BLOCKS`, volume and pitch 1).
pub const AXE_SOUND: &str = "minecraft:item.axe.strip";
/// `Block.UPDATE_ALL_IMMEDIATE`: the flags of the thinning's `setBlock` (vanilla's stripping uses the same 11).
pub const AXE_FLAGS: i32 = 11;
/// The block id of the underground root (`ModBlocks.TREE_ROOT`).
pub const TREE_ROOT: &str = "polishforests:tree_root";

/// `TreeTrunk.values()`, in the Java order (frozen: the block ids are saved in worlds).
pub const TRUNKS: [Trunk; 22] = [
    Trunk::ScotsPine,
    Trunk::ScotsPineUpper,
    Trunk::Spruce,
    Trunk::Birch,
    Trunk::Oak,
    Trunk::Hornbeam,
    Trunk::Linden,
    Trunk::Beech,
    Trunk::Ash,
    Trunk::NorwayMaple,
    Trunk::ScotsPineTransition,
    Trunk::ScotsPineTransitionUpper,
    Trunk::BlackAlder,
    Trunk::Elm,
    Trunk::Fir,
    Trunk::SycamoreMaple,
    Trunk::WhiteWillow,
    Trunk::Poplar,
    Trunk::GrayAlder,
    Trunk::Rowan,
    Trunk::StonePine,
    Trunk::Larch,
];

/// `TreeTrunk.species()`.
pub fn trunk_species(t: Trunk) -> Species {
    use Trunk::*;
    match t {
        ScotsPine | ScotsPineUpper | ScotsPineTransition | ScotsPineTransitionUpper => Species::SCOTS_PINE,
        Spruce => Species::SPRUCE,
        Birch => Species::BIRCH,
        Oak => Species::OAK,
        Hornbeam => Species::HORNBEAM,
        Linden => Species::LINDEN,
        Beech => Species::BEECH,
        Ash => Species::ASH,
        NorwayMaple => Species::NORWAY_MAPLE,
        BlackAlder => Species::BLACK_ALDER,
        Elm => Species::ELM,
        Fir => Species::FIR,
        SycamoreMaple => Species::SYCAMORE_MAPLE,
        WhiteWillow => Species::WHITE_WILLOW,
        Poplar => Species::POPLAR,
        GrayAlder => Species::GRAY_ALDER,
        Rowan => Species::ROWAN,
        StonePine => Species::STONE_PINE,
        Larch => Species::LARCH,
    }
}

/// `TreeTrunk.log()`: the log a trunk of radius ≥ 3 drops (and 1–2 of a stem base): vanilla's for spruce, birch, oak
/// and poplar, the mod's own (the Scots pine's LITE set and the wood sets) for the others.
pub fn trunk_log(t: Trunk) -> String {
    match trunk_species(t) {
        Species::SPRUCE => "minecraft:spruce_log".into(),
        Species::BIRCH => "minecraft:birch_log".into(),
        Species::OAK => "minecraft:oak_log".into(),
        Species::POPLAR => "minecraft:poplar_log".into(),
        s => own(&format!("{}_log", s.id())),
    }
}

/// The lower trunks of the species, one per species with trunks (shared order of `StrippedTrunk` and `RootFlare`).
const LOWER: [Trunk; 19] = [
    Trunk::ScotsPine,
    Trunk::Spruce,
    Trunk::Birch,
    Trunk::Oak,
    Trunk::Hornbeam,
    Trunk::Linden,
    Trunk::Beech,
    Trunk::Ash,
    Trunk::NorwayMaple,
    Trunk::BlackAlder,
    Trunk::Elm,
    Trunk::Fir,
    Trunk::SycamoreMaple,
    Trunk::WhiteWillow,
    Trunk::Poplar,
    Trunk::GrayAlder,
    Trunk::Rowan,
    Trunk::StonePine,
    Trunk::Larch,
];

/// `StrippedTrunk`: the bare-wood trunk of a species, by ordinal into the Java order (19 constants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StrippedTrunk(pub u8);

impl StrippedTrunk {
    /// `StrippedTrunk.values()`.
    pub fn all() -> impl Iterator<Item = StrippedTrunk> {
        (0..LOWER.len() as u8).map(StrippedTrunk)
    }

    /// `trunk()`: the first trunk of the species (its lower bark).
    pub fn trunk(self) -> Trunk {
        LOWER[self.0 as usize]
    }

    pub fn species(self) -> Species {
        trunk_species(self.trunk())
    }

    /// `id()`: `stripped_<species>_trunk`.
    pub fn id(self) -> String {
        format!("stripped_{}", self.trunk().id())
    }

    /// `log()`: the stripped log a stripped trunk of radius ≥ 3 drops.
    pub fn log(self) -> String {
        match self.species() {
            Species::SPRUCE => "minecraft:stripped_spruce_log".into(),
            Species::BIRCH => "minecraft:stripped_birch_log".into(),
            Species::OAK => "minecraft:stripped_oak_log".into(),
            Species::POPLAR => "minecraft:stripped_poplar_log".into(),
            s => own(&format!("stripped_{}_log", s.id())),
        }
    }

    /// `StrippedTrunk.of(trunk)`: every bark of a species strips into the one stripped trunk of the species.
    pub fn of(t: Trunk) -> StrippedTrunk {
        let s = trunk_species(t);
        Self::all().find(|x| x.species() == s).expect("a stripped trunk for every species with trunks")
    }
}

/// `RootFlare`: the root flare block of a species, by ordinal into the Java order (19 constants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RootFlare(pub u8);

impl RootFlare {
    /// `RootFlare.values()`.
    pub fn all() -> impl Iterator<Item = RootFlare> {
        (0..LOWER.len() as u8).map(RootFlare)
    }

    /// `trunk()`: the trunk whose bark, map color and loot the flare takes.
    pub fn trunk(self) -> Trunk {
        LOWER[self.0 as usize]
    }

    pub fn species(self) -> Species {
        trunk_species(self.trunk())
    }

    /// `flat()`: the spruce's flat surface roots instead of fins.
    pub fn flat(self) -> bool {
        self.trunk() == Trunk::Spruce
    }

    /// `id()`: `<species>_root_flare`.
    pub fn id(self) -> String {
        self.trunk().id().replace("_trunk", "_root_flare")
    }

    /// `RootFlare.of(species)`.
    pub fn of(species: Species) -> Option<RootFlare> {
        Self::all().find(|f| f.species() == species)
    }
}

/// A block of the Java class `TrunkBlock` (or its subclass `RootFlareBlock`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrunkFamily {
    /// A thin trunk with bark (`ModBlocks.trunk(TreeTrunk)`).
    Bark(Trunk),
    /// A stripped thin trunk (`ModBlocks.stripped(StrippedTrunk)`).
    Stripped(StrippedTrunk),
    /// A root flare (`RootFlareBlock`).
    Flare(RootFlare),
    /// The underground root `polishforests:tree_root` (a plain `TrunkBlock`, not a log).
    Root,
}

impl TrunkFamily {
    /// The family of a block id, or `None` for a block that is not a `TrunkBlock`.
    pub fn of(name: &str) -> Option<TrunkFamily> {
        let path = own_path(name)?;
        if path == "tree_root" {
            return Some(TrunkFamily::Root);
        }
        if let Some(t) = TRUNKS.iter().find(|t| t.id() == path) {
            return Some(TrunkFamily::Bark(*t));
        }
        if let Some(rest) = path.strip_prefix("stripped_") {
            return StrippedTrunk::all().find(|s| s.trunk().id() == rest).map(TrunkFamily::Stripped);
        }
        RootFlare::all().find(|f| f.id() == path).map(TrunkFamily::Flare)
    }

    /// The block id.
    pub fn id(self) -> String {
        match self {
            TrunkFamily::Bark(t) => own(t.id()),
            TrunkFamily::Stripped(s) => own(&s.id()),
            TrunkFamily::Flare(f) => own(&f.id()),
            TrunkFamily::Root => TREE_ROOT.into(),
        }
    }

    /// `TrunkBlock.liveShape()`: the outline and collision in a world follow the drawing with the children (step P1);
    /// the root flares keep their own shapes.
    pub fn live_shape(self) -> bool {
        !matches!(self, TrunkFamily::Flare(_))
    }

    /// `TrunkBlock.defaultRadius()`.
    pub fn default_radius(self) -> i32 {
        if matches!(self, TrunkFamily::Flare(_)) { FLARE_DEFAULT_RADIUS } else { DEFAULT_RADIUS }
    }

    /// `TrunkBlock.state(radius, parent)`: radius clamped to 1–7, not waterlogged.
    pub fn state(self, radius: i32, parent: Direction) -> BlockKey {
        BlockKey::of(self.id())
            .with("parent", parent.name())
            .with("radius", radius.clamp(MIN_RADIUS, MAX_RADIUS))
            .with("waterlogged", false)
    }
}

/// A trunk state read: family, radius and parent (`None` when the block is no `TrunkBlock`). Missing properties take
/// the default state's (radius 4, parent down).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrunkState {
    pub family: TrunkFamily,
    pub radius: i32,
    pub parent: Direction,
    pub waterlogged: bool,
}

impl TrunkState {
    pub fn of(k: &BlockKey) -> Option<TrunkState> {
        let family = TrunkFamily::of(&k.name)?;
        Some(TrunkState {
            family,
            radius: int_property(k, "radius").unwrap_or(DEFAULT_RADIUS).clamp(MIN_RADIUS, MAX_RADIUS),
            parent: direction_property(k, "parent").unwrap_or(Direction::Down),
            waterlogged: bool_property(k, "waterlogged"),
        })
    }

    /// `TrunkBlock.drawsArm(state)`: whether this block, as a child, draws its half arm into its parent; a lying root
    /// flare draws its fin instead.
    pub fn draws_arm(&self) -> bool {
        !matches!(self.family, TrunkFamily::Flare(_)) || self.parent.axis() == super::Axis::Y
    }
}

// ------------------------------------------------------------------------------------------------------------- axe

/// `TrunkAxe.thinnable`: a trunk or stripped trunk (not a root flare, not the underground root).
pub fn thinnable(state: &BlockKey) -> bool {
    matches!(TrunkFamily::of(&state.name), Some(TrunkFamily::Bark(_) | TrunkFamily::Stripped(_)))
}

/// `TrunkAxe.thinned`: the state 1 px thinner (parent and water kept), or `None` at radius 1 or for a block that is
/// not [`thinnable`].
pub fn thinned(state: &BlockKey) -> Option<BlockKey> {
    if !thinnable(state) {
        return None;
    }
    let r = int_property(state, "radius").unwrap_or(DEFAULT_RADIUS);
    (r > MIN_RADIUS).then(|| state.clone().with("radius", r - 1))
}

/// The stripping the mod registers with vanilla's axe (`BlockTransformerHelper.registerStripping` with
/// `CopyPropertiesProvider` in `ModBlocks.registerContent`): a thin trunk into the stripped trunk of its species
/// (every bark of the Scots pine into the one stripped pine trunk; radius, parent and water kept), and the log and wood
/// of every wood set into its stripped log and wood (axis kept). `None` for a block the mod does not strip (vanilla's
/// own logs keep vanilla's table).
pub fn stripped(state: &BlockKey) -> Option<BlockKey> {
    let copy = |name: String| {
        let mut k = BlockKey::of(name);
        k.properties = state.properties.clone();
        k
    };
    if let Some(TrunkFamily::Bark(t)) = TrunkFamily::of(&state.name) {
        return Some(copy(own(&StrippedTrunk::of(t).id())));
    }
    let path = own_path(&state.name)?;
    for w in WoodSet::ALL {
        let p = w.prefix();
        if path == format!("{p}_log") {
            return Some(copy(own(&format!("stripped_{p}_log"))));
        }
        if path == format!("{p}_wood") {
            return Some(copy(own(&format!("stripped_{p}_wood"))));
        }
    }
    None
}

/// The player and item facts of a use of an item on a block (what the game knows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AxeUse {
    pub spectator: bool,
    /// `player.isSecondaryUseActive()` (sneaking).
    pub sneaking: bool,
    /// `TrunkAxe.axe(stack)`: the stack is in `#minecraft:axes` or has vanilla's axe block transformer.
    pub axe: bool,
    /// `player.getAbilities().mayBuild`.
    pub may_build: bool,
    /// `stack.canPlaceOnBlockInAdventureMode(...)` (asked only without `may_build`).
    pub can_place_on: bool,
    /// The use runs on the client.
    pub client: bool,
}

/// What an axe use does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AxeResult {
    /// `InteractionResult.PASS`: not ours, the use goes on (to vanilla's stripping when not sneaking).
    Pass,
    /// `InteractionResult.FAIL`: a sneaking use on a trunk of radius 1 (no fall-through to stripping, P1-c).
    Fail,
    /// `InteractionResult.SUCCESS`; on the server with the edit to make: set `state` with [`AXE_FLAGS`], play
    /// [`AXE_SOUND`] to everyone, send the `BLOCK_CHANGE` game event and the `ITEM_USED_ON_BLOCK` trigger (with a copy
    /// of the stack, before the damage), then damage the axe by `damage` (`hurtAndBreak`). On the client `None`.
    Success(Option<AxeEdit>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxeEdit {
    pub state: BlockKey,
    pub damage: i32,
}

/// `TrunkAxe.use` (Fabric `UseBlockCallback`, before the block and the item): the sneaking axe thins a trunk.
pub fn sneak_use(u: &AxeUse, state: &BlockKey) -> AxeResult {
    if u.spectator || !u.sneaking || !u.axe || !thinnable(state) || (!u.may_build && !u.can_place_on) {
        return AxeResult::Pass;
    }
    let Some(thinner) = thinned(state) else {
        return AxeResult::Fail;
    };
    if u.client {
        return AxeResult::Success(None);
    }
    AxeResult::Success(Some(AxeEdit { state: thinner, damage: AXE_DAMAGE }))
}

/// Vanilla's `AxeItem.useOn` for the blocks the mod strips ([`stripped`]): after [`sneak_use`] passed. `blocking_intent`
/// is vanilla's `playerHasBlockingItemUseIntent` (a shield in the off hand and not sneaking). Success on both sides;
/// the edit as in [`AxeResult::Success`] (vanilla plays the sound for the user on the client, excluding them on the
/// server).
pub fn strip_use(u: &AxeUse, blocking_intent: bool, state: &BlockKey) -> AxeResult {
    if u.spectator || !u.axe || blocking_intent || (!u.may_build && !u.can_place_on) {
        return AxeResult::Pass;
    }
    match stripped(state) {
        None => AxeResult::Pass,
        Some(s) => AxeResult::Success(Some(AxeEdit { state: s, damage: AXE_DAMAGE })),
    }
}

// -------------------------------------------------------------------------------------------------------- placement

/// `TrunkBlock.getStateForPlacement`: the parent is the block that was clicked (`clicked_face` is the face of that
/// block); against a trunk the new block takes its radius, otherwise the default radius of the placed block;
/// `water` is whether the fluid at the placed position is water (`FluidState.is(Fluids.WATER)`).
pub fn placement_state(placed: TrunkFamily, clicked_face: Direction, against: &BlockKey, water: bool) -> BlockKey {
    let parent = clicked_face.opposite();
    let radius = TrunkState::of(against).map_or(placed.default_radius(), |t| t.radius);
    placed.state(radius, parent).with("waterlogged", water)
}

/// `TrunkBlock.rotate` / `mirror`: structures turn the parent with the block (`quarter_turns` as
/// [`Direction::rotate`], then the mirror when given).
pub fn transformed(state: &BlockKey, quarter_turns: u8, mirror: Option<bool>) -> BlockKey {
    let Some(p) = direction_property(state, "parent") else {
        return state.clone();
    };
    let mut d = p.rotate(quarter_turns);
    if let Some(front_back) = mirror {
        d = d.mirror(front_back);
    }
    state.clone().with("parent", d.name())
}

// ------------------------------------------------------------------------------------------------- base condition

/// `TrunkBaseCondition.stem`: the lowest segment shape of a thin stem: a `TrunkBlock` other than the underground root,
/// of radius 1, with its parent below.
pub fn stem(state: &BlockKey) -> bool {
    TrunkState::of(state)
        .is_some_and(|t| t.family != TrunkFamily::Root && t.radius == MIN_RADIUS && t.parent == Direction::Down)
}

/// `TrunkBaseCondition.isBase`: a [`stem`] on ground (`below_supports_vegetation`: the block below is in
/// `#minecraft:supports_vegetation`). The loot condition tests the broken state at the loot origin (or the felling
/// mod's part position) and the block below it.
pub fn is_base(state: &BlockKey, below_supports_vegetation: bool) -> bool {
    stem(state) && below_supports_vegetation
}

// ------------------------------------------------------------------------------------------------------- wood sets

/// `WoodSet`: the mod's own wood sets, in the Java order (frozen: the block ids are saved in worlds).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WoodSet {
    ScotsPine,
    Hornbeam,
    Linden,
    Beech,
    Ash,
    NorwayMaple,
    BlackAlder,
    Elm,
    Fir,
    SycamoreMaple,
    WhiteWillow,
    GrayAlder,
    Rowan,
    StonePine,
    Larch,
}

/// The id suffixes of `WoodBlocks.all()` after the prefix, in the order of the building blocks tab; the stripped
/// pillars are `stripped_<prefix>_log` and `stripped_<prefix>_wood`.
pub const WOOD_BLOCKS: [&str; 11] = [
    "_log",
    "_wood",
    "stripped_log",
    "stripped_wood",
    "_planks",
    "_stairs",
    "_slab",
    "_fence",
    "_fence_gate",
    "_pressure_plate",
    "_button",
];

/// `WoodParts.SUFFIXES`: door, trapdoor, sign and wall sign, hanging sign and wall hanging sign, shelf.
pub const WOOD_PARTS: [&str; 7] = ["_door", "_trapdoor", "_sign", "_wall_sign", "_hanging_sign", "_wall_hanging_sign", "_shelf"];

impl WoodSet {
    pub const ALL: [WoodSet; 15] = [
        WoodSet::ScotsPine,
        WoodSet::Hornbeam,
        WoodSet::Linden,
        WoodSet::Beech,
        WoodSet::Ash,
        WoodSet::NorwayMaple,
        WoodSet::BlackAlder,
        WoodSet::Elm,
        WoodSet::Fir,
        WoodSet::SycamoreMaple,
        WoodSet::WhiteWillow,
        WoodSet::GrayAlder,
        WoodSet::Rowan,
        WoodSet::StonePine,
        WoodSet::Larch,
    ];

    /// (prefix, trunk, English name, Polish stem, planks base, palette, contrast, knots) of the Java constructor.
    #[allow(clippy::type_complexity)]
    fn data(self) -> (&'static str, Trunk, &'static str, &'static str, &'static str, [u32; 5], f64, i32) {
        use WoodSet::*;
        match self {
            ScotsPine => ("scots_pine", Trunk::ScotsPine, "Scots Pine", "sosnow", "spruce_planks", [0x8c5d36, 0xae8754, 0xbc945e, 0xc7a068, 0xd2ac73], 1.10, 2),
            Hornbeam => ("hornbeam", Trunk::Hornbeam, "Hornbeam", "grabow", "oak_planks", [0x8f8672, 0xaea58f, 0xbdb49d, 0xc9c0a9, 0xd4ccb5], 0.80, 0),
            Linden => ("linden", Trunk::Linden, "Linden", "lipow", "oak_planks", [0x97835e, 0xb7a37c, 0xc4b089, 0xcfbc95, 0xd9c7a0], 0.75, 1),
            Beech => ("beech", Trunk::Beech, "Beech", "bukow", "oak_planks", [0x8c6248, 0xad8264, 0xbb8f70, 0xc69a7b, 0xd0a585], 0.90, 0),
            Ash => ("ash", Trunk::Ash, "Ash", "jesionow", "oak_planks", [0x8f7b58, 0xb19c76, 0xbfaa83, 0xcbb68f, 0xd6c29b], 1.15, 0),
            NorwayMaple => ("norway_maple", Trunk::NorwayMaple, "Norway Maple", "klonow", "oak_planks", [0x9c8770, 0xbea891, 0xcab59d, 0xd4c0a8, 0xddcab2], 0.85, 1),
            BlackAlder => ("black_alder", Trunk::BlackAlder, "Alder", "olchow", "oak_planks", [0x8a5a40, 0xab7a5c, 0xb98868, 0xc49473, 0xcea07e], 0.80, 1),
            Elm => ("elm", Trunk::Elm, "Elm", "wiązow", "oak_planks", [0x6f5238, 0x8f6e4f, 0x9e7c5b, 0xab8966, 0xb89672], 1.20, 1),
            Fir => ("fir", Trunk::Fir, "Fir", "jodłow", "spruce_planks", [0x9a8a72, 0xbcac90, 0xc8b99c, 0xd2c4a8, 0xdccfb4], 1.00, 2),
            SycamoreMaple => ("sycamore_maple", Trunk::SycamoreMaple, "Sycamore", "jaworow", "oak_planks", [0xa39582, 0xc5b8a4, 0xd1c5b1, 0xdacfbc, 0xe2d8c6], 0.75, 0),
            WhiteWillow => ("white_willow", Trunk::WhiteWillow, "Willow", "wierzbow", "oak_planks", [0x9a7f6c, 0xbaa08c, 0xc6ad99, 0xd0b8a4, 0xdac3b0], 0.80, 1),
            GrayAlder => ("gray_alder", Trunk::GrayAlder, "Gray Alder", "olszow", "oak_planks", [0x8f6650, 0xb08670, 0xbc937c, 0xc6a088, 0xd0ad96], 0.85, 1),
            Rowan => ("rowan", Trunk::Rowan, "Rowan", "jarzębow", "oak_planks", [0x8a6556, 0xab8470, 0xb8917c, 0xc29e88, 0xcca994], 0.95, 2),
            StonePine => ("stone_pine", Trunk::StonePine, "Stone Pine", "limbow", "spruce_planks", [0x936548, 0xb68a66, 0xc49872, 0xcea57e, 0xd8b28b], 0.90, 1),
            Larch => ("larch", Trunk::Larch, "Larch", "modrzewiow", "spruce_planks", [0x7e4a2e, 0xa26a44, 0xb0784e, 0xbc8558, 0xc89262], 1.20, 1),
        }
    }

    /// `prefix()`: the id prefix of the set's blocks.
    pub fn prefix(self) -> &'static str {
        self.data().0
    }

    /// `trunk()`: the thin trunk of the species (its lower bark).
    pub fn trunk(self) -> Trunk {
        self.data().1
    }

    /// `stripped()`: the stripped thin trunk of the species.
    pub fn stripped(self) -> StrippedTrunk {
        StrippedTrunk::of(self.trunk())
    }

    pub fn species(self) -> Species {
        trunk_species(self.trunk())
    }

    pub fn english_name(self) -> &'static str {
        self.data().2
    }

    /// `polishStem()`: the Polish adjective without its ending.
    pub fn polish_stem(self) -> &'static str {
        self.data().3
    }

    /// `planksBase()`: the vanilla planks texture the planks are derived from (`minecraft:block/<path>`).
    pub fn planks_base(self) -> &'static str {
        self.data().4
    }

    /// `planksPalette()`: RGB dark to light.
    pub fn planks_palette(self) -> [u32; 5] {
        self.data().5
    }

    /// The grain contrast and the knots of `planksStyle()`.
    pub fn planks_contrast(self) -> f64 {
        self.data().6
    }

    pub fn planks_knots(self) -> i32 {
        self.data().7
    }

    /// `partsBase()`: `spruce` for the conifers, `oak` for the broadleaves.
    pub fn parts_base(self) -> &'static str {
        self.planks_base().trim_end_matches("_planks")
    }

    /// `WoodBlocks.all()` as block ids, in the order of [`WOOD_BLOCKS`].
    pub fn blocks(self) -> Vec<String> {
        let p = self.prefix();
        WOOD_BLOCKS
            .iter()
            .map(|s| match s.strip_prefix("stripped") {
                Some(rest) => own(&format!("stripped_{p}{rest}")),
                None => own(&format!("{p}{s}")),
            })
            .collect()
    }

    /// `WoodParts.all()` as block ids, in the order of [`WOOD_PARTS`].
    pub fn parts(self) -> Vec<String> {
        WOOD_PARTS.iter().map(|s| own(&format!("{}{s}", self.prefix()))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_round_trip() {
        for t in TRUNKS {
            assert_eq!(TrunkFamily::of(&TrunkFamily::Bark(t).id()), Some(TrunkFamily::Bark(t)));
        }
        for s in StrippedTrunk::all() {
            assert_eq!(TrunkFamily::of(&TrunkFamily::Stripped(s).id()), Some(TrunkFamily::Stripped(s)));
        }
        for f in RootFlare::all() {
            assert_eq!(TrunkFamily::of(&TrunkFamily::Flare(f).id()), Some(TrunkFamily::Flare(f)));
        }
        assert_eq!(TrunkFamily::of(TREE_ROOT), Some(TrunkFamily::Root));
        assert_eq!(TrunkFamily::of("polishforests:oak_leaves"), None);
        assert_eq!(TrunkFamily::of("minecraft:oak_log"), None);
        assert_eq!(RootFlare::of(Species::SPRUCE).map(|f| f.flat()), Some(true));
        assert_eq!(StrippedTrunk::of(Trunk::ScotsPineUpper).id(), "stripped_scots_pine_trunk");
        assert_eq!(WoodSet::Fir.blocks()[2], "polishforests:stripped_fir_log");
        assert_eq!(WoodSet::Fir.parts()[5], "polishforests:fir_wall_hanging_sign");
    }
}
