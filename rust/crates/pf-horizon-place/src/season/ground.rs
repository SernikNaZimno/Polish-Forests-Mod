//! The herb layer through the year (Java `GroundPhases`, step V13, decision PW-8 (a)): what the client draws of a herb
//! at a color step (in flower, leaves only, nothing while withdrawn underground), the seasonal tints of the bilberry, the
//! bracken and the lily of the valley over the raw grass color of the biome, and the bilberry's fruit draws. The block
//! states do not change (except the bilberry's `berries`, [`super::fruit`]); a withdrawn plant has no outline either
//! (rule R12: `SeasonalPlantBlock`, `SeasonalHerbBlock`, `SeasonalTallHerbBlock`, `ClimberBlock` and, in the Polska
//! world, the vanilla lily of the valley through `FlowerBlockMixin`).
//!
//! Positions are in color steps from 1 March; every plant shifts its dates by a jitter from its column ([`shift`]: −1,
//! −1/3, +1/3 or +1 step), so a carpet changes over about two decades. The constants are Java's.

use super::calendar::{SubSeason, STEPS};
use super::foliage::{self, Key};

/// The ground plants of the mod (Java `block.GroundPlant`; order and ids frozen).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(non_camel_case_types)]
#[repr(u8)]
pub enum GroundPlant {
    BILBERRY,
    WOOD_ANEMONE,
    HEPATICA,
    NEEDLE_LITTER,
    BRACKEN,
    SWEET_WOODRUFF,
    HAIRY_WOOD_RUSH,
    WOOD_SORREL,
    CORALROOT,
    MARSH_MARIGOLD,
    YELLOW_IRIS,
    TUSSOCK_SEDGE,
    MARSH_FERN,
    NETTLE,
    GLANDULAR_TOOTHWORT,
    WHITE_WOOD_RUSH,
    PERENNIAL_HONESTY,
    REINDEER_LICHEN,
    HEATHER,
    CROWBERRY,
    BOG_BILBERRY,
    LABRADOR_TEA,
    PURPLE_MOOR_GRASS,
    REED_CANARY_GRASS,
    LESSER_CELANDINE,
    WILD_GARLIC,
    HOP,
    ALPINE_COLTSFOOT,
    HAIRY_SMALL_REED,
    ALPINE_LADY_FERN,
    BUTTERBUR,
    THREE_LEAVED_RUSH,
    TWO_ROWED_OREOCHLOA,
    TATRA_MOOR_GRASS,
    VARIEGATED_FESCUE,
    EDELWEISS,
    CLUSIUS_GENTIAN,
    LEAST_WILLOW,
    ROCK_LICHEN,
    TALL_NETTLE,
    TALL_YELLOW_IRIS,
}

/// The block class of a ground plant (`GroundPlant.Kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum Kind {
    BERRY_SHRUB,
    SEASONAL,
    COVER,
    TALL,
    HERB,
    CLIMBER,
    TALL_HERB,
}

impl GroundPlant {
    pub const ALL: [GroundPlant; 41] = {
        use GroundPlant::*;
        [
            BILBERRY, WOOD_ANEMONE, HEPATICA, NEEDLE_LITTER, BRACKEN, SWEET_WOODRUFF, HAIRY_WOOD_RUSH, WOOD_SORREL, CORALROOT,
            MARSH_MARIGOLD, YELLOW_IRIS, TUSSOCK_SEDGE, MARSH_FERN, NETTLE, GLANDULAR_TOOTHWORT, WHITE_WOOD_RUSH,
            PERENNIAL_HONESTY, REINDEER_LICHEN, HEATHER, CROWBERRY, BOG_BILBERRY, LABRADOR_TEA, PURPLE_MOOR_GRASS,
            REED_CANARY_GRASS, LESSER_CELANDINE, WILD_GARLIC, HOP, ALPINE_COLTSFOOT, HAIRY_SMALL_REED, ALPINE_LADY_FERN,
            BUTTERBUR, THREE_LEAVED_RUSH, TWO_ROWED_OREOCHLOA, TATRA_MOOR_GRASS, VARIEGATED_FESCUE, EDELWEISS,
            CLUSIUS_GENTIAN, LEAST_WILLOW, ROCK_LICHEN, TALL_NETTLE, TALL_YELLOW_IRIS,
        ]
    };

    pub fn ordinal(self) -> usize {
        self as usize
    }

    /// `kind()`.
    pub fn kind(self) -> Kind {
        use GroundPlant::*;
        match self {
            BILBERRY | BOG_BILBERRY => Kind::BERRY_SHRUB,
            NEEDLE_LITTER | REINDEER_LICHEN | ROCK_LICHEN => Kind::COVER,
            BRACKEN => Kind::TALL,
            YELLOW_IRIS | TUSSOCK_SEDGE | MARSH_FERN | NETTLE | PERENNIAL_HONESTY | LABRADOR_TEA | PURPLE_MOOR_GRASS
            | REED_CANARY_GRASS | HAIRY_SMALL_REED | ALPINE_LADY_FERN | BUTTERBUR | THREE_LEAVED_RUSH | TWO_ROWED_OREOCHLOA
            | TATRA_MOOR_GRASS | VARIEGATED_FESCUE => Kind::HERB,
            HOP => Kind::CLIMBER,
            TALL_NETTLE | TALL_YELLOW_IRIS => Kind::TALL_HERB,
            _ => Kind::SEASONAL,
        }
    }

    /// `id()`: the block id path (`polishforests:<id>`).
    pub fn id(self) -> String {
        format!("{self:?}").to_ascii_lowercase()
    }

    /// The plant of a block id (`polishforests:wood_anemone`, with or without the namespace).
    pub fn of(name: &str) -> Option<GroundPlant> {
        let path = name.strip_prefix("polishforests:").unwrap_or(name);
        GroundPlant::ALL.iter().copied().find(|g| g.id() == path)
    }

    /// `phases()`: the plant whose phases the block shows (a tall herb shows its one-block plant's).
    pub fn phases(self) -> GroundPlant {
        match self {
            GroundPlant::TALL_NETTLE => GroundPlant::NETTLE,
            GroundPlant::TALL_YELLOW_IRIS => GroundPlant::YELLOW_IRIS,
            g => g,
        }
    }
}

/// What the client draws of a herb (`GroundPhases.Look`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum Look {
    /// Nothing: the plant has withdrawn underground (rhizome, tuber); no outline either.
    NONE,
    /// Leaves only (the `<plant>_leaves` models).
    LEAVES,
    /// The full model of the block.
    FULL,
    /// The full model with the flowers overlay (the bilberry in bloom, fertile plants only).
    FLOWERING,
}

pub const ANEMONE_SHOOTS: f64 = 1.0;
pub const ANEMONE_FLOWERS: f64 = 2.3;
pub const ANEMONE_FLOWERS_END: f64 = 6.7;
pub const ANEMONE_GONE: f64 = 9.7;
pub const HEPATICA_FLOWERS: f64 = 0.6;
pub const HEPATICA_FLOWERS_END: f64 = 4.4;
pub const BILBERRY_FLOWERS: f64 = 5.8;
pub const BILBERRY_FLOWERS_END: f64 = 8.6;
pub const LILY_SHOOTS: f64 = 5.0;
pub const LILY_FLOWERS: f64 = 6.2;
pub const LILY_FLOWERS_END: f64 = 8.8;
pub const LILY_GONE: f64 = 20.7;
pub const WOODRUFF_SHOOTS: f64 = 3.0;
pub const WOODRUFF_FLOWERS: f64 = 6.0;
pub const WOODRUFF_FLOWERS_END: f64 = 9.0;
pub const WOODRUFF_GONE: f64 = 23.5;
pub const WOOD_RUSH_FLOWERS: f64 = 4.0;
pub const WOOD_RUSH_FLOWERS_END: f64 = 9.0;
pub const SORREL_FLOWERS: f64 = 4.5;
pub const SORREL_FLOWERS_END: f64 = 9.0;
pub const CORALROOT_SHOOTS: f64 = 4.5;
pub const CORALROOT_FLOWERS: f64 = 5.5;
pub const CORALROOT_FLOWERS_END: f64 = 7.8;
pub const CORALROOT_GONE: f64 = 11.5;
pub const MARIGOLD_SHOOTS: f64 = 1.5;
pub const MARIGOLD_FLOWERS: f64 = 2.8;
pub const MARIGOLD_FLOWERS_END: f64 = 7.5;
pub const MARIGOLD_GONE: f64 = 24.5;
pub const IRIS_SHOOTS: f64 = 4.5;
pub const IRIS_FLOWERS: f64 = 8.5;
pub const IRIS_FLOWERS_END: f64 = 12.0;
pub const IRIS_GONE: f64 = 24.5;
pub const SEDGE_FLOWERS: f64 = 6.0;
pub const SEDGE_FLOWERS_END: f64 = 10.0;
pub const FERN_SHOOTS: f64 = 7.5;
pub const FERN_YELLOW: f64 = 22.5;
pub const FERN_GONE: f64 = 24.5;
pub const NETTLE_SHOOTS: f64 = 4.5;
pub const NETTLE_FLOWERS: f64 = 12.0;
pub const NETTLE_FLOWERS_END: f64 = 18.0;
pub const NETTLE_GONE: f64 = 24.5;
pub const TOOTHWORT_SHOOTS: f64 = 2.5;
pub const TOOTHWORT_FLOWERS: f64 = 4.2;
pub const TOOTHWORT_FLOWERS_END: f64 = 7.5;
pub const TOOTHWORT_GONE: f64 = 10.5;
pub const WHITE_WOOD_RUSH_FLOWERS: f64 = 9.0;
pub const WHITE_WOOD_RUSH_FLOWERS_END: f64 = 15.0;
pub const HONESTY_SHOOTS: f64 = 3.0;
pub const HONESTY_FLOWERS: f64 = 7.5;
pub const HONESTY_FLOWERS_END: f64 = 12.0;
pub const HONESTY_GONE: f64 = 24.5;
pub const HEATHER_FLOWERS: f64 = 15.5;
pub const HEATHER_FLOWERS_END: f64 = 21.5;
pub const CROWBERRY_FRUIT: f64 = 12.5;
pub const CROWBERRY_FRUIT_END: f64 = 24.5;
pub const LEDUM_FLOWERS: f64 = 8.0;
pub const LEDUM_FLOWERS_END: f64 = 11.5;
pub const MOLINIA_SHOOTS: f64 = 5.0;
pub const MOLINIA_FLOWERS: f64 = 12.0;
pub const MOLINIA_FLOWERS_END: f64 = 21.0;
pub const MOLINIA_GONE: f64 = 27.0;
pub const PHALARIS_SHOOTS: f64 = 4.0;
pub const PHALARIS_FLOWERS: f64 = 9.5;
pub const PHALARIS_FLOWERS_END: f64 = 15.0;
pub const PHALARIS_GONE: f64 = 26.5;
pub const CELANDINE_SHOOTS: f64 = 0.5;
pub const CELANDINE_FLOWERS: f64 = 2.0;
pub const CELANDINE_FLOWERS_END: f64 = 5.5;
pub const CELANDINE_GONE: f64 = 9.0;
pub const GARLIC_SHOOTS: f64 = 1.5;
pub const GARLIC_FLOWERS: f64 = 5.0;
pub const GARLIC_FLOWERS_END: f64 = 8.5;
pub const GARLIC_GONE: f64 = 10.5;
pub const HOP_SHOOTS: f64 = 4.5;
pub const HOP_CONES: f64 = 17.0;
pub const HOP_CONES_END: f64 = 22.0;
pub const HOP_GONE: f64 = 24.5;
pub const COLTSFOOT_FLOWERS: f64 = 10.5;
pub const COLTSFOOT_FLOWERS_END: f64 = 14.5;
pub const SMALL_REED_SHOOTS: f64 = 6.0;
pub const SMALL_REED_FLOWERS: f64 = 12.5;
pub const SMALL_REED_FLOWERS_END: f64 = 18.5;
pub const SMALL_REED_GONE: f64 = 26.5;
pub const LADY_FERN_SHOOTS: f64 = 8.5;
pub const LADY_FERN_YELLOW: f64 = 19.5;
pub const LADY_FERN_GONE: f64 = 23.5;
pub const BUTTERBUR_FLOWERS: f64 = 1.5;
pub const BUTTERBUR_FLOWERS_END: f64 = 5.0;
pub const BUTTERBUR_GONE: f64 = 23.5;
pub const RUSH_GREEN: f64 = 9.5;
pub const RUSH_RUSTY: f64 = 19.5;
pub const OREOCHLOA_FLOWERS: f64 = 9.0;
pub const OREOCHLOA_FLOWERS_END: f64 = 13.5;
pub const SESLERIA_FLOWERS: f64 = 7.0;
pub const SESLERIA_FLOWERS_END: f64 = 11.5;
pub const FESCUE_FLOWERS: f64 = 12.0;
pub const FESCUE_FLOWERS_END: f64 = 18.0;
pub const EDELWEISS_SHOOTS: f64 = 9.0;
pub const EDELWEISS_FLOWERS: f64 = 13.5;
pub const EDELWEISS_FLOWERS_END: f64 = 18.0;
pub const EDELWEISS_GONE: f64 = 23.0;
pub const GENTIAN_FLOWERS: f64 = 8.5;
pub const GENTIAN_FLOWERS_END: f64 = 12.5;
pub const WILLOW_SHOOTS: f64 = 9.0;
pub const WILLOW_CATKINS_END: f64 = 12.5;
pub const WILLOW_GONE: f64 = 21.0;

/// A key of a tint curve (`GroundPhases.Key`): position, target color, weight of the target over the raw grass color.
const fn key(at: f64, target: u32, weight: f64) -> Key {
    Key { at, target, weight }
}

const BILBERRY_WINTER: u32 = 0x6F6440;
const BILBERRY_KEYS: [Key; 7] = [
    key(3.6, BILBERRY_WINTER, 0.55),
    key(5.0, 0xA4C85A, 0.5),
    key(9.0, 0, 0.0),
    key(20.5, 0, 0.0),
    key(22.2, 0xB5452F, 0.75),
    key(24.0, 0x8E3E2E, 0.75),
    key(26.0, BILBERRY_WINTER, 0.55),
];
const BRACKEN_DEAD: u32 = 0x7A5634;
const BRACKEN_KEYS: [Key; 7] = [
    key(6.0, BRACKEN_DEAD, 0.85),
    key(7.6, 0x8CB84A, 0.5),
    key(9.2, 0, 0.0),
    key(19.2, 0, 0.0),
    key(21.0, 0xB08A3C, 0.7),
    key(22.5, 0x8E5B2E, 0.85),
    key(24.5, BRACKEN_DEAD, 0.85),
];
const LILY_KEYS: [Key; 5] = [
    key(LILY_SHOOTS, 0x86B861, 0.3),
    key(9.0, 0, 0.0),
    key(17.6, 0, 0.0),
    key(19.3, 0xC9B451, 0.7),
    key(LILY_GONE, 0xA9893F, 0.8),
];

/// `GroundPhases.shift`: the jitter of a plant's dates from its column, −1, −1/3, +1/3 or +1 color step.
pub fn shift(x: i32, z: i32) -> f64 {
    let h = (x as i64).wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64) ^ (z as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F_u64 as i64);
    let mut h = h as u64;
    h = (h ^ (h >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    ((h >> 62) as i32 as f64 - 1.5) * (2.0 / 3.0)
}

/// `GroundPhases.position`: the position of a plant at a color step, the middle of the step shifted by its jitter, in
/// [0, 36).
pub fn position(step: i32, x: i32, z: i32) -> f64 {
    foliage::cyclic(step.rem_euclid(STEPS) as f64 + 0.5 + shift(x, z))
}

/// In flower in [flowers, end), leaves in [shoots, gone), else nothing.
fn geophyte(at: f64, flowers: f64, end: f64, shoots: f64, gone: f64) -> Look {
    if at >= flowers && at < end {
        Look::FULL
    } else if at >= shoots && at < gone {
        Look::LEAVES
    } else {
        Look::NONE
    }
}

/// In flower in [flowers, end), evergreen leaves otherwise.
fn evergreen(at: f64, flowers: f64, end: f64) -> Look {
    if at >= flowers && at < end {
        Look::FULL
    } else {
        Look::LEAVES
    }
}

/// `GroundPhases.look`: what the client draws of a herb at a color step (the plants without phases: [`Look::FULL`]).
pub fn look(plant: GroundPlant, step: i32, x: i32, z: i32) -> Look {
    use GroundPlant::*;
    if plant.phases() != plant {
        // Step C3: the tall forms show the phases of their one-block plant (both halves alike: the same column).
        return look(plant.phases(), step, x, z);
    }
    let at = position(step, x, z);
    match plant {
        WOOD_ANEMONE => geophyte(at, ANEMONE_FLOWERS, ANEMONE_FLOWERS_END, ANEMONE_SHOOTS, ANEMONE_GONE),
        HEPATICA => evergreen(at, HEPATICA_FLOWERS, HEPATICA_FLOWERS_END),
        BILBERRY | BOG_BILBERRY => {
            if at >= BILBERRY_FLOWERS && at < BILBERRY_FLOWERS_END {
                Look::FLOWERING
            } else {
                Look::FULL
            }
        }
        SWEET_WOODRUFF => geophyte(at, WOODRUFF_FLOWERS, WOODRUFF_FLOWERS_END, WOODRUFF_SHOOTS, WOODRUFF_GONE),
        HAIRY_WOOD_RUSH => evergreen(at, WOOD_RUSH_FLOWERS, WOOD_RUSH_FLOWERS_END),
        WOOD_SORREL => evergreen(at, SORREL_FLOWERS, SORREL_FLOWERS_END),
        CORALROOT => geophyte(at, CORALROOT_FLOWERS, CORALROOT_FLOWERS_END, CORALROOT_SHOOTS, CORALROOT_GONE),
        MARSH_MARIGOLD => geophyte(at, MARIGOLD_FLOWERS, MARIGOLD_FLOWERS_END, MARIGOLD_SHOOTS, MARIGOLD_GONE),
        YELLOW_IRIS => geophyte(at, IRIS_FLOWERS, IRIS_FLOWERS_END, IRIS_SHOOTS, IRIS_GONE),
        TUSSOCK_SEDGE => evergreen(at, SEDGE_FLOWERS, SEDGE_FLOWERS_END),
        // The marsh fern has no flowers: its full model are the green fronds, the leaves model the dying ones.
        MARSH_FERN => geophyte(at, FERN_SHOOTS, FERN_YELLOW, FERN_YELLOW, FERN_GONE),
        NETTLE => geophyte(at, NETTLE_FLOWERS, NETTLE_FLOWERS_END, NETTLE_SHOOTS, NETTLE_GONE),
        GLANDULAR_TOOTHWORT => geophyte(at, TOOTHWORT_FLOWERS, TOOTHWORT_FLOWERS_END, TOOTHWORT_SHOOTS, TOOTHWORT_GONE),
        WHITE_WOOD_RUSH => evergreen(at, WHITE_WOOD_RUSH_FLOWERS, WHITE_WOOD_RUSH_FLOWERS_END),
        PERENNIAL_HONESTY => geophyte(at, HONESTY_FLOWERS, HONESTY_FLOWERS_END, HONESTY_SHOOTS, HONESTY_GONE),
        HEATHER => evergreen(at, HEATHER_FLOWERS, HEATHER_FLOWERS_END),
        CROWBERRY => evergreen(at, CROWBERRY_FRUIT, CROWBERRY_FRUIT_END),
        LABRADOR_TEA => evergreen(at, LEDUM_FLOWERS, LEDUM_FLOWERS_END),
        PURPLE_MOOR_GRASS => geophyte(at, MOLINIA_FLOWERS, MOLINIA_FLOWERS_END, MOLINIA_SHOOTS, MOLINIA_GONE),
        REED_CANARY_GRASS => geophyte(at, PHALARIS_FLOWERS, PHALARIS_FLOWERS_END, PHALARIS_SHOOTS, PHALARIS_GONE),
        LESSER_CELANDINE => geophyte(at, CELANDINE_FLOWERS, CELANDINE_FLOWERS_END, CELANDINE_SHOOTS, CELANDINE_GONE),
        WILD_GARLIC => geophyte(at, GARLIC_FLOWERS, GARLIC_FLOWERS_END, GARLIC_SHOOTS, GARLIC_GONE),
        HOP => geophyte(at, HOP_CONES, HOP_CONES_END, HOP_SHOOTS, HOP_GONE),
        ALPINE_COLTSFOOT => evergreen(at, COLTSFOOT_FLOWERS, COLTSFOOT_FLOWERS_END),
        HAIRY_SMALL_REED => geophyte(at, SMALL_REED_FLOWERS, SMALL_REED_FLOWERS_END, SMALL_REED_SHOOTS, SMALL_REED_GONE),
        ALPINE_LADY_FERN => geophyte(at, LADY_FERN_SHOOTS, LADY_FERN_YELLOW, LADY_FERN_YELLOW, LADY_FERN_GONE),
        BUTTERBUR => geophyte(at, BUTTERBUR_FLOWERS, BUTTERBUR_FLOWERS_END, BUTTERBUR_FLOWERS_END, BUTTERBUR_GONE),
        THREE_LEAVED_RUSH => evergreen(at, RUSH_GREEN, RUSH_RUSTY),
        TWO_ROWED_OREOCHLOA => evergreen(at, OREOCHLOA_FLOWERS, OREOCHLOA_FLOWERS_END),
        TATRA_MOOR_GRASS => evergreen(at, SESLERIA_FLOWERS, SESLERIA_FLOWERS_END),
        VARIEGATED_FESCUE => evergreen(at, FESCUE_FLOWERS, FESCUE_FLOWERS_END),
        EDELWEISS => geophyte(at, EDELWEISS_FLOWERS, EDELWEISS_FLOWERS_END, EDELWEISS_SHOOTS, EDELWEISS_GONE),
        CLUSIUS_GENTIAN => evergreen(at, GENTIAN_FLOWERS, GENTIAN_FLOWERS_END),
        LEAST_WILLOW => geophyte(at, WILLOW_SHOOTS, WILLOW_CATKINS_END, WILLOW_CATKINS_END, WILLOW_GONE),
        NEEDLE_LITTER | BRACKEN | REINDEER_LICHEN | ROCK_LICHEN | TALL_NETTLE | TALL_YELLOW_IRIS => Look::FULL,
    }
}

/// `GroundPhases.withdrawn`: whether a herb has withdrawn underground at a color step (no model and no outline, R12;
/// the blocks answer false where the getter is not a level: generation, meshing).
pub fn withdrawn(plant: GroundPlant, step: i32, x: i32, z: i32) -> bool {
    look(plant, step, x, z) == Look::NONE
}

/// `GroundPhases.lilyOfTheValley`: the vanilla lily of the valley in the Polska world, the full vanilla model in flower,
/// its own leaves model or nothing (from October to the end of April; `FlowerBlockMixin` then empties its shape).
pub fn lily_of_the_valley(step: i32, x: i32, z: i32) -> Look {
    let at = position(step, x, z);
    if at >= LILY_FLOWERS && at < LILY_FLOWERS_END {
        Look::FULL
    } else if at >= LILY_SHOOTS && at < LILY_GONE {
        Look::LEAVES
    } else {
        Look::NONE
    }
}

/// `GroundPhases.lilyColor`: the color of the lily of the valley leaves over the raw grass color of the biome.
pub fn lily_color(step: i32, x: i32, z: i32, raw: u32) -> u32 {
    foliage::curve_color(&LILY_KEYS, position(step, x, z), raw & 0xFFFFFF)
}

/// `GroundPhases.bilberryColor`: the color of the bilberry leaves (fresh green in spring, red in October, dull
/// green-brown twigs in winter).
pub fn bilberry_color(step: i32, x: i32, z: i32, raw: u32) -> u32 {
    foliage::curve_color(&BILBERRY_KEYS, position(step, x, z), raw & 0xFFFFFF)
}

/// `GroundPhases.brackenColor`: the color of the bracken fronds (brown from mid-autumn until the new fronds).
pub fn bracken_color(step: i32, x: i32, z: i32, raw: u32) -> u32 {
    foliage::curve_color(&BRACKEN_KEYS, position(step, x, z), raw & 0xFFFFFF)
}

/// `GroundPhases.fruiting`: whether the bilberry ripens its fruit in a sub-season (July and August).
pub fn fruiting(sub: SubSeason) -> bool {
    sub == SubSeason::MID_SUMMER || sub == SubSeason::LATE_SUMMER
}

/// `GroundPhases.fertile`: whether a bilberry plant bears fruit (and flowers) at all, about two in three.
pub fn fertile(x: i32, y: i32, z: i32) -> bool {
    unit(x, y, z, 0x5EED) < 0.65
}

/// `GroundPhases.ripeAfterCatchUp`: whether a fertile plant has ripe fruit after the catch-up of a fruiting sub-season
/// (a serial per day).
pub fn ripe_after_catch_up(x: i32, y: i32, z: i32, serial: i64) -> bool {
    unit(x, y, z, 0xBE44_i64.wrapping_add(serial.wrapping_mul(0x632B_E59B_D9B4_E019))) < 0.85
}

fn unit(x: i32, y: i32, z: i32, salt: i64) -> f64 {
    let h = (x as i64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64)
        .wrapping_add((y as i64).wrapping_mul(0xD1B5_4A32_D192_ED03_u64 as i64))
        .wrapping_add((z as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F_u64 as i64))
        .wrapping_add(salt);
    let mut h = h as u64;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// The model a ground plant block shows (`ClientSeasonModels`, the looks of the wrapped models).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HerbModel {
    /// The block's own model (look `BASE`).
    Base,
    /// Nothing (look `NOTHING`).
    Nothing,
    /// The leaves models: `<plant>_leaves_<k>` of a flower bed (k = 1 … amount, turned as the bed), `<plant>_leaves`
    /// of a herb or a climber (turned to its support), `<plant>_top_leaves`/`_bottom_leaves` of a tall herb's halves,
    /// `lily_of_the_valley_leaves` of the vanilla lily.
    Leaves,
    /// The base model with `<plant>_flowers` over it (a fertile bilberry in bloom).
    Flowers,
}

/// `ClientSeasonModels` for a block of the mod's ground plants at the season's color step: the seasonal herbs, flower
/// beds, tall herbs and the climber show their phase ([`look`]); the dwarf shrubs show their flowers only on fertile
/// plants; the litters, the lichens and the bracken have no seasonal model (the bracken changes only its color).
pub fn herb_model(plant: GroundPlant, step: i32, x: i32, y: i32, z: i32) -> HerbModel {
    match plant.kind() {
        Kind::SEASONAL | Kind::HERB | Kind::TALL_HERB | Kind::CLIMBER => match look(plant, step, x, z) {
            Look::NONE => HerbModel::Nothing,
            Look::LEAVES => HerbModel::Leaves,
            _ => HerbModel::Base,
        },
        Kind::BERRY_SHRUB => {
            if look(plant, step, x, z) == Look::FLOWERING && fertile(x, y, z) {
                HerbModel::Flowers
            } else {
                HerbModel::Base
            }
        }
        Kind::COVER | Kind::TALL => HerbModel::Base,
    }
}

/// `ClientSeasonModels` for the vanilla lily of the valley: its phase in the Polska world, the vanilla model elsewhere.
pub fn lily_model(step: i32, polish_world: bool, x: i32, z: i32) -> HerbModel {
    if !polish_world {
        return HerbModel::Base;
    }
    match lily_of_the_valley(step, x, z) {
        Look::NONE => HerbModel::Nothing,
        Look::LEAVES => HerbModel::Leaves,
        _ => HerbModel::Base,
    }
}

/// The outline of a ground plant block is empty (rule R12): a withdrawn plant of the mod (`SeasonalPlantBlock`,
/// `SeasonalHerbBlock`, `SeasonalTallHerbBlock`, `ClimberBlock`: both halves of a tall herb by the lower block's column,
/// which is the same column); it can then be replaced by placing a block (`canBeReplaced`).
pub fn shape_empty(plant: GroundPlant, step: i32, x: i32, z: i32) -> bool {
    matches!(plant.kind(), Kind::SEASONAL | Kind::HERB | Kind::TALL_HERB | Kind::CLIMBER) && withdrawn(plant, step, x, z)
}

/// `FlowerBlockMixin`: the vanilla lily of the valley has no outline in the Polska world while it has withdrawn.
pub fn lily_shape_empty(step: i32, polish_world: bool, x: i32, z: i32) -> bool {
    polish_world && lily_of_the_valley(step, x, z) == Look::NONE
}
