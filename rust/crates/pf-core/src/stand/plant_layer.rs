//! The deterministic decisions of the plant layers (`feature/PlantLayerFeature`, `VegetationColumns`, `ChunkEcotones`,
//! `DecorationRandom`, `BiomeDecoration.Dispatcher`), with abstract output: which layer, which salt, which columns
//! (habitat codes, water depths, top grounds, water beside the top block), which ecotone codes and forest edges each
//! layer plans with, and the seeds of the random sources. [`super::column_plan::of`] then gives the placements.
//!
//! Left to the Minecraft adapter: reading the top block and the fluid of a neighbor without habitats (passed in here as
//! the `ground` ordinals and a closure), the draws of `WorldgenRandom(XoroshiroRandomSource(seed))` and the placement of
//! the block states (`canSurvive`, double plants, waterlogging, the plant ground, the hop on trees: `HopDecorator`,
//! `TreeHop` are `TreeDecorator`s over `BlockPos`).

use super::column_plan::{self, Columns, SIDE_PUDDLE, SIDE_SEAWARD, SIDE_WATER};
use super::ecotone::{self, Edges, Layer, Noises, Region};
use super::tree_stand_plan;
use crate::habitat::{Habitat, HabitatBiome, Zone};
use crate::landscape::types::java_enum;
use std::cell::OnceCell;

java_enum!(
    /// The vegetation features of the mod, in the order of the decoration step (`BiomeDecoration.Dispatcher`).
    Dispatcher { TREE_STAND, DEADWOOD, UNDERSTORY, WATERSIDE_ZONES, GROUND_LAYER, AQUATIC_PLANTS }
);

impl Dispatcher {
    /// The feature path (`tree_stand`, …).
    pub fn path(self) -> String {
        self.name().to_lowercase()
    }

    /// The salt of the layer's column plan and random source:
    /// `TreeStandPlan.SALT * 31 + ordinal * 0x6A09_E667L`.
    pub fn salt(self) -> i64 {
        tree_stand_plan::SALT.wrapping_mul(31).wrapping_add((self.ordinal() as i64).wrapping_mul(0x6A09_E667))
    }

    /// Whether the layer plans with the ecotone codes (and forest edges) rather than the chunk's own codes.
    pub fn uses_ecotones(self) -> bool {
        matches!(self, Dispatcher::DEADWOOD | Dispatcher::UNDERSTORY | Dispatcher::GROUND_LAYER)
    }
}

/// Gap between the feature steps of the plant layers (`PlantLayerFeature.FEATURE_GAP`).
pub const FEATURE_GAP: i32 = 3;

/// Seeds of the decoration random sources (`DecorationRandom`).
pub mod decoration_random {
    pub const PLANT_SALT: i64 = 0x2F8C_61D4_A95B_E317;
    pub const TREE_SALT: i64 = 0x61E3_9A0F_D47C_2B85;
    pub const VINE_SALT: i64 = 0x3B7E_C519_08F2_A6D3;
    pub const HOP_SALT: i64 = 0x7A4D_E2B1_96C0_358F;
    const HEIGHT_MIX: i64 = 0x9E37_79B9_7F4A_7C15_u64 as i64;

    /// The seed of a plant at a column (`plantSeed`).
    pub fn plant_seed(world_seed: i64, x: i32, z: i32, layer_salt: i64) -> i64 {
        seed(world_seed, x, z, layer_salt ^ PLANT_SALT)
    }

    /// The seed of a leaf block's vines (`leafSeed`).
    pub fn leaf_seed(world_seed: i64, x: i32, y: i32, z: i32) -> i64 {
        seed(world_seed, x, z, VINE_SALT.wrapping_add((y as i64).wrapping_mul(HEIGHT_MIX)))
    }

    /// `TreeStandPlan.seed` under another name.
    pub fn seed(world_seed: i64, x: i32, z: i32, salt: i64) -> i64 {
        super::tree_stand_plan::seed(world_seed, x, z, salt)
    }

    /// The `polishforests.decorationRandom` setting: `position` (default) or `chunk`; `Err` for anything else.
    pub fn chunk_sequence(property: Option<&str>) -> Result<bool, String> {
        match property.map(str::trim) {
            None | Some("") => Ok(false),
            Some(p) => match p.to_lowercase().as_str() {
                "position" => Ok(false),
                "chunk" => Ok(true),
                _ => Err(format!("polishforests.decorationRandom must be 'position' or 'chunk': {p}")),
            },
        }
    }
}

/// No water in a column of [`ChunkHabitats`].
pub const NO_WATER: i16 = i16::MIN;

/// What the plant layers read of a chunk's habitats (`chunk/ChunkHabitats`): codes, top Y and water top Y per column.
#[derive(Clone, Copy, Debug)]
pub struct ChunkHabitats<'a> {
    pub codes: &'a [i32],
    pub top: &'a [i16],
    pub water: &'a [i16],
}

impl ChunkHabitats<'_> {
    pub fn has_water(&self, i: usize) -> bool {
        self.water[i] > self.top[i]
    }
}

/// Water depth of each column (`VegetationColumns.waterDepth`).
pub fn water_depth(h: &ChunkHabitats) -> Vec<i32> {
    (0..256).map(|i| if h.has_water(i) { h.water[i] as i32 - h.top[i] as i32 } else { 0 }).collect()
}

/// The code's water is the model's (not a puddle).
pub fn model_water(code: i32) -> bool {
    Habitat::biome(code).is_water() || Habitat::zone(code) == Zone::REEDBED
}

fn seaward(code: i32) -> bool {
    let b = Habitat::biome(code);
    b == HabitatBiome::SEA || b == HabitatBiome::LAGOON || b == HabitatBiome::BEACH && Habitat::zone(code) == Zone::NONE
}

const RING2: [(i32, i32); 12] =
    [(1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// The columns of a plant layer (`VegetationColumns.of`): `around` the habitats of the chunk and its 8 neighbors
/// (index `(dx + 1) * 3 + dz + 1`, `None` without habitats), `ground` the [`column_plan::Ground`] ordinals of the top
/// blocks, `fluid_water(dx, dz)` whether the world has water at the top Y of a neighbor without habitats (local
/// coordinates of the chunk, the column's top Y implied), `shore`/`seaward` whether the palette has such rules.
pub fn columns(
    around: &[Option<ChunkHabitats>; 9],
    ground: Vec<i32>,
    fluid_water: &dyn Fn(i32, i32, i32) -> bool,
    shore: bool,
    seaward_rules: bool,
) -> Columns {
    let own = around[4].expect("the chunk's own habitats");
    let depth = water_depth(&own);
    let mut side = vec![0u8; 256];
    let at = |x: i32, z: i32| around[(((x >> 4) + 1) * 3 + (z >> 4) + 1) as usize];
    for i in 0..256 {
        let x = (i >> 4) as i32;
        let z = (i & 15) as i32;
        if depth[i] > 0 {
            continue;
        }
        let top = own.top[i];
        let mut bits = 0;
        if shore {
            let mut d = 0;
            while d < 4 && (bits & SIDE_WATER) == 0 {
                let nx = x + if d == 0 { 1 } else if d == 1 { -1 } else { 0 };
                let nz = z + if d == 2 { 1 } else if d == 3 { -1 } else { 0 };
                d += 1;
                let Some(h) = at(nx, nz) else {
                    bits |= if fluid_water(nx, top as i32, nz) { SIDE_WATER } else { 0 };
                    continue;
                };
                let j = ((nx & 15) << 4 | (nz & 15)) as usize;
                let w = h.water[j];
                if w != NO_WATER && w >= top && h.top[j] < top {
                    bits |= if model_water(h.codes[j]) { SIDE_WATER } else { SIDE_PUDDLE };
                }
            }
        }
        if seaward_rules && Habitat::biome(own.codes[i]) == HabitatBiome::BEACH && Habitat::zone(own.codes[i]) != Zone::NONE {
            for (ox, oz) in RING2 {
                if let Some(h) = at(x + ox, z + oz) {
                    if seaward(h.codes[(((x + ox) & 15) << 4 | ((z + oz) & 15)) as usize]) {
                        bits |= SIDE_SEAWARD;
                        break;
                    }
                }
            }
        }
        side[i] = bits as u8;
    }
    Columns { codes: own.codes.to_vec(), water_depth: depth, ground, side, edge: None }
}

/// The ecotone region of a chunk from the habitats of the chunk and its neighbors (`VegetationColumns.region`).
pub fn region<'a>(chunk_x: i32, chunk_z: i32, around: &[Option<ChunkHabitats>; 9], k: f64) -> Region<'a> {
    let mut codes: [Option<&[i32]>; 9] = [None; 9];
    for (n, h) in around.iter().enumerate() {
        codes[n] = h.map(|h| h.codes);
    }
    Region::of(chunk_x, chunk_z, &codes, k)
}

/// The ecotone codes and forest edges of a chunk, shared by its layers (`ChunkEcotones`).
pub struct ChunkEcotones<'a> {
    seed: i64,
    region: Region<'a>,
    trees: OnceCell<Vec<i32>>,
    edges: OnceCell<(Vec<i32>, Vec<i32>, Edges)>,
}

impl<'a> ChunkEcotones<'a> {
    /// The ecotones of the region (with the world's blend set on it).
    pub fn new(seed: i64, region: Region<'a>) -> Self {
        ChunkEcotones { seed, region, trees: OnceCell::new(), edges: OnceCell::new() }
    }

    pub fn region(&self) -> &Region<'a> {
        &self.region
    }

    pub fn trees(&self) -> &[i32] {
        self.trees.get_or_init(|| ecotone::effective(&self.region, Layer::TREES, self.seed, ecotone::TREES_SALT, 1))
    }

    fn all(&self) -> &(Vec<i32>, Vec<i32>, Edges) {
        self.edges.get_or_init(|| {
            let mut plants = ecotone::effective(&self.region, Layer::PLANTS, self.seed, ecotone::PLANTS_SALT, 1);
            let mut ground =
                ecotone::effective(&self.region, Layer::PLANTS, self.seed, ecotone::GROUND_SALT, ecotone::GROUND_PATCH);
            let edges = ecotone::edges(&self.region, Some(&Noises::of(self.seed)), &mut plants, &mut ground);
            (plants, ground, edges)
        })
    }

    pub fn plants(&self) -> &[i32] {
        &self.all().0
    }

    pub fn ground(&self) -> &[i32] {
        &self.all().1
    }

    pub fn shrub_edges(&self) -> &[u8; 256] {
        &self.all().2.shrubs
    }

    pub fn ground_edges(&self) -> &[u8; 256] {
        &self.all().2.ground
    }
}

/// The columns a layer plans with: the ecotone codes for deadwood, understory (with the mantle) and ground layer (with
/// the fringe), the own codes otherwise; `edges` whether the palette has edge rules.
pub fn layer_columns(dispatcher: Dispatcher, columns: Columns, ecotones: Option<&ChunkEcotones>, edges: bool) -> Columns {
    match ecotones {
        Some(e) if dispatcher.uses_ecotones() => {
            let ground_layer = dispatcher == Dispatcher::GROUND_LAYER;
            let codes = if ground_layer { e.ground() } else { e.plants() }.to_vec();
            let edge = edges.then(|| if ground_layer { e.ground_edges() } else { e.shrub_edges() }.to_vec());
            columns.with(codes, edge)
        }
        _ => columns,
    }
}

/// The placements of a layer in a chunk (`ColumnPlan.of` with the layer's salt) and the seed of its random source
/// (`WorldgenRandom(XoroshiroRandomSource(seed))` in the adapter).
pub fn plan(
    dispatcher: Dispatcher,
    columns: &Columns,
    palette: &column_plan::Palette,
    world_seed: i64,
    chunk_x: i32,
    chunk_z: i32,
) -> (Vec<i32>, i64) {
    let salt = dispatcher.salt();
    (
        column_plan::of(columns, palette, world_seed, chunk_x, chunk_z, salt),
        tree_stand_plan::seed(world_seed, chunk_x, chunk_z, salt),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salts_follow_java() {
        assert_eq!(Dispatcher::TREE_STAND.salt(), 0x7EE5_7A9D * 31);
        assert_eq!(Dispatcher::AQUATIC_PLANTS.salt(), 0x7EE5_7A9D * 31 + 5 * 0x6A09_E667);
        assert_eq!(Dispatcher::GROUND_LAYER.path(), "ground_layer");
        assert_eq!(decoration_random::chunk_sequence(Some(" Chunk ")), Ok(true));
        assert_eq!(decoration_random::chunk_sequence(None), Ok(false));
        assert!(decoration_random::chunk_sequence(Some("x")).is_err());
    }

    fn habitats(code: i32, top: i16, water: i16) -> (Vec<i32>, Vec<i16>, Vec<i16>) {
        (vec![code; 256], vec![top; 256], vec![water; 256])
    }

    #[test]
    fn water_beside_and_seaward_bits() {
        use crate::habitat::{Association, ForestSiteType, LandCover, Soil};
        let code = |b: HabitatBiome, z: Zone, s: Soil| {
            Habitat::pack(b, z, ForestSiteType::of(0), Association::of(0), LandCover::of(0), 0, s)
        };
        let beach = code(HabitatBiome::BEACH, Zone::POINT_BAR, Soil::BEACH_SAND);
        let sea = code(HabitatBiome::SEA, Zone::NONE, Soil::SEA_BED);
        let (c0, t0, w0) = habitats(beach, 64, NO_WATER);
        let (c1, t1, w1) = habitats(sea, 60, 63);
        let own = ChunkHabitats { codes: &c0, top: &t0, water: &w0 };
        let east = ChunkHabitats { codes: &c1, top: &t1, water: &w1 };
        let mut around: [Option<ChunkHabitats>; 9] = [None; 9];
        around[4] = Some(own);
        around[7] = Some(east); // dx = +1
        let no_fluid = |_: i32, _: i32, _: i32| false;
        let c = columns(&around, vec![0; 256], &no_fluid, true, true);
        // The column at x = 15 sees the sea east of it (sea water 63 is below the beach top 64: no side water).
        assert_eq!(c.side[15 << 4 | 3] as i32 & SIDE_SEAWARD, SIDE_SEAWARD);
        assert_eq!(c.side[15 << 4 | 3] as i32 & SIDE_WATER, 0);
        assert_eq!(c.side[5 << 4 | 3], 0);
        let low = vec![63i16; 256];
        let own = ChunkHabitats { codes: &c0, top: &low, water: &w0 };
        around[4] = Some(own);
        let c = columns(&around, vec![0; 256], &no_fluid, true, false);
        assert_eq!(c.side[15 << 4 | 3] as i32, SIDE_WATER);
        assert!(c.water_depth.iter().all(|&d| d == 0));
    }
}
