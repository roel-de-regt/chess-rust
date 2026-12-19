use crate::square::Square;
use crate::move_type::MoveType;
use crate::piece_type::PieceType;

#[derive(Debug, Clone, Copy)]
pub struct ChessMove(u32);

impl ChessMove {
    const SQUARE_MASK: u32 = 0x003F;
    const TYPE_MASK: u32 = 0xF000;

    pub const NONE: Self = Self(0);

    pub const fn new(from: Square, to: Square, move_type: MoveType) -> Self {
        Self(
            (from.index() as u32)
                | ((to.index() as u32) << 6)
                | ((move_type as u32) << 12)
        )
    }

    pub const fn compact(self) -> u16 {
        self.0 as u16
    }

    pub const fn is_none(self) -> bool {
        self.compact() == 0
    }

    pub const fn from(self) -> Square {
        Square::new((self.0 & Self::SQUARE_MASK) as u8)
    }

    pub const fn to(self) -> Square {
        Square::new(((self.0 >> 6) & Self::SQUARE_MASK) as u8)
    }

    pub const fn move_type(self) -> MoveType {
        MoveType::from_code(
            ((self.0 & Self::TYPE_MASK) >> 12) as u8
        ).expect("Invalid move type")
    }

    const SCORE_SHIFT: u32 = 22;
    const SCORE_MASK: u32 = 0x3FF;

    pub const fn score(self) -> u16 {
        (self.0 >> Self::SCORE_SHIFT) as u16
    }

    pub const fn with_score(mut self, score: u16) -> Self {
        assert!(score <= 1023);

        self.0 = (self.0 & !(Self::SCORE_MASK << Self::SCORE_SHIFT))
            | ((score as u32) << Self::SCORE_SHIFT);

        self
    }

    const PIECE_TYPE_MASK: u32 = 0x7;
    const PIECE_MOVING_SHIFT: u32 = 16;

    pub const fn with_piece_moving(mut self, piece_type: PieceType) -> Self {
        self.0 = (self.0 & !(Self::PIECE_TYPE_MASK << Self::PIECE_MOVING_SHIFT))
            | ((piece_type as u32) << Self::PIECE_MOVING_SHIFT);

        self
    }

    pub const fn piece_moving(self) -> Option<PieceType> {
        let value = (self.0 >> Self::PIECE_MOVING_SHIFT)
            & Self::PIECE_TYPE_MASK;

        PieceType::from_code(value as u8)
    }

    const CAPTURE_MASK: u32 = 0x4000;
    const PROMOTION_MASK: u32 = 0x8000;

    pub const fn is_capture(self) -> bool {
        self.0 & Self::CAPTURE_MASK != 0
    }

    pub const fn is_promotion(self) -> bool {
        self.0 & Self::PROMOTION_MASK != 0
    }

    pub const fn is_double_push(self) -> bool {
        matches!(self.move_type(), MoveType::DoublePush)
    }

    pub const fn is_en_passant(self) -> bool {
        matches!(self.move_type(), MoveType::EnPassant)
    }

    pub const fn is_castling(self) -> bool {
        matches!(self.move_type(), MoveType::KingSideCastling | MoveType::QueenSideCastling)
    }

    pub const fn is_king_side_castling(self) -> bool {
        matches!(self.move_type(), MoveType::KingSideCastling)
    }

    pub const fn is_queen_side_castling(self) -> bool {
        matches!(self.move_type(), MoveType::QueenSideCastling)
    }

    pub const fn is_quiet(self) -> bool {
        matches!(self.move_type(), MoveType::Quiet)
    }

    pub const fn promotion(self) -> Option<PieceType> {
        if !self.is_promotion() {
            return None;
        }

        Some(match (self.0 >> 12) & 0x03 {
            0 => PieceType::Knight,
            1 => PieceType::Bishop,
            2 => PieceType::Rook,
            3 => PieceType::Queen,
            _ => unreachable!(),
        })
    }
}

impl PartialEq for ChessMove {
    fn eq(&self, other: &Self) -> bool {
        self.compact() == other.compact()
    }
}

impl Eq for ChessMove {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_chess_move() {
        let from = Square::from_coordinates(4, 1);
        let to = Square::from_coordinates(4, 3);

        let mv = ChessMove::new(from, to, MoveType::DoublePush);

        assert_eq!(mv.from(), from);
        assert_eq!(mv.to(), to);
        assert_eq!(mv.move_type(), MoveType::DoublePush);
        assert_eq!(mv.compact(), 0x170C);
    }

    #[test]
    fn round_trip_all_squares_and_move_types() {
        for code in 0..=15 {
            let Ok(move_type) = MoveType::try_from(code) else {
                continue;
            };

            for from in 0..64 {
                for to in 0..64 {
                    let mv = ChessMove::new(Square::new(from), Square::new(to), move_type);
                    assert_eq!(mv.from().index(), from);
                    assert_eq!(mv.to().index(), to);
                    assert_eq!(mv.move_type(), move_type);
                    assert_eq!(mv.is_none(), from == 0 && to == 0 && code == 0);
                }
            }
        }
    }

    #[test]
    fn none_has_zero_encoding() {
        assert!(ChessMove::NONE.is_none());
        assert_eq!(ChessMove::NONE.compact(), 0);
    }

    #[test]
    fn equality_uses_only_the_compact_move() {
        let from = Square::new(12);
        let to = Square::new(20);
        let mv = ChessMove::new(from, to, MoveType::Quiet);

        assert_eq!(mv, ChessMove(mv.0 | 0xFFFF_0000));
        assert_ne!(mv, ChessMove::new(Square::new(13), to, MoveType::Quiet));
        assert_ne!(mv, ChessMove::new(from, Square::new(21), MoveType::Quiet));
        assert_ne!(mv, ChessMove::new(from, to, MoveType::Capture));
    }

    #[test]
    fn chess_move_size() {
        assert_eq!(std::mem::size_of::<ChessMove>(), 4);
    }

    #[test]
    fn score_preserves_move_identity() {
        let original = ChessMove::new(
            Square::new(12),
            Square::new(20),
            MoveType::Quiet,
        );

        let scored = original.with_score(100);

        assert_eq!(original.score(), 0);
        assert_eq!(scored.score(), 100);
        assert_eq!(original, scored);
        assert_eq!(original.compact(), scored.compact());
    }

    #[test]
    fn replacing_score_preserves_moving_piece_and_move() {
        let mv = ChessMove::new(Square::new(1), Square::new(18), MoveType::Capture)
            .with_piece_moving(PieceType::Knight)
            .with_score(1023);

        for score in 0..=1023 {
            let updated = mv.with_score(score);
            assert_eq!(updated.score(), score);
            assert_eq!(updated.piece_moving(), Some(PieceType::Knight));
            assert_eq!(updated.compact(), mv.compact());
        }
    }

    #[test]
    #[should_panic]
    fn rejects_score_above_ten_bits() {
        ChessMove::NONE.with_score(1024);
    }

    #[test]
    fn replacing_moving_piece_preserves_score_and_move() {
        let mv = ChessMove::new(Square::new(56), Square::new(63), MoveType::Capture);
        assert_eq!(mv.piece_moving(), Some(PieceType::Pawn));

        let scored = mv.with_score(1023).with_piece_moving(PieceType::Queen);
        for code in 0..6 {
            let piece = PieceType::try_from(code).unwrap();
            let updated = scored.with_piece_moving(piece);
            assert_eq!(updated.piece_moving(), Some(piece));
            assert_eq!(updated.score(), 1023);
            assert_eq!(updated, mv);
            assert_eq!(updated.compact(), mv.compact());
        }
    }

    #[test]
    fn invalid_moving_piece_codes_return_none() {
        for code in [6, 7] {
            let mv = ChessMove(code << ChessMove::PIECE_MOVING_SHIFT);
            assert_eq!(mv.piece_moving(), None);
        }
    }

    #[test]
    fn classifies_all_move_types() {
        use MoveType::*;
        let cases = [
            (Quiet, false, None),
            (DoublePush, false, None),
            (KingSideCastling, false, None),
            (QueenSideCastling, false, None),
            (Capture, true, None),
            (EnPassant, true, None),
            (PromoteKnight, false, Some(PieceType::Knight)),
            (PromoteBishop, false, Some(PieceType::Bishop)),
            (PromoteRook, false, Some(PieceType::Rook)),
            (PromoteQueen, false, Some(PieceType::Queen)),
            (CapturePromoteKnight, true, Some(PieceType::Knight)),
            (CapturePromoteBishop, true, Some(PieceType::Bishop)),
            (CapturePromoteRook, true, Some(PieceType::Rook)),
            (CapturePromoteQueen, true, Some(PieceType::Queen)),
        ];

        for (kind, capture, promotion) in cases {
            let mv = ChessMove::new(Square::new(54), Square::new(63), kind);
            assert_eq!(mv.is_capture(), capture, "{kind:?}");
            assert_eq!(mv.is_promotion(), promotion.is_some(), "{kind:?}");
            assert_eq!(mv.promotion(), promotion, "{kind:?}");
            assert_eq!(mv.is_quiet(), kind == Quiet);
            assert_eq!(mv.is_double_push(), kind == DoublePush);
            assert_eq!(mv.is_en_passant(), kind == EnPassant);
            assert_eq!(mv.is_king_side_castling(), kind == KingSideCastling);
            assert_eq!(mv.is_queen_side_castling(), kind == QueenSideCastling);
            assert_eq!(mv.is_castling(), kind == KingSideCastling || kind == QueenSideCastling);
        }
    }

    #[test]
    fn move_can_be_built_and_decoded_at_compile_time() {
        const MV: ChessMove = ChessMove::new(
            Square::from_coordinates(6, 6),
            Square::from_mask(1 << 63),
            MoveType::CapturePromoteQueen,
        )
        .with_piece_moving(PieceType::Pawn)
        .with_score(500);

        const {
            assert!(MV.from().index() == 54 && MV.to().index() == 63);
            assert!(!MV.is_none() && MV.score() == 500);
            assert!(matches!(MV.piece_moving(), Some(PieceType::Pawn)));
            assert!(matches!(MV.move_type(), MoveType::CapturePromoteQueen));
            assert!(MV.is_capture() && MV.is_promotion());
            assert!(matches!(MV.promotion(), Some(PieceType::Queen)));
            assert!(!MV.is_quiet() && !MV.is_double_push() && !MV.is_en_passant());
            assert!(!MV.is_castling() && !MV.is_king_side_castling() && !MV.is_queen_side_castling());
        }
    }
}
