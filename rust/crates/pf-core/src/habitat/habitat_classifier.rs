//! `HabitatClassifier` (Z1, docs/03-m2-biomy.md §3.4): a pure function of a column sample and its position, returning
//! a [`Habitat`] code. Called by the biome source, `fill()`, the vegetation dispatchers, the commands and the preview,
//! so biome, soil and vegetation cannot diverge.
//!
//! The order is the priority: water (`open_water`), Tatra rock zones (`tatra_zones`), coast (`coast`), waterside
//! zones (`waterside_zones`), mountain belts (`altitudinal_belts`), zonal sites, and in the PRESENT_DAY mode the forest
//! mask (`forest_cover`). An earlier step may set a zone without choosing a biome; a later step then chooses the biome.
//! The position is used only by noises derived from the world seed via `habitat.*`. An instance is immutable and
//! thread-safe.

use std::cell::Cell;
use std::sync::Arc;

use super::altitudinal_belts::{self, Belt};
use super::association::Association;
use super::calibration as cal;
use super::coast;
use super::fertility::Fertility;
use super::forest_cover::ForestCover;
use super::forest_site_type::ForestSiteType;
use super::habitat::Habitat;
use super::habitat_biome::HabitatBiome;
use super::land_cover::LandCover;
use super::moisture::Moisture;
use super::open_water;
use super::soil::Soil;
use super::species_ranges;
use super::tatra_zones;
use super::waterside_zones;
use super::zone::Zone;
use crate::jmath;
use crate::landscape::{noise_quantile, ColumnSample, Landform, LandscapeScale, LandscapeType, Substrate, Terrain, Waters};
use crate::noise::{self, Noise};

crate::landscape::types::java_enum!(
    /// Vegetation mode: NATURAL "natural vegetation" (the default until M8, decision M2-B), PRESENT_DAY "present-day
    /// Poland".
    Mode { NATURAL, PRESENT_DAY }
);

/// What the classifier reads from the landscape model (Java `LandscapeModel`): the PRESENT_DAY forest mask reads the
/// steepness above the channels (step S8c) and the inland dune height (round 1 of the S8c review). The NATURAL mode
/// never calls it.
pub trait ReliefSource: Send + Sync {
    /// World seed of the model (`LandscapeModel.seed()`).
    fn seed(&self) -> i64;
    /// Scale of the model (`LandscapeModel.scale()`).
    fn scale(&self) -> LandscapeScale;
    /// `LandscapeModel.channelReliefGradient(x, z)`.
    fn channel_relief_gradient(&self, x: f64, z: f64) -> f64;
    /// `LandscapeModel.inDuneField(x, z)`.
    fn in_dune_field(&self, x: f64, z: f64) -> bool;
    /// `LandscapeModel.inlandDuneHeight(x, z)`.
    fn inland_dune_height(&self, x: f64, z: f64) -> f64;
}

/// Habitat classifier of one world seed, scale and mode.
#[derive(Clone)]
pub struct HabitatClassifier {
    pub(crate) scale: LandscapeScale,
    pub(crate) mode: Mode,
    /// The scale's `local`: the "·k" distance multiplier.
    pub(crate) k: f64,
    /// The scale's channel width multiplier: W / chan is the width at 1:1 scale.
    pub(crate) chan: f64,
    pub(crate) gameplay: bool,
    /// Zone boundary jitter (wavelength 30–60 m·k).
    pub(crate) borders: Noise,
    /// Patches: floating-leaved plants, reedbed in patches, gaps in riparian forest, backswamps.
    pub(crate) patches: Noise,
    /// Mountain belt transitions (wavelength 150 m·k).
    pub(crate) belts: Noise,
    /// Variants within sites, wavelength 1.5 km·k.
    pub(crate) variants: Noise,
    /// Patches of the stunted spruces in the timberline ramp (step S8b, 40 m·k).
    pub(crate) timberline: Noise,
    /// Mosaic of dwarf pine and spruce at the timberline and of alpine grassland and dwarf pine.
    pub(crate) timberline_mosaic: Noise,
    /// Step TT3: the mosaics and patches of the Tatra belts and associations.
    pub(crate) tatra: Noise,
    pub(crate) forest_cover: ForestCover,
}

impl HabitatClassifier {
    /// Classifier of the NATURAL mode. The PRESENT_DAY mode needs the landscape model ([`HabitatClassifier::with_model`]).
    ///
    /// # Panics
    /// In the PRESENT_DAY mode (Java `IllegalArgumentException`).
    pub fn new(seed: i64, scale: LandscapeScale, mode: Mode) -> HabitatClassifier {
        Self::build(seed, scale, mode, None)
    }

    /// Classifier for samples of `model`, which must have been created with the same `seed`; the scale is the model's.
    ///
    /// # Panics
    /// When the model has another seed (its grids would describe another world).
    pub fn with_model(seed: i64, model: Arc<dyn ReliefSource>, mode: Mode) -> HabitatClassifier {
        if model.seed() != seed {
            panic!("the landscape model has the seed {}, the classifier {}", model.seed(), seed);
        }
        let scale = model.scale();
        Self::build(seed, scale, mode, Some(model))
    }

    fn build(seed: i64, scale: LandscapeScale, mode: Mode, model: Option<Arc<dyn ReliefSource>>) -> HabitatClassifier {
        if mode == Mode::PRESENT_DAY && model.is_none() {
            panic!("the PRESENT_DAY mode needs the landscape model (HabitatClassifier::with_model(seed, model, mode))");
        }
        let k = scale.local;
        let root = Noise::new(seed);
        HabitatClassifier {
            scale,
            mode,
            k,
            chan: scale.channel,
            gameplay: !scale.is_realistic(),
            borders: root.derive("habitat.granice"),
            patches: root.derive("habitat.platy"),
            belts: root.derive("habitat.pietra"),
            variants: root.derive("habitat.warianty"),
            // Round 1 of the S8b review: new fields with new salts (the "habitat.timberline.patches" field is unused).
            timberline: root.derive("habitat.timberline.clumps"),
            timberline_mosaic: root.derive("habitat.timberline.mosaic"),
            tatra: root.derive("habitat.tatra.mosaic"),
            forest_cover: ForestCover::new(
                root.derive("habitat.lesistosc"),
                root.derive("habitat.forest_cover.fine"),
                root.derive("habitat.forest_cover.woodlots"),
                root.derive("habitat.forest_cover.context"),
                root.derive("habitat.forest_cover.edge_fine"),
                k,
                model,
            ),
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn scale(&self) -> LandscapeScale {
        self.scale
    }

    /// Habitat code of the column at point (x, z) with its sample `s`.
    pub fn classify(&self, s: &ColumnSample, x: f64, z: f64) -> i32 {
        let c = Column::new(self, s, x, z);
        let mut w = open_water::classify(&c);
        if w == result::NONE {
            // Step TT2: the bare rock, scree and snow of the Tatras (a zone only; the biome comes from the next steps).
            w = tatra_zones::classify(&c);
            w = result::further(w, coast::classify(&c));
            if result::biome(w).is_none() {
                w = result::further(w, waterside_zones::classify(&c));
            }
            if result::biome(w).is_none() {
                w = result::further(w, altitudinal_belts::classify(&c));
            }
            if result::biome(w).is_none() {
                w = result::further(w, zonal(&c));
            }
        }
        let mut biome = result::biome(w).expect("the zonal step always gives a biome");
        let zone = result::zone(w);
        let association = result::association(w);
        let t = c.fertility();
        let moisture = c.moisture();
        let site_type = if biome.is_forest() { ForestSiteType::for_biome(biome, t, moisture) } else { ForestSiteType::NONE };
        if self.mode == Mode::PRESENT_DAY && biome.is_forest() && !self.forest_cover.is_forested(&c, biome, site_type) {
            biome = self.forest_cover.non_forest(&c, biome, site_type);
        }
        let flags = if biome.is_forest() || site_type != ForestSiteType::NONE { species_ranges::flags(&c, site_type) } else { 0 };
        let mut soil = Soil::for_biome(biome, zone);
        let rock = c.t.rock;
        if rock == Some(Substrate::LIMESTONE) || rock == Some(Substrate::DOLOMITE) {
            soil = soil.on_limestone();
        }
        Habitat::pack(biome, zone, site_type, association, LandCover::for_biome(biome), flags, soil)
    }

    /// Habitat of the column as a struct (commands, preview, tests).
    pub fn habitat(&self, s: &ColumnSample, x: f64, z: f64) -> Habitat {
        Habitat::of(self.classify(s, x, z))
    }

    /// Depth to groundwater in the column (m), as in the classification (§3.3).
    pub fn dgw(&self, s: &ColumnSample, x: f64, z: f64) -> f64 {
        Column::new(self, s, x, z).dgw()
    }

    /// Step TT3: the altitudinal belt of the column by the thresholds of its belt profile, for the commands.
    pub fn belt(&self, s: &ColumnSample, x: f64, z: f64) -> Belt {
        altitudinal_belts::belt(&Column::new(self, s, x, z))
    }

    /// Step TT3: the belt profile of the column: `beskids`, `tatra` or `blend` on the foot of the Tatras.
    pub fn belt_profile(&self, s: &ColumnSample, x: f64, z: f64) -> &'static str {
        altitudinal_belts::profile(&Column::new(self, s, x, z))
    }

    /// Step TT3: whether the column lies on a valley floor, as the classification sees it.
    pub fn on_valley_floor(&self, s: &ColumnSample, x: f64, z: f64) -> bool {
        Column::new(self, s, x, z).on_valley_floor()
    }

    /// Fertility of the column, as in the classification (§3.3).
    pub fn fertility(&self, s: &ColumnSample, x: f64, z: f64) -> Fertility {
        Column::new(self, s, x, z).fertility()
    }
}

// ------------------------------------------------------------------ zonal sites (§2.1, step 5)

/// Zonal biome from fertility, moisture and landforms (§2.1) with the range rules (§9).
pub(crate) fn zonal(c: &Column) -> i32 {
    let t = c.fertility();
    let w = c.moisture();
    let h = c.H;
    let mut b: HabitatBiome;
    let mut z = Association::TYPICAL;
    if w == Moisture::BOGGY {
        // Bog woodland up to 400 m, alder carr up to 500 m; above that, moist sites.
        if t == Fertility::OLIGOTROPHIC || t == Fertility::OLIGO_MESOTROPHIC {
            b = if h < cal::H_BOG_WOODLAND { HabitatBiome::BOG_WOODLAND } else { HabitatBiome::MOIST_PINE_FOREST };
        } else {
            b = if h < cal::H_ALDER_CARR {
                HabitatBiome::ALDER_CARR
            } else if t == Fertility::EUTROPHIC {
                HabitatBiome::OAK_HORNBEAM_FOREST
            } else {
                HabitatBiome::MIXED_FOREST
            };
        }
    } else if t == Fertility::OLIGOTROPHIC {
        b = match w {
            Moisture::DRY => {
                if h < cal::H_DRY_PINE {
                    HabitatBiome::DRY_PINE_FOREST
                } else {
                    HabitatBiome::FRESH_PINE_FOREST
                }
            }
            Moisture::FRESH => {
                if h < cal::H_FRESH_PINE {
                    HabitatBiome::FRESH_PINE_FOREST
                } else {
                    HabitatBiome::MIXED_PINE_FOREST
                }
            }
            _ => HabitatBiome::MOIST_PINE_FOREST,
        };
        if b == HabitatBiome::DRY_PINE_FOREST
            && c.classifier.mode == Mode::NATURAL
            && c.patch_q_at(8, cal::HEATH_OPENING_WAVELENGTH) > 1.0 - cal::HEATH_SHARE_NATURAL
        {
            // Openings on dunes (NATURAL mode, ≤ 5% of the outwash plain).
            b = HabitatBiome::HEATH;
        }
    } else if t == Fertility::OLIGO_MESOTROPHIC {
        if w == Moisture::MOIST {
            b = HabitatBiome::MOIST_PINE_FOREST;
        } else {
            b = if fir_forest(c, t) { HabitatBiome::UPLAND_FIR_FOREST } else { HabitatBiome::MIXED_PINE_FOREST };
        }
    } else {
        // LM and L: mixed forest or oak-hornbeam forest, lowland beech forest within the beech range, fir forest at P ≥ 0.5.
        if fir_forest(c, t) {
            b = HabitatBiome::UPLAND_FIR_FOREST;
        } else if beech_forest(c, w) {
            b = HabitatBiome::LOWLAND_BEECH_FOREST;
            z = if t == Fertility::MESOTROPHIC { Association::ACIDOPHILOUS } else { Association::TYPICAL };
        } else {
            b = if t == Fertility::EUTROPHIC { HabitatBiome::OAK_HORNBEAM_FOREST } else { HabitatBiome::MIXED_FOREST };
        }
        if b == HabitatBiome::OAK_HORNBEAM_FOREST && c.valley_slope() {
            z = Association::SLOPE;
        }
    }
    result::of(Some(b), Zone::NONE, z)
}

/// Upland fir forest (§2.1 no. 14): P ≥ 0.5, fir within range, fertility BM, LM or L (L only on N slopes), 250–650 m,
/// off valley floors.
pub(crate) fn fir_forest(c: &Column, t: Fertility) -> bool {
    if c.P < cal::P_FIR_FOREST
        || c.H < cal::H_FIR_FOREST_FROM
        || c.H > cal::H_FIR_FOREST_TO
        || !species_ranges::fir(c.P, c.H, None)
        || t == Fertility::OLIGOTROPHIC
        || c.on_valley_floor()
    {
        return false;
    }
    t != Fertility::EUTROPHIC || c.aspect_n()
}

/// Lowland beech forest: beech within range, fresh and drained, H < 350 m; the share grows with O. The fresh/moist
/// boundary jitters by ±BEECH_DGW_JITTER m of DGW (step H).
pub(crate) fn beech_forest(c: &Column, w: Moisture) -> bool {
    if w != Moisture::FRESH && w != Moisture::DRY && w != Moisture::MOIST
        || c.H >= cal::H_LOWLAND_BEECH
        || !species_ranges::beech(c.O, c.P)
    {
        return false;
    }
    if w != Moisture::DRY {
        // On flat ground DGW follows the slowly changing type weights, so its isoline DGW_FRESH is a straight line.
        let d = c.dgw();
        let mut fresh = w == Moisture::FRESH;
        if (d - cal::DGW_FRESH).abs() < cal::BEECH_DGW_JITTER {
            fresh = d + cal::BEECH_DGW_JITTER * c.jitter_noise(19, cal::FERTILITY_JITTER_WAVELENGTH) > cal::DGW_FRESH;
        }
        if !fresh {
            return false;
        }
    }
    if !(c.concavity() >= -cal::BEECH_CONCAVITY || c.slope > cal::SLOPE_BEECH) {
        return false;
    }
    let share = cal::BEECH_MAX * noise::smoothstep(cal::O_BEECH_FROM, cal::O_BEECH_TO, jmath::max(c.O, c.P));
    // Step H (Z9): the threshold jitters like the fertility thresholds, by at most half of the shares on both sides.
    let mut q = c.variant(1);
    let a = jmath::min(cal::FERTILITY_JITTER, 0.5 * jmath::min(share, 1.0 - share));
    if a > 0.0 && (q - share).abs() < a {
        q += a * c.jitter_noise(15, cal::FERTILITY_JITTER_WAVELENGTH);
    }
    q < share
}

// ------------------------------------------------------------------ partial result of the steps

/// Partial result of a classification step in one `i32`: biome + 1 (0 = none, i.e. "continue") in bits 0–7, zone in
/// bits 8–15, association in bits 16–23.
pub(crate) mod result {
    use super::{Association, HabitatBiome, Zone};

    pub(crate) const NONE: i32 = 0;

    pub(crate) fn of(b: Option<HabitatBiome>, s: Zone, z: Association) -> i32 {
        (match b {
            None => 0,
            Some(b) => b.ordinal() as i32 + 1,
        }) | (s.ordinal() as i32) << 8
            | (z.ordinal() as i32) << 16
    }

    /// Java `Result.zone(Zone)`: a zone without a biome.
    pub(crate) fn of_zone(s: Zone) -> i32 {
        of(None, s, Association::TYPICAL)
    }

    pub(crate) fn biome(w: i32) -> Option<HabitatBiome> {
        let b = w & 255;
        if b == 0 { None } else { Some(HabitatBiome::of((b - 1) as usize)) }
    }

    pub(crate) fn zone(w: i32) -> Zone {
        Zone::of((((w as u32) >> 8) & 255) as usize)
    }

    pub(crate) fn association(w: i32) -> Association {
        Association::of((((w as u32) >> 16) & 255) as usize)
    }

    /// Combines the result of the earlier steps with the next one: the zone and association of the earlier step take
    /// precedence, the biome comes from the next one.
    pub(crate) fn further(earlier: i32, next: i32) -> i32 {
        let s = if zone(earlier) != Zone::NONE { zone(earlier) } else { zone(next) };
        let z = if association(earlier) != Association::TYPICAL { association(earlier) } else { association(next) };
        of(biome(next), s, z)
    }
}

// ------------------------------------------------------------------ derived quantities of a column

/// Derived quantities of a single column (§3.3), computed once and lazily. Local to a single call.
#[allow(non_snake_case)]
pub(crate) struct Column<'a> {
    pub(crate) classifier: &'a HabitatClassifier,
    pub(crate) s: &'a ColumnSample,
    pub(crate) t: &'a Terrain,
    pub(crate) w: &'a Waters,
    pub(crate) x: f64,
    pub(crate) z: f64,
    /// Ground elevation (m a.s.l.) without the finer octave of the floor micro-relief (`Waters.floor_fine`, step K8c).
    pub(crate) H: f64,
    pub(crate) k: f64,
    /// Type weights including the coastal belt (sum 1).
    pub(crate) w_outwash_plain: f64,
    pub(crate) w_moraine_plateau: f64,
    pub(crate) w_old_glacial_plain: f64,
    pub(crate) w_foothills: f64,
    pub(crate) w_beskids: f64,
    pub(crate) w_coastland: f64,
    /// Lowland weight and mountain weight (FOOTHILLS + BESKIDS).
    pub(crate) w_lowland: f64,
    pub(crate) w_mountains: f64,
    pub(crate) O: f64,
    pub(crate) P: f64,
    /// Slope in degrees for comparisons with thresholds: in GAMEPLAY converted to blocks (§3.2).
    pub(crate) slope: f64,
    /// Substrate for habitats (see `compute_substrate`).
    pub(crate) substrate: Substrate,
    fertility: Cell<Option<Fertility>>,
    dgw: Cell<f64>,
    moisture: Cell<Option<Moisture>>,
    /// Valley floor by terrain (0 no, 1 yes, −1 not computed).
    on_valley_floor: Cell<i8>,
    jitter: Cell<f64>,
    u_jitter: Cell<f64>,
    /// Steepness of the column for the widths of the PRESENT_DAY mask transitions (ForestCover, step S8c), NaN until
    /// computed.
    pub(crate) rise_gradient: Cell<f64>,
}

impl<'a> Column<'a> {
    pub(crate) fn new(classifier: &'a HabitatClassifier, s: &'a ColumnSample, x: f64, z: f64) -> Column<'a> {
        let t = &s.terrain;
        let w = &s.waters;
        let coastland = jmath::clamp(t.w_coastland, 0.0, 1.0);
        let f = 1.0 - coastland;
        let w_coastland = coastland;
        let w_outwash_plain = f * t.w_outwash_plain;
        let w_moraine_plateau = f * t.w_moraine_plateau;
        let w_old_glacial_plain = f * t.w_old_glacial_plain;
        let w_foothills = f * t.w_foothills;
        let w_beskids = f * t.w_beskids;
        let mut n = t.slope;
        if classifier.gameplay && n > 0.0 {
            let tan = jmath::to_radians(n).tan() * cal::gameplay_blocks_per_meter(t.s_bar);
            n = jmath::to_degrees(tan.atan());
        }
        let mut c = Column {
            classifier,
            s,
            t,
            w,
            x,
            z,
            H: s.surface - w.floor_fine,
            k: classifier.k,
            w_outwash_plain,
            w_moraine_plateau,
            w_old_glacial_plain,
            w_foothills,
            w_beskids,
            w_coastland,
            w_lowland: w_outwash_plain + w_moraine_plateau + w_old_glacial_plain + w_coastland,
            w_mountains: w_foothills + w_beskids,
            O: s.region.oceanicity,
            P: s.region.mountain_influence,
            slope: n,
            substrate: s.substrate,
            fertility: Cell::new(None),
            dgw: Cell::new(f64::NAN),
            moisture: Cell::new(None),
            on_valley_floor: Cell::new(-1),
            jitter: Cell::new(f64::NAN),
            u_jitter: Cell::new(f64::NAN),
            rise_gradient: Cell::new(f64::NAN),
        };
        c.substrate = c.compute_substrate();
        c
    }

    /// Step TT5: the slope in blocks, as the player sees it, for the rules of the Tatra rocks: `slope` in the gameplay
    /// scale; in the realistic scale converted with the realistic vertical curve.
    pub(crate) fn block_slope(&self) -> f64 {
        if self.classifier.gameplay || !(self.slope > 0.0) {
            return self.slope;
        }
        let bpm = LandscapeScale::real_blocks_per_meter(self.t.s_bar);
        if bpm == 1.0 { self.slope } else { jmath::to_degrees((jmath::to_radians(self.slope).tan() * bpm).atan()) }
    }

    /// Substrate for habitats: the deposit from the sample, except for the coastal belt on a low shore (till there is
    /// beach or dune sand, boundary from `bare_sand_width`) and the alluvium of a valley floor in the dune belt outside
    /// the river mouth (`dune_over_floor`).
    fn compute_substrate(&self) -> Substrate {
        let s = self.s;
        let t = self.t;
        let sub = s.substrate;
        if sub == Substrate::GLACIAL_TILL
            && s.kind == LandscapeType::COASTLAND
            && t.low_shore >= cal::LOW_SHORE
            && !t.bare_sand_width.is_nan()
        {
            return if t.coast_d < t.bare_sand_width { Substrate::BEACH_SAND } else { Substrate::SAND };
        }
        if sub == Substrate::ALLUVIUM && self.dune_over_floor() {
            return if t.coast_d < t.bare_sand_width { Substrate::BEACH_SAND } else { Substrate::SAND };
        }
        sub
    }

    /// Step H (D5): a column of the dune belt of a dune shore (cD < `dune_belt_end`) outside the river mouth, i.e.
    /// farther than max(MOUTH_K·k, MOUTH_W·W) from the nearest channel (±20%).
    pub(crate) fn dune_over_floor(&self) -> bool {
        let t = self.t;
        let w = self.w;
        let k = self.k;
        if !(t.low_shore >= cal::LOW_SHORE) {
            return false;
        }
        let c_d = t.coast_d;
        if !(c_d >= 0.0
            && c_d < self.beach_width() + (cal::DUNES_D + cal::GRAY_DUNE_K * (1.0 + cal::GRAY_DUNE_JITTER)) * k)
            || c_d >= self.dune_belt_end()
        {
            return false;
        }
        if w.stream_order <= 0 || !w.channel_dist.is_finite() {
            return true;
        }
        let mouth = jmath::max(
            cal::MOUTH_K * k,
            cal::MOUTH_W * (if w.channel_width.is_nan() { 0.0 } else { w.channel_width }),
        );
        w.channel_dist > mouth * (1.0 + cal::WIDTH_JITTER * self.jitter_noise(17, cal::FERTILITY_JITTER_WAVELENGTH))
    }

    /// Landward end of the dune belt: B + D + GRAY_DUNE_K·k, the gray dune belt jittered by ±GRAY_DUNE_JITTER (step H).
    pub(crate) fn dune_belt_end(&self) -> f64 {
        let gray = cal::GRAY_DUNE_K
            * (1.0 + cal::GRAY_DUNE_JITTER * self.jitter_noise(18, cal::GRAY_DUNE_JITTER_WAVELENGTH));
        self.beach_width() + (cal::DUNES_D + gray) * self.k
    }

    /// Width of the sandy beach (m): from the sample (step K8b2), BEACH_B·k without it.
    pub(crate) fn beach_width(&self) -> f64 {
        let b = self.t.beach_width;
        if b.is_nan() { cal::BEACH_B * self.k } else { b }
    }

    /// A sea shore with dunes (low), not with a cliff.
    pub(crate) fn is_dune_shore(&self) -> bool {
        self.t.low_shore >= cal::LOW_SHORE
    }

    pub(crate) fn fertility(&self) -> Fertility {
        if let Some(f) = self.fertility.get() {
            return f;
        }
        let f = Fertility::compute(self);
        self.fertility.set(Some(f));
        f
    }

    pub(crate) fn dgw(&self) -> f64 {
        let mut d = self.dgw.get();
        if d.is_nan() {
            d = Moisture::dgw(self);
            self.dgw.set(d);
        }
        d
    }

    pub(crate) fn moisture(&self) -> Moisture {
        if let Some(m) = self.moisture.get() {
            return m;
        }
        let m = Moisture::compute(self);
        self.moisture.set(Some(m));
        m
    }

    /// Zone width multiplier 1 ± 0.2 (noise with a wavelength of 45 m·k).
    pub(crate) fn jitter(&self) -> f64 {
        let mut j = self.jitter.get();
        if j.is_nan() {
            j = 1.0 + cal::WIDTH_JITTER * self.classifier.borders.at(self.x, self.z, cal::BORDER_WAVELENGTH * self.k);
            self.jitter.set(j);
        }
        j
    }

    /// Valley floor by terrain: the model's `in_floor` flag with the ground at most BANK_H above the water, or off the
    /// flag the floor margin (at most FLOOR_H above the water and within the floor half-width from the channel). The
    /// water level is the soft level of the nearby channels (step H, G3). Cached.
    pub(crate) fn on_valley_floor(&self) -> bool {
        let mut v = self.on_valley_floor.get();
        if v < 0 {
            v = if self.on_valley_floor_from(self.w.channel_dist, self.w.soft_channel_level) { 1 } else { 0 };
            self.on_valley_floor.set(v);
        }
        v == 1
    }

    /// [`Column::on_valley_floor`] measured from the given channel instead of the nearest one (F2); not cached.
    pub(crate) fn on_valley_floor_from(&self, channel_dist: f64, channel_level: f64) -> bool {
        let w = self.w;
        let mut d = w.in_floor;
        if w.stream_order > 0 && !self.s.has_water() && !channel_level.is_nan() {
            let hl = self.H - channel_level;
            if hl >= cal::OTHER_CHANNEL_H {
                let range = jmath::max(
                    cal::FLOOR_MIN_K * self.k,
                    if w.floor_half_width.is_nan() { 0.0 } else { w.floor_half_width },
                );
                // Step H (G3): on the model floor up to BANK_H above the water, off it the floor margin up to FLOOR_H.
                d = if d { hl <= cal::BANK_H } else { hl <= cal::FLOOR_H && channel_dist <= range };
            }
        }
        d
    }

    /// By real water (step H): the ground lies at most BANK_H above the soft water level of the nearby channels.
    pub(crate) fn by_water(&self) -> bool {
        let level = self.w.soft_channel_level;
        self.s.has_water() || level.is_nan() || self.H - level <= cal::BANK_H
    }

    /// Position on the floor 0–1: from the model, and on the terrain-based floor outside `in_floor` from d / half-width.
    pub(crate) fn u(&self) -> f64 {
        if self.w.in_floor && !self.w.u.is_nan() {
            return self.w.u;
        }
        self.u_from(self.w.channel_dist, self.on_valley_floor())
    }

    /// [`Column::u`] measured from the given channel, with `on_floor` = `on_valley_floor_from` for it.
    fn u_from(&self, channel_dist: f64, on_floor: bool) -> f64 {
        if self.w.in_floor && !self.w.u.is_nan() {
            return self.w.u;
        }
        if !on_floor {
            return f64::NAN;
        }
        let half = self.w.floor_half_width;
        if half.is_nan() || half <= 0.0 { 0.0 } else { jmath::clamp(jmath::max(0.0, channel_dist) / half, 0.0, 1.0) }
    }

    /// Position on the floor with ±0.05 jitter. Cached.
    pub(crate) fn u_jittered(&self) -> f64 {
        let mut u = self.u_jitter.get();
        if u.is_nan() {
            u = self.u()
                + cal::U_JITTER * self.classifier.borders.at(self.x + 7_777.0, self.z - 3_333.0, cal::BORDER_WAVELENGTH * self.k);
            self.u_jitter.set(u);
        }
        u
    }

    /// [`Column::u_jittered`] measured from the given channel (F2); not cached.
    pub(crate) fn u_jittered_from(&self, channel_dist: f64, on_floor: bool) -> f64 {
        self.u_from(channel_dist, on_floor)
            + cal::U_JITTER * self.classifier.borders.at(self.x + 7_777.0, self.z - 3_333.0, cal::BORDER_WAVELENGTH * self.k)
    }

    /// Quantile of the patch noise at the given wavelength (m·k), in [0, 1] (Java `patchQ(int, double)`).
    pub(crate) fn patch_q_at(&self, layer: i32, wavelength: f64) -> f64 {
        noise_quantile(self.classifier.patches.at(
            self.x + 1_013.0 * layer as f64,
            self.z - 517.0 * layer as f64,
            wavelength * self.k,
        ))
    }

    /// Patch noise in [−1, 1] (wavelength 35 m·k); `layer` separates independent decisions.
    pub(crate) fn patch(&self, layer: i32) -> f64 {
        self.classifier.patches.at(
            self.x + 1_013.0 * layer as f64,
            self.z - 517.0 * layer as f64,
            cal::PATCH_WAVELENGTH * self.k,
        )
    }

    /// Patch noise in [−1, 1] at the given wavelength (m·k); `layer` separates independent decisions.
    pub(crate) fn jitter_noise(&self, layer: i32, wavelength: f64) -> f64 {
        self.classifier.patches.at(self.x + 1_013.0 * layer as f64, self.z - 517.0 * layer as f64, wavelength * self.k)
    }

    /// Patch quantile in [0, 1] (uniform distribution, Java `patchQ(int)`).
    pub(crate) fn patch_q(&self, layer: i32) -> f64 {
        noise_quantile(self.patch(layer))
    }

    /// Quantile of the variant noise in [0, 1] (wavelength 1.5 km·k).
    pub(crate) fn variant(&self, layer: i32) -> f64 {
        noise_quantile(self.classifier.variants.at(
            self.x + 2_029.0 * layer as f64,
            self.z + 911.0 * layer as f64,
            cal::VARIANT_WAVELENGTH * self.k,
        ))
    }

    /// cos(aspect − 180°): 1 on an S slope, −1 on an N slope; 0 on flat ground and below 5°.
    pub(crate) fn aspect(&self) -> f64 {
        let e = self.t.aspect;
        if e.is_nan() || self.slope < altitudinal_belts::ASPECT_MIN_SLOPE {
            return 0.0;
        }
        jmath::to_radians(e - 180.0).cos()
    }

    pub(crate) fn aspect_n(&self) -> bool {
        self.aspect() < 0.0
    }

    /// Terrain convexity at about 100 m·k: terrain before valley incision minus the smoothed terrain (m).
    pub(crate) fn concavity(&self) -> f64 {
        self.t.raw_surface - self.t.s_bar
    }

    /// Valley side: within reach of a watercourse, off the floor, terrain incised below the pre-valley terrain.
    pub(crate) fn valley_slope(&self) -> bool {
        self.w.stream_order > 0 && !self.on_valley_floor() && !self.s.has_water() && self.H < self.t.raw_surface - 2.0
    }

    /// Seep at the foot of a valley side: a boggy site on fertile ground (LM, L) below 600 m, off the floor but in the
    /// valley (incised at least INCISION_FROM) and at most SEEP_HL above the water level of the nearby channels.
    pub(crate) fn is_seep(&self) -> bool {
        let w = self.w;
        if w.stream_order <= 0
            || self.on_valley_floor()
            || self.s.has_water()
            || self.H >= cal::H_ASH_ALDER_RIPARIAN
            || w.soft_channel_level.is_nan()
            || self.t.raw_surface - self.H < cal::INCISION_FROM
            || self.H - w.soft_channel_level > cal::SEEP_HL
        {
            return false;
        }
        let fert = self.fertility();
        (fert == Fertility::MESOTROPHIC || fert == Fertility::EUTROPHIC) && self.moisture() == Moisture::BOGGY
    }

    /// Channel width at 1:1 scale (m).
    pub(crate) fn wr(&self) -> f64 {
        self.wr_of(self.w.channel_width)
    }

    /// Width of the given channel at 1:1 scale (m).
    pub(crate) fn wr_of(&self, channel_width: f64) -> f64 {
        channel_width / self.classifier.chan
    }

    /// Height above the water level of the nearest channel minus 1 m (h, §3.3); NaN without a watercourse and when the
    /// ground lies less than OTHER_CHANNEL_H above that water level.
    pub(crate) fn height_above_channel(&self) -> f64 {
        self.height_above_channel_at(self.w.soft_channel_level)
    }

    /// [`Column::height_above_channel`] above the water level of the given channel (F2).
    pub(crate) fn height_above_channel_at(&self, channel_level: f64) -> f64 {
        let hl = self.H - channel_level;
        if hl < cal::OTHER_CHANNEL_H { f64::NAN } else { hl - 1.0 }
    }

    /// Spring area: the HEADWATERS landform, a belt from the channel 0–40 m·k wide varying with the patch noise (on
    /// average SPRING_AREA_SHARE of the belt); the noise wavelength is SPRING_AREA_WAVELENGTH m without k (Z9).
    pub(crate) fn is_spring_area(&self) -> bool {
        if !self.t.has(Landform::HEADWATERS) {
            return false;
        }
        let u = 2.0 * cal::SPRING_AREA_SHARE;
        let f = jmath::clamp((self.patch_q_at(9, cal::SPRING_AREA_WAVELENGTH / self.k) - (1.0 - u)) / u, 0.0, 1.0);
        f > 0.0 && self.w.channel_dist <= cal::SPRING_AREA_K * self.k * self.jitter() * f
    }

    pub(crate) fn sandy(&self) -> bool {
        let fert = self.fertility();
        fert == Fertility::OLIGOTROPHIC || fert == Fertility::OLIGO_MESOTROPHIC
    }
}
