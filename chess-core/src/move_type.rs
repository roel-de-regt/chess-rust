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

impl TryFrom<u8> for MoveType {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0  => Ok(Self::Quiet),
            1  => Ok(Self::DoublePush),
            2  => Ok(Self::KingSideCastling),
            3  => Ok(Self::QueenSideCastling),
            4  => Ok(Self::Capture),
            5  => Ok(Self::EnPassant),
            8  => Ok(Self::PromoteKnight),
            9  => Ok(Self::PromoteBishop),
            10 => Ok(Self::PromoteRook),
            11 => Ok(Self::PromoteQueen),
            12 => Ok(Self::CapturePromoteKnight),
            13 => Ok(Self::CapturePromoteBishop),
            14 => Ok(Self::CapturePromoteRook),
            15 => Ok(Self::CapturePromoteQueen),
            _  => Err(value),
        }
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
