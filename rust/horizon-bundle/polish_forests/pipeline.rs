// The generator glue of the Polish Forests native bundle (stage R5a, docs/rust-horizon/02-adapter.md).
//
// Compiled as the end of the module `horizon_world::worldgen::generator::polish_forests`, after the inlined modules
// of pf-horizon-place (`place`) and pf-horizon (`blocks`, `biome_mapper`, `feature`, `preset`, `terrain`), see
// `rust/crates/pf-horizon/pack.py`. A child module of `generator`, so it reaches the generator's private types:
// `Pipeline`, `SeededPipeline`, `WorkerState`, `ProtoChunk`'s fields, `GeneratorData`'s bundles. Pinned to Horizon
// 62e533e009eb2fa58cbe10948f2e453fa00b94f2: none of this is a stable hook.

use super::*;
use std::ops::ControlFlow;

/// The cancellable HEAD of `OverworldGenerator::for_world_with_settings`: `Break` with our generator for a "Poland" or
/// "Default + Polish Forests" overworld (or with an error when its settings cannot be read), `Continue` for everything
/// else.
pub(super) fn hook(
    data: &Arc<GeneratorData>,
    seed: i64,
    preset: &str,
    dimension: &str,
    with_structures: bool,
    saved_stem: Option<&Value>,
) -> ControlFlow<Result<OverworldGenerator, GeneratorError>> {
    // The stem the vanilla constructor would use: a data pack's, else the saved one, else the preset's (ours when the
    // world was created with our preset and saved no stem).
    let pack_stem: Option<Value> = data.dimensions.get(dimension).and_then(|json| serde_json::from_str(json).ok());
    let preset_stem = place::preset::preset_stem(preset);
    let own_stem = pack_stem.as_ref().or(saved_stem).or(preset_stem.as_ref());
    let overworld = dimension == "minecraft:overworld";
    // Horizon's far-decoration threads build the overworld's generator again from the first one's data and seed, with
    // a bundled preset id and no saved stem (`for_dimension`): they get the stem of the world's own build (and its
    // model), or their chunks would be a vanilla overworld drawn around ours.
    let again = if overworld && own_stem.is_none() { built::again(data, seed) } else { None };
    let primary = again.is_none();
    // Horizon builds them with structures whatever the world chose (`for_dimension`); ours follow the world, so the
    // far chunks show what the near ones hold and both builds compute the same habitats.
    let with_structures = again.as_ref().map_or(with_structures, |a| a.2);
    let (stem, shared) = match &again {
        Some((stem, world, _)) => (Some(stem), world.clone()),
        None => (own_stem, None),
    };
    // A new overworld: the running game's features no longer read the old one (our builds register theirs).
    if overworld && primary {
        commands::set_world(None);
        built::forget();
        fauna::forget();
    }
    match place::preset::gate(dimension, stem) {
        place::preset::Gate::Vanilla => ControlFlow::Continue(()),
        place::preset::Gate::Invalid(message) => ControlFlow::Break(Err(resource(message))),
        place::preset::Gate::Poland(settings) => {
            let stem = stem.cloned().unwrap_or(Value::Null);
            ControlFlow::Break(build(data, seed, with_structures, &stem, settings, primary, shared))
        }
        // R8b (vanilla_pipeline.rs, 02-adapter.md section 27).
        place::preset::Gate::VanillaForests => {
            let stem = stem.cloned().unwrap_or(Value::Null);
            ControlFlow::Break(build_vanilla_forests(data, seed, with_structures, &stem, primary))
        }
    }
}

/// The overworld of ours the game built from the world's own stem, for the builds Horizon repeats without one (the
/// far-decoration threads, `hook`).
mod built {
    use super::place::world::PolandWorld;
    use super::{Arc, GeneratorData, Value};
    use std::sync::{Mutex, Weak};

    struct Built {
        data: Weak<GeneratorData>,
        seed: i64,
        stem: Value,
        /// The model of a "Poland" world, shared by its repeated builds (it is the same for the same seed and settings).
        world: Option<Arc<PolandWorld>>,
        /// Whether the world generates structures.
        with_structures: bool,
    }

    static BUILT: Mutex<Option<Built>> = Mutex::new(None);

    pub(super) fn remember(
        data: &Arc<GeneratorData>,
        seed: i64,
        stem: &Value,
        world: Option<Arc<PolandWorld>>,
        with_structures: bool,
    ) {
        *BUILT.lock().unwrap_or_else(|p| p.into_inner()) =
            Some(Built { data: Arc::downgrade(data), seed, stem: stem.clone(), world, with_structures });
    }

    pub(super) fn forget() {
        *BUILT.lock().unwrap_or_else(|p| p.into_inner()) = None;
    }

    /// Forgets the remembered build when it is the world's with this seed.
    pub(super) fn forget_seed(seed: i64) {
        let mut built = BUILT.lock().unwrap_or_else(|p| p.into_inner());
        if built.as_ref().is_some_and(|b| b.seed == seed) {
            *built = None;
        }
    }

    /// The stem, model and structures choice of the remembered build when `data` and `seed` are its own.
    pub(super) fn again(data: &Arc<GeneratorData>, seed: i64) -> Option<(Value, Option<Arc<PolandWorld>>, bool)> {
        let built = BUILT.lock().unwrap_or_else(|p| p.into_inner());
        let b = built.as_ref()?;
        let same = b.seed == seed && b.data.upgrade().is_some_and(|d| Arc::ptr_eq(&d, data));
        same.then(|| (b.stem.clone(), b.world.clone(), b.with_structures))
    }
}

/// Our generator: the vanilla overworld pipeline with our biome mapper and feature decoder (for structures, spawn
/// search, locating and biome queries), wrapped by [`PolandPipeline`] for the terrain and the decoration.
fn build(
    data: &Arc<GeneratorData>,
    seed: i64,
    with_structures: bool,
    stem: &Value,
    settings: place::settings::PolandSettings,
    primary: bool,
    shared: Option<Arc<place::world::PolandWorld>>,
) -> Result<OverworldGenerator, GeneratorError> {
    // The scale's build range (the Java dimension type), not the stem's vanilla type: the client's level shape takes the
    // same one (the [[injection]] "shape"). The vanilla noise settings fit inside it and stay as they are.
    let level = Some(place::preset::level_height(&settings));
    let mut generator = stem["generator"].clone();
    // The mod's own biomes when the world's data pack defined them (the [[injection]] "shape" writes it, 02-adapter.md
    // section 15): the vanilla source becomes a checkerboard of exactly those 38, so the decoration's feature order (and
    // with it the seeds of the vanilla ores, geodes, lava lakes and dungeons) is the one Java computes over the Poland
    // biome source. Without the pack: the vanilla stand-ins and the structures-only vanilla decoration of R5a.
    let own_biomes = place::world_pack::biome_ids();
    let own = own_biomes.iter().all(|b| data.biome_id(b).is_some());
    if own {
        generator["biome_source"] = serde_json::json!({ "type": "minecraft:checkerboard", "biomes": own_biomes });
    } else {
        log::warn!("Polish Forests: the world's biome pack is missing; the Poland world uses vanilla stand-in biomes");
    }
    let mut settings_json: Value = serde_json::from_str(
        data.settings
            .get("minecraft:overworld")
            .ok_or_else(|| resource("missing noise settings minecraft:overworld"))?,
    )?;
    // NoiseSettings.clampToHeightAccessor, as the vanilla constructor does.
    let mut noise_clamped = None;
    if let Some((level_min_y, level_height)) = level
        && let (Some(min_y), Some(height)) =
            (settings_json["noise"]["min_y"].as_i64(), settings_json["noise"]["height"].as_i64())
    {
        let noise = NoiseSettings::new(min_y as i32, height as i32);
        let clamped = noise.clamp_to_height(level_min_y, level_height);
        if clamped != noise {
            settings_json["noise"]["min_y"] = clamped.min_y.into();
            settings_json["noise"]["height"] = clamped.height.into();
            noise_clamped = Some((noise, clamped));
        }
    }
    let ids = if own { place::biomes::BiomeIds::Own } else { place::biomes::BiomeIds::VanillaStandIn };
    let with_caves = settings.caves;
    let present_day = settings.agriculture;
    let world = shared.unwrap_or_else(|| Arc::new(place::world::PolandWorld::new(seed, settings)));
    // The world's own build is the one the running game reads; a repeated build (`hook`) leaves it alone.
    if primary {
        commands::set_world(Some(commands::World::Poland(world.clone())));
        built::remember(data, seed, stem, Some(world.clone()), with_structures);
    }
    let blocks = Arc::new(blocks::BlockStates::new(data.registry()).map_err(resource)?);
    // The vanilla cave biomes below the surface (step J2, 02-adapter.md section 20) in worlds with caves.
    let cave_climate = if with_caves {
        let preset = data.presets.get("minecraft:overworld").ok_or_else(|| resource("missing the overworld multi-noise table"))?;
        Some(biome_mapper::CaveClimate::new(seed, &data.noises, &data.densities, preset).map_err(resource)?)
    } else {
        None
    };
    let mapper = Arc::new(biome_mapper::PolandBiomes::new(world.clone(), ids, cave_climate));
    let decoration = Arc::new(feature::ChunkDecoration::new(world.clone(), blocks.clone()));
    let decoder = Arc::new(feature::PolandFeatures::new(decoration.clone()));
    let mut vanilla = Pipeline::new_with_extensions(
        data.clone(),
        seed,
        XoroshiroRandom::new(seed),
        &generator,
        &settings_json,
        with_structures,
        level,
        Some(mapper),
        Some(decoder),
    )?;
    // Java `PolandChunkGenerator.structureBiomes`: in the present-day mode a village does not start in a forest. The
    // start biomes of the villages lose the forests here, so generation, `/locate` and `/place` read one rule.
    if present_day
        && own
        && let Some(structures) = vanilla.structures.as_mut()
    {
        let forests: BTreeSet<BiomeId> = place::biomes::forests().iter().filter_map(|b| data.biome_id(b)).collect();
        for def in structures.registry.structures.iter_mut().filter(|def| place::biomes::is_village(&def.name)) {
            def.biomes.retain(|b| !forests.contains(b));
        }
    }
    // The biomes the source can give (Java `possibleBiomes`): ours, and the cave biomes in a world with caves.
    let mut possible: BTreeSet<BiomeId> = place::biomes::possible(ids).iter().filter_map(|b| data.biome_id(b)).collect();
    if with_caves {
        possible.extend(place::cave_biomes::KEYS.iter().filter_map(|b| data.biome_id(b)));
    }
    let level = SeededPipeline::level(&vanilla);
    // The vanilla caves (step J1, 02-adapter.md section 17) when the world's settings have them.
    let caves = if with_caves {
        let carvers = data
            .biome_id(caves::CARVER_BIOME)
            .map(|id| data.biome_carvers[id.0 as usize].clone())
            .ok_or_else(|| resource(format!("missing biome {}", caves::CARVER_BIOME)))?;
        let aquifers = settings_json.get("aquifers").cloned().unwrap_or(Value::Null);
        Some(
            caves::PolandCaves::new(world.clone(), seed, &data.noises, &data.densities, &aquifers, carvers, data.registry, level.0, level.1)
                .map_err(resource)?,
        )
    } else {
        None
    };
    // The rock bands of the sulfur caves (step J2) where the cave biomes hold them.
    let sulfur = match (with_caves, data.biome_id(place::cave_biomes::KEYS[place::cave_biomes::SULFUR])) {
        (true, Some(id)) => Some(caves::SulfurBands::new(seed, &data.noises, &data.densities, id).map_err(resource)?),
        _ => None,
    };
    let terrain = terrain::PolandTerrain::new(world, blocks, data, ids, level).map_err(resource)?;
    Ok(OverworldGenerator {
        pipeline: Arc::new(PolandPipeline {
            vanilla,
            terrain,
            decoration,
            seed,
            own_biomes: own,
            caves,
            sulfur,
            possible,
            primary,
        }),
        noise_clamped,
    })
}

/// The "Poland" overworld: our terrain and decoration, the vanilla pipeline's structures and queries.
struct PolandPipeline {
    vanilla: Pipeline<XoroshiroRandom>,
    terrain: terrain::PolandTerrain,
    decoration: Arc<feature::ChunkDecoration>,
    seed: i64,
    /// Whether the chunks hold the mod's own biomes (their vanilla features run in the vanilla decoration).
    own_biomes: bool,
    /// The vanilla caves, or none when the world's settings have no caves.
    caves: Option<caves::PolandCaves>,
    /// The rock bands of the sulfur caves (step J2), with the cave biomes.
    sulfur: Option<caves::SulfurBands>,
    /// The biomes the world's source can give (Java `possibleBiomes`), for the structures that cannot start here.
    possible: BTreeSet<BiomeId>,
    /// The world's own build (the running game's chunks), not one Horizon repeats for the far terrain.
    primary: bool,
}

impl PolandPipeline {
    /// Our objects over the decoration region (after the vanilla pipeline placed the structure pieces).
    fn decorate_objects(&self, region: &mut [ProtoChunk; 9]) -> Result<(), GeneratorError> {
        let data = self.vanilla.data.clone();
        let center = region[4].position();
        let min_y = region[4].terrain.min_y();
        let mut chunks = Vec::with_capacity(9);
        for chunk in region.iter_mut() {
            let empty = TerrainChunk::new(chunk.position(), min_y, 16, data.registry(), data.block_states().clone())
                .map_err(stage("polishforests"))?;
            chunks.push(std::mem::replace(&mut chunk.terrain, empty));
        }
        let bindings = data.feature_block_bindings().map_err(stage("polishforests"))?;
        let (chunks, result) = self.decoration.decorate_region(chunks, &bindings, self.vanilla.generation(), self.seed, center);
        for terrain in chunks {
            let p = terrain.position();
            let index = (p.z.wrapping_sub(center.z) + 1) * 3 + p.x.wrapping_sub(center.x) + 1;
            region[index as usize].terrain = terrain;
        }
        result.map(|_| ()).map_err(|e| GeneratorError::Stage("polishforests", e))
    }
}

impl SeededPipeline for PolandPipeline {
    /// Biomes from the mapped source, structure starts and references from the vanilla pipeline, blocks from the chunk
    /// plan (the flat generator's shape: no noise, aquifers, material rules or carvers).
    fn generate(&self, worker: &mut WorkerState, pos: ChunkPos) -> Result<ProtoChunk, GeneratorError> {
        let data = &self.vanilla.data;
        let biomes = self.vanilla.biome_chunk(worker, pos)?;
        let (min_y, height) = self.terrain.level();
        let mut chunk =
            TerrainChunk::new(pos, min_y, height, data.registry, data.states.clone()).map_err(stage("noise"))?;
        chunk.set_generation_stage(PreLightChunkStage::Biomes);
        let (references, own_starts) = match &self.vanilla.structures {
            Some(structures) => {
                let mut queries = PolandQueries::new(self, worker);
                (structures.references(&mut queries, pos), structures.starts_at(&mut queries, pos))
            }
            None => (Vec::new(), super::super::generator_structures::Starts::default()),
        };
        let mut plan = self.terrain.plan(pos);
        // The ground under and around the structure pieces (Java `StructureGround`, 02-adapter.md section 21), before
        // the caves, and the vegetation mask of the pieces.
        let pieces = match &self.vanilla.structures {
            Some(structures) => structures::pieces(&structures.registry, &references, pos),
            None => Vec::new(),
        };
        let (min_x, min_z) = (plan.min_x(), plan.min_z());
        let mask = pf_core::surface::structure_ground::apply(&mut plan.surface, &pieces, min_x, min_z);
        // The caves over the final plan, with the beard of the structures of the chunk (Java's order).
        let carving = match &self.caves {
            Some(caves) => {
                let beard = self.vanilla.structures.as_ref().and_then(|s| s.beardifier(&references, pos));
                let beard = beard.map(|b| Arc::new(b) as Arc<dyn horizon_core::density::DensitySampler>);
                Some(caves.carve(&plan, &plan.samples, beard).map_err(stage("polishforests"))?)
            }
            None => None,
        };
        let sulfur = self.sulfur.as_ref().and_then(|s| s.chunk(&biomes, pos, (height / 16) as usize));
        self.terrain.fill(&plan, carving.as_ref(), sulfur.as_ref(), &mut chunk).map_err(stage("polishforests"))?;
        // The habitats the decoration reads: the plan after the beard, the mask and the columns the caves opened.
        let opened = carving.as_ref().map_or([0; 4], |c| c.opened(&plan.surface));
        self.terrain.world().keep_final_habitats(&plan, mask, opened, !self.primary);
        Ok(ProtoChunk {
            terrain: chunk,
            biomes: (*biomes).clone(),
            data: data.clone(),
            decorated: false,
            block_entities: Vec::new(),
            structure_starts: references,
            own_starts,
            entities: Vec::new(),
        })
    }
    /// The vanilla decoration (with our biomes: their vanilla features and the structure pieces; with the stand-ins:
    /// the structure pieces only, no vanilla vegetation), then ours.
    fn decorate(&self, worker: &mut WorkerState, region: &mut [ProtoChunk; 9]) -> Result<DecorateStats, GeneratorError> {
        if region[4].is_decorated() {
            return Ok(DecorateStats::default());
        }
        let only = worker.structures_only;
        worker.structures_only = only || !self.own_biomes;
        let result = SeededPipeline::decorate(&self.vanilla, worker, region);
        worker.structures_only = only;
        let stats = result?;
        self.decorate_objects(region)?;
        Ok(stats)
    }
    fn data(&self) -> &Arc<GeneratorData> {
        &self.vanilla.data
    }
    fn cache_census(&self) -> CacheCensus {
        SeededPipeline::cache_census(&self.vanilla)
    }
    fn release_caches(&self) {
        SeededPipeline::release_caches(&self.vanilla)
    }
    fn end_island_origins(&self, chunk: ChunkPos) -> Vec<[i32; 3]> {
        SeededPipeline::end_island_origins(&self.vanilla, chunk)
    }
    fn sea_level(&self) -> i32 {
        self.terrain.sea_level()
    }
    fn level(&self) -> (i32, i32) {
        self.terrain.level()
    }
    fn surface_sample(
        &self,
        _worker: &mut WorkerState,
        x: i32,
        z: i32,
        spans: Option<&mut Vec<(i32, i32, BlockStateId)>>,
    ) -> Option<SurfaceSample> {
        Some(self.terrain.surface_sample(x, z, spans))
    }
    fn lod_grid(
        &self,
        _worker: &mut WorkerState,
        x: i32,
        z: i32,
        width: i32,
        side: usize,
        _approximate: bool,
    ) -> Result<Vec<LodColumn>, GeneratorError> {
        if width <= 0 || side == 0 || side > 64 {
            return Err(resource("far sample dimensions"));
        }
        Ok(self.terrain.lod_grid(x, z, width, side))
    }
    // The structure queries below repeat the vanilla pipeline's with our heights ([`PolandQueries`]): a start made
    // here is kept by the structure state, so it must be the one `generate` would make.
    fn structure_starts(&self, worker: &mut WorkerState, pos: ChunkPos) -> Vec<Arc<super::super::structure::start::StructureStart>> {
        match &self.vanilla.structures {
            Some(structures) => structures.starts_at(&mut PolandQueries::new(self, worker), pos).to_vec(),
            None => Vec::new(),
        }
    }
    fn structure_start(
        &self,
        worker: &mut WorkerState,
        structure: &str,
        chunk: ChunkPos,
    ) -> Option<Arc<super::super::structure::start::StructureStart>> {
        self.vanilla
            .placement_structures()?
            .structure_start(&mut PolandQueries::new(self, worker), structure, chunk)
            .map(Arc::new)
    }
    fn unsupported_features(&self) -> Vec<(String, String)> {
        SeededPipeline::unsupported_features(&self.vanilla)
    }
    fn use_saved_start(
        &self,
        worker: &mut WorkerState,
        chunk: ChunkPos,
        structure: &str,
        pieces: &[serde_json::Value],
    ) -> Result<(), String> {
        let structures = self.vanilla.structures.as_ref().ok_or("structures were not loaded")?;
        structures.use_saved_start(&mut PolandQueries::new(self, worker), chunk, structure, pieces)
    }
    fn forget_structure_starts(&self) {
        SeededPipeline::forget_structure_starts(&self.vanilla)
    }
    fn ring_positions(&self, worker: &mut WorkerState, set: &str) -> Option<Vec<ChunkPos>> {
        self.vanilla.structures.as_ref()?.ring_positions(&mut PolandQueries::new(self, worker), set)
    }
    /// The first dry column on a spiral around the origin (the vanilla spawn finder searches the multi-noise
    /// climate, which our terrain does not follow).
    fn spawn_position(&self) -> Result<[i32; 2], GeneratorError> {
        Ok(self.terrain.world().spawn_column(64))
    }
    fn region_random(&self, center: ChunkPos) -> Box<dyn super::super::structure::legacy::PieceRandom> {
        SeededPipeline::region_random(&self.vanilla, center)
    }
    fn locate(
        &self,
        worker: &mut WorkerState,
        names: &[String],
        from: [i32; 3],
        radius: i32,
        skip: &dyn Fn(&str, ChunkPos) -> bool,
    ) -> Option<(String, [i32; 3])> {
        // Java `findNearestMapStructure`: without the structures that cannot start in this world (a taiga village in
        // the present-day mode, the ancient city without caves), whose search would scan every cell of the radius.
        let structures = self.vanilla.structures.as_ref()?;
        let kept: Vec<String> = names
            .iter()
            .filter(|name| {
                let bare = |n: &str| n.strip_prefix("minecraft:").map(str::to_string).unwrap_or_else(|| n.to_string());
                match structures.registry.structures.iter().find(|def| bare(&def.name) == bare(name)) {
                    Some(def) => place::biomes::can_start(&def.biomes, &self.possible),
                    None => true,
                }
            })
            .cloned()
            .collect();
        if kept.is_empty() {
            return None;
        }
        structures.locate(&mut PolandQueries::new(self, worker), &kept, from, radius, skip)
    }
    fn set_old_world(&self, world: Arc<dyn super::super::blending::OldWorld>) {
        SeededPipeline::set_old_world(&self.vanilla, world)
    }
    fn debug_density_line(&self, _feet: [i32; 3]) -> Option<String> {
        None
    }
    fn find_closest_biome(&self, worker: &mut WorkerState, search: &BiomeSearch<'_>) -> Option<(String, [i32; 3])> {
        SeededPipeline::find_closest_biome(&self.vanilla, worker, search)
    }
    fn noise_biomes(&self, worker: &mut WorkerState, quarts: &[[i32; 3]]) -> Vec<Option<String>> {
        SeededPipeline::noise_biomes(&self.vanilla, worker, quarts)
    }
    /// `/place jigsaw`: the vanilla pipeline's assembly (`Pipeline::jigsaw_pieces` of the pinned revision: no heightmap
    /// projection, 128 blocks, no aliases, no padding, waterlogging; the random of the position's chunk) over our
    /// heights, so a piece that matches the terrain stands on our ground.
    fn jigsaw_pieces(&self, worker: &mut WorkerState, query: &JigsawQuery<'_>) -> Option<JigsawPieces> {
        use super::super::structure::jigsaw;
        let structures = self.vanilla.placement_structures()?;
        let mut random = horizon_core::random::WorldgenRandom::new(LegacyRandom::new(0));
        random.set_large_feature_seed(self.seed, query.position[0] >> 4, query.position[2] >> 4);
        let aliases = BTreeMap::new();
        let config = jigsaw::JigsawConfig {
            start_pool: query.pool,
            start_jigsaw: Some(query.target),
            max_depth: query.max_depth,
            use_expansion_hack: false,
            project_to: None,
            max_distance: [128, 128],
            aliases: &aliases,
            padding: [0, 0],
            waterlogging: true,
        };
        let (_, pieces) = jigsaw::assemble(
            &config,
            &mut PolandQueries::new(self, worker),
            &structures.registry.pools,
            &structures.resources,
            &structures.bindings,
            &mut random,
            query.position,
        )?;
        Some(JigsawPieces { pieces, resources: structures.resources.clone() })
    }
}

/// The structure queries of a "Poland" world (02-adapter.md section 29): the biomes and the rest from the vanilla
/// pipeline's own queries, the heights and the base columns from our terrain (Java
/// `PolandChunkGenerator.getBaseHeight` and `getBaseColumn`, without the caves of the column), so a structure stands on
/// our ground and not on the vanilla noise terrain the world never builds. Not cached in the worker's heights: the
/// vanilla queries keep theirs there (`jigsaw_pieces`).
struct PolandQueries<'a> {
    inner: StructureQueries<'a, XoroshiroRandom>,
    terrain: &'a terrain::PolandTerrain,
}

impl<'a> PolandQueries<'a> {
    fn new(pipeline: &'a PolandPipeline, worker: &'a mut WorkerState) -> Self {
        PolandQueries {
            inner: StructureQueries { pipeline: &pipeline.vanilla, worker, valid: BTreeSet::new() },
            terrain: &pipeline.terrain,
        }
    }

    /// The top opaque block Y of a column for a heightmap kind: the ground, or the water above it for the kinds that
    /// count a fluid.
    fn opaque_top(&self, x: i32, z: i32, kind: HeightmapType) -> i32 {
        let (top, water) = self.terrain.column_tops(x, z);
        match kind {
            HeightmapType::OceanFloorWg | HeightmapType::OceanFloor => top,
            _ => water.map_or(top, |w| w.max(top)),
        }
    }
}

impl super::super::structure::jigsaw::JigsawContext for PolandQueries<'_> {
    fn min_y(&self) -> i32 {
        self.inner.min_y()
    }
    fn max_y(&self) -> i32 {
        self.inner.max_y()
    }
    fn base_height(&mut self, x: i32, z: i32, kind: HeightmapType) -> i32 {
        self.opaque_top(x, z, kind) + 1
    }
    fn column_has_valid_biome(&mut self, x: i32, z: i32, min_y: i32, max_y: i32) -> bool {
        self.inner.column_has_valid_biome(x, z, min_y, max_y)
    }
}

impl super::super::structure::start::StartContext for PolandQueries<'_> {
    fn is_old_chunk(&self, chunk: ChunkPos) -> bool {
        self.inner.is_old_chunk(chunk)
    }
    fn saved_starts(&self, chunk: ChunkPos) -> Vec<super::super::blending::SavedStart> {
        self.inner.saved_starts(chunk)
    }
    fn seed(&self) -> i64 {
        self.inner.seed()
    }
    fn sea_level(&self) -> i32 {
        self.inner.sea_level()
    }
    fn generator_min_y(&self) -> i32 {
        self.inner.generator_min_y()
    }
    fn base_column(&mut self, x: i32, z: i32, kind: HeightmapType) -> Vec<bool> {
        let (min_y, height) = self.terrain.level();
        let top = self.opaque_top(x, z, kind);
        (0..height).map(|i| min_y + i <= top).collect()
    }
    fn base_columns(&mut self, x: i32, z: i32, kinds: &[HeightmapType]) -> Vec<Vec<bool>> {
        kinds.iter().map(|&kind| self.base_column(x, z, kind)).collect()
    }
    fn noise_column(&mut self, x: i32, z: i32) -> super::super::structure::start::NoiseColumn {
        use super::super::structure::start::{NoiseBlock, NoiseColumn};
        let (min_y, height) = self.terrain.level();
        let (top, water) = self.terrain.column_tops(x, z);
        let blocks = (0..height)
            .map(|i| {
                let y = min_y + i;
                if y <= top {
                    NoiseBlock::Solid
                } else if water.is_some_and(|w| y <= w) {
                    NoiseBlock::Water
                } else {
                    NoiseBlock::Air
                }
            })
            .collect();
        NoiseColumn { min: min_y, blocks }
    }
    fn cold_enough_to_snow(&mut self, biome: BiomeId, pos: [i32; 3]) -> bool {
        self.inner.cold_enough_to_snow(biome, pos)
    }
    fn generation(&self) -> WorldGenerationContext {
        self.inner.generation()
    }
    fn noise_biome(&mut self, quart: [i32; 3]) -> BiomeId {
        self.inner.noise_biome(quart)
    }
    fn noise_biomes(&mut self, quarts: &[[i32; 3]]) -> Vec<BiomeId> {
        self.inner.noise_biomes(quarts)
    }
    fn set_valid_biomes(&mut self, biomes: Option<&BTreeSet<BiomeId>>) {
        self.inner.set_valid_biomes(biomes)
    }
}

/// The game side of the `/polishforests` commands (R8a-2, 02-adapter.md section 19; the world type "Default + Polish
/// Forests" R8b-2, section 28): the world the running game's features read (the last overworld of ours built), the
/// searches running on their own threads and the replies they leave for the server tick. The helpers of the
/// [[injection]]s `commands`, `command` and `command_replies` (horizon-client) call these.
pub mod commands {
    use super::place::commands::vanilla::{self as pv, LevelBiome};
    use super::place::commands::{self as pc, Reply};
    use super::place::fauna::habitat::HabitatModel;
    use super::place::vanilla_forests::VanillaForestWorld;
    use super::place::world::PolandWorld;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    /// The overworld of ours the running game reads: a "Poland" one or a "Default + Polish Forests" one.
    #[derive(Clone)]
    pub enum World {
        Poland(Arc<PolandWorld>),
        VanillaForests(Arc<VanillaForestWorld>),
    }

    impl World {
        pub fn seed(&self) -> i64 {
            self.model().seed()
        }

        /// The habitat model of the fauna.
        pub fn model(&self) -> &dyn HabitatModel {
            match self {
                World::Poland(w) => &**w,
                World::VanillaForests(w) => &**w,
            }
        }
    }

    static WORLD: Mutex<Option<World>> = Mutex::new(None);
    static REPLIES: Mutex<Vec<(u128, Vec<Reply>)>> = Mutex::new(Vec::new());
    static RUNNING: Mutex<Option<HashMap<u128, Arc<AtomicBool>>>> = Mutex::new(None);

    /// Remembers the world the running game reads (`None`: a vanilla overworld).
    pub fn set_world(world: Option<World>) {
        *WORLD.lock().unwrap_or_else(|p| p.into_inner()) = world;
    }

    /// The overworld of the world with this seed closed (the [[injection]] "world_close"): the running game no longer
    /// reads it, and the far terrain no longer repeats its build. A world of another seed built meanwhile stays.
    pub fn close_world(seed: i64) {
        let mut world = WORLD.lock().unwrap_or_else(|p| p.into_inner());
        if world.as_ref().is_some_and(|w| w.seed() == seed) {
            *world = None;
        }
        drop(world);
        super::built::forget_seed(seed);
        super::fauna::forget();
    }

    /// The last overworld of ours built (the forest ambience and the fauna read it too).
    pub fn world() -> Option<World> {
        WORLD.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    /// The usages with their operator levels, for `native_register_commands`.
    pub fn usages() -> Vec<(String, u8)> {
        let mut u = pc::usages();
        u.extend(super::place::fauna::report::usage());
        u
    }

    /// A living mob of the level for the fauna census: its type, its custom name (the mod's animals are vanilla mobs
    /// named with their tag), where it is and how it moves.
    #[derive(Clone, Debug)]
    pub struct Mob {
        pub id: u32,
        pub kind: String,
        pub name: Option<String>,
        pub pos: [f64; 3],
        pub velocity: [f64; 3],
        pub on_ground: bool,
        pub baby: bool,
    }

    /// `/polishforests fauna [radius]` (Java `FaunaCommand`, R7, R8b-2): `None` when the line is another command, else
    /// the census of the living mobs of the level around the player. A mob that carries one of the mod's animals
    /// counts as its species with its state and looks (the sub-season of the world clock `clock`), any other as its
    /// vanilla type.
    pub fn fauna(line: &str, permission: u8, position: [f64; 3], mobs: &[Mob], clock: i64) -> Option<Vec<Reply>> {
        use super::place::fauna::{live, report, Vec3};
        let mut words = line.split_whitespace();
        if words.next() != Some("polishforests") || words.next() != Some("fauna") {
            return None;
        }
        // Horizon checks one level per root command (the lowest of its usages, 0 for `list` and `here`), so the
        // level of this node is checked here; a refused line is left to the game (an unknown command).
        if permission < pc::LEVEL_GAMEMASTERS {
            return None;
        }
        let radius = match report::parse_radius(line) {
            Ok(r) => r,
            Err(msg) => return Some(vec![Reply::fail(msg)]),
        };
        let sub = live::sub_season(clock);
        let v = |p: [f64; 3]| Vec3 { x: p[0], y: p[1], z: p[2] };
        let snapshots: Vec<report::EntitySnapshot> = mobs
            .iter()
            .map(|m| {
                let ours = m.name.as_deref().and_then(|name| {
                    let mind = super::fauna::mind_facts(m.id);
                    report::animal_snapshot(m.id, name, v(m.pos), v(m.velocity), m.on_ground, m.baby, mind, sub)
                });
                ours.unwrap_or_else(|| {
                    let (ns, path) = m.kind.split_once(':').unwrap_or(("minecraft", m.kind.as_str()));
                    report::EntitySnapshot {
                        type_key: format!("entity.{ns}.{path}"),
                        category: category(&m.kind),
                        pos: v(m.pos),
                        alive: true,
                        animal: None,
                    }
                })
            })
            .collect();
        let census = report::census(&snapshots, v(position), radius);
        Some(report::report(&census, radius, super::fauna::spawning()))
    }

    /// The spawn category of a vanilla mob (`EntityType.getCategory`), for the census.
    fn category(kind: &str) -> super::place::fauna::profile::MobCategory {
        use super::place::fauna::profile::MobCategory as C;
        let path = kind.strip_prefix("minecraft:").unwrap_or(kind);
        match path {
            "bat" => C::AMBIENT,
            "axolotl" => C::AXOLOTLS,
            "glow_squid" => C::UNDERGROUND_WATER_CREATURE,
            "squid" | "dolphin" => C::WATER_CREATURE,
            "cod" | "salmon" | "tropical_fish" | "pufferfish" | "tadpole" => C::WATER_AMBIENT,
            "pig" | "cow" | "mooshroom" | "sheep" | "chicken" | "horse" | "donkey" | "mule" | "skeleton_horse"
            | "rabbit" | "fox" | "wolf" | "cat" | "ocelot" | "parrot" | "panda" | "polar_bear" | "llama" | "goat"
            | "frog" | "turtle" | "bee" | "camel" | "sniffer" | "armadillo" | "strider" | "happy_ghast" => C::CREATURE,
            _ if kind.starts_with("polishforests:") => C::CREATURE,
            _ => C::MONSTER,
        }
    }

    /// A player's command line (without its slash): `None` when it is not ours, else the immediate replies. A search
    /// runs on its own thread (a new one of the same player stops the old one); its replies wait for [`finished`].
    /// `biome` gives the level's biome at a block (the `here` of a "Default + Polish Forests" world).
    pub fn perform(
        line: &str,
        permission: u8,
        player: u128,
        dimension: &str,
        position: [f64; 3],
        biome: &dyn Fn(i32, i32, i32) -> Option<LevelBiome>,
    ) -> Option<Vec<Reply>> {
        let mut words = line.split_whitespace();
        if words.next()? != "polishforests" {
            return None;
        }
        // Brigadier parses before the command runs; `list` needs no world. The parser's errors of a node are only
        // for the players who may run it: below the game masters' level only `list` and `here` exist.
        let command = match pc::parse(line) {
            Ok(command) => command,
            Err(_) if permission < pc::LEVEL_GAMEMASTERS && !matches!(words.next(), Some("list" | "here")) => return None,
            Err(msg) => return Some(vec![Reply::fail(msg)]),
        };
        // The level of the node (see `fauna`): a line the player may not run is an unknown command to them.
        if permission < pc::level(&command) {
            return None;
        }
        if command == pc::Command::List {
            return Some(pc::list());
        }
        let world = world().filter(|_| dimension == "minecraft:overworld");
        type Job = Box<dyn FnOnce(&AtomicBool) -> Vec<Reply> + Send>;
        let (replies, job): (Vec<Reply>, Option<Job>) = match world {
            None => return Some(vec![Reply::fail(pc::Msg::key("polishforests.command.not_poland"))]),
            Some(World::Poland(world)) => {
                let started = pc::start(&world, &command, position);
                let job = started.search.map(|search| Box::new(move |stop: &AtomicBool| search.run(&world, stop)) as Job);
                (started.replies, job)
            }
            Some(World::VanillaForests(world)) => {
                let at = [position[0].floor() as i32, position[1].floor() as i32, position[2].floor() as i32];
                let level_biome = biome(at[0], at[1], at[2]);
                let started = pv::start(&world, &command, position, level_biome.as_ref());
                let job = started.search.map(|search| Box::new(move |stop: &AtomicBool| search.run(&world, stop)) as Job);
                (started.replies, job)
            }
        };
        if let Some(job) = job {
            let stop = Arc::new(AtomicBool::new(false));
            if let Some(old) = RUNNING.lock().expect("the searches").get_or_insert_with(HashMap::new).insert(player, stop.clone()) {
                old.store(true, Ordering::Relaxed);
            }
            std::thread::Builder::new()
                .name("polishforests-search".into())
                .spawn(move || {
                    let replies = job(&stop);
                    if !stop.load(Ordering::Relaxed) {
                        REPLIES.lock().expect("the replies").push((player, replies));
                    }
                    let mut running = RUNNING.lock().expect("the searches");
                    if let Some(map) = running.as_mut()
                        && map.get(&player).is_some_and(|s| Arc::ptr_eq(s, &stop))
                    {
                        map.remove(&player);
                    }
                })
                .ok()?;
        }
        Some(replies)
    }

    /// The replies of the searches finished since the last call, by player.
    pub fn finished() -> Vec<(u128, Vec<Reply>)> {
        std::mem::take(&mut *REPLIES.lock().expect("the replies"))
    }

    /// The F3 line of the habitat at a block of the overworld (Java `HabitatDebugEntry`, R8a-3): `None` outside a
    /// "Poland" overworld (Java `HabitatInfo.of` reads only a `PolandChunkGenerator`, so a "Default + Polish Forests"
    /// world shows no line either). Kept for the last block asked, as Java recomputes only when the feet move.
    pub fn habitat_line(dimension: &str, feet: [i32; 3]) -> Option<pc::Msg> {
        static LAST: Mutex<Option<([i32; 3], usize, pc::Msg)>> = Mutex::new(None);
        if dimension != "minecraft:overworld" {
            return None;
        }
        let Some(World::Poland(world)) = world() else { return None };
        let key = Arc::as_ptr(&world) as usize;
        let mut last = LAST.lock().unwrap_or_else(|p| p.into_inner());
        if let Some((at, w, line)) = &*last {
            if *at == feet && *w == key {
                return Some(line.clone());
            }
        }
        let line = pc::here::HabitatInfo::of(&world, feet[0], feet[1], feet[2]).line();
        *last = Some((feet, key, line.clone()));
        Some(line)
    }
}

/// The forest ambience of a "Poland" or "Default + Polish Forests" overworld (Java `ForestAmbience`, R6c-2, R8b-2,
/// 02-adapter.md sections 25 and 28): one listener per player, ticked from the player's server tick ([[injection]]
/// "ambience"); the voices come from the tall trunks around the player, by the habitat (the plan's in a "Poland"
/// world, the level's biome in the other), the season of the built-in calendar and the part of the day. Where the
/// mod's jays live the screech goes to them (FA6, [`super::fauna`]).
pub mod ambience {
    use super::commands::{self, World as OurWorld};
    use super::place::customize;
    use super::place::fauna::alarm::{AlarmKind, ForestAlarm};
    use super::place::fauna::Vec3;
    use super::place::season::ambience::{self as am, AmbienceWorld, EventOutcome, JayOutcome, Listener, PlayerView};
    use super::place::season::calendar::SeasonState;
    use super::place::world::PolandWorld;
    use pf_core::habitat::{Habitat, HabitatBiome};
    use std::collections::{HashMap, HashSet};
    use std::sync::Mutex;

    /// What the ambience reads from the server level the player is in.
    pub trait Level {
        fn has_chunk(&self, chunk_x: i32, chunk_z: i32) -> bool;
        /// The first Y above the highest block that blocks motion, leaves not counted (`MOTION_BLOCKING_NO_LEAVES`).
        fn height_no_leaves(&self, x: i32, z: i32) -> i32;
        /// Whether the block is in `#minecraft:logs`.
        fn is_log(&self, x: i32, y: i32, z: i32) -> bool;
        /// The name of the level's biome at a block (`level.getBiome(pos)`), `None` without a chunk there.
        fn biome(&self, x: i32, y: i32, z: i32) -> Option<&str>;
    }

    /// A sound to play: the mod's sound event at a point, category ambient.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Sound {
        pub id: String,
        pub at: [f64; 3],
        pub volume: f32,
        pub pitch: f32,
    }

    static LISTENERS: Mutex<Option<HashMap<u128, Listener>>> = Mutex::new(None);
    static SPRINTING: Mutex<Option<HashSet<u128>>> = Mutex::new(None);
    static ON: Mutex<bool> = Mutex::new(am::GAME_RULE_DEFAULT);

    /// The `forest_ambience` switch of the mod's config (Java's game rule `polishforests:forest_ambience`).
    pub fn set_options(text: &str) {
        *ON.lock().unwrap_or_else(|p| p.into_inner()) = customize::forest_ambience(text);
    }

    /// A player starts or stops sprinting (`native_player_sprint`): a sprinting player startles the jays.
    pub fn sprint(player: u128, sprinting: bool) {
        let mut s = SPRINTING.lock().unwrap_or_else(|p| p.into_inner());
        let set = s.get_or_insert_with(HashSet::new);
        if sprinting {
            set.insert(player);
        } else {
            set.remove(&player);
        }
    }

    /// A player left (`ForestAmbience.forget`).
    pub fn forget(player: u128) {
        if let Some(m) = LISTENERS.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            m.remove(&player);
        }
        sprint(player, false);
    }

    struct World<'a> {
        level: &'a dyn Level,
        world: &'a OurWorld,
        /// The world clock, for the jays' rest.
        clock: i64,
    }

    impl World<'_> {
        /// The habitat at the surface of column (x, z) (`FaunaHabitat.surface`).
        fn surface(&self, x: i32, z: i32) -> Option<HabitatBiome> {
            match self.world {
                OurWorld::Poland(w) => Some(habitat(w, x, z)),
                OurWorld::VanillaForests(_) => level_habitat(self.level, x, self.level.height_no_leaves(x, z), z),
            }
        }
    }

    impl AmbienceWorld for World<'_> {
        fn has_chunk(&self, chunk_x: i32, chunk_z: i32) -> bool {
            self.level.has_chunk(chunk_x, chunk_z)
        }
        fn height_no_leaves(&self, x: i32, z: i32) -> i32 {
            self.level.height_no_leaves(x, z)
        }
        fn is_log(&self, x: i32, y: i32, z: i32) -> bool {
            self.level.is_log(x, y, z)
        }
        fn habitat(&self, x: i32, y: i32, z: i32) -> Option<HabitatBiome> {
            match self.world {
                OurWorld::Poland(w) => Some(habitat(w, x, z)),
                OurWorld::VanillaForests(_) => level_habitat(self.level, x, y, z),
            }
        }
        // FA6: the mod's jays of the last fauna tick (super::fauna).
        fn jay_near(&self, x: f64, y: f64, z: f64) -> bool {
            super::fauna::jay_near(self.world.seed(), Vec3::new(x, y, z))
        }
        fn jay_answers(&mut self, x: f64, y: f64, z: f64, now: i64) -> bool {
            super::fauna::answer_ambience(self.world.seed(), Vec3::new(x, y, z), now, self.clock)
        }
    }

    /// The habitat biome of a column of a "Poland" world (`FaunaHabitat.of`): the classifier's habitat code of its
    /// sample.
    fn habitat(world: &PolandWorld, x: i32, z: i32) -> HabitatBiome {
        let s = world.sample(x, z);
        Habitat::biome(world.classifier().classify(&s, x as f64, z as f64))
    }

    /// The habitat biome of the level's biome at a block (`FaunaHabitat.of(level.getBiome(pos))`).
    fn level_habitat(level: &dyn Level, x: i32, y: i32, z: i32) -> Option<HabitatBiome> {
        level.biome(x, y, z).and_then(super::place::commands::vanilla::habitat_of)
    }

    /// One server tick of a player in the overworld at game time `now` and world clock `clock`: the sounds to play.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        level: &dyn Level,
        player: u128,
        dimension: &str,
        feet: [f64; 3],
        eye_y: f64,
        spectator: bool,
        now: i64,
        clock: i64,
    ) -> Vec<Sound> {
        if dimension != "minecraft:overworld" || spectator || !*ON.lock().unwrap_or_else(|p| p.into_inner()) {
            return Vec::new();
        }
        let Some(world) = commands::world() else { return Vec::new() };
        let running = SPRINTING.lock().unwrap_or_else(|p| p.into_inner()).as_ref().is_some_and(|s| s.contains(&player));
        let mut w = World { level, world: &world, clock };
        // The surface habitat only matters to the jay check (every tenth tick, a running player).
        let surface_habitat = (running && now.rem_euclid(am::JAY_CHECK) == 5)
            .then(|| w.surface(feet[0].floor() as i32, feet[2].floor() as i32))
            .flatten();
        let view = PlayerView { x: feet[0], y: feet[1], z: feet[2], eye_y, running_threat: running, surface_habitat };
        let mut listeners = LISTENERS.lock().unwrap_or_else(|p| p.into_inner());
        let listener = listeners
            .get_or_insert_with(HashMap::new)
            .entry(player)
            .or_insert_with(|| Listener::new(world.seed(), (player >> 64) as i64, player as i64, now, 1));
        let sub = SeasonState::built_in(clock).sub_season;
        let out = listener.tick(&mut w, &view, now, clock, sub, 1);
        let mut sounds = Vec::new();
        for e in [out.chorus, out.event].into_iter().flatten() {
            if let EventOutcome::Played(p) = e {
                sounds.push(Sound { id: p.sound.id(), at: [p.x, p.y, p.z], volume: p.volume, pitch: p.pitch });
            }
        }
        if let Some(JayOutcome::Screech { x, y, z, volume, pitch }) = out.jay {
            sounds.push(Sound { id: am::ModSound::JAY.id(), at: [x, y, z], volume, pitch });
            // The screech's alarm (`ForestAlarm.Kind.JAY`) reaches the mod's animals at the next fauna tick.
            let alarm = ForestAlarm { source: Vec3::new(x, y, z), radius: am::JAY_RADIUS, strength: am::JAY_STRENGTH, kind: AlarmKind::JAY, cause: None };
            super::fauna::hear(world.seed(), alarm);
        }
        sounds
    }
}

/// The mod's animals in a "Poland" or "Default + Polish Forests" overworld (R7-2, R8b-2,
/// docs/rust-horizon/02-adapter.md sections 26 and 28): one [`FaunaLive`](super::place::fauna::live::FaunaLive) for the world, its config switches and
/// the chunks generated. The game side (fauna_*.rs helpers) gives the snapshot of each overworld tick and applies the
/// commands; the forest ambience asks it for the jays (FA6).
pub mod fauna {
    use super::commands;
    use super::place::fauna::alarm::ForestAlarm;
    use super::place::fauna::live::{Command, FaunaLive, TickInput};
    use super::place::fauna::report::MindFacts;
    use super::place::fauna::world::FaunaWorld;
    use super::place::fauna::{spawn, Vec3};
    use super::place::season::ambience::JAY_NEAR;
    use std::sync::Mutex;

    /// The habitat biome of the fauna's world queries, for the client helpers (pf-core is horizon-world's crate).
    pub use pf_core::habitat::HabitatBiome;

    /// The fauna of the world open now, with the seed it was made for.
    static LIVE: Mutex<Option<(i64, FaunaLive)>> = Mutex::new(None);
    /// The chunks generated a moment ago (seed, chunk, ticks left): the game places the animals of the biome's spawn
    /// list in them once they are lit.
    static FRESH: Mutex<Vec<(i64, [i32; 2], u16)>> = Mutex::new(Vec::new());
    /// How long a generated chunk counts as fresh (ticks).
    const FRESH_TICKS: u16 = 1200;
    /// The frog spawner of the running overworld, by seed.
    static FROGS: Mutex<Option<(i64, super::place::fauna::frog::FrogLive)>> = Mutex::new(None);
    /// The text of the mod's config, for a fauna made later.
    static OPTIONS: Mutex<Option<String>> = Mutex::new(None);
    /// The chunks generated since the last tick, with the level's seed.
    static GENERATED: Mutex<Vec<(i64, [i32; 2])>> = Mutex::new(Vec::new());
    /// Vanilla's `spawn_mobs` of the last tick, for the census.
    static SPAWN_MOBS: Mutex<bool> = Mutex::new(true);
    /// The spawn eggs of the mod used since the last tick: the level's seed, the species, the feet position.
    static EGGS: Mutex<Vec<(i64, super::place::fauna::profile::Species, [f64; 3])>> = Mutex::new(Vec::new());

    /// A world closed or a new one is built: the minds, the chunks waiting for their animals and the eggs are the old
    /// world's. The game counts its mob ids anew in every world it opens, so a mind kept across would meet another
    /// body under its id.
    pub fn forget() {
        *LIVE.lock().unwrap_or_else(|p| p.into_inner()) = None;
        *FROGS.lock().unwrap_or_else(|p| p.into_inner()) = None;
        FRESH.lock().unwrap_or_else(|p| p.into_inner()).clear();
        GENERATED.lock().unwrap_or_else(|p| p.into_inner()).clear();
        EGGS.lock().unwrap_or_else(|p| p.into_inner()).clear();
    }

    /// A round of the frog spawner in the overworld of a level of `seed` (`FrogSpawner.tick` at a game time of
    /// `frog::tick_due`; nothing outside an overworld of ours): `frogs` are the loaded frogs of every variant.
    pub fn frogs(
        seed: i64,
        w: &dyn FaunaWorld,
        ticking: &dyn Fn(i32, i32, i32) -> bool,
        players: &[super::place::fauna::frog::FrogPlayer],
        frogs: &[super::place::fauna::frog::FrogBody],
        clock: i64,
        spawn_mobs: bool,
    ) -> Vec<super::place::fauna::frog::FrogCommand> {
        use super::place::fauna::{frog::FrogLive, live};
        let Some(world) = commands::world().filter(|world| world.seed() == seed) else { return Vec::new() };
        let mut guard = FROGS.lock().unwrap_or_else(|p| p.into_inner());
        if guard.as_ref().is_none_or(|(of, _)| *of != seed) {
            let mut spawner = FrogLive::new(seed);
            if let Some(text) = OPTIONS.lock().unwrap_or_else(|p| p.into_inner()).as_deref() {
                spawner.set_options(text);
            }
            *guard = Some((seed, spawner));
        }
        let (_, spawner) = guard.as_mut().expect("made above");
        live::with_habitats(w, world.model(), |w| spawner.round(w, ticking, players, frogs, live::sub_season(clock), spawn_mobs))
    }

    /// The habitat the plan of the overworld of a level of `seed` gives a column: `None` outside an overworld of
    /// ours, `Some(None)` where the level's biome tells it (a "Default + Polish Forests" world).
    pub fn frog_habitat(seed: i64, x: i32, z: i32) -> Option<Option<HabitatBiome>> {
        let world = commands::world().filter(|world| world.seed() == seed)?;
        Some(world.model().column_biome(x, z))
    }

    /// Whether the item is a spawn egg of one of the mod's animals.
    pub fn is_egg(item: &str) -> bool {
        super::place::fauna::body::egg_species(item).is_some()
    }

    /// A spawn egg of the mod used in a level of `seed` (the [[injection]] "fauna_egg"): its animal comes at the next
    /// tick. False where no animal can come: outside the overworld of a world of ours (only there the minds run; the
    /// body alone would be a silent cow, pig, rabbit or parrot).
    pub fn egg(item: &str, seed: i64, dimension: &str, at: [f64; 3]) -> bool {
        let Some(species) = super::place::fauna::body::egg_species(item) else { return false };
        if dimension != "minecraft:overworld" || !commands::world().is_some_and(|world| world.seed() == seed) {
            return false;
        }
        let mut eggs = EGGS.lock().unwrap_or_else(|p| p.into_inner());
        if eggs.len() < 256 {
            eggs.push((seed, species, at));
        }
        true
    }

    /// The `forest_fauna` and `boar_rooting` switches of the mod's config (Java's game rules
    /// `polishforests:forest_fauna` and `polishforests:boar_rooting`).
    pub fn set_options(text: &str) {
        *OPTIONS.lock().unwrap_or_else(|p| p.into_inner()) = Some(text.to_owned());
        if let Some((_, live)) = LIVE.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            live.set_options(text);
        }
        if let Some((_, frogs)) = FROGS.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            frogs.set_options(text);
        }
    }

    /// A chunk of the overworld of a level of `seed` was just generated (`native_chunk_load` with `new`).
    pub fn chunk_generated(seed: i64, chunk: [i32; 2]) {
        let mut g = GENERATED.lock().unwrap_or_else(|p| p.into_inner());
        if g.len() < 4096 {
            g.push((seed, chunk));
        }
        let mut fresh = FRESH.lock().unwrap_or_else(|p| p.into_inner());
        if fresh.len() < 4096 {
            fresh.push((seed, chunk, FRESH_TICKS));
        }
    }

    /// One tick of the fresh chunks' time.
    pub fn fresh_tick() {
        let mut fresh = FRESH.lock().unwrap_or_else(|p| p.into_inner());
        if !fresh.is_empty() {
            fresh.retain_mut(|(_, _, left)| {
                *left -= 1;
                *left > 0
            });
        }
    }

    /// Whether a chunk of the overworld of a level of `seed` was generated a moment ago.
    pub fn in_fresh_chunk(seed: i64, chunk: [i32; 2]) -> bool {
        FRESH.lock().unwrap_or_else(|p| p.into_inner()).iter().any(|(of, c, _)| *of == seed && *c == chunk)
    }

    /// Runs `f` on the fauna of a world of `seed`, if there is one.
    fn with_live<T>(seed: i64, f: impl FnOnce(&mut FaunaLive) -> T) -> Option<T> {
        let mut guard = LIVE.lock().unwrap_or_else(|p| p.into_inner());
        guard.as_mut().filter(|(s, _)| *s == seed).map(|(_, live)| f(live))
    }

    /// `ForestAmbience.jayNear`: a jay of the mod within [`JAY_NEAR`] blocks (horizontal) of a point.
    pub fn jay_near(seed: i64, at: Vec3) -> bool {
        with_live(seed, |live| live.jay_near(at, JAY_NEAR)).unwrap_or(false)
    }

    /// `JayMind.answerAmbience(level, at, JAY_NEAR, now)`: the nearest jay takes the screech of the ambience.
    pub fn answer_ambience(seed: i64, at: Vec3, now: i64, clock: i64) -> bool {
        with_live(seed, |live| live.answer_ambience(at, JAY_NEAR, now, clock)).unwrap_or(false)
    }

    /// An alarm of the forest ambience, heard at the next tick.
    pub fn hear(seed: i64, alarm: ForestAlarm) {
        with_live(seed, |live| live.hear(alarm));
    }

    /// What the census reads of the mind of an animal of the mod: whether it fled and walked a path at the last tick,
    /// and the leader of its group (R7-3a).
    pub fn mind_facts(id: u32) -> MindFacts {
        LIVE.lock().unwrap_or_else(|p| p.into_inner()).as_ref().map_or(MindFacts::default(), |(_, live)| live.mind_facts(id))
    }

    /// Whether the fauna spawns (`FaunaSpawner.spawning`: the config switch and `spawn_mobs` of the last tick).
    pub fn spawning() -> bool {
        let on = match LIVE.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
            Some((_, live)) => live.forest_fauna,
            None => OPTIONS
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .as_deref()
                .map_or(spawn::FOREST_FAUNA.default, super::place::customize::forest_fauna),
        };
        spawn::spawning(on, *SPAWN_MOBS.lock().unwrap_or_else(|p| p.into_inner()))
    }

    /// One tick of the overworld: the commands for the game side (none outside an overworld of ours of the level's
    /// seed).
    pub fn tick(input: &TickInput, w: &dyn FaunaWorld, ticking: &dyn Fn(i32, i32, i32) -> bool) -> Vec<Command> {
        let Some(world) = commands::world().filter(|world| world.seed() == input.seed) else { return Vec::new() };
        *SPAWN_MOBS.lock().unwrap_or_else(|p| p.into_inner()) = input.spawn_mobs;
        let mut guard = LIVE.lock().unwrap_or_else(|p| p.into_inner());
        if guard.as_ref().is_none_or(|(seed, _)| *seed != input.seed) {
            let mut live = FaunaLive::new(input.seed);
            if let Some(text) = OPTIONS.lock().unwrap_or_else(|p| p.into_inner()).as_deref() {
                live.set_options(text);
            }
            *guard = Some((input.seed, live));
        }
        let (_, live) = guard.as_mut().expect("made above");
        for (seed, c) in GENERATED.lock().unwrap_or_else(|p| p.into_inner()).drain(..) {
            if seed == input.seed {
                live.chunk_generated(c);
            }
        }
        for (seed, species, at) in EGGS.lock().unwrap_or_else(|p| p.into_inner()).drain(..) {
            if seed == input.seed {
                live.egg(species, Vec3::new(at[0], at[1], at[2]));
            }
        }
        live.tick(input, w, world.model(), ticking)
    }
}
