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
use crate::move_type::MoveType;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::square::Square;
use crate::squares::Squares;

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

/// Returns the target and the pawns that could capture there before king-safety checks.
pub(crate) fn en_passant_candidates(position: &Position) -> Option<(Square, u64)> {
    let target = position.en_passant_target()?;
    let board = position.board();
    let side = position.side_to_move();
    let (rank, step) = if side == Side::White { (5, -1) } else { (2, 1) };
    let pawns = board.piece_mask(Piece::new(side, PieceType::Pawn));
    let sources = pawn_attacks(target.mask(), !side) & pawns;
    if sources == 0
        || target.rank() != rank
        || board.is_occupied(target)
        || board.piece_at(target.offset(0, step).unwrap())
            != Some(Piece::new(!side, PieceType::Pawn))
    {
        return None;
    }
    Some((target, sources))
}

/// The en passant target only when at least one capture leaves the king safe.
pub fn legal_en_passant_target(position: &Position) -> Option<Square> {
    let (target, sources) = en_passant_candidates(position)?;
    let board = position.board();
    let side = position.side_to_move();
    let kings = board.piece_mask(Piece::new(side, PieceType::King));
    if !kings.is_power_of_two() {
        // Partial boards used by the pseudo-move generators may omit kings.
        return None;
    }
    Squares::new(sources)
        .any(|from| {
            let mv = ChessMove::new(from, target, MoveType::EnPassant)
                .with_piece_moving(PieceType::Pawn);
            leaves_king_safe(board, side, mv)
        })
        .then_some(target)
}

#[cfg(test)]
mod tests;
