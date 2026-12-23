use crate::piece::Piece;
use crate::side::Side;
use crate::square::Square;
use crate::squares::Squares;
use crate::chess_move::ChessMove;
use crate::piece_type::PieceType;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Board {
    occupancy: [u64; 2],
    bitboards: [u64; 12],
}

impl Board {
    /// Iterates over occupied squares in piece-index order, then square order.
    pub fn pieces(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        Piece::ALL.into_iter().flat_map(move |piece| {
            Squares::new(self.piece_mask(piece)).map(move |square| (square, piece))
        })
    }

    pub const fn piece_mask(&self, piece: Piece) -> u64 {
        self.bitboards[piece.index()]
    }

    pub const fn occupancy(&self, side: Side) -> u64 {
        self.occupancy[side.index()]
    }

    pub const fn occupied(&self) -> u64 {
        self.occupancy[0] | self.occupancy[1]
    }

    /// Returns a bitboard with one bit set for each unoccupied square.
    pub const fn empty(&self) -> u64 {
        !self.occupied()
    }

    pub const fn is_occupied(&self, square: Square) -> bool {
        self.occupied() & square.mask() != 0
    }

    pub const fn is_empty(&self, square: Square) -> bool {
        !self.is_occupied(square)
    }

    pub const fn king_square(&self, side: Side) -> Square {
        let king = Piece::new(side, PieceType::King);
        Square::from_mask(self.bitboards[king.index()])
    }

    pub const fn piece_at(&self, square: Square) -> Option<Piece> {
        let mask = square.mask();

        let start = if self.occupancy[0] & mask != 0 {
            0
        } else if self.occupancy[1] & mask != 0 {
            6
        } else {
            return None;
        };

        let mut index = start;

        while index < start + 6 {
            if self.bitboards[index] & mask != 0 {
                return Some(Piece::ALL[index]);
            }

            index += 1;
        }

        panic!("Inconsistent board occupancy")
    }

    pub fn add_piece(&mut self, square: Square, piece: Piece) {
        assert!(self.is_empty(square));

        let mask = square.mask();

        self.bitboards[piece.index()] |= mask;
        self.occupancy[piece.side().index()] |= mask;
        debug_assert!(self.is_consistent());
    }

    pub fn apply_move(&mut self, mv: ChessMove, side: Side) -> ChessMove {
        assert!(!mv.is_none());

        let from = mv.from();
        let to = mv.to();

        assert_ne!(from, to);

        // Determine the moving piece, using metadata when available.
        let piece = match mv.piece_moving() {
            Some(kind) => Piece::new(side, kind),
            None => self.piece_at(from).expect("Missing moving piece"),
        };

        assert_eq!(piece.side(), side);
        assert_ne!(self.piece_mask(piece) & from.mask(), 0);

        // Determine the captured piece and its location.
        let capture = if mv.is_capture() {
            let square = if mv.is_en_passant() {
                Square::from_coordinates(to.file(), from.rank())
            } else {
                to
            };

            let captured = self.piece_at(square)
                .expect("Missing captured piece");

            assert_eq!(captured.side(), !side);

            if mv.is_en_passant() {
                assert_eq!(captured.piece_type(), PieceType::Pawn);
                assert!(self.is_empty(to));
            }

            Some((square, captured))
        } else {
            assert!(self.is_empty(to));
            None
        };

        // Remove the captured piece.
        if let Some((square, captured)) = capture {
            self.remove_known_piece(square, captured);
        }

        // Move or promote the moving piece.
        if let Some(promotion) = mv.promotion() {
            self.remove_known_piece(from, piece);
            self.add_piece(to, Piece::new(side, promotion));
        } else {
            self.move_piece(from, to, piece);
        }

        // Relocate the rook when castling.
        if mv.is_castling() {
            let (rook_from, rook_to) = if mv.is_king_side_castling() {
                (7, 5)
            } else {
                (0, 3)
            };

            self.move_piece(
                Square::from_coordinates(rook_from, from.rank()),
                Square::from_coordinates(rook_to, from.rank()),
                Piece::new(side, PieceType::Rook),
            );
        }

        debug_assert!(self.is_consistent());

        mv.with_piece_moving(piece.piece_type())
            .with_piece_captured(capture.map(|(_, p)| p.piece_type()))
    }

    /// Checks that piece masks are disjoint and match each side's occupancy.
    fn is_consistent(&self) -> bool {
        let mut occupancy = [0u64; 2];
        let mut occupied = 0u64;

        for piece in Piece::ALL {
            let mask = self.piece_mask(piece);
            if occupied & mask != 0 {
                return false;
            }

            occupied |= mask;
            occupancy[piece.side().index()] |= mask;
        }

        occupancy == self.occupancy
    }

    fn move_piece(&mut self, from: Square, to: Square, piece: Piece) {
        let from_mask = from.mask();
        let to_mask = to.mask();

        debug_assert!(self.bitboards[piece.index()] & from_mask != 0);
        debug_assert!(self.is_empty(to));

        let index = piece.index();
        let side = piece.side().index();

        self.bitboards[index] =
            (self.bitboards[index] & !from_mask) | to_mask;

        self.occupancy[side] =
            (self.occupancy[side] & !from_mask) | to_mask;
    }

    fn remove_known_piece(&mut self, square: Square, piece: Piece) {
        let mask = square.mask();

        debug_assert!(self.bitboards[piece.index()] & mask != 0);

        self.bitboards[piece.index()] &= !mask;
        self.occupancy[piece.side().index()] &= !mask;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::move_type::MoveType;
    use Piece::*;
    use Side::*;

    fn position(pieces: &[(u8, Piece)]) -> Board {
        let mut board = Board::default();
        for &(index, piece) in pieces {
            board.add_piece(Square::new(index), piece);
        }
        board
    }

    fn movement(from: u8, to: u8, kind: MoveType) -> ChessMove {
        ChessMove::new(Square::new(from), Square::new(to), kind)
    }

    #[test]
    fn pieces_visits_each_occupied_square_once() {
        assert_eq!(Board::default().pieces().next(), None);
        let board = position(&[(63, BlackRook), (15, WhitePawn), (0, WhiteRook), (8, WhitePawn)]);
        assert!(board.pieces().eq([
            (Square::new(8), WhitePawn),
            (Square::new(15), WhitePawn),
            (Square::new(0), WhiteRook),
            (Square::new(63), BlackRook),
        ]));
    }

    #[test]
    fn consistency_accepts_empty_and_partial_positions() {
        assert!(Board::default().is_consistent());
        assert!(position(&[(0, WhiteRook), (7, WhiteRook), (63, BlackRook)]).is_consistent());
    }

    #[test]
    fn consistency_rejects_overlapping_pieces_even_when_occupancy_matches() {
        for piece in [WhiteKnight, BlackKnight] {
            let mut board = position(&[(0, WhiteRook)]);
            board.bitboards[piece.index()] |= 1;
            board.occupancy[piece.side().index()] |= 1;
            assert!(!board.is_consistent());
        }
    }

    #[test]
    fn consistency_rejects_incorrect_side_occupancy() {
        let mut board = position(&[(0, WhiteRook)]);
        for occupancy in [[0, 0], [1, 2], [0, 1]] {
            board.occupancy = occupancy;
            assert!(!board.is_consistent());
        }
    }

    #[test]
    fn default_board_is_empty() {
        let board = Board::default();
        assert_eq!(board.occupied(), 0);
        assert_eq!(board.empty(), u64::MAX);
        for piece in Piece::ALL {
            assert_eq!(board.piece_mask(piece), 0);
        }
        for index in 0..64 {
            let square = Square::new(index);
            assert!(!board.is_occupied(square));
            assert!(board.is_empty(square));
            assert_eq!(board.piece_at(square), None);
        }
    }

    #[test]
    fn every_piece_can_be_found_on_every_square() {
        for piece in Piece::ALL {
            for index in 0..64 {
                let board = position(&[(index, piece)]);
                let square = Square::new(index);
                assert_eq!(board.piece_at(square), Some(piece));
                assert!(board.is_occupied(square));
                assert!(!board.is_empty(square));
                assert_eq!(board.empty(), !square.mask());
                assert_eq!(board.piece_mask(piece), square.mask());
                assert_eq!(board.occupancy(piece.side()), square.mask());
                assert_eq!(board.occupancy(!piece.side()), 0);
                assert_eq!(board.occupied(), square.mask());
            }
        }
    }

    #[test]
    fn pawn_pushes_and_capture_preserve_other_pawns() {
        let mut board = position(&[
            (12, WhitePawn),
            (8, WhitePawn),
            (51, BlackPawn),
            (55, BlackPawn),
        ]);
        let push = movement(12, 28, MoveType::DoublePush).with_piece_moving(PieceType::Pawn);
        let played = board.apply_move(push, White);
        assert_eq!(played.piece_captured(), None);
        assert_eq!(board.occupancy(White), (1 << 8) | (1 << 28));
        let _ = board.apply_move(movement(51, 35, MoveType::DoublePush), Black);
        let played = board.apply_move(movement(28, 35, MoveType::Capture), White);
        assert_eq!(played.piece_moving(), Some(PieceType::Pawn));
        assert_eq!(played.piece_captured(), Some(PieceType::Pawn));
        assert_eq!(
            board,
            position(&[(8, WhitePawn), (35, WhitePawn), (55, BlackPawn)])
        );
        assert_eq!(board.occupied(), (1 << 8) | (1 << 35) | (1 << 55));
        assert_eq!(board.empty(), !((1 << 8) | (1 << 35) | (1 << 55)));
        assert!(board.is_empty(Square::new(28)));
        assert!(!board.is_empty(Square::new(35)));
    }

    #[test]
    fn quiet_move_infers_mover_and_clears_stale_capture_metadata() {
        let mut board = position(&[(6, WhiteKnight)]);
        let mv = movement(6, 21, MoveType::Quiet).with_piece_captured(Some(PieceType::Rook));
        let played = board.apply_move(mv, White);
        assert_eq!(played.piece_moving(), Some(PieceType::Knight));
        assert_eq!(played.piece_captured(), None);
        assert_eq!(board, position(&[(21, WhiteKnight)]));
    }

    #[test]
    fn capture_returns_actual_victim_and_preserves_score() {
        let mut board = position(&[(45, BlackKnight), (28, WhiteQueen)]);
        let mv = movement(45, 28, MoveType::Capture)
            .with_score(500)
            .with_piece_captured(Some(PieceType::Pawn));
        let played = board.apply_move(mv, Black);
        assert_eq!(played.compact(), mv.compact());
        assert_eq!(played.score(), 500);
        assert_eq!(played.piece_moving(), Some(PieceType::Knight));
        assert_eq!(played.piece_captured(), Some(PieceType::Queen));
        assert_eq!(board, position(&[(28, BlackKnight)]));
    }

    #[test]
    fn en_passant_removes_the_pawn_beside_the_mover() {
        for (side, from, to, victim) in [(White, 36, 43, 35), (Black, 27, 20, 28)] {
            let pawn = Piece::new(side, PieceType::Pawn);
            let mut board = position(&[(from, pawn), (victim, Piece::new(!side, PieceType::Pawn))]);
            let played = board.apply_move(movement(from, to, MoveType::EnPassant), side);
            assert_eq!(played.piece_captured(), Some(PieceType::Pawn));
            assert_eq!(board, position(&[(to, pawn)]));
        }
    }

    #[test]
    fn castling_moves_both_pieces_on_the_correct_rank() {
        for (side, base) in [(White, 0), (Black, 56)] {
            let king = Piece::new(side, PieceType::King);
            let rook = Piece::new(side, PieceType::Rook);
            for (kind, king_to, rook_from, rook_to) in [
                (MoveType::KingSideCastling, 6, 7, 5),
                (MoveType::QueenSideCastling, 2, 0, 3),
            ] {
                let mut board = position(&[(base + 4, king), (base + rook_from, rook)]);
                let played = board.apply_move(movement(base + 4, base + king_to, kind), side);
                assert_eq!(played.piece_moving(), Some(PieceType::King));
                assert_eq!(played.piece_captured(), None);
                assert_eq!(board.king_square(side), Square::new(base + king_to));
                assert_eq!(
                    board,
                    position(&[(base + king_to, king), (base + rook_to, rook)])
                );
            }
        }
    }

    #[test]
    fn promotions_replace_the_pawn_and_report_the_original_mover() {
        use MoveType::*;
        for (quiet, capture, target) in [
            (PromoteKnight, CapturePromoteKnight, PieceType::Knight),
            (PromoteBishop, CapturePromoteBishop, PieceType::Bishop),
            (PromoteRook, CapturePromoteRook, PieceType::Rook),
            (PromoteQueen, CapturePromoteQueen, PieceType::Queen),
        ] {
            for (side, from, to) in [(White, 52, 60), (Black, 12, 4)] {
                let pawn = Piece::new(side, PieceType::Pawn);
                let mut board =
                    position(&[(from, pawn), (to + 1, Piece::new(!side, PieceType::Rook))]);
                let mut without_capture = board.clone();
                let played = without_capture.apply_move(movement(from, to, quiet), side);
                assert_eq!(played.piece_moving(), Some(PieceType::Pawn));
                assert_eq!(played.piece_captured(), None);
                assert_eq!(
                    without_capture,
                    position(&[
                        (to, Piece::new(side, target)),
                        (to + 1, Piece::new(!side, PieceType::Rook))
                    ])
                );

                let played = board.apply_move(movement(from, to + 1, capture), side);
                assert_eq!(played.piece_moving(), Some(PieceType::Pawn));
                assert_eq!(played.piece_captured(), Some(PieceType::Rook));
                assert_eq!(board, position(&[(to + 1, Piece::new(side, target))]));
            }
        }
    }

    #[test]
    #[should_panic]
    fn rejects_adding_a_second_piece_to_an_occupied_square() {
        position(&[(0, WhiteRook), (0, BlackRook)]);
    }

    #[test]
    #[should_panic]
    fn rejects_none_move() {
        let _ = Board::default().apply_move(ChessMove::NONE, White);
    }

    #[test]
    #[should_panic(expected = "Missing moving piece")]
    fn rejects_empty_source() {
        let _ = Board::default().apply_move(movement(12, 20, MoveType::Quiet), White);
    }

    #[test]
    #[should_panic]
    fn rejects_wrong_moving_piece_metadata() {
        let mut board = position(&[(6, WhiteKnight)]);
        let mv = movement(6, 21, MoveType::Quiet).with_piece_moving(PieceType::Bishop);
        let _ = board.apply_move(mv, White);
    }

    #[test]
    #[should_panic]
    fn rejects_moving_the_opponents_piece() {
        let mut board = position(&[(6, WhiteKnight)]);
        let _ = board.apply_move(movement(6, 21, MoveType::Quiet), Black);
    }

    #[test]
    #[should_panic(expected = "Missing captured piece")]
    fn rejects_capture_without_a_victim() {
        let mut board = position(&[(6, WhiteKnight)]);
        let _ = board.apply_move(movement(6, 21, MoveType::Capture), White);
    }

    #[test]
    #[should_panic]
    fn rejects_capturing_a_friendly_piece() {
        let mut board = position(&[(6, WhiteKnight), (21, WhitePawn)]);
        let _ = board.apply_move(movement(6, 21, MoveType::Capture), White);
    }

    #[test]
    #[should_panic]
    fn rejects_quiet_move_to_an_occupied_square() {
        let mut board = position(&[(6, WhiteKnight), (21, BlackPawn)]);
        let _ = board.apply_move(movement(6, 21, MoveType::Quiet), White);
    }

    #[test]
    #[should_panic]
    fn rejects_en_passant_against_a_non_pawn() {
        let mut board = position(&[(36, WhitePawn), (35, BlackKnight)]);
        let _ = board.apply_move(movement(36, 43, MoveType::EnPassant), White);
    }
}
