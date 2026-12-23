use crate::board::Board;
use crate::side::Side;

pub use crate::generators::knight::{
    attacks as knight_attacks, is_square_attacked as is_attacked_by_knight,
    pseudo_moves as pseudo_knight_moves,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveFilter {
    None,
    Tactical,
    Quiet,
    All,
}

impl MoveFilter {
    /// Candidate destinations for ordinary captures and quiet moves.
    /// Pawn promotions and en passant require separate handling.
    pub const fn targets(self, board: &Board, side: Side) -> u64 {
        match self {
            Self::None => 0,
            Self::Tactical => board.occupancy(side.opposite()),
            Self::Quiet => board.empty(),
            Self::All => !board.occupancy(side),
        }
    }
}

use crate::chess_move::ChessMove;
use crate::position::Position;
use crate::square::Square;

pub use crate::generators::king::{
    attacks as king_attacks, is_attacked_by_king, pseudo_moves as pseudo_king_moves,
};
pub use crate::generators::pawn::{
    attacks as pawn_attacks, is_square_attacked as is_attacked_by_pawn,
    pseudo_moves as pseudo_pawn_moves,
};
pub use crate::generators::sliding::{
    bishop_attacks, is_square_attacked as is_attacked_by_slider, pseudo_bishop_moves,
    pseudo_queen_moves, pseudo_rook_moves, queen_attacks, rook_attacks,
};

/// Geometric attacks include pinned pieces and defended friendly squares.
pub fn is_square_attacked(board: &Board, square: Square, by_side: Side) -> bool {
    is_attacked_by_pawn(board, square, by_side)
        || is_attacked_by_knight(board, square, by_side)
        || is_attacked_by_king(board, square, by_side)
        || is_attacked_by_slider(board, square, by_side)
}

/// Generates candidates without checking whether the moving king ends up in check.
/// Use u64::MAX for unrestricted source or destination squares.
pub fn pseudo_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    pseudo_pawn_moves(p, from, to, filter)
        .chain(pseudo_knight_moves(p, from, to, filter))
        .chain(pseudo_bishop_moves(p, from, to, filter))
        .chain(pseudo_rook_moves(p, from, to, filter))
        .chain(pseudo_queen_moves(p, from, to, filter))
        .chain(pseudo_king_moves(p, from, to, filter))
}

/// Generates legal moves for a valid standard chess position, tactical moves first.
/// Use u64::MAX for unrestricted masks. The moving side must have exactly one king.
pub fn legal_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + '_ {
    [MoveFilter::Tactical, MoveFilter::Quiet]
        .into_iter()
        .filter(move |&phase| filter == MoveFilter::All || filter == phase)
        .flat_map(move |phase| pseudo_moves(p, from, to, phase))
        .filter(move |&mv| leaves_king_safe(p.board(), p.side_to_move(), mv))
}

// A legality probe only needs piece placement. Building a Position here would
// also update the hash, which itself checks the legality of en passant.
pub(crate) fn leaves_king_safe(board: &Board, side: Side, mv: ChessMove) -> bool {
    let mut next = board.clone();
    let _ = next.apply_move(mv, side);
    !is_square_attacked(&next, next.king_square(side), !side)
}

#[cfg(test)]
mod tests;
