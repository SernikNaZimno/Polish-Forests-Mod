//! The structure pieces near a chunk for the ground under them (Java `PolandChunkGenerator.structurePieces`, R5d-3): the
//! pieces of every structure start that references the chunk, within the beard reach. Rigid pool elements and pieces
//! that are not pool elements are buildings; the beard adapts the ground under them when the structure's terrain
//! adaptation is `beard_thin` or `beard_box` (terrain-matching streets follow the ground anyway).

use super::hw::worldgen::structure::jigsaw::Projection;
use super::hw::worldgen::structure::start::{Piece as StartPiece, StructureRegistry, StructureStart};
use horizon_core::density::TerrainAdjustment;
use horizon_core::position::ChunkPos;
use pf_core::surface::structure_ground::{BEARD_RADIUS, Piece};
use std::sync::Arc;

/// The pieces of `starts` close to `chunk` (`StructurePiece.isCloseToChunk(pos, BEARD_RADIUS)`).
pub fn pieces(registry: &StructureRegistry, starts: &[Arc<StructureStart>], chunk: ChunkPos) -> Vec<Piece> {
    let (min_x, min_z) = (chunk.x.wrapping_shl(4), chunk.z.wrapping_shl(4));
    let mut out = Vec::new();
    for start in starts {
        // `StructureStart.isValid`: a start with pieces.
        if start.pieces.is_empty() {
            continue;
        }
        let terrain = registry.structures.get(start.structure).map_or(TerrainAdjustment::None, |d| d.terrain);
        let beard = matches!(terrain, TerrainAdjustment::BeardThin | TerrainAdjustment::BeardBox);
        for piece in &start.pieces {
            let b = piece.bounding_box();
            let close = b.max[0] >= min_x - BEARD_RADIUS
                && b.min[0] <= min_x + 15 + BEARD_RADIUS
                && b.max[2] >= min_z - BEARD_RADIUS
                && b.min[2] <= min_z + 15 + BEARD_RADIUS;
            if !close {
                continue;
            }
            let (building, ground_y) = match piece {
                StartPiece::Pool(pool) => (pool.element.projection() == Projection::Rigid, b.min[1] + pool.ground_level_delta),
                StartPiece::Legacy(_) => (true, b.min[1]),
            };
            out.push(Piece { min: b.min, max: b.max, ground_y, beard: beard && building, building });
        }
    }
    out
}
