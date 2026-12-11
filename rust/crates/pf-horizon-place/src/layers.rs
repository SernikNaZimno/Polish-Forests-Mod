//! The column layers of the decoration step (Java `PlantLayerFeature`, step 9 of docs/03-m2-biomy.md §8.2): dead
//! wood, understory, waterside zones, ground layer and aquatic plants, each a palette (`worldgen/feature/<layer>.json`,
//! `PlantPalette`) resolved as the Java constructor resolves it, then per chunk the column plan of the core
//! ([`pf_core::stand::plant_layer`], `ColumnPlan.of` with the layer's salt) carried out plant after plant in plan order.
//!
//! A block plant is set only where its place is free (air, a vine or the hop on land and above water, a water source on
//! the bottom) and it can survive ([`super::plant_blocks::can_survive`]): a facing drawn from the plant's random source
//! (`WorldgenRandom(Xoroshiro)` reseeded per column, `DecorationRandom.plantSeed`), double plants with both halves
//! (waterlogged where they stand in water), the big dripleaf as a leaf on stems, a column block (sugar cane) up to its
//! drawn height, the tall nettle and iris under wood as their one-block form; then the plant ground of its rule under
//! it (podzol to mossy podzol or turf, the bog's moss block to sphagnum). A feature plant (dead wood, stumps, shrubs,
//! the dwarf pine, small trees) passes its placed feature's filter and is placed by its feature.
//!
//! Nothing grows on the footprint of a structure piece, and no feature plant within [`FEATURE_GAP`] of one (Java round 1
//! of the S8 review), and nothing on a blocked column (the world type "Default + Polish Forests"). The post-processing marks of the double plants have no counterpart (the chunk is not post-processed).

use super::blocks::{shape, BlockKey};
use super::data;
use super::deadwood;
use super::decoration::{tags as world_tags, DecorationStats, ObjectWorld};
use super::forest::Forest;
use super::habitats::{Around, FEATURE_GAP};
use super::plant_blocks::{self, can_survive};
use super::random::WorldgenRandom;
use super::shrubs::{self, ShrubConfig};
use super::trees;
use pf_core::habitat::Species;
use pf_core::json::Json;
use pf_core::stand::column_plan::{self, Columns, Ground, Medium, PatchShape, Rule};
use pf_core::stand::ecotone::Edge;
use pf_core::stand::palette;
use pf_core::stand::plant_layer::{self, decoration_random, ChunkEcotones, Dispatcher};
use pf_core::tree::tree_request::TreeRequest;
use pf_core::tree::{tree_shape_plan, AgeClass, CrownLayer, TreeForm, TreeFormKind};
use std::collections::HashMap;
use std::sync::Arc;

/// The column layers in decoration order.
pub const LAYERS: [Dispatcher; 5] =
    [Dispatcher::DEADWOOD, Dispatcher::UNDERSTORY, Dispatcher::WATERSIDE_ZONES, Dispatcher::GROUND_LAYER, Dispatcher::AQUATIC_PLANTS];

/// The palette JSON of a layer.
pub fn palette_json(d: Dispatcher) -> &'static str {
    match d {
        Dispatcher::DEADWOOD => data::DEADWOOD,
        Dispatcher::UNDERSTORY => data::UNDERSTORY,
        Dispatcher::WATERSIDE_ZONES => data::WATERSIDE_ZONES,
        Dispatcher::GROUND_LAYER => data::GROUND_LAYER,
        Dispatcher::AQUATIC_PLANTS => data::AQUATIC_PLANTS,
        Dispatcher::TREE_STAND => data::TREE_STAND,
    }
}

/// What a feature plant's configured feature is.
#[derive(Clone, Debug)]
pub enum FeatureKind {
    /// `polishforests:procedural_deadwood` (`DeadwoodFeature`): a dead tree or a stump.
    Deadwood { species: Species, stump: bool, form: TreeFormKind },
    /// `polishforests:procedural_tree` (`ProceduralTreeFeature`): a lone tree.
    Tree { species: Species, layer: CrownLayer, age: AgeClass, form: TreeFormKind },
    /// `polishforests:tree` (`FastTreeFeature`): a vanilla-shaped shrub.
    Shrub(Arc<ShrubConfig>),
    /// `polishforests:creeping_shrub`: the dwarf pine.
    Creeping(Species),
}

/// A block predicate of a placed feature's `block_predicate_filter`.
#[derive(Clone, Debug, PartialEq)]
pub enum Predicate {
    /// `would_survive minecraft:oak_sapling`.
    SaplingSurvives,
    /// `matching_blocks` at an offset.
    Matching { offset: [i32; 3], blocks: Vec<String> },
    AnyOf(Vec<Predicate>),
}

/// A feature plant: its placed feature (filters) and configured feature.
#[derive(Clone, Debug)]
pub struct FeaturePlant {
    pub id: String,
    pub kind: FeatureKind,
    /// The predicates of the placed feature's filters, all of which must hold.
    pub filters: Vec<Predicate>,
}

/// A plant of a palette (deduplicated without its weight, as `plants.indexOf(p.withWeight(1))`).
#[derive(Clone, Debug)]
pub enum Plant {
    Block { state: BlockKey, min_height: i32, max_height: i32 },
    Feature(Arc<FeaturePlant>),
}

impl Plant {
    fn key(&self) -> String {
        match self {
            Plant::Block { state, min_height, max_height } => format!("block {state} {min_height} {max_height}"),
            Plant::Feature(f) => format!("feature {} 1 1", f.id),
        }
    }

    /// The plant's block state, or `None` for a feature plant.
    pub fn block(&self) -> Option<&BlockKey> {
        match self {
            Plant::Block { state, .. } => Some(state),
            Plant::Feature(_) => None,
        }
    }
}

/// One column layer, resolved for planning (the fields of the Java `PlantLayerFeature`).
#[derive(Clone, Debug)]
pub struct Layer {
    pub dispatcher: Dispatcher,
    pub plan: column_plan::Palette,
    pub plants: Vec<Plant>,
    /// The ground block under a placed block plant of each rule.
    pub plant_ground: Vec<Option<BlockKey>>,
    /// Whether the rule's plant ground covers every podzol column it claims (step V13).
    pub plant_ground_columns: Vec<bool>,
    pub own_underside: Vec<bool>,
    pub shore: bool,
    pub seaward: bool,
    pub edges: bool,
}

/// A block state of the palettes: `"name"` (the default state) or `{"id": name, "properties": {...}}`.
pub fn block_state(v: &Json) -> Result<BlockKey, String> {
    if let Some(name) = v.as_str() {
        return Ok(BlockKey::of(name));
    }
    let id = v.get("id").and_then(Json::as_str).ok_or_else(|| format!("block state without id: {v:?}"))?;
    let mut k = BlockKey::of(id);
    if let Some(props) = v.get("properties").and_then(Json::as_object) {
        for (name, value) in props {
            let value = value.as_str().ok_or_else(|| format!("{id}: property {name} is not a string"))?;
            k = k.with_owned(name.clone().into(), value.to_owned());
        }
    }
    Ok(k)
}

fn names<E: Copy>(v: Option<&Json>, all: &[E], name: fn(E) -> &'static str) -> Result<Vec<E>, String> {
    v.and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .map(|v| {
            let id = v.as_str().unwrap_or_default();
            all.iter().copied().find(|&e| name(e).to_lowercase() == id).ok_or_else(|| format!("unknown value {v:?}"))
        })
        .collect()
}

fn one<E: Copy>(v: Option<&Json>, all: &[E], name: fn(E) -> &'static str, default: E) -> Result<E, String> {
    match v {
        None => Ok(default),
        Some(v) => {
            let id = v.as_str().unwrap_or_default();
            all.iter().copied().find(|&e| name(e).to_lowercase() == id).ok_or_else(|| format!("unknown value {v:?}"))
        }
    }
}

fn int_or(v: Option<&Json>, default: i32) -> Result<i32, String> {
    match v {
        None => Ok(default),
        Some(v) => v.as_i64().map(|i| i as i32).ok_or_else(|| format!("not an int: {v:?}")),
    }
}

fn species(v: Option<&Json>) -> Result<Species, String> {
    let id = v.and_then(Json::as_str).ok_or("no species")?;
    Species::ALL.iter().copied().find(|s| s.id() == id).ok_or_else(|| format!("unknown species {id}"))
}

fn form(v: Option<&Json>) -> Result<TreeFormKind, String> {
    match v.and_then(Json::as_str) {
        None => Ok(TreeFormKind::NORMAL),
        Some(f) => TreeFormKind::from_id(f).ok_or_else(|| format!("unknown tree form {f}")),
    }
}

fn predicate(p: &Json) -> Result<Predicate, String> {
    match p.get("type").and_then(Json::as_str) {
        Some("minecraft:would_survive") => match p.get("state").map(block_state).transpose()? {
            Some(k) if k.is("minecraft:oak_sapling") && k.properties.is_empty() => Ok(Predicate::SaplingSurvives),
            other => Err(format!("would_survive of {other:?}")),
        },
        Some("minecraft:matching_blocks") => {
            let blocks = match p.get("blocks") {
                Some(b) if b.as_str().is_some() => vec![b.as_str().unwrap().to_owned()],
                Some(b) => b
                    .as_array()
                    .ok_or("matching_blocks: blocks")?
                    .iter()
                    .map(|v| v.as_str().map(str::to_owned).ok_or("matching_blocks: block"))
                    .collect::<Result<_, _>>()?,
                None => return Err("matching_blocks without blocks".into()),
            };
            let offset = match p.get("offset").and_then(Json::as_array) {
                None => [0; 3],
                Some(o) if o.len() == 3 => {
                    let c = |i: usize| o[i].as_i64().map(|v| v as i32).ok_or("offset");
                    [c(0)?, c(1)?, c(2)?]
                }
                Some(_) => return Err("offset of three".into()),
            };
            Ok(Predicate::Matching { offset, blocks })
        }
        Some("minecraft:any_of") => Ok(Predicate::AnyOf(
            p.get("predicates").and_then(Json::as_array).ok_or("any_of")?.iter().map(predicate).collect::<Result<_, _>>()?,
        )),
        other => Err(format!("block predicate {other:?}")),
    }
}

impl FeaturePlant {
    /// A feature plant from its configured and placed feature JSON.
    pub fn from_json(id: &str, configured: &str, placed: &str) -> Result<FeaturePlant, String> {
        let c = Json::parse(configured)?;
        let kind = match c.get("type").and_then(Json::as_str) {
            Some("polishforests:procedural_deadwood") => FeatureKind::Deadwood {
                species: species(c.get("species"))?,
                stump: c.get("stump").map_or(Ok(false), |v| v.as_bool().ok_or("stump"))?,
                form: form(c.get("form"))?,
            },
            Some("polishforests:procedural_tree") => {
                if c.get("size").is_some() {
                    return Err(format!("{id}: tree sizes are not supported"));
                }
                FeatureKind::Tree {
                    species: species(c.get("species"))?,
                    layer: one(c.get("layer"), CrownLayer::ALL, CrownLayer::name, CrownLayer::CANOPY)?,
                    age: one(c.get("age_class"), AgeClass::ALL, AgeClass::name, AgeClass::MATURE)?,
                    form: form(c.get("form"))?,
                }
            }
            Some("polishforests:tree") => FeatureKind::Shrub(Arc::new(ShrubConfig::from_json(configured)?)),
            Some("polishforests:creeping_shrub") => FeatureKind::Creeping(species(c.get("species"))?),
            other => return Err(format!("{id}: feature type {other:?}")),
        };
        let p = Json::parse(placed)?;
        let feature = p.get("feature").and_then(Json::as_str);
        if feature != Some(id) {
            return Err(format!("{id}: placed feature of {feature:?}"));
        }
        let mut filters = Vec::new();
        for m in p.get("placement").and_then(Json::as_array).unwrap_or(&[]) {
            match m.get("type").and_then(Json::as_str) {
                Some("minecraft:block_predicate_filter") => filters.push(predicate(m.get("predicate").ok_or("no predicate")?)?),
                other => return Err(format!("{id}: placement modifier {other:?}")),
            }
        }
        Ok(FeaturePlant { id: id.to_owned(), kind, filters })
    }
}

/// The feature plants of the palettes by id.
pub fn feature_plants() -> Result<HashMap<String, Arc<FeaturePlant>>, String> {
    data::PLANT_FEATURES
        .iter()
        .map(|(id, c, p)| FeaturePlant::from_json(id, c, p).map(|f| (id.to_string(), Arc::new(f))))
        .collect()
}

impl Layer {
    /// Reads a layer palette (`{"type": "polishforests:<layer>", "rules": [...]}`), resolving feature plants by id.
    pub fn from_json(dispatcher: Dispatcher, text: &str, features: &HashMap<String, Arc<FeaturePlant>>) -> Result<Layer, String> {
        let root = Json::parse(text)?;
        let want = format!("polishforests:{}", dispatcher.path());
        if root.get("type").and_then(Json::as_str) != Some(want.as_str()) {
            return Err(format!("not a {want} palette"));
        }
        let mut plants: Vec<Plant> = Vec::new();
        let mut keys: Vec<String> = Vec::new();
        let mut rules = Vec::new();
        let (mut plant_ground, mut plant_ground_columns) = (Vec::new(), Vec::new());
        let (mut shore, mut seaward, mut edges) = (false, false, false);
        for r in root.get("rules").and_then(Json::as_array).ok_or("no rules")? {
            r.as_object().ok_or("rule is not an object")?;
            let matcher = palette::matcher(r)?;
            let medium = one(r.get("medium"), Medium::ALL, Medium::name, Medium::LAND)?;
            let min_depth = int_or(r.get("min_depth"), 1)?;
            let max_depth = int_or(r.get("max_depth"), 64)?;
            let grounds = names(r.get("grounds"), Ground::ALL, Ground::name)?.iter().fold(0, |m, g| m | 1 << g.ordinal());
            let coverage = r.get("coverage").and_then(Json::as_f32).ok_or("no coverage")? as f64;
            let patch = int_or(r.get("patch"), 1)?;
            let clumped = r.get("plants").and_then(Json::as_array).ok_or("no plants")?;
            let scattered = r.get("scattered").and_then(Json::as_array).unwrap_or(&[]);
            let (mut index, mut weights) = (Vec::new(), Vec::new());
            for p in clumped.iter().chain(scattered) {
                let weight = p.get("weight").and_then(Json::as_i64).ok_or("no weight")? as i32;
                let plant = match (p.get("block"), p.get("feature")) {
                    (Some(b), None) => Plant::Block {
                        state: block_state(b)?,
                        min_height: int_or(p.get("min_height"), 1)?,
                        max_height: int_or(p.get("max_height"), 1)?,
                    },
                    (None, Some(f)) => {
                        let id = f.as_str().ok_or("feature is not an id")?;
                        Plant::Feature(features.get(id).cloned().ok_or_else(|| format!("unknown feature plant {id}"))?)
                    }
                    _ => return Err("a plant needs either a block or a feature".into()),
                };
                if let Plant::Block { state, min_height, max_height } = &plant {
                    if plant_blocks::survival(&state.name).is_none() {
                        return Err(format!("no survival rule for the plant {state}"));
                    }
                    if min_height > max_height {
                        return Err(format!("{state}: min_height above max_height"));
                    }
                }
                let key = plant.key();
                let at = match keys.iter().position(|k| *k == key) {
                    Some(at) => at,
                    None => {
                        keys.push(key);
                        plants.push(plant);
                        plants.len() - 1
                    }
                };
                index.push(at as i32);
                weights.push(weight);
            }
            shore |= medium == Medium::SHORE || medium == Medium::PUDDLE_SHORE;
            seaward |= medium == Medium::SEAWARD_EDGE;
            let edge_mask = names(r.get("edges"), Edge::ALL, Edge::name)?.iter().fold(0, |m, e| m | 1 << e.ordinal());
            edges |= edge_mask != 0;
            let shape = one(r.get("patch_shape"), PatchShape::ALL, PatchShape::name, PatchShape::CELLS)?;
            rules.push(Rule::new(
                matcher, medium, min_depth, max_depth, grounds, coverage, patch, index, weights, edge_mask, shape, clumped.len(),
            ));
            let ground = r.get("plant_ground").map(block_state).transpose()?;
            let columns = r.get("plant_ground_columns").map_or(Ok(false), |v| v.as_bool().ok_or("plant_ground_columns"))?;
            plant_ground_columns.push(columns && ground.is_some());
            plant_ground.push(ground);
        }
        let own_underside = plants.iter().map(|p| p.block().is_none_or(plant_blocks::own_underside)).collect();
        Ok(Layer {
            dispatcher,
            plan: column_plan::Palette::new(rules),
            plants,
            plant_ground,
            plant_ground_columns,
            own_underside,
            shore,
            seaward,
            edges,
        })
    }

    /// The five column layers of the mod's data, in decoration order.
    pub fn all() -> Result<Vec<Layer>, String> {
        let features = feature_plants()?;
        LAYERS.iter().map(|&d| Layer::from_json(d, palette_json(d), &features).map_err(|e| format!("{}: {e}", d.path()))).collect()
    }

    fn any_plant_ground(&self) -> bool {
        self.plant_ground.iter().any(Option::is_some)
    }

    /// The rule of a column (`ruleFor` with the column's data), or -1.
    pub fn rule_of(&self, columns: &Columns, column: usize) -> i32 {
        self.plan.rule_for(
            columns.codes[column],
            columns.water_depth[column],
            columns.ground[column],
            columns.side[column] as i32,
            columns.edge.as_ref().map_or(0, |e| e[column] as i32),
        )
    }
}

/// The kind of a top ground block for the plants (`VegetationColumns.GROUNDS`, by block identity).
pub fn ground_of(name: &str) -> Ground {
    match name {
        "minecraft:grass_block" => Ground::GRASS,
        "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:rooted_dirt" => Ground::DIRT,
        "minecraft:podzol" => Ground::PODZOL,
        "minecraft:mud" => Ground::MUD,
        "minecraft:moss_block" => Ground::MOSS,
        "minecraft:sand" => Ground::SAND,
        "minecraft:gravel" => Ground::GRAVEL,
        "minecraft:clay" => Ground::CLAY,
        _ => Ground::OTHER,
    }
}

/// The columns a layer plans with in the world as it stands (`VegetationColumns.of`, then the layer's ecotone codes
/// and forest edges).
pub fn columns<W: ObjectWorld>(around: &Around, ecotones: &ChunkEcotones, layer: &Layer, w: &mut W) -> Result<Columns, W::Error> {
    let own = around.own();
    let mut ground = Vec::with_capacity(256);
    for i in 0..256 {
        let k = w.block([own.min_x() + (i as i32 >> 4), own.top[i] as i32, own.min_z() + (i as i32 & 15)])?;
        ground.push(ground_of(&k.name).ordinal() as i32);
    }
    // Every neighbour of a decorated chunk has its habitats: the world's fluid is never asked.
    let no_fluid = |_: i32, _: i32, _: i32| false;
    let columns = plant_layer::columns(&around.views(), ground, &no_fluid, layer.shore, layer.seaward);
    Ok(plant_layer::layer_columns(layer.dispatcher, columns, Some(ecotones), layer.edges))
}

/// What the plants of a layer need besides the world.
pub struct Context<'a> {
    pub forest: &'a Forest,
    pub around: &'a Around,
}

/// Plants one layer in the chunk (`PlantLayerFeature.plant`); returns the plants placed.
pub fn place<W: ObjectWorld>(
    cx: &Context,
    ecotones: &ChunkEcotones,
    layer: &Layer,
    w: &mut W,
    stats: &mut DecorationStats,
) -> Result<u32, W::Error> {
    let seed = w.seed();
    let around = cx.around;
    let own = around.own();
    let columns = columns(around, ecotones, layer, w)?;
    let (planned, _) = plant_layer::plan(layer.dispatcher, &columns, &layer.plan, seed, around.chunk_x, around.chunk_z);
    let salt = layer.dispatcher.salt();
    let mut random = WorldgenRandom::new(0);
    let mut placed = 0;
    for &p in &planned {
        let column = column_plan::column(p) as usize;
        let plant = column_plan::plant(p) as usize;
        let x = own.min_x() + (column as i32 >> 4);
        let z = own.min_z() + (column as i32 & 15);
        // Step L1: the draws of this plant depend on its column only.
        random.set_seed(decoration_random::plant_seed(seed, x, z, salt));
        // Nothing on the footprint of a structure piece, no shrub or fallen tree reaching into it.
        let piece = own.piece_distance(column);
        if piece == 0 || (piece <= FEATURE_GAP && matches!(layer.plants[plant], Plant::Feature(_))) || own.blocked(column) {
            continue;
        }
        let medium = column_plan::medium(p);
        let y = if medium == Medium::WATER_SURFACE { own.water[column] as i32 + 1 } else { own.top[column] as i32 + 1 };
        let at = [x, y, z];
        if !place_plant(cx, w, &mut random, &layer.plants[plant], medium, at, stats)? {
            continue;
        }
        placed += 1;
        if !layer.any_plant_ground() || layer.own_underside[plant] {
            continue;
        }
        let r = layer.rule_of(&columns, column);
        if let Some(ground) = usize::try_from(r).ok().and_then(|r| layer.plant_ground[r].as_ref()) {
            let below = [x, y - 1, z];
            if turns(&*w.block(below)?, ground) {
                w.set(below, ground)?;
                stats.plant_ground += 1;
            }
        }
    }
    if layer.plant_ground_columns.iter().any(|&c| c) {
        // Step V13: the podzol of every land column claimed by such a rule turns into its plant ground.
        for column in 0..256 {
            if own.piece_distance(column) == 0 || own.blocked(column) {
                continue;
            }
            let r = layer.rule_of(&columns, column);
            if r < 0 || !layer.plant_ground_columns[r as usize] {
                continue;
            }
            let ground = layer.plant_ground[r as usize].as_ref().expect("plant ground of a columns rule");
            let at = [own.min_x() + (column as i32 >> 4), own.top[column] as i32, own.min_z() + (column as i32 & 15)];
            if turns(&*w.block(at)?, ground) {
                w.set(at, ground)?;
                stats.plant_ground += 1;
            }
        }
    }
    stats.layers[layer.dispatcher.ordinal()] += placed;
    Ok(placed)
}

/// `PlantLayerFeature.turns`: podzol turns into a rule's plant ground; the bog's moss block only into sphagnum.
fn turns(here: &BlockKey, ground: &BlockKey) -> bool {
    here.is("minecraft:podzol") || here.is("minecraft:moss_block") && ground.is("polishforests:sphagnum_block")
}

/// `PlantLayerFeature.place`: one plant at its position; false when the place is taken or the plant cannot survive.
fn place_plant<W: ObjectWorld>(
    cx: &Context,
    w: &mut W,
    random: &mut WorldgenRandom,
    plant: &Plant,
    medium: Medium,
    at: [i32; 3],
    stats: &mut DecorationStats,
) -> Result<bool, W::Error> {
    let underwater = medium == Medium::WATER_BOTTOM;
    let here = w.block(at)?;
    let free = match plant {
        _ if underwater => shape::water_block_source(&here),
        // A feature plant may also take the place of a moss carpet of the trunk bases (TreeMoss, step V12).
        Plant::Feature(_) => {
            shape::air(&here) || here.is("minecraft:moss_carpet") || here.is("polishforests:forest_moss_carpet")
        }
        Plant::Block { .. } => plant_blocks::open(&here),
    };
    if !free {
        return Ok(false);
    }
    match plant {
        Plant::Feature(f) => place_feature(cx, w, random, f, at, stats),
        Plant::Block { state, min_height, max_height } => place_block(w, random, state, *min_height, *max_height, underwater, at),
    }
}

/// Height of a block plant: uniform in the plant's range.
fn height(random: &mut WorldgenRandom, min: i32, max: i32) -> i32 {
    min + if max > min { random.next_int_bound(max - min + 1) } else { 0 }
}

fn up(p: [i32; 3], dy: i32) -> [i32; 3] {
    [p[0], p[1] + dy, p[2]]
}

fn survives<W: ObjectWorld>(w: &mut W, at: [i32; 3], k: &BlockKey) -> Result<bool, W::Error> {
    Ok(can_survive(w, at, k)?.unwrap_or(false))
}

fn place_block<W: ObjectWorld>(
    w: &mut W,
    random: &mut WorldgenRandom,
    state: &BlockKey,
    min_height: i32,
    max_height: i32,
    underwater: bool,
    at: [i32; 3],
) -> Result<bool, W::Error> {
    let mut state = state.clone();
    if plant_blocks::horizontal_facing(&state.name) {
        state = state.with("facing", plant_blocks::random_facing(random));
    }
    if state.is("minecraft:big_dripleaf") {
        if !survives(w, at, &state)? {
            return Ok(false);
        }
        let height = height(random, min_height, max_height);
        let facing = state.property("facing").unwrap_or("north").to_owned();
        let mut stems = 0;
        while stems < height - 1 && plant_blocks::open(&*w.block(up(at, stems + 1))?) {
            stems += 1;
        }
        let stem = BlockKey::of("minecraft:big_dripleaf_stem").with("facing", facing);
        for k in 0..stems {
            w.set(up(at, k), &stem)?;
        }
        w.set(up(at, stems), &state)?;
        return Ok(true);
    }
    if plant_blocks::double_plant(&state.name) {
        let above = up(at, 1);
        let upper = w.block(above)?;
        // Tall seagrass holds water in both halves; a waterloggable plant may have its upper half in air or water.
        let free = if state.is("minecraft:tall_seagrass") {
            shape::water_block_source(&upper)
        } else {
            plant_blocks::open(&upper) || plant_blocks::waterloggable(&state.name) && shape::water_block_source(&upper)
        };
        if !free && !underwater && plant_blocks::tall_herb(&state.name) && (w.is(above, world_tags::LEAVES)? || w.is(above, world_tags::LOGS)?) {
            // Step PD1: under leaves or a log the tall nettle or iris stands as its one-block form.
            let one = plant_blocks::one_block_form(&state.name).expect("one-block form of a tall herb");
            if !survives(w, at, &one)? {
                return Ok(false);
            }
            w.set(at, &one)?;
            return Ok(true);
        }
        let lower = state.clone().with("half", "lower");
        if !free || !survives(w, at, &lower)? {
            return Ok(false);
        }
        // DoublePlantBlock.placeAt: both halves, each waterlogged where it stands in water.
        let waterloggable = plant_blocks::waterloggable(&state.name);
        let lower = if waterloggable { lower.with("waterlogged", plant_blocks::water(&here_of(w, at)?)) } else { lower };
        w.set(at, &lower)?;
        let upper_state = state.with("half", "upper");
        let upper_state =
            if waterloggable { upper_state.with("waterlogged", plant_blocks::water(&here_of(w, above)?)) } else { upper_state };
        w.set(above, &upper_state)?;
        return Ok(true);
    }
    if underwater && plant_blocks::waterloggable(&state.name) {
        state = state.with("waterlogged", true);
    }
    if !survives(w, at, &state)? {
        return Ok(false);
    }
    let height = height(random, min_height, max_height);
    w.set(at, &state)?;
    for k in 1..height {
        let p = up(at, k);
        if !plant_blocks::open(&*w.block(p)?) {
            break;
        }
        w.set(p, &state)?;
    }
    Ok(true)
}

fn here_of<W: ObjectWorld>(w: &mut W, at: [i32; 3]) -> Result<BlockKey, W::Error> {
    Ok((*w.block(at)?).clone())
}

fn test<W: ObjectWorld>(w: &mut W, at: [i32; 3], p: &Predicate) -> Result<bool, W::Error> {
    Ok(match p {
        Predicate::SaplingSurvives => shrubs::sapling_survives(w, at)?,
        Predicate::Matching { offset, blocks } => {
            let k = w.block([at[0] + offset[0], at[1] + offset[1], at[2] + offset[2]])?;
            blocks.iter().any(|b| *b == k.name)
        }
        Predicate::AnyOf(ps) => {
            let mut any = false;
            for p in ps {
                if test(w, at, p)? {
                    any = true;
                    break;
                }
            }
            any
        }
    })
}

/// A feature plant: its placed feature's filters, then its feature.
fn place_feature<W: ObjectWorld>(
    cx: &Context,
    w: &mut W,
    random: &mut WorldgenRandom,
    f: &FeaturePlant,
    at: [i32; 3],
    stats: &mut DecorationStats,
) -> Result<bool, W::Error> {
    for p in &f.filters {
        if !test(w, at, p)? {
            return Ok(false);
        }
    }
    match &f.kind {
        FeatureKind::Deadwood { species, stump, form } => deadwood::place(cx.forest, cx.around, w, *species, *stump, *form, at, stats),
        FeatureKind::Tree { species, layer, age, form } => {
            let placed = place_tree(w, *species, *layer, *age, *form, at, stats)?;
            stats.layer_trees += u32::from(placed);
            Ok(placed)
        }
        FeatureKind::Shrub(config) => {
            let placed = shrubs::place_shrub(w, config, random, at, stats)?;
            stats.shrubs += u32::from(placed);
            Ok(placed)
        }
        FeatureKind::Creeping(species) => {
            let placed = shrubs::place_creeping(w, cx.around, *species, at, stats)?;
            stats.shrubs += u32::from(placed);
            Ok(placed)
        }
    }
}

/// `ProceduralTreeFeature.place`: a lone tree with its trunk base at `origin` (free, with ground below).
pub fn place_tree<W: ObjectWorld>(
    w: &mut W,
    species: Species,
    layer: CrownLayer,
    age: AgeClass,
    form: TreeFormKind,
    origin: [i32; 3],
    stats: &mut DecorationStats,
) -> Result<bool, W::Error> {
    let below = up(origin, -1);
    let base = w.probe(origin)?;
    if origin[1] <= w.min_y() || !(base.air || base.replaceable_by_trees) || !shrubs::ground(w, below)? {
        return Ok(false);
    }
    let request = TreeRequest::new(species, layer, age, w.seed(), origin[0], origin[1], origin[2]).with_form(TreeForm::of(form));
    let v = tree_shape_plan::plan(&request);
    let (wood, leaves) = trees::write_tree(w, &v, species, layer, age)?;
    if wood == 0 {
        return Ok(false);
    }
    if w.block(below)?.is("minecraft:farmland") {
        w.set(below, &BlockKey::of("minecraft:dirt"))?;
    }
    stats.wood += wood;
    stats.leaves += leaves;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palettes_resolve_as_in_java() {
        let layers = Layer::all().unwrap();
        assert_eq!(layers.len(), 5);
        let rules: Vec<usize> = layers.iter().map(|l| l.plan.rules.len()).collect();
        assert_eq!(rules, [25, 33, 25, 51, 6]);
        let ground = &layers[3];
        assert!(ground.edges && !ground.shore && ground.plant_ground_columns.iter().any(|&c| c));
        assert!(layers[2].shore && layers[2].seaward);
        assert!(layers[0].plants.iter().all(|p| matches!(p, Plant::Feature(_))));
        // Plants are deduplicated without their weights: every index of every rule points into the list.
        for l in &layers {
            for r in &l.plan.rules {
                assert!(r.plants.iter().all(|&p| (p as usize) < l.plants.len()));
            }
            let mut keys: Vec<String> = l.plants.iter().map(Plant::key).collect();
            keys.sort();
            keys.dedup();
            assert_eq!(keys.len(), l.plants.len());
        }
        // A feature plant has no mossy underside of its own; a mossy litter has.
        assert!(layers[0].own_underside.iter().all(|&o| o));
        assert!(ground.plants.iter().zip(&ground.own_underside).any(|(p, &o)| o && p.block().is_some_and(|b| b.property("mossy") == Some("true"))));
    }

    #[test]
    fn feature_plants_resolve_with_their_filters() {
        let f = feature_plants().unwrap();
        assert_eq!(f.len(), data::PLANT_FEATURES.len());
        let stump = &f["polishforests:stump/spruce/dwarf"];
        assert!(matches!(stump.kind, FeatureKind::Deadwood { species: Species::SPRUCE, stump: true, form: TreeFormKind::DWARF }));
        assert_eq!(stump.filters, vec![Predicate::SaplingSurvives]);
        let rowan = &f["polishforests:tree/rowan_understory"];
        assert!(matches!(rowan.kind, FeatureKind::Tree { species: Species::ROWAN, layer: CrownLayer::SUBCANOPY, age: AgeClass::MATURE, .. }));
        let pine = &f["polishforests:tree/scots_pine/stunted"];
        assert!(matches!(&pine.filters[0], Predicate::AnyOf(p) if p.len() == 2));
        assert!(matches!(f["polishforests:shrub/dwarf_mountain_pine"].kind, FeatureKind::Creeping(Species::DWARF_MOUNTAIN_PINE)));
        assert!(matches!(f["polishforests:shrub/osier_bar_thin"].kind, FeatureKind::Shrub(_)));
    }

    #[test]
    fn grounds_by_block_identity() {
        assert_eq!(ground_of("minecraft:rooted_dirt"), Ground::DIRT);
        assert_eq!(ground_of("polishforests:mossy_podzol"), Ground::OTHER);
        assert_eq!(ground_of("minecraft:clay"), Ground::CLAY);
    }
}
