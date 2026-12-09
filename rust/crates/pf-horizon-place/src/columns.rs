//! Block runs of the surface plan: what the generator writes into a chunk, and the far-terrain (LOD) columns, without
//! asking `ChunkSurface::material` once per block where a whole section is one rock (Java `fill()`'s uniform
//! sections).

use pf_core::surface::Material;
use pf_core::surface::chunk_surface::{ChunkSurface, uniform_rock};

/// A vertical run of one material in a column: `len` blocks from `top` down (inclusive).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub top: i32,
    pub len: i32,
    pub material: Material,
}

impl Run {
    /// The lowest block of the run.
    pub fn bottom(&self) -> i32 {
        self.top - self.len + 1
    }
}

/// The non-air runs of column `i` from the top of the plan down to `min_y`, merged where one material continues.
/// `bounds` is [`ChunkSurface::rock_bounds`] (computed once per chunk).
pub fn column_runs(surface: &ChunkSurface, bounds: &[i32; 5], i: usize, min_y: i32, max_y: i32) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let top = surface.top(i).max(surface.water_top(i)).min(max_y);
    let push = |runs: &mut Vec<Run>, y_top: i32, len: i32, m: Material| {
        if m == Material::AIR || len <= 0 {
            return;
        }
        if let Some(last) = runs.last_mut()
            && last.material == m
            && last.bottom() == y_top + 1
        {
            last.len += len;
            return;
        }
        runs.push(Run { top: y_top, len, material: m });
    };
    let mut y = top;
    while y >= min_y {
        let y0 = y.div_euclid(16) * 16;
        // A whole section of one rock: one run to its bottom.
        if y == y0 + 15
            && let Some(rock) = uniform_rock(y0, bounds)
        {
            let bottom = y0.max(min_y);
            push(&mut runs, y, y - bottom + 1, rock);
            y = bottom - 1;
            continue;
        }
        push(&mut runs, y, 1, surface.material(i, y));
        y -= 1;
    }
    runs
}

/// The material of every block of column `i` in `min_y..=top` (for tests and diagnostics).
pub fn column_materials(surface: &ChunkSurface, i: usize, min_y: i32, max_y: i32) -> Vec<(i32, Material)> {
    let top = surface.top(i).max(surface.water_top(i)).min(max_y);
    (min_y..=top).rev().map(|y| (y, surface.material(i, y))).collect()
}

/// The far-terrain view of a column: the exclusive top face of its ground, its top material, and the exclusive top
/// face of its water with the water's material when the column is wet (Horizon `SurfaceSample`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SurfaceColumn {
    pub height: i32,
    pub top: Material,
    pub water: Option<i32>,
}

pub fn surface_column(surface: &ChunkSurface, i: usize, max_y: i32) -> SurfaceColumn {
    let t = surface.top(i).min(max_y);
    SurfaceColumn {
        height: t + 1,
        top: surface.material(i, t),
        water: surface.wet(i).then(|| surface.water_top(i).min(max_y) + 1),
    }
}
