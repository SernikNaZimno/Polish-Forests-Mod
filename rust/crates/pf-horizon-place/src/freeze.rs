//! `minecraft:freeze_top_layer` (step 10, before the anthills) with the climate of a "Poland" world: Java's vanilla
//! `FreezeTopLayerFeature` with `Biome.shouldFreeze`/`shouldSnow`, the temperature from `BiomeTemperatureMixin`
//! (`PolandClimate`, meters above sea of the world's scale) and the freeze modes of `BiomeFreezeMixin` (the sea never
//! freezes, rivers and streams only below 0.05). Without Serene Seasons the season does not change the temperature.
//!
//! For each column of the chunk: `pos` is the first block above the highest motion-blocking block, `below` the one
//! under it, the biome the one at `pos` (the vanilla block biome zoom over the quart biomes, [`ObjectWorld::biome_quart`]).
//! A water source block at `below` colder than 0.15 becomes ice; air (or a snow layer) at `pos` colder than 0.15 where
//! a snow layer can stand becomes a snow layer, and a `snowy` block under it turns snowy. Block light is 0 during
//! generation, so the vanilla light condition always holds.

use super::blocks::{BlockKey, shape};
use super::decoration::ObjectWorld;
use super::world::PolandWorld;
use pf_core::climate;
use pf_core::habitat::habitat_biome::HabitatBiome;

/// The temperature (Java `Biome.getTemperature`) of the habitat biome `biome` at block `pos` of `world`.
pub fn temperature(world: &PolandWorld, biome: HabitatBiome, pos: [i32; 3]) -> f32 {
    climate::temperature(biome.temperature(), world.vertical(), pos[0], pos[1], pos[2])
}

/// `Biome.shouldFreeze(level, pos, false)` with `BiomeFreezeMixin`, for the habitat biome `biome` and the block `state`
/// at `pos`.
pub fn should_freeze(world: &PolandWorld, biome: HabitatBiome, pos: [i32; 3], state: &BlockKey) -> bool {
    let t = temperature(world, biome, pos);
    match biome {
        HabitatBiome::SEA => return false,
        HabitatBiome::RIVER | HabitatBiome::STREAM if t >= climate::RIVER_FREEZE_THRESHOLD => return false,
        _ => {}
    }
    t < climate::SNOW_THRESHOLD && shape::water_block_source(state)
}

/// `Biome.shouldSnow(level, pos)`: cold enough, air or a snow layer at `pos`, and a snow layer can stand on `below`.
pub fn should_snow(world: &PolandWorld, biome: HabitatBiome, pos: [i32; 3], state: &BlockKey, below: &BlockKey) -> bool {
    temperature(world, biome, pos) < climate::SNOW_THRESHOLD
        && (shape::air(state) || state.name == "minecraft:snow")
        && snow_survives_on(below)
}

/// `SnowLayerBlock.canSurvive`: never on ice, packed ice or a barrier; always on honey, soul sand and mud; else on a full
/// top face or a full snow block.
pub fn snow_survives_on(below: &BlockKey) -> bool {
    match below.name.as_str() {
        "minecraft:ice" | "minecraft:packed_ice" | "minecraft:barrier" => false,
        "minecraft:honey_block" | "minecraft:soul_sand" | "minecraft:mud" => true,
        _ => shape::sturdy_up(below),
    }
}

/// Counters of one chunk's freezing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Frozen {
    pub ice: u32,
    pub snow: u32,
}

/// Freezes the top layer of chunk (chunk_x, chunk_z).
pub fn place<W: ObjectWorld>(world: &PolandWorld, w: &mut W, chunk_x: i32, chunk_z: i32) -> Result<Frozen, W::Error> {
    let mut frozen = Frozen::default();
    let (min_y, max_y) = (w.min_y(), w.max_y());
    for i in 0..16 {
        for j in 0..16 {
            let (x, z) = (chunk_x * 16 + i, chunk_z * 16 + j);
            let y = w.motion_blocking_top(x, z)?;
            let pos = [x, y, z];
            let below = [x, y - 1, z];
            let quart = w.biome_quart(pos);
            let biome = world.quart_biome(quart[0], quart[2]);
            if below[1] >= min_y && below[1] <= max_y {
                let state = w.block(below)?;
                if should_freeze(world, biome, below, &state) {
                    w.set(below, &BlockKey::of("minecraft:ice"))?;
                    frozen.ice += 1;
                }
            }
            if y < min_y || y > max_y || below[1] < min_y {
                continue;
            }
            let state = w.block(pos)?;
            let under = w.block(below)?;
            if should_snow(world, biome, pos, &state, &under) {
                w.set(pos, &BlockKey::of("minecraft:snow"))?;
                frozen.snow += 1;
                if under.property("snowy").is_some() {
                    w.set(below, &(*under).clone().with("snowy", true))?;
                }
            }
        }
    }
    Ok(frozen)
}

/// `freeze_top_layer` with the vanilla rule over the columns whose temperature `temperature(column, pos)` gives (the
/// world type "Default + Polish Forests", Java step C2: the habitat columns at the base temperature of their vanilla
/// biome; `None` leaves a column to the vanilla decoration). Ice on a cold water source block, a snow layer on a cold
/// top where one can stand.
pub fn place_columns<W: ObjectWorld>(
    w: &mut W,
    chunk_x: i32,
    chunk_z: i32,
    temperature: impl Fn(usize, [i32; 3]) -> Option<f32>,
) -> Result<Frozen, W::Error> {
    let mut frozen = Frozen::default();
    let (min_y, max_y) = (w.min_y(), w.max_y());
    for i in 0..256usize {
        let (x, z) = (chunk_x * 16 + (i as i32 >> 4), chunk_z * 16 + (i as i32 & 15));
        let y = w.motion_blocking_top(x, z)?;
        let (pos, below) = ([x, y, z], [x, y - 1, z]);
        // The water block below is one block lower and so never colder: a warm snow spot rules out ice as well.
        if !temperature(i, pos).is_some_and(|t| t < climate::SNOW_THRESHOLD) {
            continue;
        }
        if below[1] >= min_y && below[1] <= max_y {
            let state = w.block(below)?;
            if temperature(i, below).is_some_and(|t| t < climate::SNOW_THRESHOLD) && shape::water_block_source(&state) {
                w.set(below, &BlockKey::of("minecraft:ice"))?;
                frozen.ice += 1;
            }
        }
        if y < min_y || y > max_y || below[1] < min_y {
            continue;
        }
        let state = w.block(pos)?;
        let under = w.block(below)?;
        // A column that holds its snow layer already stays as it is (Java `BorderFreeze`: the rule is idempotent).
        if shape::air(&state) && snow_survives_on(&under) {
            w.set(pos, &BlockKey::of("minecraft:snow"))?;
            frozen.snow += 1;
            if under.property("snowy").is_some() {
                w.set(below, &(*under).clone().with("snowy", true))?;
            }
        }
    }
    Ok(frozen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::decoration::MapWorld;
    use super::super::settings::PolandSettings;

    #[test]
    fn cold_water_freezes_and_snow_lies_on_full_tops() {
        let world = PolandWorld::new(1, PolandSettings::PRESET_GAMEPLAY);
        let high = [0, 700, 0];
        let low = [0, 70, 0];
        let water = BlockKey::of("minecraft:water");
        let meadow = HabitatBiome::HAY_MEADOW;
        assert!(temperature(&world, meadow, high) < climate::SNOW_THRESHOLD);
        assert!(should_freeze(&world, meadow, high, &water));
        assert!(!should_freeze(&world, meadow, low, &water));
        assert!(!should_freeze(&world, HabitatBiome::SEA, high, &water));
        assert!(!should_freeze(&world, meadow, high, &water.clone().with("level", 1)));
        let air = BlockKey::of("minecraft:air");
        assert!(should_snow(&world, meadow, high, &air, &BlockKey::of("minecraft:grass_block")));
        assert!(should_snow(&world, meadow, high, &air, &BlockKey::of("minecraft:spruce_leaves")));
        assert!(!should_snow(&world, meadow, high, &air, &BlockKey::of("minecraft:ice")));
        assert!(!should_snow(&world, meadow, high, &air, &BlockKey::of("minecraft:short_grass")));
        assert!(!should_snow(&world, meadow, low, &air, &BlockKey::of("minecraft:grass_block")));
    }

    #[test]
    fn a_cold_chunk_gets_ice_and_snow() {
        let world = PolandWorld::new(1, PolandSettings::PRESET_GAMEPLAY);
        let mut w = MapWorld { seed: 1, min_y: -64, max_y: 767, ..MapWorld::default() };
        for x in 0..16 {
            for z in 0..16 {
                let ground = if x < 8 { BlockKey::of("minecraft:grass_block").with("snowy", false) } else { BlockKey::of("minecraft:water") };
                w.blocks.insert([x, 700, z], ground);
            }
        }
        let frozen = place(&world, &mut w, 0, 0).unwrap();
        assert_eq!(frozen, Frozen { ice: 128, snow: 128 });
        assert_eq!(w.blocks[&[0, 701, 0]].name, "minecraft:snow");
        assert_eq!(w.blocks[&[0, 700, 0]].property("snowy"), Some("true"));
        assert_eq!(w.blocks[&[15, 700, 15]].name, "minecraft:ice");
    }
}
