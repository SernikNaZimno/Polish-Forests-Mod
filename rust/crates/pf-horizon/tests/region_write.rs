//! The decoration region of the bundle (`feature::in_region`) really writes: a block set through the
//! `ExternalFeatureWorld` the decoration gets is in the chunk that comes back, in the centre chunk and in a neighbour
//! (a bare `TerrainRegion` refuses every write, so the region must be wrapped for the writes).

use horizon_core::position::ChunkPos;
use horizon_world::heightmap::HeightmapState;
use horizon_world::nbt::Tag;
use horizon_world::registry::{BlockRegistry, BlockStateId};
use horizon_world::worldgen::anchor::WorldGenerationContext;
use horizon_world::worldgen::block_feature::FeatureBlockBindings;
use horizon_world::worldgen::terrain::{TerrainBlockStates, TerrainChunk};
use horizon_world::DATA_VERSION;
use pf_horizon::feature::in_region;
use pf_horizon::place::decoration::DecorationStats;
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
struct State(u32);

impl HeightmapState for State {
    fn is_air(self) -> bool {
        self.0 < 3
    }
    fn is_air_block(self) -> bool {
        self.0 == 0
    }
    fn has_fluid(self) -> bool {
        false
    }
    fn blocks_motion_in_heightmap(self) -> bool {
        self.0 >= 3
    }
    fn blocks_motion_in_heightmap_no_leaves(self) -> bool {
        self.0 >= 3
    }
}

struct Properties;

impl TerrainBlockStates for Properties {
    type State = State;
    fn heightmap_state(&self, id: BlockStateId) -> State {
        State(id.0)
    }
}

fn registry() -> BlockRegistry {
    // The air kinds a generation chunk asks its registry for, then the block written.
    let names = ["minecraft:air", "minecraft:void_air", "minecraft:cave_air", "minecraft:stone"];
    BlockRegistry::from_nbt(&Tag::compound([
        ("DataVersion", Tag::Int(DATA_VERSION)),
        ("states", Tag::List(names.iter().map(|name| Tag::compound([("id", Tag::String((*name).into()))])).collect())),
        ("defaults", Tag::Compound(names.iter().enumerate().map(|(id, name)| ((*name).into(), Tag::Int(id as i32))).collect())),
    ]))
    .expect("a registry")
}

#[test]
fn the_decoration_region_takes_writes() {
    let registry = registry();
    let generation = WorldGenerationContext::new(0, 16, 8);
    let center = ChunkPos::new(-3, 5);
    let mut chunks = Vec::new();
    for dz in -1..=1 {
        for dx in -1..=1 {
            chunks.push(TerrainChunk::new(ChunkPos::new(center.x + dx, center.z + dz), 0, 16, &registry, Properties).expect("a chunk"));
        }
    }
    let bindings = FeatureBlockBindings::new(&registry, BTreeSet::new()).expect("bindings");
    let stone = BlockStateId(3);
    let (x0, z0) = (center.x * 16, center.z * 16);
    let here = [x0 + 8, 4, z0 + 8];
    let neighbour = [x0 - 1, 7, z0 + 16];
    let (chunks, result) = in_region(chunks, &bindings, generation, 42, center, |w, origin| {
        assert_eq!(origin, [x0, 0, z0]);
        w.set_chunk_block(here, stone)?;
        w.set_chunk_block(neighbour, stone)?;
        assert_eq!(w.block_state(here)?, stone);
        Ok(DecorationStats::default())
    });
    result.expect("the decoration writes");
    assert_eq!(chunks.len(), 9);
    let block = |p: [i32; 3]| {
        let chunk = chunks.iter().find(|c| c.position() == ChunkPos::new(p[0] >> 4, p[2] >> 4)).expect("the chunk");
        chunk.block(p[0], p[1], p[2])
    };
    assert_eq!(block(here), stone);
    assert_eq!(block(neighbour), stone);
    assert_eq!(block([x0 + 8, 5, z0 + 8]), BlockStateId(0));
}
