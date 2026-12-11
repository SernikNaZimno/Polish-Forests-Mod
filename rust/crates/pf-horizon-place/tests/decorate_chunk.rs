//! The decoration of whole chunks into an in-memory world holding the surface of the 5×5 chunks around them: the
//! soil blend, the tree stand, the column layers (dead wood, understory, waterside, ground and aquatic plants) and the
//! anthills, and every block written is a block of our content mod with properties and values it declares
//! (`src/test/resources/registry_snapshot.txt`, the Java registry the content mod is generated from) or a vanilla block
//! with its vanilla properties; so is every state a layer palette can place (each facing, half and waterlogging).

use pf_horizon_place::blocks::{self, BlockKey};
use pf_horizon_place::columns::column_materials;
use pf_horizon_place::decoration::{ChunkObjects, DecorationStats, MapWorld};
use pf_horizon_place::layers::{Layer, Plant};
use pf_horizon_place::plant_blocks;
use pf_horizon_place::settings::PolandSettings;
use pf_horizon_place::world::PolandWorld;
use pf_core::surface::Material;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

const MIN_Y: i32 = -64;
const MAX_Y: i32 = 319;

/// The surface of the chunks around (cx, cz), the top blocks only (`depth` below the ground top) and the water.
fn surface(world: &PolandWorld, cx: i32, cz: i32, depth: i32, max_y: i32, w: &mut MapWorld) {
    for dx in -2..=2 {
        for dz in -2..=2 {
            let plan = world.chunk(cx + dx, cz + dz, MIN_Y, max_y);
            for i in 0..256 {
                let top = plan.surface.top(i);
                for (y, m) in column_materials(&plan.surface, i, top - depth, max_y) {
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
    const FACING: &[&str] = &["north", "east", "south", "west"];
    const HALF: &[(&str, &[&str])] = &[("half", &["lower", "upper"])];
    const FOUR: &[&str] = &["1", "2", "3", "4"];
    Some(match name.strip_prefix("minecraft:")? {
        "dirt" | "rooted_dirt" | "coarse_dirt" | "air" | "moss_block" | "mud" | "sand" | "gravel" | "clay" | "ice" | "granite"
        | "diorite" | "mossy_cobblestone" => &[],
        "grass_block" | "podzol" | "mycelium" => &[("snowy", BOOL)],
        "hanging_roots" => &[("waterlogged", BOOL)],
        "short_grass" | "fern" | "bush" | "firefly_bush" | "short_dry_grass" | "tall_dry_grass" | "seagrass" | "lily_pad"
        | "moss_carpet" | "allium" | "azure_bluet" | "cornflower" | "dandelion" | "lily_of_the_valley" | "oxeye_daisy"
        | "poppy" => &[],
        "tall_grass" | "large_fern" | "rose_bush" | "tall_seagrass" => HALF,
        "sugar_cane" => &[("age", &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"])],
        "leaf_litter" => &[("facing", FACING), ("segment_amount", FOUR)],
        "small_dripleaf" => &[("facing", FACING), ("half", &["lower", "upper"]), ("waterlogged", BOOL)],
        "big_dripleaf" => &[("facing", FACING), ("tilt", &["none", "unstable", "partial", "full"]), ("waterlogged", BOOL)],
        "big_dripleaf_stem" => &[("facing", FACING), ("waterlogged", BOOL)],
        "pale_moss_carpet" => &[
            ("bottom", BOOL),
            ("north", &["none", "low", "tall"]),
            ("east", &["none", "low", "tall"]),
            ("south", &["none", "low", "tall"]),
            ("west", &["none", "low", "tall"]),
        ],
        "snow" => &[("layers", &["1", "2", "3", "4", "5", "6", "7", "8"])],
        "water" => &[("level", &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15"])],
        "hay_block" => AXIS,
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

/// Decorates a chunk into a fresh world with its surface; returns the counters and the written blocks not in the
/// registries.
fn decorate(world: &PolandWorld, cx: i32, cz: i32, check: &dyn Fn(&BlockKey) -> bool) -> (DecorationStats, BTreeSet<String>, usize) {
    decorate_with(world, cx, cz, 5, MAX_Y, check)
}

fn decorate_with(
    world: &PolandWorld,
    cx: i32,
    cz: i32,
    depth: i32,
    max_y: i32,
    check: &dyn Fn(&BlockKey) -> bool,
) -> (DecorationStats, BTreeSet<String>, usize) {
    let mut w = MapWorld { seed: world.seed(), min_y: MIN_Y, max_y, ..MapWorld::default() };
    surface(world, cx, cz, depth, max_y, &mut w);
    let before = w.blocks.clone();
    let stats = ChunkObjects::decorate(world, &mut w, cx, cz).unwrap().expect("forest data");
    let mut unknown = BTreeSet::new();
    let mut changed = 0;
    for (p, k) in &w.blocks {
        if before.get(p) != Some(k) {
            changed += 1;
            if !check(k) {
                unknown.insert(k.to_string());
            }
        }
    }
    (stats, unknown, changed)
}

fn gameplay() -> PolandWorld {
    PolandWorld::new(20_260_927, PolandSettings { agriculture: false, ..PolandSettings::PRESET_GAMEPLAY })
}

#[test]
fn chunks_get_their_trees_plants_and_only_known_blocks() {
    let world = gameplay();
    let ours = snapshot();
    let materials: BTreeSet<String> = blocks::material_table().iter().map(ToString::to_string).collect();
    let check = |k: &BlockKey| known(k, &ours, &materials);
    // Per chunk: trees, plants of the understory and of the ground layer, stumps, ground turned (at the time of writing).
    let expected = [((440, -381), [10, 2, 198, 1, 118]), ((159, -437), [16, 3, 144, 0, 0]), ((-55, 360), [13, 8, 143, 2, 0])];
    let mut total = DecorationStats::default();
    for ((cx, cz), want) in expected {
        let (stats, unknown, changed) = decorate(&world, cx, cz, &check);
        println!("chunk {cx} {cz}: {stats:?}, {changed} blocks changed");
        assert!(unknown.is_empty(), "chunk {cx} {cz}: blocks not in the registries: {unknown:?}");
        let got = [stats.trees, stats.layers[2], stats.layers[4], stats.deadwood[4], stats.plant_ground];
        assert_eq!(got, want, "chunk {cx} {cz}: {stats:?}");
        total.add(&stats);
    }
    assert!(total.trees > 10 && total.wood > 100 && total.leaves > 100, "{total:?}");
    assert!(total.roots > 0, "no roots written: {total:?}");
}

/// The chunks of the stand golden data (`stand_gameplay_a.txt`, a spread of habitats): every layer places plants
/// somewhere, the dead wood comes in several kinds, and anthills are written.
#[test]
fn the_golden_chunks_get_every_layer() {
    let world = gameplay();
    let ours = snapshot();
    let materials: BTreeSet<String> = blocks::material_table().iter().map(ToString::to_string).collect();
    let check = |k: &BlockKey| known(k, &ours, &materials);
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pf-core/tests/golden/stand_gameplay_a.txt");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut total = DecorationStats::default();
    let mut chunks = 0;
    for l in text.lines().filter(|l| l.starts_with("chunk ")) {
        let v: Vec<i32> = l.split_whitespace().skip(1).take(2).map(|w| w.parse().unwrap()).collect();
        let (stats, unknown, _) = decorate(&world, v[0], v[1], &check);
        assert!(unknown.is_empty(), "chunk {} {}: blocks not in the registries: {unknown:?}", v[0], v[1]);
        total.add(&stats);
        chunks += 1;
    }
    println!("{chunks} chunks: {total:?}");
    assert!(chunks > 20);
    assert!(total.layers[1..].iter().all(|&n| n > 0), "a layer placed nothing: {total:?}");
    assert!(total.deadwood.iter().filter(|&&n| n > 0).count() >= 3, "{total:?}");
    assert!(total.shrubs > 0 && total.layer_trees > 0 && total.plant_ground > 0 && total.anthills > 0, "{total:?}");
    // Glacial erratics: 1 chunk in 6 rolls one, on the moraine soils of the lowlands.
    assert!(total.erratics > 0, "no glacial erratic: {total:?}");
}

/// The chunks of the Tatra anchors of the gameplay world (`tatra_sites_gameplay_a.txt`, the golden anchors of the
/// natural mode) get their waterfalls, springs and cave mouths where the ground holds them, the chunks three away get
/// boulders (none within the reach of an anchor), and only registered blocks are written. The world has the full height
/// of the gameplay scale (the Tatras above Y 319 are flat at the top of a -64..319 world) and the rock 48 blocks deep,
/// so that a tunnel has its floor and roof.
#[test]
fn the_tatra_anchors_get_their_details() {
    let world = gameplay();
    let ours = snapshot();
    let materials: BTreeSet<String> = blocks::material_table().iter().map(ToString::to_string).collect();
    let check = |k: &BlockKey| known(k, &ours, &materials);
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pf-core/tests/golden/tatra_sites_gameplay_a.txt");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut total = DecorationStats::default();
    let mut chunks = BTreeSet::new();
    for l in text.lines().filter(|l| l.starts_with("site 0 ")) {
        let v: Vec<&str> = l.split_whitespace().collect();
        let (x, z): (i32, i32) = (v[3].parse().unwrap(), v[4].parse().unwrap());
        if chunks.len() < 16 || v[2] != "WATERFALL" && chunks.len() < 24 {
            chunks.insert((x >> 4, z >> 4));
        }
    }
    let beside: Vec<(i32, i32)> = chunks.iter().take(8).map(|&(cx, cz)| (cx + 3, cz)).collect();
    chunks.extend(beside);
    let max_y = world.vertical().max_y();
    assert!(max_y > 600, "gameplay height {max_y}");
    for &(cx, cz) in &chunks {
        let (stats, unknown, _) = decorate_with(&world, cx, cz, 48, max_y, &check);
        assert!(unknown.is_empty(), "chunk {cx} {cz}: blocks not in the registries: {unknown:?}");
        total.add(&stats);
    }
    println!("{} Tatra chunks: {:?}", chunks.len(), total.tatra);
    let built = total.tatra[pf_horizon_place::tatra::WATERFALLS]
        + total.tatra[pf_horizon_place::tatra::SPRINGS]
        + total.tatra[pf_horizon_place::tatra::MOUTHS];
    assert!(built > 0, "no Tatra detail was built: {:?}", total.tatra);
    assert!(total.tatra[pf_horizon_place::tatra::BOULDERS] > 0, "no boulder: {:?}", total.tatra);
}

/// The highest summit of the gameplay Tatras (above the snow line of the Poland climate, about 2000 m) gets snow on its
/// top layer; the lowland chunks of the other tests get none (mean annual temperature above -1 °C).
#[test]
fn the_tatra_summits_freeze() {
    let world = PolandWorld::new(20_260_927, PolandSettings { agriculture: false, ..PolandSettings::PRESET_GAMEPLAY });
    let (cx0, cz0) = (-24_650, 87_918);
    let mut best = (f64::MIN, 0, 0);
    for i in -60..=60 {
        for j in -60..=60 {
            let (x, z) = (cx0 + i * 128, cz0 + j * 128);
            let s = world.sample(x, z);
            if s.surface_meters() as f64 > best.0 {
                best = (s.surface_meters() as f64, x, z);
            }
        }
    }
    println!("highest sample: {} m at {} {}", best.0, best.1, best.2);
    assert!(best.0 > 2100.0, "no summit above the snow line: {best:?}");
    let max_y = world.vertical().max_y();
    let check = |_: &BlockKey| true;
    let (stats, _, _) = decorate_with(&world, best.1 >> 4, best.2 >> 4, 5, max_y, &check);
    println!("frozen: ice {} snow {}", stats.ice, stats.snow);
    assert!(stats.snow > 50, "too little snow on the summit: {stats:?}");
}

/// Every state a layer palette can write is a registered block state: each drawn facing, both halves of a double
/// plant (waterlogged or not where the block has water), the one-block form of a tall herb and the plant grounds.
#[test]
fn every_palette_state_is_registered() {
    let ours = snapshot();
    let materials: BTreeSet<String> = blocks::material_table().iter().map(ToString::to_string).collect();
    let mut states = BTreeSet::new();
    for layer in Layer::all().unwrap() {
        for k in layer.plant_ground.iter().flatten() {
            states.insert(k.clone());
        }
        for plant in &layer.plants {
            let Plant::Block { state, .. } = plant else { continue };
            let mut variants = vec![state.clone()];
            if plant_blocks::horizontal_facing(&state.name) {
                variants = ["north", "east", "south", "west"].iter().map(|f| state.clone().with("facing", *f)).collect();
            }
            if plant_blocks::double_plant(&state.name) {
                variants = variants.iter().flat_map(|k| ["lower", "upper"].map(|h| k.clone().with("half", h))).collect();
                if let Some(one) = plant_blocks::one_block_form(&state.name) {
                    variants.push(one);
                }
            }
            if plant_blocks::waterloggable(&state.name) {
                variants = variants.iter().flat_map(|k| [true, false].map(|b| k.clone().with("waterlogged", b))).collect();
            }
            if state.is("minecraft:big_dripleaf") {
                variants.push(BlockKey::of("minecraft:big_dripleaf_stem").with("facing", "west"));
            }
            states.extend(variants);
        }
    }
    for n in 1..=plant_blocks::ANTHILL_MAX_LAYERS {
        states.insert(plant_blocks::anthill(n));
    }
    let unknown: Vec<String> = states.iter().filter(|k| !known(k, &ours, &materials)).map(ToString::to_string).collect();
    assert!(unknown.is_empty(), "palette states not in the registries: {unknown:?}");
    assert!(states.len() > 200, "{}", states.len());
}
