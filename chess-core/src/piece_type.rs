#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceType {
    None = 0,
    Pawn = 1,
    Knight = 2,
    Bishop = 3,
    Rook = 4,
    Queen = 5,
    King = 6,
}

impl TryFrom<u8> for PieceType {
    type Error = ();
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(PieceType::None),
            1 => Ok(PieceType::Pawn),
            2 => Ok(PieceType::Knight),
            3 => Ok(PieceType::Bishop),
            4 => Ok(PieceType::Rook),
            5 => Ok(PieceType::Queen),
            6 => Ok(PieceType::King),
            _ => Err(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_all_piece_types() {
        let pieces = [
            PieceType::None,
            PieceType::Pawn,
            PieceType::Knight,
            PieceType::Bishop,
            PieceType::Rook,
            PieceType::Queen,
            PieceType::King,
        ];

        for (code, piece) in (0u8..).zip(pieces) {
            assert_eq!(piece as u8, code);
            assert_eq!(PieceType::try_from(code), Ok(piece));
        }
    }

    #[test]
    fn rejects_invalid_piece_codes() {
        for code in 7..=u8::MAX {
            assert_eq!(PieceType::try_from(code), Err(()));
        }
    }
}
