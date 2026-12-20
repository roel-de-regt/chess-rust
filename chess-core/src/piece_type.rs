#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceType {
    Pawn   = 0,
    Knight = 1,
    Bishop = 2,
    Rook   = 3,
    Queen  = 4,
    King   = 5,
}

impl PieceType {
    pub const fn index(self) -> usize {
        self as usize
    }

    pub(crate) const fn from_code(value: u8) -> Option<Self> {
        match value {
            0 => Some(PieceType::Pawn),
            1 => Some(PieceType::Knight),
            2 => Some(PieceType::Bishop),
            3 => Some(PieceType::Rook),
            4 => Some(PieceType::Queen),
            5 => Some(PieceType::King),
            _ => None,
        }
    }
}

impl TryFrom<u8> for PieceType {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::from_code(value).ok_or(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piece_type_size() {
        assert_eq!(size_of::<PieceType>(), 1);
    }

    #[test]
    fn optional_piece_type_size() {
        assert_eq!(size_of::<Option<PieceType>>(), 1);
    }

    #[test]
    fn round_trip_all_piece_types() {
        let pieces = [
            PieceType::Pawn,
            PieceType::Knight,
            PieceType::Bishop,
            PieceType::Rook,
            PieceType::Queen,
            PieceType::King,
        ];

        for (code, piece) in (0u8..).zip(pieces) {
            assert_eq!(piece as u8, code);
            assert_eq!(piece.index(), code as usize);
            assert_eq!(PieceType::try_from(code), Ok(piece));
        }
    }

    #[test]
    fn rejects_invalid_piece_codes() {
        for code in 6..=u8::MAX {
            assert_eq!(PieceType::try_from(code), Err(()));
        }
    }
}
