use chess_core::{
    move_generator::pawn_attacks, piece::Piece, position::Position, side::Side, squares::Squares,
};

const PROTECTED_BONUS: i32 = 12;
const PHALANX_BONUS: i32 = 6;
const PASSED_BONUSES: [i32; 8] = [0, 0, 10, 20, 40, 70, 120, 0];
const FILE_A: u64 = 0x0101_0101_0101_0101;
const FILE_H: u64 = FILE_A << 7;

fn adjacent(pawns: u64) -> u64 {
    ((pawns & !FILE_H) << 1) | ((pawns & !FILE_A) >> 1)
}

// Start one rank behind the opposing pawns, then double the span with each shift.
// Opponents on the same rank do not prevent a pawn from being passed.
fn blocked_squares(opponents: u64, side: Side) -> u64 {
    let files = opponents | adjacent(opponents);
    match side {
        Side::White => {
            let mut blocked = files >> 8;
            blocked |= blocked >> 8;
            blocked |= blocked >> 16;
            blocked | (blocked >> 32)
        }
        Side::Black => {
            let mut blocked = files << 8;
            blocked |= blocked << 8;
            blocked |= blocked << 16;
            blocked | (blocked << 32)
        }
    }
}

pub(super) fn evaluate(position: &Position) -> i32 {
    let board = position.board();
    let white = board.piece_mask(Piece::WhitePawn);
    let black = board.piece_mask(Piece::BlackPawn);
    let score = for_side(white, black, Side::White) - for_side(black, white, Side::Black);
    if position.side_to_move() == Side::White {
        score
    } else {
        -score
    }
}

#[inline]
fn for_side(pawns: u64, opponents: u64, side: Side) -> i32 {
    let passers = pawns & !blocked_squares(opponents, side);
    let mut score = connectivity(pawns, side);
    for square in Squares::new(passers) {
        let relative = match side {
            Side::White => square,
            Side::Black => square.flip_vertical(),
        };
        score += PASSED_BONUSES[relative.rank() as usize];
    }
    score
}

fn connectivity(pawns: u64, side: Side) -> i32 {
    let protected = pawns & pawn_attacks(pawns, side);
    // Each pawn gets the bonus once even if it has neighbors on both sides.
    let phalanx = pawns & adjacent(pawns);
    PROTECTED_BONUS * protected.count_ones() as i32 + PHALANX_BONUS * phalanx.count_ones() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use chess_core::{piece_type::PieceType, square::Square};

    #[test]
    fn blocked_squares_match_file_and_rank_geometry_for_every_pair() {
        for from in Squares::all() {
            for other in Squares::all() {
                let near_file = from.file().abs_diff(other.file()) <= 1;
                for side in [Side::White, Side::Black] {
                    let ahead = match side {
                        Side::White => other.rank() > from.rank(),
                        Side::Black => other.rank() < from.rank(),
                    };
                    let mask = blocked_squares(other.mask(), side);
                    assert_eq!(
                        mask & from.mask() != 0,
                        near_file && ahead,
                        "{side:?} {from} {other}"
                    );
                }
            }
        }
    }

    #[test]
    fn relative_rank_bonuses_are_mirrored() {
        for (rank, bonus) in (0..8).zip([0, 0, 10, 20, 40, 70, 120, 0]) {
            let pawn = Square::from_coordinates(4, rank);
            assert_eq!(for_side(pawn.mask(), 0, Side::White), bonus);
            assert_eq!(for_side(pawn.flip_vertical().mask(), 0, Side::Black), bonus);
        }
    }

    #[test]
    fn matches_hand_counted_passed_pawns() {
        for (fen, expected) in [
            ("4k3/8/8/4P3/8/8/8/4K3 w - - 0 1", 40),
            ("4k3/8/8/8/P7/P7/8/4K3 w - - 0 1", 30),
            ("4k3/8/8/8/4p3/8/8/4K3 b - - 0 1", 40),
            ("4k3/8/4p3/4P3/8/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/3p4/4P3/8/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/5p2/4P3/8/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/4P3/8/4p3/8/4K3 w - - 0 1", -30),
            ("4k3/8/8/3pP3/8/8/8/4K3 w - - 0 1", 20),
            ("4k3/8/6p1/4P3/8/8/8/4K3 w - - 0 1", 30),
            ("4k3/8/7p/P7/8/8/8/4K3 w - - 0 1", 30),
            ("4k3/8/p7/7P/8/8/8/4K3 w - - 0 1", 30),
            ("4k3/8/1p6/P7/8/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/6p1/7P/8/8/8/4K3 w - - 0 1", 0),
            ("k7/4r3/4N3/4P3/8/8/8/4K3 w - - 0 1", 40),
            ("4k3/P7/8/8/7P/3p4/8/4K3 w - - 0 1", 70),
            ("4k3/P7/8/8/7P/3p4/8/4K3 b - - 0 1", -70),
            ("4k3/8/3P4/7p/8/8/p7/4K3 b - - 0 1", 70),
            ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", 0),
        ] {
            let p = fen.parse().unwrap();
            assert_eq!(evaluate(&p), expected, "{fen}");
        }
    }

    #[test]
    fn connectivity_counts_each_protected_or_adjacent_pawn_once() {
        for (fen, expected) in [
            ("4k3/8/8/8/8/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/8/3P4/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/8/2P1P3/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/8/3P4/2P5/8/4K3 w - - 0 1", 12),
            ("4k3/8/8/4P3/3P4/2P5/8/4K3 w - - 0 1", 24),
            ("4k3/8/8/8/2PP4/8/8/4K3 w - - 0 1", 12),
            ("4k3/8/8/8/2PPP3/8/8/4K3 w - - 0 1", 18),
            ("4k3/8/8/8/3P4/2P1P3/8/4K3 w - - 0 1", 12),
            ("4k3/8/8/8/3PP3/2P5/8/4K3 w - - 0 1", 24),
            ("4k3/8/8/8/PP6/8/8/4K3 w - - 0 1", 12),
            ("4k3/8/8/8/6PP/8/8/4K3 w - - 0 1", 12),
            ("4k3/8/8/8/P7/7P/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/P7/7P/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/3P4/3P4/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/4p3/3P4/8/8/4K3 w - - 0 1", 0),
            ("4k3/8/8/8/3P4/2B5/8/4K3 w - - 0 1", 0),
            ("4k3/8/2p5/3pp3/8/8/8/4K3 b - - 0 1", 24),
            ("4k3/8/2p5/3pp3/8/8/8/4K3 w - - 0 1", -24),
            ("4k3/8/pp6/8/3PP3/2P5/8/4K3 w - - 0 1", 12),
        ] {
            let p: Position = fen.parse().unwrap();
            let score = |side| {
                connectivity(
                    p.board().piece_mask(Piece::new(side, PieceType::Pawn)),
                    side,
                )
            };
            assert_eq!(
                score(p.side_to_move()) - score(!p.side_to_move()),
                expected,
                "{fen}"
            );
        }
    }
}
