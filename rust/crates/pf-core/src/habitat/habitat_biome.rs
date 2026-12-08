//! `HabitatBiome`: biomes of the "Poland" world: 36 habitat groups (decision M2-A, docs/03-m2-biomy.md §2) and, since
//! step TT3, the subnival rocks and the mountain tarns. Identifiers are frozen; the order is fixed (the habitat code
//! stores the ordinal), new biomes are appended at the end only.

crate::landscape::types::java_enum!(
    /// Biome of the "Poland" world.
    HabitatBiome {
        // Forest (18)
        DRY_PINE_FOREST,
        FRESH_PINE_FOREST,
        COASTAL_PINE_FOREST,
        MOIST_PINE_FOREST,
        BOG_WOODLAND,
        MIXED_PINE_FOREST,
        MIXED_FOREST,
        OAK_HORNBEAM_FOREST,
        LOWLAND_BEECH_FOREST,
        ALDER_CARR,
        ASH_ALDER_FOREST,
        WILLOW_POPLAR_FOREST,
        ELM_ASH_FOREST,
        UPLAND_FIR_FOREST,
        MONTANE_BEECH_FOREST,
        MONTANE_SPRUCE_FOREST,
        GRAY_ALDER_FOREST,
        DWARF_PINE_SCRUB,
        // Non-forest terrestrial (12)
        RAISED_BOG,
        FEN,
        REEDBED,
        WILLOW_SCRUB,
        HEATH,
        WET_MEADOW,
        HAY_MEADOW,
        ARABLE_LAND,
        BEACH,
        WHITE_DUNE,
        GRAY_DUNE,
        ALPINE_GRASSLAND,
        // Water (6)
        SEA,
        LAGOON,
        RIVER,
        STREAM,
        LAKE,
        DYSTROPHIC_LAKE,
        // Step TT3 (appended)
        SUBNIVAL_ROCKS,
        MOUNTAIN_TARN,
    }
);

crate::landscape::types::java_enum!(
    /// Biome group: forest, non-forest terrestrial, water.
    Group { FOREST, NON_FOREST, WATER }
);

crate::landscape::types::java_enum!(
    /// Background music of the biome (§10).
    Music {
        // No biome music: the music of the dimension type.
        DEFAULT,
        FOREST,
        OLD_GROWTH_TAIGA,
        SWAMP,
        MEADOW,
    }
);

crate::landscape::types::java_enum!(
    /// Natural spawn profile (§10).
    Spawns {
        // Wolf 5, fox 8, rabbit 4, no farm animals.
        FOREST,
        // Forest animals and frogs, no witches (alder carr).
        WET_FOREST,
        // Sheep 12, pig 10, chicken 10, cow 8 (meadows, fields, alpine grassland).
        OPEN,
        // Frog 10 (peatlands, reedbed).
        WETLAND,
        // Rabbit 4 (heath, willow scrub, beach and dunes).
        SPARSE,
        // Salmon, drowned with weight 30 (river, stream).
        RIVER,
        // No fish (lakes and the lagoon).
        LAKE,
        // Cod, no squid, drowned with weight 30 (Baltic).
        SEA,
    }
);

crate::landscape::types::java_enum!(
    /// Bone meal carrier at the end of step 9 (§8.1).
    BoneMeal { FOREST, MEADOW, WETLAND, MOUNTAIN }
);

impl BoneMeal {
    /// Placed feature path, e.g. `bone_meal/forest`.
    pub fn path(self) -> String {
        format!("bone_meal/{}", self.name().to_ascii_lowercase())
    }
}

/// Constructor arguments of a Java constant.
struct Data {
    id: &'static str,
    group: Group,
    polish_name: &'static str,
    english_name: &'static str,
    temperature: f32,
    downfall: f32,
    water_color: i32,
    grass_color: i32,
    foliage_color: i32,
    dry_foliage_color: i32,
}

#[allow(clippy::too_many_arguments)]
const fn d(
    id: &'static str,
    group: Group,
    polish_name: &'static str,
    english_name: &'static str,
    temperature: f32,
    downfall: f32,
    water_color: i32,
    grass_color: i32,
    foliage_color: i32,
    dry_foliage_color: i32,
) -> Data {
    Data { id, group, polish_name, english_name, temperature, downfall, water_color, grass_color, foliage_color, dry_foliage_color }
}

const F: Group = Group::FOREST;
const N: Group = Group::NON_FOREST;
const W: Group = Group::WATER;

/// Indexed by ordinal.
const DATA: [Data; 38] = [
    d("dry_pine_forest", F, "Bór suchy", "Dry Pine Forest", 0.7, 0.4, 0x3D6E70, 0x92BB62, 0x78A93A, 0xA37546),
    d("fresh_pine_forest", F, "Bór świeży", "Fresh Pine Forest", 0.7, 0.55, 0x3D6E70, 0x89BD5E, 0x6CAB36, 0xA37346),
    d("coastal_pine_forest", F, "Nadmorski bór bażynowy", "Coastal Crowberry Pine Forest", 0.72, 0.55, 0x3A6A7A, 0x88BD5D, 0x6BAC34, 0xA37346),
    d("moist_pine_forest", F, "Bór wilgotny", "Moist Pine Forest", 0.7, 0.7, 0x3D6E70, 0x7FBF5C, 0x60AE33, 0xA36F46),
    d("bog_woodland", F, "Bór bagienny", "Bog Woodland", 0.67, 0.9, 0x3C5652, 0x76C05B, 0x53AF32, 0xA36D46),
    d("mixed_pine_forest", F, "Bór mieszany", "Mixed Pine-Oak Forest", 0.7, 0.7, 0x3D6E70, 0x7FBF5C, 0x60AE33, 0xA36F46),
    d("mixed_forest", F, "Las mieszany", "Mixed Forest", 0.7, 0.7, 0x3D6E70, 0x7FBF5C, 0x60AE33, 0xA36F46),
    d("oak_hornbeam_forest", F, "Grąd", "Oak-Hornbeam Forest", 0.7, 0.8, 0x3D6E70, 0x79C05A, 0x59AE30, 0xA36D46),
    d("lowland_beech_forest", F, "Buczyna niżowa", "Lowland Beech Forest", 0.7, 0.8, 0x3D6E70, 0x79C05A, 0x59AE30, 0xA36D46),
    d("alder_carr", F, "Ols", "Alder Carr", 0.67, 0.9, 0x4A6E5E, 0x76C05B, 0x53AF32, 0xA36D46),
    d("ash_alder_forest", F, "Łęg jesionowo-olszowy", "Ash-Alder Riparian Forest", 0.685, 0.85, 0x4A6E5E, 0x77C05B, 0x55AF31, 0xA36D46),
    d("willow_poplar_forest", F, "Łęg wierzbowo-topolowy", "Willow-Poplar Floodplain Forest", 0.685, 0.85, 0x4A6E5E, 0x77C05B, 0x55AF31, 0xA36D46),
    d("elm_ash_forest", F, "Łęg wiązowo-jesionowy", "Elm-Ash Floodplain Forest", 0.685, 0.85, 0x4A6E5E, 0x77C05B, 0x55AF31, 0xA36D46),
    d("upland_fir_forest", F, "Wyżynna jedlina i buczyna", "Upland Fir and Beech Forest", 0.7, 0.8, 0x3D6E70, 0x79C05A, 0x59AE30, 0xA36D46),
    d("montane_beech_forest", F, "Buczyna karpacka", "Carpathian Beech Forest", 0.7, 0.8, 0x4D8090, 0x79C05A, 0x59AE30, 0xA36D46),
    d("montane_spruce_forest", F, "Świerczyna górska", "Montane Spruce Forest", 0.7, 0.8, 0x4D8090, 0x79C05A, 0x59AE30, 0xA36D46),
    d("gray_alder_forest", F, "Olszyna górska", "Gray Alder Forest", 0.685, 0.85, 0x4C7879, 0x77C05B, 0x55AF31, 0xA36D46),
    d("dwarf_pine_scrub", F, "Kosodrzewina", "Dwarf Pine Scrub", 0.7, 0.8, 0x4D8090, 0x79C05A, 0x59AE30, 0xA36D46),
    d("raised_bog", N, "Torfowisko wysokie", "Raised Bog", 0.65, 0.9, 0x3C5652, 0x76BF5D, 0x55AE35, 0xA36D46),
    d("fen", N, "Torfowisko niskie i przejściowe", "Fen and Transition Mire", 0.67, 0.9, 0x4A6E5E, 0x76C05B, 0x53AF32, 0xA36D46),
    d("reedbed", N, "Szuwar", "Reedbed", 0.67, 0.9, 0x4A6E5E, 0x76C05B, 0x53AF32, 0xA36D46),
    d("willow_scrub", N, "Wikliny nadrzeczne", "Riverside Willow Scrub", 0.685, 0.85, 0x4A6E5E, 0x77C05B, 0x55AF31, 0xA36D46),
    d("heath", N, "Wrzosowisko i murawa napiaskowa", "Heath and Sand Grassland", 0.7, 0.4, 0x3D6E70, 0x92BB62, 0x78A93A, 0xA37546),
    d("wet_meadow", N, "Łąka wilgotna", "Wet Meadow", 0.7, 0.85, 0x4A6E5E, 0x76C159, 0x54AF2F, 0xA36D46),
    d("hay_meadow", N, "Łąka świeża i polana", "Hay Meadow", 0.7, 0.7, 0x3D6E70, 0x7FBF5C, 0x60AE33, 0xA36F46),
    d("arable_land", N, "Pole", "Arable Land", 0.7, 0.6, 0x3D6E70, 0x97BC5D, 0x67AC36, 0xA37346),
    d("beach", N, "Plaża", "Beach", 0.72, 0.4, 0x3A6A7A, 0x92BB5F, 0x77A938, 0xA37546),
    d("white_dune", N, "Wydma biała", "White Dune", 0.72, 0.4, 0x3A6A7A, 0x92BB5F, 0x77A938, 0xA37546),
    d("gray_dune", N, "Wydma szara", "Gray Dune", 0.72, 0.4, 0x3A6A7A, 0x92BB5F, 0x77A938, 0xA37546),
    d("alpine_grassland", N, "Piętro alpejskie", "Alpine Grassland", 0.7, 0.8, 0x4D8090, 0x79C05A, 0x59AE30, 0xA36D46),
    d("sea", W, "Morze", "Baltic Sea", 0.72, 0.6, 0x3A6A7A, 0x85BE5C, 0x67AC33, 0xA37246),
    d("lagoon", W, "Zalew", "Coastal Lagoon", 0.72, 0.8, 0x5B7A5A, 0x78C058, 0x56AF2E, 0xA36D46),
    d("river", W, "Rzeka", "River", 0.7, 0.8, 0x4A6E5E, 0x79C05A, 0x59AE30, 0xA36D46),
    d("stream", W, "Potok", "Mountain Stream", 0.7, 0.8, 0x4C7879, 0x79C05A, 0x59AE30, 0xA36D46),
    d("lake", W, "Jezioro", "Lake", 0.7, 0.8, 0x3D6E70, 0x79C05A, 0x59AE30, 0xA36D46),
    d("dystrophic_lake", W, "Jezioro dystroficzne", "Dystrophic Lake", 0.7, 0.9, 0x3A3326, 0x73C158, 0x50B02F, 0xA36D46),
    d("subnival_rocks", N, "Piętro turni", "Subnival Rocks", 0.7, 0.6, 0x4D8090, 0x7FB862, 0x5EA738, 0xA36D46),
    d("mountain_tarn", W, "Staw tatrzański", "Mountain Tarn", 0.7, 0.8, 0x4A8498, 0x79C05A, 0x59AE30, 0xA36D46),
];

const _: () = assert!(DATA.len() == HabitatBiome::ALL.len());

impl HabitatBiome {
    /// Pine forests (coniferous sites), including the crowberry pine forest; for shares and palettes.
    pub const PINE_FORESTS: &'static [HabitatBiome] = &[
        HabitatBiome::DRY_PINE_FOREST,
        HabitatBiome::FRESH_PINE_FOREST,
        HabitatBiome::COASTAL_PINE_FOREST,
        HabitatBiome::MOIST_PINE_FOREST,
        HabitatBiome::BOG_WOODLAND,
        HabitatBiome::MIXED_PINE_FOREST,
    ];
    /// Floodplain forests (for the "no floodplain forest off the valley floor" test).
    pub const FLOODPLAIN_FORESTS: &'static [HabitatBiome] =
        &[HabitatBiome::ASH_ALDER_FOREST, HabitatBiome::WILLOW_POPLAR_FOREST, HabitatBiome::ELM_ASH_FOREST];

    #[inline]
    fn data(self) -> &'static Data {
        &DATA[self.ordinal()]
    }

    /// Identifier without a namespace (frozen).
    pub fn id(self) -> &'static str {
        self.data().id
    }

    pub fn group(self) -> Group {
        self.data().group
    }

    /// Polish name: the source of the `pl_pl` biome names (datagen).
    pub fn polish_name(self) -> &'static str {
        self.data().polish_name
    }

    /// English name: the source of the `en_us` biome names (datagen).
    pub fn english_name(self) -> &'static str {
        self.data().english_name
    }

    /// Base temperature at sea level (Java `float`).
    pub fn temperature(self) -> f32 {
        self.data().temperature
    }

    pub fn downfall(self) -> f32 {
        self.data().downfall
    }

    pub fn water_color(self) -> i32 {
        self.data().water_color
    }

    pub fn grass_color(self) -> i32 {
        self.data().grass_color
    }

    pub fn foliage_color(self) -> i32 {
        self.data().foliage_color
    }

    pub fn dry_foliage_color(self) -> i32 {
        self.data().dry_foliage_color
    }

    /// Water fog color of the dystrophic lake (#3B2A1A, §10), or -1 for the default.
    pub fn water_fog_color(self) -> i32 {
        if self == HabitatBiome::DYSTROPHIC_LAKE { 0x3B2A1A } else { -1 }
    }

    /// Background music (§10).
    pub fn music(self) -> Music {
        use HabitatBiome::*;
        match self {
            DRY_PINE_FOREST | FRESH_PINE_FOREST | COASTAL_PINE_FOREST | MOIST_PINE_FOREST | MIXED_PINE_FOREST
            | UPLAND_FIR_FOREST | MONTANE_SPRUCE_FOREST | DWARF_PINE_SCRUB => Music::OLD_GROWTH_TAIGA,
            BOG_WOODLAND | ALDER_CARR | RAISED_BOG | FEN => Music::SWAMP,
            ALPINE_GRASSLAND | SUBNIVAL_ROCKS => Music::MEADOW,
            _ => {
                if self.is_forest() {
                    Music::FOREST
                } else {
                    Music::DEFAULT
                }
            }
        }
    }

    /// Natural spawn profile (§10).
    pub fn spawns(self) -> Spawns {
        use HabitatBiome::*;
        match self {
            ALDER_CARR => Spawns::WET_FOREST,
            WET_MEADOW | HAY_MEADOW | ARABLE_LAND | ALPINE_GRASSLAND => Spawns::OPEN,
            RAISED_BOG | FEN | REEDBED => Spawns::WETLAND,
            HEATH | WILLOW_SCRUB | BEACH | WHITE_DUNE | GRAY_DUNE | SUBNIVAL_ROCKS => Spawns::SPARSE,
            RIVER | STREAM => Spawns::RIVER,
            LAGOON | LAKE | DYSTROPHIC_LAKE | MOUNTAIN_TARN => Spawns::LAKE,
            SEA => Spawns::SEA,
            _ => Spawns::FOREST,
        }
    }

    /// `gameplay/increased_fire_burnout`: alder carr, floodplain forests, peatlands and reedbed (§10).
    pub fn increased_fire_burnout(self) -> bool {
        use HabitatBiome::*;
        matches!(
            self,
            BOG_WOODLAND | ALDER_CARR | ASH_ALDER_FOREST | WILLOW_POPLAR_FOREST | ELM_ASH_FOREST | GRAY_ALDER_FOREST | RAISED_BOG
                | FEN | REEDBED
        )
    }

    /// Bone meal carrier at the end of step 9 (§8.1).
    pub fn bone_meal(self) -> BoneMeal {
        use HabitatBiome::*;
        match self {
            MONTANE_BEECH_FOREST | MONTANE_SPRUCE_FOREST | DWARF_PINE_SCRUB | ALPINE_GRASSLAND | SUBNIVAL_ROCKS => BoneMeal::MOUNTAIN,
            BOG_WOODLAND | ALDER_CARR | ASH_ALDER_FOREST | WILLOW_POPLAR_FOREST | ELM_ASH_FOREST | GRAY_ALDER_FOREST | RAISED_BOG
            | FEN | REEDBED | WILLOW_SCRUB | WET_MEADOW => BoneMeal::WETLAND,
            HEATH | HAY_MEADOW | ARABLE_LAND | BEACH | WHITE_DUNE | GRAY_DUNE => BoneMeal::MEADOW,
            _ => {
                if self.is_water() {
                    BoneMeal::WETLAND
                } else {
                    BoneMeal::FOREST
                }
            }
        }
    }

    /// Montane biomes in `#minecraft:is_mountain` (decision M2-C, §10).
    pub fn is_mountain(self) -> bool {
        use HabitatBiome::*;
        matches!(self, MONTANE_BEECH_FOREST | MONTANE_SPRUCE_FOREST | DWARF_PINE_SCRUB | ALPINE_GRASSLAND | SUBNIVAL_ROCKS)
    }

    /// Biome with the given identifier (without a namespace), or `None`.
    pub fn by_id(id: &str) -> Option<HabitatBiome> {
        HabitatBiome::ALL.iter().copied().find(|b| b.id() == id)
    }

    pub fn is_forest(self) -> bool {
        self.group() == Group::FOREST
    }

    pub fn is_water(self) -> bool {
        self.group() == Group::WATER
    }

    pub fn is_pine_forest(self) -> bool {
        HabitatBiome::PINE_FORESTS.contains(&self)
    }
}
