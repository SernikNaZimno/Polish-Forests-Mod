//! The decoration of the world type "Default + Polish Forests" (R8b) into an in-memory world of flat vanilla terrain:
//! a chunk of a replaced forest gets the mod's trees and plants, a chunk of open land with trees only the planner's
//! trees on it, a chunk of other vanilla land nothing, and the habitat columns of a cold vanilla forest snow.

use pf_core::habitat::HabitatBiome;
use pf_core::noise::Noise;
use pf_horizon_place::blocks::BlockKey;
use pf_horizon_place::decoration::{DecorationStats, MapWorld};
use pf_horizon_place::vanilla_forests::{self as vf, Column, OpenLand, VanillaChunk, VanillaForestWorld};
use std::sync::Arc;

const TOP: i32 = 70;

/// A world whose every column (surface sampler and chunk habitats) is `code`, with the open land `open`.
fn flat(seed: i64, code: i32, open: Option<OpenLand>, base: f32) -> (VanillaForestWorld, MapWorld) {
    let world = VanillaForestWorld::new(seed, 63, Arc::new(move |_, _| code), Box::new(|base, _| base));
    let mut w = MapWorld { seed, min_y: -64, max_y: 160, ..MapWorld::default() };
    for cx in -2..=2 {
        for cz in -2..=2 {
            let columns = vec![
                Column { top: TOP, surface: TOP, surface_water: false, code, open, soil: true, snow_block: false };
                256
            ];
            let h = vf::chunk_habitats(cx, cz, &columns, world.copses(), None);
            world.keep(VanillaChunk { habitats: Arc::new(h), bases: [base; 256] });
            for i in 0..256 {
                let (x, z) = (cx * 16 + (i >> 4), cz * 16 + (i & 15));
                w.blocks.insert([x, TOP, z], BlockKey::of("minecraft:grass_block"));
                for y in TOP - 3..TOP {
                    w.blocks.insert([x, y, z], BlockKey::of("minecraft:dirt"));
                }
            }
        }
    }
    (world, w)
}

fn decorate(world: &VanillaForestWorld, w: &mut MapWorld) -> DecorationStats {
    match vf::decorate(world, w, 0, 0) {
        Ok(r) => r.expect("the forest builds"),
        Err(e) => match e {},
    }
}

#[test]
fn a_replaced_forest_gets_the_trees_and_plants_of_its_habitat() {
    let code = vf::code(HabitatBiome::OAK_HORNBEAM_FOREST).unwrap();
    let (world, mut w) = flat(20261211, code, None, 0.7);
    let stats = decorate(&world, &mut w);
    assert!(stats.trees > 0, "{stats:?}");
    assert!(stats.layers.iter().sum::<u32>() > 0, "{stats:?}");
    assert_eq!(stats.snow, 0, "a warm forest has no snow");
    assert!(w.blocks.values().any(|k| k.name.starts_with("polishforests:")), "the mod's blocks are written");
}

#[test]
fn open_land_with_trees_gets_only_the_planners_trees() {
    let land = vf::foreign_code(vf::Foreign::Land);
    let (world, mut w) = flat(7, land, Some(OpenLand::Meadow), 0.8);
    let stats = decorate(&world, &mut w);
    assert_eq!(stats.layers, [0; 6], "no plant layers outside the forests: {stats:?}");
    assert_eq!((stats.soil, stats.snow, stats.anthills), (0, 0, 0));
    // The copses of the open land plant somewhere among a few seeds' chunks.
    let mut trees = stats.trees;
    for seed in 1..40 {
        if trees > 0 {
            break;
        }
        let (world, mut w) = flat(seed, land, Some(OpenLand::Meadow), 0.8);
        trees += decorate(&world, &mut w).trees;
    }
    let (grove, mut w) = flat(3, vf::grove_code(), Some(OpenLand::Grove), -0.5);
    trees += decorate(&grove, &mut w).trees;
    assert!(trees > 0, "the planner's trees stand on the open land");
}

#[test]
fn other_vanilla_land_gets_nothing() {
    let (world, mut w) = flat(5, vf::foreign_code(vf::Foreign::Land), None, 0.8);
    let before = w.blocks.len();
    assert_eq!(decorate(&world, &mut w), DecorationStats::default());
    assert_eq!(w.blocks.len(), before);
}

#[test]
fn a_cold_vanilla_forest_snows_by_the_column_climate() {
    let code = vf::code(HabitatBiome::MONTANE_SPRUCE_FOREST).unwrap();
    let (world, mut w) = flat(11, code, None, -0.5);
    let stats = decorate(&world, &mut w);
    // Not where a plant stands on the top (vanilla snows only into air).
    assert!(stats.snow > 50, "{stats:?}");
    // The same habitat over a warm vanilla forest (the old growth spruce taiga, 0.25) has none.
    let (world, mut w) = flat(11, code, None, 0.25);
    assert_eq!(decorate(&world, &mut w).snow, 0);
}

#[test]
fn missing_neighbour_habitats_leave_the_chunk_as_it_is() {
    let code = vf::code(HabitatBiome::MIXED_FOREST).unwrap();
    let world = VanillaForestWorld::new(1, 63, Arc::new(move |_, _| code), Box::new(|b, _| b));
    let columns = vec![Column { top: TOP, surface: TOP, surface_water: false, code, open: None, soil: true, snow_block: false }; 256];
    world.keep(VanillaChunk { habitats: Arc::new(vf::chunk_habitats(0, 0, &columns, &Noise::new(1), None)), bases: [0.6; 256] });
    let mut w = MapWorld { seed: 1, min_y: -64, max_y: 160, ..MapWorld::default() };
    assert_eq!(decorate(&world, &mut w), DecorationStats::default());
}
