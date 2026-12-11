//! The Tatra details (Java `TatraDetailsFeature`, `polishforests:tatra/details` at the end of the vegetation step): the
//! anchors of the chunk (waterfall, karst spring, cave mouth, shepherd's hut) built from the plans of `pf_core::tatra`
//! over the ground of the 3 x 3 chunks of the write window, then the boulders of the moraines, valley floors and block
//! fields with rock lichens and scree. Nothing outside the reach of a massif. Every random value is hashed from the seed
//! and the place; every plan and boulder writes only into its own chunk.

use super::blocks::{shape, BlockKey};
use super::decoration::{tags, DecorationStats, ObjectWorld};
use super::habitats::{Around, ChunkHabitats};
use super::world::PolandWorld;
use pf_core::habitat::{Habitat, Mode, Zone};
use pf_core::landscape::{Landform, Substrate};
use pf_core::noise::Noise;
use pf_core::tatra::{self, Kind, OutOfWindow, Piece, Placement, Read, Site, TerrainView};
use std::collections::HashMap;

/// Salt of the field of the block fields and of the boulder candidates.
const FIELD_SALT: i64 = 0x6B3D_F20A_91C5_E748u64 as i64;
const BOULDER_SALT: i64 = 0x1C85_7AE4_D3F9_2B60u64 as i64;
/// Boulder candidates per chunk.
const CANDIDATES: i32 = 14;
/// Share of the boulder candidates that a forest keeps.
const FOREST_SHARE: f64 = 0.25;
/// Lowest ground of the block fields (m).
const FIELD_FROM: f64 = 1_000.0;

/// Indexes of [`DecorationStats::tatra`].
pub const WATERFALLS: usize = 0;
pub const SPRINGS: usize = 1;
pub const MOUTHS: usize = 2;
pub const HUTS: usize = 3;
pub const BOULDERS: usize = 4;
pub const REJECTED: usize = 5;

/// `BlockState.canBeReplaced()` (the `replaceable` property): air, fluids, the replaceable vanilla plants and snow, and
/// the mod's ground plants but the flower beds.
pub fn can_be_replaced(k: &BlockKey) -> bool {
    use super::plant_blocks::{BERRY_SHRUBS, COVERS, HERBS, TALL};
    if shape::air(k) {
        return true;
    }
    let (namespace, path) = k.name.split_once(':').unwrap_or(("minecraft", k.name.as_str()));
    if namespace == "polishforests" {
        return BERRY_SHRUBS.contains(&path) || COVERS.contains(&path) || HERBS.contains(&path) || TALL.contains(&path) || path == "hop";
    }
    matches!(
        path,
        "water" | "lava" | "short_grass" | "tall_grass" | "fern" | "large_fern" | "dead_bush" | "bush" | "short_dry_grass"
            | "tall_dry_grass" | "vine" | "glow_lichen" | "snow" | "seagrass" | "tall_seagrass" | "hanging_roots" | "leaf_litter"
            | "crimson_roots" | "warped_roots" | "nether_sprouts" | "fire" | "soul_fire" | "structure_void" | "light"
            | "bubble_column" | "resin_clump" | "sculk_vein"
    )
}

/// An empty collision shape (`getCollisionShape(level, pos).isEmpty()`): air, fluids, plants without collision.
pub fn no_collision(k: &BlockKey) -> bool {
    if can_be_replaced(k) {
        return true;
    }
    let (namespace, path) = k.name.split_once(':').unwrap_or(("minecraft", k.name.as_str()));
    if namespace == "polishforests" {
        return super::plant_blocks::SEASONAL.contains(&path) || path.ends_with("_sapling");
    }
    path.ends_with("_sapling")
        || path.ends_with("_tulip")
        || path.ends_with("_torch")
        || path.ends_with("_mushroom")
        || matches!(
            path,
            "dandelion" | "poppy" | "blue_orchid" | "allium" | "azure_bluet" | "oxeye_daisy" | "cornflower" | "lily_of_the_valley"
                | "sunflower" | "lilac" | "rose_bush" | "peony" | "pink_petals" | "wildflowers" | "firefly_bush" | "sugar_cane"
                | "kelp" | "kelp_plant" | "cobweb" | "small_dripleaf" | "big_dripleaf_stem" | "sweet_berry_bush" | "torch"
                | "spore_blossom" | "cave_vines" | "cave_vines_plant" | "pale_hanging_moss" | "closed_eyeblossom"
                | "open_eyeblossom" | "torchflower" | "wither_rose"
        )
}

/// `BlockState.isSolid()` (the legacy solid flag: a collision shape at least 0.73 of a block on average, or a block tall):
/// full blocks, slabs, stairs, fences, walls, snow and anthills of 3 layers or more.
pub fn solid(k: &BlockKey) -> bool {
    if shape::air(k) || k.name == "minecraft:water" || k.name == "minecraft:lava" {
        return false;
    }
    let path = k.name.split_once(':').map_or(k.name.as_str(), |(_, p)| p);
    if path == "snow" || path == "anthill" {
        return k.property("layers").is_none_or(|l| l.parse::<i32>().unwrap_or(8) >= 3);
    }
    shape::sturdy_up(k) || ["_slab", "_stairs", "_fence", "_fence_gate", "_wall"].iter().any(|s| path.ends_with(s))
}

/// `BlockState.hasBlockEntity()` for the blocks a generated chunk can hold (structure containers and spawners).
pub fn has_block_entity(k: &BlockKey) -> bool {
    let path = k.name.split_once(':').map_or(k.name.as_str(), |(_, p)| p);
    path.ends_with("chest")
        || path.ends_with("_sign")
        || path.ends_with("_banner")
        || path.ends_with("_bed")
        || path.ends_with("shulker_box")
        || path.ends_with("_head")
        || path.ends_with("_skull")
        || matches!(
            path,
            "barrel" | "spawner" | "trial_spawner" | "vault" | "furnace" | "blast_furnace" | "smoker" | "hopper" | "dispenser"
                | "dropper" | "brewing_stand" | "lectern" | "bell" | "beehive" | "bee_nest" | "decorated_pot" | "suspicious_sand"
                | "suspicious_gravel" | "chiseled_bookshelf" | "campfire" | "soul_campfire" | "jukebox" | "crafter" | "creaking_heart"
        )
}

/// The block of the rock of a Tatra column (`TatraDetailsFeature.rock`).
pub fn rock(rock: Substrate) -> BlockKey {
    BlockKey::of(match rock {
        Substrate::CRYSTALLINE => "polishforests:gneiss",
        Substrate::LIMESTONE => "polishforests:limestone",
        Substrate::DOLOMITE => "polishforests:dolomite",
        _ => "polishforests:tatra_granite",
    })
}

/// The scree of the rock (`TatraDetailsFeature.scree`).
pub fn scree(rock: Substrate) -> BlockKey {
    BlockKey::of(if rock == Substrate::LIMESTONE || rock == Substrate::DOLOMITE {
        "polishforests:limestone_scree"
    } else {
        "polishforests:granite_scree"
    })
}

fn direction(d: i32) -> &'static str {
    match d & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// The block state of a placement (`TatraDetailsFeature.state`).
pub fn state(p: &Placement, rock_of: Substrate) -> BlockKey {
    match p.piece {
        Piece::Air => BlockKey::of("minecraft:air"),
        Piece::Rock => rock(rock_of),
        Piece::Scree => scree(rock_of),
        Piece::Source => BlockKey::of("minecraft:water"),
        // FlowingFluid.getFlowing(7, false) and (8, true) as legacy blocks: levels 8 - 7 and 8 - 8 + 8.
        Piece::FlowLip => BlockKey::of("minecraft:water").with("level", 1),
        Piece::Fall => BlockKey::of("minecraft:water").with("level", 8),
        Piece::Lichen => BlockKey::of("polishforests:rock_lichen").with("segment_amount", p.param.clamp(2, 4)),
        Piece::Planks => BlockKey::of("polishforests:larch_planks"),
        Piece::Log => BlockKey::of("polishforests:larch_log").with("axis", if p.param == 0 { "x" } else { "z" }),
        Piece::Stairs => BlockKey::of("polishforests:larch_stairs").with("facing", direction(p.param)),
        Piece::Hay => BlockKey::of("minecraft:hay_block"),
    }
}

/// The ground the planners read (`TatraDetailsFeature.Region`): the planned tops of the 3 x 3 chunks and the blocks of
/// the region. A world error is kept and reported after the plan.
struct Region<'a, W: ObjectWorld> {
    w: &'a mut W,
    around: &'a Around,
    min_y: i32,
    error: Option<W::Error>,
}

impl<W: ObjectWorld> Region<'_, W> {
    fn in_window(&self, x: i32, z: i32) -> bool {
        let dx = (x >> 4) - self.around.chunk_x;
        let dz = (z >> 4) - self.around.chunk_z;
        (-1..=1).contains(&dx) && (-1..=1).contains(&dz)
    }

    fn block(&mut self, x: i32, y: i32, z: i32) -> Read<std::sync::Arc<BlockKey>> {
        if !self.in_window(x, z) {
            return Err(OutOfWindow);
        }
        match self.w.block([x, y, z]) {
            Ok(k) => Ok(k),
            Err(e) => {
                self.error.get_or_insert(e);
                Err(OutOfWindow)
            }
        }
    }

    fn tag(&mut self, x: i32, y: i32, z: i32, tag: &str) -> Read<bool> {
        if !self.in_window(x, z) {
            return Err(OutOfWindow);
        }
        match self.w.is([x, y, z], tag) {
            Ok(b) => Ok(b),
            Err(e) => {
                self.error.get_or_insert(e);
                Err(OutOfWindow)
            }
        }
    }

    fn top_of(&self, x: i32, z: i32) -> Read<i32> {
        let h = self.around.at(x, z).ok_or(OutOfWindow)?;
        Ok(h.top[ChunkHabitats::index(x & 15, z & 15)] as i32)
    }
}

impl<W: ObjectWorld> TerrainView for Region<'_, W> {
    fn top(&mut self, x: i32, z: i32) -> Read<i32> {
        self.top_of(x, z)
    }

    fn solid(&mut self, x: i32, y: i32, z: i32) -> Read<bool> {
        let k = self.block(x, y, z)?;
        Ok(solid(&k) && !self.tag(x, y, z, tags::LOGS)? && !self.tag(x, y, z, tags::LEAVES)?)
    }

    fn fluid(&mut self, x: i32, y: i32, z: i32) -> Read<bool> {
        let k = self.block(x, y, z)?;
        Ok(!shape::fluid_empty(&k))
    }

    fn writable(&self, x: i32, z: i32) -> bool {
        self.around.known(x, z)
    }

    fn log(&mut self, x: i32, y: i32, z: i32) -> Read<bool> {
        self.tag(x, y, z, tags::LOGS)
    }

    fn min_y(&self) -> i32 {
        self.min_y
    }
}

/// Places the Tatra details of the chunk (`TatraDetailsFeature.place`).
pub fn place<W: ObjectWorld>(
    world: &PolandWorld,
    around: &Around,
    w: &mut W,
    stats: &mut DecorationStats,
) -> Result<(), W::Error> {
    let m = world.model();
    let (cx, cz) = (around.chunk_x, around.chunk_z);
    let (x0, z0) = ((cx << 4) as f64, (cz << 4) as f64);
    if !m.has_tatra() || !m.tatra_near(x0, z0, x0 + 15.0, z0 + 15.0) {
        return Ok(());
    }
    let h = around.own();
    let present_day = world.settings().mode() == Mode::PRESENT_DAY;
    let code = |x: f64, z: f64| h.codes[ChunkHabitats::index(x as i32 & 15, z as i32 & 15)];
    let sites = tatra::in_chunk(m, cx, cz, present_day, Some(&code));
    let min_y = w.min_y();
    let mut region = Region { w, around, min_y, error: None };
    for site in &sites {
        match build(&mut region, site) {
            Ok(true) => stats.tatra[kind_index(site.kind)] += 1,
            Ok(false) | Err(OutOfWindow) => stats.tatra[REJECTED] += 1,
        }
        if let Some(e) = region.error.take() {
            return Err(e);
        }
    }
    let mut reserved = Vec::new();
    for dx in -1..=1 {
        for dz in -1..=1 {
            if dx == 0 && dz == 0 {
                reserved.extend(sites.iter().copied());
            } else {
                reserved.extend(tatra::in_chunk(m, cx + dx, cz + dz, present_day, None));
            }
        }
    }
    let result = boulders(world, &mut region, h, &reserved, stats);
    if let Some(e) = region.error.take() {
        return Err(e);
    }
    if result.is_err() {
        stats.tatra[REJECTED] += 1;
    }
    Ok(())
}

fn kind_index(kind: Kind) -> usize {
    match kind {
        Kind::Waterfall => WATERFALLS,
        Kind::Spring => SPRINGS,
        Kind::CaveMouth => MOUTHS,
        Kind::ShepherdHut => HUTS,
    }
}

fn build<W: ObjectWorld>(region: &mut Region<'_, W>, site: &Site) -> Read<bool> {
    let plan = match site.kind {
        Kind::Waterfall => tatra::waterfall(region, site.x, site.z, site.seed)?.map(|p| p.placements),
        Kind::Spring => tatra::spring(region, site.x, site.z, site.seed)?.map(|p| p.placements),
        Kind::CaveMouth => tatra::mouth(region, site.x, site.z, site.seed)?.map(|p| p.placements),
        Kind::ShepherdHut => tatra::hut(region, site.x, site.z, site.seed)?.map(|p| p.placements),
    };
    let Some(plan) = plan else {
        return Ok(false);
    };
    apply(region, &plan, site.rock)?;
    Ok(true)
}

/// Writes the plan into the window, then clears what stood over its highest cells (`apply`, `clearAbove`).
fn apply<W: ObjectWorld>(region: &mut Region<'_, W>, plan: &[Placement], rock_of: Substrate) -> Read<()> {
    for p in plan {
        if !region.in_window(p.x, p.z) {
            continue;
        }
        let state = state(p, rock_of);
        if p.piece == Piece::Lichen {
            let old = region.block(p.x, p.y, p.z)?;
            if !(shape::air(&old) || can_be_replaced(&old)) {
                continue;
            }
        }
        set(region, [p.x, p.y, p.z], &state)?;
    }
    // The highest planned cell of each writable column; Java walks a HashMap, but each column is cleared on its own.
    let mut highest: HashMap<(i32, i32), Placement> = HashMap::new();
    let mut order = Vec::new();
    for p in plan {
        if region.around.known(p.x, p.z) {
            match highest.get_mut(&(p.x, p.z)) {
                Some(a) => {
                    if p.y > a.y {
                        *a = *p;
                    }
                }
                None => {
                    highest.insert((p.x, p.z), *p);
                    order.push((p.x, p.z));
                }
            }
        }
    }
    let air = BlockKey::of("minecraft:air");
    for c in order {
        let top = highest[&c];
        for y in top.y + 1..=top.y + 3 {
            let s = region.block(top.x, y, top.z)?;
            if shape::air(&s)
                || region.tag(top.x, y, top.z, tags::LOGS)?
                || region.tag(top.x, y, top.z, tags::LEAVES)?
                || !shape::fluid_empty(&s)
                || !(s.is("minecraft:snow") || can_be_replaced(&s) || no_collision(&s))
            {
                break;
            }
            set(region, [top.x, y, top.z], &air)?;
        }
    }
    Ok(())
}

fn set<W: ObjectWorld>(region: &mut Region<'_, W>, pos: [i32; 3], k: &BlockKey) -> Read<()> {
    if let Err(e) = region.w.set(pos, k) {
        region.error.get_or_insert(e);
        return Err(OutOfWindow);
    }
    Ok(())
}

/// The boulders of the chunk (`TatraDetailsFeature.boulders`).
fn boulders<W: ObjectWorld>(
    world: &PolandWorld,
    region: &mut Region<'_, W>,
    h: &ChunkHabitats,
    reserved: &[Site],
    stats: &mut DecorationStats,
) -> Read<()> {
    let m = world.model();
    let seed = world.seed();
    let (cx, cz) = (region.around.chunk_x, region.around.chunk_z);
    let field = Noise::new(seed ^ FIELD_SALT);
    for i in 0..CANDIDATES {
        let lx = tatra::MAX_RADIUS + (tatra::unit(seed ^ BOULDER_SALT, cx * 64 + i, cz * 3 + 1) * 10.0) as i32;
        let lz = tatra::MAX_RADIUS + (tatra::unit(seed ^ BOULDER_SALT, cx * 64 + i, cz * 3 + 2) * 10.0) as i32;
        let idx = ChunkHabitats::index(lx, lz);
        // No caves, no blocked columns and no structure pieces nearby in a Horizon "Poland" world (`habitats.rs`).
        if h.has_water(idx) {
            continue;
        }
        let zone = Habitat::zone(h.codes[idx]);
        if zone == Zone::CHANNEL || zone == Zone::SNOW_PATCH {
            continue;
        }
        let (x, z) = ((cx << 4) + lx, (cz << 4) + lz);
        if reserved.iter().any(|s| (s.x - x).abs().max((s.z - z).abs()) <= tatra::EXTENT + tatra::MAX_RADIUS) {
            continue;
        }
        let s = m.sample(x as f64, z as f64);
        let Some(rock_of) = s.terrain.rock else {
            continue;
        };
        if s.terrain.w_tatra < 0.5 || s.has_water() {
            continue;
        }
        let top = h.top[idx] as i32;
        let steep = (region.top_of(x + 1, z)? - top)
            .abs()
            .max((region.top_of(x - 1, z)? - top).abs())
            .max((region.top_of(x, z + 1)? - top).abs().max((region.top_of(x, z - 1)? - top).abs()));
        if steep > 1 || !region.solid(x, top, z)? {
            continue;
        }
        let bits = s.terrain.landform_bits;
        let height = s.surface;
        let patch = field.fbm(x as f64, z as f64, 260.0, 2, 0.5);
        let u = tatra::unit(seed ^ BOULDER_SALT, cx * 64 + i, cz * 3 + 3);
        let field_forms =
            Landform::SCREE.bit() | Landform::CIRQUE.bit() | Landform::MORAINE.bit() | Landform::GULLY.bit() | Landform::U_VALLEY.bit();
        let block_field = height >= FIELD_FROM && (bits & field_forms) != 0 && patch > 0.2;
        let radius = if block_field {
            if u < 0.45 {
                1
            } else if u < 0.8 {
                2
            } else {
                3
            }
        } else if (bits & Landform::MORAINE.bit()) != 0 {
            if u >= 0.55 {
                continue;
            }
            if u < 0.35 {
                1
            } else if u < 0.52 {
                2
            } else {
                3
            }
        } else if (bits & (Landform::U_VALLEY.bit() | Landform::MOUNTAIN_VALLEY.bit())) != 0 {
            if u >= 0.25 {
                continue;
            }
            if u < 0.18 {
                1
            } else {
                2
            }
        } else {
            if u >= 0.04 {
                continue;
            }
            1 + (u * 50.0) as i32 % 2
        };
        if block_field && u >= 0.9 {
            continue;
        }
        let forest = Habitat::biome(h.codes[idx]).is_forest();
        if forest && tatra::unit(seed ^ BOULDER_SALT, cx * 64 + i, cz * 3 + 4) >= FOREST_SHARE {
            continue;
        }
        let carbonate = rock_of == Substrate::LIMESTONE || rock_of == Substrate::DOLOMITE;
        let plan = tatra::boulder(
            seed ^ BOULDER_SALT ^ (x as i64).wrapping_mul(31) ^ z as i64,
            x,
            top,
            z,
            radius,
            if carbonate { 25 } else { 45 },
        );
        let stone = rock(rock_of);
        let mut placed = 0;
        for p in &plan {
            if !region.in_window(p.x, p.z) {
                continue;
            }
            let old = region.block(p.x, p.y, p.z)?;
            if p.piece == Piece::Rock {
                if region.tag(p.x, p.y, p.z, tags::LOGS)?
                    || region.tag(p.x, p.y, p.z, tags::LEAVES)?
                    || !shape::fluid_empty(&old)
                    || has_block_entity(&old)
                {
                    continue;
                }
                set(region, [p.x, p.y, p.z], &stone)?;
                placed += 1;
            } else if p.piece == Piece::Lichen
                && (shape::air(&old) || can_be_replaced(&old))
                && !region.tag(p.x, p.y, p.z, tags::LEAVES)?
            {
                set(region, [p.x, p.y, p.z], &state(p, rock_of))?;
            }
        }
        if placed == 0 {
            continue;
        }
        if block_field && radius >= 2 && !forest {
            debris(region, rock_of, seed, x, z, radius, cx, cz)?;
        }
        stats.tatra[BOULDERS] += 1;
    }
    Ok(())
}

/// The ground around a large boulder of a block field turns to scree where it is soil (`debris`).
#[allow(clippy::too_many_arguments)]
fn debris<W: ObjectWorld>(
    region: &mut Region<'_, W>,
    rock_of: Substrate,
    seed: i64,
    x: i32,
    z: i32,
    radius: i32,
    cx: i32,
    cz: i32,
) -> Read<()> {
    let scree = scree(rock_of);
    let air = BlockKey::of("minecraft:air");
    let reach = radius + 2;
    for dx in -reach..=reach {
        for dz in -reach..=reach {
            if dx * dx + dz * dz > reach * reach || tatra::unit(seed ^ 0x3A9D, x + dx, z + dz) < 0.5 {
                continue;
            }
            let (wx, wz) = (x + dx, z + dz);
            if (wx >> 4) != cx || (wz >> 4) != cz {
                continue;
            }
            let top = region.top_of(wx, wz)?;
            if region.tag(wx, top, wz, SUBSTRATE_OVERWORLD)? || region.tag(wx, top, wz, tags::SAND)? {
                set(region, [wx, top, wz], &scree)?;
                let above = region.block(wx, top + 1, wz)?;
                if !shape::air(&above) && can_be_replaced(&above) && shape::fluid_empty(&above) {
                    set(region, [wx, top + 1, wz], &air)?;
                }
            }
        }
    }
    Ok(())
}

/// `BlockTags.SUBSTRATE_OVERWORLD`.
pub const SUBSTRATE_OVERWORLD: &str = "minecraft:substrate_overworld";
