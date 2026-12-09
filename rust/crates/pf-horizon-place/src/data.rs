//! The mod's generated data the decoration needs, embedded at compile time (the game has no access to the
//! repository; `pf-horizon/pack.py` inlines these files into the native bundle's module).

/// `worldgen/feature/tree_stand.json`: the tree palette.
pub const TREE_STAND: &str = include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/tree_stand.json");
/// `worldgen/feature/deadwood.json`: a column layer palette.
pub const DEADWOOD: &str = include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood.json");
/// `worldgen/feature/understory.json`: a column layer palette.
pub const UNDERSTORY: &str = include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/understory.json");
/// `worldgen/feature/waterside_zones.json`: a column layer palette.
pub const WATERSIDE_ZONES: &str = include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/waterside_zones.json");
/// `worldgen/feature/ground_layer.json`: a column layer palette.
pub const GROUND_LAYER: &str = include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/ground_layer.json");
/// `worldgen/feature/aquatic_plants.json`: a column layer palette.
pub const AQUATIC_PLANTS: &str = include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/aquatic_plants.json");
/// The vanilla-shaped shrubs (`worldgen/feature/shrub/<name>.json`, feature type `polishforests:tree`).
pub const SHRUBS: &[(&str, &str)] = &[
    ("alder_buckthorn", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/alder_buckthorn.json")),
    ("alder_buckthorn_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/alder_buckthorn_thin.json")),
    ("bird_cherry", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/bird_cherry.json")),
    ("bird_cherry_hop_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/bird_cherry_hop_thin.json")),
    ("bird_cherry_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/bird_cherry_thin.json")),
    ("hazel", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/hazel.json")),
    ("hazel_mantle_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/hazel_mantle_thin.json")),
    ("hazel_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/hazel_thin.json")),
    ("juniper", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/juniper.json")),
    ("juniper_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/juniper_thin.json")),
    ("osier", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/osier.json")),
    ("osier_bar_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/osier_bar_thin.json")),
    ("osier_hop_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/osier_hop_thin.json")),
    ("osier_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/osier_thin.json")),
];
