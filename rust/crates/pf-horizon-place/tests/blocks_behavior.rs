//! The game-independent block rules (`blocks_behavior`): trunk shapes for several radii and connections, the axe's
//! step chains, saplings growing the trees of their species in an in-memory world, leaf distances and decay, and the
//! ids and properties every rule writes checked against the Java registry snapshot.

use pf_core::habitat::Species;
use pf_core::tree::AgeClass;
use pf_horizon_place::blocks::BlockKey;
use pf_horizon_place::blocks_behavior::leaves::{self, LeafNeighbor, LeafOutcome, DECAY_DISTANCE};
use pf_horizon_place::blocks_behavior::plants::{self, GroundPlant, PlantShape};
use pf_horizon_place::blocks_behavior::sapling::{self, Advance, SaplingSize, SaplingTree};
use pf_horizon_place::blocks_behavior::shapes::{self, TrunkShape};
use pf_horizon_place::blocks_behavior::trunk::{self, AxeResult, AxeUse, RootFlare, StrippedTrunk, TrunkFamily, TrunkState, WoodSet};
use pf_horizon_place::blocks_behavior::{Behavior, Direction};
use pf_horizon_place::decoration::{MapWorld, ObjectWorld, Probe};
use pf_horizon_place::random::WorldgenRandom;
use pf_horizon_place::trees::Trunk;
use std::collections::{BTreeMap, BTreeSet};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::Arc;

// ------------------------------------------------------------------------------------------------------- the world

/// The map world of the decoration tests, with the leaf decay tag: logs and wood and, through the species' log tags,
/// the mod's trunks and root flares (not the underground root).
struct World(MapWorld);

impl World {
    /// Grass at y 63 over dirt, x and z in -12..=12.
    fn grass() -> World {
        let mut w = MapWorld { seed: 20_260_927, min_y: -64, max_y: 319, ..MapWorld::default() };
        for x in -12..=12 {
            for z in -12..=12 {
                w.blocks.insert([x, 63, z], BlockKey::of("minecraft:grass_block"));
                w.blocks.insert([x, 62, z], BlockKey::of("minecraft:dirt"));
            }
        }
        World(w)
    }

    fn put(&mut self, pos: [i32; 3], k: BlockKey) {
        self.0.blocks.insert(pos, k);
    }

    fn get(&self, pos: [i32; 3]) -> Option<&BlockKey> {
        self.0.blocks.get(&pos)
    }
}

impl ObjectWorld for World {
    type Error = Infallible;

    fn seed(&self) -> i64 {
        self.0.seed
    }

    fn min_y(&self) -> i32 {
        self.0.min_y
    }

    fn max_y(&self) -> i32 {
        self.0.max_y
    }

    fn probe(&mut self, pos: [i32; 3]) -> Result<Probe, Infallible> {
        self.0.probe(pos)
    }

    fn block(&mut self, pos: [i32; 3]) -> Result<Arc<BlockKey>, Infallible> {
        self.0.block(pos)
    }

    fn is(&mut self, pos: [i32; 3], tag: &str) -> Result<bool, Infallible> {
        if tag == leaves::PREVENTS_NEARBY_LEAF_DECAY {
            let Some(k) = self.0.blocks.get(&pos) else {
                return Ok(false);
            };
            let trunk = matches!(TrunkFamily::of(&k.name), Some(f) if f != TrunkFamily::Root);
            return Ok(trunk || k.name.ends_with("_log") || k.name.ends_with("_wood"));
        }
        self.0.is(pos, tag)
    }

    fn set(&mut self, pos: [i32; 3], block: &BlockKey) -> Result<(), Infallible> {
        self.0.set(pos, block)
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

/// Panics unless an own block key is a registered block with properties and values it declares.
fn registered(reg: &BTreeMap<String, BTreeMap<String, BTreeSet<String>>>, k: &BlockKey) {
    if k.namespace() != "polishforests" {
        return;
    }
    let props = reg.get(&k.name).unwrap_or_else(|| panic!("unknown block {k}"));
    for (p, v) in &k.properties {
        assert!(props.get(p.as_ref()).is_some_and(|vs| vs.contains(v)), "{k}: no {p}={v}");
    }
}

fn trunk(name: &str, radius: i32, parent: Direction) -> BlockKey {
    BlockKey::of(name).with("parent", parent.name()).with("radius", radius).with("waterlogged", false)
}

// ---------------------------------------------------------------------------------------------------------- shapes

#[test]
fn the_own_part_reaches_from_the_parent_face_past_the_centre_by_the_radius() {
    for r in 1..=7 {
        let rf = r as f64;
        for parent in Direction::ALL {
            let s = TrunkShape::of_key(shapes::trunk_key(r, parent, [0; 6]));
            assert_eq!(s.outline.len(), 1);
            let b = s.outline[0];
            let a = parent.axis().index();
            let (lo, hi) = if parent.positive() { (8.0 - rf, 16.0) } else { (0.0, 8.0 + rf) };
            assert_eq!((b[a], b[a + 3]), (lo, hi), "radius {r} parent {parent:?}");
            for o in (0..3).filter(|&o| o != a) {
                assert_eq!((b[o], b[o + 3]), (8.0 - rf, 8.0 + rf));
            }
            assert_eq!(s.collision.is_empty(), r == 1 && parent.axis() != pf_horizon_place::blocks_behavior::Axis::Y);
            // The prism of the state cache runs through the whole block along the parent axis.
            let p = shapes::prism(parent, r);
            assert_eq!((p[a], p[a + 3]), (0.0, 16.0));
        }
    }
}

#[test]
fn a_fork_shows_the_arms_of_its_children() {
    // Radius 4 from below, children: up radius 3, east radius 2, north a lying twig of radius 1.
    let key = shapes::trunk_key(4, Direction::Down, [0, 3, 1, 0, 0, 2]);
    assert_eq!(key, 3 | 0 << 3 | 3 << 9 | 1 << 12 | 2 << 21);
    let s = TrunkShape::of_key(key);
    assert_eq!(
        s.outline,
        vec![
            [4.0, 0.0, 4.0, 12.0, 12.0, 12.0],
            [5.0, 8.0, 5.0, 11.0, 16.0, 11.0],
            [7.0, 7.0, 0.0, 9.0, 9.0, 8.0],
            [8.0, 6.0, 6.0, 16.0, 10.0, 10.0],
        ]
    );
    assert_eq!(s.collision, vec![s.outline[0], s.outline[1], s.outline[3]], "the lying twig does not collide");
    // The parent's side is never a child; the children's radii are clamped to 0-7.
    assert_eq!(shapes::trunk_key(4, Direction::Down, [5, 9, 0, 0, 0, 0]), shapes::trunk_key(4, Direction::Down, [0, 7, 0, 0, 0, 0]));
}

#[test]
fn the_live_shape_reads_the_children_from_the_neighbours() {
    let own = trunk("polishforests:oak_trunk", 5, Direction::Down);
    let t = TrunkState::of(&own).unwrap();
    let neighbor = |d: Direction| -> Result<Option<BlockKey>, ()> {
        Ok(match d {
            // A branch to the east whose parent is this block.
            Direction::East => Some(trunk("polishforests:oak_trunk", 3, Direction::West)),
            // A branch to the west that grows from elsewhere (its parent points away): no arm.
            Direction::West => Some(trunk("polishforests:oak_trunk", 3, Direction::West)),
            // A lying root flare draws its fin, not an arm.
            Direction::North => Some(trunk("polishforests:oak_root_flare", 4, Direction::South)),
            // A stripped stem above.
            Direction::Up => Some(trunk("polishforests:stripped_oak_trunk", 2, Direction::Down)),
            // Not loaded: no child.
            Direction::South => None,
            Direction::Down => panic!("the parent's side is not asked"),
        })
    };
    let key = shapes::live_key(&t, neighbor).unwrap();
    assert_eq!(key, shapes::trunk_key(5, Direction::Down, [0, 2, 0, 0, 0, 3]));
    let outline = shapes::trunk_outline(&t, neighbor).unwrap();
    assert_eq!(outline, vec![shapes::part(Direction::Down, 5, 5), shapes::part(Direction::Up, 2, 0), shapes::part(Direction::East, 3, 0)]);
    assert_eq!(shapes::trunk_collision(&t, neighbor).unwrap(), outline);
    // An upright root flare is a thin trunk and draws its arm.
    assert_eq!(shapes::child_radius(&trunk("polishforests:oak_root_flare", 2, Direction::Down), Direction::Up), 2);
    // A root flare keeps its fin in a world.
    let flare = TrunkState::of(&trunk("polishforests:spruce_root_flare", 3, Direction::West)).unwrap();
    let fin = shapes::trunk_outline(&flare, |_| -> Result<Option<BlockKey>, ()> { panic!("a flare reads no neighbours") }).unwrap();
    assert_eq!(fin, shapes::lying_shape(true, Direction::West, 3));
    assert_eq!(shapes::static_shape(&flare), fin);
    // Its support shape and that of every trunk outside a world: the prism.
    assert_eq!(shapes::static_shape(&t), vec![shapes::prism(Direction::Down, 5)]);
}

#[test]
fn plant_and_anthill_shapes() {
    let nettle = GroundPlant::NETTLE;
    assert_eq!(plants::outline(nettle, &BlockKey::of("polishforests:nettle"), 0, 0, true), PlantShape::Empty);
    let PlantShape::Boxes(b) = plants::outline(nettle, &BlockKey::of("polishforests:nettle"), 0, 0, false) else { panic!() };
    let o = shapes::xz_offset(0, 0);
    assert_eq!(b, vec![[2.0 + o[0] * 16.0, 0.0, 2.0 + o[2] * 16.0, 14.0 + o[0] * 16.0, 13.0, 14.0 + o[2] * 16.0]]);
    let bilberry = GroundPlant::BILBERRY;
    assert_eq!(plants::outline(bilberry, &BlockKey::of("polishforests:bilberry"), 5, 5, true), PlantShape::Boxes(vec![[1.0, 0.0, 1.0, 15.0, 9.0, 15.0]]));
    let mossy = BlockKey::of("polishforests:bilberry").with("mossy", true);
    assert_eq!(plants::occlusion(bilberry, &mossy, true), shapes::moss_layer());
    assert!(plants::occlusion(bilberry, &mossy, false).is_empty());
    let hop = GroundPlant::HOP;
    assert_eq!(
        plants::outline(hop, &BlockKey::of("polishforests:hop").with("facing", "east"), 0, 0, false),
        PlantShape::Boxes(vec![[15.0, 0.0, 0.0, 16.0, 16.0, 16.0]])
    );
    assert_eq!(shapes::anthill(3), vec![[0.0, 0.0, 0.0, 16.0, 6.0, 16.0]]);
    assert!(shapes::anthill(0).is_empty());
}

// ------------------------------------------------------------------------------------------------------------- axe

const SNEAK: AxeUse = AxeUse { spectator: false, sneaking: true, axe: true, may_build: true, can_place_on: false, client: false };

#[test]
fn sneaking_thins_a_trunk_step_by_step_down_to_one_pixel() {
    let reg = snapshot();
    let mut state = trunk("polishforests:oak_trunk", 7, Direction::North).with("waterlogged", true);
    let mut radii = vec![7];
    loop {
        match trunk::sneak_use(&SNEAK, &state) {
            AxeResult::Success(Some(edit)) => {
                assert_eq!(edit.damage, 1);
                registered(&reg, &edit.state);
                assert_eq!(edit.state.property("parent"), Some("north"));
                assert_eq!(edit.state.property("waterlogged"), Some("true"));
                state = edit.state;
                radii.push(state.property("radius").unwrap().parse().unwrap());
            }
            AxeResult::Fail => break,
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(radii, vec![7, 6, 5, 4, 3, 2, 1]);
    // The client only swings.
    let client = AxeUse { client: true, ..SNEAK };
    assert_eq!(trunk::sneak_use(&client, &trunk("polishforests:oak_trunk", 3, Direction::Down)), AxeResult::Success(None));
    // Not sneaking, no axe, a spectator, adventure mode without can_place_on, a root flare or the root: not ours.
    let three = trunk("polishforests:oak_trunk", 3, Direction::Down);
    for u in [
        AxeUse { sneaking: false, ..SNEAK },
        AxeUse { axe: false, ..SNEAK },
        AxeUse { spectator: true, ..SNEAK },
        AxeUse { may_build: false, ..SNEAK },
    ] {
        assert_eq!(trunk::sneak_use(&u, &three), AxeResult::Pass, "{u:?}");
    }
    assert_eq!(trunk::sneak_use(&AxeUse { may_build: false, can_place_on: true, ..SNEAK }, &three), AxeResult::Success(Some(trunk::AxeEdit { state: three.clone().with("radius", 2), damage: 1 })));
    assert_eq!(trunk::sneak_use(&SNEAK, &trunk("polishforests:oak_root_flare", 3, Direction::Down)), AxeResult::Pass);
    assert_eq!(trunk::sneak_use(&SNEAK, &trunk("polishforests:tree_root", 3, Direction::Down)), AxeResult::Pass);
}

#[test]
fn stripping_then_thinning() {
    let reg = snapshot();
    let strip = AxeUse { sneaking: false, ..SNEAK };
    // Every bark of the Scots pine gives the one stripped pine trunk, radius, parent and water kept.
    for name in ["scots_pine_trunk", "scots_pine_upper_trunk", "scots_pine_transition_trunk", "scots_pine_transition_upper_trunk"] {
        let s = trunk(&format!("polishforests:{name}"), 5, Direction::East).with("waterlogged", true);
        let AxeResult::Success(Some(edit)) = trunk::strip_use(&strip, false, &s) else { panic!("{name}") };
        assert_eq!(edit.state.to_string(), "polishforests:stripped_scots_pine_trunk[parent=east,radius=5,waterlogged=true]");
        assert_eq!(edit.damage, 1);
    }
    // Strip, then thin the stripped trunk; a stripped trunk does not strip again.
    let oak = trunk("polishforests:oak_trunk", 2, Direction::Up);
    let AxeResult::Success(Some(bare)) = trunk::strip_use(&strip, false, &oak) else { panic!() };
    registered(&reg, &bare.state);
    assert_eq!(trunk::strip_use(&strip, false, &bare.state), AxeResult::Pass);
    let AxeResult::Success(Some(thin)) = trunk::sneak_use(&SNEAK, &bare.state) else { panic!() };
    assert_eq!(thin.state.to_string(), "polishforests:stripped_oak_trunk[parent=up,radius=1,waterlogged=false]");
    assert_eq!(trunk::sneak_use(&SNEAK, &thin.state), AxeResult::Fail);
    // The wood sets' logs and wood keep their axis; vanilla's own logs and the flares are not ours to strip.
    let log = BlockKey::of("polishforests:hornbeam_log").with("axis", "x");
    assert_eq!(trunk::stripped(&log).unwrap().to_string(), "polishforests:stripped_hornbeam_log[axis=x]");
    assert_eq!(trunk::stripped(&BlockKey::of("polishforests:scots_pine_wood")).unwrap().name, "polishforests:stripped_scots_pine_wood");
    assert_eq!(trunk::stripped(&BlockKey::of("minecraft:oak_log")), None);
    assert_eq!(trunk::stripped(&trunk("polishforests:oak_root_flare", 2, Direction::West)), None);
    assert_eq!(trunk::strip_use(&strip, true, &oak), AxeResult::Pass, "a shield in the off hand blocks");
    for t in trunk::TRUNKS {
        registered(&reg, &trunk::stripped(&trunk(&format!("polishforests:{}", t.id()), 4, Direction::Down)).unwrap());
    }
}

#[test]
fn placement_and_the_stem_base() {
    let oak = TrunkFamily::of("polishforests:oak_trunk").unwrap();
    // Against a trunk the new block continues it; against stone it takes the default radius.
    let against = trunk("polishforests:birch_trunk", 6, Direction::Down);
    assert_eq!(trunk::placement_state(oak, Direction::Up, &against, false).to_string(), "polishforests:oak_trunk[parent=down,radius=6,waterlogged=false]");
    assert_eq!(trunk::placement_state(oak, Direction::East, &BlockKey::of("minecraft:stone"), true).to_string(), "polishforests:oak_trunk[parent=west,radius=4,waterlogged=true]");
    let flare = TrunkFamily::of("polishforests:oak_root_flare").unwrap();
    assert_eq!(trunk::placement_state(flare, Direction::North, &BlockKey::of("minecraft:dirt"), false).property("radius"), Some("2"));
    assert_eq!(trunk::transformed(&trunk("polishforests:oak_trunk", 2, Direction::North), 1, Some(false)).property("parent"), Some("east"));
    // The loot condition: radius 1, parent below, on ground; not the underground root.
    let stem = trunk("polishforests:oak_trunk", 1, Direction::Down);
    assert!(trunk::is_base(&stem, true) && !trunk::is_base(&stem, false));
    assert!(trunk::is_base(&trunk("polishforests:stripped_oak_trunk", 1, Direction::Down), true));
    assert!(trunk::is_base(&trunk("polishforests:oak_root_flare", 1, Direction::Down), true));
    assert!(!trunk::is_base(&trunk("polishforests:tree_root", 1, Direction::Down), true));
    assert!(!trunk::is_base(&trunk("polishforests:oak_trunk", 2, Direction::Down), true));
    assert!(!trunk::is_base(&trunk("polishforests:oak_trunk", 1, Direction::Up), true));
}

// --------------------------------------------------------------------------------------------------------- sapling

fn sapling_at(w: &mut World, species: Species, stage: i32) -> BlockKey {
    let k = BlockKey::of(sapling::sapling_id(species)).with("stage", stage);
    w.put([0, 64, 0], k.clone());
    k
}

/// The names of the blocks above the ground.
fn grown(w: &World) -> BTreeSet<String> {
    w.0.blocks.iter().filter(|(p, _)| p[1] >= 64).map(|(_, k)| k.name.clone()).collect()
}

#[test]
fn a_sapling_grows_the_tree_of_its_species() {
    let reg = snapshot();
    for (species, size) in [(Species::OAK, SaplingSize::Medium), (Species::SCOTS_PINE, SaplingSize::Large), (Species::BIRCH, SaplingSize::Small)] {
        let mut w = World::grass();
        let state = sapling_at(&mut w, species, 1);
        let mut r = WorldgenRandom::new(3);
        let got = sapling::grow(&mut w, [0, 64, 0], &state, species, &mut r, size).unwrap();
        assert_eq!(got, Some(size), "{}", species.id());
        let names = grown(&w);
        let id = species.id();
        assert!(names.iter().any(|n| n.ends_with("_trunk") && n.contains(id)), "{id}: {names:?}");
        assert!(names.contains(&format!("polishforests:{id}_leaves")), "{id}: {names:?}");
        assert!(!names.contains(&sapling::sapling_id(species)), "{id}: the sapling is gone");
        // The trunk base stands where the sapling was, pointing down.
        let base = w.get([0, 64, 0]).unwrap();
        assert!(TrunkState::of(base).is_some_and(|t| t.parent == Direction::Down) || base.name.ends_with("_log"), "{base}");
        for k in w.0.blocks.values() {
            registered(&reg, k);
        }
        // The tree is the planner's tree of the size: every wood block of the plan was written.
        let SaplingTree::Procedural { species: s, age, size: f } = sapling::sapling_tree(species, size).unwrap() else { panic!() };
        assert_eq!(age, if size == SaplingSize::Small { AgeClass::POLE_STAGE } else { AgeClass::MATURE });
        let v = sapling::plan(w.seed(), s, age, f, [0, 64, 0]);
        for i in 0..v.wood_count() {
            let p = [v.x() + v.wood_x(i), v.y() + v.wood_y(i), v.z() + v.wood_z(i)];
            assert!(w.get(p).is_some(), "{id}: wood {i} at {p:?} missing");
        }
    }
}

#[test]
fn every_sapling_grows_its_small_tree_on_grass() {
    for &species in Species::ALL {
        if sapling::sapling_tree(species, SaplingSize::Small).is_none() {
            continue;
        }
        let mut w = World::grass();
        let state = sapling_at(&mut w, species, 1);
        let mut r = WorldgenRandom::new(11);
        assert!(sapling::has_room(&mut w, [0, 64, 0], species, SaplingSize::Small).unwrap());
        let got = sapling::grow(&mut w, [0, 64, 0], &state, species, &mut r, SaplingSize::Small).unwrap();
        assert_eq!(got, Some(SaplingSize::Small), "{}", species.id());
        let leaves = format!("polishforests:{}_leaves", species.id());
        assert!(grown(&w).contains(&leaves), "{}: {:?}", species.id(), grown(&w));
    }
    // The shrubs: the bird cherry on the black alder's thin stems, the dwarf pine on the spruce's.
    let mut w = World::grass();
    let state = sapling_at(&mut w, Species::BIRD_CHERRY, 1);
    sapling::grow(&mut w, [0, 64, 0], &state, Species::BIRD_CHERRY, &mut WorldgenRandom::new(1), SaplingSize::Large).unwrap().unwrap();
    assert!(grown(&w).contains("polishforests:black_alder_trunk"));
    let mut w = World::grass();
    let state = sapling_at(&mut w, Species::DWARF_MOUNTAIN_PINE, 1);
    sapling::grow(&mut w, [0, 64, 0], &state, Species::DWARF_MOUNTAIN_PINE, &mut WorldgenRandom::new(1), SaplingSize::Medium).unwrap().unwrap();
    assert!(grown(&w).contains("polishforests:spruce_trunk"));
}

#[test]
fn a_sapling_without_room_stays_and_stages_first() {
    let mut w = World::grass();
    let state = sapling_at(&mut w, Species::OAK, 1);
    w.put([0, 66, 0], BlockKey::of("minecraft:stone"));
    let mut r = WorldgenRandom::new(5);
    assert!(!sapling::has_room(&mut w, [0, 64, 0], Species::OAK, SaplingSize::Small).unwrap());
    assert!(!sapling::bonemeal_target(&mut w, [0, 64, 0], Species::OAK, true).unwrap());
    assert_eq!(sapling::grow(&mut w, [0, 64, 0], &state, Species::OAK, &mut r, SaplingSize::Large).unwrap(), None);
    assert_eq!(w.get([0, 64, 0]), Some(&state), "the sapling stays");
    // Stage 0 only stages; in the dark nothing happens; stage 1 in the light grows within a few hundred ticks.
    let mut w = World::grass();
    sapling_at(&mut w, Species::LINDEN, 0);
    assert_eq!(sapling::advance(&mut w, [0, 64, 0], &mut r).unwrap(), Advance::Staged);
    assert_eq!(w.get([0, 64, 0]).unwrap().property("stage"), Some("1"));
    for _ in 0..200 {
        assert_eq!(sapling::random_tick(&mut w, [0, 64, 0], 8, &mut r).unwrap(), None);
    }
    let grew = (0..500).find_map(|_| sapling::random_tick(&mut w, [0, 64, 0], 15, &mut r).unwrap());
    assert!(matches!(grew, Some(Advance::Grew(_))), "{grew:?}");
    assert!(sapling::bonemeal_target(&mut World::grass(), [0, 64, 0], Species::OAK, true).unwrap());
    assert!(!sapling::bonemeal_target(&mut World::grass(), [0, 64, 0], Species::OAK, false).unwrap());
}

#[test]
fn the_size_draw_follows_the_weights() {
    let mut r = WorldgenRandom::new(4242);
    let mut c = [0; 3];
    for _ in 0..10_000 {
        c[SaplingSize::draw(&mut r).ordinal()] += 1;
    }
    for s in SaplingSize::ALL {
        let share = c[s.ordinal()] as f64 / 10_000.0;
        assert!((share - s.share()).abs() < 0.015, "{s:?}: {share}");
    }
}

/// The factors of the medium and large trees, and the age class, equal the generated sapling features of the Java
/// datagen (`ModWorldgen.features`: `new ProceduralTreeFeature(species, CANOPY, size.age(), size.factors(species))`).
#[test]
fn the_size_factors_match_the_generated_features() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/main/generated/data/polishforests/worldgen/feature");
    let mut checked = 0;
    for &species in Species::ALL {
        for size in SaplingSize::ALL {
            let Some(SaplingTree::Procedural { age, size: f, .. }) = sapling::sapling_tree(species, size) else { continue };
            let path = dir.join(format!("{}.json", size.feature_path(species.id())));
            let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            assert_eq!(json["type"], "polishforests:procedural_tree");
            let java_age = json["age_class"].as_str().unwrap_or("mature");
            assert_eq!(java_age, if age == AgeClass::POLE_STAGE { "pole_stage" } else { "mature" }, "{}", path.display());
            let factor = |k: &str| json.get("size").map_or(1.0, |s| s[k].as_f64().unwrap()) as f32;
            assert_eq!((f.height, f.dbh, f.crown), (factor("height"), factor("dbh"), factor("crown")), "{}", path.display());
            checked += 1;
        }
    }
    assert_eq!(checked, 19 * 3);
}

// ---------------------------------------------------------------------------------------------------------- leaves

fn leaf(distance: i32) -> BlockKey {
    BlockKey::of("polishforests:beech_leaves").with("distance", distance).with("persistent", false).with("phase", 0)
}

#[test]
fn leaf_distances_count_the_steps_to_the_wood() {
    let mut w = World::grass();
    w.put([0, 70, 0], trunk("polishforests:beech_trunk", 3, Direction::Down));
    for x in 1..=8 {
        w.put([x, 70, 0], leaf(7));
    }
    for x in 1..=8 {
        assert_eq!(leaves::reach([x, 70, 0], |p| leaves::neighbor_at(&mut w, p)).unwrap(), x.min(DECAY_DISTANCE), "x {x}");
    }
    // The vanilla update trusts the stored distances: with every leaf at 7, only the leaf on the trunk updates.
    assert_eq!(leaves::distance_at(&mut w, [1, 70, 0]).unwrap(), 1);
    assert_eq!(leaves::distance_at(&mut w, [2, 70, 0]).unwrap(), 7);
    // The underground root keeps no leaves.
    let mut root = World::grass();
    root.put([0, 70, 0], trunk("polishforests:tree_root", 3, Direction::Down));
    assert_eq!(leaves::neighbor_at(&mut root, [0, 70, 0]).unwrap(), LeafNeighbor::Other);
}

#[test]
fn a_cut_off_leaf_falls_and_a_reached_one_reconnects() {
    let mut w = World::grass();
    let mut r = WorldgenRandom::new(8);
    // A leaf at distance 2 whose neighbour towards the wood is gone.
    w.put([3, 70, 0], leaf(2));
    let LeafOutcome::Rescheduled(delay) = leaves::scheduled_tick(&mut w, [3, 70, 0], &mut r).unwrap() else { panic!() };
    assert!((leaves::FALL_MIN..=leaves::FALL_MAX).contains(&delay));
    assert_eq!(w.get([3, 70, 0]).unwrap().property("distance"), Some("7"));
    assert_eq!(leaves::scheduled_tick(&mut w, [3, 70, 0], &mut r).unwrap(), LeafOutcome::Dropped);
    assert_eq!(leaves::random_tick(&mut w, [3, 70, 0]).unwrap(), LeafOutcome::Dropped);
    // A leaf that stores 7 while another tree's wood is three leaves away takes its true distance.
    w.put([0, 70, 5], trunk("polishforests:oak_trunk", 2, Direction::Down));
    w.put([1, 70, 5], leaf(1));
    w.put([2, 70, 5], leaf(2));
    w.put([3, 70, 5], leaf(7));
    assert_eq!(leaves::random_tick(&mut w, [3, 70, 5]).unwrap(), LeafOutcome::Reconnected(3));
    assert_eq!(w.get([3, 70, 5]).unwrap().property("distance"), Some("3"));
    // A connected leaf keeps; a persistent leaf never decays.
    assert_eq!(leaves::scheduled_tick(&mut w, [2, 70, 5], &mut r).unwrap(), LeafOutcome::Kept);
    let placed = leaf(7).with("persistent", true);
    w.put([9, 70, 9], placed.clone());
    assert_eq!(leaves::random_tick(&mut w, [9, 70, 9]).unwrap(), LeafOutcome::Kept);
    assert_eq!(leaves::scheduled_tick(&mut w, [9, 70, 9], &mut r).unwrap(), LeafOutcome::Kept);
}

// ---------------------------------------------------------------------------------------------- plants and climber

#[test]
fn tall_herbs_climbers_and_anthills_in_a_world() {
    let mut w = World::grass();
    let lower = BlockKey::of("polishforests:tall_nettle").with("half", "lower");
    w.put([0, 64, 0], lower.clone());
    w.put([0, 65, 0], BlockKey::of("polishforests:tall_nettle").with("half", "upper"));
    assert_eq!(plants::tall_herb_turn(&mut w, [0, 64, 0], &lower).unwrap(), None);
    w.put([0, 65, 0], leaf(3));
    assert_eq!(plants::tall_herb_turn(&mut w, [0, 64, 0], &lower).unwrap(), Some(BlockKey::of("polishforests:nettle")));
    w.put([0, 63, 0], BlockKey::of("minecraft:stone"));
    assert_eq!(plants::tall_herb_turn(&mut w, [0, 64, 0], &lower).unwrap(), Some(BlockKey::of("minecraft:air")));
    // The hop holds on a trunk of 5 px or more, a log or leaves.
    let hop = BlockKey::of("polishforests:hop").with("facing", "north");
    w.put([4, 64, 3], trunk("polishforests:oak_trunk", 5, Direction::Down));
    assert!(plants::climber_survives(&mut w, [4, 64, 4], &hop).unwrap());
    w.put([4, 64, 3], trunk("polishforests:oak_trunk", 4, Direction::Down));
    assert!(!plants::climber_survives(&mut w, [4, 64, 4], &hop).unwrap());
    assert_eq!(plants::climber_update(&mut w, [4, 64, 4], &hop, Direction::North).unwrap(), Some(BlockKey::of("minecraft:air")));
    assert_eq!(plants::climber_update(&mut w, [4, 64, 4], &hop, Direction::South).unwrap(), None);
    w.put([5, 64, 4], BlockKey::of("minecraft:oak_log").with("axis", "y"));
    let placed = plants::climber_placement(&mut w, "polishforests:hop", [4, 64, 4], &[Direction::Down, Direction::North, Direction::East]).unwrap();
    assert_eq!(placed.unwrap().property("facing"), Some("east"));
    // The anthill: on the ground or on a full anthill block.
    w.put([8, 64, 8], BlockKey::of(plants::ANTHILL).with("layers", 4));
    assert!(plants::anthill_survives(&mut w, [8, 64, 8]).unwrap());
    assert!(!plants::anthill_survives(&mut w, [8, 65, 8]).unwrap());
    w.put([8, 64, 8], BlockKey::of(plants::ANTHILL).with("layers", 8));
    assert!(plants::anthill_survives(&mut w, [8, 65, 8]).unwrap());
    assert_eq!(plants::anthill_update(&mut w, [8, 70, 8]).unwrap(), Some(BlockKey::of("minecraft:air")));
}

// --------------------------------------------------------------------------------------------- ids and properties

#[test]
fn every_id_the_rules_name_is_registered() {
    let reg = snapshot();
    let has = |n: &str| assert!(reg.contains_key(n), "unknown block {n}");
    for t in trunk::TRUNKS {
        has(&TrunkFamily::Bark(t).id());
        assert_eq!(trunk::StrippedTrunk::of(t).species(), trunk::trunk_species(t));
    }
    for s in StrippedTrunk::all() {
        has(&TrunkFamily::Stripped(s).id());
    }
    for f in RootFlare::all() {
        has(&TrunkFamily::Flare(f).id());
    }
    has(trunk::TREE_ROOT);
    for w in WoodSet::ALL {
        w.blocks().iter().chain(w.parts().iter()).for_each(|n| has(n));
    }
    for p in GroundPlant::ALL {
        has(&plants::block(p));
    }
    for &s in Species::ALL {
        if pf_horizon_place::trees::has_leaves(s) {
            has(&leaves::leaves_id(s));
            has(&sapling::sapling_id(s));
        }
    }
    // Every own block with a behaviour is recognized, and only those.
    let mut kinds = BTreeMap::<&str, usize>::new();
    for name in reg.keys() {
        let kind = match Behavior::of(name) {
            Some(Behavior::Trunk(_)) => "trunk",
            Some(Behavior::Leaves(_)) => "leaves",
            Some(Behavior::Sapling(_)) => "sapling",
            Some(Behavior::Plant(_)) => "plant",
            Some(Behavior::Anthill) => "anthill",
            None => continue,
        };
        *kinds.entry(kind).or_default() += 1;
    }
    assert_eq!(kinds["trunk"], 22 + 19 + 19 + 1);
    assert_eq!(kinds["leaves"], 22);
    assert_eq!(kinds["sapling"], 22);
    assert_eq!(kinds["plant"], 41);
    assert_eq!(kinds["anthill"], 1);
    // Leaf and sapling states the rules write.
    registered(&reg, &leaves::placement_state(Species::HORNBEAM, true, [LeafNeighbor::Leaf(2)]));
    registered(&reg, &leaves::placement_state(Species::LARCH, false, [LeafNeighbor::Wood]));
    registered(&reg, &BlockKey::of(sapling::sapling_id(Species::ROWAN)).with("stage", 1));
    assert_eq!(trunk::trunk_log(Trunk::ScotsPineUpper), "polishforests:scots_pine_log");
    assert_eq!(StrippedTrunk::of(Trunk::Poplar).log(), "minecraft:stripped_poplar_log");
    has(&trunk::trunk_log(Trunk::Larch));
    has(&StrippedTrunk::of(Trunk::Larch).log());
}
