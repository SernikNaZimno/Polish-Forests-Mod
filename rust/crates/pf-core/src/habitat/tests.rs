//! Ported pure-logic tests of `src/test/java/pl/polishforests/worldgen/habitat/`.
//!
//! Ported (SyntheticSample-based or model-free): HabitatClassifierTest.packingIsReversible, biomeIdsAreFrozen,
//! syntheticCases (NATURAL cases exactly; the PRESENT_DAY cases with a flat `ReliefSource` stub, see
//! `FlatRelief`), floorZonesFollowTheChannelOfTheDominantValley, summitWithoutLargeMassifIsForestedToTheTop;
//! AltitudinalBeltsTest.largeMassifInSyntheticCase; BeltProfileTatraTest.tatraThresholdsInOrder.
//!
//! Skipped (they need `LandscapeModel`, not ported yet, or generated JSON / `VerticalScale`): the world scans of
//! HabitatClassifierTest (resultIsDeterministic, everyBiomeAndZoneIsReachable, riparianOnlyOnFloorsSpringsAndSeeps,
//! classificationTakesAtMostHalfAMicrosecond, modelWithAnotherSeedIsRefused, gameplaySlopeMatchesVerticalMapping), and
//! all of CoastTest, WatersideZonesTest, TimberlineRampTest, SpeciesRangesTest, StonePineLimitTest,
//! BeltProfileBeskidsTest, the rest of BeltProfileTatraTest and AltitudinalBeltsTest, BiomeSharesTest, ForestCoverTest,
//! ForestEdgeShapeTest.

use std::sync::Arc;

use super::*;
use crate::landscape::{
    ColumnSample, Landform, LandscapeScale, LandscapeType, Region, StandingWaterKind, Substrate, TatraPart, Terrain, WaterKind,
    Waters, NO_WATER,
};
use crate::noise;

const SEED: i64 = 20260927;

/// Builder of synthetic column samples: by default the interior of a moraine plateau at 120 m, no water, 100 km from
/// the sea, O 0.5, P 0.1 (Java `SyntheticSample`).
#[derive(Clone)]
struct SyntheticSample {
    surface: f64,
    water_level: i32,
    water_kind: WaterKind,
    kind: LandscapeType,
    substrate: Substrate,
    raw_surface: f64,
    coast_d: f64,
    w_outwash_plain: f64,
    w_moraine_plateau: f64,
    w_old_glacial_plain: f64,
    w_foothills: f64,
    w_beskids: f64,
    w_coastland: f64,
    landform_bits: i32,
    convexity: f64,
    dune_height: f64,
    ridge_profile: f64,
    massif: f64,
    summit: f64,
    cliff_height: f64,
    low_shore: f64,
    bare_sand_width: f64,
    sandiness: f64,
    s_bar: f64,
    slope: f64,
    aspect: f64,
    stream_order: i32,
    headwaters: bool,
    channel_dist: f64,
    channel_width: f64,
    channel_level: f64,
    in_floor: bool,
    u: f64,
    floor_half_width: f64,
    channel_gradient: f64,
    convex_bank: bool,
    s: f64,
    shore_level: i32,
    standing: StandingWaterKind,
    ombrotrophic_peat: bool,
    lake_id: i64,
    radius: f64,
    floor_channel_dist: f64,
    floor_channel_width: f64,
    floor_channel_level: f64,
    soft_channel_level: f64,
    floor_channel_gradient: f64,
    o: f64,
    p: f64,
}

impl SyntheticSample {
    fn moraine_plateau() -> Self {
        SyntheticSample {
            surface: 120.0,
            water_level: NO_WATER,
            water_kind: WaterKind::NONE,
            kind: LandscapeType::MORAINE_PLATEAU,
            substrate: Substrate::GLACIAL_TILL,
            raw_surface: f64::NAN,
            coast_d: 100_000.0,
            w_outwash_plain: 0.0,
            w_moraine_plateau: 1.0,
            w_old_glacial_plain: 0.0,
            w_foothills: 0.0,
            w_beskids: 0.0,
            w_coastland: 0.0,
            landform_bits: 0,
            convexity: 0.0,
            dune_height: 0.0,
            ridge_profile: f64::NAN,
            massif: 0.0,
            summit: 0.0,
            cliff_height: 0.0,
            low_shore: 0.0,
            bare_sand_width: f64::NAN,
            sandiness: 0.5,
            s_bar: f64::NAN,
            slope: 1.0,
            aspect: f64::NAN,
            stream_order: 0,
            headwaters: false,
            channel_dist: f64::INFINITY,
            channel_width: f64::NAN,
            channel_level: f64::NAN,
            in_floor: false,
            u: f64::NAN,
            floor_half_width: f64::NAN,
            channel_gradient: f64::NAN,
            convex_bank: false,
            s: f64::INFINITY,
            shore_level: NO_WATER,
            standing: StandingWaterKind::NONE,
            ombrotrophic_peat: false,
            lake_id: 0,
            radius: f64::NAN,
            floor_channel_dist: f64::INFINITY,
            floor_channel_width: f64::NAN,
            floor_channel_level: f64::NAN,
            soft_channel_level: f64::NAN,
            floor_channel_gradient: f64::NAN,
            o: 0.5,
            p: 0.1,
        }
    }

    fn outwash_plain() -> Self {
        let mut q = Self::moraine_plateau();
        q.kind = LandscapeType::OUTWASH_PLAIN;
        q.substrate = Substrate::SAND;
        q.w_moraine_plateau = 0.0;
        q.w_outwash_plain = 1.0;
        q.surface = 140.0;
        q
    }

    fn beskids(h: f64) -> Self {
        let mut q = Self::moraine_plateau();
        q.kind = LandscapeType::BESKIDS;
        q.substrate = Substrate::FLYSCH;
        q.w_moraine_plateau = 0.0;
        q.w_beskids = 1.0;
        q.surface = h;
        q.p = 0.9;
        q.ridge_profile = 0.5;
        q
    }

    fn coast(c_d: f64, h: f64, sub: Substrate) -> Self {
        let mut q = Self::moraine_plateau();
        q.kind = LandscapeType::COASTLAND;
        q.substrate = sub;
        q.w_moraine_plateau = 0.0;
        q.w_outwash_plain = 1.0;
        q.w_coastland = 1.0;
        q.coast_d = c_d;
        q.surface = h;
        q.o = 0.7;
        q
    }

    fn h(mut self, v: f64) -> Self {
        self.surface = v;
        self
    }

    fn landform(mut self, f: Landform) -> Self {
        self.landform_bits |= f.bit();
        self
    }

    /// Water in the column: surface and bottom.
    fn water(mut self, k: WaterKind, level: i32, bottom: f64) -> Self {
        self.water_kind = k;
        self.water_level = level;
        self.surface = bottom;
        self
    }

    /// Nearby watercourse: order, channel width, distance from the bank, gradient (water surface: bed − 1.7 m).
    fn stream(mut self, r: i32, width: f64, d: f64, gradient_permille: f64) -> Self {
        self.stream_order = r;
        self.channel_width = width;
        self.channel_dist = d;
        self.channel_gradient = gradient_permille;
        if self.channel_level.is_nan() {
            self.channel_level = self.surface - 1.7;
        }
        self
    }

    /// Channel of the dominant valley (F2): distance from its bank, width and water level.
    fn floor_channel(mut self, d: f64, width: f64, level: f64) -> Self {
        self.floor_channel_dist = d;
        self.floor_channel_width = width;
        self.floor_channel_level = level;
        self
    }

    fn floor_channel_g(self, d: f64, width: f64, level: f64, gradient_permille: f64) -> Self {
        let mut q = self.floor_channel(d, width, level);
        q.floor_channel_gradient = gradient_permille;
        q
    }

    fn on_valley_floor(mut self, u_floor: f64, half_width: f64) -> Self {
        self.in_floor = true;
        self.u = u_floor;
        self.floor_half_width = half_width;
        self
    }

    fn standing_water(mut self, r: StandingWaterKind, shore_dist: f64, level: i32, rad: f64, id: i64) -> Self {
        self.standing = r;
        self.s = shore_dist;
        self.shore_level = level;
        self.radius = rad;
        self.lake_id = id;
        self
    }

    fn build(&self) -> ColumnSample {
        let raw = if self.raw_surface.is_nan() { self.surface } else { self.raw_surface };
        let sb = if self.s_bar.is_nan() { self.surface } else { self.s_bar };
        let terrain = Terrain {
            raw_surface: raw,
            coast_d: self.coast_d,
            w_outwash_plain: self.w_outwash_plain,
            w_moraine_plateau: self.w_moraine_plateau,
            w_old_glacial_plain: self.w_old_glacial_plain,
            w_foothills: self.w_foothills,
            w_beskids: self.w_beskids,
            w_coastland: self.w_coastland,
            landform_bits: self.landform_bits,
            convexity: self.convexity,
            dune_height: self.dune_height,
            ridge_profile: self.ridge_profile,
            massif: self.massif,
            summit: self.summit,
            cliff_height: self.cliff_height,
            low_shore: self.low_shore,
            bare_sand_width: self.bare_sand_width,
            sandiness: self.sandiness,
            s_bar: sb,
            slope: self.slope,
            aspect: self.aspect,
            beach_width: f64::NAN,
            w_tatra: 0.0,
            w_podhale: 0.0,
            tatra_part: TatraPart::NONE,
            rock: None,
        };
        let waters = Waters {
            stream_order: self.stream_order,
            headwaters: self.headwaters,
            channel_dist: self.channel_dist,
            channel_width: self.channel_width,
            channel_level: self.channel_level,
            in_floor: self.in_floor,
            u: self.u,
            floor_half_width: self.floor_half_width,
            channel_gradient: self.channel_gradient,
            convex_bank: self.convex_bank,
            s: self.s,
            shore_level: self.shore_level,
            standing_water_kind: self.standing,
            ombrotrophic_peat: self.ombrotrophic_peat,
            lake_id: self.lake_id,
            standing_water_radius: self.radius,
            floor_channel_dist: self.floor_channel_dist,
            floor_channel_width: self.floor_channel_width,
            floor_channel_level: self.floor_channel_level,
            floor_channel_gradient: if self.floor_channel_gradient.is_nan() {
                self.channel_gradient
            } else {
                self.floor_channel_gradient
            },
            soft_channel_level: if self.soft_channel_level.is_nan() { self.channel_level } else { self.soft_channel_level },
            floor_fine: 0.0,
        };
        ColumnSample {
            surface: self.surface,
            water_level: self.water_level,
            water_kind: self.water_kind,
            kind: self.kind,
            substrate: self.substrate,
            cover_depth: 5.0,
            terrain,
            waters,
            region: Region { oceanicity: self.o, mountain_influence: self.p },
        }
    }
}

/// Flat stand-in for the landscape model of the PRESENT_DAY synthetic cases: no relief above the channels, no dune
/// fields. The Java test uses the real model, so these cases check reachability only, not bit-identity.
struct FlatRelief;

impl ReliefSource for FlatRelief {
    fn seed(&self) -> i64 {
        SEED
    }
    fn scale(&self) -> LandscapeScale {
        LandscapeScale::REALISTIC
    }
    fn channel_relief_gradient(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
    fn in_dune_field(&self, _x: f64, _z: f64) -> bool {
        false
    }
    fn inland_dune_height(&self, _x: f64, _z: f64) -> f64 {
        0.0
    }
}

/// Java `real(mode)`: NATURAL needs no model (it never reads it), PRESENT_DAY gets the flat stub.
fn real(mode: Mode) -> HabitatClassifier {
    match mode {
        Mode::NATURAL => HabitatClassifier::new(SEED, LandscapeScale::REALISTIC, mode),
        Mode::PRESENT_DAY => HabitatClassifier::with_model(SEED, Arc::new(FlatRelief), mode),
    }
}

#[test]
fn packing_is_reversible() {
    let mut h: i64 = 1;
    for i in 0..20_000i64 {
        h = noise::mix(h.wrapping_add(i));
        let r = |shift: u32, n: usize| ((h as u64 >> shift) % n as u64) as usize;
        let b = HabitatBiome::of(r(0, HabitatBiome::ALL.len()));
        let s = Zone::of(r(8, Zone::ALL.len()));
        let site_type = ForestSiteType::of(r(16, ForestSiteType::ALL.len()));
        let z = Association::of(r(24, Association::ALL.len()));
        let p = LandCover::of(r(32, LandCover::ALL.len()));
        let f = ((h as u64 >> 40) as i32) & 15;
        let g = Soil::of(r(44, Soil::ALL.len()));
        let sd = Habitat { biome: b, zone: s, site_type, association: z, cover: p, flags: f, soil: g };
        assert_eq!(sd, Habitat::of(sd.code()));
    }
    assert_eq!(38, HabitatBiome::ALL.len());
}

#[test]
fn with_association_keeps_other_fields() {
    let h = Habitat {
        biome: HabitatBiome::MOUNTAIN_TARN,
        zone: Zone::SNOW_PATCH,
        site_type: ForestSiteType::SUBALPINE_SCRUB,
        association: Association::TYPICAL,
        cover: LandCover::WATER,
        flags: 15,
        soil: Soil::SNOW,
    };
    let code = Habitat::with_association(h.code(), Association::GROVE_SPRUCES);
    assert!(code < 0, "soil SNOW sets the sign bit, as in Java");
    assert_eq!(Habitat { association: Association::GROVE_SPRUCES, ..h }, Habitat::of(code));
    assert!(Habitat::has(code, Species::HORNBEAM) && !Habitat::has(code, Species::OAK));
}

#[test]
fn biome_ids_are_frozen() {
    let expected = "dry_pine_forest fresh_pine_forest coastal_pine_forest moist_pine_forest bog_woodland mixed_pine_forest mixed_forest oak_hornbeam_forest \
        lowland_beech_forest alder_carr ash_alder_forest willow_poplar_forest elm_ash_forest upland_fir_forest \
        montane_beech_forest montane_spruce_forest gray_alder_forest dwarf_pine_scrub raised_bog fen reedbed \
        willow_scrub heath wet_meadow hay_meadow arable_land beach white_dune gray_dune alpine_grassland sea lagoon river \
        stream lake dystrophic_lake subnival_rocks mountain_tarn";
    let ids: Vec<&str> = HabitatBiome::ALL.iter().map(|b| b.id()).collect();
    assert_eq!(expected, ids.join(" "));
    assert_eq!(18, HabitatBiome::ALL.iter().filter(|b| b.is_forest()).count());
    assert_eq!(7, HabitatBiome::ALL.iter().filter(|b| b.is_water()).count());
    assert_eq!(Some(HabitatBiome::FEN), HabitatBiome::by_id("fen"));
    assert_eq!("Bśw", ForestSiteType::FRESH_CONIFEROUS.code());
    assert_eq!("snow_patch", Zone::SNOW_PATCH.id());
    assert_eq!("tree/beech", Species::BEECH.path());
    assert_eq!("shrub/hazel", Species::HAZEL.substitute_path());
    assert_eq!(Species::FLAG_SPRUCE, Species::SPRUCE.flag());
}

/// Case: a sample with the expected biome (`None`: any) and zone (`None`: any). Cases that depend on noise are moved
/// over points until the result appears; the others must come out at the first point.
struct Case {
    description: &'static str,
    sample: ColumnSample,
    mode: Mode,
    biome: Option<HabitatBiome>,
    zone: Option<Zone>,
    search: bool,
}

fn case(description: &'static str, sample: ColumnSample, mode: Mode, biome: Option<HabitatBiome>, zone: Option<Zone>, search: bool) -> Case {
    Case { description, sample, mode, biome, zone, search }
}

fn cases() -> Vec<Case> {
    use HabitatBiome as B;
    let n = Mode::NATURAL;
    let d = Mode::PRESENT_DAY;
    let mut l = Vec::new();
    // Waters.
    l.push(case("sea", SyntheticSample::coast(-500.0, 0.0, Substrate::SAND).water(WaterKind::SEA, 0, -12.0).build(), n, Some(B::SEA), Some(Zone::NONE), false));
    l.push(case("lagoon", SyntheticSample::coast(800.0, 0.0, Substrate::LAKE_MUD).water(WaterKind::SEA, 0, -3.0).build(), n, Some(B::LAGOON), Some(Zone::SUBMERGED_PLANTS), false));
    l.push(case("lagoon reedbed", SyntheticSample::coast(800.0, 0.0, Substrate::LAKE_MUD).water(WaterKind::SEA, 0, -1.0).build(), n, Some(B::REEDBED), Some(Zone::REEDBED), false));
    l.push(case("river", SyntheticSample::moraine_plateau().h(95.0).stream(3, 150.0, -20.0, 0.3).water(WaterKind::RIVER, 98, 95.0).build(), n, Some(B::RIVER), Some(Zone::CHANNEL), false));
    l.push(case("stream", SyntheticSample::beskids(600.0).stream(1, 6.0, -1.0, 20.0).water(WaterKind::RIVER, 600, 599.5).build(), n, Some(B::STREAM), Some(Zone::CHANNEL), false));
    l.push(case("lake (deep water)", SyntheticSample::moraine_plateau().standing_water(StandingWaterKind::TUNNEL_VALLEY_LAKE, -80.0, 110, 400.0, 5).water(WaterKind::LAKE, 110, 100.0).build(), n, Some(B::LAKE), Some(Zone::NONE), false));
    l.push(case("submerged plants (elodeids)", SyntheticSample::moraine_plateau().standing_water(StandingWaterKind::TUNNEL_VALLEY_LAKE, -40.0, 110, 400.0, 5).water(WaterKind::LAKE, 110, 106.0).build(), n, Some(B::LAKE), Some(Zone::SUBMERGED_PLANTS), false));
    l.push(case("oxbow lake nymphaeids", SyntheticSample::moraine_plateau().standing_water(StandingWaterKind::OXBOW_LAKE, -30.0, 110, 60.0, 5).water(WaterKind::OXBOW, 110, 108.0).build(), n, Some(B::LAKE), Some(Zone::FLOATING_LEAVED_PLANTS), true));
    l.push(case("lake reedbed (biome)", SyntheticSample::moraine_plateau().standing_water(StandingWaterKind::TUNNEL_VALLEY_LAKE, -20.0, 110, 400.0, 5).water(WaterKind::LAKE, 110, 109.0).build(), n, Some(B::REEDBED), Some(Zone::REEDBED), false));
    l.push(case("kettle pond reedbed (zone)", SyntheticSample::moraine_plateau().standing_water(StandingWaterKind::KETTLE_POND, -3.0, 110, 25.0, 5).water(WaterKind::KETTLE, 110, 109.5).build(), n, Some(B::LAKE), Some(Zone::REEDBED), false));
    for id in 1..200 {
        // First water body with a dystrophic hash on the outwash plain: floating mat at the shore.
        let c = SyntheticSample::outwash_plain().standing_water(StandingWaterKind::KETTLE_POND, -2.0, 140, 60.0, id).water(WaterKind::KETTLE, 140, 139.0).build();
        if Habitat::biome(real(n).classify(&c, 0.0, 0.0)) == B::DYSTROPHIC_LAKE {
            l.push(case("dystrophic lake, floating mat", c, n, Some(B::DYSTROPHIC_LAKE), Some(Zone::FLOATING_MAT), false));
            break;
        }
    }
    for id in 1..400 {
        // Lobelia lake: belt of alders at the shore.
        let water = SyntheticSample::outwash_plain().standing_water(StandingWaterKind::TUNNEL_VALLEY_LAKE, -30.0, 140, 300.0, id).water(WaterKind::LAKE, 140, 134.0).build();
        if Habitat::association(real(n).classify(&water, 0.0, 0.0)) == Association::LOBELIA_LAKE {
            let land = SyntheticSample::outwash_plain().h(141.5).standing_water(StandingWaterKind::TUNNEL_VALLEY_LAKE, 2.0, 140, 300.0, id).build();
            l.push(case("lobelia lake, alders at the shore", land, n, None, Some(Zone::SHORE_ALDERS), false));
            break;
        }
    }
    // Coast.
    l.push(case("wet beach", SyntheticSample::coast(10.0, 1.0, Substrate::BEACH_SAND).build(), n, Some(B::BEACH), Some(Zone::NONE), false));
    l.push(case("strandline", SyntheticSample::coast(40.0, 1.5, Substrate::BEACH_SAND).build(), n, Some(B::BEACH), Some(Zone::STRANDLINE), false));
    l.push(case("embryo dune", SyntheticSample::coast(70.0, 5.0, Substrate::BEACH_SAND).build(), n, Some(B::WHITE_DUNE), Some(Zone::EMBRYO_DUNE), false));
    l.push(case("gray dune", SyntheticSample::coast(320.0, 6.0, Substrate::SAND).build(), n, Some(B::GRAY_DUNE), Some(Zone::NONE), false));
    l.push(case("coastal crowberry pine forest", SyntheticSample::coast(1_000.0, 10.0, Substrate::SAND).build(), n, Some(B::COASTAL_PINE_FOREST), Some(Zone::NONE), false));
    l.push(case("cliff face", SyntheticSample::coast(75.0, 20.0, Substrate::GLACIAL_TILL).landform(Landform::CLIFF).build(), n, None, Some(Zone::CLIFF_FACE), false));
    l.push(case("cliff top", SyntheticSample::coast(100.0, 20.0, Substrate::GLACIAL_TILL).build(), n, None, Some(Zone::CLIFF_TOP), false));
    let mut hinterland = SyntheticSample::coast(400.0, 1.2, Substrate::SAND);
    hinterland.low_shore = 1.0;
    l.push(case("fen behind the spit", hinterland.build(), n, Some(B::FEN), Some(Zone::NONE), false));
    // Zonal habitats.
    let mut dry_pine = SyntheticSample::outwash_plain().landform(Landform::INLAND_DUNES);
    dry_pine.sandiness = 0.95;
    dry_pine.s_bar = 133.0;
    l.push(case("dry pine forest on a dune", dry_pine.build(), n, Some(B::DRY_PINE_FOREST), Some(Zone::NONE), true));
    l.push(case("heath clearing on a dune", dry_pine.build(), n, Some(B::HEATH), Some(Zone::NONE), true));
    let mut fresh_pine = SyntheticSample::outwash_plain();
    fresh_pine.sandiness = 0.95;
    l.push(case("fresh pine forest", fresh_pine.build(), n, Some(B::FRESH_PINE_FOREST), Some(Zone::NONE), false));
    let mut moist_pine = SyntheticSample::outwash_plain();
    moist_pine.sandiness = 0.95;
    moist_pine.s_bar = 141.0;
    l.push(case("moist pine forest", moist_pine.build(), n, Some(B::MOIST_PINE_FOREST), Some(Zone::NONE), false));
    let mut bog_woodland = SyntheticSample::outwash_plain();
    bog_woodland.sandiness = 0.95;
    bog_woodland.s_bar = 142.3;
    l.push(case("bog woodland", bog_woodland.build(), n, Some(B::BOG_WOODLAND), Some(Zone::NONE), false));
    let mut mixed_pine = SyntheticSample::outwash_plain();
    mixed_pine.sandiness = 0.2;
    l.push(case("mixed pine forest", mixed_pine.build(), n, Some(B::MIXED_PINE_FOREST), Some(Zone::NONE), false));
    let mut mixed_forest = SyntheticSample::moraine_plateau();
    mixed_forest.sandiness = 0.75;
    mixed_forest.o = 0.35;
    l.push(case("mixed forest", mixed_forest.build(), n, Some(B::MIXED_FOREST), Some(Zone::NONE), false));
    let mut oak_hornbeam = SyntheticSample::moraine_plateau();
    oak_hornbeam.sandiness = 0.1;
    oak_hornbeam.o = 0.35;
    l.push(case("oak-hornbeam forest", oak_hornbeam.build(), n, Some(B::OAK_HORNBEAM_FOREST), Some(Zone::NONE), false));
    let mut lowland_beech = SyntheticSample::moraine_plateau();
    lowland_beech.sandiness = 0.1;
    lowland_beech.o = 0.95;
    lowland_beech.convexity = 1.0;
    l.push(case("lowland beech forest", lowland_beech.build(), n, Some(B::LOWLAND_BEECH_FOREST), Some(Zone::NONE), true));
    let mut alder_carr = SyntheticSample::moraine_plateau();
    alder_carr.sandiness = 0.1;
    alder_carr.s_bar = 124.2;
    l.push(case("zonal alder carr", alder_carr.build(), n, Some(B::ALDER_CARR), Some(Zone::NONE), false));
    let mut fir_forest = SyntheticSample::moraine_plateau().h(400.0);
    fir_forest.sandiness = 0.95;
    fir_forest.p = 0.7;
    l.push(case("upland fir forest", fir_forest.build(), n, Some(B::UPLAND_FIR_FOREST), Some(Zone::NONE), false));
    // Watercourses (§4).
    let willow_scrub = SyntheticSample::moraine_plateau().h(91.7).stream(3, 150.0, 20.0, 0.3).on_valley_floor(0.0, 900.0);
    l.push(case("willow scrub at a large river", willow_scrub.build(), n, Some(B::WILLOW_SCRUB), Some(Zone::WILLOW_SCRUB), false));
    let mut point_bar = SyntheticSample::moraine_plateau().h(91.7).stream(3, 150.0, 30.0, 0.3).on_valley_floor(0.0, 900.0);
    point_bar.convex_bank = true;
    l.push(case("point bar", point_bar.build(), n, Some(B::WILLOW_SCRUB), Some(Zone::POINT_BAR), true));
    let fringe = SyntheticSample::moraine_plateau().h(91.7).stream(3, 150.0, 50.0, 0.3).on_valley_floor(0.0, 900.0);
    l.push(case("herb fringe behind the willow scrub", fringe.build(), n, Some(B::WILLOW_POPLAR_FOREST), Some(Zone::HERB_FRINGE), true));
    let white_willow = SyntheticSample::moraine_plateau().h(91.7).stream(3, 150.0, 150.0, 0.3).on_valley_floor(0.1, 900.0);
    l.push(case("white willow forest", white_willow.build(), n, Some(B::WILLOW_POPLAR_FOREST), Some(Zone::NONE), true));
    let mut elm_ash = SyntheticSample::moraine_plateau().h(91.7).stream(3, 150.0, 800.0, 0.3).on_valley_floor(0.5, 900.0);
    elm_ash.convexity = 0.5;
    l.push(case("elm-ash forest", elm_ash.build(), n, Some(B::ELM_ASH_FOREST), Some(Zone::NONE), true));
    let mut backswamp = SyntheticSample::moraine_plateau().h(91.7);
    backswamp.channel_level = 90.4;
    let mut backswamp = backswamp.stream(3, 150.0, 800.0, 0.2).on_valley_floor(0.85, 900.0);
    backswamp.convexity = -1.0;
    l.push(case("backswamp: fen", backswamp.build(), n, Some(B::FEN), Some(Zone::NONE), true));
    l.push(case("backswamp: alder carr", backswamp.build(), n, Some(B::ALDER_CARR), Some(Zone::NONE), true));
    let ash_alder = SyntheticSample::moraine_plateau().stream(1, 5.0, 8.0, 1.0).on_valley_floor(0.1, 70.0);
    l.push(case("ash-alder forest", ash_alder.build(), n, Some(B::ASH_ALDER_FOREST), Some(Zone::NONE), true));
    let herbs = SyntheticSample::moraine_plateau().stream(1, 5.0, 1.0, 1.0).on_valley_floor(0.0, 70.0);
    l.push(case("tall herbs of a small river", herbs.build(), n, Some(B::ASH_ALDER_FOREST), Some(Zone::TALL_HERBS), false));
    let mut willows = SyntheticSample::outwash_plain().stream(2, 20.0, 15.0, 1.0).on_valley_floor(0.0, 100.0);
    willows.sandiness = 0.95;
    l.push(case("willows of a small river on sand", willows.build(), n, None, Some(Zone::RIVERSIDE_WILLOWS), true));
    let headwaters = SyntheticSample::moraine_plateau().stream(1, 3.0, 10.0, 1.0).on_valley_floor(0.0, 40.0).landform(Landform::HEADWATERS);
    l.push(case("spring area", headwaters.build(), n, Some(B::ASH_ALDER_FOREST), Some(Zone::SPRING_AREA), true));
    let mut tree_row = SyntheticSample::moraine_plateau().h(126.0).stream(1, 5.0, 6.0, 1.0);
    tree_row.raw_surface = 126.0;
    l.push(case("alder tree row (PRESENT_DAY mode)", tree_row.build(), d, None, Some(Zone::TREE_ROW), true));
    let mut gravel_bar = SyntheticSample::beskids(500.0).stream(2, 8.0, 4.0, 8.0).on_valley_floor(0.0, 40.0);
    gravel_bar.convex_bank = true;
    l.push(case("gravel bar", gravel_bar.build(), n, None, Some(Zone::GRAVEL_BAR), false));
    let mountain_willow_scrub = SyntheticSample::beskids(500.0).stream(2, 8.0, 5.0, 8.0).on_valley_floor(0.1, 40.0);
    l.push(case("mountain willow scrub", mountain_willow_scrub.build(), n, None, Some(Zone::WILLOW_SCRUB), false));
    let gray_alder_band = SyntheticSample::beskids(600.0).stream(2, 8.0, 12.0, 8.0).on_valley_floor(0.2, 40.0);
    l.push(case("gray alder forest", gray_alder_band.build(), n, Some(B::GRAY_ALDER_FOREST), Some(Zone::NONE), true));
    let mountain_herbs = SyntheticSample::beskids(1_050.0).stream(1, 3.0, 0.5, 30.0).on_valley_floor(0.0, 20.0);
    l.push(case("streamside tall herbs", mountain_herbs.build(), n, None, Some(Zone::MONTANE_TALL_HERBS), false));
    // Standing water on land.
    let mut willow_carr = SyntheticSample::moraine_plateau().h(111.5).standing_water(StandingWaterKind::TUNNEL_VALLEY_LAKE, 20.0, 110, 400.0, 5);
    willow_carr.slope = 1.0;
    l.push(case("willow carr by a lake", willow_carr.build(), n, Some(B::ALDER_CARR), Some(Zone::WILLOW_CARR), true));
    let shore_reedbed = SyntheticSample::moraine_plateau().h(111.2).standing_water(StandingWaterKind::TUNNEL_VALLEY_LAKE, 3.0, 110, 400.0, 5);
    l.push(case("shore reedbed", shore_reedbed.build(), n, None, Some(Zone::SHORE_REEDBED), false));
    let mut raised_bog = SyntheticSample::outwash_plain().h(139.5).standing_water(StandingWaterKind::KETTLE_BOG, -30.0, 140, 120.0, 9);
    raised_bog.substrate = Substrate::PEAT;
    raised_bog.ombrotrophic_peat = true;
    l.push(case("raised bog", raised_bog.build(), n, Some(B::RAISED_BOG), Some(Zone::NONE), false));
    // Mountains (§5.1).
    let mut beech = SyntheticSample::beskids(800.0);
    beech.sandiness = 0.1;
    beech.slope = 20.0;
    beech.aspect = 180.0;
    l.push(case("Carpathian beech forest", beech.build(), n, Some(B::MONTANE_BEECH_FOREST), Some(Zone::NONE), false));
    l.push(case("montane spruce forest", SyntheticSample::beskids(1_260.0).build(), n, Some(B::MONTANE_SPRUCE_FOREST), Some(Zone::NONE), false));
    let mut dwarf_pine = SyntheticSample::beskids(1_500.0);
    dwarf_pine.summit = 1_700.0;
    l.push(case("dwarf pine scrub", dwarf_pine.build(), n, Some(B::DWARF_PINE_SCRUB), Some(Zone::NONE), false));
    let mut alpine = SyntheticSample::beskids(1_720.0);
    alpine.summit = 1_720.0;
    l.push(case("alpine grassland", alpine.build(), n, Some(B::ALPINE_GRASSLAND), Some(Zone::NONE), false));
    let mut timberline = SyntheticSample::beskids(1_355.0);
    timberline.summit = 1_700.0;
    l.push(case("timberline", timberline.build(), n, Some(B::MONTANE_SPRUCE_FOREST), Some(Zone::TIMBERLINE), true));
    // PRESENT_DAY mode: non-forest biomes from the forest mask.
    let mut arable = SyntheticSample::moraine_plateau();
    arable.sandiness = 0.1;
    arable.o = 0.35;
    l.push(case("arable land (PRESENT_DAY mode)", arable.build(), d, Some(B::ARABLE_LAND), Some(Zone::NONE), true));
    l.push(case("hay meadow (PRESENT_DAY mode)", arable.build(), d, Some(B::HAY_MEADOW), Some(Zone::NONE), true));
    let meadow = SyntheticSample::moraine_plateau().stream(1, 5.0, 8.0, 1.0).on_valley_floor(0.1, 70.0);
    l.push(case("wet meadow (PRESENT_DAY mode)", meadow.build(), d, Some(B::WET_MEADOW), None, true));
    l
}

/// First point (out of 4000 on a spiral) where the case gives the expected result.
fn find_point(p: &Case) -> Option<(f64, f64)> {
    let k = real(p.mode);
    let attempts = if p.search { 4_000 } else { 1 };
    for i in 0..attempts {
        let x = i as f64 * 37.3;
        let z = i as f64 * 53.9 - 7_000.0;
        let code = k.classify(&p.sample, x, z);
        if p.biome.is_none_or(|b| Habitat::biome(code) == b) && p.zone.is_none_or(|s| Habitat::zone(code) == s) {
            return Some((x, z));
        }
    }
    None
}

#[test]
fn synthetic_cases() {
    let all = cases();
    assert!(all.iter().any(|c| c.description == "dystrophic lake, floating mat"));
    assert!(all.iter().any(|c| c.description == "lobelia lake, alders at the shore"));
    let mut errors = Vec::new();
    for p in &all {
        if find_point(p).is_none() {
            let code = real(p.mode).classify(&p.sample, 0.0, -7_000.0);
            errors.push(format!("{}: expected {:?}/{:?}, got {:?}", p.description, p.biome, p.zone, Habitat::of(code)));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    assert_eq!(Mode::NATURAL, real(Mode::NATURAL).mode());
}

/// F2: on the floor of a large river the zones follow the channel of the dominant valley, and a smaller, closer
/// watercourse keeps only its own ash-alder belt; the river class comes from its own gradient. 200 points.
#[test]
fn floor_zones_follow_the_channel_of_the_dominant_valley() {
    let k = real(Mode::NATURAL);
    let base = || SyntheticSample::moraine_plateau().h(91.7);
    let river = base().stream(3, 8.0, 60.0, 0.3).on_valley_floor(0.1, 900.0).floor_channel(150.0, 150.0, 90.0).build();
    let nearest_only = base().stream(3, 8.0, 60.0, 0.3).on_valley_floor(0.1, 900.0).build();
    let tributary_belt = base().stream(3, 8.0, 10.0, 0.3).on_valley_floor(0.1, 900.0).floor_channel(150.0, 150.0, 90.0).build();
    // The floor of the river lies more than FLOOR_H above its water: not its floor, so the tributary decides.
    let off_river_floor = base().stream(3, 8.0, 60.0, 0.3).on_valley_floor(0.1, 900.0).floor_channel(150.0, 150.0, 85.0).build();
    // Not wider than 1.05 W of the nearest channel.
    let same_width = base().stream(3, 8.0, 60.0, 0.3).on_valley_floor(0.1, 900.0).floor_channel(150.0, 8.4, 90.0).build();
    // Channel of the dominant valley of class B (order 2, W < 30 m): the nearest channel decides.
    let class_b = base().stream(2, 8.0, 60.0, 0.3).on_valley_floor(0.1, 900.0).floor_channel(150.0, 20.0, 90.0).build();
    // Near a tributary mouth the soft maximum of the gradient mixes in the steep tributary; the river keeps class A.
    let steep_mix = base().stream(3, 8.0, 60.0, 5.0).on_valley_floor(0.1, 900.0).floor_channel_g(150.0, 150.0, 90.0, 0.3).build();
    let steep_river = base().stream(3, 8.0, 60.0, 0.3).on_valley_floor(0.1, 900.0).floor_channel_g(150.0, 150.0, 90.0, 5.0).build();
    let mut off_flag = base().stream(3, 8.0, 60.0, 0.3).floor_channel(150.0, 150.0, 90.0);
    off_flag.floor_half_width = 900.0;
    let not_in_floor = off_flag.build();
    for i in 0..200 {
        let x = i as f64 * 37.3;
        let z = i as f64 * 53.9 - 7_000.0;
        let code = k.classify(&river, x, z);
        assert_eq!(HabitatBiome::WILLOW_POPLAR_FOREST, Habitat::biome(code), "river zones at ({x}, {z}): {:?}", Habitat::of(code));
        assert_eq!(Association::SALICETUM_ALBAE, Habitat::association(code), "white willow forest at ({x}, {z})");
        assert_eq!(k.classify(&nearest_only, x, z), k.classify(&off_river_floor, x, z), "off the river floor");
        assert_eq!(k.classify(&nearest_only, x, z), k.classify(&same_width, x, z), "channel not wider");
        assert_ne!(HabitatBiome::WILLOW_POPLAR_FOREST, Habitat::biome(k.classify(&nearest_only, x, z)));
        assert_eq!(HabitatBiome::ASH_ALDER_FOREST, Habitat::biome(k.classify(&tributary_belt, x, z)), "belt of the tributary");
        let b = base().stream(2, 8.0, 60.0, 0.3).on_valley_floor(0.1, 900.0);
        assert_eq!(k.classify(&b.build(), x, z), k.classify(&class_b, x, z), "class B channel of the dominant valley");
        let mut o = base().stream(3, 8.0, 60.0, 0.3);
        o.floor_half_width = 900.0;
        assert_eq!(k.classify(&o.build(), x, z), k.classify(&not_in_floor, x, z), "off the floor flag");
        assert_eq!(HabitatBiome::WILLOW_POPLAR_FOREST, Habitat::biome(k.classify(&steep_mix, x, z)), "river by its own gradient");
        assert_eq!(k.classify(&nearest_only, x, z), k.classify(&steep_river, x, z), "steep channel of the dominant valley");
    }
}

#[test]
fn summit_without_large_massif_is_forested_to_the_top() {
    let k = real(Mode::NATURAL);
    let mut without = SyntheticSample::beskids(1_460.0);
    without.summit = 1_460.0;
    assert_eq!(HabitatBiome::MONTANE_SPRUCE_FOREST, Habitat::biome(k.classify(&without.build(), 0.0, 0.0)));
    let mut windy = SyntheticSample::beskids(1_700.0);
    windy.summit = 1_460.0;
    assert_eq!(HabitatBiome::MONTANE_SPRUCE_FOREST, Habitat::biome(k.classify(&windy.build(), 0.0, 0.0)));
}

/// AltitudinalBeltsTest.largeMassifInSyntheticCase: the same slope with and without a large massif.
#[test]
fn large_massif_in_synthetic_case() {
    let k = HabitatClassifier::new(SEED, LandscapeScale::REALISTIC, Mode::NATURAL);
    let mut without = SyntheticSample::beskids(1_480.0);
    without.summit = altitudinal_belts::LARGE_MASSIF - 1.0;
    let mut with = SyntheticSample::beskids(1_480.0);
    with.summit = altitudinal_belts::LARGE_MASSIF + 1.0;
    let (without, with) = (without.build(), with.build());
    let mut without_count = 0;
    let mut with_count = 0;
    for i in 0..200 {
        let x = i as f64 * 97.0;
        without_count += (Habitat::biome(k.classify(&without, x, 0.0)) == HabitatBiome::DWARF_PINE_SCRUB) as i32;
        with_count += (Habitat::biome(k.classify(&with, x, 0.0)) == HabitatBiome::DWARF_PINE_SCRUB) as i32;
    }
    assert_eq!(0, without_count);
    assert!(with_count > 150, "dwarf pine on a large massif: {with_count}");
    assert_eq!("beskids", k.belt_profile(&with, 0.0, 0.0));
}

/// BeltProfileTatraTest.tatraThresholdsInOrder.
#[test]
fn tatra_thresholds_in_order() {
    let t = BeltProfile::TATRA;
    assert!(t.lower_montane <= 750.0 && t.upper_montane >= 1_200.0 && t.upper_montane <= 1_250.0);
    assert!(t.timberline >= 1_500.0 && t.timberline <= 1_550.0);
    assert_eq!(1_800.0, t.alpine_threshold);
    assert!(t.subnival_threshold >= 2_250.0 && t.subnival_threshold <= 2_300.0);
    assert!(!t.large_massif_only && BeltProfile::BESKIDS.large_massif_only);
    assert_eq!(BeltProfile::NO_SUBNIVAL, BeltProfile::BESKIDS.subnival_threshold);
    assert_eq!(altitudinal_belts::TIMBERLINE, BeltProfile::BESKIDS.timberline);
    assert_eq!(0.0, BeltProfile::BESKIDS.montane_ramp);
    // The blend is exact at both ends.
    assert_eq!(1_390.0, BeltProfile::blend(1_390.0, 1_525.0, 0.0));
    assert_eq!(1_525.0, BeltProfile::blend(1_390.0, 1_525.0, 1.0));
    assert!((BeltProfile::blend(1_390.0, 1_525.0, 0.5) - 1_457.5).abs() < 1e-9);
    assert!(std::panic::catch_unwind(|| BeltProfile::new("bad", 700.0, 600.0, 1_500.0, 1_800.0, 2_200.0, 0.0, 0.0, false)).is_err());
    let ok = BeltProfile::new("tatra", 700.0, 1_225.0, 1_525.0, 1_800.0, 2_275.0, 30.0, 50.0, false);
    assert_eq!(BeltProfile::TATRA, ok);
}

/// The PRESENT_DAY mode refuses to run without a model, and a model of another seed is refused (Java exceptions).
#[test]
fn present_day_needs_a_matching_model() {
    assert!(std::panic::catch_unwind(|| HabitatClassifier::new(SEED, LandscapeScale::REALISTIC, Mode::PRESENT_DAY)).is_err());
    assert!(std::panic::catch_unwind(|| HabitatClassifier::with_model(SEED + 1, Arc::new(FlatRelief), Mode::NATURAL)).is_err());
}

/// ForestCover: the F quantile table is a CDF and the P_forest bounds come from the calibration values.
#[test]
fn forest_cover_quantile_and_bounds() {
    use super::forest_cover::{p_bounds, quantile};
    assert_eq!(0.0, quantile(-1.0));
    assert_eq!(1.0, quantile(1.0));
    let mut last = 0.0;
    for i in 0..=200 {
        let q = quantile(-1.0 + i as f64 * 0.01);
        assert!(q >= last && (0.0..=1.0).contains(&q));
        last = q;
    }
    assert!((quantile(0.0) - 0.5).abs() < 0.02, "median of F near 0: {}", quantile(0.0));
    let (lo, hi) = p_bounds();
    assert_eq!(calibration::P_ELM_ASH - 1e-9, lo);
    assert_eq!(calibration::P_TATRA_PARK + 1e-9, hi);
}

/// Calibration: the gameplay slope factor follows blocks = 1.89 · m^0.742 (derivative by finite differences), and is
/// clamped below 1 m.
#[test]
fn gameplay_blocks_per_meter_is_the_derivative() {
    for m in [5.0, 50.0, 130.0, 400.0, 1_000.0, 1_600.0] {
        let blocks = |v: f64| 1.89 * f64::powf(v, 0.742);
        let d = (blocks(m + 0.01) - blocks(m - 0.01)) / 0.02;
        let g = calibration::gameplay_blocks_per_meter(m);
        assert!((d - g).abs() <= 1e-4 * d, "m = {m}: {d} vs {g}");
    }
    assert_eq!(calibration::gameplay_blocks_per_meter(0.2), calibration::gameplay_blocks_per_meter(1.0));
}
