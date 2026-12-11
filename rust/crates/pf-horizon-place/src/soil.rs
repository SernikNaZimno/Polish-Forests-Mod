//! The soil ecotones before the decoration of a chunk (Java `PolandChunkGenerator.blendSoil`, rule Z10, step S8b):
//! the top block of each dry column takes the soil of a column across a habitat border within the belt of the pair,
//! where the world still holds the top of the column's own soil.

use super::blocks;
use super::decoration::ObjectWorld;
use super::forest::{Forest, ForestWorld};
use super::habitats::Around;
use pf_core::stand::ecotone::Region;
use pf_core::surface::Material;
use pf_core::surface::soil_blend::{self, KEEP};

/// Blends the chunk's top soil; returns the blocks changed.
pub fn blend<W: ObjectWorld>(world: &dyn ForestWorld, forest: &Forest, around: &Around, w: &mut W) -> Result<u32, W::Error> {
    let own = around.own();
    let region = Region::of(around.chunk_x, around.chunk_z, &around.codes(), forest.k).with_blend(Some(&forest.blend));
    // The columns with water, those on or next to a structure piece and the blocked ones keep their soil.
    let skip: Vec<bool> = (0..256).map(|i| own.has_water(i) || own.piece_distance(i) <= 1 || own.blocked(i)).collect();
    if skip.iter().all(|&s| s) {
        return Ok(0);
    }
    let tops = soil_blend::tops(&region, world.seed(), world.soil_builder(), Some(&skip));
    let mut changed = 0;
    for (i, &t) in tops.iter().enumerate() {
        if t == KEEP {
            continue;
        }
        let pos = [own.min_x() + (i as i32 >> 4), own.top[i] as i32, own.min_z() + (i as i32 & 15)];
        let (from, to) = (Material::ALL[(t >> 8) as usize], Material::ALL[(t & 0xFF) as usize]);
        if *w.block(pos)? == blocks::material(from) {
            w.set(pos, &blocks::material(to))?;
            changed += 1;
        }
    }
    Ok(changed)
}
