use crate::board::Board;
use crate::chess_move::ChessMove;
use crate::move_generator::MoveFilter;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::side::Side;
use crate::square::Square;

pub use super::magic_bitboards::{bishop_attacks, queen_attacks, rook_attacks};

pub fn is_square_attacked(board: &Board, square: Square, by_side: Side) -> bool {
    let queens = board.piece_mask(Piece::new(by_side, PieceType::Queen));
    let diagonal = queens | board.piece_mask(Piece::new(by_side, PieceType::Bishop));
    let straight = queens | board.piece_mask(Piece::new(by_side, PieceType::Rook));
    let occupied = board.occupied();
    (diagonal != 0 && bishop_attacks(square, occupied) & diagonal != 0)
        || (straight != 0 && rook_attacks(square, occupied) & straight != 0)
}

pub fn pseudo_bishop_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    super::ordinary_moves(p, from, to, filter, PieceType::Bishop, bishop_attacks)
}

pub fn pseudo_rook_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    super::ordinary_moves(p, from, to, filter, PieceType::Rook, rook_attacks)
}

pub fn pseudo_queen_moves(
    p: &Position,
    from: u64,
    to: u64,
    filter: MoveFilter,
) -> impl Iterator<Item = ChessMove> + use<> {
    super::ordinary_moves(p, from, to, filter, PieceType::Queen, queen_attacks)
}

#[cfg(test)]
mod tests {
    use crate::square::Square;
    use crate::squares::Squares;

    // Keep the original scanner as an independent test oracle.
    fn rays(from: Square, occupied: u64, directions: &[(i8, i8)]) -> u64 {
        let mut result = 0;
        for &(dx, dy) in directions {
            let mut current = from;
            while let Some(next) = current.offset(dx, dy) {
                result |= next.mask();
                if occupied & next.mask() != 0 {
                    break;
                }
                current = next;
            }
        }
        result
    }

    /// Diagonal rays including the first blocker in each direction.
    fn bishop_attacks(from: Square, occupied: u64) -> u64 {
        rays(from, occupied, &[(-1, -1), (-1, 1), (1, -1), (1, 1)])
    }

    /// Rank and file rays including the first blocker in each direction.
    fn rook_attacks(from: Square, occupied: u64) -> u64 {
        rays(from, occupied, &[(-1, 0), (1, 0), (0, -1), (0, 1)])
    }

    fn queen_attacks(from: Square, occupied: u64) -> u64 {
        rook_attacks(from, occupied) | bishop_attacks(from, occupied)
    }

    // Include terminal edge squares, independent of the magic table's relevant mask.
    fn verify(reference: fn(Square, u64) -> u64, lookup: fn(Square, u64) -> u64) {
        for from in Squares::all() {
            let rays = reference(from, 0);
            let mut occupied = rays;
            loop {
                let expected = reference(from, occupied);
                assert_eq!(lookup(from, occupied), expected, "{from}: {occupied:#018x}");
                // Occupying every off-ray square (including the origin) must have no effect.
                assert_eq!(
                    lookup(from, occupied | !rays),
                    expected,
                    "{from}: {occupied:#018x}"
                );
                if occupied == 0 {
                    break;
                }
                occupied = (occupied - 1) & rays;
            }
        }
    }

    #[test]
    fn rook_magic_matches_all_ray_occupancies() {
        verify(rook_attacks, super::rook_attacks);
    }

    #[test]
    fn bishop_magic_matches_all_ray_occupancies() {
        verify(bishop_attacks, super::bishop_attacks);
    }

    #[test]
    fn queen_magic_combines_both_attack_sets() {
        for from in Squares::all() {
            for occupied in [0, u64::MAX, 0x8421_1248_8181_4242, 0x55aa_55aa_55aa_55aa] {
                assert_eq!(
                    super::queen_attacks(from, occupied),
                    queen_attacks(from, occupied)
                );
            }
        }
    }
}
