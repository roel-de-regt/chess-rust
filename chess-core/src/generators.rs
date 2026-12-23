pub(crate) mod king;
pub(crate) mod knight;
mod leaper;
mod magic_bitboards;
pub(crate) mod pawn;
pub(crate) mod sliding;
mod sliding_attack_reference;

use crate::chess_move::ChessMove;
use crate::move_generator::MoveFilter;
use crate::move_type::MoveType;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::square::Square;
use crate::squares::Squares;

/// Ordinary non-pawn moves. Attack masks include the first blocker, even a friendly one.
fn ordinary_moves<F: Fn(Square, u64) -> u64 + Copy>(
    position: &Position,
    from_mask: u64,
    to_mask: u64,
    filter: MoveFilter,
    kind: PieceType,
    attacks: F,
) -> impl Iterator<Item = ChessMove> + use<F> {
    let board = position.board();
    let side = position.side_to_move();
    let sources = board.piece_mask(Piece::new(side, kind)) & from_mask;
    let occupied = board.occupied();
    let opponents = board.occupancy(!side);
    let targets = filter.targets(board, side) & to_mask;

    Squares::new(sources).flat_map(move |from| {
        Squares::new(attacks(from, occupied) & targets).map(move |to| {
            let move_type = if opponents & to.mask() != 0 {
                MoveType::Capture
            } else {
                MoveType::Quiet
            };
            ChessMove::new(from, to, move_type).with_piece_moving(kind)
        })
    })
}
