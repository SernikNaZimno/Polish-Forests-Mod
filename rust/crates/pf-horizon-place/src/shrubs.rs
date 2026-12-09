//! The vanilla-shaped shrubs of the palettes (Java `FastTreeFeature`, feature type `polishforests:tree`): a vanilla
//! tree configuration (straight or clump trunk, fancy, bush or spruce foliage, the hop decorator) grown with the
//! game's tree algorithm, the leaf distances computed once by a search from the logs; and the creeping dwarf pine
//! (`CreepingShrubFeature`).
//!
//! The vanilla parts (trunk height, `maxFreeTreeHeight`, the straight trunk, the three foliage placers,
//! `tryPlaceLeaf`, the `soil_beneath_tree` provider) follow the vanilla algorithms as Horizon's own tree feature
//! implements them (`horizon-world/src/worldgen/tree/{trunk,foliage}.rs` of the pinned fork); the provider's rule
//! (dirt below the trunk unless the block is in `#minecraft:cannot_replace_below_tree_trunk`) is not checked against
//! the game's data (a gap of `docs/rust-horizon/02-adapter.md`).

use super::blocks::{shape, BlockKey};
use super::decoration::{tags, DecorationStats, ObjectWorld};
use super::habitats::{Around, DryGround};
use super::random::WorldgenRandom;
use super::tree_extras;
use super::trees;
use pf_core::habitat::Species;
use pf_core::json::Json;
use pf_core::tree::creeping_shrub_plan::{self, OfTops, ShrubRequest};
use pf_core::tree::{AgeClass, CrownLayer};
use std::collections::{HashMap, HashSet};

/// `CreepingShrubFeature.REACH`.
pub const CREEPING_REACH: i32 = 3;
/// `LeavesBlock.DECAY_DISTANCE`.
const DECAY: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foliage {
    Fancy,
    Bush,
    Spruce { trunk_height: i32 },
}

/// One vanilla-shaped shrub configuration.
#[derive(Clone, Debug)]
pub struct ShrubConfig {
    pub trunk: BlockKey,
    pub leaves: BlockKey,
    pub base_height: i32,
    pub rand_a: i32,
    pub rand_b: i32,
    /// `polishforests:clump`: the most side stems; `None` for the straight trunk.
    pub side_stems: Option<i32>,
    pub foliage: Foliage,
    pub radius: i32,
    pub offset: i32,
    pub height: i32,
    /// The hop decorator: (shrub chance, probability).
    pub hop: Option<(f32, f32)>,
}

fn int(o: &Json, key: &str) -> Result<i32, String> {
    o.get(key).and_then(Json::as_i64).map(|v| v as i32).ok_or_else(|| format!("{key}: not a constant int"))
}

fn provider(o: &Json, key: &str) -> Result<BlockKey, String> {
    let p = o.get(key).ok_or_else(|| format!("no {key}"))?;
    let id = p.get("id").and_then(Json::as_str).ok_or_else(|| format!("{key}: no id (only simple providers)"))?;
    let mut k = BlockKey::of(id);
    if let Some(props) = p.get("properties").and_then(Json::as_object) {
        for (name, v) in props {
            let v = v.as_str().ok_or_else(|| format!("{key}: property {name}"))?;
            k = k.with_owned(name.clone().into(), v.to_string());
        }
    }
    Ok(k)
}

impl ShrubConfig {
    pub fn from_json(text: &str) -> Result<ShrubConfig, String> {
        let o = Json::parse(text)?;
        if o.get("type").and_then(Json::as_str) != Some("polishforests:tree") {
            return Err("not a polishforests:tree".into());
        }
        let below = o.get("below_trunk_provider").and_then(Json::as_str);
        if below != Some("minecraft:soil_beneath_tree") {
            return Err(format!("below trunk provider {below:?}"));
        }
        let size = o.get("minimum_size").ok_or("no minimum_size")?;
        if size.get("type").and_then(Json::as_str) != Some("minecraft:two_layers_feature_size")
            || int(size, "limit")? != 0
            || int(size, "upper_size")? != 0
        {
            return Err("only two_layers_feature_size with limit 0 and upper size 0".into());
        }
        if o.get("ignore_vines").and_then(Json::as_bool) != Some(true) {
            return Err("only ignore_vines".into());
        }
        let t = o.get("trunk_placer").ok_or("no trunk_placer")?;
        let side_stems = match t.get("type").and_then(Json::as_str) {
            Some("minecraft:straight_trunk_placer") => None,
            Some("polishforests:clump") => Some(int(t, "side_stems")?),
            other => return Err(format!("trunk placer {other:?}")),
        };
        let f = o.get("foliage_placer").ok_or("no foliage_placer")?;
        let foliage = match f.get("type").and_then(Json::as_str) {
            Some("minecraft:fancy_foliage_placer") => Foliage::Fancy,
            Some("minecraft:bush_foliage_placer") => Foliage::Bush,
            Some("minecraft:spruce_foliage_placer") => Foliage::Spruce { trunk_height: int(f, "trunk_height")? },
            other => return Err(format!("foliage placer {other:?}")),
        };
        let mut hop = None;
        for d in o.get("decorators").and_then(Json::as_array).unwrap_or(&[]) {
            match d.get("type").and_then(Json::as_str) {
                Some("polishforests:hop") => {
                    let shrub = d.get("shrub_chance").and_then(Json::as_f32).ok_or("hop shrub_chance")?;
                    let p = d.get("probability").and_then(Json::as_f32).ok_or("hop probability")?;
                    hop = Some((shrub, p));
                }
                other => return Err(format!("decorator {other:?}")),
            }
        }
        Ok(ShrubConfig {
            trunk: provider(&o, "trunk_provider")?,
            leaves: provider(&o, "foliage_provider")?,
            base_height: int(t, "base_height")?,
            rand_a: int(t, "height_rand_a")?,
            rand_b: int(t, "height_rand_b")?,
            side_stems,
            foliage,
            radius: int(f, "radius")?,
            offset: int(f, "offset")?,
            height: if matches!(foliage, Foliage::Spruce { .. }) { 0 } else { int(f, "height")? },
            hop,
        })
    }
}

/// `FastTreeFeature.procedural`: a block of a procedural tree, never overwritten by a vanilla-shaped shrub.
fn procedural(k: &BlockKey) -> bool {
    tree_extras::is_trunk_block(k) || k.name.starts_with("polishforests:") && k.name.ends_with("_leaves")
}

/// `TreeFeature.validTreePos`.
fn valid_tree_pos<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<bool, W::Error> {
    let k = w.block(p)?;
    Ok(shape::air(&k) || w.is(p, tags::REPLACEABLE_BY_TREES)?)
}

/// The growing shrub's blocks.
struct Grow {
    logs: Vec<[i32; 3]>,
    leaves: Vec<[i32; 3]>,
    leaf_set: HashSet<[i32; 3]>,
}

impl Grow {
    fn set_trunk<W: ObjectWorld>(&mut self, w: &mut W, p: [i32; 3], k: &BlockKey) -> Result<(), W::Error> {
        if procedural(&*w.block(p)?) {
            return Ok(());
        }
        self.logs.push(p);
        w.set(p, k)
    }

    fn set_leaf<W: ObjectWorld>(&mut self, w: &mut W, p: [i32; 3], k: &BlockKey) -> Result<(), W::Error> {
        if procedural(&*w.block(p)?) {
            return Ok(());
        }
        if self.leaf_set.insert(p) {
            self.leaves.push(p);
        }
        w.set(p, k)
    }

    fn place_log<W: ObjectWorld>(&mut self, w: &mut W, p: [i32; 3], k: &BlockKey) -> Result<bool, W::Error> {
        if !valid_tree_pos(w, p)? {
            return Ok(false);
        }
        self.set_trunk(w, p, k)?;
        Ok(true)
    }

    /// `FoliagePlacer.tryPlaceLeaf`.
    fn try_place_leaf<W: ObjectWorld>(&mut self, w: &mut W, p: [i32; 3], leaves: &BlockKey) -> Result<(), W::Error> {
        let here = w.block(p)?;
        if here.property("persistent") == Some("true") || !valid_tree_pos(w, p)? {
            return Ok(());
        }
        let mut k = leaves.clone();
        if k.property("waterlogged").is_some() {
            k = k.with("waterlogged", shape::water_source(&here));
        }
        self.set_leaf(w, p, &k)
    }
}

fn skip(foliage: Foliage, random: &mut WorldgenRandom, dx: i32, dz: i32, r: i32) -> bool {
    let (dx, dz) = (dx.abs(), dz.abs());
    match foliage {
        Foliage::Bush => dx == r && dz == r && random.next_int_bound(2) == 0,
        Foliage::Fancy => {
            let (a, b) = (dx as f32 + 0.5, dz as f32 + 0.5);
            a * a + b * b > (r * r) as f32
        }
        Foliage::Spruce { .. } => dx == r && dz == r && r > 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn leaves_row<W: ObjectWorld>(
    g: &mut Grow,
    w: &mut W,
    c: &ShrubConfig,
    random: &mut WorldgenRandom,
    origin: [i32; 3],
    r: i32,
    y: i32,
) -> Result<(), W::Error> {
    for dx in -r..=r {
        for dz in -r..=r {
            if !skip(c.foliage, random, dx, dz, r) {
                g.try_place_leaf(w, [origin[0] + dx, origin[1] + y, origin[2] + dz], &c.leaves)?;
            }
        }
    }
    Ok(())
}

/// One crown attachment: its position and radius offset.
type Attachment = ([i32; 3], i32);

fn create_foliage<W: ObjectWorld>(
    g: &mut Grow,
    w: &mut W,
    c: &ShrubConfig,
    random: &mut WorldgenRandom,
    a: Attachment,
    foliage_height: i32,
    leaf_radius: i32,
) -> Result<(), W::Error> {
    let (pos, radius_offset) = a;
    let offset = c.offset;
    match c.foliage {
        Foliage::Fancy => {
            let mut yo = offset;
            while yo >= offset - foliage_height {
                let r = leaf_radius + i32::from(yo != offset && yo != offset - foliage_height);
                leaves_row(g, w, c, random, pos, r, yo)?;
                yo -= 1;
            }
        }
        Foliage::Bush => {
            let mut yo = offset;
            while yo >= offset - foliage_height {
                let r = leaf_radius + radius_offset - 1 - yo;
                leaves_row(g, w, c, random, pos, r, yo)?;
                yo -= 1;
            }
        }
        Foliage::Spruce { .. } => {
            let mut r = random.next_int_bound(2);
            let (mut max_r, mut min_r) = (1, 0);
            let mut yo = offset;
            while yo >= -foliage_height {
                leaves_row(g, w, c, random, pos, r, yo)?;
                if r >= max_r {
                    r = min_r;
                    min_r = 1;
                    max_r = (max_r + 1).min(leaf_radius + radius_offset);
                } else {
                    r += 1;
                }
                yo -= 1;
            }
        }
    }
    Ok(())
}

const SIDES: [(i32, i32, &str); 4] = [(0, -1, "north"), (1, 0, "east"), (0, 1, "south"), (-1, 0, "west")];

fn opposite(name: &str) -> &'static str {
    match name {
        "north" => "south",
        "south" => "north",
        "east" => "west",
        _ => "east",
    }
}

fn with_parent(k: &BlockKey, parent: &str) -> BlockKey {
    if k.property("parent").is_some() { k.clone().with("parent", parent) } else { k.clone() }
}

/// `FastTreeFeature.place` (after the placed feature's filter): grows the shrub at `origin`; returns whether it grew,
/// with the logs and kept leaves added to `stats`.
pub fn place_shrub<W: ObjectWorld>(
    w: &mut W,
    c: &ShrubConfig,
    random: &mut WorldgenRandom,
    origin: [i32; 3],
    stats: &mut DecorationStats,
) -> Result<bool, W::Error> {
    let tree_height = c.base_height + random.next_int_bound(c.rand_a + 1) + random.next_int_bound(c.rand_b + 1);
    let foliage_height = match c.foliage {
        Foliage::Spruce { trunk_height } => 4.max(tree_height - trunk_height),
        _ => c.height,
    };
    let leaf_radius = c.radius;
    let (min_y, max_y) = (origin[1], origin[1] + tree_height + 1);
    if min_y < w.min_y() + 1 || max_y > w.max_y() + 1 {
        return Ok(false);
    }
    // maxFreeTreeHeight with a feature size of radius 0: the column above the origin.
    for y in 0..=tree_height + 1 {
        let p = [origin[0], origin[1] + y, origin[2]];
        if !(valid_tree_pos(w, p)? || w.is(p, tags::LOGS)?) {
            if y - 2 < tree_height {
                return Ok(false);
            }
            break;
        }
    }
    let mut g = Grow { logs: Vec::new(), leaves: Vec::new(), leaf_set: HashSet::new() };
    // The trunk: the block below (soil_beneath_tree), the stem, then the clump's side stems.
    let below = [origin[0], origin[1] - 1, origin[2]];
    if !w.is(below, tags::CANNOT_REPLACE_BELOW_TREE_TRUNK)? {
        g.set_trunk(w, below, &BlockKey::of("minecraft:dirt"))?;
    }
    for y in 0..tree_height {
        g.place_log(w, [origin[0], origin[1] + y, origin[2]], &c.trunk)?;
    }
    let mut crowns: Vec<Attachment> = vec![([origin[0], origin[1] + tree_height, origin[2]], 0)];
    if let Some(side_stems) = c.side_stems {
        let stems = if side_stems == 0 { 0 } else { 1 + random.next_int_bound(side_stems) };
        let first = random.next_int_bound(4);
        for s in 0..stems {
            let (dx, dz, side) = SIDES[((first + 2 * s + s / 2) % 4) as usize];
            let foot = [origin[0] + dx, origin[1], origin[2] + dz];
            if !valid_tree_pos(w, foot)? || !shape::solid_render(&*w.block([foot[0], foot[1] - 1, foot[2]])?) {
                continue;
            }
            let height = 1.max(tree_height - 1 - random.next_int_bound(2));
            g.place_log(w, foot, &with_parent(&c.trunk, opposite(side)))?;
            let mut top = 1;
            while top < height && valid_tree_pos(w, [foot[0], foot[1] + top, foot[2]])? {
                g.place_log(w, [foot[0], foot[1] + top, foot[2]], &with_parent(&c.trunk, "down"))?;
                top += 1;
            }
            crowns.push(([foot[0], foot[1] + top, foot[2]], -1));
        }
    }
    for a in crowns {
        create_foliage(&mut g, w, c, random, a, foliage_height, leaf_radius)?;
    }
    if g.logs.is_empty() && g.leaves.is_empty() {
        return Ok(false);
    }
    let kept = update_leaves(w, &g.logs, &g.leaves)?;
    stats.wood += g.logs.len() as u32;
    stats.leaves += kept.len() as u32;
    if let Some((shrub_chance, probability)) = c.hop {
        hop_decorator(w, &g.logs, &kept, shrub_chance, probability, stats)?;
    }
    Ok(true)
}

/// `HopDecorator.place`.
fn hop_decorator<W: ObjectWorld>(
    w: &mut W,
    logs: &[[i32; 3]],
    leaves: &[[i32; 3]],
    shrub_chance: f32,
    probability: f32,
    stats: &mut DecorationStats,
) -> Result<(), W::Error> {
    let Some(&foot) = logs.iter().min_by(|a, b| a[1].cmp(&b[1]).then(a[0].cmp(&b[0])).then(a[2].cmp(&b[2]))) else {
        return Ok(());
    };
    if tree_extras::hop_unit(w.seed(), foot[0], foot[2], 0) >= shrub_chance as f64 {
        return Ok(());
    }
    let top = leaves.iter().map(|p| p[1]).max().unwrap_or(i32::MAX);
    // Java iterates a HashSet of the logs, then the kept leaves; each strand depends only on its own position, so
    // the order matters only where two supports share an air block (the first one's facing wins).
    let mut blocks: Vec<[i32; 3]> = logs.iter().copied().collect::<HashSet<_>>().into_iter().collect();
    blocks.sort();
    blocks.extend_from_slice(leaves);
    stats.ground += tree_extras::decorate_hop(w, &blocks, top, probability as f64)?;
    Ok(())
}

/// `LeavesBlock.getOptionalDistanceAt`: 0 for a log, the distance of leaves, `None` otherwise.
fn distance_at<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<Option<i32>, W::Error> {
    if w.is(p, tags::LOGS)? {
        return Ok(Some(0));
    }
    Ok(w.block(p)?.property("distance").and_then(|d| d.parse().ok()))
}

const DIRECTIONS: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

/// `FastTreeFeature.updateLeaves`: the leaf distances by a search from the logs through the shrub's own leaves; the
/// leaves it does not reach take theirs from the world's neighbours, and those still at 7 decay. Returns the kept
/// leaves.
fn update_leaves<W: ObjectWorld>(w: &mut W, logs: &[[i32; 3]], leaves: &[[i32; 3]]) -> Result<Vec<[i32; 3]>, W::Error> {
    if leaves.is_empty() {
        return Ok(Vec::new());
    }
    let log_set: HashSet<[i32; 3]> = logs.iter().copied().collect();
    let leaf_set: HashSet<[i32; 3]> = leaves.iter().copied().filter(|p| !log_set.contains(p)).collect();
    let mut dist: HashMap<[i32; 3], i32> = HashMap::new();
    let mut queue = std::collections::VecDeque::new();
    for &p in logs {
        if dist.get(&p) != Some(&0) {
            dist.insert(p, 0);
            queue.push_back(p);
        }
    }
    while let Some(p) = queue.pop_front() {
        let d = dist[&p] + 1;
        if d >= DECAY {
            continue;
        }
        for s in DIRECTIONS {
            let n = [p[0] + s[0], p[1] + s[1], p[2] + s[2]];
            if leaf_set.contains(&n) && dist.get(&n).is_none_or(|&old| old > d) {
                dist.insert(n, d);
                queue.push_back(n);
            }
        }
    }
    let mut unreached = Vec::new();
    for &p in leaves {
        match dist.get(&p) {
            Some(&d) => {
                let k = w.block(p)?;
                if let Some(cur) = k.property("distance").and_then(|v| v.parse::<i32>().ok())
                    && cur > d
                {
                    w.set(p, &(*k).clone().with("distance", d))?;
                }
            }
            None => unreached.push(p),
        }
    }
    if unreached.is_empty() {
        return Ok(leaves.to_vec());
    }
    let removed = from_neighbors(w, unreached)?;
    if removed.is_empty() {
        return Ok(leaves.to_vec());
    }
    let gone: HashSet<[i32; 3]> = removed.into_iter().collect();
    Ok(leaves.iter().copied().filter(|p| !gone.contains(p)).collect())
}

fn from_neighbors<W: ObjectWorld>(w: &mut W, open: Vec<[i32; 3]>) -> Result<Vec<[i32; 3]>, W::Error> {
    let mut left = open;
    let mut round = 0;
    while round < DECAY - 1 && !left.is_empty() {
        let mut changed = false;
        let mut k = left.len();
        while k > 0 {
            k -= 1;
            let p = left[k];
            let state = w.block(p)?;
            let Some(cur) = state.property("distance").and_then(|v| v.parse::<i32>().ok()) else {
                left.remove(k);
                continue;
            };
            let mut d = DECAY;
            for s in DIRECTIONS {
                let n = [p[0] + s[0], p[1] + s[1], p[2] + s[2]];
                d = d.min(distance_at(w, n)?.unwrap_or(DECAY) + 1);
            }
            if d < cur {
                w.set(p, &(*state).clone().with("distance", d))?;
                changed = true;
            }
            if d < DECAY {
                left.remove(k);
            }
        }
        if !changed {
            break;
        }
        round += 1;
    }
    let mut removed = Vec::new();
    for p in left {
        let state = w.block(p)?;
        let d = state.property("distance").and_then(|v| v.parse::<i32>().ok());
        if d.is_some_and(|d| d >= DECAY) && state.property("persistent") != Some("true") {
            let water = state.property("waterlogged") == Some("true");
            w.set(p, &BlockKey::of(if water { "minecraft:water" } else { "minecraft:air" }))?;
            removed.push(p);
        }
    }
    Ok(removed)
}

/// The placed feature's filter of a shrub (`would_survive` an oak sapling: ground in `#supports_vegetation`; the
/// osier also on sand or gravel).
pub fn shrub_filter<W: ObjectWorld>(w: &mut W, at: [i32; 3], bars: bool) -> Result<bool, W::Error> {
    let below = [at[0], at[1] - 1, at[2]];
    if sapling_survives(w, at)? {
        return Ok(true);
    }
    Ok(bars && {
        let k = w.block(below)?;
        k.is("minecraft:sand") || k.is("minecraft:gravel")
    })
}

/// `would_survive minecraft:oak_sapling`: the sapling's ground below (`#supports_vegetation`).
pub fn sapling_survives<W: ObjectWorld>(w: &mut W, at: [i32; 3]) -> Result<bool, W::Error> {
    w.is([at[0], at[1] - 1, at[2]], tags::SUPPORTS_VEGETATION)
}

/// `CreepingShrubFeature.place` in a generation region (the ground from the habitats' tops).
pub fn place_creeping<W: ObjectWorld>(
    w: &mut W,
    around: &Around,
    species: Species,
    origin: [i32; 3],
    stats: &mut DecorationStats,
) -> Result<bool, W::Error> {
    let below = [origin[0], origin[1] - 1, origin[2]];
    if origin[1] <= w.min_y() || !valid_tree_pos(w, origin)? || !ground(w, below)? {
        return Ok(false);
    }
    let dry = DryGround(around);
    if pf_core::tree::tree_request::Ground::top(&dry, origin[0], origin[2]) != below[1] {
        return Ok(false);
    }
    let tops = OfTops { tops: &dry, x: origin[0], y: origin[1], z: origin[2], reach: CREEPING_REACH };
    let v = creeping_shrub_plan::plan(&ShrubRequest { seed: w.seed(), x: origin[0], y: origin[1], z: origin[2], size: 1.0, ground: &tops });
    let (wood, leaves) = trees::write_tree(w, &v, species, CrownLayer::REGENERATION, AgeClass::MATURE)?;
    if wood == 0 {
        return Ok(false);
    }
    stats.wood += wood;
    stats.leaves += leaves;
    Ok(true)
}

/// `ProceduralTreeFeature.ground`: a sturdy top or farmland.
pub fn ground<W: ObjectWorld>(w: &mut W, below: [i32; 3]) -> Result<bool, W::Error> {
    let k = w.block(below)?;
    Ok(shape::sturdy_up(&k) || k.is("minecraft:farmland"))
}

#[cfg(test)]
mod tests {
    use super::super::data::SHRUBS;
    use super::super::decoration::MapWorld;
    use super::*;

    fn flat() -> MapWorld {
        let mut w = MapWorld { seed: 11, min_y: -64, max_y: 319, ..MapWorld::default() };
        for x in -8..=8 {
            for z in -8..=8 {
                w.blocks.insert([x, 63, z], BlockKey::of("minecraft:grass_block"));
                w.blocks.insert([x, 62, z], BlockKey::of("minecraft:dirt"));
            }
        }
        w
    }

    #[test]
    fn every_shrub_configuration_parses_and_grows_on_grass() {
        for (name, json) in SHRUBS {
            let c = ShrubConfig::from_json(json).unwrap_or_else(|e| panic!("shrub/{name}: {e}"));
            let mut w = flat();
            let mut random = WorldgenRandom::new(5);
            let mut stats = DecorationStats::default();
            assert!(shrub_filter(&mut w, [0, 64, 0], false).unwrap(), "{name}: grass carries a sapling");
            assert!(place_shrub(&mut w, &c, &mut random, [0, 64, 0], &mut stats).unwrap(), "{name} did not grow");
            assert!(stats.wood > 0 && stats.leaves > 0, "{name}: {stats:?}");
            assert_eq!(w.blocks[&[0, 63, 0]].name, "minecraft:dirt", "{name}: soil beneath the trunk");
            for (p, k) in &w.blocks {
                if let Some(d) = k.property("distance") {
                    assert!(d != "7", "{name}: leaves at {p:?} kept distance 7");
                }
            }
        }
    }

    #[test]
    fn a_shrub_never_overwrites_a_procedural_tree() {
        let c = ShrubConfig::from_json(SHRUBS.iter().find(|(n, _)| *n == "hazel").unwrap().1).unwrap();
        let mut w = flat();
        let trunk = BlockKey::of("polishforests:oak_trunk").with("parent", "down").with("radius", 3);
        w.blocks.insert([0, 65, 0], trunk.clone());
        let mut stats = DecorationStats::default();
        // The trunk blocks the column: maxFreeTreeHeight fails (a trunk is not in #logs in the map world).
        assert!(!place_shrub(&mut w, &c, &mut WorldgenRandom::new(5), [0, 64, 0], &mut stats).unwrap());
        assert_eq!(w.blocks[&[0, 65, 0]], trunk);
    }
}
