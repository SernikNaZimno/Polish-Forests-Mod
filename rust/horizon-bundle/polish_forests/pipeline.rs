// The generator glue of the Polish Forests native bundle (stage R5a, docs/rust-horizon/02-adapter.md).
//
// Compiled as the end of the module `horizon_world::worldgen::generator::polish_forests`, after the inlined modules
// of pf-horizon-place (`place`) and pf-horizon (`blocks`, `biome_mapper`, `feature`, `preset`, `terrain`), see
// `rust/crates/pf-horizon/pack.py`. A child module of `generator`, so it reaches the generator's private types:
// `Pipeline`, `SeededPipeline`, `WorkerState`, `ProtoChunk`'s fields, `GeneratorData`'s bundles. Pinned to Horizon
// 62e533e009eb2fa58cbe10948f2e453fa00b94f2: none of this is a stable hook.

use super::*;
use std::ops::ControlFlow;

/// The cancellable HEAD of `OverworldGenerator::for_world_with_settings`: `Break` with our generator for a "Poland"
/// overworld (or with an error when its settings cannot be read), `Continue` for everything else.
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
    let preset_stem = place::preset::preset_settings(preset).map(|s| place::preset::overworld_stem(&s));
    let stem = pack_stem.as_ref().or(saved_stem).or(preset_stem.as_ref());
    match place::preset::gate(dimension, stem) {
        place::preset::Gate::Vanilla => ControlFlow::Continue(()),
        place::preset::Gate::Invalid(message) => ControlFlow::Break(Err(resource(message))),
        place::preset::Gate::Poland(settings) => {
            let stem = stem.cloned().unwrap_or(Value::Null);
            ControlFlow::Break(build(data, seed, with_structures, &stem, settings))
        }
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
    let world = Arc::new(place::world::PolandWorld::new(seed, settings));
    commands::set_world(&world);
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
    let vanilla = Pipeline::new_with_extensions(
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
        pipeline: Arc::new(PolandPipeline { vanilla, terrain, decoration, seed, own_biomes: own, caves, sulfur }),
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
                let mut queries = StructureQueries { pipeline: &self.vanilla, worker, valid: BTreeSet::new() };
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
        self.terrain.world().keep_final_habitats(&plan, mask, opened);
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
    fn structure_starts(&self, worker: &mut WorkerState, pos: ChunkPos) -> Vec<Arc<super::super::structure::start::StructureStart>> {
        SeededPipeline::structure_starts(&self.vanilla, worker, pos)
    }
    fn structure_start(
        &self,
        worker: &mut WorkerState,
        structure: &str,
        chunk: ChunkPos,
    ) -> Option<Arc<super::super::structure::start::StructureStart>> {
        SeededPipeline::structure_start(&self.vanilla, worker, structure, chunk)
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
        SeededPipeline::use_saved_start(&self.vanilla, worker, chunk, structure, pieces)
    }
    fn forget_structure_starts(&self) {
        SeededPipeline::forget_structure_starts(&self.vanilla)
    }
    fn ring_positions(&self, worker: &mut WorkerState, set: &str) -> Option<Vec<ChunkPos>> {
        SeededPipeline::ring_positions(&self.vanilla, worker, set)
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
        SeededPipeline::locate(&self.vanilla, worker, names, from, radius, skip)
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
    fn jigsaw_pieces(&self, worker: &mut WorkerState, query: &JigsawQuery<'_>) -> Option<JigsawPieces> {
        SeededPipeline::jigsaw_pieces(&self.vanilla, worker, query)
    }
}

/// The game side of the `/polishforests` commands (R8a-2, 02-adapter.md section 19): the world they read (the last
/// "Poland" overworld built), the searches running on their own threads and the replies they leave for the server tick.
/// The helpers of the [[injection]]s `commands`, `command` and `command_replies` (horizon-client) call these.
pub mod commands {
    use super::place::commands::{self as pc, Reply};
    use super::place::world::PolandWorld;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    static WORLD: Mutex<Option<Arc<PolandWorld>>> = Mutex::new(None);
    static REPLIES: Mutex<Vec<(u128, Vec<Reply>)>> = Mutex::new(Vec::new());
    static RUNNING: Mutex<Option<HashMap<u128, Arc<AtomicBool>>>> = Mutex::new(None);

    /// Remembers the world the commands read.
    pub fn set_world(world: &Arc<PolandWorld>) {
        *WORLD.lock().expect("the command world") = Some(world.clone());
    }

    /// The usages with their operator levels, for `native_register_commands`.
    pub fn usages() -> Vec<(String, u8)> {
        pc::usages()
    }

    /// A player's command line (without its slash): `None` when it is not ours, else the immediate replies. A search
    /// runs on its own thread (a new one of the same player stops the old one); its replies wait for [`finished`].
    pub fn perform(line: &str, player: u128, dimension: &str, position: [f64; 3]) -> Option<Vec<Reply>> {
        let word = line.split_whitespace().next()?;
        if word != "polishforests" {
            return None;
        }
        let world = WORLD.lock().expect("the command world").clone();
        let Some(world) = world.filter(|_| dimension == "minecraft:overworld") else {
            return Some(vec![Reply::fail(pc::Msg::key("polishforests.command.not_poland"))]);
        };
        let command = match pc::parse(line) {
            Ok(command) => command,
            Err(msg) => return Some(vec![Reply::fail(msg)]),
        };
        let started = pc::start(&world, &command, position);
        if let Some(search) = started.search {
            let stop = Arc::new(AtomicBool::new(false));
            if let Some(old) = RUNNING.lock().expect("the searches").get_or_insert_with(HashMap::new).insert(player, stop.clone()) {
                old.store(true, Ordering::Relaxed);
            }
            std::thread::Builder::new()
                .name("polishforests-search".into())
                .spawn(move || {
                    let replies = search.run(&world, &stop);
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
        Some(started.replies)
    }

    /// The replies of the searches finished since the last call, by player.
    pub fn finished() -> Vec<(u128, Vec<Reply>)> {
        std::mem::take(&mut *REPLIES.lock().expect("the replies"))
    }
}
