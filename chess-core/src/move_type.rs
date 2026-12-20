/// Four-bit code stored in bits 12–15 of a move.
///
/// Bit 2 marks captures, including en passant. Bit 3 marks promotions.
/// For promotions, bits 0–1 select knight, bishop, rook, or queen in that order.
/// Codes 6 and 7 are reserved.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveType {
    Quiet                = 0b0000,
    DoublePush           = 0b0001,
    KingSideCastling     = 0b0010,
    QueenSideCastling    = 0b0011,

    Capture              = 0b0100,
    EnPassant            = 0b0101,

    PromoteKnight        = 0b1000,
    PromoteBishop        = 0b1001,
    PromoteRook          = 0b1010,
    PromoteQueen         = 0b1011,

    CapturePromoteKnight = 0b1100,
    CapturePromoteBishop = 0b1101,
    CapturePromoteRook   = 0b1110,
    CapturePromoteQueen  = 0b1111,
}

impl MoveType {
    pub(crate) const fn from_code(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Quiet),
            1 => Some(Self::DoublePush),
            2 => Some(Self::KingSideCastling),
            3 => Some(Self::QueenSideCastling),
            4 => Some(Self::Capture),
            5 => Some(Self::EnPassant),
            8 => Some(Self::PromoteKnight),
            9 => Some(Self::PromoteBishop),
            10 => Some(Self::PromoteRook),
            11 => Some(Self::PromoteQueen),
            12 => Some(Self::CapturePromoteKnight),
            13 => Some(Self::CapturePromoteBishop),
            14 => Some(Self::CapturePromoteRook),
            15 => Some(Self::CapturePromoteQueen),
            _ => None,
        }
    }
}

impl TryFrom<u8> for MoveType {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_code(value).ok_or(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_all_move_types() {
        let cases = [
            (0, MoveType::Quiet),
            (1, MoveType::DoublePush),
            (2, MoveType::KingSideCastling),
            (3, MoveType::QueenSideCastling),
            (4, MoveType::Capture),
            (5, MoveType::EnPassant),
            (8, MoveType::PromoteKnight),
            (9, MoveType::PromoteBishop),
            (10, MoveType::PromoteRook),
            (11, MoveType::PromoteQueen),
            (12, MoveType::CapturePromoteKnight),
            (13, MoveType::CapturePromoteBishop),
            (14, MoveType::CapturePromoteRook),
            (15, MoveType::CapturePromoteQueen),
        ];

        for (code, move_type) in cases {
            assert_eq!(move_type as u8, code);
            assert_eq!(MoveType::try_from(code), Ok(move_type));
        }
    }

    #[test]
    fn rejects_invalid_codes_and_returns_original_value() {
        for code in (6..=7).chain(16..=u8::MAX) {
            assert_eq!(MoveType::try_from(code), Err(code));
        }
    }

    #[test]
    fn move_type_size() {
        assert_eq!(size_of::<MoveType>(), 1);
    }
}
