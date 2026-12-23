use super::{EvaluationState, Evaluator, piece_square_tables::weight};
use chess_core::{
    chess_move::ChessMove, piece::Piece, piece_type::PieceType, position::Position, side::Side,
    square::Square,
};

/// Tapered material and piece-square evaluation, with no mobility or pawn terms.
pub struct PositionalEvaluator;

const fn phase(kind: PieceType) -> i32 {
    match kind {
        PieceType::Pawn | PieceType::King => 0,
        PieceType::Knight | PieceType::Bishop => 1,
        PieceType::Rook => 2,
        PieceType::Queen => 4,
    }
}

impl EvaluationState {
    fn add(&mut self, piece: Piece, square: Square) {
        let w = weight(piece, square);
        self.middlegame += w.middlegame;
        self.endgame += w.endgame;
        self.phase += phase(piece.piece_type());
    }

    fn remove(&mut self, piece: Piece, square: Square) {
        let w = weight(piece, square);
        self.middlegame -= w.middlegame;
        self.endgame -= w.endgame;
        self.phase -= phase(piece.piece_type());
    }
}

impl Evaluator for PositionalEvaluator {
    type State = EvaluationState;

    fn initialize(position: &Position) -> EvaluationState {
        let mut state = EvaluationState::default();
        for (square, piece) in position.pieces() {
            state.add(piece, square);
        }
        state
    }

    /// Accepts compact moves or the enriched move returned by `Position::make_move`.
    fn update(position: &Position, mut state: EvaluationState, mv: ChessMove) -> EvaluationState {
        let side = position.side_to_move();
        let mover = position.moving_piece(mv).expect("missing moving piece");
        let placed = mv.promotion().map_or(mover, |kind| Piece::new(side, kind));
        state.remove(mover, mv.from());
        state.add(placed, mv.to());

        if mv.is_capture() {
            let square = if mv.is_en_passant() {
                Square::from_coordinates(mv.to().file(), mv.from().rank())
            } else {
                mv.to()
            };
            let victim = match mv.piece_captured() {
                Some(kind) => Piece::new(!side, kind),
                None => position.piece_at(square).expect("missing captured piece"),
            };
            state.remove(victim, square);
        }

        if mv.is_castling() {
            let rook = Piece::new(side, PieceType::Rook);
            let (from, to) = if mv.is_king_side_castling() {
                (7, 5)
            } else {
                (0, 3)
            };
            let rank = mv.from().rank();
            state.remove(rook, Square::from_coordinates(from, rank));
            state.add(rook, Square::from_coordinates(to, rank));
        }
        state
    }

    fn evaluate(position: &Position, state: EvaluationState) -> i32 {
        match position.side_to_move() {
            Side::White => state.score(),
            Side::Black => -state.score(),
        }
    }
}
