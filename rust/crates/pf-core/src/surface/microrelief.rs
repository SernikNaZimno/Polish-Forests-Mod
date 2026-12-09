//! `Microrelief`: puddles and hummocks of the wet habitats (docs/03-m2-biomy.md §7.3). See the Java class comment.

use super::chunk_surface::{self as cs, ChunkSurface};
use super::material::Material;
use super::surface_builder::Work;
use crate::habitat::{Habitat, HabitatBiome, Zone};
use crate::landscape::noise_quantile;
use crate::noise::Noise;

/// Wavelength of the micro-relief noise in blocks.
pub const WAVELENGTH: f64 = 4.5;

pub fn puddle_share(biome: HabitatBiome, zone: Zone) -> f64 {
    if zone == Zone::WILLOW_CARR {
        return 0.35;
    }
    match biome {
        HabitatBiome::ALDER_CARR => 0.20,
        HabitatBiome::RAISED_BOG => 0.15,
        HabitatBiome::FEN => 0.25,
        HabitatBiome::BOG_WOODLAND => 0.08,
        HabitatBiome::REEDBED => 0.35,
        HabitatBiome::WILLOW_POPLAR_FOREST => 0.05,
        _ => 0.0,
    }
}

pub fn hummock_share(biome: HabitatBiome, zone: Zone) -> f64 {
    if zone == Zone::WILLOW_CARR {
        return 0.0;
    }
    match biome {
        HabitatBiome::ALDER_CARR => 0.25,
        HabitatBiome::RAISED_BOG => 0.30,
        HabitatBiome::BOG_WOODLAND => 0.20,
        _ => 0.0,
    }
}

pub fn hummock(biome: HabitatBiome) -> Material {
    if biome == HabitatBiome::ALDER_CARR { Material::ROOTED_DIRT } else { Material::MOSS_BLOCK }
}

/// Quantile 0–1 of the micro-relief noise at a column.
pub fn quantile(noise: &Noise, x: i32, z: i32) -> f64 {
    noise_quantile(noise.at(x as f64, z as f64, WAVELENGTH))
}

pub(crate) fn apply(w: &mut Work, out: &mut ChunkSurface, noise: &Noise, min_x: i32, min_z: i32, max_y: i32) {
    let mut any = false;
    for i in 0..256 {
        w.micro_q[i] = -1.0;
        if w.wet(i) || (out.flags[i] & (cs::SHELF | cs::SHORE)) != 0 {
            continue;
        }
        let code = w.codes[i];
        let biome = Habitat::biome(code);
        let zone = Habitat::zone(code);
        let puddle = puddle_share(biome, zone);
        let hummock = hummock_share(biome, zone);
        if puddle == 0.0 && hummock == 0.0 {
            continue;
        }
        let v = quantile(noise, min_x + (i >> 4) as i32, min_z + (i & 15) as i32);
        if v < puddle {
            w.micro_q[i] = v;
            any = true;
        } else if v > 1.0 - hummock && out.top[i] < max_y {
            out.flags[i] |= cs::HUMMOCK;
        }
    }
    if any {
        for i in 0..256 {
            if w.micro_q[i] < 0.0 {
                continue;
            }
            out.flags[i] |= if can_hold(w, out, i) { cs::PUDDLE } else { cs::PUDDLE_MUD };
        }
        for i in 0..256 {
            if (out.flags[i] & cs::PUDDLE) != 0 {
                out.water_top[i] = out.top[i];
                out.top[i] -= 1;
            }
        }
    }
    for i in 0..256 {
        if (out.flags[i] & cs::HUMMOCK) != 0 {
            out.top[i] += 1;
        }
    }
}

fn can_hold(w: &mut Work, out: &ChunkSurface, i: usize) -> bool {
    let t = out.top[i];
    for dir in 0..4 {
        if let Some(n) = Work::neighbor(i, dir) {
            if !(!w.wet(n) && out.top[n] >= t) {
                return false;
            }
            continue;
        }
        if w.outside_safe_top(i, dir) < t {
            return false;
        }
    }
    true
}
