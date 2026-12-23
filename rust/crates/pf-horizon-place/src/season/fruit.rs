//! Fruit through the year: the rowan's fruit clusters on its leaves (Java `TreeFruit`, a look of the client only) and
//! the bilberry's fruit, a server block state (`BerrySeason`, `block.BerryShrubBlock`, `SeasonalProperties`).
//!
//! The bilberry ripens in MID_SUMMER and LATE_SUMMER on its fertile plants (about two in three) through the random tick
//! of the block and drops the fruit afterwards; a chunk that was not ticked catches up once per sub-season when it is
//! loaded (the chunk stamp `polishforests:berry_season` holds the sub-season ordinal it was last brought up to date in).
//! The generation always writes the neutral state (`berries=false`, rule ZW-5).

use super::calendar::SubSeason;
use super::foliage;
use super::ground;
use super::random::GameRandom;
use pf_core::habitat::Species;

/// What the leaves of a tree show of its fruit (`TreeFruit.Look`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum FruitLook {
    NONE,
    UNRIPE,
    RIPE,
}

/// The rowan's orange fruit from mid-August, color steps from 1 March (`ROWAN_UNRIPE`).
pub const ROWAN_UNRIPE: f64 = 16.5;
/// The rowan's ripe scarlet fruit from early September (`ROWAN_RIPE`).
pub const ROWAN_RIPE: f64 = 18.8;
/// The end of the fruit, after the leaf fall (`ROWAN_END`).
pub const ROWAN_END: f64 = 23.5;
/// Share of the leaf blocks of a rowan that carry a fruit cluster, percent (`SHARE_PERCENT`).
pub const SHARE_PERCENT: i64 = 22;

/// `TreeFruit.fruiting`: whether a species shows fruit on its leaves (the rowan).
pub fn fruiting(species: Species) -> bool {
    species == Species::ROWAN
}

/// The block atlas sprite of the fruit clusters of a species (`ClientSeasonModels.fruit`: the texture of the model
/// `<species>_fruit` or `<species>_fruit_unripe`), `None` for no fruit.
pub fn sprite(species: Species, look: FruitLook) -> Option<String> {
    let suffix = match look {
        FruitLook::NONE => return None,
        FruitLook::UNRIPE => "_fruit_unripe",
        FruitLook::RIPE => "_fruit",
    };
    fruiting(species).then(|| format!("polishforests:block/{}{suffix}", species.id()))
}

/// Whether any tree of a species shows fruit at a color step (some phase of its trees does).
pub fn in_season(species: Species, step: i32) -> bool {
    fruiting(species) && (0..foliage::PHASES).any(|phase| look_at(foliage::cyclic(foliage::position(step, phase))) != FruitLook::NONE)
}

/// `TreeFruit.bearing`: whether the leaf block at a position carries a fruit cluster (a pure hash of the position).
pub fn bearing(x: i32, y: i32, z: i32) -> bool {
    let h = (x as i64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64)
        .wrapping_add((y as i64).wrapping_mul(0xD1B5_4A32_D192_ED03_u64 as i64))
        .wrapping_add((z as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F_u64 as i64))
        .wrapping_add(0xF2017);
    let mut h = h as u64;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    (h as i64).rem_euclid(100) < SHARE_PERCENT
}

/// `TreeFruit.look`: the fruit of a leaf block of a species at a color step and leaf phase, at its position.
pub fn look(species: Species, step: i32, phase: i32, x: i32, y: i32, z: i32) -> FruitLook {
    if !fruiting(species) || !bearing(x, y, z) {
        return FruitLook::NONE;
    }
    look_at(foliage::cyclic(foliage::position(step, phase)))
}

/// `TreeFruit.lookAt`: the rowan's fruit at a curve position.
pub fn look_at(at: f64) -> FruitLook {
    if at >= ROWAN_RIPE && at < ROWAN_END {
        FruitLook::RIPE
    } else if at >= ROWAN_UNRIPE && at < ROWAN_RIPE {
        FruitLook::UNRIPE
    } else {
        FruitLook::NONE
    }
}

/// The block property of the bilberry's fruit (`BerryShrubBlock.BERRIES`), the only seasonal property
/// (`SeasonalProperties`).
pub const BERRIES: &str = "berries";
/// The neutral value of [`BERRIES`] the generation writes and the determinism hashes read (`SeasonalProperties.neutral`).
pub const BERRIES_NEUTRAL: bool = false;
/// The blocks with the [`BERRIES`] property (`GroundPlant.Kind.BERRY_SHRUB`: `BerryShrubBlock`).
pub const BERRY_BLOCKS: &[&str] = &["polishforests:bilberry", "polishforests:bog_bilberry"];
/// One random tick in this many ripens the fruit of a fertile plant in the fruiting season (`BerryShrubBlock.RIPEN`).
pub const RIPEN: i32 = 12;
/// One random tick in this many drops the fruit outside the fruiting season (`BerryShrubBlock.DROP`).
pub const DROP: i32 = 4;
/// The id of the chunk stamp of the catch-up (`BerrySeason.STAMP`, a persistent int attachment).
pub const STAMP: &str = "polishforests:berry_season";
/// The work budget of the catch-up per server tick, ns (`BerrySeason.BUDGET_NANOS`).
pub const BUDGET_NANOS: i64 = 2_000_000;

/// `SeasonalProperties.seasonal`: whether a block property is seasonal.
pub fn seasonal_property(name: &str) -> bool {
    name == BERRIES
}

/// `BerryShrubBlock.randomTick`: the new value of [`BERRIES`] after a random tick, or `None` for no change. The draws
/// are Java's: `nextInt(RIPEN)` only for a fertile plant without fruit in the season, `nextInt(DROP)` only for a plant
/// with fruit outside it.
pub fn berry_random_tick<R: GameRandom>(sub: SubSeason, berries: bool, x: i32, y: i32, z: i32, random: &mut R) -> Option<bool> {
    let season = ground::fruiting(sub);
    if season && !berries && ground::fertile(x, y, z) && random.next_int(RIPEN) == 0 {
        Some(true)
    } else if !season && berries && random.next_int(DROP) == 0 {
        Some(false)
    } else {
        None
    }
}

/// `BerryShrubBlock.isValidBonemealTarget` in a level: bone meal ripens the fruit in the fruiting season only (it
/// always succeeds and sets `berries=true`).
pub fn berry_bonemeal_valid(sub: SubSeason, berries: bool) -> bool {
    !berries && ground::fruiting(sub)
}

/// `BerrySeason.catchUp`: whether a loaded chunk needs the catch-up (its stamp is not the current sub-season).
pub fn catch_up_needed(stamp: Option<i32>, now: SubSeason) -> bool {
    stamp != Some(now.ordinal() as i32)
}

/// `BerrySeason.catchUp`: the fruit a bilberry at a position has after the catch-up in a sub-season, at the world clock
/// time (the serial of the day, `clock / 24000`, varies the ripe share per day). The game side sets [`BERRIES`] where it
/// differs (flags `UPDATE_CLIENTS | UPDATE_KNOWN_SHAPE`, no neighbour shape updates) and stamps the chunk with the
/// sub-season ordinal when it found any bilberry.
pub fn catch_up_berries(now: SubSeason, clock_time: i64, x: i32, y: i32, z: i32) -> bool {
    let serial = clock_time / 24_000;
    ground::fruiting(now) && ground::fertile(x, y, z) && ground::ripe_after_catch_up(x, y, z, serial)
}
