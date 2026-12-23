//! The bare twigs of a leafless crown as quads (Java `ClientSeasonModels`: the model
//! `polishforests:block/<species>_twigs`, a full cube of `template_twigs` with one cut-out texture on its six
//! faces, unshaded, tint index 1, drawn in one of several turns per position).
//!
//! Horizon has no model by position and season. Its mod hides the leaf states that are leafless
//! (`foliage::leafless`: by species, phase and dry leaves, so by the state alone) and adds these quads to the
//! section's mesh instead. The turn of a block is the mod's own draw from its position (Java draws from the
//! game's model random): the same kind of variety, not the same turn at a given block.

use super::foliage;
use pf_core::habitat::Species;

/// The six faces of a block: the direction to the neighbour, the face's right and its up (`right × up` is the
/// direction, so the corners below go counter-clockwise seen from outside).
const FACES: [([i32; 3], [i32; 3], [i32; 3]); 6] = [
    ([0, -1, 0], [1, 0, 0], [0, 0, 1]),
    ([0, 1, 0], [1, 0, 0], [0, 0, -1]),
    ([0, 0, -1], [-1, 0, 0], [0, 1, 0]),
    ([0, 0, 1], [1, 0, 0], [0, 1, 0]),
    ([-1, 0, 0], [0, 0, 1], [0, 1, 0]),
    ([1, 0, 0], [0, 0, -1], [0, 1, 0]),
];

/// The texture corners of a face from its lower left, counter-clockwise (v grows downward in a texture).
const UVS: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

/// One face of the twig cube.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// The neighbour the face looks at, as an offset: its light is the face's.
    pub toward: [i32; 3],
    /// The corners, counter-clockwise seen from outside, in blocks from the origin the block was given in.
    pub corners: [[f32; 3]; 4],
    /// The texture coordinate of each corner, 0 to 1.
    pub uvs: [[f32; 2]; 4],
}

/// Whether the leaves of a species have bare twigs to show: the broadleaf species (and the larch), which have a
/// leafless window. The conifers and the species without a leaf block have none.
pub fn has_twigs(species: Species) -> bool {
    !foliage::conifer(species) && foliage::species().contains(&species)
}

/// The block atlas sprite of the twigs of a species (`ClientSeasonModels.twigs`: the texture of the model).
pub fn sprite(species: Species) -> Option<String> {
    has_twigs(species).then(|| format!("polishforests:block/{}_twigs", species.id()))
}

/// The turn of the twigs at a block position: a draw the neighbours do not share.
pub fn turn(pos: [i32; 3]) -> u32 {
    let mut mixed = (pos[0] as i64 as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((pos[1] as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add((pos[2] as i64 as u64).wrapping_mul(0x1656_67B1_9E37_79F9));
    mixed ^= mixed >> 30;
    mixed = mixed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed ^= mixed >> 27;
    mixed = mixed.wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^= mixed >> 31;
    (mixed >> 40) as u32
}

/// The six faces of the twig cube of the block at `at` (blocks from the origin of the caller's choice), each with
/// its texture turned by quarter turns drawn from `turn`.
pub fn cube(at: [i32; 3], turn: u32) -> [Face; 6] {
    let mut faces = [Face { toward: [0; 3], corners: [[0.0; 3]; 4], uvs: UVS }; 6];
    for (index, (toward, right, up)) in FACES.into_iter().enumerate() {
        // The corners of the face: lower left, lower right, upper right, upper left.
        let corner = |r: f32, u: f32| {
            let mut point = [0.0; 3];
            for axis in 0..3 {
                point[axis] = at[axis] as f32 + 0.5 + 0.5 * toward[axis] as f32 + r * right[axis] as f32 + u * up[axis] as f32;
            }
            point
        };
        let quarter = (turn >> (2 * index)) as usize & 3;
        let mut uvs = UVS;
        uvs.rotate_left(quarter);
        faces[index] = Face { toward, corners: [corner(-0.5, -0.5), corner(0.5, -0.5), corner(0.5, 0.5), corner(-0.5, 0.5)], uvs };
    }
    faces
}

/// How far the fruit overlay stands out of its block (`template_fruit_overlay`: a tenth of a pixel on every side).
pub const OVERLAY_OUT: f32 = 0.1 / 16.0;

/// The faces of the fruit overlay of the block at `at` that lie in the section the position is given in (its
/// blocks are `0..16` on each axis; `at` may be a block next to it). The overlay is a cube a little larger than
/// its block, and a quad of a section must stay inside it: a face that stands out of the section is left to the
/// neighbouring section, which draws it for the block next to it, and the edges of the others are cut at the
/// section's side (by a tenth of a pixel). So every face of every overlay is drawn once.
pub fn overlay(at: [i32; 3]) -> impl Iterator<Item = Face> {
    let half = 0.5 + OVERLAY_OUT;
    FACES.into_iter().filter_map(move |(toward, right, up)| {
        let corner = |r: f32, u: f32| {
            let mut point = [0.0_f32; 3];
            for axis in 0..3 {
                point[axis] = at[axis] as f32 + 0.5 + half * toward[axis] as f32 + r * right[axis] as f32 + u * up[axis] as f32;
            }
            point
        };
        let mut corners = [corner(-half, -half), corner(half, -half), corner(half, half), corner(-half, half)];
        for axis in 0..3 {
            if toward[axis] != 0 {
                // The plane of the face: inside the section or not at all.
                if !(0.0..=16.0).contains(&corners[0][axis]) {
                    return None;
                }
                continue;
            }
            for corner in &mut corners {
                corner[axis] = corner[axis].clamp(0.0, 16.0);
            }
            // What is left of a face of a block outside the section is a sliver or nothing.
            let (low, high) = corners.iter().fold((16.0_f32, 0.0_f32), |(low, high), c| (low.min(c[axis]), high.max(c[axis])));
            if high - low < 0.5 {
                return None;
            }
        }
        Some(Face { toward, corners, uvs: UVS })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_face_of_a_fruit_overlay_is_drawn_once_and_inside_its_section() {
        // A block in the middle of a section: its six faces, a tenth of a pixel outside the block.
        let inner: Vec<Face> = overlay([5, 6, 7]).collect();
        assert_eq!(inner.len(), 6);
        for face in &inner {
            for corner in face.corners {
                for axis in 0..3 {
                    let low = [5.0, 6.0, 7.0][axis] - OVERLAY_OUT;
                    assert!((corner[axis] - low).abs() < 1e-5 || (corner[axis] - (low + 1.0 + 2.0 * OVERLAY_OUT)).abs() < 1e-5, "{face:?}");
                }
            }
            let normal = cross(minus(face.corners[1], face.corners[0]), minus(face.corners[2], face.corners[0]));
            for axis in 0..3 {
                assert_eq!(normal[axis] > 0.5, face.toward[axis] > 0, "{face:?}");
                assert_eq!(normal[axis] < -0.5, face.toward[axis] < 0, "{face:?}");
            }
        }
        // A block in the corner of a section: the three faces that stand out of it are the neighbours' to draw.
        for (at, kept) in [([15, 3, 3], 5), ([0, 3, 3], 5), ([15, 15, 0], 3), ([0, 0, 0], 3)] {
            let faces: Vec<Face> = overlay(at).collect();
            assert_eq!(faces.len(), kept, "{at:?}");
            for face in &faces {
                assert!(face.corners.iter().flatten().all(|v| (0.0..=16.0).contains(v)), "{face:?}");
            }
        }
        // The block next to a section gives it the one face that stands into it.
        let east: Vec<Face> = overlay([-1, 3, 3]).collect();
        assert_eq!(east.len(), 1);
        assert_eq!(east[0].toward, [1, 0, 0]);
        assert!(east[0].corners.iter().all(|c| (c[0] - OVERLAY_OUT).abs() < 1e-5));
        let down: Vec<Face> = overlay([3, 16, 3]).collect();
        assert_eq!(down.len(), 1);
        assert_eq!(down[0].toward, [0, -1, 0]);
        assert!(down[0].corners.iter().all(|c| (c[1] - (16.0 - OVERLAY_OUT)).abs() < 1e-5));
        // A block across an edge or a corner gives nothing.
        assert_eq!(overlay([-1, 16, 3]).count(), 0);
        assert_eq!(overlay([16, 16, 16]).count(), 0);
        assert_eq!(overlay([-2, 3, 3]).count(), 0);
        // Two sections side by side draw the six faces of a block at their common side between them.
        let here = overlay([15, 8, 8]).map(|f| f.toward).collect::<Vec<_>>();
        let there = overlay([-1, 8, 8]).map(|f| f.toward).collect::<Vec<_>>();
        assert_eq!(here.len() + there.len(), 6);
        assert!(there.iter().all(|toward| !here.contains(toward)));
    }

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }

    fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    #[test]
    fn every_face_lies_on_its_side_of_the_block_and_faces_outward() {
        let at = [3, 15, 0];
        let faces = cube(at, 0);
        let mut seen = std::collections::HashSet::new();
        for face in faces {
            assert!(seen.insert(face.toward));
            assert_eq!(face.toward.iter().map(|d| d.abs()).sum::<i32>(), 1);
            // Counter-clockwise seen from outside: the normal of the corners is the direction of the face.
            let normal = cross(minus(face.corners[1], face.corners[0]), minus(face.corners[2], face.corners[0]));
            assert_eq!(normal, face.toward.map(|d| d as f32), "{face:?}");
            for corner in face.corners {
                for axis in 0..3 {
                    let low = at[axis] as f32;
                    assert!(corner[axis] == low || corner[axis] == low + 1.0, "{face:?}");
                    // The whole face is on the side of the block it looks from.
                    if face.toward[axis] != 0 {
                        assert_eq!(corner[axis], low + if face.toward[axis] > 0 { 1.0 } else { 0.0 });
                    }
                }
            }
            let corners: std::collections::HashSet<[i32; 3]> = face.corners.iter().map(|c| c.map(|v| v as i32)).collect();
            assert_eq!(corners.len(), 4);
        }
    }

    #[test]
    fn a_side_face_shows_its_texture_upright_when_it_is_not_turned() {
        for face in cube([0, 0, 0], 0) {
            if face.toward[1] != 0 {
                continue;
            }
            for (corner, uv) in face.corners.iter().zip(face.uvs) {
                // The top of the texture (v = 0) is the top of the block.
                assert_eq!(uv[1], 1.0 - corner[1], "{face:?}");
            }
        }
    }

    #[test]
    fn a_turn_moves_the_texture_and_not_the_face() {
        let plain = cube([1, 2, 3], 0);
        let mut turns = std::collections::HashSet::new();
        for turn in 0..4096 {
            let turned = cube([1, 2, 3], turn);
            for (a, b) in plain.iter().zip(&turned) {
                assert_eq!(a.corners, b.corners);
                assert_eq!(a.toward, b.toward);
                let mut uvs = b.uvs.to_vec();
                uvs.sort_by(|p, q| p.partial_cmp(q).unwrap());
                assert_eq!(uvs, [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]]);
            }
            turns.insert(turned.map(|face| face.uvs.map(|uv| uv.map(|v| v as i32))));
        }
        assert_eq!(turns.len(), 4096);
    }

    #[test]
    fn neighbouring_blocks_draw_different_turns() {
        let mut turns = std::collections::HashSet::new();
        for x in -4..4 {
            for y in 60..68 {
                for z in -4..4 {
                    turns.insert(turn([x, y, z]) & 0xFFF);
                }
            }
        }
        assert!(turns.len() > 450, "{}", turns.len());
    }

    #[test]
    fn the_broadleaf_species_with_a_leaf_block_and_the_larch_have_twigs() {
        let mut with: Vec<&str> = Species::ALL.iter().copied().filter(|s| has_twigs(*s)).map(|s| s.id()).collect();
        with.sort_unstable();
        // The textures `<species>_twigs.png` of the mod.
        assert_eq!(
            with,
            [
                "ash", "beech", "birch", "bird_cherry", "black_alder", "elm", "gray_alder", "hornbeam", "larch", "linden",
                "norway_maple", "oak", "osier", "poplar", "rowan", "sycamore_maple", "white_willow"
            ]
        );
        assert_eq!(with.len(), 17, "{with:?}");
        assert_eq!(sprite(Species::OAK).as_deref(), Some("polishforests:block/oak_twigs"));
        assert_eq!(sprite(Species::SPRUCE), None);
        for species in Species::ALL.iter().copied().filter(|s| has_twigs(*s)) {
            // Each has a leafless window somewhere in the year, and a twig color.
            assert!((0..super::super::calendar::STEPS).any(|step| foliage::leafless(species, step, 0, false)), "{species:?}");
            assert!(foliage::twigs(species, 0x48B518).is_some());
        }
    }
}
