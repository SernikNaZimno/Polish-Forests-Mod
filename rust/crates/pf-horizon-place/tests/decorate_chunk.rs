//! The decoration of whole chunks into an in-memory world holding the surface of the 3×3 chunks around them: the
//! soil blend and the tree stand write trees, roots and ground details, and every block written is a block of our
//! content mod with properties and values it declares (`src/test/resources/registry_snapshot.txt`, the Java
//! registry the content mod is generated from) or a vanilla block with its vanilla properties.

use pf_horizon_place::blocks::{self, BlockKey};
use pf_horizon_place::columns::column_materials;
use pf_horizon_place::decoration::{ChunkObjects, DecorationStats, MapWorld};
use pf_horizon_place::settings::PolandSettings;
use pf_horizon_place::world::PolandWorld;
use pf_core::surface::Material;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const MIN_Y: i32 = -64;
const MAX_Y: i32 = 319;

/// The surface of the chunks around (cx, cz), the top blocks only (5 below the ground top) and the water.
fn surface(world: &PolandWorld, cx: i32, cz: i32, w: &mut MapWorld) {
    for dx in -2..=2 {
        for dz in -2..=2 {
            let plan = world.chunk(cx + dx, cz + dz, MIN_Y, MAX_Y);
            for i in 0..256 {
                let top = plan.surface.top(i);
                for (y, m) in column_materials(&plan.surface, i, top - 5, MAX_Y) {
                    if m != Material::AIR {
                        w.blocks.insert([plan.min_x() + (i as i32 >> 4), y, plan.min_z() + (i as i32 & 15)], blocks::material(m));
                    }
                }
            }
        }
    }
}

/// Our blocks' properties and values from the Java registry snapshot.
fn snapshot() -> BTreeMap<String, BTreeMap<String, BTreeSet<String>>> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/test/resources/registry_snapshot.txt");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut out: BTreeMap<String, BTreeMap<String, BTreeSet<String>>> = BTreeMap::new();
    let mut current = None;
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("block ") {
            let name = rest.split_whitespace().next().unwrap().to_owned();
            out.insert(name.clone(), BTreeMap::new());
            current = Some(name);
        } else if let Some(rest) = l.trim_start().strip_prefix("property ") {
            if let (Some(c), Some((k, vs))) = (&current, rest.split_once(':')) {
                out.get_mut(c).unwrap().insert(k.to_owned(), vs.split_whitespace().map(str::to_owned).collect());
            }
        } else if !l.starts_with(' ') {
            current = None;
        }
    }
    out
}

/// The vanilla blocks the decoration writes, with their properties (vanilla 26.x).
fn vanilla(name: &str) -> Option<&'static [(&'static str, &'static [&'static str])]> {
    const BOOL: &[&str] = &["true", "false"];
    const DIST: &[&str] = &["1", "2", "3", "4", "5", "6", "7"];
    const LEAVES: &[(&str, &[&str])] = &[("distance", DIST), ("persistent", BOOL), ("waterlogged", BOOL)];
    const AXIS: &[(&str, &[&str])] = &[("axis", &["x", "y", "z"])];
    Some(match name.strip_prefix("minecraft:")? {
        "dirt" | "rooted_dirt" | "coarse_dirt" | "air" => &[],
        "hanging_roots" => &[("waterlogged", BOOL)],
        "oak_leaves" | "spruce_leaves" | "dark_oak_leaves" | "jungle_leaves" | "birch_leaves" => LEAVES,
        "oak_log" | "spruce_log" | "dark_oak_log" | "birch_log" => AXIS,
        _ => return None,
    })
}

fn known(key: &BlockKey, ours: &BTreeMap<String, BTreeMap<String, BTreeSet<String>>>, materials: &BTreeSet<String>) -> bool {
    if materials.contains(&key.to_string()) {
        return true;
    }
    if let Some(props) = ours.get(&key.name) {
        return key.properties.iter().all(|(k, v)| props.get(k.as_ref()).is_some_and(|vs| vs.contains(v)));
    }
    vanilla(&key.name).is_some_and(|props| {
        key.properties.iter().all(|(k, v)| props.iter().any(|(pk, vs)| *pk == k.as_ref() && vs.contains(&v.as_str())))
    })
}

#[test]
fn chunks_get_their_trees_and_only_known_blocks() {
    let world = PolandWorld::new(20_260_927, PolandSettings { agriculture: false, ..PolandSettings::PRESET_GAMEPLAY });
    let ours = snapshot();
    let materials: BTreeSet<String> = blocks::material_table().iter().map(ToString::to_string).collect();
    let mut total = DecorationStats::default();
    for (cx, cz) in [(440, -381), (159, -437), (-55, 360)] {
        let mut w = MapWorld { seed: world.seed(), min_y: MIN_Y, max_y: MAX_Y, ..MapWorld::default() };
        surface(&world, cx, cz, &mut w);
        let before = w.blocks.clone();
        let stats = ChunkObjects::decorate(&world, &mut w, cx, cz).unwrap().expect("forest data");
        let mut unknown = BTreeSet::new();
        let mut changed = 0;
        for (p, k) in &w.blocks {
            if before.get(p) != Some(k) {
                changed += 1;
                if !known(k, &ours, &materials) {
                    unknown.insert(k.to_string());
                }
            }
        }
        println!("chunk {cx} {cz}: {stats:?}, {changed} blocks changed");
        assert!(unknown.is_empty(), "chunk {cx} {cz}: blocks not in the registries: {unknown:?}");
        total.trees += stats.trees;
        total.wood += stats.wood;
        total.leaves += stats.leaves;
        total.roots += stats.roots;
        total.ground += stats.ground;
        total.soil += stats.soil;
    }
    assert!(total.trees > 10 && total.wood > 100 && total.leaves > 100, "{total:?}");
    assert!(total.roots > 0, "no roots written: {total:?}");
}
