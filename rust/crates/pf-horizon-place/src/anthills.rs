//! The anthills of a chunk (Java `AnthillFeature`, the last feature of step 10, after the vegetation): the mounds of the
//! red wood ant of `pf_core::stand::anthill_plan` whose home is the decorated chunk, sited on the habitat codes of the
//! chunk and its neighbours (no forest blend, as `VegetationColumns.region`) and the stand map of the world. The sited
//! tries of a candidate are written in order until one fits whole: dry ground of the chunk habitats at most one block
//! uneven with full top blocks, no wood (trunks, root flares, roots, logs, saplings) in the footprint and the ring around
//! it, and only air, plants a tree would replace (not leaves) or snow in the mound's way. The mound replaces those
//! plants (and the upper halves of double plants above it) with `polishforests:anthill` layers.

use super::blocks::{shape, BlockKey};
use super::decoration::{tags, DecorationStats, ObjectWorld};
use super::forest::Forest;
use super::habitats::{Around, ChunkHabitats};
use super::plant_blocks::{self, ANTHILL_MAX_LAYERS};
use super::tree_extras;
use pf_core::stand::anthill_plan::{self, Anthill, Site};
use pf_core::stand::ecotone::Region;
use pf_core::tree::{AgeClass, StandMap};

/// `AnthillFeature.PIECE_GAP`: least distance of a mound from any structure piece.
const PIECE_GAP: i32 = 2;

/// Why a sited mound was not written (`AnthillFeature.Rejection`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    Terrain,
    Uneven,
    Wood,
    Obstacle,
}

struct ChunkSite<'a> {
    region: Region<'a>,
    stands: &'a dyn StandMap,
    min_x: i32,
    min_z: i32,
}

impl Site for ChunkSite<'_> {
    fn code(&self, x: i32, z: i32) -> i32 {
        self.region.at(x - self.min_x, z - self.min_z)
    }

    fn gap_depth(&self, x: i32, z: i32) -> f64 {
        self.stands.gap_depth(x, z)
    }

    fn light_stand(&self, x: i32, z: i32) -> bool {
        self.stands.age_class(x, z) != AgeClass::POLE_STAGE
    }
}

/// The mounds of the chunk that the plan sites (the candidates the siting keeps), whether written or not.
pub fn sited(forest: &Forest, around: &Around, seed: i64) -> Vec<Vec<Anthill>> {
    let (cx, cz) = (around.chunk_x, around.chunk_z);
    let candidates = anthill_plan::candidates_in_chunk(seed, cx, cz);
    if candidates.is_empty() {
        return Vec::new();
    }
    let codes = around.codes();
    let site = ChunkSite {
        region: Region::of(cx, cz, &codes, forest.k),
        stands: &*forest.stands,
        min_x: around.own().min_x(),
        min_z: around.own().min_z(),
    };
    let (i, j) = (anthill_plan::cell_of_chunk(cx), anthill_plan::cell_of_chunk(cz));
    candidates
        .iter()
        .filter(|a| anthill_plan::why_not(seed, i, j, a, &site, forest.k).is_none())
        .map(|a| anthill_plan::sited_tries(seed, i, j, a, &site, forest.k))
        .collect()
}

/// Writes the anthills of the chunk (`AnthillFeature.placeChunk`); returns the mounds written.
pub fn place<W: ObjectWorld>(forest: &Forest, around: &Around, w: &mut W, stats: &mut DecorationStats) -> Result<u32, W::Error> {
    let mut placed = 0;
    for tries in sited(forest, around, w.seed()) {
        for p in &tries {
            if write(w, around.own(), p)?.is_none() {
                placed += 1;
                break;
            }
        }
    }
    stats.anthills += placed;
    Ok(placed)
}

/// Wood of the stand: trunks, root flares, the root, logs and saplings (`AnthillFeature.wood`).
fn wood<W: ObjectWorld>(w: &mut W, p: [i32; 3], k: &BlockKey) -> Result<bool, W::Error> {
    Ok(tree_extras::is_trunk_block(k)
        || k.name.ends_with("_sapling")
        || w.is(p, tags::LOGS)?
        || w.is(p, plant_blocks::tags::SAPLINGS)?)
}

/// A plant the mound may replace: what a tree replaces, but no leaves and no other mound, or a snow layer.
fn plant<W: ObjectWorld>(w: &mut W, p: [i32; 3], k: &BlockKey) -> Result<bool, W::Error> {
    Ok(w.is(p, tags::REPLACEABLE_BY_TREES)? && !w.is(p, tags::LEAVES)? && !k.is("polishforests:anthill") || k.is("minecraft:snow"))
}

/// Writes the mound, or returns why it does not fit (then nothing is written).
pub fn write<W: ObjectWorld>(w: &mut W, habitats: &ChunkHabitats, a: &Anthill) -> Result<Option<Rejection>, W::Error> {
    let width = a.width();
    let mut tops = vec![0; (width * width) as usize];
    let (mut low, mut high) = (i32::MAX, i32::MIN);
    for dx in 0..width {
        for dz in 0..width {
            let (x, z) = (a.x + dx, a.z + dz);
            let i = ChunkHabitats::index(x & 15, z & 15);
            if habitats.has_water(i) || habitats.piece_distance(i) <= PIECE_GAP || habitats.cave_opened(i) || habitats.blocked(i) {
                return Ok(Some(Rejection::Terrain));
            }
            let top = habitats.top[i] as i32;
            let p = [x, top, z];
            let ground = w.block(p)?;
            if !shape::sturdy_up(&ground) || wood(w, p, &ground)? {
                return Ok(Some(Rejection::Uneven));
            }
            tops[(dx * width + dz) as usize] = top;
            low = low.min(top);
            high = high.max(top);
        }
    }
    if high - low > 1 {
        return Ok(Some(Rejection::Uneven));
    }
    let (chunk_x, chunk_z) = (a.x >> 4, a.z >> 4);
    let blocks = (a.height() + ANTHILL_MAX_LAYERS - 1) / ANTHILL_MAX_LAYERS;
    for x in a.x - 1..=a.x + width {
        for z in a.z - 1..=a.z + width {
            if x >> 4 != chunk_x || z >> 4 != chunk_z {
                continue;
            }
            for y in low..=high + blocks + 1 {
                let p = [x, y, z];
                let k = w.block(p)?;
                if wood(w, p, &k)? {
                    return Ok(Some(Rejection::Wood));
                }
            }
        }
    }
    for dx in 0..width {
        for dz in 0..width {
            let n = (a.layers_at(dx, dz) + ANTHILL_MAX_LAYERS - 1) / ANTHILL_MAX_LAYERS;
            for y in 1..=n {
                let p = [a.x + dx, tops[(dx * width + dz) as usize] + y, a.z + dz];
                let k = w.block(p)?;
                if !shape::air(&k) && !plant(w, p, &k)? {
                    return Ok(Some(Rejection::Obstacle));
                }
            }
        }
    }
    let air = BlockKey::of("minecraft:air");
    for dx in 0..width {
        for dz in 0..width {
            let (x, z) = (a.x + dx, a.z + dz);
            let mut y = tops[(dx * width + dz) as usize] + 1;
            let mut layers = a.layers_at(dx, dz);
            let snow = w.block([x, y, z])?.is("minecraft:snow");
            while layers > 0 {
                let here = layers.min(ANTHILL_MAX_LAYERS);
                w.set([x, y, z], &plant_blocks::anthill(here))?;
                layers -= here;
                y += 1;
            }
            // The upper halves of the replaced tall plants above the mound.
            let above = y;
            while plant_blocks::double_plant(&w.block([x, y, z])?.name) {
                w.set([x, y, z], &air)?;
                y += 1;
            }
            // The snow of the freezing on the mound, where a snow layer can stand (on a full mound block).
            if snow && shape::air(&*w.block([x, above, z])?) && shape::sturdy_up(&*w.block([x, above - 1, z])?) {
                w.set([x, above, z], &BlockKey::of("minecraft:snow"))?;
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::super::decoration::MapWorld;
    use super::*;
    use pf_core::stand::anthill_plan::Size;

    fn habitats(top: i16) -> ChunkHabitats {
        ChunkHabitats {
            chunk_x: 0,
            chunk_z: 0,
            codes: [0; 256],
            top: [top; 256],
            water: [super::super::habitats::NO_WATER; 256],
            oceanicity: 0.0,
            mountain_influence: 0.0,
            structures: [pf_core::surface::structure_ground::NO_PIECES; 256],
            cave_opened: [0; 4],
            blocked: [0; 4],
            open_trees: [0; 4],
        }
    }

    #[test]
    fn a_mound_replaces_plants_and_stops_at_wood() {
        let mut w = MapWorld { seed: 1, min_y: -64, max_y: 319, ..MapWorld::default() };
        for x in 0..16 {
            for z in 0..16 {
                w.blocks.insert([x, 63, z], BlockKey::of("minecraft:podzol"));
            }
        }
        w.blocks.insert([5, 64, 5], BlockKey::of("polishforests:bilberry"));
        let size = Size::MEDIUM;
        let width = size.width();
        let layers: Vec<i32> = (0..width * width).map(|i| 3 + i % 9).collect();
        let a = Anthill { x: 4, z: 4, size, layers, priority: 0.5, light: true };
        assert_eq!(write(&mut w, &habitats(63), &a).unwrap(), None);
        assert!(w.blocks[&[5, 64, 5]].is("polishforests:anthill"));
        assert!(w.blocks.values().any(|k| k.is("polishforests:anthill") && k.property("layers") == Some("8")));
        let mut wooded = MapWorld { seed: 1, min_y: -64, max_y: 319, ..MapWorld::default() };
        for x in 0..16 {
            for z in 0..16 {
                wooded.blocks.insert([x, 63, z], BlockKey::of("minecraft:podzol"));
            }
        }
        wooded.blocks.insert([3, 64, 3], BlockKey::of("polishforests:oak_trunk").with("parent", "down").with("radius", 4));
        assert_eq!(write(&mut wooded, &habitats(63), &a).unwrap(), Some(Rejection::Wood));
    }
}
