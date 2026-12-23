//! The biome region of the mod in a vanilla Overworld (stage R9-5, Horizon's `declare_biome_region`).
//!
//! Horizon splits a vanilla world into areas about 512 blocks wide; each area belongs to one region, vanilla's whole
//! layout being one region of weight 10. Inside an area of the mod's region the climate points below choose the
//! biome: the land is the mod's forest habitats by temperature, humidity and erosion (the habitat biomes the stands
//! of `vanilla_forests` grow in), with vanilla's plains as the open land between them; the seas, rivers, shores and
//! summits keep vanilla's biomes, because the ground itself stays vanilla's whatever region owns it.
//!
//! The points are boxes that do not overlap and together cover every climate, so the nearest point to a climate is
//! always the one box that holds it. All of them lie at depth 0: under the ground a column keeps its surface
//! biome (the region has no cave biomes).
//!
//! The climate bands are vanilla's own (the limits of its temperature, humidity, continentalness and erosion
//! levels and of its river valleys), so a habitat here meets the kind of ground vanilla gives that climate.

use super::biomes::own_id;
use pf_core::habitat::HabitatBiome;

/// The id of the region in the mod's namespace.
pub const ID: &str = "polish_forests";
/// The dimension key of the multi-noise preset the region joins.
pub const DIMENSION: &str = "minecraft:overworld";
/// How common the region is against vanilla's layout at 10: half of the areas of a new world.
pub const WEIGHT: u32 = 10;

/// An interval of a climate parameter.
pub type Span = (f32, f32);

/// A climate point of the region: a biome and the box of climates it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub biome: String,
    pub temperature: Span,
    pub humidity: Span,
    pub continentalness: Span,
    pub erosion: Span,
    pub weirdness: Span,
}

impl Point {
    /// Whether the box holds a climate (temperature, humidity, continentalness, erosion, weirdness).
    pub fn holds(&self, climate: [f32; 5]) -> bool {
        let spans = [self.temperature, self.humidity, self.continentalness, self.erosion, self.weirdness];
        spans.iter().zip(climate).all(|(span, v)| span.0 <= v && v <= span.1)
    }
}

/// The lowest and highest value a parameter's interval may name.
const LOW: f32 = -2.0;
const HIGH: f32 = 2.0;
const ALL: Span = (LOW, HIGH);

/// Vanilla's five temperature levels, frozen to hot.
const TEMPERATURES: [Span; 5] = [(LOW, -0.45), (-0.45, -0.15), (-0.15, 0.2), (0.2, 0.55), (0.55, HIGH)];
/// Vanilla's five humidity levels, dry to wet.
const HUMIDITIES: [Span; 5] = [(LOW, -0.35), (-0.35, -0.1), (-0.1, 0.1), (0.1, 0.3), (0.3, HIGH)];
/// Continentalness: the deep sea (with vanilla's mushroom fields), the sea, the coast, and the land near and far.
const DEEP_SEA: Span = (LOW, -0.455);
const SEA: Span = (-0.455, -0.19);
const COAST: Span = (-0.19, -0.11);
const NEAR_INLAND: Span = (-0.11, 0.03);
const FAR_INLAND: Span = (0.03, HIGH);
const INLAND: Span = (-0.11, HIGH);
/// Erosion: the two mountain levels, the hills and plains between, and the flat wet ground.
const HIGH_MOUNTAINS: Span = (LOW, -0.78);
const MOUNTAINS: Span = (-0.78, -0.375);
const LOWLANDS: Span = (-0.375, 0.55);
const FLATS: Span = (0.55, HIGH);
/// Erosion below this is a steep coast.
const STEEP_COAST: f32 = -0.2225;
/// Weirdness: the river valleys, and on each side of them the slopes and the high ground.
const VALLEY: Span = (-0.05, 0.05);
const SLOPES: [Span; 2] = [(-0.4, -0.05), (0.05, 0.4)];
const SUMMITS: [Span; 2] = [(LOW, -0.4), (0.4, HIGH)];
const BESIDE_VALLEYS: [Span; 2] = [(LOW, -0.05), (0.05, HIGH)];

/// A biome of the land of the region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Land {
    Habitat(HabitatBiome),
    Vanilla(&'static str),
}

impl Land {
    fn id(self) -> String {
        match self {
            Land::Habitat(biome) => own_id(biome),
            Land::Vanilla(path) => format!("minecraft:{path}"),
        }
    }
}

const SPRUCE: Land = Land::Habitat(HabitatBiome::MONTANE_SPRUCE_FOREST);
const MONTANE_BEECH: Land = Land::Habitat(HabitatBiome::MONTANE_BEECH_FOREST);
const FRESH_PINE: Land = Land::Habitat(HabitatBiome::FRESH_PINE_FOREST);
const MIXED_PINE: Land = Land::Habitat(HabitatBiome::MIXED_PINE_FOREST);
const MIXED: Land = Land::Habitat(HabitatBiome::MIXED_FOREST);
const HORNBEAM: Land = Land::Habitat(HabitatBiome::OAK_HORNBEAM_FOREST);
const BEECH: Land = Land::Habitat(HabitatBiome::LOWLAND_BEECH_FOREST);
const ALDER: Land = Land::Habitat(HabitatBiome::ALDER_CARR);
const PLAINS: Land = Land::Vanilla("plains");
const SNOWY_PLAINS: Land = Land::Vanilla("snowy_plains");

/// The lowlands by temperature (rows, frozen to hot) and humidity (columns, dry to wet): spruce in the frost, pines
/// in the cold and on the dry ground, oak and hornbeam in the middle, beech where it is wet; the driest ground of
/// the mild climates is open (vanilla's plains, which stay as vanilla makes them).
const LOWLAND: [[Land; 5]; 5] = [
    [SNOWY_PLAINS, SNOWY_PLAINS, SPRUCE, SPRUCE, SPRUCE],
    [PLAINS, FRESH_PINE, FRESH_PINE, MIXED_PINE, MIXED_PINE],
    [PLAINS, HORNBEAM, HORNBEAM, MIXED, BEECH],
    [PLAINS, MIXED, HORNBEAM, HORNBEAM, BEECH],
    [FRESH_PINE, FRESH_PINE, MIXED, MIXED, HORNBEAM],
];

/// The seas by temperature: the sea and the deep sea.
const SEAS: [(&str, &str); 5] = [
    ("frozen_ocean", "deep_frozen_ocean"),
    ("cold_ocean", "deep_cold_ocean"),
    ("ocean", "deep_ocean"),
    ("lukewarm_ocean", "deep_lukewarm_ocean"),
    ("warm_ocean", "warm_ocean"),
];

/// The forest of a mountain side by temperature level: spruce in the cold and high up, beech lower and warmer.
fn mountain_side(temperature: usize, high: bool) -> Land {
    match temperature {
        0 => SPRUCE,
        1 | 2 if high => SPRUCE,
        _ => MONTANE_BEECH,
    }
}

/// The summit by temperature level.
fn summit(temperature: usize) -> Land {
    Land::Vanilla(match temperature {
        0 => "frozen_peaks",
        1 | 2 => "jagged_peaks",
        _ => "stony_peaks",
    })
}

/// The span from the low end of one level to the high end of another.
fn join(levels: &[Span], from: usize, to: usize) -> Span {
    (levels[from].0, levels[to].1)
}

/// The climate points of the region.
pub fn points() -> Vec<Point> {
    let mut out = Vec::new();
    let mut add = |biome: String, temperature: Span, humidity: Span, continentalness: Span, erosion: Span, weirdness: Span| {
        out.push(Point { biome, temperature, humidity, continentalness, erosion, weirdness });
    };
    let vanilla = |path: &str| format!("minecraft:{path}");
    // The seas.
    for (t, (sea, deep)) in SEAS.iter().enumerate() {
        add(vanilla(sea), TEMPERATURES[t], ALL, SEA, ALL, ALL);
        add(vanilla(deep), TEMPERATURES[t], ALL, DEEP_SEA, ALL, ALL);
    }
    // The river valleys of the coast and the land.
    let not_sea = (COAST.0, HIGH);
    add(vanilla("frozen_river"), TEMPERATURES[0], ALL, not_sea, ALL, VALLEY);
    add(vanilla("river"), join(&TEMPERATURES, 1, 4), ALL, not_sea, ALL, VALLEY);
    for side in BESIDE_VALLEYS {
        // The coast: a rocky shore where the land is steep, a beach elsewhere.
        add(vanilla("stony_shore"), ALL, ALL, COAST, (LOW, STEEP_COAST), side);
        add(vanilla("snowy_beach"), TEMPERATURES[0], ALL, COAST, (STEEP_COAST, HIGH), side);
        add(vanilla("beach"), join(&TEMPERATURES, 1, 4), ALL, COAST, (STEEP_COAST, HIGH), side);
        // The lowlands, and the flat wet ground: alder carr but in the frost.
        for (t, row) in LOWLAND.iter().enumerate() {
            for (h, land) in row.iter().enumerate() {
                add(land.id(), TEMPERATURES[t], HUMIDITIES[h], INLAND, LOWLANDS, side);
                if t == 0 {
                    add(land.id(), TEMPERATURES[t], HUMIDITIES[h], INLAND, FLATS, side);
                }
            }
        }
        add(ALDER.id(), join(&TEMPERATURES, 1, 4), ALL, INLAND, FLATS, side);
        // The mountain sides.
        for (from, to) in [(0, 0), (1, 2), (3, 4)] {
            let temperature = join(&TEMPERATURES, from, to);
            add(mountain_side(from, false).id(), temperature, ALL, INLAND, MOUNTAINS, side);
            add(mountain_side(from, true).id(), temperature, ALL, NEAR_INLAND, HIGH_MOUNTAINS, side);
        }
    }
    // The high mountains far from the sea: forest on the slopes, bare summits above.
    for (from, to) in [(0, 0), (1, 2), (3, 4)] {
        let temperature = join(&TEMPERATURES, from, to);
        for slope in SLOPES {
            add(mountain_side(from, true).id(), temperature, ALL, FAR_INLAND, HIGH_MOUNTAINS, slope);
        }
        for top in SUMMITS {
            add(summit(from).id(), temperature, ALL, FAR_INLAND, HIGH_MOUNTAINS, top);
        }
    }
    out
}

/// The habitat biomes the region puts on the land.
pub fn habitats() -> Vec<HabitatBiome> {
    let mut out: Vec<HabitatBiome> = Vec::new();
    let mut add = |land: Land| {
        if let Land::Habitat(biome) = land {
            if !out.contains(&biome) {
                out.push(biome);
            }
        }
    };
    LOWLAND.iter().flatten().copied().for_each(&mut add);
    for land in [ALDER, SPRUCE, MONTANE_BEECH] {
        add(land);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::vanilla_forests;
    use super::*;

    /// Climates on a grid that avoids the limits of the bands.
    fn climates() -> impl Iterator<Item = [f32; 5]> {
        let axis = || (0..17).map(|i| -1.2 + i as f32 * 0.1503);
        axis().flat_map(move |t| {
            axis().flat_map(move |h| axis().flat_map(move |c| axis().flat_map(move |e| axis().map(move |w| [t, h, c, e, w]))))
        })
    }

    #[test]
    fn every_climate_has_exactly_one_point() {
        let points = points();
        for climate in climates() {
            let holding: Vec<&str> = points.iter().filter(|p| p.holds(climate)).map(|p| p.biome.as_str()).collect();
            assert_eq!(holding.len(), 1, "{climate:?}: {holding:?}");
        }
    }

    #[test]
    fn the_points_are_ones_the_game_accepts() {
        for p in points() {
            for (lo, hi) in [p.temperature, p.humidity, p.continentalness, p.erosion, p.weirdness] {
                assert!((-2.0..=2.0).contains(&lo) && (-2.0..=2.0).contains(&hi) && lo < hi, "{p:?}");
            }
            assert!(p.biome.starts_with("minecraft:") || p.biome.starts_with("polishforests:"), "{p:?}");
        }
        assert!((1..=1000).contains(&WEIGHT));
    }

    #[test]
    fn the_habitats_are_the_ones_the_stands_grow_in() {
        let habitats = habitats();
        assert_eq!(habitats.len(), 8);
        for biome in &habitats {
            assert!(vanilla_forests::present(*biome), "{biome:?} has no stand in a vanilla world");
        }
        // Every biome of the mod among the points is one of them.
        for p in points() {
            if let Some(path) = p.biome.strip_prefix("polishforests:") {
                let biome = HabitatBiome::by_id(path).expect("a habitat biome");
                assert!(habitats.contains(&biome), "{path}");
            }
        }
    }

    #[test]
    fn water_and_shores_stay_vanillas() {
        let points = points();
        let at = |climate: [f32; 5]| points.iter().find(|p| p.holds(climate)).map(|p| p.biome.clone()).unwrap();
        // temperature, humidity, continentalness, erosion, weirdness
        assert_eq!(at([0.0, 0.0, -0.6, 0.0, 0.3]), "minecraft:deep_ocean");
        assert_eq!(at([-0.8, 0.0, -0.3, 0.0, 0.3]), "minecraft:frozen_ocean");
        assert_eq!(at([0.0, 0.0, 0.2, 0.0, 0.0]), "minecraft:river");
        assert_eq!(at([0.0, 0.0, -0.15, 0.2, 0.3]), "minecraft:beach");
        assert_eq!(at([0.0, 0.0, -0.15, -0.6, 0.3]), "minecraft:stony_shore");
        assert_eq!(at([0.0, 0.0, 0.5, -0.9, 0.7]), "minecraft:jagged_peaks");
        // The land is the mod's.
        assert_eq!(at([0.0, 0.0, 0.2, 0.0, 0.3]), "polishforests:oak_hornbeam_forest");
        assert_eq!(at([0.0, 0.5, 0.2, 0.0, -0.3]), "polishforests:lowland_beech_forest");
        assert_eq!(at([-0.3, 0.0, 0.2, 0.0, 0.3]), "polishforests:fresh_pine_forest");
        assert_eq!(at([0.0, 0.0, 0.2, 0.8, 0.3]), "polishforests:alder_carr");
        assert_eq!(at([0.0, 0.0, 0.5, -0.9, 0.2]), "polishforests:montane_spruce_forest");
        assert_eq!(at([0.4, 0.0, 0.2, -0.5, 0.3]), "polishforests:montane_beech_forest");
        assert_eq!(at([0.0, -0.6, 0.2, 0.0, 0.3]), "minecraft:plains");
    }
}
