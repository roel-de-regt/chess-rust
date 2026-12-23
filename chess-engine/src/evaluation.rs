//! Static evaluation and incremental state for search.
//!
//! ```
//! use chess_core::{position::Position, notation::san};
//! use chess_engine::evaluation::{Evaluator, PositionalEvaluator};
//!
//! let position = Position::initial();
//! let state = PositionalEvaluator::initialize(&position);
//! let (next, played) = position.make_move(san::parse(&position, "e4")?);
//! let updated = PositionalEvaluator::update(&position, state, played);
//! assert_eq!(updated, PositionalEvaluator::initialize(&next));
//! assert_eq!(PositionalEvaluator::evaluate(&next, updated), -40);
//! # Ok::<(), &'static str>(())
//! ```

mod advanced;
mod mobility;
mod pawn_structure;
mod piece_square_tables;
mod positional;
mod standard;
mod state;

pub use advanced::AdvancedEvaluator;
pub use positional::PositionalEvaluator;
pub use standard::StandardEvaluator;
pub use state::EvaluationState;

use chess_core::{chess_move::ChessMove, position::Position};

/// A statically dispatched evaluator with a copyable state per search node.
pub trait Evaluator {
    type State: Copy;

    fn initialize(position: &Position) -> Self::State;

    /// Returns the child state given the parent position, its state, and a legal move.
    #[must_use]
    fn update(position: &Position, state: Self::State, mv: ChessMove) -> Self::State;

    /// Returns centipawns from the perspective of the side to move.
    fn evaluate(position: &Position, state: Self::State) -> i32;
}

#[cfg(test)]
mod tests;
