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
//! The bare twigs of a leafless crown (Java `ClientSeasonModels`, which swaps the model): whether a leaf block is
//! leafless follows from its species, its phase and its dry leaves, so from its state. The mod hides those states
//! from the mesher (`block_render_visibility`, asked again when the colour step changes) and adds the twig cube of
//! each such block to its section's mesh (`add_section_geometry`; the cube is `place::season::twigs`).
//!
//! The falling leaves by the season are `crate::leaf_fall`, run from the tick here.
//!
//! The fruit clusters of the rowan (Java's overlay model on the bearing leaf blocks) are section geometry too: the
//! overlay cube of `place::season::twigs::overlay` over the leaf blocks that bear fruit (`place::season::fruit`).
//!
//! What the game's API does not give, and so is not here: a model by position and season. The herbs keep one model
//! all year (their phases are drawn per position), the lily of the valley keeps vanilla's, and vanilla's leaves
//! keep their leaves.

use crate::pf_core::habitat::Species;
use crate::parts;
use crate::place::blocks_behavior::leaves::{leaves_id, leaves_species};
use crate::place::season::calendar::{self, SeasonState, SubSeason};
use crate::place::season::colors;
use crate::place::season::foliage;
use crate::place::season::fruit::{self, FruitLook};
use crate::place::season::ground::{GroundPlant, Kind};
use crate::place::season::twigs;
use crate::place::trees::has_leaves;
use crate::running;
use mod_api::{
    AddSectionGeometryEvent, BiomeColorResolver, BiomeColorsEvent, BlockAndTintGetter, BlockKey, BlockMetadata,
    BlockRenderVisibilityEvent, BlockState, BlockTintSource, ClientHost, ColorResolver, Direction, LightLayer,
    RegisterBlockTintSourcesEvent,
    RegisterColorResolversEvent, ResolverBiome, SectionGeometry, SectionGeometryContext, SectionQuad, TintLayer, VanillaTint,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, OnceLock, RwLock};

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

/// The window's tick: when the colour step changed, asks the game to take the biome colours again and to ask
/// again which leaf states are hidden.
///
/// In game: `client_tick_post` also runs on the title screen (no local player there); `refresh_biome_colors` asks
/// `biome_colors` for the mod's biomes and, as their dry foliage differs, meshes every loaded section again, which
/// asks the block tint sources and the twigs again.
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
        host.refresh_render_visibility();
    }
    crate::leaf_fall::client_tick(host, step as i32);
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

// ------------------------------------------------------------------------------------------------- the bare twigs

/// The twigs a hidden leaf state is drawn as.
struct Bare {
    species: Species,
    /// The block atlas sprite of the twigs.
    sprite: String,
}

/// What the mesher has been told about the leaf blocks.
#[derive(Default)]
struct Leaves {
    /// The species of each block asked about, `None` for a block without twigs (every block that is no leaf block
    /// of a broadleaf species).
    blocks: HashMap<BlockKey, Option<Species>>,
    /// The leaf states hidden at the step shown.
    bare: HashMap<BlockState, Bare>,
    /// The leaf states of the species that bear fruit (the rowan), by species and phase.
    fruiting: HashMap<BlockState, (Species, i32)>,
}

static LEAVES: RwLock<Option<Leaves>> = RwLock::new(None);

/// The species whose twigs a block shows when it is leafless.
fn twig_species(host: &dyn ClientHost, state: BlockState) -> Option<Species> {
    let known = LEAVES.read().ok().and_then(|leaves| leaves.as_ref()?.blocks.get(&state.block()).copied());
    if let Some(species) = known {
        return species;
    }
    let name = parts::name_of(state, |state| host.block_state_string(state));
    let species = name.and_then(|name| leaves_species(&name.name)).filter(|species| twigs::has_twigs(*species));
    if let Ok(mut leaves) = LEAVES.write() {
        leaves.get_or_insert_with(Leaves::default).blocks.insert(state.block(), species);
    }
    species
}

/// `block_render_visibility` of a block of the mod: a leaf state in its leafless window is hidden, and kept for
/// the twigs drawn in its place.
///
/// In game: the game asks for every state of the mod's blocks when a world is joined and at each
/// `refresh_render_visibility`; a hidden leaf block lets its neighbours draw their faces towards it.
pub fn render_visibility(host: &dyn ClientHost, event: &mut BlockRenderVisibilityEvent) {
    let Some(species) = twig_species(host, event.state) else {
        return;
    };
    let Some(name) = parts::name_of(event.state, |state| host.block_state_string(state)) else {
        return;
    };
    let phase = name.property("phase").and_then(|phase| phase.parse().ok()).unwrap_or(0);
    let marcescent = name.property("marcescent") == Some("true");
    let bare = foliage::leafless(species, curve_step(), phase, marcescent);
    let fruiting = fruit::fruiting(species);
    let (was, known) = LEAVES.read().ok().map_or((false, false), |leaves| {
        leaves.as_ref().map_or((false, false), |leaves| {
            (leaves.bare.contains_key(&event.state), leaves.fruiting.contains_key(&event.state))
        })
    });
    if bare != was || fruiting != known {
        if let Ok(mut leaves) = LEAVES.write() {
            let leaves = leaves.get_or_insert_with(Leaves::default);
            if fruiting {
                leaves.fruiting.insert(event.state, (species, phase));
            }
            match twigs::sprite(species).filter(|_| bare) {
                Some(sprite) => leaves.bare.insert(event.state, Bare { species, sprite }),
                None => leaves.bare.remove(&event.state),
            };
        }
    }
    if bare {
        event.hidden = true;
    }
}

/// The light of a face: that of the block it looks at.
fn face_light(level: &dyn BlockAndTintGetter, pos: [i32; 3], toward: [i32; 3]) -> [u8; 2] {
    let at = [pos[0] + toward[0], pos[1] + toward[1], pos[2] + toward[2]];
    [LightLayer::Sky, LightLayer::Block].map(|layer| level.brightness(layer, at).clamp(0, 15) as u8)
}

fn direction(toward: [i32; 3]) -> Direction {
    match toward {
        [0, -1, 0] => Direction::Down,
        [0, 1, 0] => Direction::Up,
        [0, 0, -1] => Direction::North,
        [0, 0, 1] => Direction::South,
        [-1, 0, 0] => Direction::West,
        _ => Direction::East,
    }
}

/// The fruit clusters over the bearing leaf blocks of a section and of the blocks next to it (the overlay stands
/// out of its block, `twigs::overlay`), as Java's `template_fruit_overlay` draws them: cut out, untinted, shaded
/// by the side they face.
fn add_fruit(origin: [i32; 3], context: &mut dyn SectionGeometryContext, fruiting: &HashMap<BlockState, (Species, i32)>) {
    let step = curve_step();
    if !fruiting.values().any(|(species, _)| fruit::in_season(*species, step)) {
        return;
    }
    let mut sprites: HashMap<(Species, FruitLook), String> = HashMap::new();
    let mut last: Option<(BlockState, Option<(Species, i32)>)> = None;
    for y in -1..=16 {
        for z in -1..=16 {
            for x in -1..=16 {
                // A block across an edge or a corner of the section has no face in it.
                if [x, y, z].iter().filter(|v| !(0..16).contains(*v)).count() > 1 {
                    continue;
                }
                let pos = [origin[0] + x, origin[1] + y, origin[2] + z];
                let level = context.level();
                let state = level.block_state(pos);
                let found = match last {
                    Some((before, found)) if before == state => found,
                    _ => {
                        let found = fruiting.get(&state).copied();
                        last = Some((state, found));
                        found
                    }
                };
                let Some((species, phase)) = found else {
                    continue;
                };
                let look = fruit::look(species, step, phase, pos[0], pos[1], pos[2]);
                if look == FruitLook::NONE {
                    continue;
                }
                let quads: Vec<SectionQuad> = twigs::overlay([x, y, z])
                    .map(|face| {
                        let shade = (level.shade(direction(face.toward)).clamp(0.0, 1.0) * 255.0) as u32;
                        let color = 0xFF00_0000 | shade << 16 | shade << 8 | shade;
                        let light = face_light(level, pos, face.toward);
                        SectionQuad { positions: face.corners, uvs: face.uvs, color, light, translucent: false }
                    })
                    .collect();
                let Some(sprite) = fruit::sprite(species, look) else {
                    continue;
                };
                let sprite = sprites.entry((species, look)).or_insert(sprite);
                for quad in quads {
                    if !context.add(sprite, quad) {
                        return;
                    }
                }
            }
        }
    }
}

/// The twig cubes of the hidden leaf blocks of a section, as Java's `template_twigs` draws them: unshaded, cut
/// out, in the twig colour of the species over the raw foliage colour, each face lit by the block it looks at.
/// And the fruit clusters ([`add_fruit`]).
struct Twigs;

impl SectionGeometry for Twigs {
    fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext) {
        let Ok(leaves) = LEAVES.read() else {
            return;
        };
        let Some(leaves) = leaves.as_ref() else {
            return;
        };
        if !leaves.fruiting.is_empty() {
            add_fruit(origin, context, &leaves.fruiting);
        }
        let Some(bare) = Some(&leaves.bare).filter(|bare| !bare.is_empty()) else {
            return;
        };
        // Most blocks of a section repeat the state before them.
        let mut last: Option<(BlockState, Option<&Bare>)> = None;
        for y in 0..16 {
            for z in 0..16 {
                for x in 0..16 {
                    let pos = [origin[0] + x, origin[1] + y, origin[2] + z];
                    let level = context.level();
                    let state = level.block_state(pos);
                    let found = match last {
                        Some((before, found)) if before == state => found,
                        _ => {
                            let found = bare.get(&state);
                            last = Some((state, found));
                            found
                        }
                    };
                    let Some(twig) = found else {
                        continue;
                    };
                    let color = colors::twig_tint(twig.species, Some(raw_foliage(level, pos))).unwrap_or(WHITE);
                    let faces = twigs::cube([x, y, z], twigs::turn(pos));
                    let lights = faces.map(|face| face_light(level, pos, face.toward));
                    for (face, light) in faces.iter().zip(lights) {
                        let quad = SectionQuad { positions: face.corners, uvs: face.uvs, color, light, translucent: false };
                        // Refused (a budget, a sprite the atlas lacks): the game draws none of the mod's quads here.
                        if !context.add(&twig.sprite, quad) {
                            return;
                        }
                    }
                }
            }
        }
    }
}

/// `add_section_geometry`: the twigs of the leafless crowns and the fruit clusters of the rowan.
///
/// In game: the block atlas holds the twig and fruit textures (`textures/block/<species>_twigs.png`,
/// `rowan_fruit.png`, `rowan_fruit_unripe.png`, which no block model of the packed mod names); a face of a section
/// quad is lit as a block face with that light is; a quad a tenth of a pixel in front of a leaf face does not
/// flicker against it.
pub fn register_twigs(event: &mut AddSectionGeometryEvent<'_>) {
    event.renderers.register(Arc::new(Twigs));
}
