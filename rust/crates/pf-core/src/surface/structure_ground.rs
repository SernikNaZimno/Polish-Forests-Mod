//! `StructureGround` (step S8): the ground under and around structure pieces on the column tops of the plan, and the
//! vegetation mask of the pieces.
//!
//! - **Beard.** Under a piece the vanilla beard adapts (`beard_thin`, `beard_box`: rigid pool pieces and pieces that are
//!   not pool elements) the top ground block is `ground_y − 1`; around it, up to [`BEARD_RADIUS`] blocks, the ground is
//!   filled or cut to at most one block per block of (Euclidean) distance. Contradicting pieces: the nearest decides. A
//!   piece whose ground lies more than [`MAX_ADJUST`] blocks from the top is skipped.
//! - **Vegetation mask.** Per column the Chebyshev distance to the nearest building piece (high nibble) and to any piece
//!   (low nibble), capped at [`FAR`]; a building counts only when its box reaches the surface.

use super::chunk_surface::ChunkSurface;

/// Horizontal reach of the beard around a footprint (blocks), the vanilla kernel radius.
pub const BEARD_RADIUS: i32 = 12;
/// Largest change of a column top by the beard (blocks).
pub const MAX_ADJUST: i32 = 24;
/// Distance of a column without a piece nearby in the mask (and the cap).
pub const FAR: i32 = 15;
const MASK_BELOW: i32 = 3;
const MASK_ABOVE: i32 = 32;

/// A mask entry of a column with no piece nearby.
pub const NO_PIECES: u8 = (FAR << 4 | FAR) as u8;

/// A structure piece: its box, the Y of its ground (the first block above the ground), whether the beard adapts the
/// ground under it and whether it is a building (rigid) piece for the mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub ground_y: i32,
    pub beard: bool,
    pub building: bool,
}

impl Piece {
    fn distances(&self, x: i32, z: i32) -> (i32, i32) {
        let dx = 0.max((self.min[0] - x).max(x - self.max[0]));
        let dz = 0.max((self.min[2] - z).max(z - self.max[2]));
        (dx, dz)
    }
}

/// `StructureGround.apply`: the beard of the pieces on the plan of the chunk at (min_x, min_z) and the vegetation mask
/// (index x · 16 + z), or none without pieces.
pub fn apply(surface: &mut ChunkSurface, pieces: &[Piece], min_x: i32, min_z: i32) -> Option<[u8; 256]> {
    if pieces.is_empty() {
        return None;
    }
    let mut mask = [0u8; 256];
    for (i, entry) in mask.iter_mut().enumerate() {
        let x = min_x + (i >> 4) as i32;
        let z = min_z + (i & 15) as i32;
        let top = surface.top(i);
        let (mut building, mut any) = (FAR, FAR);
        let (mut lo, mut hi) = (i32::MIN, i32::MAX);
        let mut nearest = f64::MAX;
        let (mut nearest_lo, mut nearest_hi) = (0, 0);
        for p in pieces {
            let (dx, dz) = p.distances(x, z);
            // A street follows the ground (terrain matching), so its box need not hold the column top.
            if !p.building || reaches_surface(p, top) {
                let d = dx.max(dz);
                any = any.min(d);
                if p.building {
                    building = building.min(d);
                }
            }
            if !p.beard {
                continue;
            }
            let ground = p.ground_y - 1;
            if (ground - top).abs() > MAX_ADJUST {
                continue;
            }
            let d = f64::from(dx * dx + dz * dz).sqrt();
            if d > f64::from(BEARD_RADIUS) {
                continue;
            }
            let slack = d.floor() as i32;
            let (p_lo, p_hi) = (ground - slack, ground + slack);
            lo = lo.max(p_lo);
            hi = hi.min(p_hi);
            if d < nearest {
                nearest = d;
                nearest_lo = p_lo;
                nearest_hi = p_hi;
            }
        }
        *entry = (building << 4 | any) as u8;
        if nearest == f64::MAX {
            continue;
        }
        if lo > hi {
            lo = nearest_lo;
            hi = nearest_hi;
        }
        let new_top = top.clamp(lo, hi);
        if new_top != top {
            surface.adjust_top(i, new_top);
        }
    }
    Some(mask)
}

/// `StructureGround.mask`: the vegetation mask without the beard, for columns with these tops; none without pieces.
pub fn mask(tops: &[i16; 256], pieces: &[Piece], min_x: i32, min_z: i32) -> Option<[u8; 256]> {
    if pieces.is_empty() {
        return None;
    }
    let mut mask = [0u8; 256];
    for (i, entry) in mask.iter_mut().enumerate() {
        let x = min_x + (i >> 4) as i32;
        let z = min_z + (i & 15) as i32;
        let (mut building, mut any) = (FAR, FAR);
        for p in pieces {
            if p.building && !reaches_surface(p, i32::from(tops[i])) {
                continue;
            }
            let (dx, dz) = p.distances(x, z);
            let d = dx.max(dz);
            any = any.min(d);
            if p.building {
                building = building.min(d);
            }
        }
        *entry = (building << 4 | any) as u8;
    }
    Some(mask)
}

/// Whether the box of the piece reaches the surface of a column with the given top (for the mask).
pub fn reaches_surface(p: &Piece, top: i32) -> bool {
    p.max[1] >= top - MASK_BELOW && p.min[1] <= top + MASK_ABOVE
}

/// Distance of a mask entry to the nearest building piece.
pub fn building(entry: u8) -> i32 {
    i32::from(entry >> 4)
}

/// Distance of a mask entry to the nearest piece of any kind.
pub fn any(entry: u8) -> i32 {
    i32::from(entry & 15)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::chunk_surface::NO_WATER;

    fn slope() -> ChunkSurface {
        let mut s = ChunkSurface::new();
        for i in 0..256 {
            s.top[i] = 70 + (i >> 4) as i32;
            s.rock_top[i] = s.top[i] - 4;
            s.bedrock_top[i] = -60;
            s.water_top[i] = NO_WATER;
        }
        s
    }

    fn index(x: usize, z: usize) -> usize {
        x << 4 | z
    }

    fn piece(min: [i32; 3], max: [i32; 3], ground_y: i32, beard: bool, building: bool) -> Piece {
        Piece { min, max, ground_y, beard, building }
    }

    #[test]
    fn mask_without_the_beard_for_the_vanilla_terrain() {
        let tops = [70i16; 256];
        assert!(mask(&tops, &[], 0, 0).is_none());
        let path = piece([3, 69, 3], [5, 70, 5], 70, false, false);
        let floating = piece([0, 140, 0], [15, 150, 15], 140, false, true);
        let m = mask(&tops, &[path, floating], 0, 0).unwrap();
        assert_eq!(any(m[index(4, 4)]), 0);
        assert_eq!(any(m[index(0, 0)]), 3);
        assert_eq!(any(m[index(15, 4)]), 10);
        assert_eq!(building(m[index(4, 4)]), FAR);
        let shifted = mask(&tops, &[piece([19, 69, 3], [21, 70, 5], 70, false, true)], 16, 0).unwrap();
        assert_eq!(building(shifted[index(4, 4)]), 0);
    }

    #[test]
    fn no_pieces_no_mask() {
        assert!(apply(&mut slope(), &[], 0, 0).is_none());
    }

    #[test]
    fn footprint_stands_on_the_ground_and_the_sides_slope_one_to_one() {
        let mut s = slope();
        let house = piece([4, 75, 4], [8, 82, 8], 76, true, true);
        let m = apply(&mut s, &[house], 0, 0).unwrap();
        for x in 4..=8 {
            for z in 4..=8 {
                assert_eq!(s.top(index(x, z)), 75);
                assert_eq!(building(m[index(x, z)]), 0);
            }
        }
        assert_eq!(s.top(index(10, 6)), 77);
        assert_eq!(s.top(index(0, 6)), 71);
        assert_eq!(s.top(index(9, 6)), 76);
        assert_eq!(building(m[index(10, 6)]), 2);
        assert_eq!(any(m[index(10, 6)]), 2);
        assert_eq!(s.cover_blocks(index(10, 6)), 4);
        assert_eq!(s.rock_top[index(0, 6)], 70 - 4);
    }

    #[test]
    fn streets_and_deep_pieces_do_not_move_the_ground() {
        let mut s = slope();
        let street = piece([0, 70, 7], [15, 86, 8], 70, false, false);
        let deep = piece([0, -40, 0], [15, -30, 15], -40, true, true);
        let m = apply(&mut s, &[street, deep], 0, 0).unwrap();
        for (i, e) in m.iter().enumerate() {
            assert_eq!(s.top(i), 70 + (i >> 4) as i32);
            assert_eq!(building(*e), FAR);
        }
        assert_eq!(any(m[index(3, 7)]), 0);
        assert_eq!(any(m[index(3, 11)]), 3);
    }

    #[test]
    fn contradicting_pieces_follow_the_nearest() {
        let mut s = slope();
        let low = piece([0, 69, 0], [2, 75, 15], 70, true, true);
        let high = piece([6, 79, 0], [8, 85, 15], 80, true, true);
        apply(&mut s, &[low, high], 0, 0);
        for z in 0..16 {
            assert_eq!(s.top(index(1, z)), 69);
            assert_eq!(s.top(index(7, z)), 79);
            let t3 = s.top(index(3, z));
            assert!((68..=70).contains(&t3), "x = 3: {t3}");
            let t5 = s.top(index(5, z));
            assert!((78..=80).contains(&t5), "x = 5: {t5}");
        }
    }
}
