//! The tree stand of the decoration against the Java stand golden data (`pf-core/tests/golden/stand_*.txt`, dumped
//! by the Java `GoldenDump stand` from the game's own classes): for every recorded chunk of the four worlds (two
//! seeds, both scales), the ecotone tree codes, the water depths and the planned trees (column, palette tree =
//! position, species and form, crown layer) the adapter computes from its own world (`PolandWorld`, its habitats
//! from the surface plan, its forest) must equal Java's.
//!
//! The Java dump took its water depths from the model sample (`StandDump`: `max(1, ceil(water level - surface))`),
//! the game from the habitats of the surface plan (`VegetationColumns.waterDepth`, the bank shelf and micro-relief
//! included), as the adapter does. Where the two differ the plan may differ too; the test then checks the plan
//! against Java's with the dump's depths and reports how many columns and chunks differ.

use pf_horizon_place::habitats::Around;
use pf_horizon_place::settings::PolandSettings;
use pf_horizon_place::stand;
use pf_horizon_place::world::PolandWorld;
use pf_core::stand::tree_stand_plan;
use std::path::PathBuf;

const MIN_Y: i32 = -64;
const MAX_Y: i32 = 319;

fn golden(world: &str) -> Vec<String> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../pf-core/tests/golden/stand_{world}.txt"));
    std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e}", p.display()))
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

fn ints(words: &[&str]) -> Vec<i32> {
    words.iter().map(|w| w.parse().unwrap()).collect()
}

fn check(name: &str) {
    let lines = golden(name);
    let head: Vec<&str> = lines[0].split_whitespace().collect();
    assert_eq!(head[0], "world");
    let seed: i64 = head[1].parse().unwrap();
    let present_day = head[4] == "1";
    let tatra = head[5] == "1";
    let base = if name.starts_with("gameplay") { PolandSettings::PRESET_GAMEPLAY } else { PolandSettings::PRESET };
    let settings = PolandSettings { agriculture: present_day, tatra, managed_forest_share: head[3].parse().unwrap(), ..base };
    assert_eq!(settings.scale.landscape().local, head[2].parse::<f64>().unwrap(), "{name}: k");
    let world = PolandWorld::new(seed, settings);
    let forest = world.forest().expect("forest data");

    let mut chunks: Vec<Vec<&str>> = Vec::new();
    for l in &lines[1..] {
        if l.starts_with("chunk ") {
            chunks.push(vec![l.as_str()]);
        } else if let Some(c) = chunks.last_mut() {
            c.push(l.as_str());
        }
    }
    let (mut trees, mut exact, mut depth_columns, mut depth_chunks, mut bad) = (0usize, 0usize, 0usize, 0usize, Vec::new());
    for chunk in &chunks {
        let h: Vec<&str> = chunk[0].split_whitespace().collect();
        let (cx, cz): (i32, i32) = (h[1].parse().unwrap(), h[2].parse().unwrap());
        let field = |key: &str| -> Vec<&str> {
            chunk.iter().find(|l| l.split_whitespace().next() == Some(key)).map(|l| l.split_whitespace().skip(1).collect()).unwrap()
        };
        let codes_java = ints(&field("codes"));
        let depth_java = ints(&field("depth"));
        let plan_line = field("plan");
        let plan_java = ints(&plan_line[1..]);
        let around = Around::new(&world, cx, cz, MIN_Y, MAX_Y);
        let (inputs, plan) = stand::planned(&world, forest, &around);
        trees += plan_java.len();
        if inputs.codes != codes_java {
            let n = inputs.codes.iter().zip(&codes_java).filter(|(a, b)| a != b).count();
            bad.push(format!("{name} chunk {cx} {cz}: {n} ecotone tree codes differ"));
            continue;
        }
        // The plan from the dump's depths with the adapter's conditions: the orchestration itself.
        let with_java_depth = tree_stand_plan::of(
            &codes_java,
            &depth_java,
            &forest.palette.plan,
            seed,
            cx,
            cz,
            &stand::stand(forest, &inputs),
        );
        if with_java_depth != plan_java {
            bad.push(format!("{name} chunk {cx} {cz}: plan from Java's depths {with_java_depth:?}\n  Java {plan_java:?}"));
            continue;
        }
        let differ = inputs.depth.iter().zip(&depth_java).filter(|(a, b)| a != b).count();
        depth_columns += differ;
        if plan == plan_java {
            exact += 1;
        } else if differ == 0 {
            bad.push(format!("{name} chunk {cx} {cz}: plan {plan:?}\n  Java {plan_java:?} (same depths)"));
        } else {
            depth_chunks += 1;
        }
    }
    println!(
        "stand golden {name}: {} chunks, {trees} Java trees; plan identical in {exact} chunks, {depth_chunks} differ by the \
         water depths of the surface plan ({depth_columns} columns with another depth than the dump's)",
        chunks.len()
    );
    assert!(bad.is_empty(), "{name}:\n{}", bad.join("\n"));
    assert!(exact > 0 && trees > 0);
}

#[test]
fn stand_gameplay_a() {
    check("gameplay_a");
}

#[test]
fn stand_gameplay_b() {
    check("gameplay_b");
}

#[test]
fn stand_realistic_a() {
    check("realistic_a");
}

#[test]
fn stand_realistic_b() {
    check("realistic_b");
}
