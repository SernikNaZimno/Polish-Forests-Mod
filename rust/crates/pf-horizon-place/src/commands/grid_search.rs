//! Step S9 (`GridSearch`): search for the nearest hit around an origin, for `find biome`, `find zone` and `find stand`.
//! A lattice around the origin is split into square cells, visited in rings of cells (Chebyshev distance) outwards; the
//! points of one ring are probed in parallel, one cell row per task. The spacing of the lattice grows with the distance
//! of the cell (the phases). A probe returns a hit near its lattice point (at most `reach` away) or `None`. The search
//! ends when no later ring can hold a nearer hit, so the result is the nearest hit of the probes (ties broken by
//! position), independent of the thread count. A search cancelled after its first hit returns that hit.

use super::parallel;
use pf_core::jmath;

/// A probe of a lattice point (x, z): a hit near it, or `None`.
pub type Probe<'a> = dyn Fn(f64, f64) -> Option<[f64; 2]> + Sync + 'a;

/// One cell row of a ring: the column x, the first z, the step and the number of points.
struct Row {
    x: f64,
    z0: f64,
    step: f64,
    n: i32,
}

/// The nearest hit [x, z], or `None` within the radius of the last phase.
///
/// `cell`: cell size (m), a multiple of every spacing; `phases`: [spacing, radius] with growing radius and spacing;
/// `reach`: largest distance between a lattice point and the hit its probe returns (m); `cancelled`: checked between
/// rings, true stops the search with the nearest hit so far.
pub fn nearest(
    cell: f64,
    phases: &[[f64; 2]],
    reach: f64,
    probe: &Probe,
    ox: f64,
    oz: f64,
    cancelled: &dyn Fn() -> bool,
) -> Option<[f64; 2]> {
    let max = phases[phases.len() - 1][1];
    let mut best: Option<[f64; 2]> = None;
    let mut best_d = f64::MAX;
    let mut ring: i32 = 0;
    loop {
        // The nearest point of the ring's cells lies at least (ring - 0.5) cells from the origin.
        let ring_min = jmath::max(0.0, (ring as f64 - 0.5) * cell);
        if ring_min > max || ring_min - reach > best_d {
            break;
        }
        if cancelled() {
            // A hit found before the cancellation is kept; only its nearness is unconfirmed.
            return best;
        }
        let mut rows = Vec::new();
        for i in -ring..=ring {
            for j in -ring..=ring {
                if i.abs().max(j.abs()) != ring {
                    continue;
                }
                let near = jmath::hypot(
                    jmath::max(0.0, i.abs() as f64 - 0.5) * cell,
                    jmath::max(0.0, j.abs() as f64 - 0.5) * cell,
                );
                let Some(phase) = phase_at(phases, near) else { continue };
                if near - reach > best_d {
                    continue;
                }
                let s = phase[0];
                let n = 1.max(jmath::round(cell / s) as i32);
                let step = cell / n as f64;
                let cx = ox + (i as f64 - 0.5) * cell;
                let cz = oz + (j as f64 - 0.5) * cell;
                for a in 0..n {
                    rows.push(Row { x: cx + (a as f64 + 0.5) * step, z0: cz + 0.5 * step, step, n });
                }
            }
        }
        let limit = jmath::min(best_d, max);
        let hits = parallel::map(rows.len(), &|r| row(&rows[r], probe, ox, oz, limit, reach));
        for h in hits.into_iter().flatten() {
            let d = jmath::hypot(h[0] - ox, h[1] - oz);
            if d < best_d || d == best_d && best.is_some_and(|b| h[0] < b[0] || h[0] == b[0] && h[1] < b[1]) {
                best_d = d;
                best = Some(h);
            }
        }
        ring += 1;
    }
    best
}

/// The nearest hit of the probes of one cell row, or `None`.
fn row(row: &Row, probe: &Probe, ox: f64, oz: f64, limit: f64, reach: f64) -> Option<[f64; 2]> {
    let x = row.x;
    let mut best = None;
    let mut best_d = limit;
    for b in 0..row.n {
        let z = row.z0 + b as f64 * row.step;
        if jmath::hypot(x - ox, z - oz) - reach > best_d {
            continue;
        }
        if let Some(h) = probe(x, z) {
            let d = jmath::hypot(h[0] - ox, h[1] - oz);
            if d < best_d || best.is_none() && d == best_d {
                best_d = d;
                best = Some(h);
            }
        }
    }
    best
}

fn phase_at(phases: &[[f64; 2]], distance: f64) -> Option<[f64; 2]> {
    phases.iter().copied().find(|p| distance <= p[1])
}
