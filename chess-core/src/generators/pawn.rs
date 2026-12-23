use crate::board::Board;
use crate::chess_move::ChessMove;
use crate::move_generator::MoveFilter;
use crate::move_type::MoveType::{self, *};
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::side::Side;
use crate::square::Square;
use crate::squares::Squares;

const FILE_A: u64 = 0x0101_0101_0101_0101;
const FILE_H: u64 = FILE_A << 7;
const RANK_2: u64 = 0xff << 8;
const RANK_5: u64 = 0xff << 32;
const RANK_7: u64 = 0xff << 48;

/// Diagonal attacks of all supplied pawns, independent of occupancy.
pub const fn attacks(pawns: u64, side: Side) -> u64 {
    match side {
        Side::White => ((pawns & !FILE_A) << 7) | ((pawns & !FILE_H) << 9),
        Side::Black => ((pawns & !FILE_A) >> 9) | ((pawns & !FILE_H) >> 7),
    }
}

pub const fn is_square_attacked(board: &Board, square: Square, side: Side) -> bool {
    let pawns = board.piece_mask(Piece::new(side, PieceType::Pawn));
    attacks(pawns, side) & square.mask() != 0
}

/// Generates pushes, captures, promotions and en passant. All promotions are tactical.
pub fn pseudo_moves(
    position: &Position,
    from_mask: u64,
    to_mask: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    let board = position.board();
    let side = position.side_to_move();
    // Mirror ranks for Black so all source masks use White's forward offsets.
    let orient = |mask: u64| {
        if side == Side::Black {
            mask.swap_bytes()
        } else {
            mask
        }
    };
    let pawns = orient(board.piece_mask(Piece::new(side, PieceType::Pawn)) & from_mask);
    let destinations = orient(to_mask);
    let empty = orient(board.empty());
    let opponents = orient(board.occupancy(!side)) & destinations;
    let victims = orient(board.piece_mask(Piece::new(!side, PieceType::Pawn)));
    let ep = orient(position.en_passant_target().map_or(0, Square::mask))
        & destinations
        & empty
        & (victims << 8);
    let quiet = matches!(filter, MoveFilter::Quiet | MoveFilter::All);
    let tactical = matches!(filter, MoveFilter::Tactical | MoveFilter::All);
    let forward = pawns & (empty >> 8);
    let single = forward & (destinations >> 8);
    let double = forward & RANK_2 & ((empty & destinations) >> 16);
    let left = pawns & !FILE_A;
    let right = pawns & !FILE_H;

    // Each batch contains source squares and a forward offset.
    let batches = [
        (quiet, single & !RANK_7, 8, Quiet),
        (quiet, double, 16, DoublePush),
        (tactical, single & RANK_7, 8, Quiet),
        (tactical, left & (opponents >> 7), 7, Capture),
        (tactical, right & (opponents >> 9), 9, Capture),
        (tactical, left & RANK_5 & (ep >> 7), 7, EnPassant),
        (tactical, right & RANK_5 & (ep >> 9), 9, EnPassant),
    ];
    batches
        .into_iter()
        .filter(|&(enabled, _, _, _)| enabled)
        .flat_map(move |(_, sources, offset, kind)| {
            Squares::new(sources).flat_map(move |source| {
                let target = Square::new(source.index() as u8 + offset);
                let promotion = target.rank() == 7;
                let (from, to) = if side == Side::Black {
                    (source.flip_vertical(), target.flip_vertical())
                } else {
                    (source, target)
                };
                move_types(kind, promotion).iter().map(move |&kind| {
                    ChessMove::new(from, to, kind).with_piece_moving(PieceType::Pawn)
                })
            })
        })
}

fn move_types(kind: MoveType, promotion: bool) -> &'static [MoveType] {
    match (kind, promotion) {
        (Capture, true) => &[
            CapturePromoteQueen,
            CapturePromoteRook,
            CapturePromoteBishop,
            CapturePromoteKnight,
        ],
        (Quiet, true) => &[PromoteQueen, PromoteRook, PromoteBishop, PromoteKnight],
        (Capture, false) => &[Capture],
        (Quiet, false) => &[Quiet],
        (DoublePush, false) => &[DoublePush],
        (EnPassant, false) => &[EnPassant],
        _ => unreachable!("invalid pawn move batch"),
    }
}
