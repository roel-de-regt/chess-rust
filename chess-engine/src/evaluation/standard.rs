use super::{EvaluationState, Evaluator, PositionalEvaluator, mobility};
use chess_core::{chess_move::ChessMove, position::Position};

/// Material, piece-square weights and mobility.
pub struct StandardEvaluator;

impl Evaluator for StandardEvaluator {
    type State = EvaluationState;

    fn initialize(position: &Position) -> Self::State {
        PositionalEvaluator::initialize(position)
    }

    fn update(position: &Position, state: Self::State, mv: ChessMove) -> Self::State {
        PositionalEvaluator::update(position, state, mv)
    }

    fn evaluate(position: &Position, state: Self::State) -> i32 {
        PositionalEvaluator::evaluate(position, state) + mobility::evaluate(position)
    }
}
