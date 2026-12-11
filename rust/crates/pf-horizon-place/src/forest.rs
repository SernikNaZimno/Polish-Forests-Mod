//! The forest of a "Poland" world, built once per world (Java `PolandChunkGenerator.forestBlend` / `standMap` and
//! `TreeStandFeature.noises`): the tree palette of the `tree_stand` feature, the wide forest blend, the stand map, the
//! crown territories, the range ramp and gap noises and the candidate pattern, plus what each palette tree is.

use super::data;
use super::layers::Layer;
use super::shrubs::ShrubConfig;
use super::world::PolandWorld;
use pf_core::habitat::Species;
use pf_core::noise::Noise;
use pf_core::stand::forest_blend::ForestBlend;
use pf_core::stand::tree_stand_plan::Candidates;
use pf_core::stand::TreePalette;
use pf_core::tree::{CrownLayer, CrownTerritories, ForestStandMap, StandMap, TreeFormKind};
use std::sync::Arc;

/// `TreeStandFeature.RAMP_SALT`.
pub const RAMP_SALT: &str = "feature.tree_stand.range_ramp";
/// `TreeStandFeature.GAP_SALT`.
pub const GAP_SALT: &str = "feature.tree_stand.gaps";

/// What a placed feature of the palette is (its configured feature's type).
#[derive(Clone, Debug)]
pub enum TreeKind {
    /// `polishforests:procedural_tree` (`tree/<species>[/<form>]`).
    Procedural { species: Species, form: TreeFormKind, layer: CrownLayer },
    /// `polishforests:tree` (`FastTreeFeature`, a vanilla-shaped shrub), with the `would_survive` filter of its placed
    /// feature (`bars`: the osier's `any_of` with sand or gravel below).
    Shrub { config: Arc<ShrubConfig>, bars: bool },
    /// `polishforests:creeping_shrub`.
    Creeping { species: Species },
}

impl TreeKind {
    /// The kind of a placed feature id (`polishforests:tree/oak`, `polishforests:shrub/hazel_thin`, ...).
    pub fn of(id: &str, species: Species, shrubs: &[(String, Arc<ShrubConfig>)]) -> Result<TreeKind, String> {
        let path = id.strip_prefix("polishforests:").ok_or_else(|| format!("not a Polish Forests feature: {id}"))?;
        if let Some(rest) = path.strip_prefix("tree/") {
            let mut parts = rest.split('/');
            let name = parts.next().unwrap_or_default();
            let (form, layer) = match parts.next() {
                None if name == "rowan_understory" => (TreeFormKind::NORMAL, CrownLayer::SUBCANOPY),
                None => (TreeFormKind::NORMAL, CrownLayer::CANOPY),
                Some(f) => (TreeFormKind::from_id(f).ok_or_else(|| format!("unknown tree form {f} in {id}"))?, CrownLayer::CANOPY),
            };
            return Ok(TreeKind::Procedural { species, form, layer });
        }
        if let Some(name) = path.strip_prefix("shrub/") {
            if name == "dwarf_mountain_pine" {
                return Ok(TreeKind::Creeping { species });
            }
            let config = shrubs
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, c)| c.clone())
                .ok_or_else(|| format!("no shrub configuration {name}"))?;
            return Ok(TreeKind::Shrub { config, bars: name == "osier" || name == "osier_bar_thin" });
        }
        Err(format!("unknown tree feature {id}"))
    }
}

/// What a world's forest is built from (Java `ForestWorld`: the world seed, the scale's k, the stand map's seed and
/// managed share, the present-day stands).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForestParams {
    pub seed: i64,
    pub k: f64,
    /// The seed of the stand map: the world seed in a "Poland" world, a derived one in "Default + Polish Forests".
    pub stand_seed: i64,
    pub managed_share: f64,
    pub present_day: bool,
}

/// The forests of the mod in a world (Java `ForestWorld`): what the decoration reads besides the chunk habitats. Two
/// kinds: a "Poland" world ([`PolandWorld`]) and the world type "Default + Polish Forests"
/// (`super::vanilla_forests::VanillaForestWorld`).
pub trait ForestWorld: Send + Sync {
    fn seed(&self) -> i64;
    /// The forest objects of the world (built on first use).
    fn forest(&self) -> Result<&Forest, String>;
    /// The surface builder of the soil tops (the soil blend).
    fn soil_builder(&self) -> &pf_core::surface::SurfaceBuilder;
    /// The world's vertical scale for the larch range by elevation, or none (Java `ForestWorld.vertical`: none in the
    /// world type "Default + Polish Forests").
    fn vertical(&self) -> Option<pf_core::surface::VerticalScale>;
    /// The direction away from the sea at block column (x, z) (radians), NaN where the world has no coast model.
    fn lee_azimuth(&self, x: f64, z: f64) -> f64;
}

impl ForestWorld for PolandWorld {
    fn seed(&self) -> i64 {
        PolandWorld::seed(self)
    }
    fn forest(&self) -> Result<&Forest, String> {
        PolandWorld::forest(self)
    }
    fn soil_builder(&self) -> &pf_core::surface::SurfaceBuilder {
        self.surface_builder()
    }
    fn vertical(&self) -> Option<pf_core::surface::VerticalScale> {
        Some(PolandWorld::vertical(self))
    }
    fn lee_azimuth(&self, x: f64, z: f64) -> f64 {
        self.model().lee_azimuth(x, z)
    }
}

/// The forest objects of one world (shared by all generation threads).
pub struct Forest {
    pub seed: i64,
    pub k: f64,
    pub palette: TreePalette,
    pub kinds: Vec<TreeKind>,
    pub shrubs: Vec<(String, Arc<ShrubConfig>)>,
    pub blend: Arc<ForestBlend>,
    pub stands: Arc<ForestStandMap>,
    pub crowns: CrownTerritories,
    pub ramp: Noise,
    pub gaps: Noise,
    pub candidates: Candidates,
    /// The column layers (dead wood, understory, waterside zones, ground layer, aquatic plants), in decoration order.
    pub layers: Vec<Layer>,
}

impl std::fmt::Debug for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Forest").field("seed", &self.seed).field("k", &self.k).finish_non_exhaustive()
    }
}

impl Forest {
    pub fn new(world: &PolandWorld) -> Result<Forest, String> {
        let seed = world.seed();
        let settings = world.settings();
        let (model, classifier) = (world.model().clone(), world.classifier().clone());
        let sampler = move |x: i32, z: i32| classifier.classify(&model.sample(x as f64, z as f64), x as f64, z as f64);
        let park = world.model().has_tatra().then(|| {
            let model = world.model().clone();
            Box::new(move |x: f64, z: f64| model.tatra_park(x, z)) as Box<dyn Fn(f64, f64) -> bool + Send + Sync>
        });
        let params = ForestParams {
            seed,
            k: settings.scale.landscape().local,
            stand_seed: seed,
            managed_share: settings.managed_forest_share,
            present_day: settings.agriculture,
        };
        Forest::build(params, Box::new(sampler), park)
    }

    /// The forest of a world from its parameters, the habitat sampler of the forest blend and the Tatra park (the
    /// world type "Default + Polish Forests" has its own stand seed and sampler, `super::vanilla_forests`).
    pub fn build(
        p: ForestParams,
        sampler: Box<dyn pf_core::stand::forest_blend::Sampler>,
        park: Option<Box<dyn Fn(f64, f64) -> bool + Send + Sync>>,
    ) -> Result<Forest, String> {
        let ForestParams { seed, k, stand_seed, managed_share, present_day } = p;
        let palette = TreePalette::from_json(data::TREE_STAND)?;
        let shrubs = data::SHRUBS
            .iter()
            .map(|(n, json)| ShrubConfig::from_json(json).map(|c| (n.to_string(), Arc::new(c))).map_err(|e| format!("shrub/{n}: {e}")))
            .collect::<Result<Vec<_>, _>>()?;
        let kinds = palette
            .trees
            .iter()
            .zip(&palette.species)
            .map(|(id, &s)| TreeKind::of(id, s, &shrubs))
            .collect::<Result<Vec<_>, _>>()?;
        let blend = Arc::new(ForestBlend::new(seed, k, sampler));
        let mut map =
            ForestStandMap::with_profiles(stand_seed, k, managed_share, Box::new(blend.stand_profiles())).with_present_day(present_day);
        if let Some(park) = park {
            map = map.with_park(Some(Box::new(park)));
        }
        let stands = Arc::new(map);
        let crowns = CrownTerritories::new(seed, stands.clone() as Arc<dyn StandMap>);
        let root = Noise::new(seed);
        Ok(Forest {
            seed,
            k,
            palette,
            kinds,
            shrubs,
            blend,
            stands,
            crowns,
            ramp: root.derive(RAMP_SALT),
            gaps: root.derive(GAP_SALT),
            candidates: Candidates::new(seed),
            layers: Layer::all()?,
        })
    }

    /// The range ramp of a chunk from its O and P (`SpeciesRamp.factors` at the chunk's middle block).
    pub fn ramp(&self, oceanicity: f32, mountain_influence: f32, chunk_x: i32, chunk_z: i32) -> [f32; 4] {
        pf_core::stand::species_ramp::factors_at(
            oceanicity as f64,
            mountain_influence as f64,
            &self.ramp,
            (chunk_x.wrapping_shl(4) + 8) as f64,
            (chunk_z.wrapping_shl(4) + 8) as f64,
            self.k,
        )
    }
}
