//! The tree stand of a chunk (Java `TreeStandFeature.plant`): the trees `TreeStandPlan` plans from the ecotone codes
//! and the water depths of the habitats under the stand conditions (range ramp, gaps, stand map, crown territories,
//! larch range), then per planned tree, in plan order: a placeholder grows its vanilla-shaped shrub or creeping dwarf
//! pine (a random reseeded per position); a procedural tree takes its crown territory (with the stand vacancies),
//! checks its trunk base in the world, is planned (`TreeShapePlan`) and written, then gets its roots, moss, tussock
//! and hop.
//!
//! The blocked columns of the world type "Default + Polish Forests" plant nothing, but the open land with trees under
//! its own open-land rule (Java step DR4-lite); a "Poland" world has none. The palette has no placeholder twins
//! (`tree_substitute/`).

use super::decoration::{tags, DecorationStats, ObjectWorld};
use super::forest::{Forest, ForestWorld, TreeKind};
use super::habitats::{Around, BUILDING_GAP, ChunkHabitats, MIN_CROWN_GAP, PIECE_GAP, RootGround};
use super::random::WorldgenRandom;
use super::shrubs;
use super::tree_extras;
use super::trees;
use pf_core::habitat::{Habitat, HabitatBiome, Soil, Species};
use pf_core::stand::ecotone::{self, Region};
use pf_core::stand::plant_layer::decoration_random;
use pf_core::stand::plant_layer::ChunkEcotones;
use pf_core::stand::species_ramp::{self, LarchField, WAVELENGTH};
use pf_core::stand::stand_vacancies::{Neighbors, StandVacancies};
use pf_core::stand::tree_stand_plan::{self, Stand};
use pf_core::tree::root_plan::{self, RootRequest};
use pf_core::tree::tree_request::{Open, TreeRequest};
use pf_core::tree::{tree_shape_plan, AgeClass, CrownLayer, StandMap, TreeForm, TreeFormKind};
use std::cell::RefCell;
use std::collections::HashMap;

/// The inputs of a chunk's stand plan.
pub struct StandInputs {
    /// The ecotone tree codes (`ChunkEcotones.trees`).
    pub codes: Vec<i32>,
    /// The water depths of the habitats (`VegetationColumns.waterDepth`).
    pub depth: Vec<i32>,
    pub ramp: [f32; 4],
    /// The larch range by elevation, none in a world without its own vertical scale (Java `ForestWorld.vertical`).
    pub larch: Option<LarchField>,
}

/// The region of the chunk's ecotones (with the world's forest blend).
pub fn region<'a>(forest: &'a Forest, around: &'a Around) -> Region<'a> {
    Region::of(around.chunk_x, around.chunk_z, &around.codes(), forest.k).with_blend(Some(&forest.blend))
}

/// The stand plan's inputs of the chunk.
pub fn inputs(world: &dyn ForestWorld, forest: &Forest, around: &Around, ecotones: &ChunkEcotones) -> StandInputs {
    let own = around.own();
    let (cx, cz) = (around.chunk_x, around.chunk_z);
    let ramp = forest.ramp(own.oceanicity, own.mountain_influence, cx, cz);
    let (mid_x, mid_z) = ((own.min_x() + 8) as f64, (own.min_z() + 8) as f64);
    let part = species_ramp::larch(own.mountain_influence as f64, forest.ramp.at(mid_x, mid_z, WAVELENGTH * forest.k));
    let larch = world
        .vertical()
        .map(|vertical| species_ramp::larch_field(part, &own.top, |y| vertical.meters_above_sea(y), own.min_x(), own.min_z()));
    let depth = (0..256).map(|i| own.water_depth(i)).collect();
    StandInputs { codes: ecotones.trees().to_vec(), depth, ramp, larch }
}

/// The stand conditions of the chunk.
pub fn stand<'a>(forest: &'a Forest, inputs: &'a StandInputs) -> Stand<'a> {
    Stand::with_stands(inputs.ramp, Some(forest.gaps), forest.k, Some(&*forest.stands as &dyn StandMap), Some(&forest.crowns))
        .with_larch_range(inputs.larch.as_ref().map(|l| l as &dyn tree_stand_plan::RangeField))
}

/// The planned trees of a chunk (`TreeStandPlan.of`), packed as the Java plan.
pub fn planned(world: &dyn ForestWorld, forest: &Forest, around: &Around) -> (StandInputs, Vec<i32>) {
    let ecotones = ChunkEcotones::new(world.seed(), region(forest, around));
    let inputs = inputs(world, forest, around, &ecotones);
    let plan = tree_stand_plan::of(
        &inputs.codes,
        &inputs.depth,
        &forest.palette.plan,
        world.seed(),
        around.chunk_x,
        around.chunk_z,
        &stand(forest, &inputs),
    );
    (inputs, plan)
}

/// `StandVacancies.Neighbors` from the habitats around the chunk.
struct Near<'a> {
    around: &'a Around,
    forest: &'a Forest,
}

impl Neighbors for Near<'_> {
    fn water_depth(&self, x: i32, z: i32) -> i32 {
        match self.around.at(x, z) {
            None => -1,
            Some(h) => h.water_depth(ChunkHabitats::index(x & 15, z & 15)),
        }
    }

    fn ramp(&self, chunk_x: i32, chunk_z: i32) -> Option<[f32; 4]> {
        self.around
            .at(chunk_x.wrapping_shl(4), chunk_z.wrapping_shl(4))
            .map(|h| self.forest.ramp(h.oceanicity, h.mountain_influence, chunk_x, chunk_z))
    }
}

/// The open land around the trees (`Ecotone.openLand` of the proved tree code, memoized by column).
struct OpenLand<'a, 'r> {
    region: &'a Region<'r>,
    seed: i64,
    min_x: i32,
    min_z: i32,
    memo: RefCell<HashMap<(i32, i32), bool>>,
}

impl Open for OpenLand<'_, '_> {
    fn open(&self, x: i32, z: i32) -> bool {
        if let Some(&o) = self.memo.borrow().get(&(x, z)) {
            return o;
        }
        let o = ecotone::open_land(ecotone::provable_trees(self.region, self.seed, ecotone::TREES_SALT, x - self.min_x, z - self.min_z));
        self.memo.borrow_mut().insert((x, z), o);
        o
    }
}

/// Plants the trees of the chunk (`TreeStandFeature.plant`); `ecotones` the chunk's ecotones ([`region`]), shared
/// with the column layers (`ChunkEcotones.of`).
pub fn place<W: ObjectWorld>(
    world: &dyn ForestWorld,
    forest: &Forest,
    around: &Around,
    ecotones: &ChunkEcotones,
    w: &mut W,
    stats: &mut DecorationStats,
) -> Result<(), W::Error> {
    let seed = world.seed();
    let own = around.own();
    let (cx, cz) = (around.chunk_x, around.chunk_z);
    let inputs = inputs(world, forest, around, ecotones);
    let stand = stand(forest, &inputs);
    let planned = tree_stand_plan::of(&inputs.codes, &inputs.depth, &forest.palette.plan, seed, cx, cz, &stand);
    if planned.is_empty() {
        return Ok(());
    }
    let codes = &inputs.codes;
    let mut tree_random = WorldgenRandom::new(tree_stand_plan::seed(seed, cx, cz, tree_stand_plan::SALT));
    let open = OpenLand { region: ecotones.region(), seed, min_x: own.min_x(), min_z: own.min_z(), memo: RefCell::new(HashMap::new()) };
    let near = Near { around, forest };
    let mut session = None;
    let mut vacancies = None;
    let mut lee: Option<f64> = None;
    let stands: &dyn StandMap = &*forest.stands;
    for &p in &planned {
        let column = tree_stand_plan::column(p) as usize;
        let tree = tree_stand_plan::tree(p) as usize;
        let x = own.min_x() + (column as i32 >> 4);
        let z = own.min_z() + (column as i32 & 15);
        let at = [x, own.top[column] as i32 + 1, z];
        // Step W1: a column of a vanilla biome, too steep or without soil (the world type "Default + Polish Forests");
        // step DR4-lite: the open land with trees takes the trees of its own open-land rule, a forest rule that an ecotone
        // gives it still plants nothing there.
        if own.blocked(column) && !(own.open_trees(column) && super::vanilla_forests::open_land_code(codes[column])) {
            continue;
        }
        // A structure nearby (Java round 1 of the S8 review): no trunk on a street, no crown in a house.
        let near_structure = own.building_distance(column) <= BUILDING_GAP || own.piece_distance(column) <= PIECE_GAP;
        let (species, form_kind) = match &forest.kinds[tree] {
            TreeKind::Shrub { .. } | TreeKind::Creeping { .. } if near_structure => continue,
            TreeKind::Shrub { config, bars } => {
                tree_random.set_seed(decoration_random::seed(seed, x, z, decoration_random::TREE_SALT));
                if shrubs::shrub_filter(w, at, *bars)? && shrubs::place_shrub(w, config, &mut tree_random, at, stats)? {
                    stats.trees += 1;
                }
                continue;
            }
            TreeKind::Creeping { species } => {
                tree_random.set_seed(decoration_random::seed(seed, x, z, decoration_random::TREE_SALT));
                if shrubs::sapling_survives(w, at)? && shrubs::place_creeping(w, around, *species, at, stats)? {
                    stats.trees += 1;
                }
                continue;
            }
            TreeKind::Procedural { species, form, .. } => (*species, *form),
        };
        if own.piece_distance(column) <= PIECE_GAP || own.has_water(column) {
            continue;
        }
        let session = session.get_or_insert_with(|| forest.crowns.session());
        let vacancies = vacancies.get_or_insert_with(|| {
            StandVacancies::new(cx, cz, &planned, ecotones.region(), &forest.palette.plan, stand, &near, &forest.candidates, seed)
        });
        let territory = session.territory(x, z, Some(&*vacancies));
        if own.building_distance(column) <= MIN_CROWN_GAP.max(territory.radius().ceil() as i32) {
            continue;
        }
        // The trunk base: air or a block trees replace, on ground with a sturdy top.
        let base = w.block(at)?;
        let below = [at[0], at[1] - 1, at[2]];
        if !(super::blocks::shape::air(&base) || w.is(at, tags::REPLACEABLE_BY_TREES)?) || !shrubs::ground(w, below)? {
            continue;
        }
        // The crown leaves out the structure mask: no crown over a roof, a building's surroundings or a street.
        let territory = territory.without(|x, z| around.structure(x, z));
        let layer = tree_stand_plan::layer(p);
        let stand_age = stands.age_class(x, z);
        let mut age =
            if layer == CrownLayer::REGENERATION && stands.canopy_gap(x, z) { AgeClass::POLE_STAGE } else { stand_age };
        if form_kind == TreeFormKind::SOLITARY && age == AgeClass::POLE_STAGE {
            age = AgeClass::MATURE;
        }
        let mut form = TreeForm::of(form_kind);
        if form_kind == TreeFormKind::WINDSWEPT {
            let l = *lee.get_or_insert_with(|| world.lee_azimuth((own.min_x() + 8) as f64, (own.min_z() + 8) as f64));
            if !l.is_nan() {
                form = form.toward(l);
            }
        }
        let voxels = {
            let trunks = session.trunks();
            let request = TreeRequest::new(species, layer, age, seed, x, at[1], z)
                .with_territory(Some(&territory))
                .with_trunks(Some(&trunks))
                .with_stands(Some(stands))
                .with_ground(Some(around))
                .with_open(Some(&open))
                .with_form(form);
            tree_shape_plan::plan(&request)
        };
        if voxels.wood_count() == 0 {
            continue;
        }
        let (wood, leaves) = trees::write_tree(w, &voxels, species, layer, age)?;
        if wood == 0 {
            continue;
        }
        stats.trees += 1;
        stats.wood += wood;
        stats.leaves += leaves;
        let code = codes[column];
        let biome = Habitat::biome(code);
        stats.ground += tree_extras::mossy_ground(w, x, at[1], z, biome)?;
        if layer != CrownLayer::REGENERATION {
            let roots = {
                let trunks = session.trunks();
                let ground = RootGround(around);
                root_plan::plan(&RootRequest {
                    species,
                    layer,
                    age,
                    world_seed: seed,
                    x,
                    y: at[1],
                    z,
                    base_radius: voxels.radius(0),
                    ground: &ground,
                    trunks: Some(&trunks),
                    kinds: Some(&trunks),
                    peat: Habitat::soil(code) == Soil::BOG_PEAT,
                })
            };
            let written = tree_extras::write_roots(w, &roots, species)?;
            stats.roots += written.blocks;
            if species == Species::BLACK_ALDER
                && layer == CrownLayer::CANOPY
                && biome == HabitatBiome::ALDER_CARR
                && stands.natural(x, z)
            {
                stats.ground += tree_extras::tussock(w, x, at[1], z, seed)?;
            }
            stats.ground += tree_extras::write_moss(w, &roots, &written, biome, seed)?;
        }
        stats.ground += tree_extras::write_hop(w, &voxels, biome, Habitat::zone(code))?;
    }
    Ok(())
}
