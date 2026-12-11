//! The vanilla caves under the "Poland" terrain (Java `worldgen/cave/PolandCaves` and `CaveDensity`, step J1, user
//! decision CP-C.4; docs/rust-horizon/02-adapter.md section 17) on Horizon's density functions, aquifer and carvers.
//!
//! The cave density is the vanilla final density of 26.3 (`NoiseRouterData.underground`, `entrances`, `noodle`,
//! `postProcess`, the bottom slide and the beardifier, by id from the world's registries) with the vanilla terrain depth
//! replaced by the depth below the top of the model column, as Java builds it. Horizon's density graph only reads JSON
//! and its three world fields, so the per-column inputs ride on the two blending fields, which a "Poland" world never
//! uses (it has no old chunks to blend): `minecraft:blend_offset` carries the column top and `minecraft:blend_alpha`
//! the karst of the Tatra limestone (0-1, the field's range). The tree is composed as 26.3 JSON (the forms checked against
//! the 26.3 bytecode: `postProcess` multiplies by 0.64 inside the interpolation, `yLimitedInterpolatable` is a range
//! choice on Y inside it, `remap` is `x · scale + offset`), and the vanilla `entrances` is decoded from the world's own
//! definition with its big-entrance gradient by Y (−10..30, 0.3..0) replaced by the gradient by depth.
//!
//! The aquifer is vanilla's with the preliminary surface level and the deep-dark exclusion computed from the model
//! columns (samplers of this module); the carvers are `minecraft:cave`, `cave_extra_underground` and `canyon` of a
//! vanilla plains biome (Java's explicit list, seeded by its index), applied as Java applies them (never above the plan
//! top or the water guard).

use super::hw::registry::{BlockRegistry, BlockStateId};
use super::hw::worldgen::anchor::WorldGenerationContext;
use super::hw::worldgen::aquifer::{
    AquiferConfig, AquiferField, AquiferSamplers, GlobalFluidPicker, NoiseBasedAquifer, RegistryAquiferBlockStates,
};
use super::hw::worldgen::carver::{WorldCarver, generate_carving_mask};
use super::hw::worldgen::density::DensityRegistry;
use super::hw::worldgen::terrain::TerrainAquifer;
use super::place::caves::{self as pc, CaveCarving, ChunkInputs, Relief};
use super::place::world::{ChunkPlan, PolandWorld};
use horizon_core::density::graph::DensityCompiler;
use horizon_core::density::{DensitySampler, SampleError, SamplerContext, WorldField, WorldFields};
use horizon_core::noise::DensityVolume;
use super::hw::worldgen::biome::BiomeId;
use super::hw::worldgen::biome_chunk::BiomeChunk;
use horizon_core::biome::{BiomeZoom, obfuscate_seed};
use horizon_core::position::{BlockPos, ChunkPos};
use horizon_core::random::{PositionalRandom, RandomSource, XoroshiroPositionalRandom, XoroshiroRandom};
use pf_core::landscape::ColumnSample;
use pf_core::surface::Material;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// The vanilla density registry ids the caves read.
pub const ENTRANCES: &str = "minecraft:overworld/caves/entrances";
pub const SPAGHETTI_2D: &str = "minecraft:overworld/caves/spaghetti_2d";
pub const SPAGHETTI_ROUGHNESS: &str = "minecraft:overworld/caves/spaghetti_roughness_function";
pub const PILLARS: &str = "minecraft:overworld/caves/pillars";
pub const EROSION: &str = "minecraft:overworld/erosion";
/// Our copy of `ENTRANCES` with the big-entrance gradient by depth.
pub const OWN_ENTRANCES: &str = "polishforests:caves/entrances";
/// The vanilla plains biome, whose carvers are the vanilla default list (cave, cave_extra_underground, canyon).
pub const CARVER_BIOME: &str = "minecraft:plains";
/// `NoiseRouterData.SURFACE_DENSITY_THRESHOLD`.
const SURFACE_DENSITY_THRESHOLD: f32 = 1.5625;

fn n(v: f32) -> Value {
    json!(v as f64)
}

fn add(left: Value, right: Value) -> Value {
    json!({ "type": "minecraft:add", "left": left, "right": right })
}

fn mul(left: Value, right: Value) -> Value {
    json!({ "type": "minecraft:mul", "left": left, "right": right })
}

fn min(left: Value, right: Value) -> Value {
    json!({ "type": "minecraft:min", "left": left, "right": right })
}

fn max(left: Value, right: Value) -> Value {
    json!({ "type": "minecraft:max", "left": left, "right": right })
}

fn clamp(input: Value, lo: f32, hi: f32) -> Value {
    json!({ "type": "minecraft:clamp", "input": input, "min": n(lo), "max": n(hi) })
}

fn range_choice(input: Value, lo: f32, hi: f32, inside: Value, outside: Value) -> Value {
    json!({ "type": "minecraft:range_choice", "input": input, "min_inclusive": n(lo), "max_exclusive": n(hi),
        "when_in_range": inside, "when_out_of_range": outside })
}

fn y_gradient(from: i32, to: i32, low: f32, high: f32) -> Value {
    json!({ "type": "minecraft:gradient", "axis": "y", "from_coordinate": from, "to_coordinate": to,
        "from_value": n(low), "to_value": n(high) })
}

fn noise(name: &str, xz: f64, y: f64) -> Value {
    json!({ "type": "minecraft:noise", "noise": name, "xz_scale": xz, "y_scale": y })
}

fn interpolated(input: Value, xz: i32, y: i32) -> Value {
    json!({ "type": "minecraft:interpolated", "input": input, "cell_size_xz": xz, "cell_size_y": y })
}

/// `DensityFunctions.remap` (26.3): `x · scale (+ offset)`, in floats.
fn remap(input: Value, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> Value {
    let scale = (to_max - to_min) / (from_max - from_min);
    let offset = to_min - from_min * scale;
    let scaled = mul(input, n(scale));
    if offset == 0.0 { scaled } else { add(scaled, n(offset)) }
}

/// `DensityFunctions.clampedMap`.
fn clamped_map(input: Value, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> Value {
    remap(clamp(input, from_min, from_max), from_min, from_max, to_min, to_max)
}

/// `DensityFunctions.mappedNoise`: the noise remapped from −1..1.
fn mapped_noise(name: &str, xz: f64, y: f64, from: f32, to: f32) -> Value {
    remap(noise(name, xz, y), -1.0, 1.0, from, to)
}

/// The vanilla `Y` function (`yClampedGradient(-4064, 4062, -4064, 4062)`).
fn y() -> Value {
    y_gradient(-4064, 4062, -4064.0, 4062.0)
}

/// `ColumnField.DEPTH`: `SLOPE_PER_BLOCK · (top + 1 − y)` with the column top in `blend_offset`.
pub fn depth() -> Value {
    let below = json!({ "type": "minecraft:sub", "left": add(json!({ "type": "minecraft:blend_offset" }), n(1.0)), "right": y() });
    mul(below, n(pc::SLOPE_PER_BLOCK))
}

/// `NoiseRouterData.yLimitedInterpolatable` (26.3).
fn y_limited(input: Value, min_y: i32, max_y: i32, outside: f32, xz: i32, cell_y: i32) -> Value {
    interpolated(range_choice(y(), min_y as f32, (max_y + 1) as f32, input, n(outside)), xz, cell_y)
}

/// `NoiseRouterData.underground` (26.3) over the sloped cheese `sloped`.
fn underground(entrances: &str, sloped: Value) -> Value {
    let layer = mul(json!({ "type": "minecraft:square", "input": noise("minecraft:cave_layer", 1.0, 8.0) }), n(4.0));
    let cheese = add(
        clamp(add(noise("minecraft:cave_cheese", 1.0, 0.6666666666666666), n(0.27)), -1.0, 1.0),
        clamp(add(mul(sloped, n(-0.64)), n(1.5)), 0.0, 0.5),
    );
    let caves = min(min(add(layer, cheese), json!(entrances)), add(json!(SPAGHETTI_2D), json!(SPAGHETTI_ROUGHNESS)));
    let pillars = range_choice(json!(PILLARS), -1_000_000.0, 0.03, n(-1_000_000.0), json!(PILLARS));
    max(caves, pillars)
}

/// `CaveDensity.noodle`: the vanilla noodle caves between `min_y` and `max_y`.
fn noodle(min_y: i32, max_y: i32) -> Value {
    let toggle = y_limited(noise("minecraft:noodle", 1.0, 1.0), min_y, max_y, -1.0, 4, 8);
    let thickness = y_limited(mapped_noise("minecraft:noodle_thickness", 1.0, 1.0, -0.05, -0.1), min_y, max_y, 0.0, 4, 8);
    let ridge = 2.6666666666666665;
    let a = y_limited(noise("minecraft:noodle_ridge_a", ridge, ridge), min_y, max_y, 0.0, 4, 8);
    let b = y_limited(noise("minecraft:noodle_ridge_b", ridge, ridge), min_y, max_y, 0.0, 4, 8);
    let ridged = mul(max(json!({ "type": "minecraft:abs", "input": a }), json!({ "type": "minecraft:abs", "input": b })), n(1.5));
    range_choice(toggle, -1_000_000.0, 0.0, n(64.0), add(thickness, ridged))
}

/// `CaveDensity.belowSurface`'s replacement for the gradient of the big entrances: by the depth below the surface.
fn entrance_gradient_by_depth() -> Value {
    let s = pc::SLOPE_PER_BLOCK;
    clamped_map(depth(), (pc::VANILLA_SURFACE_Y - 30) as f32 * s, (pc::VANILLA_SURFACE_Y + 10) as f32 * s, 0.0, 0.3)
}

fn is_big_entrance_gradient(v: &Value) -> bool {
    let num = |k: &str| v.get(k).and_then(Value::as_f64);
    v.get("type").and_then(Value::as_str) == Some("minecraft:gradient")
        && v.get("axis").and_then(Value::as_str) == Some("y")
        && num("from_coordinate") == Some(-10.0)
        && num("to_coordinate") == Some(30.0)
        && num("from_value").is_some_and(|f| (f - 0.3).abs() < 1e-6)
        && num("to_value") == Some(0.0)
}

/// Replaces every big-entrance gradient in a definition; the number replaced.
fn replace_gradient(v: &mut Value, with: &Value) -> usize {
    if is_big_entrance_gradient(v) {
        *v = with.clone();
        return 1;
    }
    match v {
        Value::Object(o) => o.values_mut().map(|c| replace_gradient(c, with)).sum(),
        Value::Array(a) => a.iter_mut().map(|c| replace_gradient(c, with)).sum(),
        _ => 0,
    }
}

/// `CaveDensity.build`: the whole cave density of a world spanning `min_y..=max_y`.
pub fn cave_density(min_y: i32, max_y: i32) -> Value {
    let caves = range_choice(
        depth(),
        -1_000_000.0,
        SURFACE_DENSITY_THRESHOLD,
        mul(json!(OWN_ENTRANCES), n(5.0)),
        underground(OWN_ENTRANCES, depth()),
    );
    // NoiseRouterData.slideOverworld's bottom slide: solid toward the bottom 24 blocks.
    let slid = json!({ "type": "minecraft:lerp", "alpha": y_gradient(min_y, min_y + 24, 0.0, 1.0), "first": n(0.1171875), "second": caves });
    // postProcess(slid, 4, 8) (26.3): interpolated(blend_density(f) · 0.64).squeeze().
    let post = json!({ "type": "minecraft:squeeze", "input":
        interpolated(mul(json!({ "type": "minecraft:blend_density", "input": slid }), n(0.64)), 4, 8) });
    let vanilla = add(min(post, noodle(min_y + pc::NOODLE_ABOVE_BOTTOM, max_y)), json!({ "type": "minecraft:beardifier" }));
    let s = pc::SLOPE_PER_BLOCK;
    let fade = clamped_map(depth(), pc::KARST_FADE_FROM as f32 * s, pc::KARST_FADE_TO as f32 * s, 0.0, 1.0);
    add(vanilla, mul(mul(json!({ "type": "minecraft:blend_alpha" }), fade), n(-pc::KARST_STRENGTH)))
}

/// What a column sampler of the cave density returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    /// Y of the top block of the model column (`ColumnField.LEVEL` and the column top of `DEPTH`).
    Top,
    /// `ColumnField.KARST`.
    Karst,
    /// `ColumnField.BIOME_DEPTH`'s level: the smoothed top plus the relief.
    Level,
}

/// A per-column input of the caves, memoized per chunk (a pure function of the model column).
struct ColumnSampler {
    world: Arc<PolandWorld>,
    field: Field,
    relief: Option<Arc<Relief>>,
    min_y: i32,
    max_y: i32,
    memo: Mutex<HashMap<(i32, i32), f32>>,
}

impl std::fmt::Debug for ColumnSampler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColumnSampler").field("field", &self.field).finish_non_exhaustive()
    }
}

impl ColumnSampler {
    fn new(world: &Arc<PolandWorld>, field: Field, relief: Option<Arc<Relief>>, min_y: i32, max_y: i32) -> Self {
        ColumnSampler { world: world.clone(), field, relief, min_y, max_y, memo: Mutex::new(HashMap::new()) }
    }

    fn compute(&self, x: i32, z: i32) -> f32 {
        let mut columns = pc::Columns::new(&self.world, None, self.min_y, self.max_y);
        match self.field {
            Field::Top => columns.top(x, z) as f32,
            Field::Karst => columns.karst(x, z),
            Field::Level => {
                let relief = self.relief.as_ref().expect("the level has a relief");
                relief.level(&mut |x, z| columns.top(x, z), x, z)
            }
        }
    }

    fn column(&self, x: i32, z: i32) -> f32 {
        if let Some(v) = self.memo.lock().expect("the memo").get(&(x, z)) {
            return *v;
        }
        let v = self.compute(x, z);
        self.memo.lock().expect("the memo").insert((x, z), v);
        v
    }
}

impl DensitySampler for ColumnSampler {
    fn sample_value(&self, _: &mut SamplerContext, [x, _, z]: [i32; 3]) -> Result<f32, SampleError> {
        Ok(self.column(x, z))
    }
}

/// The aquifer exclusion of the deep dark (`OverworldBiomeBuilder.deepDarkRegion` with `ColumnField.BIOME_DEPTH`):
/// positive (dry) where the erosion is below −0.225 and the depth of the cave biomes above 0.9.
struct DeepDark {
    erosion: Arc<dyn DensitySampler>,
    level: ColumnSampler,
}

impl std::fmt::Debug for DeepDark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeepDark")
    }
}

impl DensitySampler for DeepDark {
    fn sample_value(&self, context: &mut SamplerContext, position: [i32; 3]) -> Result<f32, SampleError> {
        let erosion = self.erosion.sample_value(context, [position[0], 0, position[2]])?;
        let depth = pc::biome_depth(self.level.column(position[0], position[2]), position[1]);
        Ok((-0.225 - erosion).min((depth - 0.9).max(0.0)))
    }
}

/// The caves of a "Poland" world: the compiled density and aquifer roots, the carvers and the block states.
pub struct PolandCaves {
    world: Arc<PolandWorld>,
    density: Arc<dyn DensitySampler>,
    /// Barrier, floodedness, spread and lava (the vanilla roots).
    aquifer: [Arc<dyn DensitySampler>; 4],
    erosion: Arc<dyn DensitySampler>,
    carvers: Vec<Arc<WorldCarver>>,
    relief: Arc<Relief>,
    random: XoroshiroPositionalRandom,
    registry: &'static BlockRegistry,
    picker: GlobalFluidPicker,
    air: BlockStateId,
    water: BlockStateId,
    lava: BlockStateId,
    min_y: i32,
    height: i32,
    sea_level: i32,
}

impl std::fmt::Debug for PolandCaves {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PolandCaves").field("min_y", &self.min_y).field("height", &self.height).finish_non_exhaustive()
    }
}

/// The densities of the caves: the world's registry with our entrances added.
pub fn densities(vanilla: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>, String> {
    let mut densities = vanilla.clone();
    let text = vanilla.get(ENTRANCES).ok_or_else(|| format!("no density {ENTRANCES}"))?;
    let mut entrances: Value = serde_json::from_str(text).map_err(|e| format!("{ENTRANCES}: {e}"))?;
    if replace_gradient(&mut entrances, &entrance_gradient_by_depth()) == 0 {
        return Err(format!("{ENTRANCES}: no big-entrance gradient to replace"));
    }
    densities.insert(OWN_ENTRANCES.to_owned(), entrances.to_string());
    Ok(densities)
}

impl PolandCaves {
    /// `noises` and `densities`: the world's registries (Horizon's `GeneratorData`); `aquifers`: the vanilla overworld
    /// noise settings' `aquifers` object; `carvers`: the vanilla plains biome's; the level spans `min_y` and `height`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        world: Arc<PolandWorld>,
        seed: i64,
        noises: &BTreeMap<String, String>,
        densities: &BTreeMap<String, String>,
        aquifers: &Value,
        carvers: Vec<Arc<WorldCarver>>,
        registry: &'static BlockRegistry,
        min_y: i32,
        height: i32,
    ) -> Result<Self, String> {
        let max_y = min_y + height - 1;
        let densities = self::densities(densities)?;
        let mut registry_json = DensityRegistry::from_json(noises, &densities).map_err(|e| format!("cave densities: {e}"))?;
        let density = cave_density(min_y, max_y).to_string();
        let ids = registry_json.decode_functions(&[&density, &json!(EROSION).to_string()]).map_err(|e| format!("cave density: {e}"))?;
        let config = AquiferConfig::from_json(&aquifers.to_string(), &mut registry_json).map_err(|e| format!("cave aquifers: {e}"))?;
        let mut compiler = DensityCompiler::new_seeded(registry_json.into_graph(), seed, false);
        let density = compiler.get_sampler(ids[0]).map_err(|e| format!("cave density: {e}"))?;
        let erosion = compiler.get_sampler(ids[1]).map_err(|e| format!("cave erosion: {e}"))?;
        let aquifer = config.compile(&mut compiler).map_err(|e| format!("cave aquifers: {e}"))?;
        let aquifer = [AquiferField::Barrier, AquiferField::Floodedness, AquiferField::Spread, AquiferField::Lava]
            .map(|f| aquifer.get(f).clone());
        let state = |name: &str| registry.default_state(name).ok_or_else(|| format!("no block {name}"));
        let (air, water, lava) = (state("minecraft:air")?, state("minecraft:water")?, state("minecraft:lava")?);
        let sea_level = world.vertical().sea_level_y();
        let random = XoroshiroRandom::new(seed).fork_positional().from_hash_of("minecraft:aquifer").fork_positional();
        Ok(PolandCaves {
            relief: Arc::new(Relief::new(seed)),
            world,
            density,
            aquifer,
            erosion,
            carvers,
            random,
            registry,
            picker: GlobalFluidPicker::new(sea_level, water, lava, air),
            air,
            water,
            lava,
            min_y,
            height,
            sea_level,
        })
    }

    fn material(&self, state: BlockStateId) -> Option<Material> {
        if state == self.air {
            Some(Material::AIR)
        } else if state == self.water {
            Some(Material::WATER)
        } else if state == self.lava {
            Some(Material::LAVA)
        } else {
            None
        }
    }

    /// `PolandCaves.carve`: the caves of a chunk over its plan. `samples`: the chunk's model samples (x · 16 + z);
    /// `beardifier`: the structures' beard of the chunk.
    pub fn carve(
        &self,
        plan: &ChunkPlan,
        samples: &[ColumnSample],
        beardifier: Option<Arc<dyn DensitySampler>>,
    ) -> Result<CaveCarving, String> {
        let max_y = self.min_y + self.height - 1;
        let inputs = ChunkInputs::new(&self.world, plan, samples, self.min_y, max_y);
        let (min_x, min_z) = (plan.min_x(), plan.min_z());
        let top = Arc::new(ColumnSampler::new(&self.world, Field::Top, None, self.min_y, max_y));
        let karst = Arc::new(ColumnSampler::new(&self.world, Field::Karst, None, self.min_y, max_y));
        {
            let mut memo = top.memo.lock().expect("the memo");
            let mut columns = pc::Columns::new(&self.world, Some((samples, min_x, min_z)), self.min_y, max_y);
            for i in 0..256 {
                let (x, z) = (min_x + (i >> 4), min_z + (i & 15));
                memo.insert((x, z), columns.top(x, z) as f32);
            }
            let mut memo = karst.memo.lock().expect("the memo");
            for i in 0..256 {
                memo.insert((min_x + (i >> 4) as i32, min_z + (i & 15) as i32), inputs.karst[i]);
            }
        }
        let mut fields = WorldFields::default()
            .with_field(WorldField::BlendOffset, top.clone())
            .with_field(WorldField::BlendAlpha, karst);
        if let Some(beard) = beardifier {
            fields = fields.with_field(WorldField::Beardifier, beard);
        }
        let mut context = SamplerContext::cached().with_world_fields(fields);
        let level = ColumnSampler::new(&self.world, Field::Level, Some(self.relief.clone()), self.min_y, max_y);
        let exclusion: Arc<dyn DensitySampler> = Arc::new(DeepDark { erosion: self.erosion.clone(), level });
        let samplers = AquiferSamplers::new([
            self.aquifer[0].clone(),
            self.aquifer[1].clone(),
            self.aquifer[2].clone(),
            self.aquifer[3].clone(),
            exclusion,
            top,
        ]);
        let highest = inputs.highest;
        let volume = DensityVolume::new([16, highest - self.min_y + 1, 16], [min_x, self.min_y, min_z], [1; 3])
            .map_err(|e| format!("cave volume: {e}"))?;
        let blocks = RegistryAquiferBlockStates::new(self.registry).map_err(|e| format!("cave aquifer: {e}"))?;
        let mut aquifer = NoiseBasedAquifer::new(samplers, self.picker, self.random.clone(), blocks, volume, &mut context)
            .map_err(|e| format!("cave aquifer: {e}"))?;
        let mut out = CaveCarving::new(self.min_y, self.height);
        let surface = &plan.surface;
        let mut buffer = Vec::new();
        let mut y0 = self.min_y;
        while y0 <= highest {
            let h = pc::SLAB.min(highest - y0 + 1);
            let slab = DensityVolume::new([16, h, 16], [min_x, y0, min_z], [1; 3]).map_err(|e| format!("cave volume: {e}"))?;
            buffer.resize(slab.size(), 0.0);
            self.density.sample_volume(&mut context, &mut buffer, slab).map_err(|e| format!("cave density: {e}"))?;
            for z in 0..16usize {
                for x in 0..16usize {
                    let i = x << 4 | z;
                    let y_top = (y0 + h - 1).min(inputs.top[i].min(inputs.guard[i]));
                    let base = (x + z * 16) * h as usize;
                    let mut y = y_top;
                    while y >= y0 {
                        let d = buffer[base + (y - y0) as usize];
                        if d <= 0.0 && pc::carvable(surface.material(i, y)) {
                            self.put(&mut out, &mut aquifer, &mut context, &inputs, i, [min_x + x as i32, y, min_z + z as i32], d as f64)?;
                        }
                        y -= 1;
                    }
                }
            }
            y0 += pc::SLAB;
        }
        self.carvers(plan, &mut out, &inputs, &mut aquifer, &mut context)?;
        pc::finish(&mut out, surface, &inputs.top);
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    fn put(
        &self,
        out: &mut CaveCarving,
        aquifer: &mut impl TerrainAquifer,
        context: &mut SamplerContext,
        inputs: &ChunkInputs,
        i: usize,
        pos: [i32; 3],
        density: f64,
    ) -> Result<(), String> {
        let state = aquifer.compute_substance(context, pos, density).map_err(|e| format!("cave aquifer: {e}"))?;
        let m = pc::dry(state.and_then(|s| self.material(s)), inputs.dry[i], pos[1], self.sea_level);
        if let Some(m) = m {
            out.set(i, pos[1], m);
            if m != Material::AIR && aquifer.should_schedule_fluid_update() {
                out.mark(pos);
            }
        }
        Ok(())
    }

    /// `PolandCaves.carvers`: the vanilla carvers started within 8 chunks, the carved cells given the aquifer's substance
    /// at density 0.
    fn carvers(
        &self,
        plan: &ChunkPlan,
        out: &mut CaveCarving,
        inputs: &ChunkInputs,
        aquifer: &mut impl TerrainAquifer,
        context: &mut SamplerContext,
    ) -> Result<(), String> {
        let generation = WorldGenerationContext::new(self.min_y, self.height, self.sea_level);
        let mask_top = (self.min_y + self.height - 1 - 7).min(inputs.highest);
        if mask_top <= self.min_y + 1 || self.carvers.is_empty() {
            return Ok(());
        }
        let pos = ChunkPos::new(plan.chunk_x, plan.chunk_z);
        let carvers = self.carvers.as_slice();
        let mask = generate_carving_mask(self.world.seed(), pos, generation, false, |_| Ok::<_, std::convert::Infallible>(carvers))
            .map_err(|e| format!("cave carvers: {e}"))?;
        if mask.is_empty() {
            return Ok(());
        }
        let (min_x, min_z) = (plan.min_x(), plan.min_z());
        for column in mask.columns() {
            let i = (column.x << 4 | column.z) as usize;
            let y_top = column.max_y.min(mask_top).min(inputs.top[i].min(inputs.guard[i]));
            let mut y = y_top;
            while y >= column.min_y {
                if !out.carved(i, y) && pc::carvable(out.get(i, y).unwrap_or_else(|| plan.surface.material(i, y))) {
                    self.put(out, aquifer, context, inputs, i, [min_x + column.x, y, min_z + column.z], 0.0)?;
                }
                y -= 1;
            }
        }
        Ok(())
    }
}

/// `SulfurBands` (step J2): the rock of the sulfur caves, the vanilla material rule `overworld/sulfur_cave_bands`. The 3D
/// noise `minecraft:sulfur_cave_gradient` at the block gives cinnabar from -0.4 to -0.1, sulfur from 0 to 0.4 and cinnabar
/// above 0.4, in the plan's rock (stone, deepslate, andesite) where the block's biome, read through vanilla's fuzzy zoom
/// from the chunk's own quart cells, is the sulfur caves.
pub struct SulfurBands {
    noise: Arc<dyn DensitySampler>,
    sulfur: BiomeId,
    zoom: BiomeZoom,
}

/// The noise of the bands.
pub const SULFUR_NOISE: &str = "minecraft:sulfur_cave_gradient";

impl std::fmt::Debug for SulfurBands {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SulfurBands").field("sulfur", &self.sulfur).finish_non_exhaustive()
    }
}

impl SulfurBands {
    pub fn new(seed: i64, noises: &BTreeMap<String, String>, densities: &BTreeMap<String, String>, sulfur: BiomeId) -> Result<Self, String> {
        let mut registry = DensityRegistry::from_json(noises, densities).map_err(|e| format!("sulfur bands: {e}"))?;
        let noise = json!({"type": "minecraft:noise", "noise": SULFUR_NOISE, "xz_scale": 1.0, "y_scale": 1.0}).to_string();
        let ids = registry.decode_functions(&[&noise]).map_err(|e| format!("sulfur bands: {e}"))?;
        let mut compiler = DensityCompiler::new_seeded(registry.into_graph(), seed, false);
        let noise = compiler.get_sampler(ids[0]).map_err(|e| format!("sulfur bands: {e}"))?;
        Ok(SulfurBands { noise, sulfur, zoom: BiomeZoom::new(obfuscate_seed(seed)) })
    }

    /// `SulfurBands.band`: the band at the noise value `v`, or none where the rock stays.
    pub fn band(v: f64) -> Option<Material> {
        if (-0.4..=-0.1).contains(&v) {
            Some(Material::CINNABAR)
        } else if (0.0..=0.4).contains(&v) {
            Some(Material::SULFUR)
        } else if v >= 0.4 {
            Some(Material::CINNABAR)
        } else {
            None
        }
    }

    /// `SulfurBands.rock`: the rock the bands replace.
    pub fn rock(m: Material) -> bool {
        m == Material::STONE || m == Material::DEEPSLATE || m == Material::ANDESITE
    }

    /// The bands of one chunk, or none when no section holds the sulfur caves.
    pub fn chunk<'a>(&'a self, biomes: &'a BiomeChunk<BiomeId>, pos: ChunkPos, sections: usize) -> Option<SulfurChunk<'a>> {
        let has: Vec<bool> = (0..sections).map(|i| biomes.section(i).is_some_and(|s| s.contains(&self.sulfur))).collect();
        if !has.contains(&true) {
            return None;
        }
        // The fuzzy zoom reaches the quart cells next to a block, so a section next to one with sulfur may hold banded rock.
        let near = (0..sections).map(|i| has[i] || (i > 0 && has[i - 1]) || (i + 1 < sections && has[i + 1])).collect();
        Some(SulfurChunk { bands: self, biomes, near, min_qx: pos.x.wrapping_shl(2), min_qz: pos.z.wrapping_shl(2) })
    }
}

/// The bands of one chunk: which sections they may touch and the material of a block.
pub struct SulfurChunk<'a> {
    bands: &'a SulfurBands,
    biomes: &'a BiomeChunk<BiomeId>,
    near: Vec<bool>,
    min_qx: i32,
    min_qz: i32,
}

impl SulfurChunk<'_> {
    /// Whether section `index` (from the bottom of the level) may hold banded rock.
    pub fn section(&self, index: usize) -> bool {
        self.near.get(index).copied().unwrap_or(false)
    }

    /// The band at block (x, y, z) (world coordinates) in rock of the plan `m`, or none.
    pub fn material(&self, x: i32, y: i32, z: i32, m: Material) -> Option<Material> {
        if !SulfurBands::rock(m) {
            return None;
        }
        let [qx, qy, qz] = self.bands.zoom.quart_at_block(BlockPos { x, y, z });
        // Cells beyond the chunk count as the nearest cell of the chunk (Java's clamped BiomeManager).
        let quart = [qx.clamp(self.min_qx, self.min_qx + 3), qy, qz.clamp(self.min_qz, self.min_qz + 3)];
        if *self.biomes.noise_biome(quart) != self.bands.sulfur {
            return None;
        }
        let v = self.bands.noise.sample_value(&mut SamplerContext::default(), [x, y, z]).ok()?;
        SulfurBands::band(f64::from(v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entrance_gradient_is_found_and_replaced() {
        let mut v = json!({ "type": "minecraft:cache", "input": { "type": "minecraft:min",
            "left": { "type": "minecraft:add", "left": 1.0, "right": y_gradient(-10, 30, 0.3, 0.0) }, "right": 2.0 } });
        assert_eq!(replace_gradient(&mut v, &json!("x")), 1);
        assert_eq!(v["input"]["left"]["right"], json!("x"));
        assert_eq!(replace_gradient(&mut v, &json!("x")), 0);
    }

    #[test]
    fn remap_follows_the_vanilla_float_arithmetic() {
        // mappedNoise(-0.05, -0.1): scale -0.025, offset -0.075.
        let v = remap(json!("n"), -1.0, 1.0, -0.05, -0.1);
        let scale = (-0.1f32 - -0.05f32) / 2.0;
        assert_eq!(v["left"]["right"].as_f64().unwrap() as f32, scale);
        assert_eq!(v["right"].as_f64().unwrap() as f32, -0.05f32 - -1.0f32 * scale);
        assert_eq!(v["type"], "minecraft:add");
        // Offset 0: a plain product.
        assert_eq!(remap(json!("n"), 0.0, 1.0, 0.0, 0.3)["type"], "minecraft:mul");
    }
}
