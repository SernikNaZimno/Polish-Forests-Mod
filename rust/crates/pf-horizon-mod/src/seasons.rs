//! The seasons in the window (Java `client.ClientSeasonPhase` and `ClientGroundPlants`; the curves are
//! `place::season`): the leaves of the mod's species follow their colour curves through the year of the built-in
//! calendar, each leaf block by its species, its phase and its dry leaves, over the raw foliage colour of the biomes
//! around it; the bilberry and the bracken follow theirs over the raw grass colour. The biomes keep their colours.
//!
//! The tints are block tint sources, asked by the mesher on its workers. The game meshes a section again only when
//! a biome colour changed, so the window's tick asks it to take the biome colours again when the colour step of the
//! season changes (36 a year) and when a world opens, and [`biome_colors`] then marks the step in the dry foliage
//! colour of the mod's biomes (`colors::dry_foliage_marked`: a change nobody sees).
//!
//! What the game's API does not give, and so is not here: a model by position and season. A leafless crown keeps
//! its leaves model in the winter colour of its curve (Java shows bare twigs), the rowan shows no fruit clusters,
//! the herbs keep one model all year, and the lily of the valley keeps vanilla's.

use crate::pf_core::habitat::Species;
use crate::place::blocks_behavior::leaves::leaves_id;
use crate::place::season::calendar::{self, SeasonState, SubSeason};
use crate::place::season::colors;
use crate::place::season::foliage;
use crate::place::season::ground::{GroundPlant, Kind};
use crate::place::trees::has_leaves;
use crate::running;
use mod_api::{
    BiomeColorResolver, BiomeColorsEvent, BlockAndTintGetter, BlockMetadata, BlockState, BlockTintSource, ClientHost, ColorResolver,
    RegisterBlockTintSourcesEvent, RegisterColorResolversEvent, ResolverBiome, TintLayer, VanillaTint,
};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, OnceLock};

/// No colour step is shown (no world is open in the window).
const NONE: i64 = i64::MIN;
/// The mark of the biome colours while no step is shown: no step of the year.
const NO_STEP: i32 = 63;
/// Full alpha and white: a tint that changes nothing (`BlockTintSources.constant(-1)`).
const WHITE: u32 = 0xFFFF_FFFF;

/// The colour step the terrain was last built with.
static SHOWN: AtomicI64 = AtomicI64::new(NONE);
/// Flips each time a world opens in the window: with it the mark of the biome colours differs from the one the
/// world before closed with, whatever the two steps.
static TURN: AtomicBool = AtomicBool::new(false);
/// The colour resolvers of the mod (Java `RAW_FOLIAGE`, `RAW_GRASS`), once the game has taken them.
static RAW_FOLIAGE: OnceLock<ColorResolver> = OnceLock::new();
static RAW_GRASS: OnceLock<ColorResolver> = OnceLock::new();

/// The time of day counter of the window's world, `None` outside one.
fn day_time(host: &dyn ClientHost) -> Option<i64> {
    host.local_player()?;
    host.level(host.dimension())?.day_time(host)
}

/// The curve step the tints use: the step shown; the summer's before the first tick of a world (the tick then has
/// the meshes built again).
fn curve_step() -> i32 {
    match SHOWN.load(Ordering::Relaxed) {
        NONE => calendar::first_step(SubSeason::MID_SUMMER) + 1,
        step => step as i32,
    }
}

/// `biome_colors`: the mark of the step shown in the dry foliage of a biome of the mod.
pub fn biome_colors(event: &mut BiomeColorsEvent<'_>) {
    if !event.biome.starts_with("polishforests:") {
        return;
    }
    let step = match SHOWN.load(Ordering::Relaxed) {
        NONE => NO_STEP,
        step => step as i32,
    };
    event.colors.dry_foliage = colors::dry_foliage_marked(event.colors.dry_foliage, step, TURN.load(Ordering::Relaxed));
}

/// The window's tick: asks the game to take the biome colours again when the colour step changed.
///
/// In game: `client_tick_post` also runs on the title screen (no local player there); `refresh_biome_colors` asks
/// `biome_colors` for the mod's biomes and, as their dry foliage differs, meshes every loaded section again, which
/// asks the block tint sources again.
pub fn client_tick(host: &mut dyn ClientHost) {
    let Some(day_time) = day_time(host) else {
        SHOWN.store(NONE, Ordering::Relaxed);
        return;
    };
    running::set_client_day_time(day_time);
    let step = i64::from(SeasonState::built_in(day_time).curve_step());
    let shown = SHOWN.swap(step, Ordering::Relaxed);
    if shown != step {
        if shown == NONE {
            TURN.fetch_xor(true, Ordering::Relaxed);
        }
        host.refresh_biome_colors();
    }
}

// --------------------------------------------------------------------------------------------- the colour resolvers

/// Java `ClientSeasonPhase.RAW_FOLIAGE`: the foliage colour of the biome, which no season changes.
struct RawFoliage;

impl BiomeColorResolver for RawFoliage {
    fn color(&self, biome: &str, info: &ResolverBiome, _: f64, _: f64) -> u32 {
        colors::raw_foliage_of(biome, info.colors.foliage)
    }
}

/// Java `ClientGroundPlants.RAW_GRASS`: the grass colour of the biome.
struct RawGrass;

impl BiomeColorResolver for RawGrass {
    fn color(&self, biome: &str, info: &ResolverBiome, _: f64, _: f64) -> u32 {
        colors::raw_grass_of(biome, info.colors.grass)
    }
}

/// `register_color_resolvers`: the raw foliage and grass colours, blended by the game over the biomes around a
/// block as it blends its own.
pub fn register_resolvers(event: &mut RegisterColorResolversEvent<'_>) {
    let _ = RAW_FOLIAGE.set(event.resolvers.register(Arc::new(RawFoliage)));
    let _ = RAW_GRASS.set(event.resolvers.register(Arc::new(RawGrass)));
}

/// The blended raw foliage colour at a block, RGB.
fn raw_foliage(level: &dyn BlockAndTintGetter, pos: [i32; 3]) -> u32 {
    level.block_tint(pos, RAW_FOLIAGE.get().copied().unwrap_or(ColorResolver::Foliage)) & 0x00FF_FFFF
}

/// The blended raw grass colour at a block, RGB.
fn raw_grass(level: &dyn BlockAndTintGetter, pos: [i32; 3]) -> u32 {
    level.block_tint(pos, RAW_GRASS.get().copied().unwrap_or(ColorResolver::Grass)) & 0x00FF_FFFF
}

// ------------------------------------------------------------------------------------------------------ the tints

fn property<'a>(state: &BlockState, metadata: &'a dyn BlockMetadata, name: &str) -> Option<&'a str> {
    state.property(metadata, name).ok().flatten()
}

/// The `phase` (0-3) and the `marcescent` property of a leaf block.
fn leaf(state: &BlockState, metadata: &dyn BlockMetadata) -> (i32, bool) {
    let phase = property(state, metadata, "phase").and_then(|phase| phase.parse().ok()).unwrap_or(0);
    (phase, property(state, metadata, "marcescent") == Some("true"))
}

/// Java `ClientSeasonPhase.SpeciesTint` (tint index 0 of a species' leaves): its curve at the step shown.
struct SpeciesTint(Species);

impl BlockTintSource for SpeciesTint {
    fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32 {
        let (phase, marcescent) = leaf(state, metadata);
        colors::leaf_item_tint(self.0, curve_step(), phase, marcescent).unwrap_or(0xFF00_0000 | foliage::DEFAULT_FOLIAGE)
    }

    fn color_in_world(&self, state: &BlockState, metadata: &dyn BlockMetadata, level: &dyn BlockAndTintGetter, pos: [i32; 3]) -> u32 {
        let (phase, marcescent) = leaf(state, metadata);
        // A conifer's curve does not read the biome colour.
        let raw = if foliage::conifer(self.0) { 0 } else { raw_foliage(level, pos) };
        colors::leaf_tint(self.0, curve_step(), phase, marcescent, raw).unwrap_or(0xFF00_0000 | raw)
    }

    fn relevant_properties(&self) -> Vec<String> {
        vec!["phase".to_string(), "marcescent".to_string()]
    }
}

/// Java `ClientSeasonPhase.TwigTint` (tint index 1: the bare twigs of a species, the same all year).
struct TwigTint(Species);

impl BlockTintSource for TwigTint {
    fn color(&self, _: &BlockState, _: &dyn BlockMetadata) -> u32 {
        colors::twig_tint(self.0, None).unwrap_or(WHITE)
    }

    fn color_in_world(&self, _: &BlockState, _: &dyn BlockMetadata, level: &dyn BlockAndTintGetter, pos: [i32; 3]) -> u32 {
        colors::twig_tint(self.0, Some(raw_foliage(level, pos))).unwrap_or(WHITE)
    }
}

/// Java `ClientGroundPlants.SeasonalGrass`: the bilberry's and the bracken's green through the year, over the raw
/// grass colour. The bracken takes both halves from its lower block.
struct SeasonalGrass(GroundPlant);

impl BlockTintSource for SeasonalGrass {
    fn color(&self, _: &BlockState, _: &dyn BlockMetadata) -> u32 {
        colors::ground_tint(self.0, curve_step(), 0, 0, None).unwrap_or(WHITE)
    }

    fn color_in_world(&self, state: &BlockState, metadata: &dyn BlockMetadata, level: &dyn BlockAndTintGetter, pos: [i32; 3]) -> u32 {
        let upper = self.0.kind() == Kind::TALL && property(state, metadata, "half") == Some("upper");
        let at = if upper { [pos[0], pos[1] - 1, pos[2]] } else { pos };
        colors::ground_tint(self.0, curve_step(), at[0], at[2], Some(raw_grass(level, at))).unwrap_or(WHITE)
    }

    fn relevant_properties(&self) -> Vec<String> {
        if self.0.kind() == Kind::TALL { vec!["half".to_string()] } else { Vec::new() }
    }
}

fn source(tint: impl BlockTintSource) -> TintLayer {
    TintLayer::Source(Arc::new(tint))
}

/// `register_block_tint_sources`: the tints of the leaves and of the ground plants, as Java registers them.
///
/// In game: a registration replaces the tint the block's declaration gave it; a leaf block's `phase` and
/// `marcescent` read as `0`-`3` and `true`/`false`; `block_tint` with a resolver of the mod gives its colours
/// blended over the biome blend radius.
pub fn register_tints(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    for species in Species::ALL.iter().copied().filter(|species| has_leaves(*species)) {
        event.sources.register(vec![source(SpeciesTint(species)), source(TwigTint(species))], vec![leaves_id(species)]);
    }
    for plant in GroundPlant::ALL {
        let layers = match plant.kind() {
            Kind::BERRY_SHRUB | Kind::TALL => vec![source(SeasonalGrass(plant))],
            // The flowers keep the colours of their texture, the stems take the grass colour.
            Kind::SEASONAL => vec![VanillaTint::Constant(WHITE).into(), VanillaTint::Grass.into()],
            // The hop's vine model has tint index 0 and keeps the colours of its texture.
            Kind::CLIMBER => vec![VanillaTint::Constant(WHITE).into()],
            Kind::COVER | Kind::HERB | Kind::TALL_HERB => continue,
        };
        event.sources.register(layers, vec![format!("polishforests:{}", plant.id())]);
    }
}
