#[repr(i8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    BlackKing = -6,
    BlackQueen = -5,
    BlackRook = -4,
    BlackBishop = -3,
    BlackKnight = -2,
    BlackPawn = -1,
    Empty = 0,
    WhitePawn = 1,
    WhiteKnight = 2,
    WhiteBishop = 3,
    WhiteRook = 4,
    WhiteQueen = 5,
    WhiteKing = 6,    
}