use crate::piece_type::PieceType;
use crate::side::Side;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    WhitePawn   = 0,
    WhiteKnight = 1,
    WhiteBishop = 2,
    WhiteRook   = 3,
    WhiteQueen  = 4,
    WhiteKing   = 5,

    BlackPawn   = 6,
    BlackKnight = 7,
    BlackBishop = 8,
    BlackRook   = 9,
    BlackQueen  = 10,
    BlackKing   = 11,
}

impl Piece {

    pub const ALL: [Piece; 12] = [
        Self::WhitePawn,
        Self::WhiteKnight,
        Self::WhiteBishop,
        Self::WhiteRook,
        Self::WhiteQueen,
        Self::WhiteKing,
        Self::BlackPawn,
        Self::BlackKnight,
        Self::BlackBishop,
        Self::BlackRook,
        Self::BlackQueen,
        Self::BlackKing,
    ];
    
    pub const fn side(self) -> Side {
        if (self as u8) < 6 {
            Side::White
        } else {
            Side::Black
        }
    }

    pub const fn piece_type(self) -> PieceType {
        PieceType::from_code(self as u8 % 6).expect("Invalid piece type")
    }

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn new(side: Side, piece_type: PieceType) -> Self {
        const PIECES: [[Piece; 6]; 2] = [
            [
                Piece::WhitePawn,
                Piece::WhiteKnight,
                Piece::WhiteBishop,
                Piece::WhiteRook,
                Piece::WhiteQueen,
                Piece::WhiteKing,
            ],
            [
                Piece::BlackPawn,
                Piece::BlackKnight,
                Piece::BlackBishop,
                Piece::BlackRook,
                Piece::BlackQueen,
                Piece::BlackKing,
            ],
        ];

        PIECES[side.index()][piece_type.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piece_size() {
        assert_eq!(size_of::<Piece>(), 1);
    }

    #[test]
    fn optional_piece_size() {
        assert_eq!(size_of::<Option<Piece>>(), 1);
    }

    #[test]
    fn all_pieces_have_the_expected_side_and_index() {
        for (side, offset) in [(Side::White, 0), (Side::Black, 6)] {
            for code in 0..6 {
                let kind = PieceType::try_from(code).unwrap();
                let piece = Piece::new(side, kind);
                assert_eq!(piece.piece_type(), kind);
                assert_eq!(piece.side(), side);
                assert_eq!(piece.index(), offset + code as usize);
            }
        }
    }

    #[test]
    fn piece_can_be_inspected_at_compile_time() {
        const KING: Piece = Piece::new(Side::Black, PieceType::King);
        const DETAILS: (Side, usize) = (KING.side(), KING.index());
        assert_eq!(KING, Piece::BlackKing);
        assert_eq!(DETAILS, (Side::Black, 11));
    }
}
