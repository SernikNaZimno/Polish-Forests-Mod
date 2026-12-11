//! `polishforests:glacial_erratics` (step 2, feature index 1 after `minecraft:amethyst_geode` in every biome of the
//! Poland source): Java's placed feature (`rarity_filter` 1 in 6, `in_square`, `heightmap OCEAN_FLOOR_WG`, the
//! `polishforests:habitat` filter with mountain influence at most 0.3 and the soils of the moraine uplands, `biome`) over
//! `weighted_random_selector` of three vanilla `block_blob`s (granite 5, diorite 2, mossy cobblestone 3; can be placed
//! on `#minecraft:forest_rock_can_place_on`). Horizon has no external placement modifier, so the bundle runs the whole
//! chain in its own pass with the vanilla decoration seed of the feature (`setDecorationSeed`, `setFeatureSeed(1, 2)`):
//! the same random draws as Java.
//!
//! Differences: the heightmap is the terrain top of the chunk plan (Java reads `OCEAN_FLOOR_WG` at step 2, before the
//! structures; the bundle runs after Horizon's vanilla decoration placed them), and Horizon has no blocked columns.

use super::blocks::BlockKey;
use super::data;
use super::decoration::{ObjectWorld, tags};
use super::habitats::Around;
use super::random::WorldgenRandom;
use pf_core::stand::habitat_match::HabitatMatch;
use pf_core::stand::palette;
use pf_core::json::Json;
use std::sync::OnceLock;

/// The feature's place in the decoration order (step `UNDERGROUND_STRUCTURES` = 2, index 1).
pub const INDEX: i32 = 1;
pub const STEP: i32 = 2;

/// The block of each blob with its weight (Java `glacial_erratics.json`).
pub const BLOBS: [(&str, i32); 3] = [("minecraft:granite", 5), ("minecraft:diorite", 2), ("minecraft:mossy_cobblestone", 3)];

/// The vanilla block tag the blobs stand on.
pub const CAN_PLACE_ON: &str = "minecraft:forest_rock_can_place_on";

struct Filter {
    chance: i32,
    max_mountain_influence: f32,
    matcher: HabitatMatch,
}

/// The rarity and the habitat condition, read from the Java placed feature.
fn filter() -> &'static Filter {
    static F: OnceLock<Filter> = OnceLock::new();
    F.get_or_init(|| {
        let placed = Json::parse(data::GLACIAL_ERRATICS_PLACED).expect("the placed feature is JSON");
        let mut f = Filter { chance: 1, max_mountain_influence: 1.0, matcher: HabitatMatch::ANY };
        for m in placed.get("placement").and_then(Json::as_array).expect("a placement list") {
            match m.get("type").and_then(Json::as_str) {
                Some("minecraft:rarity_filter") => f.chance = m.get("chance").and_then(Json::as_i64).unwrap_or(1) as i32,
                Some("polishforests:habitat") => {
                    f.max_mountain_influence = m.get("max_mountain_influence").and_then(Json::as_f32).unwrap_or(1.0);
                    f.matcher = palette::matcher(m).expect("the habitat condition of the erratics");
                }
                _ => {}
            }
        }
        f
    })
}

/// Places the erratics of chunk (chunk_x, chunk_z); the number of blobs written (0 or 1).
pub fn place<W: ObjectWorld>(around: &Around, w: &mut W, chunk_x: i32, chunk_z: i32) -> Result<u32, W::Error> {
    let f = filter();
    let mut random = WorldgenRandom::new(0);
    let decoration = random.set_decoration_seed(w.seed(), chunk_x * 16, chunk_z * 16);
    random.set_feature_seed(decoration, INDEX, STEP);
    // rarity_filter
    if !(random.next_float() < 1.0 / f.chance as f32) {
        return Ok(0);
    }
    // in_square
    let x = chunk_x * 16 + random.next_int_bound(16);
    let z = chunk_z * 16 + random.next_int_bound(16);
    // heightmap OCEAN_FLOOR_WG: the first block above the terrain
    let habitats = around.own();
    let i = ((x & 15) << 4 | (z & 15)) as usize;
    let y = habitats.top[i] as i32 + 1;
    if y <= w.min_y() {
        return Ok(0);
    }
    // polishforests:habitat
    if habitats.mountain_influence > f.max_mountain_influence || !f.matcher.matches(habitats.codes[i]) {
        return Ok(0);
    }
    // minecraft:biome passes: every biome of the source lists the feature.
    // weighted_random_selector
    let total: i32 = BLOBS.iter().map(|b| b.1).sum();
    let mut pick = random.next_int_bound(total);
    let mut block = BLOBS[0].0;
    for (b, weight) in BLOBS {
        if pick < weight {
            block = b;
            break;
        }
        pick -= weight;
    }
    Ok(block_blob(w, &mut random, [x, y, z], &BlockKey::of(block))? as u32)
}

/// Vanilla `BlockBlobFeature.place`: down to the first block above a `can_place_on` block, then three spheres of radius
/// (rx + ry + rz) · 0.333 + 0.5 around a centre that wanders by -1..0 in each axis.
pub fn block_blob<W: ObjectWorld>(w: &mut W, random: &mut WorldgenRandom, mut origin: [i32; 3], state: &BlockKey) -> Result<bool, W::Error> {
    let floor = w.min_y() + 3;
    while origin[1] > floor {
        let below = [origin[0], origin[1] - 1, origin[2]];
        if w.is(below, CAN_PLACE_ON)? {
            break;
        }
        origin = below;
    }
    if origin[1] <= floor {
        return Ok(false);
    }
    for _ in 0..3 {
        let r = [random.next_int_bound(2), random.next_int_bound(2), random.next_int_bound(2)];
        let radius = (r[0] + r[1] + r[2]) as f32 * 0.333 + 0.5;
        let limit = (radius * radius) as f64;
        for dz in -r[2]..=r[2] {
            for dy in -r[1]..=r[1] {
                for dx in -r[0]..=r[0] {
                    if (dx * dx + dy * dy + dz * dz) as f64 <= limit {
                        w.set([origin[0] + dx, origin[1] + dy, origin[2] + dz], state)?;
                    }
                }
            }
        }
        origin[0] += -1 + random.next_int_bound(2);
        origin[1] -= random.next_int_bound(2);
        origin[2] += -1 + random.next_int_bound(2);
    }
    Ok(true)
}

/// Whether a block is in `#minecraft:forest_rock_can_place_on` (vanilla: the dirt and the overworld base stones; the
/// mod adds the four Tatra rocks), for the test world.
pub fn can_place_on(name: &str) -> bool {
    let path = name.split_once(':').map_or(name, |(_, p)| p);
    super::decoration::map_tag(name, tags::DIRT)
        || matches!(path, "stone" | "granite" | "diorite" | "andesite" | "tuff" | "deepslate")
        || matches!(name, "polishforests:tatra_granite" | "polishforests:gneiss" | "polishforests:limestone" | "polishforests:dolomite")
}
