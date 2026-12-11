//! The plans of the Tatra details: `WaterPlan` (waterfall, karst spring), `MouthPlan` (cave mouth), `HutPlan` (shepherd's
//! hut) and `BoulderPlan`.

use super::{contained, fits, opposite, right, Piece, Placement, PlanBuilder, Read, TerrainView, DX, DZ};
use crate::jmath;
use crate::noise::mix;

/// A number in [0, 1) from the seed and two integers (`WaterPlan.unit`).
pub fn unit(seed: i64, a: i32, b: i32) -> f64 {
    let inner = mix((a as i64).wrapping_mul(0x632B_E59B_D9B4_E019u64 as i64).wrapping_add((b as i64).wrapping_mul(0x8515_7AF5)));
    ((mix(seed ^ inner) as u64 >> 11) as f64) * (1.0 / (1u64 << 53) as f64)
}

// ------------------------------------------------------------------ WaterPlan

/// Search radius around the anchor (blocks).
pub const WATER_REACH: i32 = 8;
pub const MIN_FALL: i32 = 5;
pub const MAX_FALL: i32 = 24;
const MIN_NATURAL: i32 = 2;
const MAX_EXTRA: i32 = 3;
const SPRING_RANGE: i32 = 2;
const LINING: i32 = 3;
/// How many of the best waterfall candidates the flow model is asked about.
const TRIES: i32 = 8;

/// `WaterPlan.Plan`: the placements, the anchor cell (the lip or the pool), its fall (0 for a spring) and sources.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterPlanResult {
    pub placements: Vec<Placement>,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub fall: i32,
    pub sources: i32,
}

/// The best waterfall within the reach of the anchor, or None.
pub fn waterfall(t: &mut dyn TerrainView, ax: i32, az: i32, seed: i64) -> Read<Option<WaterPlanResult>> {
    let mut scored: Vec<(WaterPlanResult, f64)> = Vec::new();
    for dx in -WATER_REACH..=WATER_REACH {
        for dz in -WATER_REACH..=WATER_REACH {
            if dx * dx + dz * dz > WATER_REACH * WATER_REACH {
                continue;
            }
            let (lx, lz) = (ax + dx, az + dz);
            for d in 0..4 {
                if let Some(p) = waterfall_at(t, lx, lz, d)? {
                    let score = (p.fall.min(14) * 10) as f64 - 0.4 * p.placements.len() as f64
                        + 3.0 * unit(seed, lx * 4 + d as i32, lz);
                    scored.push((p, score));
                }
            }
        }
    }
    // List.sort is stable: ties keep the order of the scan; `Double.compare` orders like `total_cmp` (-0.0 < 0.0).
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut tries = 0;
    for (plan, _) in scored {
        if !fits(t, &plan.placements, false)? {
            continue;
        }
        if contained(t, &plan.placements)? {
            return Ok(Some(plan));
        }
        tries += 1;
        if tries >= TRIES {
            break;
        }
    }
    Ok(None)
}

/// The waterfall with its lip at column (lx, lz) over the drop in direction `d`, or None.
pub fn waterfall_at(t: &mut dyn TerrainView, lx: i32, lz: i32, d: usize) -> Read<Option<WaterPlanResult>> {
    let top = t.top(lx, lz)?;
    let (ox, oz) = (lx + DX[d], lz + DZ[d]);
    let (px, pz) = (DX[right(d)], DZ[right(d)]);
    if top - t.top(ox, oz)? < 1 {
        return Ok(None);
    }
    let mut pool = Vec::with_capacity(6);
    for a in 0..=1 {
        for b in -1..=1 {
            pool.push([ox + a * DX[d] + b * px, oz + a * DZ[d] + b * pz]);
        }
    }
    let mut ground = i32::MAX;
    for a in -1..=2 {
        for b in -2..=2 {
            ground = ground.min(t.top(ox + a * DX[d] + b * px, oz + a * DZ[d] + b * pz)?);
        }
    }
    let natural = top - ground;
    let extra = (MIN_FALL - natural).max(0);
    let level = ground - extra;
    let fall = top - level;
    if natural < MIN_NATURAL || extra > MAX_EXTRA || fall > MAX_FALL {
        return Ok(None);
    }
    if !t.solid(lx, top, lz)? || !t.solid(lx, top - 1, lz)? {
        return Ok(None);
    }
    let mut plan = PlanBuilder::new();
    let o_top = t.top(ox, oz)?;
    for y in level + 1..=top {
        if y > o_top && t.solid(ox, y, oz)? {
            return Ok(None);
        }
    }
    let lining = [[lx - DX[d], lz - DZ[d]], [lx + px, lz + pz], [lx - px, lz - pz]];
    for c in lining {
        let ct = t.top(c[0], c[1])?;
        if top - ct > LINING {
            return Ok(None);
        }
        for y in ct.max(level) + 1..=top {
            if !t.solid(c[0], y, c[1])? {
                plan.set(c[0], y, c[1], Piece::Rock);
            }
        }
        if !t.solid(c[0], top, c[1])? {
            plan.set(c[0], top, c[1], Piece::Rock);
        }
    }
    plan.set(lx, top, lz, Piece::Source);
    plan.set(ox, top, oz, Piece::FlowLip);
    for y in level + 1..top {
        plan.set(ox, y, oz, Piece::Fall);
    }
    let mut sources = 1;
    for c in pool {
        let ct = t.top(c[0], c[1])?;
        for y in level + 1..=ct {
            if !(c[0] == ox && c[1] == oz) {
                plan.set(c[0], y, c[1], Piece::Air);
            }
        }
        plan.set(c[0], level, c[1], Piece::Source);
        plan.set(c[0], level - 1, c[1], Piece::Source);
        sources += 2;
    }
    Ok(Some(WaterPlanResult { placements: plan.build(), x: lx, y: top, z: lz, fall, sources }))
}

/// The best spring pool within the reach of the anchor, or None.
pub fn spring(t: &mut dyn TerrainView, ax: i32, az: i32, seed: i64) -> Read<Option<WaterPlanResult>> {
    let mut best = None;
    let mut best_score = f64::NEG_INFINITY;
    let shape = (unit(seed, 11, 13) * 3.0) as i32;
    let w = if shape == 0 { 2 } else { 3 };
    let h = if shape == 2 { 3 } else { 2 };
    let mut dx = -WATER_REACH;
    while dx <= WATER_REACH {
        let mut dz = -WATER_REACH;
        while dz <= WATER_REACH {
            let (x0, z0) = (ax + dx, az + dz);
            let mut level = i32::MAX;
            let mut high = i32::MIN;
            for x in x0 - 1..=x0 + w {
                for z in z0 - 1..=z0 + h {
                    let ct = t.top(x, z)?;
                    level = level.min(ct);
                    if x >= x0 && x < x0 + w && z >= z0 && z < z0 + h {
                        high = high.max(ct);
                    }
                }
            }
            if high - level <= SPRING_RANGE {
                let mut plan = PlanBuilder::new();
                let mut sources = 0;
                for x in x0..x0 + w {
                    for z in z0..z0 + h {
                        for y in level + 1..=t.top(x, z)? {
                            plan.set(x, y, z, Piece::Air);
                        }
                        plan.set(x, level, z, Piece::Source);
                        plan.set(x, level - 1, z, Piece::Source);
                        sources += 2;
                    }
                }
                let placements = plan.build();
                let score = (-(high - level) * 4) as f64 - 0.1 * (dx * dx + dz * dz) as f64 / WATER_REACH as f64
                    + unit(seed, dx, dz);
                if score > best_score && fits(t, &placements, false)? && contained(t, &placements)? {
                    best_score = score;
                    best = Some(WaterPlanResult { placements, x: x0, y: level, z: z0, fall: 0, sources });
                }
            }
            dz += 2;
        }
        dx += 2;
    }
    Ok(best)
}

// ------------------------------------------------------------------ MouthPlan

pub const MAX_PORTAL: i32 = 6;
pub const MIN_TUNNEL: i32 = 6;
pub const MAX_TUNNEL: i32 = 7;
/// Rock over the roof of the tunnel (blocks).
pub const ROOF: i32 = 2;
/// Search radius of the foot column around the anchor (blocks).
pub const MOUTH_REACH: i32 = 3;
const HEIGHT: i32 = 3;
const NEIGHBORS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// `MouthPlan.Plan`: the placements, the floor cell of the entrance, the direction the mouth faces, the tunnel length and
/// blocks cut.
#[derive(Clone, Debug, PartialEq)]
pub struct MouthPlanResult {
    pub placements: Vec<Placement>,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub facing: i32,
    pub length: i32,
    pub cut: i32,
}

/// The best mouth within the reach of the anchor, or None.
pub fn mouth(t: &mut dyn TerrainView, ax: i32, az: i32, seed: i64) -> Read<Option<MouthPlanResult>> {
    let mut best = None;
    let mut best_score = f64::NEG_INFINITY;
    for dx in -MOUTH_REACH..=MOUTH_REACH {
        for dz in -MOUTH_REACH..=MOUTH_REACH {
            for d in 0..4 {
                let Some(p) = mouth_at(t, ax + dx, az + dz, d, seed)? else {
                    continue;
                };
                let score = p.cut as f64 * 0.2 - jmath::hypot(dx as f64, dz as f64)
                    + 3.0 * unit(seed, (ax + dx) * 4 + d as i32, az + dz);
                if score > best_score {
                    best_score = score;
                    best = Some(p);
                }
            }
        }
    }
    Ok(best)
}

/// The mouth with its foot at column (px, pz) looking outward in direction `d`, or None.
pub fn mouth_at(t: &mut dyn TerrainView, px: i32, pz: i32, d: usize, seed: i64) -> Read<Option<MouthPlanResult>> {
    let u = opposite(d);
    let (ux, uz) = (DX[u], DZ[u]);
    let (sx, sz) = (DX[right(u)], DZ[right(u)]);
    let fy = t.top(px, pz)?;
    if !t.solid(px, fy, pz)? || t.fluid(px, fy + 1, pz)? {
        return Ok(None);
    }
    let mut j0 = 0;
    while !covered(t, px + ux * j0, pz + uz * j0, sx, sz, fy)? {
        j0 += 1;
        if j0 > MAX_PORTAL {
            return Ok(None);
        }
    }
    let mut plan = PlanBuilder::new();
    for j in 0..j0 {
        let (x, z) = (px + ux * j, pz + uz * j);
        if !t.solid(x, fy, z)? {
            return Ok(None);
        }
        for b in -1..=1 {
            let (cx, cz) = (x + b * sx, z + b * sz);
            let ct = t.top(cx, cz)?;
            let mut y = fy + 1;
            while y <= ct {
                if !cut(t, &mut plan, cx, y, cz)? {
                    return Ok(None);
                }
                y += 1;
            }
        }
    }
    let tunnel = MIN_TUNNEL + (unit(seed, px * 4 + d as i32, pz + 5) * (MAX_TUNNEL - MIN_TUNNEL + 1) as f64) as i32;
    let mut lateral: i32 = 0;
    let mut cx = px + ux * j0;
    let mut cz = pz + uz * j0;
    for i in 0..tunnel {
        if i > 0 {
            cx += ux;
            cz += uz;
            if i % 3 == 0 {
                let r = unit(seed, i * 17 + px, pz + d as i32);
                let step = if r < 0.3 {
                    -1
                } else if r > 0.7 {
                    1
                } else {
                    0
                };
                if (lateral + step).abs() <= 1 {
                    lateral += step;
                    cx += step * sx;
                    cz += step * sz;
                }
            }
        }
        if !column(t, &mut plan, cx, cz, fy + 1, fy + HEIGHT)?
            || !column(t, &mut plan, cx + sx, cz + sz, fy + 1, fy + HEIGHT - 1)?
            || !column(t, &mut plan, cx - sx, cz - sz, fy + 1, fy + HEIGHT - 1)?
        {
            return Ok(None);
        }
    }
    let (chx, chz) = (cx + 2 * ux, cz + 2 * uz);
    let mut with_chamber = plan.clone();
    let mut chamber_ok = true;
    'outer: for dx in -2..=2 {
        for dz in -2..=2 {
            let mut lo = 2;
            let mut hi = -2;
            for dy in -1..=1 {
                if dx * dx + dz * dz + dy * dy * 3 <= 6 {
                    lo = lo.min(dy);
                    hi = hi.max(dy);
                }
            }
            if lo <= hi {
                chamber_ok = column(t, &mut with_chamber, chx + dx, chz + dz, fy + 2 + lo, fy + 2 + hi)?;
                if !chamber_ok {
                    break 'outer;
                }
            }
        }
    }
    let used = if chamber_ok { &with_chamber } else { &plan };
    let placements = used.build();
    let cut_count = placements.iter().filter(|p| p.piece == Piece::Air).count() as i32;
    if cut_count < 25 {
        return Ok(None);
    }
    Ok(if fits(t, &placements, true)? {
        Some(MouthPlanResult { placements, x: px, y: fy + 1, z: pz, facing: d as i32, length: tunnel, cut: cut_count })
    } else {
        None
    })
}

/// Whether the rock covers the passage at the column: the roof over its top, also beside it.
fn covered(t: &mut dyn TerrainView, x: i32, z: i32, sx: i32, sz: i32, fy: i32) -> Read<bool> {
    Ok(t.top(x, z)? >= fy + HEIGHT + ROOF
        && t.top(x + sx, z + sz)? >= fy + HEIGHT - 1 + ROOF
        && t.top(x - sx, z - sz)? >= fy + HEIGHT - 1 + ROOF)
}

/// Cuts the cell of the open portal: a solid cell becomes air; no fluid next to it.
fn cut(t: &mut dyn TerrainView, plan: &mut PlanBuilder, x: i32, y: i32, z: i32) -> Read<bool> {
    for n in NEIGHBORS {
        if t.fluid(x + n[0], y + n[1], z + n[2])? {
            return Ok(false);
        }
    }
    if t.solid(x, y, z)? {
        plan.set(x, y, z, Piece::Air);
    }
    Ok(true)
}

/// Cuts the cells from `lo` to `hi` of a column: rock under the lowest one and the roof over the highest, no fluid next
/// to any of them.
fn column(t: &mut dyn TerrainView, plan: &mut PlanBuilder, x: i32, z: i32, lo: i32, hi: i32) -> Read<bool> {
    if !t.solid(x, lo - 1, z)? {
        return Ok(false);
    }
    for r in 1..=ROOF {
        if !t.solid(x, hi + r, z)? && !plan.has(x, hi + r, z) {
            return Ok(false);
        }
    }
    for y in lo..=hi {
        for n in NEIGHBORS {
            if t.fluid(x + n[0], y + n[1], z + n[2])? {
                return Ok(false);
            }
        }
        if t.solid(x, y, z)? {
            plan.set(x, y, z, Piece::Air);
        }
    }
    Ok(true)
}

// ------------------------------------------------------------------ HutPlan

pub const HUT_WIDTH: i32 = 5;
pub const HUT_LENGTH: i32 = 6;
pub const MAX_RANGE: i32 = 3;
pub const MAX_STEP: i32 = 2;
pub const HUT_REACH: i32 = 8;

/// `HutPlan.Plan`: the placements, the floor level, the direction the door faces and the range of the ground under it.
#[derive(Clone, Debug, PartialEq)]
pub struct HutPlanResult {
    pub placements: Vec<Placement>,
    pub x: i32,
    pub floor: i32,
    pub z: i32,
    pub facing: i32,
    pub range: i32,
}

/// The best hut within the reach of the anchor, or None.
pub fn hut(t: &mut dyn TerrainView, ax: i32, az: i32, seed: i64) -> Read<Option<HutPlanResult>> {
    let mut best = None;
    let mut best_score = f64::NEG_INFINITY;
    for f in 0..4usize {
        let vdir = opposite(f);
        let pdir = right(f);
        for dx in -HUT_REACH..=HUT_REACH {
            for dz in -HUT_REACH..=HUT_REACH {
                let (cx, cz) = (ax + dx, az + dz);
                let ox = cx - 2 * DX[pdir] - 2 * DX[vdir];
                let oz = cz - 2 * DZ[pdir] - 2 * DZ[vdir];
                let mut lo = i32::MAX;
                let mut hi = i32::MIN;
                let mut front = 0.0f64;
                let mut back = 0.0f64;
                let mut ok = true;
                'scan: for u in -1..=HUT_WIDTH {
                    for v in -1..=HUT_LENGTH {
                        let x = ox + u * DX[pdir] + v * DX[vdir];
                        let z = oz + u * DZ[pdir] + v * DZ[vdir];
                        let top = t.top(x, z)?;
                        if !t.solid(x, top, z)? || t.fluid(x, top, z)? || t.fluid(x, top + 1, z)? {
                            ok = false;
                            break 'scan;
                        }
                        lo = lo.min(top);
                        hi = hi.max(top);
                        if v <= 0 {
                            front += top as f64;
                        } else if v >= HUT_LENGTH - 1 {
                            back += top as f64;
                        }
                        if u >= 0 && v >= 0 && u < HUT_WIDTH && v < HUT_LENGTH {
                            let step_u = u > 0 && (top - t.top(x - DX[pdir], z - DZ[pdir])?).abs() > MAX_STEP;
                            let step_v = !step_u && v > 0 && (top - t.top(x - DX[vdir], z - DZ[vdir])?).abs() > MAX_STEP;
                            if step_u || step_v {
                                // Java clears `ok` and leaves the inner loop at its next test.
                                ok = false;
                                break 'scan;
                            }
                        }
                    }
                }
                if !ok || hi - lo > MAX_RANGE {
                    continue;
                }
                let score = (-(hi - lo) * 10) as f64 - jmath::hypot(dx as f64, dz as f64)
                    + if front <= back { 2.0 } else { 0.0 }
                    + unit(seed, f as i32 * 97 + dx, dz);
                if score > best_score {
                    let p = hut_plan(t, ox, oz, f, hi - lo)?;
                    if fits(t, &p.placements, false)? {
                        best_score = score;
                        best = Some(p);
                    }
                }
            }
        }
    }
    Ok(best)
}

/// The hut with its local (0, 0) at (ox, oz), door facing `f` (`HutPlan.build`).
pub fn hut_plan(t: &mut dyn TerrainView, ox: i32, oz: i32, f: usize, range: i32) -> Read<HutPlanResult> {
    let vdir = opposite(f);
    let pdir = right(f);
    let mut floor = i32::MIN;
    for u in 0..HUT_WIDTH {
        for v in 0..HUT_LENGTH {
            floor = floor.max(t.top(ox + u * DX[pdir] + v * DX[vdir], oz + u * DZ[pdir] + v * DZ[vdir])?);
        }
    }
    let mut plan = PlanBuilder::new();
    for u in 0..HUT_WIDTH {
        for v in 0..HUT_LENGTH {
            let x = ox + u * DX[pdir] + v * DX[vdir];
            let z = oz + u * DZ[pdir] + v * DZ[vdir];
            for y in t.top(x, z)? + 1..floor {
                plan.set(x, y, z, Piece::Rock);
            }
            plan.set(x, floor, z, Piece::Planks);
            for h in 1..=4 {
                plan.set(x, floor + h, z, Piece::Air);
            }
        }
    }
    let axis = if vdir == 1 || vdir == 3 { 0 } else { 1 };
    let put = |plan: &mut PlanBuilder, u: i32, v: i32, y: i32, piece: Piece, param: i32| {
        plan.set_param(ox + u * DX[pdir] + v * DX[vdir], y, oz + u * DZ[pdir] + v * DZ[vdir], piece, param);
    };
    for v in 0..HUT_LENGTH {
        put(&mut plan, 0, v, floor + 1, Piece::Stairs, pdir as i32);
        put(&mut plan, 4, v, floor + 1, Piece::Stairs, opposite(pdir) as i32);
        put(&mut plan, 1, v, floor + 2, Piece::Stairs, pdir as i32);
        put(&mut plan, 3, v, floor + 2, Piece::Stairs, opposite(pdir) as i32);
        put(&mut plan, 2, v, floor + 3, Piece::Log, axis);
    }
    for u in 1..=3 {
        put(&mut plan, u, HUT_LENGTH - 1, floor + 1, Piece::Planks, 0);
    }
    put(&mut plan, 2, HUT_LENGTH - 1, floor + 2, Piece::Planks, 0);
    put(&mut plan, 1, 0, floor + 1, Piece::Planks, 0);
    put(&mut plan, 3, 0, floor + 1, Piece::Planks, 0);
    put(&mut plan, 1, HUT_LENGTH - 2, floor + 1, Piece::Hay, 0);
    put(&mut plan, 3, HUT_LENGTH - 2, floor + 1, Piece::Hay, 0);
    let cx = ox + 2 * DX[pdir] + 2 * DX[vdir];
    let cz = oz + 2 * DZ[pdir] + 2 * DZ[vdir];
    Ok(HutPlanResult { placements: plan.build(), x: cx, floor, z: cz, facing: f as i32, range })
}

// ------------------------------------------------------------------ BoulderPlan

pub const MAX_RADIUS: i32 = 3;

/// `BoulderPlan.boulder`: the boulder standing on the ground block `ground_top` of column (x, z); `lichens` is the share
/// of the top blocks that get a lichen carpet, in percent.
pub fn boulder(seed: i64, x: i32, ground_top: i32, z: i32, radius: i32, lichens: i32) -> Vec<Placement> {
    let mut plan = PlanBuilder::new();
    let cy = ground_top + radius - 1;
    for dx in -radius..=radius {
        for dz in -radius..=radius {
            for dy in -radius..=radius {
                let y = cy + dy;
                if y < ground_top - 1 {
                    continue;
                }
                let d = ((dx * dx + dz * dz) as f64 + (dy * dy) as f64 * 1.44).sqrt();
                let limit = radius as f64 + 0.2 + 0.5 * (unit(seed, dx * 31 + dy, dz) - 0.5);
                if d <= limit {
                    plan.set(x + dx, y, z + dz, Piece::Rock);
                }
            }
        }
    }
    for p in plan.build() {
        if !plan.has(p.x, p.y + 1, p.z) && unit(seed ^ 0x51ED, p.x, p.z) * 100.0 < lichens as f64 {
            let segments = 2 + (unit(seed ^ 0x7A11, p.x, p.z) * 3.0) as i32;
            plan.set_param(p.x, p.y + 1, p.z, Piece::Lichen, segments);
        }
    }
    plan.build()
}
