//! Step S9 (`HabitatTargets`): `find biome <id>`, `find zone <id>` and (step DR1) `find stand <type>`. Each biome and
//! zone has a search plan ([`Plan`]), chosen from where it occurs: most are found on a lattice around the player
//! ([`grid_search`](super::grid_search)) whose spacing grows with the distance, the coastal ones along the coastline
//! first (as `find beach`), the narrow belts of watercourses on transects from the bank outwards, and the high mountain
//! ones only where the terrain is high enough (a cheap test on the elevation of the land before the full sample). The
//! classification is the world's, so the result is what the biome source and the vegetation use.

use super::super::world::PolandWorld;
use super::grid_search;
use super::targets::{self, code, search_coastal, search_tatra, TATRA_FINE_STEP};
use super::transect;
use pf_core::habitat::{altitudinal_belts as ab, Habitat, HabitatBiome, Mode, Zone};
use pf_core::jmath;
use pf_core::landscape::LandscapeScale;
use pf_core::tree::{StandComposition, StandMap};

/// How a target is searched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// Lattice with the wide phases: large and common habitats.
    Wide,
    /// Coastline stretches first, then a dense search around each (as the coastal targets of `find`).
    Coast,
    /// Transects from the bank of a watercourse outwards: belts a few blocks wide along the water.
    Watercourse,
    /// Lattice with the wide phases, the full sample only where the land reaches [`high_from_biome`].
    HighMountains,
    /// Around the large massifs only (nearest first), the full sample only where the land reaches the threshold.
    Massif,
    /// Step TT2: around the Tatra massifs only, as the Tatra targets of `find` (`searchTatra` with the fine lattice).
    Tatra,
}

// ------------------------------------------------------------------ occurrence

/// Whether the biome can occur in the mode (meadows and fields only in the PRESENT_DAY mode, §3.4.1).
pub fn occurs_biome(biome: HabitatBiome, mode: Mode) -> bool {
    mode == Mode::PRESENT_DAY || !matches!(biome, HabitatBiome::WET_MEADOW | HabitatBiome::HAY_MEADOW | HabitatBiome::ARABLE_LAND)
}

/// Whether the zone can occur in the mode (the alder tree row only in the PRESENT_DAY mode); NONE is no target.
pub fn occurs_zone(zone: Zone, mode: Mode) -> bool {
    zone != Zone::NONE && (zone != Zone::TREE_ROW || mode == Mode::PRESENT_DAY)
}

/// Whether the zone can occur in the scale (the montane tall herbs not in the gameplay scale).
pub fn occurs_zone_in_scale(zone: Zone, scale: LandscapeScale) -> bool {
    zone != Zone::MONTANE_TALL_HERBS || scale.is_realistic()
}

/// Step TT3: whether the biome occurs only in the Tatras.
pub fn tatra_only_biome(biome: HabitatBiome) -> bool {
    plan_biome(biome) == Plan::Tatra
}

/// Step TT2: whether the zone occurs only in the Tatras.
pub fn tatra_only_zone(zone: Zone) -> bool {
    plan_zone(zone) == Plan::Tatra
}

// ------------------------------------------------------------------ plans

pub fn plan_biome(biome: HabitatBiome) -> Plan {
    use HabitatBiome::*;
    match biome {
        COASTAL_PINE_FOREST | BEACH | WHITE_DUNE | GRAY_DUNE | SEA | LAGOON => Plan::Coast,
        MONTANE_SPRUCE_FOREST => Plan::HighMountains,
        DWARF_PINE_SCRUB | ALPINE_GRASSLAND => Plan::Massif,
        // Step TT3: the subnival rocks and the tarns occur only in the Tatras.
        SUBNIVAL_ROCKS | MOUNTAIN_TARN => Plan::Tatra,
        _ => Plan::Wide,
    }
}

pub fn plan_zone(zone: Zone) -> Plan {
    use Zone::*;
    match zone {
        STRANDLINE | EMBRYO_DUNE | CLIFF_FACE | CLIFF_TOP => Plan::Coast,
        MONTANE_TALL_HERBS => Plan::Watercourse,
        TIMBERLINE => Plan::Massif,
        BARE_ROCK | SCREE | SNOW_PATCH => Plan::Tatra,
        _ => Plan::Wide,
    }
}

/// Least land elevation (m) a column of a high mountain target can have (the belt thresholds less the lowering).
pub fn high_from_biome(biome: HabitatBiome) -> f64 {
    match biome {
        HabitatBiome::ALPINE_GRASSLAND => ab::ALPINE_THRESHOLD - ab::MAX_LOWERING - ab::ALPINE_RAMP,
        HabitatBiome::DWARF_PINE_SCRUB => ab::SUMMIT_FROM,
        // The montane spruce forest also grows as Abieti-Piceetum in the lower montane belt (cold aspects, ridges).
        HabitatBiome::MONTANE_SPRUCE_FOREST => ab::LOWER_MONTANE - ab::MAX_LOWERING,
        _ => f64::NEG_INFINITY,
    }
}

/// Least land elevation of the zones searched only high in the mountains.
pub fn high_from_zone(zone: Zone) -> f64 {
    if zone == Zone::TIMBERLINE { ab::SUMMIT_FROM } else { f64::NEG_INFINITY }
}

// ------------------------------------------------------------------ search

/// The nearest place of the biome from (ox, oz), [x, z], or `None` within [`radius_biome`].
pub fn locate_biome(world: &PolandWorld, biome: HabitatBiome, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let test = move |code: i32| Habitat::biome(code) == biome;
    locate(world, plan_biome(biome), high_from_biome(biome), &test, ox, oz, cancelled)
}

/// The nearest place of the zone from (ox, oz), [x, z], or `None` within [`radius_zone`].
pub fn locate_zone(world: &PolandWorld, zone: Zone, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let test = move |code: i32| Habitat::zone(code) == zone;
    locate(world, plan_zone(zone), high_from_zone(zone), &test, ox, oz, cancelled)
}

/// Step DR1: the nearest column of a managed stand of a composition type from (ox, oz), [x, z], or `None` within
/// [`radius_stand`]: the wide lattice, a column of the type under its habitat code and the world's stand map.
pub fn locate_stand(world: &PolandWorld, kind: StandComposition, ox: f64, oz: f64, cancelled: &dyn Fn() -> bool) -> Option<[f64; 2]> {
    let forest = world.forest().ok()?;
    let stands = &*forest.stands;
    let probe = |x: f64, z: f64| {
        let code = code(world, x, z);
        if !StandComposition::any(Some(Habitat::biome(code))) {
            return None;
        }
        (stands.composition(x.floor() as i32, z.floor() as i32, code) == kind).then_some([x, z])
    };
    grid_search::nearest(cell(world), wide_phases(world), 0.0, &probe, ox, oz, cancelled)
}

/// Step DR1: search radius of `find stand` (m).
pub fn radius_stand(world: &PolandWorld) -> f64 {
    radius(world, Plan::Wide)
}

/// Search radius of a biome's plan (m), for the "not found" message.
pub fn radius_biome(world: &PolandWorld, biome: HabitatBiome) -> f64 {
    radius(world, plan_biome(biome))
}

pub fn radius_zone(world: &PolandWorld, zone: Zone) -> f64 {
    radius(world, plan_zone(zone))
}

pub fn radius(world: &PolandWorld, plan: Plan) -> f64 {
    match plan {
        Plan::Coast => targets::coastal_radius(world.model()),
        Plan::Watercourse => last(watercourse_phases(world)),
        Plan::Wide | Plan::HighMountains => last(wide_phases(world)),
        Plan::Massif => massif_radius(world),
        Plan::Tatra => targets::tatra_radius(world.model()),
    }
}

fn last(phases: &[[f64; 2]]) -> f64 {
    phases[phases.len() - 1][1]
}

fn locate(
    world: &PolandWorld,
    plan: Plan,
    high_from: f64,
    test: &(dyn Fn(i32) -> bool + Sync),
    ox: f64,
    oz: f64,
    cancelled: &dyn Fn() -> bool,
) -> Option<[f64; 2]> {
    let model = world.model();
    let at = |x: f64, z: f64| test(code(world, x, z));
    match plan {
        Plan::Coast => search_coastal(model, &at, ox, oz, cancelled),
        Plan::Wide => grid_search::nearest(cell(world), wide_phases(world), 0.0, &|x, z| at(x, z).then_some([x, z]), ox, oz, cancelled),
        Plan::HighMountains => grid_search::nearest(
            cell(world),
            wide_phases(world),
            0.0,
            &|x, z| (model.land_elevation(x, z) >= high_from && at(x, z)).then_some([x, z]),
            ox,
            oz,
            cancelled,
        ),
        Plan::Watercourse => {
            let (band, length) = (bank_band(world), transect_length(world));
            grid_search::nearest(
                cell(world),
                watercourse_phases(world),
                band + length,
                &|x, z| transect::from_bank(world, x, z, band, length, test),
                ox,
                oz,
                cancelled,
            )
        }
        Plan::Massif => around_massifs(world, high_from, &at, ox, oz, cancelled),
        Plan::Tatra => {
            if model.has_tatra() {
                search_tatra(model, &at, ox, oz, TATRA_FINE_STEP, cancelled)
            } else {
                None
            }
        }
    }
}

/// Largest distance of a large massif centre searched by [`Plan::Massif`] (m).
pub fn massif_radius(world: &PolandWorld) -> f64 {
    if realistic(world) { 2_000_000.0 } else { 300_000.0 }
}

/// [`Plan::Massif`]: the large massifs within [`massif_radius`] in the order of the distance of their centres; around
/// each, a lattice search from the centre within the massif's reach. The first massif with a hit gives the result.
/// Step TT3: in a world with the Tatras their massifs first, then the large massifs.
fn around_massifs(
    world: &PolandWorld,
    high_from: f64,
    at: &(dyn Fn(f64, f64) -> bool + Sync),
    ox: f64,
    oz: f64,
    cancelled: &dyn Fn() -> bool,
) -> Option<[f64; 2]> {
    let model = world.model();
    let test = |x: f64, z: f64| model.land_elevation(x, z) >= high_from && at(x, z);
    if model.has_tatra()
        && let Some(hit) = search_tatra(model, &test, ox, oz, TATRA_FINE_STEP, cancelled)
    {
        return Some(hit);
    }
    let r = massif_radius(world);
    let mut massifs = model.great_massifs(ox - r, oz - r, ox + r, oz + r);
    massifs.sort_by(|a, b| jmath::hypot(a.x - ox, a.z - oz).total_cmp(&jmath::hypot(b.x - ox, b.z - oz)));
    let reach = model.great_massif_reach();
    let spacing = if realistic(world) { 32.0 } else { 8.0 };
    let phases = [[spacing, reach]];
    let cell = if realistic(world) { 2_048.0 } else { 256.0 };
    for g in massifs {
        if jmath::hypot(g.x - ox, g.z - oz) > r || cancelled() {
            break;
        }
        let hit = grid_search::nearest(cell, &phases, 0.0, &|x, z| test(x, z).then_some([x, z]), g.x, g.z, cancelled);
        if hit.is_some() {
            return hit;
        }
    }
    None
}

fn realistic(world: &PolandWorld) -> bool {
    world.model().scale().is_realistic()
}

/// Cell of the lattice (m): a multiple of every spacing of the phases.
pub fn cell(world: &PolandWorld) -> f64 {
    if realistic(world) { 3_072.0 } else { 384.0 }
}

/// Phases of the wide lattice: 600 km in the realistic scale, 150 km in the gameplay scale.
pub fn wide_phases(world: &PolandWorld) -> &'static [[f64; 2]] {
    if realistic(world) {
        &[[32.0, 4_000.0], [96.0, 30_000.0], [256.0, 150_000.0], [768.0, 600_000.0]]
    } else {
        &[[8.0, 1_000.0], [24.0, 8_000.0], [64.0, 40_000.0], [192.0, 150_000.0]]
    }
}

/// Phases of the lattice of the transects (each lattice point near a bank starts one).
pub fn watercourse_phases(world: &PolandWorld) -> &'static [[f64; 2]] {
    if realistic(world) { &[[96.0, 30_000.0], [256.0, 300_000.0]] } else { &[[24.0, 8_000.0], [64.0, 100_000.0]] }
}

/// Largest distance from the bank of a lattice point that starts a transect (m).
pub fn bank_band(world: &PolandWorld) -> f64 {
    if realistic(world) { 192.0 } else { 48.0 }
}

/// Length of a transect from the bank (m).
pub fn transect_length(world: &PolandWorld) -> f64 {
    if realistic(world) { 120.0 } else { 40.0 }
}
