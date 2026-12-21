use crate::board::Board;
use crate::chess_move::ChessMove;
use crate::move_generator::MoveFilter;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::side::Side;
use crate::square::Square;

fn rays(from: Square, occupied: u64, directions: &[(i8, i8)]) -> u64 {
    let mut result = 0;
    for &(dx, dy) in directions {
        let mut current = from;
        while let Some(next) = current.offset(dx, dy) {
            result |= next.mask();
            if occupied & next.mask() != 0 {
                break;
            }
            current = next;
        }
    }
    result
}

/// Diagonal rays including the first blocker in each direction.
pub fn bishop_attacks(from: Square, occupied: u64) -> u64 {
    rays(from, occupied, &[(-1, -1), (-1, 1), (1, -1), (1, 1)])
}

/// Rank and file rays including the first blocker in each direction.
pub fn rook_attacks(from: Square, occupied: u64) -> u64 {
    rays(from, occupied, &[(-1, 0), (1, 0), (0, -1), (0, 1)])
}

pub fn queen_attacks(from: Square, occupied: u64) -> u64 {
    rook_attacks(from, occupied) | bishop_attacks(from, occupied)
}

pub fn is_square_attacked(board: &Board, square: Square, by_side: Side) -> bool {
    let queens = board.piece_mask(Piece::new(by_side, PieceType::Queen));
    let diagonal = queens | board.piece_mask(Piece::new(by_side, PieceType::Bishop));
    let straight = queens | board.piece_mask(Piece::new(by_side, PieceType::Rook));
    let occupied = board.occupied();
    (diagonal != 0 && bishop_attacks(square, occupied) & diagonal != 0)
        || (straight != 0 && rook_attacks(square, occupied) & straight != 0)
}

pub fn pseudo_bishop_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    super::ordinary_moves(p, from, to, filter, PieceType::Bishop, bishop_attacks)
}

pub fn pseudo_rook_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    super::ordinary_moves(p, from, to, filter, PieceType::Rook, rook_attacks)
}

pub fn pseudo_queen_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    super::ordinary_moves(p, from, to, filter, PieceType::Queen, queen_attacks)
}
