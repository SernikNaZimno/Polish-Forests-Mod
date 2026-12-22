// The generator glue of the world type "Default + Polish Forests" (step R8b, docs/rust-horizon/02-adapter.md section
// 27). Appended by pack.py right after pipeline.rs, so it is the same module with the same imports (`use super::*`,
// `ControlFlow`); the hook arm `Gate::VanillaForests` of pipeline.rs calls `build_vanilla_forests`. Pinned to Horizon
// 62e533e009eb2fa58cbe10948f2e453fa00b94f2 like the rest of the bundle.

/// Our generator of a "Default + Polish Forests" overworld: Horizon's vanilla overworld pipeline over the vanilla
/// multi-noise table with the replaced forests renamed to their habitat biomes (`place::vanilla_forests::swapped_source`:
/// the same climate leaves and Java's order of the possible biomes, so every vanilla feature keeps Java's seed), wrapped
/// by [`VanillaForestsPipeline`] for the chunk habitats and our decoration.
fn build_vanilla_forests(
    data: &Arc<GeneratorData>,
    seed: i64,
    with_structures: bool,
    stem: &Value,
    primary: bool,
) -> Result<OverworldGenerator, GeneratorError> {
    use place::vanilla_forests as vf;
    let quantized = data.presets.get("minecraft:overworld").ok_or_else(|| resource("missing the overworld multi-noise table"))?;
    let mut generator = vf::vanilla_generator(&stem["generator"]);
    let source = &generator["biome_source"];
    if source["type"].as_str() != Some("minecraft:multi_noise") || source["preset"].as_str() != Some("minecraft:overworld") {
        return Err(resource("Default + Polish Forests: the overworld's biome source is not the vanilla overworld one"));
    }
    // The habitat biomes come from the world's pack (the [[injection]] "shape" writes it before the game reads the
    // packs, 02-adapter.md sections 15 and 27); without them there is no sound world of this type.
    let missing: Vec<String> = vf::habitat_biome_ids().into_iter().filter(|b| data.biome_id(b).is_none()).collect();
    if !missing.is_empty() {
        return Err(resource(format!(
            "Default + Polish Forests: the world's biome pack (datapacks/{}) is not loaded, missing {}",
            place::world_pack::VANILLA_FORESTS_PACK_DIR,
            missing.join(", ")
        )));
    }
    generator["biome_source"] = vf::swapped_source(quantized).map_err(resource)?;
    // The vanilla constructor's settings and build range (`for_world_with_settings`).
    let level = overrides::LevelHeight::of_type(&stem["type"], &data.dimension_types).map(|h| (h.min_y, h.height));
    let mut settings_json: Value = match &generator["settings"] {
        Value::String(name) => serde_json::from_str(
            data.settings.get(name).ok_or_else(|| resource(format!("missing noise settings {name}")))?,
        )?,
        inline => inline.clone(),
    };
    if settings_json["legacy_random_source"].as_bool().unwrap_or(false) {
        return Err(resource("Default + Polish Forests: noise settings with the legacy random source"));
    }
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
    let vanilla = Arc::new(Pipeline::new(
        data.clone(),
        seed,
        XoroshiroRandom::new(seed),
        &generator,
        &settings_json,
        with_structures,
        level,
    )?);
    let biomes = Arc::new(VanillaBiomes::new(vanilla.clone(), quantized)?);
    let sea_level = SeededPipeline::sea_level(&*vanilla);
    let surface = biomes.clone();
    let world = Arc::new(vf::VanillaForestWorld::new(
        seed,
        sea_level,
        Arc::new(move |x, z| surface.surface_code(x, z)),
        Box::new(move |base, [x, y, z]| {
            let settings = super::super::biome_temperature::BiomeTemperatureSettings {
                base_temperature: base,
                modifier: super::super::biome_temperature::TemperatureModifier::None,
                has_precipitation: true,
                downfall: 0.0,
            };
            settings.height_adjusted(BlockPos::new(x, y, z), sea_level)
        }),
    ));
    // The height of the generated surface for the coordinates of the command reports (Java `getBaseHeight`), and the
    // world the running game's features read (R8b-2, 02-adapter.md section 28).
    let heights = vanilla.clone();
    world.set_base_height(Box::new(move |x, z| heights.base_height(x, z, HeightmapType::WorldSurfaceWg)));
    // The world's own build is the one the running game reads; a repeated build (`hook`) keeps its own chunk store.
    if primary {
        commands::set_world(Some(commands::World::VanillaForests(world.clone())));
        built::remember(data, seed, stem, None, with_structures);
    }
    let blocks = Arc::new(blocks::BlockStates::new(data.registry()).map_err(resource)?);
    let decoration = Arc::new(vanilla_forests::VanillaDecoration::new(world.clone(), blocks.clone()));
    let ground = ground_blocks(data);
    Ok(OverworldGenerator {
        pipeline: Arc::new(VanillaForestsPipeline { vanilla, biomes, world, decoration, blocks, ground, seed }),
        noise_clamped,
    })
}

/// The ground of the vegetation (Java `VanillaForestWorld.soil`): `#minecraft:substrate_overworld`, `#minecraft:sand`
/// and gravel.
fn ground_blocks(data: &GeneratorData) -> std::collections::HashSet<String> {
    let mut out: std::collections::HashSet<String> = std::collections::HashSet::new();
    match data.block_tags.get("minecraft:substrate_overworld") {
        Some(members) => out.extend(members.iter().cloned()),
        None => {
            log::warn!("Polish Forests: no block tag minecraft:substrate_overworld; the vegetation ground is #dirt and #grass_blocks");
            for tag in ["minecraft:dirt", "minecraft:grass_blocks"] {
                out.extend(data.block_tags.get(tag).into_iter().flatten().cloned());
            }
            out.extend(["minecraft:mud".to_owned(), "minecraft:moss_block".to_owned()]);
        }
    }
    out.extend(data.block_tags.get("minecraft:sand").into_iter().flatten().cloned());
    out.insert("minecraft:gravel".to_owned());
    out
}

/// The biomes of the world type by Horizon id: habitat code, open land and the base temperature behind each (Java
/// `VanillaForestWorld.code`, `openLand`, `VanillaForestsBiomeSource.replacedBase`), and the vanilla source before the
/// swap for the habitat biomes whose replaced forests differ in temperature (the montane spruce forest).
struct VanillaBiomes {
    vanilla: Arc<Pipeline<XoroshiroRandom>>,
    unswapped: super::super::biome::MultiNoiseBiomeSource,
    codes: Vec<i32>,
    open: Vec<Option<place::vanilla_forests::OpenLand>>,
    /// The base temperature of the vanilla biome behind a biome; NaN when it depends on the quart.
    bases: Vec<f32>,
}

impl VanillaBiomes {
    fn new(vanilla: Arc<Pipeline<XoroshiroRandom>>, quantized: &str) -> Result<Self, GeneratorError> {
        use place::vanilla_forests as vf;
        let data = vanilla.data.clone();
        let tagged = |name: &str, tag: &str| data.biome_tags.get(tag).is_some_and(|m| m.iter().any(|b| b == name));
        let base_of = |name: &str| data.biome_id(name).map(|id| data.temperatures[id.0 as usize].base_temperature);
        let mut codes = Vec::new();
        let mut open = Vec::new();
        let mut bases = Vec::new();
        for name in data.biome_names() {
            let name: &str = name;
            codes.push(vf::biome_code(
                name,
                tagged(name, "minecraft:is_river"),
                tagged(name, "minecraft:is_ocean"),
                tagged(name, "minecraft:is_beach"),
            ));
            open.push(vf::open_land_of(name));
            let habitat = name.strip_prefix("polishforests:").and_then(pf_core::habitat::HabitatBiome::by_id).filter(|&b| vf::present(b));
            let base = match habitat {
                Some(b) => {
                    let replaced: Vec<f32> = vf::replaced_paths(b).filter_map(|p| base_of(&format!("minecraft:{p}"))).collect();
                    match replaced.split_first() {
                        Some((first, rest)) if rest.iter().all(|t| t.to_bits() == first.to_bits()) => *first,
                        _ => f32::NAN,
                    }
                }
                None => base_of(name).unwrap_or(f32::NAN),
            };
            bases.push(base);
        }
        let unswapped = super::super::biome::MultiNoiseBiomeSource::from_quantized_json(quantized)
            .map_err(|e| resource(format!("the overworld multi-noise table: {e:?}")))?;
        Ok(VanillaBiomes { vanilla, unswapped, codes, open, bases })
    }

    fn code(&self, id: BiomeId) -> i32 {
        self.codes.get(id.0 as usize).copied().unwrap_or_else(|| place::vanilla_forests::foreign_code(place::vanilla_forests::Foreign::Land))
    }

    /// The noise biome of the world's source at a quart (no zoom).
    fn sample(&self, context: &mut SamplerContext, quart: [i32; 3]) -> Option<BiomeId> {
        let v = &self.vanilla;
        let mut resolver = v.source.resolver(&v.climate, v.router.get(RouterField::Erosion).as_ref());
        resolver.sample(context, quart).ok().and_then(|name| v.data.biome_id(name))
    }

    /// The habitat code of the surface biome of column (x, z) (Java `surfaceCode`: the quart at Y 319, no zoom).
    fn surface_code(&self, x: i32, z: i32) -> i32 {
        let quart = [x >> 2, place::vanilla_forests::SURFACE_BIOME_Y >> 2, z >> 2];
        match self.sample(&mut SamplerContext::default(), quart) {
            Some(id) => self.code(id),
            None => place::vanilla_forests::foreign_code(place::vanilla_forests::Foreign::Land),
        }
    }

    /// The base temperature of the vanilla biome behind biome `id` at quart `quart` (Java `vanillaBase`).
    fn base(&self, id: BiomeId, quart: [i32; 3], context: &mut SamplerContext) -> f32 {
        let shared = self.bases.get(id.0 as usize).copied().unwrap_or(f32::NAN);
        if !shared.is_nan() {
            return shared;
        }
        let data = &self.vanilla.data;
        self.unswapped
            .resolver(&self.vanilla.climate)
            .sample(context, quart)
            .ok()
            .and_then(|name| data.biome_id(name))
            .map_or(0.8, |v| data.temperatures[v.0 as usize].base_temperature)
    }
}

/// A "Default + Polish Forests" overworld: the vanilla pipeline (terrain, biomes, caves, structures, vanilla features
/// and every query), the chunk habitats read at the end of each chunk's terrain and our decoration after the vanilla one.
struct VanillaForestsPipeline {
    vanilla: Arc<Pipeline<XoroshiroRandom>>,
    biomes: Arc<VanillaBiomes>,
    world: Arc<place::vanilla_forests::VanillaForestWorld>,
    decoration: Arc<vanilla_forests::VanillaDecoration>,
    blocks: Arc<blocks::BlockStates>,
    ground: std::collections::HashSet<String>,
    seed: i64,
}

impl VanillaForestsPipeline {
    /// The chunk habitats of a chunk holding its terrain (Java `VanillaForestWorld.habitats`), the base temperature of
    /// each column's vanilla biome and whether each top block is a grass block.
    fn habitats(
        &self,
        chunk: &ProtoChunk,
    ) -> Result<(place::habitats::ChunkHabitats, [f32; 256], [bool; 256]), GeneratorError> {
        use place::vanilla_forests as vf;
        let data = &self.vanilla.data;
        let terrain = &chunk.terrain;
        let pos = chunk.position();
        let floor = terrain.heightmap(HeightmapType::OceanFloorWg).ok_or_else(|| resource("no OCEAN_FLOOR_WG heightmap"))?;
        let surface = terrain.heightmap(HeightmapType::WorldSurfaceWg).ok_or_else(|| resource("no WORLD_SURFACE_WG heightmap"))?;
        let zoom = BiomeZoom::new(obfuscate_seed(self.seed));
        let biomes = chunk.biomes();
        let (min_qy, max_qy) = biomes.quart_range();
        let (qx0, qz0) = (pos.x.wrapping_shl(2), pos.z.wrapping_shl(2));
        let (x0, z0) = (pos.x.wrapping_shl(4), pos.z.wrapping_shl(4));
        let mut context = SamplerContext::default();
        let mut outside: HashMap<[i32; 3], BiomeId> = HashMap::new();
        let mut columns = Vec::with_capacity(256);
        let mut bases = [0f32; 256];
        let mut grass = [false; 256];
        for i in 0..256usize {
            let (lx, lz) = ((i >> 4) as i32, (i & 15) as i32);
            let (x, z) = (x0 + lx, z0 + lz);
            let top = floor.first_available(lx, lz).map_err(stage("polishforests"))? - 1;
            let surface_y = surface.first_available(lx, lz).map_err(stage("polishforests"))? - 1;
            let surface_water = surface_y > top && {
                let id = terrain.block(x, surface_y, z);
                data.block_states().get(id).fluid && data.registry.state(id).is_some_and(|s| s.name != "minecraft:lava")
            };
            // The vanilla zoom at the top block: the chunk's own quarts, the source's around it (Java `resolver`).
            let quart = zoom.quart_at_block(BlockPos::new(x, top, z));
            let id = if (qx0..qx0 + 4).contains(&quart[0]) && (qz0..qz0 + 4).contains(&quart[2]) {
                *biomes.noise_biome(quart)
            } else {
                let key = [quart[0], quart[1].clamp(min_qy, max_qy), quart[2]];
                match outside.get(&key) {
                    Some(&id) => id,
                    None => {
                        let id = self.biomes.sample(&mut context, key).unwrap_or(BiomeId(0));
                        outside.insert(key, id);
                        id
                    }
                }
            };
            bases[i] = self.biomes.base(id, quart, &mut context);
            let name = data.registry.state(terrain.block(x, top, z)).map_or("minecraft:air", |s| s.name.as_str());
            grass[i] = name == "minecraft:grass_block";
            columns.push(vf::Column {
                top,
                surface: surface_y,
                surface_water,
                code: self.biomes.code(id),
                open: self.biomes.open.get(id.0 as usize).copied().flatten(),
                soil: self.ground.contains(name),
                snow_block: name == "minecraft:snow_block",
            });
        }
        let mut tops = [0i16; 256];
        for (t, c) in tops.iter_mut().zip(&columns) {
            *t = c.top as i16;
        }
        let pieces = match &self.vanilla.structures {
            Some(structures) => structures::pieces(&structures.registry, &chunk.structure_starts, pos),
            None => Vec::new(),
        };
        let mask = pf_core::surface::structure_ground::mask(&tops, &pieces, x0, z0);
        Ok((vf::chunk_habitats(pos.x, pos.z, &columns, self.world.copses(), mask), bases, grass))
    }

    /// Keeps the habitats of every region chunk the store lost (a chunk generated in an earlier session, or dropped):
    /// read again from the chunk as it is now, without the soil tops (approximate where a neighbour's decoration
    /// already wrote over its top blocks).
    fn keep_missing(&self, region: &[ProtoChunk; 9]) -> Result<(), GeneratorError> {
        for chunk in region {
            let p = chunk.position();
            if self.world.chunk(p.x, p.z).is_none() {
                let (habitats, bases, _) = self.habitats(chunk)?;
                self.world.keep(place::vanilla_forests::VanillaChunk { habitats: Arc::new(habitats), bases });
            }
        }
        Ok(())
    }

    /// Our objects over the decoration region (after the vanilla decoration), as `PolandPipeline::decorate_objects`.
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

impl SeededPipeline for VanillaForestsPipeline {
    /// The vanilla chunk (terrain, surface, carvers), then its habitats and the soil tops of the habitat biomes (Java:
    /// at the end of `buildTerrain`, before any feature).
    fn generate(&self, worker: &mut WorkerState, pos: ChunkPos) -> Result<ProtoChunk, GeneratorError> {
        let mut chunk = SeededPipeline::generate(&*self.vanilla, worker, pos)?;
        let (habitats, bases, grass) = self.habitats(&chunk)?;
        for (i, material) in place::vanilla_forests::soil_tops(&habitats, place::forest::ForestWorld::soil_builder(&*self.world), &grass) {
            let (x, z) = (habitats.min_x() + (i as i32 >> 4), habitats.min_z() + (i as i32 & 15));
            chunk
                .terrain
                .set_block_worldgen(x, habitats.top[i] as i32, z, self.blocks.material(material))
                .map_err(stage("polishforests"))?;
        }
        self.world.keep(place::vanilla_forests::VanillaChunk { habitats: Arc::new(habitats), bases });
        Ok(chunk)
    }
    /// The vanilla decoration (the open land's `trees_plains` and `trees_grove` place nothing: the world's pack), then
    /// ours.
    fn decorate(&self, worker: &mut WorkerState, region: &mut [ProtoChunk; 9]) -> Result<DecorateStats, GeneratorError> {
        if region[4].is_decorated() {
            return Ok(DecorateStats::default());
        }
        let stats = SeededPipeline::decorate(&*self.vanilla, worker, region)?;
        self.keep_missing(region)?;
        self.decorate_objects(region)?;
        Ok(stats)
    }
    fn data(&self) -> &Arc<GeneratorData> {
        &self.vanilla.data
    }
    fn cache_census(&self) -> CacheCensus {
        SeededPipeline::cache_census(&*self.vanilla)
    }
    fn release_caches(&self) {
        SeededPipeline::release_caches(&*self.vanilla)
    }
    fn end_island_origins(&self, chunk: ChunkPos) -> Vec<[i32; 3]> {
        SeededPipeline::end_island_origins(&*self.vanilla, chunk)
    }
    fn sea_level(&self) -> i32 {
        SeededPipeline::sea_level(&*self.vanilla)
    }
    fn level(&self) -> (i32, i32) {
        SeededPipeline::level(&*self.vanilla)
    }
    fn surface_sample(
        &self,
        worker: &mut WorkerState,
        x: i32,
        z: i32,
        spans: Option<&mut Vec<(i32, i32, BlockStateId)>>,
    ) -> Option<SurfaceSample> {
        SeededPipeline::surface_sample(&*self.vanilla, worker, x, z, spans)
    }
    fn lod_grid(
        &self,
        worker: &mut WorkerState,
        x: i32,
        z: i32,
        width: i32,
        side: usize,
        approximate: bool,
    ) -> Result<Vec<LodColumn>, GeneratorError> {
        SeededPipeline::lod_grid(&*self.vanilla, worker, x, z, width, side, approximate)
    }
    fn structure_starts(&self, worker: &mut WorkerState, pos: ChunkPos) -> Vec<Arc<super::super::structure::start::StructureStart>> {
        SeededPipeline::structure_starts(&*self.vanilla, worker, pos)
    }
    fn structure_start(
        &self,
        worker: &mut WorkerState,
        structure: &str,
        chunk: ChunkPos,
    ) -> Option<Arc<super::super::structure::start::StructureStart>> {
        SeededPipeline::structure_start(&*self.vanilla, worker, structure, chunk)
    }
    fn unsupported_features(&self) -> Vec<(String, String)> {
        SeededPipeline::unsupported_features(&*self.vanilla)
    }
    fn use_saved_start(
        &self,
        worker: &mut WorkerState,
        chunk: ChunkPos,
        structure: &str,
        pieces: &[serde_json::Value],
    ) -> Result<(), String> {
        SeededPipeline::use_saved_start(&*self.vanilla, worker, chunk, structure, pieces)
    }
    fn forget_structure_starts(&self) {
        SeededPipeline::forget_structure_starts(&*self.vanilla)
    }
    fn ring_positions(&self, worker: &mut WorkerState, set: &str) -> Option<Vec<ChunkPos>> {
        SeededPipeline::ring_positions(&*self.vanilla, worker, set)
    }
    fn spawn_position(&self) -> Result<[i32; 2], GeneratorError> {
        SeededPipeline::spawn_position(&*self.vanilla)
    }
    fn region_random(&self, center: ChunkPos) -> Box<dyn super::super::structure::legacy::PieceRandom> {
        SeededPipeline::region_random(&*self.vanilla, center)
    }
    fn locate(
        &self,
        worker: &mut WorkerState,
        names: &[String],
        from: [i32; 3],
        radius: i32,
        skip: &dyn Fn(&str, ChunkPos) -> bool,
    ) -> Option<(String, [i32; 3])> {
        SeededPipeline::locate(&*self.vanilla, worker, names, from, radius, skip)
    }
    fn set_old_world(&self, world: Arc<dyn super::super::blending::OldWorld>) {
        SeededPipeline::set_old_world(&*self.vanilla, world)
    }
    fn debug_density_line(&self, feet: [i32; 3]) -> Option<String> {
        SeededPipeline::debug_density_line(&*self.vanilla, feet)
    }
    fn find_closest_biome(&self, worker: &mut WorkerState, search: &BiomeSearch<'_>) -> Option<(String, [i32; 3])> {
        SeededPipeline::find_closest_biome(&*self.vanilla, worker, search)
    }
    fn noise_biomes(&self, worker: &mut WorkerState, quarts: &[[i32; 3]]) -> Vec<Option<String>> {
        SeededPipeline::noise_biomes(&*self.vanilla, worker, quarts)
    }
    fn jigsaw_pieces(&self, worker: &mut WorkerState, query: &JigsawQuery<'_>) -> Option<JigsawPieces> {
        SeededPipeline::jigsaw_pieces(&*self.vanilla, worker, query)
    }
}
