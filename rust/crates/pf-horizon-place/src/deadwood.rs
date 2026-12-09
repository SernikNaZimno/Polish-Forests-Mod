//! Dead wood (Java `DeadwoodFeature`, feature type `polishforests:procedural_deadwood`): one object of the dead wood
//! planner (`pf_core::tree::deadwood_plan`: a log, a snag, a broken tree, a windthrow or a stump) at a column the dead
//! wood layer picked. The stand map decides at the base column (no stumps in a natural stand, a managed stand keeps a
//! share of the dead trees; step DR1: a birch stand turns most of its dead wood into birches), the ground comes from the
//! habitats of the chunk and its neighbours (unknown over water), and the writer puts the wood on air or blocks trees
//! replace in plan order (a block without its parent is left out), digs the pit of a windthrow first, then the soil of
//! the root plate and the moss carpet or leaf litter beside the written lying wood.

use super::blocks::{shape, BlockKey};
use super::decoration::{tags, DecorationStats, ObjectWorld};
use super::forest::Forest;
use super::habitats::{Around, ChunkHabitats, DryGround};
use super::plant_blocks::{self, can_survive};
use super::tree_extras;
use super::trees;
use pf_core::habitat::Species;
use pf_core::noise;
use pf_core::tree::deadwood_plan::{self, DeadwoodVoxels, COVER_MOSS, SOIL_CORE, SOIL_RIM};
use pf_core::tree::tree_request::Ground;
use pf_core::tree::tree_voxels::{unpack_x, unpack_y, unpack_z};
use pf_core::tree::{StandComposition, StandMap, TreeFormKind};

/// `DeadwoodFeature.place`: the dead wood object of a species (or its stump) with its base at `origin`.
#[allow(clippy::too_many_arguments)]
pub fn place<W: ObjectWorld>(
    forest: &Forest,
    around: &Around,
    w: &mut W,
    species: Species,
    stump: bool,
    form: TreeFormKind,
    origin: [i32; 3],
    stats: &mut DecorationStats,
) -> Result<bool, W::Error> {
    if origin[1] <= w.min_y() {
        return Ok(false);
    }
    let seed = w.seed();
    let (x, z) = (origin[0], origin[2]);
    let stands: &dyn StandMap = &*forest.stands;
    let ground = DryGround(around);
    if ground.top(x, z) != origin[1] - 1 {
        return Ok(false);
    }
    let (mut species, mut form) = (species, form);
    if species != Species::BIRCH && birch(seed, stands, around, x, z) {
        species = Species::BIRCH;
        form = TreeFormKind::NORMAL;
    }
    let Some(request) = deadwood_plan::request(seed, species, form, stump, stands, x, origin[1], z, &ground) else {
        return Ok(false);
    };
    let v = deadwood_plan::plan(&request);
    if v.empty() {
        return Ok(false);
    }
    let wood = write(w, &v, form == TreeFormKind::STUNTED)?;
    if wood == 0 {
        return Ok(false);
    }
    stats.deadwood[request.kind.ordinal()] += 1;
    stats.wood += wood;
    Ok(true)
}

/// Step DR1: the dead wood at (x, z) is a birch of a birch stand (the composition under the decorated chunk's code).
fn birch(seed: i64, stands: &dyn StandMap, around: &Around, x: i32, z: i32) -> bool {
    if !around.known(x, z) {
        return false;
    }
    let code = around.own().codes[ChunkHabitats::index(x & 15, z & 15)];
    stands.composition(x, z, code) == StandComposition::BIRCH && deadwood_plan::birch_draw(seed, x, z)
}

fn replaceable<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<bool, W::Error> {
    let probe = w.probe(p)?;
    Ok(probe.air || probe.replaceable_by_trees)
}

/// `DeadwoodFeature.write`: returns the wood blocks written; `sphagnum` lays the moss beside the wood as sphagnum.
pub fn write<W: ObjectWorld>(w: &mut W, v: &DeadwoodVoxels, sphagnum: bool) -> Result<u32, W::Error> {
    let t = &v.wood;
    let n = t.wood_count();
    let max_y = w.max_y();
    if n == 0 || t.y() >= max_y || !replaceable(w, [t.x() + t.wood_x(0), t.y() + t.wood_y(0), t.z() + t.wood_z(0)])? {
        return Ok(0);
    }
    // The pit of a windthrow before the wood (the roots of the plate hang over it).
    for &p in &v.pit {
        dig(w, t.x() + unpack_x(p), t.y() - 1, t.z() + unpack_z(p), unpack_y(p))?;
    }
    // Which wood blocks are free is read before any is written.
    let mut free = vec![false; n];
    for (i, f) in free.iter_mut().enumerate() {
        let p = [t.x() + t.wood_x(i), t.y() + t.wood_y(i), t.z() + t.wood_z(i)];
        *f = p[1] < max_y && replaceable(w, p)?;
    }
    let written = v.writable(|i| free[i]);
    let mut count = 0;
    for i in 0..n {
        if !written[i] {
            continue;
        }
        let Some(block) = trees::wood(v.species, t.bark(i), t.radius(i), t.parent(i)) else {
            continue;
        };
        w.set([t.x() + t.wood_x(i), t.y() + t.wood_y(i), t.z() + t.wood_z(i)], &block)?;
        count += 1;
    }
    if count == 0 {
        return Ok(0);
    }
    for (i, &s) in v.soil.iter().enumerate() {
        let p = [t.x() + unpack_x(s), t.y() + unpack_y(s), t.z() + unpack_z(s)];
        let here = w.probe(p)?;
        if p[1] < max_y && (here.air || here.replaceable_by_trees && !here.leaves) {
            w.set(p, &soil(v.soil_type[i]))?;
        }
    }
    let seed = w.seed();
    for (i, &c) in v.cover.iter().enumerate() {
        let p = [t.x() + unpack_x(c), t.y(), t.z() + unpack_z(c)];
        // Only beside written wood, so that a cut chain leaves no cover on the free floor.
        if !v.cover_kept(i, &written) || !shape::air(&*w.block(p)?) {
            continue;
        }
        let h = noise::mix(seed ^ noise::key(p[0] as i64, p[2] as i64, 0x0C0E_A11D));
        let state = if v.cover_type[i] == COVER_MOSS {
            BlockKey::of(if sphagnum { "polishforests:sphagnum_carpet" } else { "minecraft:moss_carpet" })
        } else {
            BlockKey::of("minecraft:leaf_litter")
                .with("segment_amount", 1 + ((h as u64 >> 8) & 3))
                .with("facing", tree_extras::from_2d(((h as u64 >> 12) & 3) as i32).2)
        };
        if can_survive(w, p, &state)?.unwrap_or(false) {
            w.set(p, &state)?;
        }
    }
    Ok(count)
}

/// Lowers the ground of a column by `depth` blocks (a windthrow's pit) where the top block at `top` is natural ground
/// with free air or a single plant above and natural ground below the pit; the new floor is coarse, rooted or plain dirt.
fn dig<W: ObjectWorld>(w: &mut W, x: i32, top: i32, z: i32, depth: i32) -> Result<(), W::Error> {
    let above_at = [x, top + 1, z];
    let above = w.block(above_at)?;
    let plant = !shape::air(&above);
    if plant
        && (!w.is(above_at, tags::REPLACEABLE_BY_TREES)?
            || w.is(above_at, tags::LEAVES)?
            || plant_blocks::double_plant(&above.name)
            || !shape::fluid_empty(&above))
    {
        return Ok(());
    }
    for d in 0..=depth {
        if !natural(w, [x, top - d, z])? {
            return Ok(());
        }
    }
    let air = BlockKey::of("minecraft:air");
    if plant {
        w.set(above_at, &air)?;
    }
    for d in 0..depth {
        w.set([x, top - d, z], &air)?;
    }
    let h = noise::mix(noise::key(x as i64, z as i64, 0x9171));
    let floor = match h & 3 {
        0 => "minecraft:rooted_dirt",
        1 => "minecraft:dirt",
        _ => "minecraft:coarse_dirt",
    };
    w.set([x, top - depth, z], &BlockKey::of(floor))
}

/// Natural ground a pit may go into: `#minecraft:dirt` but not mud or muddy mangrove roots.
fn natural<W: ObjectWorld>(w: &mut W, p: [i32; 3]) -> Result<bool, W::Error> {
    if !w.is(p, tags::DIRT)? {
        return Ok(false);
    }
    let k = w.block(p)?;
    Ok(!k.is("minecraft:mud") && !k.is("minecraft:muddy_mangrove_roots"))
}

fn soil(kind: i8) -> BlockKey {
    BlockKey::of(match kind {
        SOIL_CORE => "minecraft:rooted_dirt",
        SOIL_RIM => "minecraft:coarse_dirt",
        _ => "minecraft:dirt",
    })
}

#[cfg(test)]
mod tests {
    use super::super::decoration::MapWorld;
    use super::*;
    use pf_core::tree::deadwood_plan::{DeadwoodRequest, Kind};
    use pf_core::tree::{AgeClass, CrownLayer};

    #[test]
    fn a_log_lies_on_the_ground_with_its_cover() {
        let flat = |_: i32, _: i32| 63;
        let mut w = MapWorld { seed: 9, min_y: -64, max_y: 319, ..MapWorld::default() };
        for x in -24..=24 {
            for z in -24..=24 {
                w.blocks.insert([x, 63, z], BlockKey::of("minecraft:grass_block"));
                w.blocks.insert([x, 62, z], BlockKey::of("minecraft:dirt"));
            }
        }
        let mut wood = 0;
        for (i, kind) in [Kind::LOG, Kind::WINDTHROW, Kind::STUMP, Kind::SNAG].into_iter().enumerate() {
            let r = DeadwoodRequest::new(
                Species::OAK, kind, CrownLayer::CANOPY, AgeClass::OLD_GROWTH, true, 9, (i as i32 - 2) * 10, 64, 0, &flat,
                TreeFormKind::NORMAL,
            );
            let v = deadwood_plan::plan(&r);
            if !v.empty() {
                wood += write(&mut w, &v, false).unwrap();
            }
        }
        assert!(wood > 0);
        assert!(w.blocks.values().any(|k| k.name == "polishforests:oak_trunk" || k.name == "minecraft:oak_log"));
    }
}
