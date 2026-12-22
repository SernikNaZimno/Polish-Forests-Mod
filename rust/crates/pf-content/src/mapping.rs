//! Which vanilla template each block of the mod copies in Horizon (docs/modpacks.md, "Registries 0.2": a block
//! declaration names a vanilla block whose behaviour class, state properties and shapes it takes).
//!
//! The table [`TEMPLATES`] maps each Java block class of the mod to the closest vanilla block of 26.3 and lists the
//! template's own state properties, so the declaration can add the mod's other properties as `state_properties` and the
//! blockstates keep binding. Behaviour Horizon has no template for is written in [`Template::gap`] and in the report:
//! it comes later from the native mod (stages R5 to R7).
use crate::registry::GroundKind;
use std::collections::BTreeMap;

/// The block families of the mod, one per Java class (or per vanilla class the mod instantiates).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Trunk,
    StrippedTrunk,
    TreeRoot,
    RootFlare,
    Log,
    Wood,
    StrippedLog,
    StrippedWood,
    Planks,
    Stairs,
    Slab,
    Fence,
    FenceGate,
    PressurePlate,
    Button,
    Door,
    Trapdoor,
    Sign,
    WallSign,
    HangingSign,
    WallHangingSign,
    Shelf,
    Leaves,
    Sapling,
    PottedSapling,
    BerryShrub,
    Seasonal,
    Cover,
    TallFern,
    Herb,
    Climber,
    TallHerb,
    MossCarpet,
    MossSoil,
    Rock,
    Scree,
    Rendzina,
    Anthill,
}

/// A vanilla state property of a template: its name and values (as a set; the order is the template's own).
pub type TemplateProperty = (&'static str, &'static [&'static str]);

const BOOL: &[&str] = &["true", "false"];
const FACING4: &[&str] = &["north", "south", "west", "east"];
const AXIS: &[&str] = &["x", "y", "z"];
const ROTATION: &[&str] = &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"];
const AMOUNT4: &[&str] = &["1", "2", "3", "4"];
const UPPER_LOWER: &[&str] = &["upper", "lower"];
const TOP_BOTTOM: &[&str] = &["top", "bottom"];

/// One row of the mapping table.
#[derive(Debug)]
pub struct Template {
    pub kind: Kind,
    /// The Java class of the mod's block (what the Fabric mod registers).
    pub java: &'static str,
    /// The vanilla block it copies.
    pub block: &'static str,
    /// The template's state properties (vanilla 26.3).
    pub properties: &'static [TemplateProperty],
    /// What the template does not give, to be added by the native mod; `None` when the template covers it.
    pub gap: Option<&'static str>,
}

/// The mapping table: one row per [`Kind`].
pub const TEMPLATES: &[Template] = &[
    Template {
        kind: Kind::Trunk,
        java: "TrunkBlock (thin trunk, parent/radius, waterlogged)",
        block: "minecraft:mangrove_roots",
        properties: &[("waterlogged", BOOL)],
        gap: Some("arms to the child trunks (outline from neighbours), axe thinning (TrunkAxe), stripping into the stripped trunk; own outline per parent/radius is declared"),
    },
    Template {
        kind: Kind::StrippedTrunk,
        java: "TrunkBlock (stripped thin trunk)",
        block: "minecraft:mangrove_roots",
        properties: &[("waterlogged", BOOL)],
        gap: Some("arms to the child trunks, axe thinning"),
    },
    Template {
        kind: Kind::TreeRoot,
        java: "TrunkBlock (underground root, mangrove roots sound)",
        block: "minecraft:mangrove_roots",
        properties: &[("waterlogged", BOOL)],
        gap: Some("arms to the child roots"),
    },
    Template {
        kind: Kind::RootFlare,
        java: "RootFlareBlock (TrunkBlock with lying flare shapes)",
        block: "minecraft:mangrove_roots",
        properties: &[("waterlogged", BOOL)],
        gap: Some("lying flare outline (FlareProfile) approximated by the trunk box; arms"),
    },
    Template { kind: Kind::Log, java: "RotatedPillarBlock (log)", block: "minecraft:oak_log", properties: &[("axis", AXIS)], gap: Some("axe stripping into the mod's stripped log (vanilla's table is by id)") },
    Template { kind: Kind::Wood, java: "RotatedPillarBlock (wood)", block: "minecraft:oak_wood", properties: &[("axis", AXIS)], gap: Some("axe stripping into the mod's stripped wood") },
    Template { kind: Kind::StrippedLog, java: "RotatedPillarBlock (stripped log)", block: "minecraft:stripped_oak_log", properties: &[("axis", AXIS)], gap: None },
    Template { kind: Kind::StrippedWood, java: "RotatedPillarBlock (stripped wood)", block: "minecraft:stripped_oak_wood", properties: &[("axis", AXIS)], gap: None },
    Template { kind: Kind::Planks, java: "Block (planks)", block: "minecraft:oak_planks", properties: &[], gap: None },
    Template {
        kind: Kind::Stairs,
        java: "StairBlock",
        block: "minecraft:oak_stairs",
        properties: &[
            ("facing", FACING4),
            ("half", TOP_BOTTOM),
            ("shape", &["straight", "inner_left", "inner_right", "outer_left", "outer_right"]),
            ("waterlogged", BOOL),
        ],
        gap: None,
    },
    Template { kind: Kind::Slab, java: "SlabBlock", block: "minecraft:oak_slab", properties: &[("type", &["top", "bottom", "double"]), ("waterlogged", BOOL)], gap: None },
    Template {
        kind: Kind::Fence,
        java: "FenceBlock",
        block: "minecraft:oak_fence",
        properties: &[("east", BOOL), ("north", BOOL), ("south", BOOL), ("waterlogged", BOOL), ("west", BOOL)],
        gap: None,
    },
    Template {
        kind: Kind::FenceGate,
        java: "FenceGateBlock (WoodType.OAK)",
        block: "minecraft:oak_fence_gate",
        properties: &[("facing", FACING4), ("in_wall", BOOL), ("open", BOOL), ("powered", BOOL)],
        gap: None,
    },
    Template { kind: Kind::PressurePlate, java: "PressurePlateBlock (BlockSetType.OAK)", block: "minecraft:oak_pressure_plate", properties: &[("powered", BOOL)], gap: None },
    Template {
        kind: Kind::Button,
        java: "ButtonBlock (BlockSetType.OAK, 30 ticks)",
        block: "minecraft:oak_button",
        properties: &[("face", &["floor", "wall", "ceiling"]), ("facing", FACING4), ("powered", BOOL)],
        gap: None,
    },
    Template {
        kind: Kind::Door,
        java: "DoorBlock (own BlockSetType, oak copy)",
        block: "minecraft:oak_door",
        properties: &[("facing", FACING4), ("half", UPPER_LOWER), ("hinge", &["left", "right"]), ("open", BOOL), ("powered", BOOL)],
        gap: Some("texture derived from the player's vanilla oak or spruce door with --vanilla-jar/--vanilla-assets (D-RH4), else missing"),
    },
    Template {
        kind: Kind::Trapdoor,
        java: "TrapDoorBlock (own BlockSetType, oak copy)",
        block: "minecraft:oak_trapdoor",
        properties: &[("facing", FACING4), ("half", TOP_BOTTOM), ("open", BOOL), ("powered", BOOL), ("waterlogged", BOOL)],
        gap: Some("texture derived from the player's vanilla files (D-RH4), else missing"),
    },
    Template {
        kind: Kind::Sign,
        java: "StandingSignBlock (own WoodType)",
        block: "minecraft:oak_sign",
        properties: &[("rotation", ROTATION), ("waterlogged", BOOL)],
        gap: Some("board texture and editor background derived from the player's vanilla files with --vanilla-jar/--vanilla-assets (D-RH4), else missing and the template's oak editor"),
    },
    Template {
        kind: Kind::WallSign,
        java: "WallSignBlock (own WoodType)",
        block: "minecraft:oak_wall_sign",
        properties: &[("facing", FACING4), ("waterlogged", BOOL)],
        gap: Some("board texture derived from the player's vanilla files (D-RH4), else missing"),
    },
    Template {
        kind: Kind::HangingSign,
        java: "CeilingHangingSignBlock (own WoodType)",
        block: "minecraft:oak_hanging_sign",
        properties: &[("attached", BOOL), ("rotation", ROTATION), ("waterlogged", BOOL)],
        gap: Some("board texture and editor background derived from the player's vanilla files (D-RH4), else missing"),
    },
    Template {
        kind: Kind::WallHangingSign,
        java: "WallHangingSignBlock (own WoodType)",
        block: "minecraft:oak_wall_hanging_sign",
        properties: &[("facing", FACING4), ("waterlogged", BOOL)],
        gap: Some("board texture derived from the player's vanilla files (D-RH4), else missing"),
    },
    Template {
        kind: Kind::Shelf,
        java: "ShelfBlock",
        block: "minecraft:oak_shelf",
        properties: &[("facing", FACING4), ("powered", BOOL), ("side_chain", &["unconnected", "right", "center", "left"]), ("waterlogged", BOOL)],
        gap: Some("texture derived from the player's vanilla files (D-RH4), else missing"),
    },
    Template {
        kind: Kind::Leaves,
        java: "SpeciesLeavesBlock / MarcescentLeavesBlock (TintedParticleLeavesBlock + phase, marcescent)",
        block: "minecraft:oak_leaves",
        properties: &[("distance", &["1", "2", "3", "4", "5", "6", "7"]), ("persistent", BOOL), ("waterlogged", BOOL)],
        gap: Some("phases of the year (phase), marcescent beech/oak/hornbeam leaves, species leaf colours (FoliageCurve) and falling leaves: native mod (R6); tint is the template's biome foliage"),
    },
    Template {
        kind: Kind::Sapling,
        java: "SpeciesSaplingBlock (SaplingBlock, the stand planner's tree)",
        block: "minecraft:oak_sapling",
        properties: &[("stage", &["0", "1"])],
        gap: Some("growth into the species tree of the planner: random ticks and bone meal go to the native mod (native_random_tick handles them, so the template never grows a vanilla oak while the native mod is on)"),
    },
    Template {
        kind: Kind::PottedSapling,
        java: "FlowerPotBlock (species sapling)",
        block: "minecraft:potted_oak_sapling",
        properties: &[],
        gap: Some("taking the sapling out gives the template's oak sapling (vanilla's pot table is by id)"),
    },
    Template {
        kind: Kind::BerryShrub,
        java: "BerryShrubBlock (VegetationBlock, berries, mossy)",
        block: "minecraft:bush",
        properties: &[],
        gap: Some("berries ripening (random ticks on, native_random_tick), picking bilberries (native use hook), the mossy underside switch"),
    },
    Template {
        kind: Kind::Seasonal,
        java: "SeasonalPlantBlock (FlowerBedBlock)",
        block: "minecraft:pink_petals",
        properties: &[("facing", FACING4), ("flower_amount", AMOUNT4)],
        gap: Some("phases of the year drawn by the client (GroundPhases)"),
    },
    Template {
        kind: Kind::Cover,
        java: "GroundCoverBlock (LeafLitterBlock, mossy)",
        block: "minecraft:leaf_litter",
        properties: &[("facing", FACING4), ("segment_amount", AMOUNT4)],
        gap: Some("the mossy underside switch (mossy is declared, nothing sets it)"),
    },
    Template {
        kind: Kind::TallFern,
        java: "DoublePlantBlock (bracken)",
        block: "minecraft:large_fern",
        properties: &[("half", UPPER_LOWER)],
        gap: Some("autumn browning drawn by the client"),
    },
    Template {
        kind: Kind::Herb,
        java: "SeasonalHerbBlock (VegetationBlock)",
        block: "minecraft:bush",
        properties: &[],
        gap: Some("XZ offset of the cross (the bush has none), phases of the year"),
    },
    Template {
        kind: Kind::Climber,
        java: "ClimberBlock (one-sided climber on trunks)",
        block: "minecraft:ladder",
        properties: &[("facing", FACING4), ("waterlogged", BOOL)],
        gap: Some("support by trunks and shrubs instead of a full face, growth, dying back in November; the template adds waterlogged"),
    },
    Template {
        kind: Kind::TallHerb,
        java: "SeasonalTallHerbBlock (DoublePlantBlock)",
        block: "minecraft:tall_grass",
        properties: &[("half", UPPER_LOWER)],
        gap: Some("phases of the year"),
    },
    Template { kind: Kind::MossCarpet, java: "CarpetBlock", block: "minecraft:moss_carpet", properties: &[], gap: None },
    Template {
        kind: Kind::MossSoil,
        java: "Block (mossy podzol, sphagnum block)",
        block: "minecraft:coarse_dirt",
        properties: &[],
        gap: None,
    },
    Template { kind: Kind::Rock, java: "Block (Tatra rock, as stone)", block: "minecraft:stone", properties: &[], gap: None },
    Template { kind: Kind::Scree, java: "Block (scree, gravel without the fall)", block: "minecraft:clay", properties: &[], gap: None },
    Template { kind: Kind::Rendzina, java: "Block (rendzina, as dirt)", block: "minecraft:dirt", properties: &[], gap: None },
    Template {
        kind: Kind::Anthill,
        java: "AnthillBlock (layers 1-8, ant particles)",
        block: "minecraft:snow",
        properties: &[("layers", &["1", "2", "3", "4", "5", "6", "7", "8"])],
        gap: Some("ant particles (polishforests:ant particle type); snow-layer rules (replaceable at one layer, collision a layer lower); melting is switched off"),
    },
];

/// The row of a kind.
pub fn template(kind: Kind) -> &'static Template {
    TEMPLATES.iter().find(|t| t.kind == kind).expect("every kind has a row in TEMPLATES")
}

/// The Tatra rocks with their map colours (MapColor ids: STONE 11, COLOR_GRAY 21, TERRACOTTA_WHITE 36, QUARTZ 14).
const ROCKS: &[(&str, u8)] = &[("tatra_granite", 11), ("gneiss", 21), ("limestone", 36), ("dolomite", 14)];

/// Vanilla 26.3 `MapColor` ids of the names the mod's wood uses.
pub fn map_color_id(name: &str) -> Option<u8> {
    Some(match name {
        "SAND" => 2,
        "STONE" => 11,
        "WOOD" => 13,
        "QUARTZ" => 14,
        "COLOR_ORANGE" => 15,
        "COLOR_GRAY" => 21,
        "COLOR_LIGHT_GRAY" => 22,
        "COLOR_BROWN" => 26,
        "PODZOL" => 34,
        "TERRACOTTA_WHITE" => 36,
        "TERRACOTTA_ORANGE" => 37,
        "TERRACOTTA_PINK" => 42,
        "TERRACOTTA_GRAY" => 43,
        "TERRACOTTA_LIGHT_GRAY" => 44,
        "TERRACOTTA_BROWN" => 48,
        "TERRACOTTA_BLACK" => 51,
        _ => return None,
    })
}

/// The thin trunks (Java `TreeTrunk`): enum name, block id, the map colour of the bark.
pub const TRUNK_BARK: &[(&str, &str, &str)] = &[
    ("SCOTS_PINE", "scots_pine_trunk", "COLOR_BROWN"),
    ("SCOTS_PINE_UPPER", "scots_pine_upper_trunk", "COLOR_ORANGE"),
    ("SPRUCE", "spruce_trunk", "PODZOL"),
    ("BIRCH", "birch_trunk", "QUARTZ"),
    ("OAK", "oak_trunk", "PODZOL"),
    ("HORNBEAM", "hornbeam_trunk", "STONE"),
    ("LINDEN", "linden_trunk", "COLOR_GRAY"),
    ("BEECH", "beech_trunk", "COLOR_LIGHT_GRAY"),
    ("ASH", "ash_trunk", "COLOR_GRAY"),
    ("NORWAY_MAPLE", "norway_maple_trunk", "COLOR_GRAY"),
    ("SCOTS_PINE_TRANSITION", "scots_pine_transition_trunk", "COLOR_BROWN"),
    ("SCOTS_PINE_TRANSITION_UPPER", "scots_pine_transition_upper_trunk", "COLOR_ORANGE"),
    ("BLACK_ALDER", "black_alder_trunk", "TERRACOTTA_BLACK"),
    ("ELM", "elm_trunk", "TERRACOTTA_GRAY"),
    ("FIR", "fir_trunk", "STONE"),
    ("SYCAMORE_MAPLE", "sycamore_maple_trunk", "TERRACOTTA_LIGHT_GRAY"),
    ("WHITE_WILLOW", "white_willow_trunk", "TERRACOTTA_BROWN"),
    ("POPLAR", "poplar_trunk", "TERRACOTTA_LIGHT_GRAY"),
    ("GRAY_ALDER", "gray_alder_trunk", "COLOR_LIGHT_GRAY"),
    ("ROWAN", "rowan_trunk", "TERRACOTTA_LIGHT_GRAY"),
    ("STONE_PINE", "stone_pine_trunk", "COLOR_GRAY"),
    ("LARCH", "larch_trunk", "TERRACOTTA_BROWN"),
];

/// The stripped thin trunks (Java `StrippedTrunk`): the enum name of the trunk, the map colour of the bare wood.
pub const TRUNK_BARE: &[(&str, &str)] = &[
    ("SCOTS_PINE", "WOOD"),
    ("SPRUCE", "PODZOL"),
    ("BIRCH", "SAND"),
    ("OAK", "WOOD"),
    ("HORNBEAM", "QUARTZ"),
    ("LINDEN", "SAND"),
    ("BEECH", "TERRACOTTA_WHITE"),
    ("ASH", "SAND"),
    ("NORWAY_MAPLE", "SAND"),
    ("BLACK_ALDER", "TERRACOTTA_ORANGE"),
    ("ELM", "WOOD"),
    ("FIR", "TERRACOTTA_WHITE"),
    ("SYCAMORE_MAPLE", "SAND"),
    ("WHITE_WILLOW", "TERRACOTTA_WHITE"),
    ("POPLAR", "SAND"),
    ("GRAY_ALDER", "TERRACOTTA_ORANGE"),
    ("ROWAN", "TERRACOTTA_PINK"),
    ("STONE_PINE", "TERRACOTTA_WHITE"),
    ("LARCH", "TERRACOTTA_ORANGE"),
];

/// The wood sets (Java `WoodSet`): id prefix and the enum name of its trunk and stripped trunk.
pub const WOOD_SET_TRUNKS: &[(&str, &str)] = &[
    ("scots_pine", "SCOTS_PINE"),
    ("hornbeam", "HORNBEAM"),
    ("linden", "LINDEN"),
    ("beech", "BEECH"),
    ("ash", "ASH"),
    ("norway_maple", "NORWAY_MAPLE"),
    ("black_alder", "BLACK_ALDER"),
    ("elm", "ELM"),
    ("fir", "FIR"),
    ("sycamore_maple", "SYCAMORE_MAPLE"),
    ("white_willow", "WHITE_WILLOW"),
    ("gray_alder", "GRAY_ALDER"),
    ("rowan", "ROWAN"),
    ("stone_pine", "STONE_PINE"),
    ("larch", "LARCH"),
];

fn bark(trunk: &str) -> Option<u8> {
    TRUNK_BARK.iter().find(|(name, _, _)| *name == trunk).and_then(|(_, _, color)| map_color_id(color))
}

fn bare(trunk: &str) -> Option<u8> {
    TRUNK_BARE.iter().find(|(name, _)| *name == trunk).and_then(|(_, color)| map_color_id(color))
}

/// The map colour of a block of the mod's wood (Java `ModBlocks`): a trunk and a root flare take the bark of the
/// trunk, a stripped trunk its bare wood; in a wood set the wood block takes the bark and the log, the stripped
/// pillars, the planks and their products the bare wood. None for the rest (a button keeps the template's none).
///
/// A Java log has two colours, the bare wood on a standing log and the bark on a lying one; a content block has one,
/// and takes the standing log's (what a map sees from above). The Scots pine's pillars were registered before the
/// wood sets with vanilla's oak colours: its wood block is podzol and not the brown of its trunk.
pub fn wood_map_color(kind: Kind, id: &str) -> Option<u8> {
    match kind {
        Kind::Trunk => TRUNK_BARK.iter().find(|(_, block, _)| *block == id).and_then(|(_, _, color)| map_color_id(color)),
        Kind::RootFlare => {
            let trunk = id.strip_suffix("_root_flare").map(|species| format!("{species}_trunk"))?;
            TRUNK_BARK.iter().find(|(_, block, _)| *block == trunk).and_then(|(_, _, color)| map_color_id(color))
        }
        Kind::StrippedTrunk => {
            let trunk = id.strip_prefix("stripped_")?;
            TRUNK_BARK.iter().find(|(_, block, _)| *block == trunk).and_then(|(name, _, _)| bare(name))
        }
        Kind::Button => None,
        Kind::Log
        | Kind::Wood
        | Kind::StrippedLog
        | Kind::StrippedWood
        | Kind::Planks
        | Kind::Stairs
        | Kind::Slab
        | Kind::Fence
        | Kind::FenceGate
        | Kind::PressurePlate
        | Kind::Door
        | Kind::Trapdoor
        | Kind::Sign
        | Kind::WallSign
        | Kind::HangingSign
        | Kind::WallHangingSign
        | Kind::Shelf => {
            let path = id.strip_prefix("stripped_").unwrap_or(id);
            let (prefix, trunk) =
                WOOD_SET_TRUNKS.iter().find(|(prefix, _)| path.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('_')))?;
            match kind {
                Kind::Wood if *prefix == "scots_pine" => map_color_id("PODZOL"),
                Kind::Wood => bark(trunk),
                _ => bare(trunk),
            }
        }
        _ => None,
    }
}

/// Classifies a block of the mod by its path. `ground` is [`crate::registry::parse_ground_plants`]'s result.
pub fn classify(id: &str, ground: &BTreeMap<String, GroundKind>) -> Option<Kind> {
    if let Some(kind) = ground.get(id) {
        return Some(match kind {
            GroundKind::BerryShrub => Kind::BerryShrub,
            GroundKind::Seasonal => Kind::Seasonal,
            GroundKind::Cover => Kind::Cover,
            GroundKind::Tall => Kind::TallFern,
            GroundKind::Herb => Kind::Herb,
            GroundKind::Climber => Kind::Climber,
            GroundKind::TallHerb => Kind::TallHerb,
        });
    }
    match id {
        "forest_moss_carpet" | "sphagnum_carpet" => return Some(Kind::MossCarpet),
        "mossy_podzol" | "sphagnum_block" => return Some(Kind::MossSoil),
        "granite_scree" | "limestone_scree" => return Some(Kind::Scree),
        "rendzina" => return Some(Kind::Rendzina),
        "anthill" => return Some(Kind::Anthill),
        "tree_root" => return Some(Kind::TreeRoot),
        _ => {}
    }
    if ROCKS.iter().any(|(r, _)| *r == id) {
        return Some(Kind::Rock);
    }
    if id.starts_with("potted_") && id.ends_with("_sapling") {
        return Some(Kind::PottedSapling);
    }
    let stripped = id.starts_with("stripped_");
    // Longest suffixes first: `_wall_hanging_sign` before `_hanging_sign` before `_sign`, `_fence_gate` before `_fence`.
    let suffixes: &[(&str, Kind)] = &[
        ("_wall_hanging_sign", Kind::WallHangingSign),
        ("_hanging_sign", Kind::HangingSign),
        ("_wall_sign", Kind::WallSign),
        ("_sign", Kind::Sign),
        ("_trapdoor", Kind::Trapdoor),
        ("_door", Kind::Door),
        ("_fence_gate", Kind::FenceGate),
        ("_fence", Kind::Fence),
        ("_stairs", Kind::Stairs),
        ("_slab", Kind::Slab),
        ("_pressure_plate", Kind::PressurePlate),
        ("_button", Kind::Button),
        ("_shelf", Kind::Shelf),
        ("_planks", Kind::Planks),
        ("_root_flare", Kind::RootFlare),
        ("_leaves", Kind::Leaves),
        ("_sapling", Kind::Sapling),
    ];
    for (suffix, kind) in suffixes {
        if id.len() > suffix.len() && id.ends_with(suffix) {
            return Some(*kind);
        }
    }
    if id.ends_with("_trunk") {
        return Some(if stripped { Kind::StrippedTrunk } else { Kind::Trunk });
    }
    if id.ends_with("_log") {
        return Some(if stripped { Kind::StrippedLog } else { Kind::Log });
    }
    if id.ends_with("_wood") {
        return Some(if stripped { Kind::StrippedWood } else { Kind::Wood });
    }
    None
}

/// The `properties` a block changes from its template (docs/mods.md: hardness, explosion_resistance, light,
/// requires_tool, friction, map_color, sounds, random_ticks, render_shape, occludes), from the Java registration in
/// `ModBlocks`. Values the template already has are left out.
pub fn property_overrides(kind: Kind, id: &str) -> serde_json::Map<String, serde_json::Value> {
    use serde_json::json;
    let mut p = serde_json::Map::new();
    let mut set = |k: &str, v: serde_json::Value| {
        p.insert(k.to_string(), v);
    };
    if let Some(color) = wood_map_color(kind, id) {
        set("map_color", json!(color));
    }
    match kind {
        // A trunk is a vanilla log's strength and sound (ModBlocks.trunkProperties: 2.0, SoundType.WOOD) on the mangrove
        // roots' waterlogged, non-occluding class.
        Kind::Trunk | Kind::StrippedTrunk | Kind::RootFlare => {
            set("hardness", json!(2.0));
            set("explosion_resistance", json!(2.0));
            set("sounds", json!("minecraft:oak_log"));
            set("occludes", json!(false));
        }
        // ROOT_STRENGTH 0.7 and SoundType.MANGROVE_ROOTS, as the template; MapColor.DIRT.
        Kind::TreeRoot => {
            set("map_color", json!(10));
            set("occludes", json!(false));
        }
        // Growth is the planner's: the native mod's `native_random_tick` takes every random tick (handled), so the
        // template never grows a vanilla oak while the native mod is on.
        Kind::Sapling => set("random_ticks", json!(true)),
        // The bush template never ticks; the berries ripen and drop in the native mod's random tick.
        Kind::BerryShrub => set("random_ticks", json!(true)),
        // strength 0.2, SoundType.VINE, MapColor.PLANT.
        Kind::Climber => {
            set("hardness", json!(0.2));
            set("explosion_resistance", json!(0.2));
            set("sounds", json!("minecraft:vine"));
            set("map_color", json!(7));
        }
        // CarpetBlock, strength 0.1 as the moss carpet; MapColor.COLOR_GREEN / COLOR_LIGHT_GREEN.
        Kind::MossCarpet => set("map_color", json!(if id == "sphagnum_carpet" { 19 } else { 27 })),
        Kind::MossSoil => {
            let (hardness, color) = if id == "sphagnum_block" { (0.1, 19) } else { (0.5, 34) };
            set("hardness", json!(hardness));
            set("explosion_resistance", json!(hardness));
            set("sounds", json!("minecraft:moss_block"));
            set("map_color", json!(color));
        }
        Kind::Rock => {
            let color = ROCKS.iter().find(|(r, _)| *r == id).map_or(11, |(_, c)| *c);
            set("map_color", json!(color));
        }
        // Clay: strength 0.6 and SoundType.GRAVEL as the scree; MapColor.STONE / TERRACOTTA_WHITE.
        Kind::Scree => set("map_color", json!(if id == "limestone_scree" { 36 } else { 11 })),
        // Dirt: strength 0.5, SoundType.GRAVEL as the rendzina; MapColor.COLOR_BLACK.
        Kind::Rendzina => set("map_color", json!(29)),
        // strength 0.5, SoundType.ROOTED_DIRT, MapColor.COLOR_BROWN, any tool; the snow template must not melt.
        Kind::Anthill => {
            set("hardness", json!(0.5));
            set("explosion_resistance", json!(0.5));
            set("sounds", json!("minecraft:rooted_dirt"));
            set("map_color", json!(26));
            set("requires_tool", json!(false));
            set("random_ticks", json!(false));
        }
        _ => {}
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground() -> BTreeMap<String, GroundKind> {
        [("bilberry", GroundKind::BerryShrub), ("hop", GroundKind::Climber), ("bracken", GroundKind::Tall), ("needle_litter", GroundKind::Cover)]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }

    #[test]
    fn every_kind_has_exactly_one_row() {
        let mut kinds: Vec<Kind> = TEMPLATES.iter().map(|t| t.kind).collect();
        let n = kinds.len();
        kinds.sort();
        kinds.dedup();
        assert_eq!(kinds.len(), n, "a kind has two rows");
        assert_eq!(n, 38);
        for t in TEMPLATES {
            assert!(t.block.starts_with("minecraft:"), "{:?}", t.kind);
            for (name, values) in t.properties {
                assert!(!values.is_empty(), "{:?} {name}", t.kind);
            }
        }
    }

    #[test]
    fn classifies_by_suffix_and_lists() {
        let g = ground();
        let cases = [
            ("ash_wall_hanging_sign", Kind::WallHangingSign),
            ("ash_hanging_sign", Kind::HangingSign),
            ("ash_wall_sign", Kind::WallSign),
            ("ash_sign", Kind::Sign),
            ("ash_fence_gate", Kind::FenceGate),
            ("ash_fence", Kind::Fence),
            ("ash_trapdoor", Kind::Trapdoor),
            ("ash_door", Kind::Door),
            ("stripped_ash_log", Kind::StrippedLog),
            ("stripped_ash_wood", Kind::StrippedWood),
            ("stripped_ash_trunk", Kind::StrippedTrunk),
            ("scots_pine_transition_upper_trunk", Kind::Trunk),
            ("ash_log", Kind::Log),
            ("ash_wood", Kind::Wood),
            ("oak_root_flare", Kind::RootFlare),
            ("potted_oak_sapling", Kind::PottedSapling),
            ("oak_sapling", Kind::Sapling),
            ("beech_leaves", Kind::Leaves),
            ("bilberry", Kind::BerryShrub),
            ("hop", Kind::Climber),
            ("bracken", Kind::TallFern),
            ("needle_litter", Kind::Cover),
            ("forest_moss_carpet", Kind::MossCarpet),
            ("mossy_podzol", Kind::MossSoil),
            ("gneiss", Kind::Rock),
            ("granite_scree", Kind::Scree),
            ("rendzina", Kind::Rendzina),
            ("anthill", Kind::Anthill),
            ("tree_root", Kind::TreeRoot),
        ];
        for (id, kind) in cases {
            assert_eq!(classify(id, &g), Some(kind), "{id}");
        }
        assert_eq!(classify("unknown_thing", &g), None);
        assert_eq!(classify("_sign", &g), None);
    }

    #[test]
    fn overrides_follow_the_java_registration() {
        let trunk = property_overrides(Kind::Trunk, "oak_trunk");
        assert_eq!(trunk["hardness"], 2.0);
        assert_eq!(trunk["sounds"], "minecraft:oak_log");
        assert_eq!(property_overrides(Kind::Rock, "limestone")["map_color"], 36);
        assert_eq!(property_overrides(Kind::Sapling, "oak_sapling")["random_ticks"], true);
        assert_eq!(property_overrides(Kind::BerryShrub, "bilberry")["random_ticks"], true);
        assert_eq!(trunk["map_color"], 34);
        assert_eq!(property_overrides(Kind::StrippedTrunk, "stripped_birch_trunk")["map_color"], 2);
        assert_eq!(property_overrides(Kind::RootFlare, "black_alder_root_flare")["map_color"], 51);
        assert_eq!(property_overrides(Kind::Trunk, "scots_pine_transition_upper_trunk")["map_color"], 15);
        // A wood set: the bark on the wood block, the bare wood on the rest; no colour on a button.
        assert_eq!(property_overrides(Kind::Wood, "ash_wood")["map_color"], 21);
        for (kind, id) in [
            (Kind::Log, "ash_log"),
            (Kind::StrippedLog, "stripped_ash_log"),
            (Kind::StrippedWood, "stripped_ash_wood"),
            (Kind::Planks, "ash_planks"),
            (Kind::FenceGate, "ash_fence_gate"),
            (Kind::WallHangingSign, "ash_wall_hanging_sign"),
        ] {
            assert_eq!(property_overrides(kind, id)["map_color"], 2, "{id}");
        }
        assert!(property_overrides(Kind::Button, "ash_button").is_empty());
        // The prefix is the whole set name: the stone pine is not the Scots pine, whose wood block is podzol.
        assert_eq!(property_overrides(Kind::Planks, "stone_pine_planks")["map_color"], 36);
        assert_eq!(property_overrides(Kind::Planks, "scots_pine_planks")["map_color"], 13);
        assert_eq!(property_overrides(Kind::Wood, "scots_pine_wood")["map_color"], 34);
        // Every colour name of the tables has an id.
        assert!(TRUNK_BARK.iter().all(|(_, _, c)| map_color_id(c).is_some()));
        assert!(TRUNK_BARE.iter().all(|(_, c)| map_color_id(c).is_some()));
        assert!(WOOD_SET_TRUNKS.iter().all(|(_, t)| bark(t).is_some() && bare(t).is_some()));
        let anthill = property_overrides(Kind::Anthill, "anthill");
        assert_eq!(anthill["requires_tool"], false);
        assert_eq!(anthill["random_ticks"], false);
    }
}
