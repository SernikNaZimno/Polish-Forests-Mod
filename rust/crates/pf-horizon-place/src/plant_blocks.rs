//! The block facts of the plants the column layers, the dead wood and the anthills write: which block families they
//! belong to (Java classes: `VegetationBlock`, `DoublePlantBlock`, `LeafLitterBlock`, `CarpetBlock`, ...), which
//! properties a state has (`HORIZONTAL_FACING`, `WATERLOGGED`) and `canSurvive` with the survival rules of the game
//! version (Minecraft 26.3, as Horizon binds them in `horizon-world/src/block_survival.rs`: a vegetation block needs
//! `#minecraft:supports_vegetation` below, leaf litter a full top below, a carpet any non-air block below, sugar cane
//! water beside its ground, ...). The block tags are asked from the world; shapes and fluids come from
//! [`super::blocks::shape`].
//!
//! Our content mod's ground plants follow their Java classes (`GroundPlant.Kind`): the dwarf shrubs (`BerryShrubBlock`)
//! and the herbs (`SeasonalHerbBlock`) are vegetation blocks, the spring geophytes (`SeasonalPlantBlock`) flower beds,
//! the litters (`GroundCoverBlock`) leaf litter, the bracken and the tall herbs double plants, the hop a climber.

use super::blocks::{shape, BlockKey};
use super::decoration::ObjectWorld;

/// The block tags the survival rules ask the world about.
pub mod tags {
    pub const SUPPORTS_VEGETATION: &str = "minecraft:supports_vegetation";
    pub const SUPPORTS_DRY_VEGETATION: &str = "minecraft:supports_dry_vegetation";
    pub const SUPPORTS_SMALL_DRIPLEAF: &str = "minecraft:supports_small_dripleaf";
    pub const SUPPORTS_BIG_DRIPLEAF: &str = "minecraft:supports_big_dripleaf";
    pub const SUPPORTS_SUGAR_CANE: &str = "minecraft:supports_sugar_cane";
    pub const SUPPORTS_SUGAR_CANE_ADJACENTLY: &str = "minecraft:supports_sugar_cane_adjacently";
    pub const SUPPORTS_LILY_PAD: &str = "minecraft:supports_lily_pad";
    pub const CANNOT_SUPPORT_SEAGRASS: &str = "minecraft:cannot_support_seagrass";
    pub const SAPLINGS: &str = "minecraft:saplings";
}

/// `GroundPlant.Kind.BERRY_SHRUB`: `BerryShrubBlock` (berries, mossy).
pub const BERRY_SHRUBS: &[&str] = &["bilberry", "bog_bilberry"];
/// `GroundPlant.Kind.SEASONAL`: `SeasonalPlantBlock`, a flower bed (facing, flower_amount).
pub const SEASONAL: &[&str] = &[
    "wood_anemone", "hepatica", "sweet_woodruff", "hairy_wood_rush", "wood_sorrel", "coralroot", "marsh_marigold",
    "glandular_toothwort", "white_wood_rush", "heather", "crowberry", "lesser_celandine", "wild_garlic", "alpine_coltsfoot",
    "edelweiss", "clusius_gentian", "least_willow",
];
/// `GroundPlant.Kind.COVER`: `GroundCoverBlock`, a leaf litter (facing, mossy, segment_amount).
pub const COVERS: &[&str] = &["needle_litter", "reindeer_lichen", "rock_lichen"];
/// `GroundPlant.Kind.HERB`: `SeasonalHerbBlock`, a vegetation block without properties.
pub const HERBS: &[&str] = &[
    "yellow_iris", "tussock_sedge", "marsh_fern", "nettle", "perennial_honesty", "labrador_tea", "purple_moor_grass",
    "reed_canary_grass", "hairy_small_reed", "alpine_lady_fern", "butterbur", "three_leaved_rush", "two_rowed_oreochloa",
    "tatra_moor_grass", "variegated_fescue",
];
/// `GroundPlant.Kind.TALL` and `TALL_HERB`: double plants (half).
pub const TALL: &[&str] = &["bracken", "tall_nettle", "tall_yellow_iris"];
/// The mod's carpets (`CarpetBlock`).
pub const CARPETS: &[&str] = &["forest_moss_carpet", "sphagnum_carpet"];

/// The survival rule of a block (`horizon-world` `SurvivalRule`, the ones our plants use).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Survival {
    /// `#minecraft:supports_vegetation` below (`VegetationBlock`).
    Vegetation,
    /// `#minecraft:supports_dry_vegetation` below (`DryVegetationBlock`).
    DryVegetation,
    /// A double plant: the lower half as a vegetation block, the upper half on its lower half.
    DoublePlant,
    /// A full top face below (`LeafLitterBlock`).
    FullBelow,
    /// Any non-air block below (`CarpetBlock`, the bottom of `MossyCarpetBlock`).
    NonAirBelow,
    SugarCane,
    LilyPad,
    Seagrass,
    SmallDripleaf,
    TallSeagrass,
    BigDripleaf,
    BigDripleafStem,
}

fn split(name: &str) -> (&str, &str) {
    name.split_once(':').unwrap_or(("minecraft", name))
}

/// The survival rule of a block, or `None` for a block no layer plants.
pub fn survival(name: &str) -> Option<Survival> {
    let (ns, path) = split(name);
    if ns == "polishforests" {
        return if BERRY_SHRUBS.contains(&path) || SEASONAL.contains(&path) || HERBS.contains(&path) {
            Some(Survival::Vegetation)
        } else if COVERS.contains(&path) {
            Some(Survival::FullBelow)
        } else if TALL.contains(&path) {
            Some(Survival::DoublePlant)
        } else if CARPETS.contains(&path) {
            Some(Survival::NonAirBelow)
        } else {
            None
        };
    }
    if ns != "minecraft" {
        return None;
    }
    Some(match path {
        "short_grass" | "fern" | "bush" | "firefly_bush" | "dandelion" | "poppy" | "blue_orchid" | "allium" | "azure_bluet"
        | "red_tulip" | "orange_tulip" | "white_tulip" | "pink_tulip" | "oxeye_daisy" | "cornflower" | "lily_of_the_valley"
        | "pink_petals" | "wildflowers" | "sweet_berry_bush" | "oak_sapling" => Survival::Vegetation,
        "short_dry_grass" | "tall_dry_grass" | "dead_bush" => Survival::DryVegetation,
        "tall_grass" | "large_fern" | "rose_bush" | "lilac" | "peony" | "sunflower" => Survival::DoublePlant,
        "leaf_litter" => Survival::FullBelow,
        "moss_carpet" | "pale_moss_carpet" => Survival::NonAirBelow,
        "sugar_cane" => Survival::SugarCane,
        "lily_pad" => Survival::LilyPad,
        "seagrass" => Survival::Seagrass,
        "small_dripleaf" => Survival::SmallDripleaf,
        "tall_seagrass" => Survival::TallSeagrass,
        "big_dripleaf" => Survival::BigDripleaf,
        "big_dripleaf_stem" => Survival::BigDripleafStem,
        _ => return None,
    })
}

/// Whether a block is a `DoublePlantBlock` (two halves).
pub fn double_plant(name: &str) -> bool {
    let (ns, path) = split(name);
    match ns {
        "polishforests" => TALL.contains(&path),
        "minecraft" => matches!(
            path,
            "tall_grass" | "large_fern" | "rose_bush" | "lilac" | "peony" | "sunflower" | "small_dripleaf" | "tall_seagrass"
                | "pitcher_plant"
        ),
        _ => false,
    }
}

/// Whether a block is a `SeasonalTallHerbBlock` (the tall nettle and the tall yellow iris of step C3).
pub fn tall_herb(name: &str) -> bool {
    matches!(name, "polishforests:tall_nettle" | "polishforests:tall_yellow_iris")
}

/// The one-block form of a tall herb (`SeasonalTallHerbBlock.oneBlock`, `GroundPlant.oneBlockForm`).
pub fn one_block_form(name: &str) -> Option<BlockKey> {
    match name {
        "polishforests:tall_nettle" => Some(BlockKey::of("polishforests:nettle")),
        "polishforests:tall_yellow_iris" => Some(BlockKey::of("polishforests:yellow_iris")),
        _ => None,
    }
}

/// Whether a block's states have `HORIZONTAL_FACING`.
pub fn horizontal_facing(name: &str) -> bool {
    let (ns, path) = split(name);
    match ns {
        "polishforests" => SEASONAL.contains(&path) || COVERS.contains(&path) || path == "hop",
        "minecraft" => matches!(
            path,
            "leaf_litter" | "pink_petals" | "wildflowers" | "small_dripleaf" | "big_dripleaf" | "big_dripleaf_stem"
        ),
        _ => false,
    }
}

/// Whether a plant block's states have `WATERLOGGED`.
pub fn waterloggable(name: &str) -> bool {
    matches!(name, "minecraft:small_dripleaf" | "minecraft:big_dripleaf" | "minecraft:big_dripleaf_stem")
}

/// The fluid of a block is water (any level; `FluidState.is(FluidTags.WATER)`).
pub fn water(k: &BlockKey) -> bool {
    k.name == "minecraft:water" || (!shape::fluid_empty(k) && k.name != "minecraft:lava")
}

/// Whether a block plant may take this place (`PlantLayerFeature.open`): air, a vine, or a climber (the hop).
pub fn open(k: &BlockKey) -> bool {
    shape::air(k) || k.is("minecraft:vine") || k.is("polishforests:hop")
}

/// `ownUnderside`: a plant that hides the ground with its own mossy underside (a moss carpet, `mossy=true`).
pub fn own_underside(k: &BlockKey) -> bool {
    matches!(k.name.as_str(), "minecraft:moss_carpet" | "minecraft:pale_moss_carpet" | "polishforests:forest_moss_carpet")
        || k.property("mossy") == Some("true")
}

fn upper(k: &BlockKey) -> bool {
    k.property("half") == Some("upper")
}

/// Whether `below` is the lower half of the double plant `k`.
fn lower_half_of(below: &BlockKey, k: &BlockKey) -> bool {
    below.name == k.name && below.property("half").is_none_or(|h| h == "lower")
}

/// `state.canSurvive(level, pos)`; `None` for a block without a known rule.
pub fn can_survive<W: ObjectWorld>(w: &mut W, pos: [i32; 3], k: &BlockKey) -> Result<Option<bool>, W::Error> {
    use tags::*;
    let Some(rule) = survival(&k.name) else {
        return Ok(None);
    };
    let below = [pos[0], pos[1] - 1, pos[2]];
    Ok(Some(match rule {
        Survival::Vegetation => w.is(below, SUPPORTS_VEGETATION)?,
        Survival::DryVegetation => w.is(below, SUPPORTS_DRY_VEGETATION)?,
        Survival::DoublePlant => {
            if upper(k) {
                lower_half_of(&*w.block(below)?, k)
            } else {
                w.is(below, SUPPORTS_VEGETATION)?
            }
        }
        Survival::FullBelow => shape::sturdy_up(&*w.block(below)?),
        Survival::NonAirBelow => !shape::air(&*w.block(below)?),
        Survival::SugarCane => {
            let b = w.block(below)?;
            if b.name == k.name {
                true
            } else if !w.is(below, SUPPORTS_SUGAR_CANE)? {
                false
            } else {
                let mut any = false;
                for (dx, dz) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                    let at = [below[0] + dx, below[1], below[2] + dz];
                    if water(&*w.block(at)?) || w.is(at, SUPPORTS_SUGAR_CANE_ADJACENTLY)? {
                        any = true;
                        break;
                    }
                }
                any
            }
        }
        Survival::LilyPad => {
            (water(&*w.block(below)?) || w.is(below, SUPPORTS_LILY_PAD)?) && shape::fluid_empty(&*w.block(pos)?)
        }
        Survival::Seagrass => shape::sturdy_up(&*w.block(below)?) && !w.is(below, CANNOT_SUPPORT_SEAGRASS)?,
        Survival::SmallDripleaf => {
            if upper(k) {
                lower_half_of(&*w.block(below)?, k)
            } else {
                w.is(below, SUPPORTS_SMALL_DRIPLEAF)? || water(&*w.block(pos)?) && w.is(below, SUPPORTS_VEGETATION)?
            }
        }
        Survival::TallSeagrass => {
            if upper(k) {
                lower_half_of(&*w.block(below)?, k)
            } else {
                shape::sturdy_up(&*w.block(below)?)
                    && !w.is(below, CANNOT_SUPPORT_SEAGRASS)?
                    && shape::water_source(&*w.block(pos)?)
            }
        }
        Survival::BigDripleaf => {
            let b = w.block(below)?;
            matches!(b.name.as_str(), "minecraft:big_dripleaf" | "minecraft:big_dripleaf_stem") || w.is(below, SUPPORTS_BIG_DRIPLEAF)?
        }
        Survival::BigDripleafStem => {
            let b = w.block(below)?;
            let a = w.block([pos[0], pos[1] + 1, pos[2]])?;
            (b.name == "minecraft:big_dripleaf_stem" || w.is(below, SUPPORTS_BIG_DRIPLEAF)?)
                && matches!(a.name.as_str(), "minecraft:big_dripleaf" | "minecraft:big_dripleaf_stem")
        }
    }))
}

/// `Direction.Plane.HORIZONTAL.getRandomDirection(random)`: north, east, south, west by `nextInt(4)`.
pub fn random_facing(random: &mut super::random::WorldgenRandom) -> &'static str {
    ["north", "east", "south", "west"][random.next_int_bound(4) as usize]
}

/// The anthill block of a number of layers (`AnthillBlock`, 1..=8).
pub fn anthill(layers: i32) -> BlockKey {
    BlockKey::of("polishforests:anthill").with("layers", layers)
}

/// `AnthillBlock.MAX_LAYERS`.
pub const ANTHILL_MAX_LAYERS: i32 = 8;

#[cfg(test)]
mod tests {
    use super::super::decoration::MapWorld;
    use super::*;

    fn world(ground: &str) -> MapWorld {
        let mut w = MapWorld { seed: 1, min_y: -64, max_y: 319, ..MapWorld::default() };
        w.blocks.insert([0, 63, 0], BlockKey::of(ground));
        w
    }

    fn survives(w: &mut MapWorld, k: &str) -> bool {
        can_survive(w, [0, 64, 0], &BlockKey::of(k)).unwrap().unwrap()
    }

    #[test]
    fn survival_of_the_plant_families() {
        let mut grass = world("minecraft:grass_block");
        for k in ["polishforests:bilberry", "polishforests:wood_anemone", "polishforests:nettle", "polishforests:bracken", "minecraft:fern", "minecraft:poppy", "minecraft:leaf_litter", "minecraft:moss_carpet", "polishforests:needle_litter"] {
            assert!(survives(&mut grass, k), "{k} on grass");
        }
        assert!(!survives(&mut grass, "minecraft:sugar_cane"), "sugar cane needs water beside its ground");
        grass.blocks.insert([1, 63, 0], BlockKey::of("minecraft:water"));
        assert!(survives(&mut grass, "minecraft:sugar_cane"));
        let mut stone = world("minecraft:stone");
        assert!(!survives(&mut stone, "polishforests:wood_anemone"));
        assert!(survives(&mut stone, "polishforests:rock_lichen"), "a litter on any full top");
        assert!(survives(&mut stone, "polishforests:sphagnum_carpet"), "a carpet on any block");
        let mut air = world("minecraft:air");
        assert!(!survives(&mut air, "minecraft:moss_carpet"));
        // Small dripleaf: in water on mud, or on clay anywhere.
        let mut mud = world("minecraft:mud");
        assert!(!survives(&mut mud, "minecraft:small_dripleaf"));
        mud.blocks.insert([0, 64, 0], BlockKey::of("minecraft:water"));
        assert!(survives(&mut mud, "minecraft:small_dripleaf"));
        assert!(survives(&mut world("minecraft:clay"), "minecraft:small_dripleaf"));
        // Seagrass on a sturdy bottom, tall seagrass also in water; a lily pad on water with nothing in its place.
        let mut sand = world("minecraft:sand");
        assert!(survives(&mut sand, "minecraft:seagrass"));
        assert!(!survives(&mut sand, "minecraft:tall_seagrass"));
        sand.blocks.insert([0, 64, 0], BlockKey::of("minecraft:water"));
        assert!(survives(&mut sand, "minecraft:tall_seagrass"));
        assert!(survives(&mut world("minecraft:water"), "minecraft:lily_pad"));
        assert!(!survives(&mut world("minecraft:dirt"), "minecraft:lily_pad"));
        // A double plant's upper half stands on its lower half.
        let mut halves = world("minecraft:grass_block");
        halves.blocks.insert([0, 64, 0], BlockKey::of("polishforests:bracken").with("half", "lower"));
        assert!(can_survive(&mut halves, [0, 65, 0], &BlockKey::of("polishforests:bracken").with("half", "upper")).unwrap().unwrap());
        assert_eq!(can_survive(&mut halves, [0, 65, 0], &BlockKey::of("polishforests:oak_trunk")).unwrap(), None);
    }

    #[test]
    fn facings_draw_four_directions() {
        let mut r = super::super::random::WorldgenRandom::new(3);
        let seen: std::collections::BTreeSet<&str> = (0..64).map(|_| random_facing(&mut r)).collect();
        assert_eq!(seen.len(), 4);
    }
}
