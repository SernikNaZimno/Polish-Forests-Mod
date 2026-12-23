//! The mod's generated data the decoration needs, embedded at compile time (the game has no access to the
//! repository; `pf-content/src/native.rs` inlines these files into the mod folder's source).

/// The frozen snapshot of the mod's registry (`RegistrySnapshotTest`): every block of the mod with its properties.
pub const REGISTRY_SNAPSHOT: &str = include_str!("../../../../src/test/resources/registry_snapshot.txt");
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
/// The placed feature of the glacial erratics (rarity and habitat condition).
pub const GLACIAL_ERRATICS_PLACED: &str =
    include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/glacial_erratics.json");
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
/// The feature plants of the column layer palettes: (placed feature id, configured feature JSON, placed feature JSON).
pub const PLANT_FEATURES: &[(&str, &str, &str)] = &[
    ("polishforests:deadwood/ash", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/ash.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/ash.json")),
    ("polishforests:deadwood/beech", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/beech.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/beech.json")),
    ("polishforests:deadwood/birch", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/birch.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/birch.json")),
    ("polishforests:deadwood/birch/stunted", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/birch/stunted.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/birch/stunted.json")),
    ("polishforests:deadwood/black_alder", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/black_alder.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/black_alder.json")),
    ("polishforests:deadwood/elm", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/elm.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/elm.json")),
    ("polishforests:deadwood/fir", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/fir.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/fir.json")),
    ("polishforests:deadwood/gray_alder", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/gray_alder.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/gray_alder.json")),
    ("polishforests:deadwood/hornbeam", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/hornbeam.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/hornbeam.json")),
    ("polishforests:deadwood/larch", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/larch.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/larch.json")),
    ("polishforests:deadwood/linden", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/linden.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/linden.json")),
    ("polishforests:deadwood/norway_maple", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/norway_maple.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/norway_maple.json")),
    ("polishforests:deadwood/oak", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/oak.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/oak.json")),
    ("polishforests:deadwood/poplar", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/poplar.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/poplar.json")),
    ("polishforests:deadwood/rowan", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/rowan.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/rowan.json")),
    ("polishforests:deadwood/scots_pine", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/scots_pine.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/scots_pine.json")),
    ("polishforests:deadwood/scots_pine/slender", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/scots_pine/slender.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/scots_pine/slender.json")),
    ("polishforests:deadwood/scots_pine/stunted", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/scots_pine/stunted.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/scots_pine/stunted.json")),
    ("polishforests:deadwood/spruce", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/spruce.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/spruce.json")),
    ("polishforests:deadwood/spruce/dwarf", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/spruce/dwarf.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/spruce/dwarf.json")),
    ("polishforests:deadwood/spruce/montane", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/spruce/montane.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/spruce/montane.json")),
    ("polishforests:deadwood/stone_pine", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/stone_pine.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/stone_pine.json")),
    ("polishforests:deadwood/sycamore_maple", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/sycamore_maple.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/sycamore_maple.json")),
    ("polishforests:deadwood/white_willow", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/deadwood/white_willow.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/deadwood/white_willow.json")),
    ("polishforests:shrub/alder_buckthorn_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/alder_buckthorn_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/alder_buckthorn_thin.json")),
    ("polishforests:shrub/bird_cherry_hop_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/bird_cherry_hop_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/bird_cherry_hop_thin.json")),
    ("polishforests:shrub/bird_cherry_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/bird_cherry_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/bird_cherry_thin.json")),
    ("polishforests:shrub/dwarf_mountain_pine", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/dwarf_mountain_pine.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/dwarf_mountain_pine.json")),
    ("polishforests:shrub/hazel_mantle_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/hazel_mantle_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/hazel_mantle_thin.json")),
    ("polishforests:shrub/hazel_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/hazel_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/hazel_thin.json")),
    ("polishforests:shrub/juniper_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/juniper_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/juniper_thin.json")),
    ("polishforests:shrub/osier_bar_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/osier_bar_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/osier_bar_thin.json")),
    ("polishforests:shrub/osier_hop_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/osier_hop_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/osier_hop_thin.json")),
    ("polishforests:shrub/osier_thin", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/shrub/osier_thin.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/shrub/osier_thin.json")),
    ("polishforests:stump/ash", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/ash.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/ash.json")),
    ("polishforests:stump/beech", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/beech.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/beech.json")),
    ("polishforests:stump/birch", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/birch.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/birch.json")),
    ("polishforests:stump/birch/stunted", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/birch/stunted.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/birch/stunted.json")),
    ("polishforests:stump/black_alder", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/black_alder.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/black_alder.json")),
    ("polishforests:stump/elm", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/elm.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/elm.json")),
    ("polishforests:stump/fir", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/fir.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/fir.json")),
    ("polishforests:stump/gray_alder", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/gray_alder.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/gray_alder.json")),
    ("polishforests:stump/hornbeam", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/hornbeam.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/hornbeam.json")),
    ("polishforests:stump/larch", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/larch.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/larch.json")),
    ("polishforests:stump/linden", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/linden.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/linden.json")),
    ("polishforests:stump/norway_maple", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/norway_maple.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/norway_maple.json")),
    ("polishforests:stump/oak", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/oak.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/oak.json")),
    ("polishforests:stump/poplar", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/poplar.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/poplar.json")),
    ("polishforests:stump/rowan", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/rowan.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/rowan.json")),
    ("polishforests:stump/scots_pine", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/scots_pine.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/scots_pine.json")),
    ("polishforests:stump/scots_pine/slender", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/scots_pine/slender.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/scots_pine/slender.json")),
    ("polishforests:stump/scots_pine/stunted", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/scots_pine/stunted.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/scots_pine/stunted.json")),
    ("polishforests:stump/spruce", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/spruce.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/spruce.json")),
    ("polishforests:stump/spruce/dwarf", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/spruce/dwarf.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/spruce/dwarf.json")),
    ("polishforests:stump/spruce/montane", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/spruce/montane.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/spruce/montane.json")),
    ("polishforests:stump/stone_pine", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/stone_pine.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/stone_pine.json")),
    ("polishforests:stump/sycamore_maple", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/sycamore_maple.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/sycamore_maple.json")),
    ("polishforests:stump/white_willow", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/stump/white_willow.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/stump/white_willow.json")),
    ("polishforests:tree/birch/stunted", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/tree/birch/stunted.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/tree/birch/stunted.json")),
    ("polishforests:tree/rowan_understory", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/tree/rowan_understory.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/tree/rowan_understory.json")),
    ("polishforests:tree/scots_pine/stunted", include_str!("../../../../src/main/generated/data/polishforests/worldgen/feature/tree/scots_pine/stunted.json"), include_str!("../../../../src/main/generated/data/polishforests/worldgen/placed_feature/tree/scots_pine/stunted.json")),
];
