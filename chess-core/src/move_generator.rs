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
