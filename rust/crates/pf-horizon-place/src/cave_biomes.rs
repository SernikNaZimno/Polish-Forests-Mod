//! `CaveBiomes` (step J2): the vanilla cave biomes under the "Poland" terrain (lush caves, dripstone caves, sulfur caves
//! and the deep dark), chosen as the vanilla overworld multi-noise source chooses them, from the vanilla climate of the
//! column and the depth below the smoothed model top. The vanilla surface biomes tile the climate space at depth 0 and
//! 1, so a cave biome wins where its full distance is below the surface biomes' depth term `min(d², (d − 1)²)`.
//!
//! The parameter points come from the world's overworld multi-noise table (Horizon's quantized `presets` entry), so
//! nothing here copies vanilla data. The climate (five 2D density functions) is sampled by the game side.

use super::caves::{biome_depth, Relief};
use super::world::PolandWorld;
use pf_core::json::Json;
use pf_core::landscape::ColumnSample;

/// `CaveBiomes.KEYS`: the cave biomes in the order of their indices (frozen).
pub const KEYS: [&str; 4] = ["minecraft:lush_caves", "minecraft:dripstone_caves", "minecraft:sulfur_caves", "minecraft:deep_dark"];
pub const LUSH: usize = 0;
pub const DRIPSTONE: usize = 1;
pub const SULFUR: usize = 2;
pub const DEEP_DARK: usize = 3;

/// Cave biomes lie only below this Y (the top of the vanilla height range of their decoration).
pub const MAX_Y: i32 = 256;
/// From this Y an extra distance fades the cave biomes out toward [`MAX_Y`].
pub const FADE_FROM_Y: i32 = 224;
const FADE_WIDTH: f32 = 64.0;
/// Fewest blocks between a cave biome and the top of its column.
pub const MIN_BLOCKS_BELOW_TOP: i32 = 16;
/// Climate values of a column: temperature, humidity, continentalness, erosion, weirdness.
pub const CLIMATE: usize = 5;

/// Quantiles of the vanilla continentalness over the whole world and under its land (`CaveBiomes.CONTINENTS_*`).
const CONTINENTS_ALL: [f32; 41] = [-0.8983, -0.6943, -0.5859, -0.5177, -0.4660, -0.4182, -0.3775, -0.3409, -0.3054, -0.2752,
    -0.2437, -0.2157, -0.1885, -0.1595, -0.1358, -0.1106, -0.0861, -0.0624, -0.0389, -0.0169, 0.0065, 0.0285, 0.0499, 0.0748,
    0.0981, 0.1226, 0.1484, 0.1750, 0.2017, 0.2286, 0.2552, 0.2850, 0.3152, 0.3486, 0.3859, 0.4289, 0.4743, 0.5262, 0.6035,
    0.7075, 0.9052];
const CONTINENTS_LAND: [f32; 41] = [-0.1652, -0.1475, -0.1263, -0.1080, -0.0894, -0.0701, -0.0540, -0.0371, -0.0221, -0.0055,
    0.0124, 0.0277, 0.0425, 0.0583, 0.0750, 0.0913, 0.1086, 0.1249, 0.1429, 0.1603, 0.1773, 0.1954, 0.2154, 0.2333, 0.2503,
    0.2694, 0.2884, 0.3083, 0.3279, 0.3513, 0.3763, 0.4015, 0.4302, 0.4567, 0.4872, 0.5234, 0.5659, 0.6191, 0.6837, 0.7810,
    0.9835];

/// `Climate.quantizeCoord`: float multiplication, then the saturating long cast.
pub fn quantize(v: f32) -> i64 {
    (v * 10_000.0) as i64
}

/// `Climate.Parameter` (quantized).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub min: i64,
    pub max: i64,
}

impl Parameter {
    pub fn distance(self, v: i64) -> i64 {
        let above = v - self.max;
        if above > 0 { above } else { (self.min - v).max(0) }
    }

    fn full(self) -> bool {
        self.min <= quantize(-1.0) && self.max >= quantize(1.0)
    }
}

/// `Climate.ParameterPoint`: temperature, humidity, continentalness, erosion, depth, weirdness, and the offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub coordinates: [Parameter; 6],
    pub offset: i64,
}

/// The vanilla points of the four cave biomes, in the order of [`KEYS`].
#[derive(Clone, Debug, PartialEq)]
pub struct CavePoints {
    pub points: [Point; 4],
    /// `ANY_TEMPERATURE`: no cave biome restricts the temperature (then it is not sampled).
    pub any_temperature: bool,
}

impl CavePoints {
    /// The points from a quantized multi-noise table (Horizon's `presets` format: an array of
    /// `{"coordinates": [[min, max] × 6], "offset", "biome"}`). Fails when a cave biome is missing or has two points.
    pub fn from_preset(json: &str) -> Result<CavePoints, String> {
        let table = Json::parse(json)?;
        let entries = table.as_array().ok_or("multi-noise table: not an array")?;
        let mut points: [Option<Point>; 4] = [None; 4];
        for e in entries {
            let Some(k) = e.get("biome").and_then(Json::as_str).and_then(|b| KEYS.iter().position(|k| *k == b)) else {
                continue;
            };
            let coords = e.get("coordinates").and_then(Json::as_array).filter(|c| c.len() == 6).ok_or("multi-noise coordinates")?;
            let mut coordinates = [Parameter { min: 0, max: 0 }; 6];
            for (c, j) in coordinates.iter_mut().zip(coords) {
                let range = j.as_array().filter(|r| r.len() == 2).ok_or("multi-noise interval")?;
                let min = range[0].as_i64().ok_or("multi-noise value")?;
                let max = range[1].as_i64().ok_or("multi-noise value")?;
                *c = Parameter { min, max };
            }
            let offset = e.get("offset").and_then(Json::as_i64).ok_or("multi-noise offset")?;
            if points[k].replace(Point { coordinates, offset }).is_some() {
                return Err(format!("two vanilla parameter points of {}", KEYS[k]));
            }
        }
        let mut out = [Point { coordinates: [Parameter { min: 0, max: 0 }; 6], offset: 0 }; 4];
        for (k, p) in points.iter().enumerate() {
            out[k] = p.ok_or_else(|| format!("no vanilla parameter point of {}", KEYS[k]))?;
        }
        let any_temperature = out.iter().all(|p| p.coordinates[0].full());
        Ok(CavePoints { points: out, any_temperature })
    }

    /// `CaveBiomes.costs`: the parts of the distances that do not depend on Y, per cave biome. `climate`: the quantized
    /// temperature (0 when [`Self::any_temperature`]), humidity, land continentalness, erosion and weirdness.
    pub fn costs(&self, climate: &[i64; CLIMATE]) -> [i64; 4] {
        let sq = |v: i64| v * v;
        self.points.map(|p| {
            let c = &p.coordinates;
            sq(c[0].distance(climate[0]))
                + sq(c[1].distance(climate[1]))
                + sq(c[2].distance(climate[2]))
                + sq(c[3].distance(climate[3]))
                + sq(c[5].distance(climate[4]))
                + sq(p.offset)
        })
    }

    /// `CaveBiomes.chooseByCosts`: the cave biome at Y in a column with top block `top` and smoothed level `smooth_top`,
    /// or none (the column's habitat).
    pub fn choose_by_costs(&self, costs: &[i64; 4], top: i32, smooth_top: f32, y: i32) -> Option<usize> {
        if y >= MAX_Y || y > top - MIN_BLOCKS_BELOW_TOP {
            return None;
        }
        let mut fade = 0;
        if y > FADE_FROM_Y {
            let f = quantize((y - FADE_FROM_Y) as f32 / FADE_WIDTH);
            fade = f * f;
        }
        self.nearest(costs, quantize(biome_depth(smooth_top, y)), fade)
    }

    /// `CaveBiomes.nearest`: the cave biome nearest to the quantized depth `d` if nearer than every surface biome.
    pub fn nearest(&self, costs: &[i64; 4], d: i64, fade: i64) -> Option<usize> {
        let low = d - quantize(0.0);
        let high = d - quantize(1.0);
        let mut best = (low * low).min(high * high);
        let mut chosen = None;
        for (k, p) in self.points.iter().enumerate() {
            let dd = p.coordinates[4].distance(d);
            let fitness = costs[k] + fade + dd * dd;
            if fitness < best {
                best = fitness;
                chosen = Some(k);
            }
        }
        chosen
    }
}

/// `CaveBiomes.landContinentalness`: the vanilla continentalness mapped onto its distribution under the vanilla land.
pub fn land_continentalness(c: f32) -> f32 {
    let (a, l) = (&CONTINENTS_ALL, &CONTINENTS_LAND);
    let mut i = 0;
    while i < a.len() - 2 && c > a[i + 1] {
        i += 1;
    }
    l[i] + (c - a[i]) * (l[i + 1] - l[i]) / (a[i + 1] - a[i])
}

/// The quantized climate of a column from the raw values of the five vanilla functions (`CaveBiomes.climate`).
pub fn climate(points: &CavePoints, temperature: f32, humidity: f32, continents: f32, erosion: f32, weirdness: f32) -> [i64; CLIMATE] {
    [
        if points.any_temperature { 0 } else { quantize(temperature) },
        quantize(humidity),
        quantize(land_continentalness(continents)),
        quantize(erosion),
        quantize(weirdness),
    ]
}

/// `PolandBiomeSource.top`: Y of the model's top block at a sample, clamped into the build range.
pub fn column_top(world: &PolandWorld, s: &ColumnSample) -> i32 {
    let v = world.vertical();
    v.top_block_y(s.surface).clamp(v.min_y() + 1, v.max_y())
}

/// `ColumnCache.level`: the level of the cave biomes at block (x, z), from the model tops at the lattice points.
pub fn level(world: &PolandWorld, relief: &Relief, x: i32, z: i32) -> f32 {
    relief.level(&mut |lx, lz| column_top(world, &world.sample(lx, lz)), x, z)
}

/// `CaveBiomes.dryDeepDark` (for tests): the vanilla aquifers stay dry at this depth and erosion.
pub fn dry_deep_dark(erosion: f32, depth: f32) -> bool {
    (-0.225 - erosion).min((depth - 0.9).max(0.0)) > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> String {
        // The 1.21 points of lush, dripstone and deep dark, and a made-up sulfur point (the real ones come from the world).
        let full = "[-10000,10000]";
        let e = |biome: &str, h: &str, c: &str, er: &str, d: &str| {
            format!(r#"{{"biome":"{biome}","offset":0,"coordinates":[{full},{h},{c},{er},{d},{full}]}}"#)
        };
        format!(
            "[{},{},{},{},{}]",
            e("minecraft:plains", full, full, full, "[0,0]"),
            e("minecraft:lush_caves", "[7000,10000]", full, full, "[2000,9000]"),
            e("minecraft:dripstone_caves", full, "[8000,10000]", full, "[2000,9000]"),
            e("minecraft:sulfur_caves", full, "[-1900,-1100]", full, "[2000,9000]"),
            e("minecraft:deep_dark", full, full, "[-10000,-3750]", "[11000,11000]"),
        )
    }

    #[test]
    fn the_points_come_from_the_table() {
        let p = CavePoints::from_preset(&table()).unwrap();
        assert!(p.any_temperature);
        assert_eq!(p.points[DEEP_DARK].coordinates[4], Parameter { min: 11000, max: 11000 });
        assert!(CavePoints::from_preset("[]").is_err());
    }

    #[test]
    fn lush_caves_win_in_humid_columns_at_depth() {
        let p = CavePoints::from_preset(&table()).unwrap();
        let costs = p.costs(&climate(&p, 0.0, 0.9, 0.0, 0.0, 0.0));
        // 64 blocks below the level: depth 0.5, inside every cave range; lush has no climate distance.
        assert_eq!(p.choose_by_costs(&costs, 100, 100.0, 36), Some(LUSH));
        // Near the top: no cave biome.
        assert_eq!(p.choose_by_costs(&costs, 100, 100.0, 90), None);
        // At or above MAX_Y: none.
        assert_eq!(p.choose_by_costs(&costs, 1000, 1000.0, 256), None);
    }

    #[test]
    fn the_deep_dark_needs_low_erosion_and_great_depth() {
        let p = CavePoints::from_preset(&table()).unwrap();
        let costs = p.costs(&climate(&p, 0.0, 0.0, 0.0, -0.8, 0.0));
        assert_eq!(p.choose_by_costs(&costs, 100, 100.0, 100 - 150), Some(DEEP_DARK));
        let dry = p.costs(&climate(&p, 0.0, 0.0, 0.0, 0.5, 0.0));
        assert_eq!(p.choose_by_costs(&dry, 100, 100.0, 100 - 150), None);
        assert!(dry_deep_dark(-0.8, 1.2));
        assert!(!dry_deep_dark(0.5, 1.2));
    }

    #[test]
    fn land_continentalness_maps_the_quantiles() {
        assert!((land_continentalness(CONTINENTS_ALL[10]) - CONTINENTS_LAND[10]).abs() < 1e-6);
        assert!((land_continentalness(0.9052) - 0.9835).abs() < 1e-5);
        assert!(land_continentalness(-2.0) < CONTINENTS_LAND[0]);
        let mut last = f32::MIN;
        for i in -100..=100 {
            let v = land_continentalness(i as f32 / 100.0);
            assert!(v >= last);
            last = v;
        }
    }
}
