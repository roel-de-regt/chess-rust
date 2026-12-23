use super::{EvaluationState, Evaluator, StandardEvaluator, pawn_structure};
use chess_core::{chess_move::ChessMove, position::Position};

/// Standard evaluation plus passed, protected and phalanx pawns.
pub struct AdvancedEvaluator;

impl Evaluator for AdvancedEvaluator {
    type State = EvaluationState;

    fn initialize(position: &Position) -> Self::State {
        StandardEvaluator::initialize(position)
    }

    fn update(position: &Position, state: Self::State, mv: ChessMove) -> Self::State {
        StandardEvaluator::update(position, state, mv)
    }

    fn evaluate(position: &Position, state: Self::State) -> i32 {
        StandardEvaluator::evaluate(position, state) + pawn_structure::evaluate(position)
    }
}
