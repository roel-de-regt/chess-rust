use super::leaper::generate_leaper_attacks;
use crate::board::Board;
use crate::chess_move::ChessMove;
use crate::move_generator::{MoveFilter, is_square_attacked};
use crate::move_type::MoveType;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::side::Side;
use crate::square::Square;

const ATTACKS: [u64; 64] = generate_leaper_attacks(&[
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
]);

pub const fn attacks(square: Square) -> u64 {
    ATTACKS[square.index() as usize]
}

pub const fn is_attacked_by_king(board: &Board, square: Square, side: Side) -> bool {
    attacks(square) & board.piece_mask(Piece::new(side, PieceType::King)) != 0
}

/// Standard castling requires an unobstructed path and a safe start and transit.
/// As with ordinary king moves, final-square safety is checked after making the move.
fn castles(
    p: &Position,
    from_mask: u64,
    to_mask: u64,
    filter: MoveFilter,
) -> [Option<ChessMove>; 2] {
    let side = p.side_to_move();
    let rights = p.castling_rights();
    let board = p.board();
    let base = if side == Side::White { 0 } else { 56 };
    let from = Square::new(base + 4);
    if !matches!(filter, MoveFilter::Quiet | MoveFilter::All)
        || !rights.has_any(side)
        || from_mask & from.mask() == 0
        || board.piece_at(from) != Some(Piece::new(side, PieceType::King))
        || is_square_attacked(board, from, !side)
    {
        return [None; 2];
    }

    let castle = |allowed, rook, path: u64, transit, dest, kind| {
        let to = Square::new(base + dest);
        if allowed
            && to_mask & to.mask() != 0
            && board.occupied() & (path << base) == 0
            && board.piece_at(Square::new(base + rook)) == Some(Piece::new(side, PieceType::Rook))
            && !is_square_attacked(board, Square::new(base + transit), !side)
        {
            Some(ChessMove::new(from, to, kind).with_piece_moving(PieceType::King))
        } else {
            None
        }
    };
    [
        castle(
            rights.has_king_side(side),
            7,
            0x60,
            5,
            6,
            MoveType::KingSideCastling,
        ),
        castle(
            rights.has_queen_side(side),
            0,
            0x0e,
            3,
            2,
            MoveType::QueenSideCastling,
        ),
    ]
}

pub fn pseudo_moves(
    position: &Position,
    from_mask: u64,
    to_mask: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    super::ordinary_moves(
        position,
        from_mask,
        to_mask,
        filter,
        PieceType::King,
        |square, _| attacks(square),
    )
    .chain(
        castles(position, from_mask, to_mask, filter)
            .into_iter()
            .flatten(),
    )
}
