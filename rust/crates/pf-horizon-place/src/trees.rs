//! The blocks of a planned tree (Java `ProceduralTreeFeature`: `trunk`, `wood`, `leaves`, `phase`, `dryBelow`,
//! `writeCounted`): the thin trunk blocks, full logs and species leaves of our content mod, written through
//! [`ObjectWorld`](super::decoration::ObjectWorld) with the same order and checks as Java.

use super::blocks::BlockKey;
use super::decoration::{ObjectWorld, Probe};
use pf_core::Noise;
use pf_core::habitat::Species;
use pf_core::tree::tree_voxels::{self, FULL, ROOT, TRANSITION, TRANSITION_UPPER, UPPER};
use pf_core::tree::{AgeClass, CrownLayer, TreeVoxels};

pub const PHASE_SALT: &str = "feature.tree.phase";
pub const MARCESCENCE_SALT: &str = "feature.tree.marcescence";

/// The thin trunk blocks (Java `TreeTrunk`): block path and full log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trunk {
    ScotsPine,
    ScotsPineUpper,
    Spruce,
    Birch,
    Oak,
    Hornbeam,
    Linden,
    Beech,
    Ash,
    NorwayMaple,
    ScotsPineTransition,
    ScotsPineTransitionUpper,
    BlackAlder,
    Elm,
    Fir,
    SycamoreMaple,
    WhiteWillow,
    Poplar,
    GrayAlder,
    Rowan,
    StonePine,
    Larch,
}

impl Trunk {
    /// The block path in the `polishforests` namespace (frozen: saved in worlds).
    pub fn id(self) -> &'static str {
        use Trunk::*;
        match self {
            ScotsPine => "scots_pine_trunk",
            ScotsPineUpper => "scots_pine_upper_trunk",
            Spruce => "spruce_trunk",
            Birch => "birch_trunk",
            Oak => "oak_trunk",
            Hornbeam => "hornbeam_trunk",
            Linden => "linden_trunk",
            Beech => "beech_trunk",
            Ash => "ash_trunk",
            NorwayMaple => "norway_maple_trunk",
            ScotsPineTransition => "scots_pine_transition_trunk",
            ScotsPineTransitionUpper => "scots_pine_transition_upper_trunk",
            BlackAlder => "black_alder_trunk",
            Elm => "elm_trunk",
            Fir => "fir_trunk",
            SycamoreMaple => "sycamore_maple_trunk",
            WhiteWillow => "white_willow_trunk",
            Poplar => "poplar_trunk",
            GrayAlder => "gray_alder_trunk",
            Rowan => "rowan_trunk",
            StonePine => "stone_pine_trunk",
            Larch => "larch_trunk",
        }
    }

    /// The full log the planner writes from 8 px (Java `TreeTrunk.fullLog()`, kept by P2-c so generated worlds stay
    /// block for block the same: vanilla logs for the species of the vertical slice, own logs for the species of the
    /// steps F and TT4).
    pub fn full_log(self) -> &'static str {
        use Trunk::*;
        match self {
            ScotsPine | ScotsPineUpper | ScotsPineTransition | ScotsPineTransitionUpper => "polishforests:scots_pine_log",
            Spruce => "minecraft:spruce_log",
            Birch => "minecraft:birch_log",
            Oak | Linden | Ash | NorwayMaple => "minecraft:oak_log",
            Hornbeam | Beech => "minecraft:pale_oak_log",
            BlackAlder => "polishforests:black_alder_log",
            Elm => "polishforests:elm_log",
            Fir => "polishforests:fir_log",
            SycamoreMaple => "polishforests:sycamore_maple_log",
            WhiteWillow => "polishforests:white_willow_log",
            Poplar => "minecraft:poplar_log",
            GrayAlder => "polishforests:gray_alder_log",
            Rowan => "polishforests:rowan_log",
            StonePine => "polishforests:stone_pine_log",
            Larch => "polishforests:larch_log",
        }
    }

    /// The trunk of a species and bark (Java `ProceduralTreeFeature.trunk`); `None` for a species without one.
    pub fn of(species: Species, bark: i32) -> Option<Trunk> {
        use Trunk::*;
        Some(match species {
            Species::SCOTS_PINE => match bark {
                TRANSITION => ScotsPineTransition,
                TRANSITION_UPPER => ScotsPineTransitionUpper,
                UPPER => ScotsPineUpper,
                _ => ScotsPine,
            },
            // Step F6: the creeping dwarf pine's stems on the spruce's thin trunk.
            Species::DWARF_MOUNTAIN_PINE | Species::SPRUCE => Spruce,
            Species::BIRCH => Birch,
            Species::OAK => Oak,
            Species::HORNBEAM => Hornbeam,
            Species::LINDEN => Linden,
            Species::BEECH => Beech,
            Species::ASH => Ash,
            Species::NORWAY_MAPLE => NorwayMaple,
            Species::BLACK_ALDER => BlackAlder,
            Species::ELM => Elm,
            Species::FIR => Fir,
            Species::SYCAMORE_MAPLE => SycamoreMaple,
            Species::WHITE_WILLOW => WhiteWillow,
            Species::POPLAR => Poplar,
            Species::GRAY_ALDER => GrayAlder,
            Species::ROWAN => Rowan,
            Species::STONE_PINE => StonePine,
            Species::LARCH => Larch,
            _ => return None,
        })
    }
}

/// The `parent` property value of a direction (`Direction.getSerializedName`).
pub fn direction_name(d: i32) -> &'static str {
    match d {
        tree_voxels::DOWN => "down",
        tree_voxels::UP => "up",
        tree_voxels::NORTH => "north",
        tree_voxels::SOUTH => "south",
        tree_voxels::WEST => "west",
        _ => "east",
    }
}

/// The log axis along a direction.
pub fn axis_name(d: i32) -> &'static str {
    match d {
        tree_voxels::DOWN | tree_voxels::UP => "y",
        tree_voxels::NORTH | tree_voxels::SOUTH => "z",
        _ => "x",
    }
}

/// A wood block (Java `ProceduralTreeFeature.wood`): the root block for [`ROOT`] bark, a full log along the parent
/// axis from [`FULL`], else the thin trunk of radius 1–7 px pointing at its parent.
pub fn wood(species: Species, bark: i32, radius: i32, parent: i32) -> Option<BlockKey> {
    if bark == ROOT {
        return Some(BlockKey::of("polishforests:tree_root").with("parent", direction_name(parent)).with("radius", radius));
    }
    let t = Trunk::of(species, bark)?;
    if radius >= FULL {
        return Some(BlockKey::of(t.full_log()).with("axis", axis_name(parent)));
    }
    Some(BlockKey::of(format!("polishforests:{}", t.id())).with("parent", direction_name(parent)).with("radius", radius))
}

/// Species with a leaf block (Java `TreeFoliage`).
pub fn has_leaves(species: Species) -> bool {
    use Species::*;
    matches!(
        species,
        SCOTS_PINE
            | SPRUCE
            | BIRCH
            | OAK
            | HORNBEAM
            | LINDEN
            | BEECH
            | ASH
            | NORWAY_MAPLE
            | BLACK_ALDER
            | ELM
            | BIRD_CHERRY
            | FIR
            | SYCAMORE_MAPLE
            | WHITE_WILLOW
            | POPLAR
            | OSIER
            | GRAY_ALDER
            | ROWAN
            | DWARF_MOUNTAIN_PINE
            | STONE_PINE
            | LARCH
    )
}

/// Species whose leaves can stay on over the winter (Java `FoliageCurve.marcescent`; the leaf blocks with the
/// `marcescent` property).
pub fn marcescent_species(species: Species) -> bool {
    matches!(species, Species::OAK | Species::BEECH | Species::HORNBEAM)
}

/// A leaf block (Java `ProceduralTreeFeature.leaves` + distance): not persistent, in a phase, marcescent or not.
pub fn leaves(species: Species, phase: i32, marcescent: bool, distance: i32) -> Option<BlockKey> {
    if !has_leaves(species) {
        return None;
    }
    let k = BlockKey::of(format!("polishforests:{}_leaves", species.id()))
        .with("persistent", false)
        .with("phase", phase)
        .with("distance", distance);
    Some(if marcescent { k.with("marcescent", true) } else { k })
}

/// The phase 0–3 of the tree with its trunk base at (x, z): the shift of its colour curve (step V7).
pub fn phase(seed: i64, x: i32, z: i32) -> i32 {
    ((Noise::new(seed).derive(PHASE_SALT).hash(x as i64, z as i64) as u64) >> 62) as i32
}

/// The roll 0–1 of the tree at (x, z) against [`marcescent_chance`] (step Z2).
pub fn marcescence_roll(seed: i64, x: i32, z: i32) -> f64 {
    ((Noise::new(seed).derive(MARCESCENCE_SALT).hash(x as i64, z as i64) as u64) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// The chance that a tree keeps dead leaves over the winter (step Z2, CP-C.2).
pub fn marcescent_chance(species: Species, layer: CrownLayer, age: AgeClass) -> f64 {
    if !marcescent_species(species) {
        return 0.0;
    }
    let oak = species == Species::OAK;
    if age == AgeClass::POLE_STAGE {
        return if oak { 0.5 } else { 0.75 };
    }
    if layer == CrownLayer::SUBCANOPY {
        return 0.0;
    }
    if species == Species::BEECH { 0.25 } else { 0.0 }
}

/// The share of the crown whose leaves are marcescent on a tree that keeps them.
pub fn marcescent_share(species: Species, layer: CrownLayer, age: AgeClass) -> f64 {
    if marcescent_chance(species, layer, age) <= 0.0 {
        return 0.0;
    }
    if age == AgeClass::POLE_STAGE {
        return if species == Species::OAK { 0.4 } else { 0.6 };
    }
    0.15
}

/// The height (relative to the trunk base, exclusive) below which the leaves are marcescent, or `i32::MIN`.
pub fn dry_below(seed: i64, v: &TreeVoxels, species: Species, layer: CrownLayer, age: AgeClass) -> i32 {
    let share = marcescent_share(species, layer, age);
    let n = v.leaf_count();
    if share <= 0.0 || n == 0 || marcescence_roll(seed, v.x(), v.z()) >= marcescent_chance(species, layer, age) {
        return i32::MIN;
    }
    let (mut lo, mut hi) = (i32::MAX, i32::MIN);
    for i in 0..n {
        lo = lo.min(v.leaf_y(i));
        hi = hi.max(v.leaf_y(i));
    }
    lo + (share * (hi - lo + 1) as f64).ceil() as i32
}

/// Where a wood block may go: air or a block trees replace.
fn replaceable(p: Probe) -> bool {
    p.air || p.replaceable_by_trees
}

/// Where a leaf may go: as wood, but never over another tree's leaves (decision V9).
fn leaf_replaceable(p: Probe) -> bool {
    p.air || p.replaceable_by_trees && !p.leaves
}

/// Writes a planned tree (Java `writeCounted`): wood blocks in plan order, each only if its parent was written and
/// its place is free and below the top of the world; then the leaves that can be placed, with distances computed
/// again from the written wood when anything was left out. Returns (wood written, leaves written); (0, 0) when even
/// the root could not be written, or for a species without blocks.
pub fn write_tree<W: ObjectWorld>(
    world: &mut W,
    v: &TreeVoxels,
    species: Species,
    layer: CrownLayer,
    age: AgeClass,
) -> Result<(u32, u32), W::Error> {
    let n = v.wood_count();
    let max_y = world.max_y();
    let mut written = vec![false; n];
    let mut count = 0u32;
    for i in 0..n {
        let p = v.parent_index(i);
        if p >= 0 && !written[p as usize] {
            continue;
        }
        let pos = [v.x() + v.wood_x(i), v.y() + v.wood_y(i), v.z() + v.wood_z(i)];
        if pos[1] >= max_y || !replaceable(world.probe(pos)?) {
            continue;
        }
        let Some(block) = wood(species, v.bark(i), v.radius(i), v.parent(i)) else {
            return Ok((0, 0));
        };
        world.set(pos, &block)?;
        written[i] = true;
        count += 1;
    }
    if count == 0 {
        return Ok((0, 0));
    }
    let leaves_n = v.leaf_count();
    let mut placeable = vec![false; leaves_n];
    let mut all = count as usize == n;
    for (i, slot) in placeable.iter_mut().enumerate() {
        let pos = [v.x() + v.leaf_x(i), v.y() + v.leaf_y(i), v.z() + v.leaf_z(i)];
        *slot = pos[1] < max_y && leaf_replaceable(world.probe(pos)?);
        all &= *slot;
    }
    let distances = if all { None } else { Some(v.leaf_distances(&written, Some(&placeable))) };
    let seed = world.seed();
    let tree_phase = phase(seed, v.x(), v.z());
    let dry = dry_below(seed, v, species, layer, age);
    let mut placed = 0u32;
    for i in 0..leaves_n {
        let d = distances.as_ref().map_or(v.leaf_distance(i), |d| d[i] as i32);
        if d < 1 || !placeable[i] {
            continue;
        }
        let Some(block) = leaves(species, tree_phase, v.leaf_y(i) < dry, d) else {
            break;
        };
        world.set([v.x() + v.leaf_x(i), v.y() + v.leaf_y(i), v.z() + v.leaf_z(i)], &block)?;
        placed += 1;
    }
    Ok((count, placed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Block names and their properties from the Java mod's registry snapshot.
    fn snapshot() -> std::collections::BTreeMap<String, BTreeSet<String>> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/test/resources/registry_snapshot.txt");
        let text = std::fs::read_to_string(p).unwrap();
        let mut out = std::collections::BTreeMap::new();
        let mut current = String::new();
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("block ") {
                current = rest.split_whitespace().next().unwrap().to_owned();
                out.insert(current.clone(), BTreeSet::new());
            } else if let Some(rest) = line.trim_start().strip_prefix("property ") {
                let (name, values) = rest.split_once(':').unwrap();
                for v in values.split_whitespace() {
                    out.get_mut(&current).unwrap().insert(format!("{name}={v}"));
                }
            }
        }
        out
    }

    #[test]
    fn our_wood_and_leaf_keys_exist_in_the_registry() {
        let reg = snapshot();
        let check = |k: &BlockKey| {
            if k.namespace() != "polishforests" {
                return;
            }
            let props = reg.get(&k.name).unwrap_or_else(|| panic!("unknown block {k}"));
            for (p, v) in &k.properties {
                assert!(props.contains(&format!("{p}={v}")), "{k}: no {p}={v}");
            }
        };
        for &s in Species::ALL {
            for bark in [0, TRANSITION, TRANSITION_UPPER, UPPER, ROOT] {
                for radius in [1, 7, FULL] {
                    if bark == ROOT && radius == FULL {
                        continue; // the root plate has thin roots only (TrunkBlock radius 1-7)
                    }
                    for parent in 0..6 {
                        if let Some(k) = wood(s, bark, radius, parent) {
                            check(&k);
                        }
                    }
                }
            }
            for phase in 0..4 {
                for d in 1..=6 {
                    if let Some(k) = leaves(s, phase, marcescent_species(s), d) {
                        check(&k);
                    }
                }
            }
        }
        assert!(wood(Species::BIRD_CHERRY, 0, 3, 0).is_none(), "Java throws: no trunk block for the bird cherry");
        assert_eq!(wood(Species::HORNBEAM, 0, FULL, tree_voxels::EAST).unwrap().to_string(), "minecraft:pale_oak_log[axis=x]");
        assert_eq!(
            wood(Species::SCOTS_PINE, UPPER, 3, tree_voxels::DOWN).unwrap().to_string(),
            "polishforests:scots_pine_upper_trunk[parent=down,radius=3]"
        );
    }

    #[test]
    fn marcescence_rules() {
        assert_eq!(marcescent_chance(Species::OAK, CrownLayer::CANOPY, AgeClass::POLE_STAGE), 0.5);
        assert_eq!(marcescent_chance(Species::BEECH, CrownLayer::CANOPY, AgeClass::MATURE), 0.25);
        assert_eq!(marcescent_chance(Species::BEECH, CrownLayer::SUBCANOPY, AgeClass::MATURE), 0.0);
        assert_eq!(marcescent_chance(Species::SCOTS_PINE, CrownLayer::CANOPY, AgeClass::POLE_STAGE), 0.0);
        assert_eq!(marcescent_share(Species::HORNBEAM, CrownLayer::CANOPY, AgeClass::POLE_STAGE), 0.6);
        assert_eq!(marcescent_share(Species::OAK, CrownLayer::CANOPY, AgeClass::OLD_GROWTH), 0.0);
        for (x, z) in [(0, 0), (-5, 17), (1_000_003, -77)] {
            assert!((0..4).contains(&phase(42, x, z)));
            assert!((0.0..1.0).contains(&marcescence_roll(42, x, z)));
        }
    }
}
