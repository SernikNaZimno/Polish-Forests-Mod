//! `TransectPalettes`: palette transitions along a transect (step Z1, norm N15): the share of the columns of the band
//! of a transect whose ecotone code (with the world's [`ForestBlend`]) is the next forest of the sequence, by step, for
//! the tree stand and the ground layer, and the width of each transition (10–90% of the best-fitting logistic curve,
//! [`norms::fit_logistic`]; m·k). A pure function of the habitat codes (a sampler of the classifier), the world seed
//! and the blend.

use super::ecotone::{self, Layer, Region};
use super::forest_blend::{self, ForestBlend, Sampler, FORESTS, SHARES};
use crate::habitat::{Habitat, HabitatBiome};
use crate::jmath;
use crate::norms;
use std::collections::HashMap;

/// The transitions of a transect (see `TransectPalettes.Result`).
#[derive(Clone, Debug, PartialEq)]
pub struct TransectResult {
    pub tree_widths: Vec<f64>,
    pub ground_widths: Vec<f64>,
    pub tree_shares: Vec<f64>,
    pub ground_shares: Vec<f64>,
    pub field_widths: Vec<f64>,
}

/// The palette transitions of a transect from (x0, z0) to (x1, z1) (block centers) in `steps` steps: a column within
/// `band` blocks of the line belongs to the step nearest to its projection; `rank[i]` is the forest (index into
/// `sequence`) of step i or -1.
#[allow(clippy::too_many_arguments)]
pub fn of(
    sampler: &dyn Sampler,
    blend: Option<&ForestBlend>,
    world_seed: i64,
    k: f64,
    sequence: &[HabitatBiome],
    x0: f64,
    z0: f64,
    x1: f64,
    z1: f64,
    steps: usize,
    rank: &[i32],
    band: f64,
) -> TransectResult {
    let len = jmath::hypot(x1 - x0, z1 - z0);
    let ux = (x1 - x0) / len;
    let uz = (z1 - z0) / len;
    let step_length = len / steps as f64;
    let forests = sequence.len();
    let mut trees = vec![vec![0i32; forests]; steps + 1];
    let mut ground = vec![vec![0i32; forests]; steps + 1];
    let mut expected = vec![vec![0.0f64; forests]; steps + 1];
    let mut expected_columns = vec![0i32; steps + 1];
    let mut shares = [0.0f32; SHARES];
    let min_cx = ((jmath::min(x0, x1) - band - 1.0).floor() as i32).div_euclid(16);
    let max_cx = ((jmath::max(x0, x1) + band + 1.0).ceil() as i32).div_euclid(16);
    let min_cz = ((jmath::min(z0, z1) - band - 1.0).floor() as i32).div_euclid(16);
    let max_cz = ((jmath::max(z0, z1) + band + 1.0).ceil() as i32).div_euclid(16);
    let mut codes: HashMap<(i32, i32), Vec<i32>> = HashMap::new();
    let index_of = |b: HabitatBiome| sequence.iter().position(|&s| s == b).map_or(-1, |i| i as i32);
    for cx in min_cx..=max_cx {
        for cz in min_cz..=max_cz {
            let mx = ((cx << 4) + 8) as f64 - x0;
            let mz = ((cz << 4) + 8) as f64 - z0;
            let along = mx * ux + mz * uz;
            if (-mx * uz + mz * ux).abs() > band + 12.0 || along < -band - 12.0 || along > len + band + 12.0 {
                continue;
            }
            for dx in -1..=1 {
                for dz in -1..=1 {
                    codes.entry((cx + dx, cz + dz)).or_insert_with(|| classify(sampler, cx + dx, cz + dz));
                }
            }
            let mut chunks: [Option<&[i32]>; 9] = [None; 9];
            for dx in -1..=1i32 {
                for dz in -1..=1i32 {
                    chunks[((dx + 1) * 3 + dz + 1) as usize] = Some(codes[&(cx + dx, cz + dz)].as_slice());
                }
            }
            let region = Region::of(cx, cz, &chunks, k).with_blend(blend);
            let t = ecotone::effective(&region, Layer::TREES, world_seed, ecotone::TREES_SALT, 1);
            let g = ecotone::effective(&region, Layer::PLANTS, world_seed, ecotone::GROUND_SALT, ecotone::GROUND_PATCH);
            let warp = region.warp(world_seed);
            for i in 0..256usize {
                let dx = ((cx << 4) + (i >> 4) as i32) as f64 + 0.5 - x0;
                let dz = ((cz << 4) + (i & 15) as i32) as f64 + 0.5 - z0;
                let step = jmath::round((dx * ux + dz * uz) / step_length) as i32;
                if step < 0 || step > steps as i32 || (-dx * uz + dz * ux).abs() > band {
                    continue;
                }
                let step = step as usize;
                let a = index_of(Habitat::biome(t[i]));
                if a >= 0 {
                    trees[step][a as usize] += 1;
                }
                let b = index_of(Habitat::biome(g[i]));
                if b >= 0 {
                    ground[step][b as usize] += 1;
                }
                let own = region.at((i >> 4) as i32, (i & 15) as i32);
                if blend.is_some() && forest_blend::member(own) > 0 && index_of(Habitat::biome(own)) >= 0 {
                    region.blend_shares(
                        (cx << 4) + (i >> 4) as i32 + warp[2 * i] as i32,
                        (cz << 4) + (i & 15) as i32 + warp[2 * i + 1] as i32,
                        &mut shares,
                    );
                    let m = (forest_blend::member(own) - 1) as usize;
                    let total = forest_blend::pick_total(m, &shares);
                    let mut away = 0.0;
                    for f in 0..FORESTS.len() {
                        away += if forest_blend::blends(m, f) { shares[f] as f64 / total } else { 0.0 };
                    }
                    for f in 0..forests {
                        let fb = FORESTS.iter().position(|&x| x == sequence[f]);
                        expected[step][f] += match fb {
                            Some(fb) if fb == m => 1.0 - away,
                            Some(fb) if forest_blend::blends(m, fb) => shares[fb] as f64 / total,
                            _ => 0.0,
                        };
                    }
                    expected_columns[step] += 1;
                }
            }
        }
    }
    let mut first = vec![-1i32; forests];
    let mut last = vec![0i32; forests];
    for (i, &r) in rank.iter().enumerate().take(steps + 1) {
        if r >= 0 {
            let r = r as usize;
            if first[r] < 0 {
                first[r] = i as i32;
            }
            last[r] = i as i32;
        }
    }
    let mut tree_shares = vec![f64::NAN; steps + 1];
    let mut ground_shares = vec![f64::NAN; steps + 1];
    let mut tree_widths = vec![0.0; forests - 1];
    let mut ground_widths = vec![0.0; forests - 1];
    let mut field_widths = vec![f64::NAN; forests - 1];
    for r in 0..forests - 1 {
        if first[r] < 0 || first[r + 1] < 0 {
            tree_widths[r] = f64::NAN;
            ground_widths[r] = f64::NAN;
            continue;
        }
        let from = ((first[r] + last[r]) / 2) as usize;
        let to = ((first[r + 1] + last[r + 1]) / 2) as usize;
        tree_widths[r] = width(&trees, r, from, to, &mut tree_shares, step_length, k);
        ground_widths[r] = width(&ground, r, from, to, &mut ground_shares, step_length, k);
        if blend.is_some() {
            let mut share = vec![f64::NAN; steps + 1];
            for i in from..=to {
                let n = expected[i][r] + expected[i][r + 1];
                if expected_columns[i] > 0 && n > 0.0 {
                    share[i] = 100.0 * expected[i][r + 1] / n;
                }
            }
            field_widths[r] = 2.0 * 9.0f64.ln() * norms::fit_logistic(&share, from, to, 0.0, 100.0)[0] * step_length / k;
        }
    }
    TransectResult { tree_widths, ground_widths, tree_shares, ground_shares, field_widths }
}

fn width(counts: &[Vec<i32>], r: usize, from: usize, to: usize, shares: &mut [f64], step_length: f64, k: f64) -> f64 {
    let mut share = vec![f64::NAN; counts.len()];
    for i in from..=to {
        let n = counts[i][r] + counts[i][r + 1];
        if n > 0 {
            share[i] = 100.0 * counts[i][r + 1] as f64 / n as f64;
            shares[i] = share[i] / 100.0;
        }
    }
    let fit = norms::fit_logistic(&share, from, to, 0.0, 100.0);
    2.0 * 9.0f64.ln() * fit[0] * step_length / k
}

fn classify(sampler: &dyn Sampler, cx: i32, cz: i32) -> Vec<i32> {
    (0..256).map(|i| sampler.code((cx << 4) + (i >> 4), (cz << 4) + (i & 15))).collect()
}
