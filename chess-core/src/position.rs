use crate::board::Board;
use crate::castling_rights::CastlingRights;
use crate::chess_move::ChessMove;
use crate::piece_type::PieceType;
use crate::side::Side;
use crate::square::Square;
use crate::zobrist_hash;

/// Structural equality includes both clocks and the en passant target.
/// Repetition detection requires a separate comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Position {
    hash: u64,
    board: Board,
    side_to_move: Side,
    castling_rights: CastlingRights,
    en_passant_target: Option<Square>,
    half_move_clock: u16,
    full_move_number: u16,
}

impl Position {
    pub fn new(
        board: Board,
        side_to_move: Side,
        castling_rights: CastlingRights,
        en_passant_target: Option<Square>,
        half_move_clock: u16,
        full_move_number: u16,
    ) -> Self {
        assert!(full_move_number >= 1);

        let mut position = Self {
            hash: 0,
            board,
            side_to_move,
            castling_rights,
            en_passant_target,
            half_move_clock,
            full_move_number,
        };
        position.hash = zobrist_hash::hash(&position);
        position
    }

    /// Cached Zobrist key. Move counters are excluded.
    pub const fn hash(&self) -> u64 {
        self.hash
    }

    pub const fn board(&self) -> &Board {
        &self.board
    }

    pub const fn side_to_move(&self) -> Side {
        self.side_to_move
    }

    pub const fn castling_rights(&self) -> CastlingRights {
        self.castling_rights
    }

    pub const fn en_passant_target(&self) -> Option<Square> {
        self.en_passant_target
    }

    pub const fn half_move_clock(&self) -> u16 {
        self.half_move_clock
    }

    pub const fn full_move_number(&self) -> u16 {
        self.full_move_number
    }

    pub const fn king_square(&self) -> Square {
        self.board.king_square(self.side_to_move)
    }

    pub const fn opposing_king_square(&self) -> Square {
        self.board.king_square(self.side_to_move.opposite())
    }

    /// Applies a move assumed to be legal, returning the new position and enriched move.
    /// Both move counters saturate at `u16::MAX`.
    #[must_use = "make_move returns a new position and leaves the original unchanged"]
    pub fn make_move(&self, mv: ChessMove) -> (Self, ChessMove) {
        debug_assert!(
            !mv.is_en_passant() || self.en_passant_target == Some(mv.to()),
            "En passant target mismatch"
        );
        debug_assert!(
            !mv.is_king_side_castling() || self.castling_rights.has_king_side(self.side_to_move),
            "Missing kingside castling right"
        );
        debug_assert!(
            !mv.is_queen_side_castling() || self.castling_rights.has_queen_side(self.side_to_move),
            "Missing queenside castling right"
        );

        let mut board = self.board.clone();
        let mv = board.apply_move(mv, self.side_to_move);

        let en_passant_target = if mv.is_double_push() {
            Some(Square::from_coordinates(
                mv.to().file(),
                (mv.from().rank() + mv.to().rank()) / 2,
            ))
        } else {
            None
        };

        let half_move_clock = if mv.is_capture() || mv.piece_moving() == Some(PieceType::Pawn) {
            0
        } else {
            self.half_move_clock.saturating_add(1)
        };

        let full_move_number = self
            .full_move_number
            .saturating_add(u16::from(self.side_to_move == Side::Black));

        let mut next = Self {
            hash: 0,
            board,
            side_to_move: self.side_to_move.opposite(),
            castling_rights: self.updated_castling_rights(mv),
            en_passant_target,
            half_move_clock,
            full_move_number,
        };

        next.hash = zobrist_hash::incremental_hash(self, mv, &next);
        (next, mv)
    }

    // In standard chess, an active right implies its king and rook are still
    // on their home squares. Moving from or capturing on either revokes it.
    const fn updated_castling_rights(&self, mv: ChessMove) -> CastlingRights {
        const REVOKED: [CastlingRights; 64] = {
            let mut masks = [CastlingRights::NONE; 64];
            masks[0] = CastlingRights::queen_side(Side::White); // a1
            masks[4] = CastlingRights::both(Side::White); // e1
            masks[7] = CastlingRights::king_side(Side::White); // h1
            masks[56] = CastlingRights::queen_side(Side::Black); // a8
            masks[60] = CastlingRights::both(Side::Black); // e8
            masks[63] = CastlingRights::king_side(Side::Black); // h8
            masks
        };

        self.castling_rights
            .without(REVOKED[mv.from().index()])
            .without(REVOKED[mv.to().index()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::move_type::MoveType;
    use crate::piece::Piece;
    use Piece::*;
    use Side::*;

    fn position(side: Side, rights: CastlingRights, pieces: &[(u8, Piece)]) -> Position {
        let mut board = Board::default();
        for &(index, piece) in pieces {
            board.add_piece(Square::new(index), piece);
        }
        Position::new(board, side, rights, None, 10, 7)
    }

    fn movement(from: u8, to: u8, kind: MoveType) -> ChessMove {
        ChessMove::new(Square::new(from), Square::new(to), kind)
    }

    #[test]
    fn castling_masks_cover_every_square_without_move_metadata() {
        let start = position(White, CastlingRights::ALL, &[]);
        for index in 0..64 {
            let square = Square::new(index);
            let side = if square.rank() == 0 { White } else { Black };
            let lost = match (square.rank(), square.file()) {
                (0 | 7, 0) => CastlingRights::queen_side(side),
                (0 | 7, 4) => CastlingRights::both(side),
                (0 | 7, 7) => CastlingRights::king_side(side),
                _ => CastlingRights::NONE,
            };
            let expected = CastlingRights::ALL.without(lost);
            let other = if index == 28 { 29 } else { 28 };
            for (from, to) in [(index, other), (other, index)] {
                let mv = movement(from, to, MoveType::Quiet);
                assert_eq!(start.updated_castling_rights(mv), expected, "{mv}");
            }
        }
    }

    #[test]
    fn double_pawn_push() {
        let mut board = Board::default();

        let e2 = Square::from_coordinates(4, 1);
        let e3 = Square::from_coordinates(4, 2);
        let e4 = Square::from_coordinates(4, 3);

        board.add_piece(e2, Piece::WhitePawn);

        let position = Position::new(board, Side::White, CastlingRights::NONE, None, 10, 1);

        let mv = ChessMove::new(e2, e4, MoveType::DoublePush);
        let (next, mv) = position.make_move(mv);

        assert_eq!(next.side_to_move, Side::Black);
        assert_eq!(next.en_passant_target, Some(e3));
        assert_eq!(next.half_move_clock, 0);
        assert_eq!(next.full_move_number, 1);

        assert_eq!(mv.piece_moving(), Some(PieceType::Pawn));

        // The original position remains unchanged.
        assert_eq!(position.board.piece_at(e2), Some(Piece::WhitePawn));

        assert_eq!(next.board.piece_at(e2), None);
        assert_eq!(next.board.piece_at(e4), Some(Piece::WhitePawn));
    }

    #[test]
    fn black_double_push_target_expires_after_one_reply() {
        let start = position(
            Black,
            CastlingRights::NONE,
            &[(51, BlackPawn), (6, WhiteKnight)],
        );
        let original = start.clone();
        let (pushed, _) = start.make_move(movement(51, 35, MoveType::DoublePush));
        assert_eq!(start, original);
        assert_eq!(pushed.en_passant_target(), Some(Square::new(43)));
        assert_eq!(pushed.side_to_move(), White);
        assert_eq!(pushed.full_move_number(), 8);
        assert_eq!(pushed.half_move_clock(), 0);
        let (reply, _) = pushed.make_move(movement(6, 21, MoveType::Quiet));
        assert_eq!(reply.en_passant_target(), None);
        assert_eq!(reply.half_move_clock(), 1);
        assert_eq!(reply.full_move_number(), 8);
    }

    #[test]
    fn en_passant_consumes_target_and_removes_victim() {
        let start = position(
            Black,
            CastlingRights::NONE,
            &[(51, BlackPawn), (36, WhitePawn)],
        );
        let (pushed, _) = start.make_move(movement(51, 35, MoveType::DoublePush));
        let (next, played) = pushed.make_move(movement(36, 43, MoveType::EnPassant));
        assert_eq!(played.piece_captured(), Some(PieceType::Pawn));
        assert_eq!(next.en_passant_target(), None);
        assert!(next.board().is_empty(Square::new(35)));
        assert_eq!(next.board().piece_at(Square::new(43)), Some(WhitePawn));
        assert_eq!(next.half_move_clock(), 0);
    }

    #[test]
    fn counters_saturate_and_participate_in_equality() {
        let mut start = position(Black, CastlingRights::NONE, &[(62, BlackKnight)]);
        let original = start.clone();
        start.half_move_clock = u16::MAX;
        assert_ne!(start, original);
        start.full_move_number = u16::MAX;
        let (next, _) = start.make_move(movement(62, 45, MoveType::Quiet));
        assert_eq!(next.half_move_clock(), u16::MAX);
        assert_eq!(next.full_move_number(), u16::MAX);
    }

    #[test]
    fn moving_a_king_removes_only_its_own_rights() {
        for (side, from, to) in [(White, 4, 12), (Black, 60, 52)] {
            let start = position(
                side,
                CastlingRights::ALL,
                &[(4, WhiteKing), (60, BlackKing)],
            );
            let (next, _) = start.make_move(movement(from, to, MoveType::Quiet));
            assert_eq!(next.castling_rights(), CastlingRights::both(!side));
            assert_eq!(next.king_square(), start.opposing_king_square());
            assert_eq!(next.opposing_king_square(), Square::new(to));
            assert_eq!(next.half_move_clock(), 11);
        }
    }

    #[test]
    fn castling_consumes_both_rights_for_the_mover() {
        for (side, base) in [(White, 0), (Black, 56)] {
            let king = Piece::new(side, PieceType::King);
            let rook = Piece::new(side, PieceType::Rook);
            for (kind, corner, dest) in [
                (MoveType::KingSideCastling, 7, 6),
                (MoveType::QueenSideCastling, 0, 2),
            ] {
                let start = position(
                    side,
                    CastlingRights::ALL,
                    &[(base + 4, king), (base + corner, rook)],
                );
                let (next, _) = start.make_move(movement(base + 4, base + dest, kind));
                assert_eq!(next.castling_rights(), CastlingRights::both(!side));
                assert_eq!(next.half_move_clock(), 11);
            }
        }
    }

    #[test]
    fn returning_a_rook_to_its_corner_never_restores_rights() {
        for (side, from, to, lost) in [
            (White, 0, 8, CastlingRights::queen_side(White)),
            (White, 7, 15, CastlingRights::king_side(White)),
            (Black, 56, 48, CastlingRights::queen_side(Black)),
            (Black, 63, 55, CastlingRights::king_side(Black)),
        ] {
            let (src, dst) = if side == White { (62, 45) } else { (6, 21) };
            let start = position(
                side,
                CastlingRights::ALL,
                &[
                    (from, Piece::new(side, PieceType::Rook)),
                    (src, Piece::new(!side, PieceType::Knight)),
                ],
            );
            let (away, _) = start.make_move(movement(from, to, MoveType::Quiet));
            let (reply, _) = away.make_move(movement(src, dst, MoveType::Quiet));
            let (back, _) = reply.make_move(movement(to, from, MoveType::Quiet));
            assert_eq!(away.castling_rights(), CastlingRights::ALL.without(lost));
            assert_eq!(back.castling_rights(), away.castling_rights());
        }
    }

    #[test]
    fn corner_rook_capturing_opposite_rook_removes_both_rights_on_that_file() {
        let start = position(
            White,
            CastlingRights::ALL,
            &[(0, WhiteRook), (56, BlackRook)],
        );
        let (next, _) = start.make_move(movement(0, 56, MoveType::Capture));
        assert_eq!(
            next.castling_rights(),
            CastlingRights::king_side(White).with(CastlingRights::king_side(Black))
        );
        assert_eq!(next.half_move_clock(), 0);
    }

    #[test]
    fn promotion_only_changes_rights_when_capturing_a_home_rook() {
        let start = position(
            White,
            CastlingRights::ALL,
            &[(54, WhitePawn), (63, BlackRook)],
        );
        let (quiet, _) = start.make_move(movement(54, 62, MoveType::PromoteQueen));
        assert_eq!(quiet.castling_rights(), CastlingRights::ALL);
        assert_eq!(quiet.half_move_clock(), 0);
        assert_eq!(quiet.board().piece_at(Square::new(62)), Some(WhiteQueen));
        let (capture, _) = start.make_move(movement(54, 63, MoveType::CapturePromoteKnight));
        assert_eq!(
            capture.castling_rights(),
            CastlingRights::ALL.without(CastlingRights::king_side(Black))
        );
        assert_eq!(capture.half_move_clock(), 0);
        assert_eq!(capture.board().piece_at(Square::new(63)), Some(WhiteKnight));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "En passant target mismatch")]
    fn rejects_wrong_en_passant_target() {
        let mut start = position(
            White,
            CastlingRights::NONE,
            &[(36, WhitePawn), (35, BlackPawn)],
        );
        start.en_passant_target = Some(Square::new(45));
        let _ = start.make_move(movement(36, 43, MoveType::EnPassant));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "Missing kingside castling right")]
    fn queenside_right_does_not_allow_kingside_castling() {
        let start = position(
            White,
            CastlingRights::queen_side(White),
            &[(4, WhiteKing), (7, WhiteRook)],
        );
        let _ = start.make_move(movement(4, 6, MoveType::KingSideCastling));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "Missing queenside castling right")]
    fn white_rights_do_not_allow_black_castling() {
        let start = position(
            Black,
            CastlingRights::both(White),
            &[(60, BlackKing), (56, BlackRook)],
        );
        let _ = start.make_move(movement(60, 58, MoveType::QueenSideCastling));
    }
}
