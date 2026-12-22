use crate::move_generator::{MoveFilter, legal_moves};
use crate::position::Position;

/// Counts legal move sequences of exactly `depth` plies, or returns
/// `None` if the node count overflows a u64. Draw rules are ignored.
pub fn perft(position: &Position, depth: u8) -> Option<u64> {
    if depth == 0 {
        return Some(1);
    }
    let mut moves = legal_moves(position, u64::MAX, u64::MAX, MoveFilter::All);
    if depth == 1 {
        return Some(moves.count() as u64);
    }
    moves.try_fold(0u64, |total, mv| {
        let (next, _) = position.make_move(mv);
        total.checked_add(perft(&next, depth - 1)?)
    })
}
