use super::leaper::generate_leaper_attacks;
use crate::board::Board;
use crate::chess_move::ChessMove;
use crate::move_generator::MoveFilter;
use crate::move_type::MoveType;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::side::Side;
use crate::square::Square;
use crate::squares::Squares;

const KNIGHT_ATTACKS: [u64; 64] = generate_leaper_attacks(&[
    (-2, -1),
    (-2, 1),
    (-1, -2),
    (-1, 2),
    (1, -2),
    (1, 2),
    (2, -1),
    (2, 1),
]);

/// Knight destinations on an empty board.
pub const fn attacks(square: Square) -> u64 {
    KNIGHT_ATTACKS[square.index() as usize]
}

/// Includes attacks by pinned knights and attacks on friendly pieces.
pub const fn is_square_attacked(board: &Board, square: Square, by_side: Side) -> bool {
    let knights = board.piece_mask(Piece::new(by_side, PieceType::Knight));

    attacks(square) & knights != 0
}

/// Generates pseudo-legal knight moves for the side to move in a valid position.
///
/// Use `u64::MAX` for unrestricted source or destination squares. Friendly
/// destinations are excluded, but king safety is left to the caller.
/// Applying a capture fills in the captured piece. The iterator owns its masks.
pub fn pseudo_moves(
    position: &Position,
    from_mask: u64,
    to_mask: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    let board = position.board();
    let side = position.side_to_move();
    let knights = board.piece_mask(Piece::new(side, PieceType::Knight)) & from_mask;
    let opponents = board.occupancy(!side);
    let targets = filter.targets(board, side) & to_mask;

    Squares::new(knights).flat_map(move |from| {
        Squares::new(attacks(from) & targets).map(move |to| {
            let move_type = if opponents & to.mask() != 0 {
                MoveType::Capture
            } else {
                MoveType::Quiet
            };

            ChessMove::new(from, to, move_type).with_piece_moving(PieceType::Knight)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knight_attacks_from_corner() {
        let a1 = Square::from_coordinates(0, 0);
        let b3 = Square::from_coordinates(1, 2);
        let c2 = Square::from_coordinates(2, 1);

        assert_eq!(attacks(a1), b3.mask() | c2.mask());
    }

    #[test]
    fn knight_attacks_from_center() {
        let d4 = Square::from_coordinates(3, 3);

        assert_eq!(attacks(d4).count_ones(), 8);
    }

    use crate::castling_rights::CastlingRights;
    use std::collections::HashSet;

    fn position(board: Board, side: Side) -> Position {
        Position::new(board, side, CastlingRights::NONE, None, 0, 1)
    }

    #[test]
    fn attack_table_matches_geometry_and_is_symmetric() {
        let mut total = 0;
        for from in Squares::new(u64::MAX) {
            let mask = attacks(from);
            total += mask.count_ones();
            assert_eq!(mask & from.mask(), 0);
            for to in Squares::new(u64::MAX) {
                let dx = from.file().abs_diff(to.file());
                let dy = from.rank().abs_diff(to.rank());
                let expected = matches!((dx, dy), (1, 2) | (2, 1));
                assert_eq!(mask & to.mask() != 0, expected, "{from} -> {to}");
                assert_eq!(attacks(to) & from.mask() != 0, expected);
            }
        }
        assert_eq!(total, 336);
    }

    #[test]
    fn attacks_include_defended_squares_but_moves_exclude_them() {
        let mut board = Board::default();
        let target = Square::new(18);
        board.add_piece(Square::new(1), Piece::WhiteKnight);
        board.add_piece(target, Piece::WhitePawn);
        board.add_piece(Square::new(35), Piece::BlackBishop);
        assert!(is_square_attacked(&board, target, Side::White));
        assert!(!is_square_attacked(&board, target, Side::Black));
        assert!(!is_square_attacked(&board, Square::new(2), Side::White));
        let pos = position(board, Side::White);
        assert_eq!(
            pseudo_moves(&pos, u64::MAX, target.mask(), MoveFilter::All).count(),
            0
        );
    }

    #[test]
    fn filters_partition_moves_for_both_sides_without_duplicates() {
        for side in [Side::White, Side::Black] {
            let mut board = Board::default();
            let from = Square::new(27);
            let friendly = Square::new(10);
            let victim = Square::new(12);
            board.add_piece(from, Piece::new(side, PieceType::Knight));
            board.add_piece(friendly, Piece::new(side, PieceType::Pawn));
            board.add_piece(victim, Piece::new(!side, PieceType::Rook));
            let pos = position(board, side);
            let moves = |filter| pseudo_moves(&pos, u64::MAX, u64::MAX, filter);
            let all: Vec<_> = moves(MoveFilter::All).collect();
            let quiet: HashSet<_> = moves(MoveFilter::Quiet).collect();
            let tactical: HashSet<_> = moves(MoveFilter::Tactical).collect();
            assert_eq!(moves(MoveFilter::None).count(), 0);
            assert_eq!(all.len(), 7);
            assert_eq!(quiet.len(), 6);
            assert_eq!(tactical.len(), 1);
            assert!(quiet.is_disjoint(&tactical));
            assert_eq!(
                all.iter().copied().collect::<HashSet<_>>(),
                &quiet | &tactical
            );
            for mv in all {
                assert_eq!(mv.from(), from);
                assert_ne!(mv.to(), friendly);
                assert_eq!(mv.piece_moving(), Some(PieceType::Knight));
                assert_eq!(mv.piece_captured(), None);
                assert_eq!(mv.is_capture(), mv.to() == victim);
                assert_eq!(mv.is_tactical(), tactical.contains(&mv));
                assert_eq!(mv.is_quiet(), quiet.contains(&mv));
                let (_, played) = pos.make_move(mv);
                assert_eq!(
                    played.piece_captured(),
                    mv.is_capture().then_some(PieceType::Rook)
                );
            }
        }
    }

    #[test]
    fn masks_select_sources_and_destinations_independently() {
        let mut board = Board::default();
        let b1 = Square::new(1);
        let f1 = Square::new(5);
        let d2 = Square::new(11);
        for square in [b1, f1, Square::new(63)] {
            board.add_piece(square, Piece::WhiteKnight);
        }
        let pos = position(board, Side::White);
        let moves = |from, to| pseudo_moves(&pos, from, to, MoveFilter::All);
        assert_eq!(moves(0, u64::MAX).count(), 0);
        assert_eq!(moves(u64::MAX, 0).count(), 0);
        assert_eq!(moves(d2.mask(), u64::MAX).count(), 0);
        assert_eq!(moves(b1.mask(), u64::MAX).count(), 3);
        assert_eq!(moves(b1.mask() | f1.mask(), u64::MAX).count(), 7);
        let shared = moves(u64::MAX, d2.mask());
        assert!(shared.map(|mv| mv.from()).eq([b1, f1]));
        assert_eq!(moves(f1.mask(), d2.mask()).next().unwrap().to(), d2);
    }

    #[test]
    fn no_knights_for_side_to_move() {
        let mut board = Board::default();
        board.add_piece(Square::new(1), Piece::WhiteKnight);
        let pos = position(board, Side::Black);
        assert_eq!(
            pseudo_moves(&pos, u64::MAX, u64::MAX, MoveFilter::All).count(),
            0
        );
    }

    #[test]
    fn knights_jump_over_pawns_in_the_starting_position() {
        let mut board = Board::default();
        for (side, rank, pawns) in [(Side::White, 0, 1), (Side::Black, 7, 6)] {
            use PieceType::*;
            for (file, kind) in
                (0..8).zip([Rook, Knight, Bishop, Queen, King, Bishop, Knight, Rook])
            {
                board.add_piece(Square::from_coordinates(file, rank), Piece::new(side, kind));
                board.add_piece(
                    Square::from_coordinates(file, pawns),
                    Piece::new(side, Pawn),
                );
            }
        }
        for (side, expected) in [
            (Side::White, ["b1a3", "b1c3", "g1f3", "g1h3"]),
            (Side::Black, ["b8a6", "b8c6", "g8f6", "g8h6"]),
        ] {
            // The iterator can outlive the temporary position.
            let moves = pseudo_moves(
                &position(board.clone(), side),
                u64::MAX,
                u64::MAX,
                MoveFilter::All,
            );
            let mut actual: Vec<_> = moves.map(|mv| mv.to_string()).collect();
            actual.sort();
            assert_eq!(actual, expected);
        }
    }
}
