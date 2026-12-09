//! What the tree stand writes after a procedural tree (Java `TreeRoots`, `TreeMoss`, `TreeHop`): the root flares and
//! the roots in the soil, the mossy podzol under a pine of the moss floor, the moss at the trunk base and along the
//! flares, the tussock of an alder of the carr and the hop on the trunks of the floodplain forests.

use super::blocks::{shape, BlockKey};
use super::decoration::{tags, ObjectWorld};
use super::trees::direction_name;
use pf_core::habitat::{HabitatBiome, Species, Zone};
use pf_core::noise::mix;
use pf_core::stand::plant_layer::decoration_random::HOP_SALT;
use pf_core::tree::root_plan::{self, RootVoxels, EXPOSED};
use pf_core::tree::tree_voxels::{self, TreeVoxels};
use std::collections::HashSet;

/// Horizontal directions in `Direction.Plane.HORIZONTAL` order (north, east, south, west) as (dx, dz).
pub const HORIZONTAL: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// `Direction.from2DDataValue`: south, west, north, east.
pub fn from_2d(v: i32) -> (i32, i32, &'static str) {
    match v.rem_euclid(4) {
        0 => (0, 1, "south"),
        1 => (-1, 0, "west"),
        2 => (0, -1, "north"),
        _ => (1, 0, "east"),
    }
}

fn opposite(name: &str) -> &'static str {
    match name {
        "south" => "north",
        "north" => "south",
        "west" => "east",
        _ => "west",
    }
}

/// `(mix(seed ^ mix(x·φ + z·C + salt)) >>> 11) · 2⁻⁵³` (the unit draws of TreeMoss and TreeHop).
pub fn unit(world_seed: i64, x: i32, z: i32, salt: i64) -> f64 {
    let h = (x as i64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15_u64 as i64)
        .wrapping_add((z as i64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F_u64 as i64))
        .wrapping_add(salt);
    ((mix(world_seed ^ mix(h)) as u64 >> 11) as f64) * (1.0 / (1u64 << 53) as f64)
}

/// The root flare block of a species (`RootFlare.of`), `None` for the species without one.
pub fn flare_block(species: Species) -> Option<String> {
    use Species as S;
    let has = matches!(
        species,
        S::SCOTS_PINE
            | S::SPRUCE
            | S::BIRCH
            | S::OAK
            | S::HORNBEAM
            | S::LINDEN
            | S::BEECH
            | S::ASH
            | S::NORWAY_MAPLE
            | S::BLACK_ALDER
            | S::ELM
            | S::FIR
            | S::SYCAMORE_MAPLE
            | S::WHITE_WILLOW
            | S::POPLAR
            | S::GRAY_ALDER
            | S::ROWAN
            | S::STONE_PINE
            | S::LARCH
    );
    has.then(|| format!("polishforests:{}_root_flare", species.id()))
}

/// A thin trunk state (`TrunkBlock.state`): radius clamped to 1–7, the parent direction.
fn trunk_state(block: &str, radius: i32, parent: i32) -> BlockKey {
    BlockKey::of(block).with("parent", direction_name(parent)).with("radius", radius.clamp(1, 7))
}

fn rooted_dirt() -> BlockKey {
    BlockKey::of("minecraft:rooted_dirt")
}

fn at(v: &RootVoxels, packed: i32) -> [i32; 3] {
    [v.x + root_plan::unpack_x(packed), v.y + root_plan::unpack_y(packed), v.z + root_plan::unpack_z(packed)]
}

fn below(p: [i32; 3]) -> [i32; 3] {
    [p[0], p[1] - 1, p[2]]
}

/// `TreeRoots.Written`: which flares were written.
#[derive(Clone, Debug, Default)]
pub struct Written {
    pub flares: Vec<bool>,
    pub blocks: u32,
}

fn soil<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<bool, W::Error> {
    Ok(w.is(p, tags::DIRT)? || w.is(p, tags::SAND)? || w.block(p)?.is("minecraft:clay"))
}

fn dirt_like(k: &BlockKey) -> bool {
    k.is("minecraft:dirt") || k.is("minecraft:coarse_dirt")
}

fn hang<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<u32, W::Error> {
    let b = below(p);
    if !shape::air(&*w.block(b)?) {
        return Ok(0);
    }
    w.set(b, &BlockKey::of("minecraft:hanging_roots"))?;
    Ok(1)
}

fn flare_fits<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<bool, W::Error> {
    let here = w.block(p)?;
    Ok((shape::air(&here) || w.is(p, tags::REPLACEABLE_BY_TREES)?) && shape::fluid_empty(&here) && shape::sturdy_up(&*w.block(below(p))?))
}

/// `TreeRoots.write`.
pub fn write_roots<W: ObjectWorld>(w: &mut W, v: &RootVoxels, species: Species) -> Result<Written, W::Error> {
    let flare = flare_block(species);
    let n = v.flare.len();
    let mut out = Written { flares: vec![false; n], blocks: 0 };
    if let Some(flare) = &flare {
        let mut i = 0;
        while i < n {
            let mut j = i + 1;
            while j < n && v.flare_parent_index[j] == j as i32 - 1 {
                j += 1;
            }
            let mut fit = 0;
            while i + fit < j && flare_fits(w, at(v, v.flare[i + fit]))? {
                fit += 1;
            }
            for k in i..i + fit {
                let stage = v.flare_radius[k] as i32 - (j - i - fit) as i32;
                w.set(at(v, v.flare[k]), &trunk_state(flare, stage, v.flare_parent[k] as i32))?;
                out.flares[k] = true;
                out.blocks += 1;
            }
            i = j;
        }
    }
    for i in 0..v.root.len() {
        let p = at(v, v.root[i]);
        let here = w.block(p)?;
        if v.root_kind[i] as i32 == EXPOSED {
            if dirt_like(&here) {
                w.set(p, &rooted_dirt())?;
                out.blocks += 1 + hang(w, p)?;
            }
            continue;
        }
        if !soil(w, p)? {
            continue;
        }
        if shape::air(&*w.block(below(p))?) {
            w.set(p, &rooted_dirt())?;
            out.blocks += 1 + hang(w, p)?;
        } else {
            w.set(p, &trunk_state("polishforests:tree_root", v.root_radius[i] as i32, v.root_parent[i] as i32))?;
            out.blocks += 1;
        }
    }
    for &d in &v.dirt {
        let p = at(v, d);
        if dirt_like(&*w.block(p)?) {
            w.set(p, &rooted_dirt())?;
            out.blocks += 1 + hang(w, p)?;
        }
    }
    Ok(out)
}

const MOSS_SALT: i64 = 0x5D2A_91C7_3E64_B0F5;
const PER_SIDE: i32 = 2;
const TUSSOCK_SALT: i64 = 0x3B9F_0C27_D16A_E845;
const TUSSOCK_CORNER: f64 = 0.5;
const TUSSOCK_MOSS: f64 = 0.6;
const TUSSOCK_SEDGE: f64 = 0.6;

fn pine(biome: HabitatBiome) -> bool {
    use HabitatBiome as B;
    matches!(
        biome,
        B::FRESH_PINE_FOREST | B::MIXED_PINE_FOREST | B::DRY_PINE_FOREST | B::MOIST_PINE_FOREST | B::COASTAL_PINE_FOREST | B::BOG_WOODLAND
    )
}

fn moss_floor(biome: HabitatBiome) -> bool {
    biome == HabitatBiome::FRESH_PINE_FOREST || biome == HabitatBiome::MIXED_PINE_FOREST
}

fn falloff(dx: i32, dz: i32) -> f64 {
    match dx * dx + dz * dz {
        0 | 1 => 1.0,
        2 => 0.35,
        3 | 4 => 0.8,
        5 => 0.5,
        _ => 0.3,
    }
}

fn moss_carpet() -> BlockKey {
    BlockKey::of("polishforests:forest_moss_carpet")
}

/// `TreeMoss.free`: air, or a block trees replace that is not leaves, not a double plant and holds no fluid.
fn free<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<bool, W::Error> {
    let k = w.block(p)?;
    if shape::air(&k) {
        return Ok(true);
    }
    let double = matches!(k.property("half"), Some("upper" | "lower"));
    Ok(w.is(p, tags::REPLACEABLE_BY_TREES)? && !w.is(p, tags::LEAVES)? && !double && shape::fluid_empty(&k))
}

/// `TreeMoss.mossyGround`: the podzol under a trunk of a pine forest with the moss floor turns mossy.
pub fn mossy_ground<W: ObjectWorld>(w: &mut W, x: i32, y: i32, z: i32, biome: HabitatBiome) -> Result<u32, W::Error> {
    if !moss_floor(biome) {
        return Ok(0);
    }
    let b = [x, y - 1, z];
    if !w.block(b)?.is("minecraft:podzol") {
        return Ok(0);
    }
    w.set(b, &BlockKey::of("polishforests:mossy_podzol"))?;
    Ok(1)
}

#[allow(clippy::too_many_arguments)]
fn moss<W: ObjectWorld>(w: &mut W, x: i32, y: i32, z: i32, dx: i32, dz: i32, p: f64, sides: &mut [i32; 4], seed: i64) -> Result<u32, W::Error> {
    if unit(seed, x, z, MOSS_SALT) >= p * falloff(dx, dz) {
        return Ok(0);
    }
    let side = if dx.abs() >= dz.abs() {
        if dx > 0 { 1 } else { 3 }
    } else if dz > 0 {
        2
    } else {
        0
    };
    if sides[side] >= PER_SIDE {
        return Ok(0);
    }
    sides[side] += 1;
    for dy in [0, -1, 1] {
        let at = [x, y + dy, z];
        if !free(w, at)? {
            continue;
        }
        let b = below(at);
        if !w.is(b, tags::SUPPORTS_VEGETATION)? || !shape::sturdy_up(&*w.block(b)?) {
            continue;
        }
        if w.block(at)?.is("polishforests:forest_moss_carpet") {
            return Ok(0);
        }
        w.set(at, &moss_carpet())?;
        return Ok(1);
    }
    Ok(0)
}

/// `TreeMoss.write`: moss at the trunk base and along the written flares.
pub fn write_moss<W: ObjectWorld>(w: &mut W, v: &RootVoxels, written: &Written, biome: HabitatBiome, seed: i64) -> Result<u32, W::Error> {
    let mut n = 0;
    if moss_floor(biome) {
        for (i, &f) in v.flare.iter().enumerate() {
            if written.flares[i] {
                let p = at(v, f);
                n += mossy_ground(w, p[0], p[1], p[2], biome)?;
            }
        }
    }
    let (p0, p1) = if pine(biome) { (0.0, 0.0) } else { (0.32, 0.24) };
    if p0 <= 0.0 && p1 <= 0.0 {
        return Ok(n);
    }
    let mut seen: HashSet<[i32; 3]> = HashSet::new();
    let mut sides = [0i32; 4];
    seen.insert([v.x, v.y, v.z]);
    for dx in -1..=1 {
        for dz in -1..=1 {
            if (dx != 0 || dz != 0) && seen.insert([v.x + dx, v.y, v.z + dz]) {
                n += moss(w, v.x + dx, v.y, v.z + dz, dx, dz, p0, &mut sides, seed)?;
            }
        }
    }
    for (i, &f) in v.flare.iter().enumerate() {
        if !written.flares[i] {
            continue;
        }
        let [fx, fy, fz] = at(v, f);
        seen.insert([fx, fy, fz]);
        for (sx, sz) in HORIZONTAL {
            let (x, z) = (fx + sx, fz + sz);
            if seen.insert([x, fy, z]) {
                n += moss(w, x, fy, z, x - v.x, z - v.z, p1, &mut sides, seed)?;
            }
        }
    }
    Ok(n)
}

/// `TreeMoss.tussock`: the tussock at the base of an alder of a natural stand of the alder carr.
pub fn tussock<W: ObjectWorld>(w: &mut W, x: i32, y: i32, z: i32, seed: i64) -> Result<u32, W::Error> {
    let mut n = 0;
    for dx in -1..=1 {
        for dz in -1..=1 {
            if dx == 0 && dz == 0 || dx != 0 && dz != 0 && unit(seed, x + dx, z + dz, TUSSOCK_SALT) >= TUSSOCK_CORNER {
                continue;
            }
            let at = [x + dx, y, z + dz];
            let b = below(at);
            if !free(w, at)? || !w.is(b, tags::DIRT)? || !shape::sturdy_up(&*w.block(b)?) {
                continue;
            }
            w.set(at, &rooted_dirt())?;
            n += 1;
            let up = [at[0], at[1] + 1, at[2]];
            if !shape::air(&*w.block(up)?) {
                continue;
            }
            let u = unit(seed, x + dx, z + dz, TUSSOCK_SALT + 1);
            if u < TUSSOCK_MOSS {
                w.set(up, &moss_carpet())?;
                n += 1;
            } else if (u - TUSSOCK_MOSS) / (1.0 - TUSSOCK_MOSS) < TUSSOCK_SEDGE {
                w.set(up, &BlockKey::of("polishforests:tussock_sedge"))?;
                n += 1;
            }
        }
    }
    Ok(n)
}

/// The hop's longest strand (`TreeHop.MAX_STRAND`).
pub const MAX_STRAND: i32 = 9;
/// `ClimberBlock.MIN_TRUNK_RADIUS`.
pub const MIN_TRUNK_RADIUS: i32 = 5;

/// `TreeHop.treeChance`.
pub fn hop_chance(biome: HabitatBiome, zone: Zone) -> f64 {
    if zone == Zone::RIVERSIDE_WILLOWS {
        return 0.4;
    }
    match biome {
        HabitatBiome::WILLOW_POPLAR_FOREST | HabitatBiome::WILLOW_SCRUB => 0.35,
        HabitatBiome::ELM_ASH_FOREST => 0.22,
        _ => 0.0,
    }
}

/// `TreeHop.unit`.
pub fn hop_unit(world_seed: i64, x: i32, z: i32, k: i64) -> f64 {
    unit(world_seed, x, z, HOP_SALT.wrapping_add(k))
}

/// `TreeHop.strands`.
pub fn strands(world_seed: i64, x: i32, z: i32, chance: f64) -> Option<[i32; 4]> {
    if chance <= 0.0 || hop_unit(world_seed, x, z, 0) >= chance {
        return None;
    }
    let mut out = [0; 4];
    for (s, o) in out.iter_mut().enumerate() {
        let u = hop_unit(world_seed, x, z, 1 + s as i64);
        *o = if u < 0.35 { 0 } else { 2 + ((u - 0.35) / 0.65 * (MAX_STRAND - 1) as f64) as i32 };
    }
    Some(out)
}

/// `ClimberBlock.support`: a thin trunk of radius 5 px or more, or a log or leaves.
pub fn climber_support<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<bool, W::Error> {
    let k = w.block(p)?;
    if is_trunk_block(&k) {
        return Ok(k.property("radius").and_then(|r| r.parse::<i32>().ok()).is_none_or(|r| r >= MIN_TRUNK_RADIUS));
    }
    Ok(w.is(p, tags::LOGS)? || w.is(p, tags::LEAVES)?)
}

/// A `TrunkBlock` of the mod (thin trunks, root flares, the root).
pub fn is_trunk_block(k: &BlockKey) -> bool {
    k.name.strip_prefix("polishforests:").is_some_and(|p| p.ends_with("_trunk") || p.ends_with("_root_flare") || p == "tree_root")
}

fn hop(facing: &str) -> BlockKey {
    BlockKey::of("polishforests:hop").with("facing", facing)
}

/// `TreeHop.write`: the hop on the trunk of a floodplain tree (only on air).
pub fn write_hop<W: ObjectWorld>(w: &mut W, v: &TreeVoxels, biome: HabitatBiome, zone: Zone) -> Result<u32, W::Error> {
    let Some(strands) = strands(w.seed(), v.x(), v.z(), hop_chance(biome, zone)) else {
        return Ok(0);
    };
    let mut placed = 0;
    for i in 0..v.wood_count() {
        let y = v.wood_y(i);
        if !(0..MAX_STRAND).contains(&y) || v.bark(i) == tree_voxels::ROOT || v.parent(i) != tree_voxels::DOWN && !(i == 0 && y == 0) {
            continue;
        }
        if v.radius(i) < MIN_TRUNK_RADIUS {
            continue;
        }
        let stem = [v.x() + v.wood_x(i), v.y() + y, v.z() + v.wood_z(i)];
        if !climber_support(w, stem)? {
            continue;
        }
        for (s, &strand) in strands.iter().enumerate() {
            if y >= strand {
                continue;
            }
            let (dx, dz, side) = from_2d((s as i32 + 2) % 4);
            let at = [stem[0] + dx, stem[1], stem[2] + dz];
            if shape::air(&*w.block(at)?) {
                w.set(at, &hop(opposite(side)))?;
                placed += 1;
            }
        }
    }
    Ok(placed)
}

/// `TreeHop.decorate` (the hop decorator of the vanilla-shaped shrubs): strands on the logs and leaves below the
/// crown top, by side.
pub fn decorate_hop<W: ObjectWorld>(w: &mut W, blocks: &[[i32; 3]], top_y: i32, chance: f64) -> Result<u32, W::Error> {
    let seed = w.seed();
    let mut placed = 0;
    for &b in blocks {
        if b[1] >= top_y || !climber_support(w, b)? {
            continue;
        }
        for (d, (dx, dz)) in HORIZONTAL.iter().enumerate() {
            // get2DDataValue of north, east, south, west.
            let data = [2, 3, 0, 1][d];
            if hop_unit(seed, b[0], b[2], 16 + b[1] as i64 * 4 + data as i64) >= chance {
                continue;
            }
            let at = [b[0] + dx, b[1], b[2] + dz];
            if shape::air(&*w.block(at)?) {
                let side = from_2d(data).2;
                w.set(at, &hop(opposite(side)))?;
                placed += 1;
            }
        }
    }
    Ok(placed)
}
