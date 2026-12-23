use crate::move_type::MoveType;
use crate::piece_type::PieceType;
use crate::square::Square;
use std::fmt;
use std::hash::{Hash, Hasher};

/// A packed move. Equality and hashing use only the low 16 bits.
///
/// | Bits | Contents |
/// | --- | --- |
/// | 0–5 | Source square |
/// | 6–11 | Destination square |
/// | 12–15 | Move type |
/// | 16–18 | Moving piece (0 unknown, 1–6 pawn through king, 7 reserved) |
/// | 19–21 | Captured piece (0 none or unknown, 1-6 pawn through king, 7 reserved) |
/// | 22–31 | Score |
///
/// The compact representation omits the moving piece and score.
#[must_use]
#[derive(Clone, Copy)]
pub struct ChessMove(u32);

impl ChessMove {
    const FROM_SHIFT: u32 = 0;
    const TO_SHIFT: u32 = 6;
    const TYPE_SHIFT: u32 = 12;
    const PIECE_MOVING_SHIFT: u32 = 16;
    const PIECE_CAPTURED_SHIFT: u32 = 19;
    const SCORE_SHIFT: u32 = 22;

    const SQUARE_MASK: u32 = 0x3F;
    const TYPE_MASK: u32 = 0xF;
    const PIECE_TYPE_MASK: u32 = 0x7;
    const SCORE_MASK: u32 = 0x3FF;
    const CAPTURE_MASK: u32 = 0b0100 << Self::TYPE_SHIFT;
    const PROMOTION_MASK: u32 = 0b1000 << Self::TYPE_SHIFT;
    const PROMOTION_PIECE_MASK: u32 = 0b11;

    pub const MAX_SCORE: u16 = Self::SCORE_MASK as u16;
    pub const NONE: Self = Self(0);

    pub const fn new(from: Square, to: Square, move_type: MoveType) -> Self {
        Self(
            ((from.index() as u32) << Self::FROM_SHIFT)
                | ((to.index() as u32) << Self::TO_SHIFT)
                | ((move_type as u32) << Self::TYPE_SHIFT),
        )
    }

    /// Checks the move type, without checking chess legality. Zero represents [Self::NONE].
    pub const fn from_compact(value: u16) -> Option<Self> {
        let move_type = ((value as u32 >> Self::TYPE_SHIFT) & Self::TYPE_MASK) as u8;

        match MoveType::from_code(move_type) {
            Some(_) => Some(Self(value as u32)),
            None => None,
        }
    }

    pub const fn compact(self) -> u16 {
        self.0 as u16
    }

    pub const fn is_none(self) -> bool {
        self.compact() == 0
    }

    pub const fn from(self) -> Square {
        Square::new(((self.0 >> Self::FROM_SHIFT) & Self::SQUARE_MASK) as u8)
    }

    pub const fn to(self) -> Square {
        Square::new(((self.0 >> Self::TO_SHIFT) & Self::SQUARE_MASK) as u8)
    }

    pub const fn move_type(self) -> MoveType {
        MoveType::from_code(((self.0 >> Self::TYPE_SHIFT) & Self::TYPE_MASK) as u8)
            .expect("Invalid move type")
    }

    pub const fn score(self) -> u16 {
        (self.0 >> Self::SCORE_SHIFT) as u16
    }

    pub const fn with_score(mut self, score: u16) -> Self {
        assert!(score <= Self::MAX_SCORE);

        self.0 = (self.0 & !(Self::SCORE_MASK << Self::SCORE_SHIFT))
            | ((score as u32) << Self::SCORE_SHIFT);

        self
    }

    pub const fn with_piece_moving(mut self, piece_type: PieceType) -> Self {
        self.0 = (self.0 & !(Self::PIECE_TYPE_MASK << Self::PIECE_MOVING_SHIFT))
            | ((piece_type as u32 + 1) << Self::PIECE_MOVING_SHIFT);

        self
    }

    pub const fn piece_moving(self) -> Option<PieceType> {
        let value = (self.0 >> Self::PIECE_MOVING_SHIFT) & Self::PIECE_TYPE_MASK;

        match value {
            1..=6 => PieceType::from_code((value - 1) as u8),
            _ => None,
        }
    }

    pub const fn piece_captured(self) -> Option<PieceType> {
        let value = (self.0 >> Self::PIECE_CAPTURED_SHIFT)
            & Self::PIECE_TYPE_MASK;

        match value {
            1..=6 => PieceType::from_code((value - 1) as u8),
            _ => None,
        }
    }

    pub const fn with_piece_captured(
        mut self,
        piece_type: Option<PieceType>,
    ) -> Self {
        let value = match piece_type {
            Some(piece) => piece as u32 + 1,
            None => 0,
        };

        self.0 = (self.0
            & !(Self::PIECE_TYPE_MASK << Self::PIECE_CAPTURED_SHIFT))
            | (value << Self::PIECE_CAPTURED_SHIFT);

        self
    }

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
        matches!(
            self.move_type(),
            MoveType::KingSideCastling | MoveType::QueenSideCastling
        )
    }

    pub const fn is_king_side_castling(self) -> bool {
        matches!(self.move_type(), MoveType::KingSideCastling)
    }

    pub const fn is_queen_side_castling(self) -> bool {
        matches!(self.move_type(), MoveType::QueenSideCastling)
    }

    pub const fn is_tactical(self) -> bool {
        self.is_capture() || self.is_promotion()
    }

    /// Includes double pawn pushes and castling. The sentinel is neither quiet nor tactical.
    pub const fn is_quiet(self) -> bool {
        !self.is_none() && !self.is_tactical()
    }

    pub const fn promotion(self) -> Option<PieceType> {
        if !self.is_promotion() {
            return None;
        }

        Some(
            match (self.0 >> Self::TYPE_SHIFT) & Self::PROMOTION_PIECE_MASK {
                0 => PieceType::Knight,
                1 => PieceType::Bishop,
                2 => PieceType::Rook,
                3 => PieceType::Queen,
                _ => unreachable!(),
            },
        )
    }
}

impl From<ChessMove> for u16 {
    fn from(mv: ChessMove) -> Self {
        mv.compact()
    }
}

impl TryFrom<u16> for ChessMove {
    type Error = u16;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Self::from_compact(value).ok_or(value)
    }
}

impl fmt::Debug for ChessMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_none() {
            return f.write_str("ChessMove::NONE");
        }

        f.debug_struct("ChessMove")
            .field("from", &format_args!("{}", self.from()))
            .field("to", &format_args!("{}", self.to()))
            .field("move_type", &self.move_type())
            .field("piece_moving", &self.piece_moving())
            .field("score", &self.score())
            .finish()
    }
}

impl PartialEq for ChessMove {
    fn eq(&self, other: &Self) -> bool {
        self.compact() == other.compact()
    }
}

impl Eq for ChessMove {}

impl Hash for ChessMove {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.compact().hash(state);
    }
}

impl fmt::Display for ChessMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_none() {
            return write!(f, "(none)");
        }

        let suffix = match self.promotion() {
            Some(PieceType::Knight) => "n",
            Some(PieceType::Bishop) => "b",
            Some(PieceType::Rook) => "r",
            Some(PieceType::Queen) => "q",
            _ => "",
        };

        write!(f, "{}{}{}", self.from(), self.to(), suffix)
    }
}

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
                    assert_eq!(mv.from().index(), usize::from(from));
                    assert_eq!(mv.to().index(), usize::from(to));
                    assert_eq!(mv.move_type(), move_type);
                    assert_eq!(mv.is_none(), from == 0 && to == 0 && code == 0);
                }
            }
        }
    }

    #[test]
    fn from_compact_round_trips_all_valid_encodings() {
        for value in (0..=0x5FFF).chain(0x8000..=u16::MAX) {
            let mv = ChessMove::from_compact(value).unwrap();
            assert_eq!(mv.compact(), value);
            assert_eq!(u16::from(mv), value);
            assert_eq!(ChessMove::try_from(value), Ok(mv));
        }
    }

    #[test]
    fn from_compact_rejects_reserved_move_types() {
        for value in 0x6000..=0x7FFF {
            assert_eq!(ChessMove::try_from(value), Err(value));
            assert_eq!(ChessMove::from_compact(value), None, "{value:#06x}");
        }
    }

    #[test]
    fn from_compact_decodes_zero_as_the_none_move() {
        const DECODED: Option<ChessMove> = ChessMove::from_compact(0);
        assert_eq!(DECODED, Some(ChessMove::NONE));
    }

    #[test]
    fn from_compact_restores_move_without_metadata() {
        let mv = ChessMove::new(Square::new(1), Square::new(18), MoveType::Capture)
            .with_score(500)
            .with_piece_moving(PieceType::Knight)
            .with_piece_captured(Some(PieceType::Rook));

        let decoded = ChessMove::from_compact(mv.compact()).unwrap();
        assert_eq!(decoded, mv);
        assert_eq!(decoded.score(), 0);
        assert_eq!(decoded.piece_moving(), None);
        assert_eq!(decoded.piece_captured(), None);
    }

    #[test]
    fn replacing_and_clearing_captured_piece_preserves_other_fields() {
        const MV: ChessMove = ChessMove::new(Square::new(1), Square::new(18), MoveType::Capture)
            .with_piece_moving(PieceType::Knight)
            .with_score(ChessMove::MAX_SCORE);
        const CAPTURE: ChessMove = MV.with_piece_captured(Some(PieceType::Queen));
        const VICTIM: Option<PieceType> = CAPTURE.piece_captured();
        assert_eq!(VICTIM, Some(PieceType::Queen));
        assert_eq!(MV.piece_captured(), None);

        for code in 0..6 {
            let victim = PieceType::try_from(code).unwrap();
            let updated = CAPTURE.with_piece_captured(Some(victim));
            assert_eq!(updated.piece_captured(), Some(victim));
            assert_eq!(updated.piece_moving(), Some(PieceType::Knight));
            assert_eq!(updated.score(), ChessMove::MAX_SCORE);
            assert_eq!(updated.compact(), MV.compact());
            assert_eq!(updated.with_piece_captured(None).0, MV.0);
        }
    }

    #[test]
    fn score_and_mover_updates_preserve_captured_piece() {
        let mv = ChessMove::new(Square::new(1), Square::new(18), MoveType::Capture)
            .with_piece_captured(Some(PieceType::Rook))
            .with_score(ChessMove::MAX_SCORE)
            .with_piece_moving(PieceType::Knight);
        assert_eq!(mv.piece_captured(), Some(PieceType::Rook));
    }

    #[test]
    fn reserved_capture_code_decodes_as_none() {
        let mv = ChessMove(7 << ChessMove::PIECE_CAPTURED_SHIFT);
        assert_eq!(mv.piece_captured(), None);
    }

    #[test]
    fn none_has_zero_encoding() {
        assert!(ChessMove::NONE.is_none());
        assert!(!ChessMove::NONE.is_quiet());
        assert!(!ChessMove::NONE.is_tactical());
        assert_eq!(ChessMove::NONE.piece_moving(), None);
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
    fn hash_uses_only_the_compact_move() {
        use std::hash::{BuildHasher, RandomState};

        let hasher = RandomState::new();
        let mv = ChessMove::new(Square::new(1), Square::new(18), MoveType::Quiet);
        let annotated = mv
            .with_score(1023)
            .with_piece_moving(PieceType::Knight)
            .with_piece_captured(Some(PieceType::Pawn));

        assert_eq!(hasher.hash_one(mv), hasher.hash_one(mv.compact()));
        assert_eq!(hasher.hash_one(annotated), hasher.hash_one(mv));
    }

    #[test]
    fn hash_set_distinguishes_promotions_but_ignores_metadata() {
        use std::collections::HashSet;

        let from = Square::new(52);
        let to = Square::new(60);
        let queen = ChessMove::new(from, to, MoveType::PromoteQueen);
        let knight = ChessMove::new(from, to, MoveType::PromoteKnight);
        let mut moves = HashSet::new();

        assert!(moves.insert(queen));
        assert!(!moves.insert(queen.with_score(100)));
        assert!(moves.insert(knight));
    }

    #[test]
    fn debug_shows_move_fields_and_metadata() {
        let mv = ChessMove::new(Square::new(12), Square::new(28), MoveType::DoublePush)
            .with_piece_moving(PieceType::Pawn)
            .with_score(100);
        assert_eq!(
            format!("{mv:?}"),
            "ChessMove { from: e2, to: e4, move_type: DoublePush, piece_moving: Some(Pawn), score: 100 }"
        );
        assert_eq!(format!("{:?}", ChessMove::NONE), "ChessMove::NONE");
    }

    #[test]
    fn display_none_move() {
        assert_eq!(ChessMove::NONE.to_string(), "(none)");
        assert_eq!(ChessMove::NONE.with_score(42).to_string(), "(none)");
    }

    #[test]
    fn display_non_promotions_as_coordinates() {
        use MoveType::*;
        let cases = [
            (6, 21, Quiet, "g1f3"),
            (12, 28, DoublePush, "e2e4"),
            (4, 6, KingSideCastling, "e1g1"),
            (60, 58, QueenSideCastling, "e8c8"),
            (28, 35, Capture, "e4d5"),
            (36, 43, EnPassant, "e5d6"),
        ];

        for (from, to, kind, expected) in cases {
            let mv = ChessMove::new(Square::new(from), Square::new(to), kind);
            assert_eq!(mv.to_string(), expected);
        }
    }

    #[test]
    fn display_promotions_with_lowercase_piece_suffix() {
        use MoveType::*;
        let cases = [
            (PromoteKnight, 60, "e7e8n"),
            (PromoteBishop, 60, "e7e8b"),
            (PromoteRook, 60, "e7e8r"),
            (PromoteQueen, 60, "e7e8q"),
            (CapturePromoteKnight, 59, "e7d8n"),
            (CapturePromoteBishop, 59, "e7d8b"),
            (CapturePromoteRook, 59, "e7d8r"),
            (CapturePromoteQueen, 59, "e7d8q"),
        ];

        for (kind, to, expected) in cases {
            let mv = ChessMove::new(Square::new(52), Square::new(to), kind);
            assert_eq!(mv.to_string(), expected);
        }
    }

    #[test]
    fn chess_move_size() {
        assert_eq!(std::mem::size_of::<ChessMove>(), 4);
    }

    #[test]
    fn score_preserves_move_identity() {
        let original = ChessMove::new(Square::new(12), Square::new(20), MoveType::Quiet);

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
        let _ = ChessMove::NONE.with_score(ChessMove::MAX_SCORE + 1);
    }

    #[test]
    fn replacing_moving_piece_preserves_score_and_move() {
        let mv = ChessMove::new(Square::new(56), Square::new(63), MoveType::Capture);
        assert_eq!(mv.piece_moving(), None);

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
    fn unknown_and_reserved_moving_piece_codes_return_none() {
        for code in [0, 7] {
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
            assert_eq!(
                mv.is_quiet(),
                matches!(
                    kind,
                    Quiet | DoublePush | KingSideCastling | QueenSideCastling
                )
            );
            assert_eq!(mv.is_tactical(), capture || promotion.is_some());
            assert_eq!(mv.is_double_push(), kind == DoublePush);
            assert_eq!(mv.is_en_passant(), kind == EnPassant);
            assert_eq!(mv.is_king_side_castling(), kind == KingSideCastling);
            assert_eq!(mv.is_queen_side_castling(), kind == QueenSideCastling);
            assert_eq!(
                mv.is_castling(),
                kind == KingSideCastling || kind == QueenSideCastling
            );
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
            assert!(
                !MV.is_castling() && !MV.is_king_side_castling() && !MV.is_queen_side_castling()
            );
        }
    }
}
