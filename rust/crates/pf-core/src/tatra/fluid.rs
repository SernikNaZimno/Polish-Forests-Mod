//! `FluidSim`: a conservative model of the flow of vanilla water that decides whether a planned piece of water stays
//! where it is put. Water over a free cell flows only down (and sideways too beside three sources); water over a solid
//! cell, and a source, flows sideways with one less; a flowing cell between two sources over a solid or a source becomes
//! a source. The result is a monotone closure, so it does not depend on the order Java's hash sets are walked in.

use super::{cell_x, cell_y, cell_z, pack, Piece, Placement, Read, TerrainView, DX, DZ};
use std::collections::{HashMap, HashSet, VecDeque};

const NEIGHBORS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// Whether the water of `plan` stays in its own cells over `terrain`.
pub fn contained(terrain: &mut dyn TerrainView, plan: &[Placement]) -> Read<bool> {
    Ok(stray(terrain, plan)? == 0)
}

struct Cells {
    water: HashSet<i64>,
    added: HashSet<i64>,
    carved: HashSet<i64>,
}

impl Cells {
    fn solid(&self, t: &mut dyn TerrainView, x: i32, y: i32, z: i32) -> Read<bool> {
        if y < t.min_y() {
            return Ok(true);
        }
        let k = pack(x, y, z);
        if self.water.contains(&k) {
            return Ok(false);
        }
        if self.added.contains(&k) {
            return Ok(true);
        }
        Ok(!self.carved.contains(&k) && t.solid(x, y, z)?)
    }
}

/// Number of cells the water of the plan reaches beyond its own water cells (-1: it touches other fluid).
pub fn stray(terrain: &mut dyn TerrainView, plan: &[Placement]) -> Read<i32> {
    let mut cells = Cells { water: HashSet::new(), added: HashSet::new(), carved: HashSet::new() };
    let mut sources: HashSet<i64> = HashSet::new();
    // Insertion order of the water cells and sources: the reads below happen in a fixed order.
    let mut water_order = Vec::new();
    let mut source_order = Vec::new();
    for p in plan {
        let k = p.key();
        if p.piece.water() {
            if cells.water.insert(k) {
                water_order.push(k);
            }
            if p.piece == Piece::Source && sources.insert(k) {
                source_order.push(k);
            }
        } else if p.piece == Piece::Air {
            cells.carved.insert(k);
        } else {
            cells.added.insert(k);
        }
    }
    if cells.water.is_empty() {
        return Ok(0);
    }
    for &k in &water_order {
        let (x, y, z) = (cell_x(k), cell_y(k), cell_z(k));
        for n in NEIGHBORS {
            let m = pack(x + n[0], y + n[1], z + n[2]);
            if !cells.water.contains(&m)
                && !cells.carved.contains(&m)
                && !cells.added.contains(&m)
                && terrain.fluid(x + n[0], y + n[1], z + n[2])?
            {
                return Ok(-1);
            }
        }
    }
    let mut amount: HashMap<i64, i32> = HashMap::new();
    let mut order: Vec<i64> = Vec::new();
    let mut queue: VecDeque<i64> = VecDeque::new();
    for &s in &source_order {
        amount.insert(s, 8);
        order.push(s);
        queue.push_back(s);
    }
    let mut changed = true;
    while changed {
        changed = false;
        while let Some(c) = queue.pop_front() {
            let a = amount[&c];
            let (x, y, z) = (cell_x(c), cell_y(c), cell_z(c));
            let below = pack(x, y - 1, z);
            let below_solid = cells.solid(terrain, x, y - 1, z)?;
            let below_source = sources.contains(&below);
            if !below_solid && !below_source {
                add(&mut amount, &mut order, &mut queue, below, 8);
                if source_neighbors(&sources, x, y, z) >= 3 {
                    sides(terrain, &cells, &mut amount, &mut order, &mut queue, x, y, z, a)?;
                }
            } else if sources.contains(&c) || below_solid {
                sides(terrain, &cells, &mut amount, &mut order, &mut queue, x, y, z, a)?;
            }
        }
        let snapshot = order.clone();
        for c in snapshot {
            if sources.contains(&c) {
                continue;
            }
            let (x, y, z) = (cell_x(c), cell_y(c), cell_z(c));
            if source_neighbors(&sources, x, y, z) >= 2
                && (cells.solid(terrain, x, y - 1, z)? || sources.contains(&pack(x, y - 1, z)))
            {
                sources.insert(c);
                amount.insert(c, 8);
                queue.push_back(c);
                changed = true;
            }
        }
    }
    Ok(amount.keys().filter(|k| !cells.water.contains(k)).count() as i32)
}

fn source_neighbors(sources: &HashSet<i64>, x: i32, y: i32, z: i32) -> i32 {
    (0..4).filter(|&d| sources.contains(&pack(x + DX[d], y, z + DZ[d]))).count() as i32
}

#[allow(clippy::too_many_arguments)]
fn sides(
    t: &mut dyn TerrainView,
    cells: &Cells,
    amount: &mut HashMap<i64, i32>,
    order: &mut Vec<i64>,
    queue: &mut VecDeque<i64>,
    x: i32,
    y: i32,
    z: i32,
    a: i32,
) -> Read<()> {
    let next = a - 1;
    if next < 1 {
        return Ok(());
    }
    for d in 0..4 {
        let (nx, nz) = (x + DX[d], z + DZ[d]);
        if !cells.solid(t, nx, y, nz)? {
            add(amount, order, queue, pack(nx, y, nz), next);
        }
    }
    Ok(())
}

fn add(amount: &mut HashMap<i64, i32>, order: &mut Vec<i64>, queue: &mut VecDeque<i64>, cell: i64, a: i32) {
    match amount.get(&cell) {
        Some(&old) if old >= a => {}
        Some(_) => {
            amount.insert(cell, a);
            queue.push_back(cell);
        }
        None => {
            amount.insert(cell, a);
            order.push(cell);
            queue.push_back(cell);
        }
    }
}
