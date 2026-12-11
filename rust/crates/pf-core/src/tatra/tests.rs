use super::*;

#[test]
fn cells_round_trip() {
    for (x, y, z) in [(0, 0, 0), (-1, -64, -1), (123_456, 2031, -654_321), (-2_000_000, -500_000, 2_000_000)] {
        let k = pack(x, y, z);
        assert_eq!((cell_x(k), cell_y(k), cell_z(k)), (x, y, z));
    }
}

#[test]
fn plan_builder_keeps_first_position() {
    let mut p = PlanBuilder::new();
    p.set(1, 2, 3, Piece::Rock);
    p.set(4, 5, 6, Piece::Air);
    p.set(1, 2, 3, Piece::Source);
    p.set_if_absent(4, 5, 6, Piece::Rock, 0);
    let b = p.build();
    assert_eq!(b.len(), 2);
    assert_eq!((b[0].piece, b[1].piece), (Piece::Source, Piece::Air));
}

#[test]
fn boulder_is_deterministic() {
    let a = boulder(42, 10, 70, -5, 3, 45);
    assert_eq!(a, boulder(42, 10, 70, -5, 3, 45));
    assert!(a.iter().any(|p| p.piece == Piece::Rock));
}
