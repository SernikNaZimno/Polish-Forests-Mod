//! The targets of `find <target>` (Java `PolishForestsCommands.Target`) and the search plans of `find`, `elevation`
//! and `highest`: rings around the player (`search`), coastline stretches (`searchCoastal`), rings around the Tatra
//! massifs (`searchTatra`), the Tatra detail anchors (`TatraSites.find`) and the anthill plan (`AnthillPlan.nearest`).

use super::super::world::PolandWorld;
use super::parallel;
use super::Msg;
use pf_core::fdlibm;
use pf_core::habitat::{altitudinal_belts, calibration, Habitat, HabitatBiome, Zone};
use pf_core::jmath;
use pf_core::landscape::model::Description;
use pf_core::landscape::{Landform, LandscapeModel, LandscapeScale, LandscapeType, Substrate, TatraPart, WaterKind};
use pf_core::stand::anthill_plan::{self, Anthill};
use pf_core::tatra::{self as sites, Kind as SiteKind};
use pf_core::tree::{AgeClass, ForestStandMap, StandMap};
use std::f64::consts::PI;

/// A probe of a place (x, z), shared by the threads of a search.
pub type Test<'a> = dyn Fn(f64, f64) -> bool + Sync + 'a;

/// Target kind: landscape type, belt, water, coast or landform (Java `Kind`, in this order: the lines of `list`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Landscape,
    Belt,
    Water,
    Coast,
    Landform,
    /// Step TT1: the parts of the Tatra complexes, searched around the Tatra massifs ([`search_tatra`]).
    Tatra,
    /// Step TT6: the anchors of the Tatra details (`TatraSites`), searched in rings of cells around the massifs.
    Site,
    /// Step FA8: the anthills of the plan (`AnthillPlan`), searched in rings of its cells.
    Anthill,
}

impl Kind {
    pub const ALL: &'static [Kind] =
        &[Kind::Landscape, Kind::Belt, Kind::Water, Kind::Coast, Kind::Landform, Kind::Tatra, Kind::Site, Kind::Anthill];

    /// Lower-case Java constant name (`polishforests.kind.<id>`).
    pub fn id(self) -> &'static str {
        match self {
            Kind::Landscape => "landscape",
            Kind::Belt => "belt",
            Kind::Water => "water",
            Kind::Coast => "coast",
            Kind::Landform => "landform",
            Kind::Tatra => "tatra",
            Kind::Site => "site",
            Kind::Anthill => "anthill",
        }
    }
}

macro_rules! targets {
    ($($v:ident),+ $(,)?) => {
        /// Search targets of `find` (Java `Target`, in its order).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[allow(non_camel_case_types)]
        pub enum Target { $($v),+ }

        impl Target {
            pub const ALL: &'static [Target] = &[$(Target::$v),+];

            /// Java constant name.
            pub fn name(self) -> &'static str {
                match self { $(Target::$v => stringify!($v)),+ }
            }
        }
    };
}

targets!(
    OUTWASH_PLAIN, MORAINE_PLATEAU, OLD_GLACIAL_PLAIN, FOOTHILLS, BESKIDS, SEA, COASTLAND, LOWER_MONTANE, UPPER_MONTANE,
    RIVER, LAKE, TUNNEL_VALLEY_LAKE, KETTLE_POND, PEATLAND, STREAM, HEADWATERS, OXBOW_LAKE, LAGOON, RIVER_MOUTH, BEACH,
    COASTAL_DUNES, CLIFF, RIVER_VALLEY, VALLEY_SLOPE, TUNNEL_VALLEY, INLAND_DUNES, END_MORAINE, RIDGE, SUMMIT,
    MOUNTAIN_PASS, MOUNTAIN_VALLEY, TATRA, HIGH_TATRA, WESTERN_TATRA, PODHALE, CIRQUE, U_VALLEY, TARN, PINNACLE, GULLY,
    SCREE, MORAINE, SNOW_PATCH, KARST_SPRING, CAVE_MOUTH, WATERFALL, SHEPHERD_HUT, TATRA_FORELAND, FORELAND_GORGE,
    ANTHILL,
);

impl Target {
    /// Lower-case constant name.
    pub fn id(self) -> String {
        self.name().to_ascii_lowercase()
    }

    /// The target of a Java constant name (`Target.valueOf`).
    pub fn from_name(name: &str) -> Option<Target> {
        Self::ALL.iter().copied().find(|t| t.name() == name)
    }

    /// `polishforests.target.<id>`.
    pub fn display_name(self) -> Msg {
        Msg::key(format!("polishforests.target.{}", self.id()))
    }

    /// (kind, fine, forms, coastal) of the Java constructor. `fine` marks small objects (searched more densely, over a
    /// smaller area), `forms` the need for the full terrain description instead of the column sample, `coastal` objects
    /// of the narrow coastal strip, first searched coarsely by the distance from the coastline.
    fn spec(self) -> (Kind, bool, bool, bool) {
        use Target::*;
        match self {
            OUTWASH_PLAIN | MORAINE_PLATEAU | OLD_GLACIAL_PLAIN | FOOTHILLS | BESKIDS => (Kind::Landscape, false, false, false),
            SEA => (Kind::Landscape, false, false, true),
            COASTLAND => (Kind::Landscape, true, false, true),
            LOWER_MONTANE | UPPER_MONTANE => (Kind::Belt, false, false, false),
            RIVER | LAKE | TUNNEL_VALLEY_LAKE | KETTLE_POND | PEATLAND | OXBOW_LAKE => (Kind::Water, true, false, false),
            STREAM | HEADWATERS => (Kind::Water, true, true, false),
            LAGOON | RIVER_MOUTH => (Kind::Water, true, true, true),
            BEACH | COASTAL_DUNES | CLIFF => (Kind::Coast, true, true, true),
            RIVER_VALLEY => (Kind::Landform, true, false, false),
            VALLEY_SLOPE | TUNNEL_VALLEY | INLAND_DUNES | END_MORAINE | RIDGE | SUMMIT | MOUNTAIN_PASS | MOUNTAIN_VALLEY => {
                (Kind::Landform, true, true, false)
            }
            TATRA | HIGH_TATRA | WESTERN_TATRA | PODHALE | TATRA_FORELAND => (Kind::Tatra, false, false, false),
            CIRQUE | U_VALLEY | TARN | PINNACLE | GULLY | SCREE | MORAINE | SNOW_PATCH | FORELAND_GORGE => {
                (Kind::Tatra, true, false, false)
            }
            KARST_SPRING | CAVE_MOUTH | WATERFALL | SHEPHERD_HUT => (Kind::Site, false, false, false),
            ANTHILL => (Kind::Anthill, true, false, false),
        }
    }

    pub fn kind(self) -> Kind {
        self.spec().0
    }

    pub fn fine(self) -> bool {
        self.spec().1
    }

    pub fn forms(self) -> bool {
        self.spec().2
    }

    pub fn coastal(self) -> bool {
        self.spec().3
    }

    /// Step TT6: the kind of detail of a [`Kind::Site`] target.
    pub fn site(self) -> Option<SiteKind> {
        match self {
            Target::KARST_SPRING => Some(SiteKind::Spring),
            Target::CAVE_MOUTH => Some(SiteKind::CaveMouth),
            Target::WATERFALL => Some(SiteKind::Waterfall),
            Target::SHEPHERD_HUT => Some(SiteKind::ShepherdHut),
            _ => None,
        }
    }

    /// Step S9: a test on the habitat code of the column instead of the terrain description.
    pub fn habitat(self) -> Option<fn(i32) -> bool> {
        match self {
            // Step S9: the peatland from the habitat (raised bog, fen and transition mire), not from the peat substrate of
            // the model, which also lies under bog woodlands and alder carrs.
            Target::PEATLAND => Some(|code| matches!(Habitat::biome(code), HabitatBiome::RAISED_BOG | HabitatBiome::FEN)),
            // Step TT2: the perennial snow patches (a habitat zone).
            Target::SNOW_PATCH => Some(|code| Habitat::zone(code) == Zone::SNOW_PATCH),
            _ => None,
        }
    }

    /// The test on the terrain description (false for the habitat, site and anthill targets).
    pub fn test(self, d: &Description) -> bool {
        use Target::*;
        let s = &d.sample;
        let t = &s.terrain;
        let has = |l: Landform| d.forms.contains(&l);
        match self {
            OUTWASH_PLAIN => s.kind == LandscapeType::OUTWASH_PLAIN,
            MORAINE_PLATEAU => s.kind == LandscapeType::MORAINE_PLATEAU,
            OLD_GLACIAL_PLAIN => s.kind == LandscapeType::OLD_GLACIAL_PLAIN,
            FOOTHILLS => s.kind == LandscapeType::FOOTHILLS,
            BESKIDS => s.kind == LandscapeType::BESKIDS,
            SEA => s.kind == LandscapeType::SEA,
            COASTLAND => s.kind == LandscapeType::COASTLAND,
            // Belts by the nominal boundary from AltitudinalBelts (no aspect correction, like the terrain description).
            LOWER_MONTANE => s.kind == LandscapeType::BESKIDS && !altitudinal_belts::is_upper_montane(s.surface),
            UPPER_MONTANE => s.kind == LandscapeType::BESKIDS && altitudinal_belts::is_upper_montane(s.surface),
            RIVER => s.water_kind == WaterKind::RIVER && s.has_water(),
            LAKE => s.water_kind.is_lake() && s.has_water(),
            TUNNEL_VALLEY_LAKE => s.water_kind == WaterKind::LAKE && s.has_water(),
            KETTLE_POND => s.water_kind == WaterKind::KETTLE && s.has_water(),
            STREAM => has(Landform::STREAM),
            HEADWATERS => has(Landform::HEADWATERS),
            OXBOW_LAKE => s.water_kind == WaterKind::OXBOW && s.has_water(),
            LAGOON => has(Landform::LAGOON),
            RIVER_MOUTH => has(Landform::RIVER_MOUTH),
            BEACH => has(Landform::BEACH),
            COASTAL_DUNES => has(Landform::COASTAL_DUNES),
            // Step K8b2: a cliff of a high shore (not the high foredune of a low shore, which also gets the CLIFF
            // landform), at least CLIFF_MIN_HEIGHT high; the seaward wall is checked in `matches` (it needs the model).
            CLIFF => has(Landform::CLIFF) && t.low_shore < calibration::LOW_SHORE && t.cliff_height >= CLIFF_MIN_HEIGHT,
            RIVER_VALLEY => s.substrate == Substrate::ALLUVIUM || s.water_kind == WaterKind::RIVER,
            VALLEY_SLOPE => has(Landform::VALLEY_SLOPE),
            TUNNEL_VALLEY => has(Landform::TUNNEL_VALLEY),
            INLAND_DUNES => has(Landform::INLAND_DUNES),
            END_MORAINE => has(Landform::END_MORAINE),
            RIDGE => has(Landform::RIDGE),
            SUMMIT => has(Landform::SUMMIT),
            MOUNTAIN_PASS => has(Landform::MOUNTAIN_PASS),
            MOUNTAIN_VALLEY => has(Landform::MOUNTAIN_VALLEY),
            TATRA => s.kind == LandscapeType::TATRA,
            HIGH_TATRA => t.tatra_part.high(),
            WESTERN_TATRA => t.tatra_part == TatraPart::WESTERN_TATRA,
            PODHALE => t.tatra_part == TatraPart::PODHALE_BASIN,
            CIRQUE => t.has(Landform::CIRQUE),
            U_VALLEY => t.has(Landform::U_VALLEY),
            TARN => s.water_kind == WaterKind::TARN,
            PINNACLE => t.has(Landform::PINNACLE),
            GULLY => t.has(Landform::GULLY),
            SCREE => t.has(Landform::SCREE),
            MORAINE => t.has(Landform::MORAINE),
            // Step TT7: the foreland north of the Podhale (a Gorce-type flysch ridge) and a river in a gorge through it.
            TATRA_FORELAND => t.tatra_part == TatraPart::FORELAND,
            FORELAND_GORGE => t.tatra_part == TatraPart::FORELAND && s.water_kind == WaterKind::RIVER,
            PEATLAND | SNOW_PATCH | KARST_SPRING | CAVE_MOUTH | WATERFALL | SHEPHERD_HUT | ANTHILL => false,
        }
    }
}

// ------------------------------------------------------------------ constants

/// Step TT1: lattice spacing of the search around a Tatra massif (m), for the cirques and U-shaped valleys.
pub const TATRA_STEP: f64 = 60.0;
pub const TATRA_FINE_STEP: f64 = 24.0;
/// Step TT1: `elevation` searches the Tatra massifs first from this lower bound (above the Beskids, m).
pub const TATRA_ELEVATION: i32 = 1_800;
/// Step K8b2: least height of a cliff found by `find cliff` (m).
pub const CLIFF_MIN_HEIGHT: f64 = 12.0;
/// Step K8b2: the ground `CLIFF_RUN` m seaward of a cliff lies at least `CLIFF_MIN_DROP` m lower.
pub const CLIFF_RUN: f64 = 4.0;
pub const CLIFF_MIN_DROP: f64 = 6.0;
/// Stretches of the coast searched densely before giving up (step K8b2: 12 → 24).
pub const COASTAL_TRIES: i32 = 24;
/// Points of the ring search tested together (step S9: in parallel; the first hit in ring order wins).
pub const SEARCH_BATCH: usize = 4_096;
/// Step FA8: the radius of `find anthill`, blocks.
pub const ANTHILL_RADIUS: f64 = 2_000.0;
/// FA8 review round 1: the nearest mounds of the plan `find anthill` checks against the loaded chunks.
pub const ANTHILL_CHECKED: usize = 16;

// ------------------------------------------------------------------ radii and phases

/// Search phases [spacing, radius] in meters, matched to the world scale.
pub fn phases(model: &LandscapeModel, fine: bool) -> &'static [[f64; 2]] {
    if !model.scale().is_realistic() {
        return if fine { &[[24.0, 3_000.0], [80.0, 20_000.0], [300.0, 100_000.0]] } else { &[[100.0, 20_000.0], [500.0, 300_000.0]] };
    }
    if fine { &[[48.0, 5_000.0], [160.0, 40_000.0], [600.0, 300_000.0]] } else { &[[400.0, 60_000.0], [2_000.0, 2_000_000.0]] }
}

/// Step TT1: largest distance of a Tatra massif searched by the Tatra targets (m): the radius of the wide search, 300 km
/// at gameplay scale and (step TT5) 2000 km at realistic scale.
pub fn tatra_radius(model: &LandscapeModel) -> f64 {
    phases(model, false).last().unwrap()[1]
}

/// Step TT5: how many times the Tatra forms of the model are larger than those of the gameplay scale (1 there, 3.33 in
/// the realistic scale): the factor of the search lattice around a massif.
pub fn tatra_form_scale(model: &LandscapeModel) -> f64 {
    jmath::max(1.0, model.scale().mountain_spacing / LandscapeScale::GAMEPLAY.mountain_spacing)
}

/// Coastline search range in meters.
pub fn coastal_radius(model: &LandscapeModel) -> f64 {
    if model.scale().is_realistic() { 2_000_000.0 } else { 300_000.0 }
}

// ------------------------------------------------------------------ locate and match

/// Habitat code of the column at (x, z) (Java `HabitatTargets.World.code`).
pub fn code(world: &PolandWorld, x: f64, z: f64) -> i32 {
    world.classifier().classify(&world.model().sample(x, z), x, z)
}

/// Step TT6: whether the world is in the present-day mode.
fn present_day(world: &PolandWorld) -> bool {
    world.classifier().mode() == pf_core::habitat::Mode::PRESENT_DAY
}

/// The nearest location of the target from (ox, oz), [x, z] or `None`; `None` too once `cancelled` turns true.
pub fn locate(world: &PolandWorld, target: Target, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let model = world.model();
    if let Some(site) = target.site() {
        let codes = |x: f64, z: f64| code(world, x, z);
        return sites::find(model, site, ox, oz, tatra_radius(model), present_day(world), Some(&codes), cancelled);
    }
    if target.kind() == Kind::Anthill {
        // Java's `locate` takes a stand map of uniform profiles here (the tests of the plan without the generator); the
        // command, and this port, take the world's.
        return anthills(world, ox, oz, ANTHILL_RADIUS, 1, cancelled)?.first().map(|a| [a.center_x(), a.center_z()]);
    }
    let test = |x: f64, z: f64| matches(world, target, x, z);
    if target.kind() == Kind::Tatra {
        return search_tatra(model, &test, ox, oz, if target.fine() { TATRA_FINE_STEP } else { TATRA_STEP }, cancelled);
    }
    if target.coastal() {
        search_coastal(model, &test, ox, oz, cancelled)
    } else {
        search(phases(model, target.fine()), &test, ox, oz, cancelled)
    }
}

/// Whether the place (x, z) is the target: its test on the sample, the terrain description or (step S9) the habitat,
/// and for a [`Target::CLIFF`] also a seaward wall ([`has_seaward_wall`]).
pub fn matches(world: &PolandWorld, target: Target, x: f64, z: f64) -> bool {
    let model = world.model();
    if let Some(h) = target.habitat() {
        return h(code(world, x, z));
    }
    if target.kind() == Kind::Anthill {
        // Step FA8: (x, z) is the centre of a sited mound.
        let forest = match world.forest() {
            Ok(f) => f,
            Err(_) => return false,
        };
        let site = AnthillSite { world, stands: &forest.stands };
        return anthill_plan::sited_at(world.seed(), &site, forest.k, x, z);
    }
    if let Some(kind) = target.site() {
        // Step TT6: (x, z) is the anchor of a detail of the kind.
        let bx = jmath::round(x) as i32;
        let bz = jmath::round(z) as i32;
        let codes = |x: f64, z: f64| code(world, x, z);
        return sites::in_chunk(model, bx >> 4, bz >> 4, present_day(world), Some(&codes))
            .iter()
            .any(|s| s.kind == kind && s.x == bx && s.z == bz);
    }
    let d = if target.forms() { model.describe(x, z) } else { Description { sample: model.sample(x, z), forms: Vec::new() } };
    target.test(&d) && (target != Target::CLIFF || has_seaward_wall(model, x, z))
}

/// Step K8b2: a steep seaward wall at (x, z): the valley-free terrain `CLIFF_RUN` m towards the sea (along the gradient
/// of the coast distance) lies at least `CLIFF_MIN_DROP` m lower.
pub fn has_seaward_wall(model: &LandscapeModel, x: f64, z: f64) -> bool {
    let gx = model.coast_distance(x + 2.0, z) - model.coast_distance(x - 2.0, z);
    let gz = model.coast_distance(x, z + 2.0) - model.coast_distance(x, z - 2.0);
    let len = jmath::hypot(gx, gz);
    if !(len > 1e-9) {
        return false;
    }
    let sx = x - CLIFF_RUN * gx / len;
    let sz = z - CLIFF_RUN * gz / len;
    model.land_elevation(x, z) - model.land_elevation(sx, sz) >= CLIFF_MIN_DROP
}

/// `findElevation`: the nearest dry column with its surface in `lo..=hi` m. Step TT1: heights above the Beskids are
/// searched in the Tatra massifs first (their crests are a few hundred meters wide, which the wide lattice misses),
/// then on the wide lattice.
pub fn locate_elevation(model: &LandscapeModel, lo: i32, hi: i32, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let test = |x: f64, z: f64| {
        let s = model.sample(x, z);
        !s.has_water() && s.surface >= lo as f64 && s.surface <= hi as f64
    };
    let tatra = model.has_tatra() && lo >= TATRA_ELEVATION;
    let hit = if tatra { search_tatra(model, &test, ox, oz, TATRA_FINE_STEP, cancelled) } else { None };
    hit.or_else(|| search(phases(model, false), &test, ox, oz, cancelled))
}

// ------------------------------------------------------------------ search plans

/// Search in rings around (ox, oz); [x, z] or `None`. Step S9: the points are tested in parallel batches of
/// [`SEARCH_BATCH`] and the first hit in ring order wins, so the result is that of a sequential search; `cancelled` is
/// checked before each batch, true stops the search with `None`.
pub fn search(phases: &[[f64; 2]], test: &Test, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let mut r = 0.0;
    let mut xs = Vec::with_capacity(SEARCH_BATCH);
    let mut zs = Vec::with_capacity(SEARCH_BATCH);
    for &[spacing, max] in phases {
        while r <= max {
            let n = 8.max((2.0 * PI * r / spacing).ceil() as i32);
            let offset = r * 0.618;
            for k in 0..n {
                let a = offset + k as f64 * (2.0 * PI / n as f64);
                xs.push(ox + r * fdlibm::cos(a));
                zs.push(oz + r * fdlibm::sin(a));
                if xs.len() == SEARCH_BATCH {
                    if cancelled() {
                        return None;
                    }
                    if let Some(hit) = first_hit(test, &xs, &zs) {
                        return Some(hit);
                    }
                    xs.clear();
                    zs.clear();
                }
            }
            r += spacing;
        }
    }
    if xs.is_empty() { None } else { first_hit(test, &xs, &zs) }
}

/// The first of the points (in order) that passes the test, tested in parallel.
fn first_hit(test: &Test, xs: &[f64], zs: &[f64]) -> Option<[f64; 2]> {
    parallel::first(xs.len(), &|i| test(xs[i], zs[i])).map(|i| [xs[i], zs[i]])
}

/// Coastal objects: first successive stretches of the coastline farther and farther from the player (coarsely, by the
/// analytic distance from the shore), then a dense search around each of them. `cancelled` is checked before each
/// stretch and between the batches of its dense search.
pub fn search_coastal(model: &LandscapeModel, test: &Test, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let realistic = model.scale().is_realistic();
    let coarse = if realistic { 1_500.0 } else { 150.0 };
    let band = if realistic { 2_500.0 } else { 250.0 };
    let local: &[[f64; 2]] = if realistic { &[[24.0, 1_500.0], [60.0, 6_000.0]] } else { &[[6.0, 200.0], [20.0, 1_000.0]] };
    let max = coastal_radius(model);
    let mut tries = 0;
    let mut r = 0.0;
    while r <= max && tries < COASTAL_TRIES {
        let n = 8.max((2.0 * PI * r / coarse).ceil() as i32);
        let mut k = 0;
        while k < n && tries < COASTAL_TRIES {
            let a = r * 0.618 + k as f64 * (2.0 * PI / n as f64);
            let px = ox + r * fdlibm::cos(a);
            let pz = oz + r * fdlibm::sin(a);
            if model.coast_distance(px, pz).abs() < band {
                if cancelled() {
                    return None;
                }
                tries += 1;
                if let Some(found) = search(local, test, px, pz, cancelled) {
                    return Some(found);
                }
                // Next attempt farther out: this stretch of the coast has already been checked.
                r += local[local.len() - 1][1];
                break;
            }
            k += 1;
        }
        r += coarse;
    }
    None
}

/// Step TT1: the Tatra massifs within [`tatra_radius`] in the order of the distance of their centres from the player,
/// each searched in rings around its centre (the middle of the main ridge) up to its reach; the first hit or `None`.
pub fn search_tatra(model: &LandscapeModel, test: &Test, ox: f64, oz: f64, step: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let r = tatra_radius(model);
    // Step TT5: the lattice grows with the forms, so a search around a realistic massif takes as many points as around
    // a gameplay one.
    let step = step * tatra_form_scale(model);
    let mut massifs = model.tatras(ox - r, oz - r, ox + r, oz + r);
    massifs.retain(|t| !(jmath::hypot(t.x - ox, t.z - oz) > r));
    // Comparator.comparingDouble: a stable sort.
    massifs.sort_by(|a, b| jmath::hypot(a.x - ox, a.z - oz).total_cmp(&jmath::hypot(b.x - ox, b.z - oz)));
    for t in massifs {
        if cancelled() {
            return None;
        }
        if let Some(hit) = search(&[[step, t.reach]], test, t.x, t.z, cancelled) {
            return Some(hit);
        }
    }
    None
}

// ------------------------------------------------------------------ highest point

/// A grid of about 200 × 200 points, then hill climbing to the local maximum. Returns [x, z, elevation].
pub fn highest_point(model: &LandscapeModel, ox: f64, oz: f64, radius: f64) -> [f64; 3] {
    let step = radius / 100.0;
    let (mut bx, mut bz) = (ox, oz);
    let mut bh = model.land_elevation(ox, oz);
    let mut dx = -radius;
    while dx <= radius {
        let mut dz = -radius;
        while dz <= radius {
            if dx * dx + dz * dz <= radius * radius {
                let h = model.land_elevation(ox + dx, oz + dz);
                if h > bh {
                    bh = h;
                    bx = ox + dx;
                    bz = oz + dz;
                }
            }
            dz += step;
        }
        dx += step;
    }
    let mut s = step / 2.0;
    while s >= 1.0 {
        let mut moved = true;
        while moved {
            moved = false;
            for k in 0..8 {
                let a = k as f64 * PI / 4.0;
                let x = bx + s * fdlibm::cos(a);
                let z = bz + s * fdlibm::sin(a);
                let h = model.land_elevation(x, z);
                if h > bh {
                    bh = h;
                    bx = x;
                    bz = z;
                    moved = true;
                }
            }
        }
        s /= 2.0;
    }
    [bx, bz, bh]
}

// ------------------------------------------------------------------ anthills

/// Step FA8: the site of the anthill plan of the world: its habitat codes and its stand map.
pub struct AnthillSite<'a> {
    pub world: &'a PolandWorld,
    pub stands: &'a ForestStandMap,
}

impl anthill_plan::Site for AnthillSite<'_> {
    fn code(&self, x: i32, z: i32) -> i32 {
        code(self.world, x as f64, z as f64)
    }

    fn gap_depth(&self, x: i32, z: i32) -> f64 {
        self.stands.gap_depth(x, z)
    }

    fn light_stand(&self, x: i32, z: i32) -> bool {
        self.stands.age_class(x, z) != AgeClass::POLE_STAGE
    }
}

/// Step FA8 (`runAnthillSearch`): the `limit` nearest mounds of the plan within `radius` blocks, nearest first, on the
/// world's habitat codes and stand map (Java `anthillSite(world::code, generator.standMap(seed))`); `None` when
/// cancelled or when the forest data of the world does not load.
pub fn anthills(world: &PolandWorld, ox: f64, oz: f64, radius: f64, limit: usize, cancelled: &dyn Fn() -> bool) -> Option<Vec<Anthill>> {
    let forest = world.forest().ok()?;
    let site = AnthillSite { world, stands: &forest.stands };
    anthill_plan::nearest(world.seed(), &site, forest.k, ox, oz, radius, limit, cancelled)
}
