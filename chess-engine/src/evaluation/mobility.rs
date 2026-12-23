use chess_core::{
    board::Board,
    move_generator::{bishop_attacks, knight_attacks, pawn_attacks, queen_attacks, rook_attacks},
    piece::Piece,
    piece_type::PieceType,
    position::Position,
    side::Side,
    squares::Squares,
};

pub(super) fn evaluate(position: &Position) -> i32 {
    let board = position.board();
    let side = position.side_to_move();
    for_side(board, side) - for_side(board, !side)
}

fn for_side(board: &Board, side: Side) -> i32 {
    let occupied = board.occupied();
    let enemy_pawns = board.piece_mask(Piece::new(!side, PieceType::Pawn));
    let area = !(board.occupancy(side) | pawn_attacks(enemy_pawns, !side));
    let squares = |kind| Squares::new(board.piece_mask(Piece::new(side, kind)));
    let count = |attacks: u64| (attacks & area).count_ones() as i32;

    // A destination reached by multiple pieces counts once per attacker.
    let mut score = 0;
    for from in squares(PieceType::Knight) {
        score += 4 * count(knight_attacks(from));
    }
    for from in squares(PieceType::Bishop) {
        score += 4 * count(bishop_attacks(from, occupied));
    }
    for from in squares(PieceType::Rook) {
        score += 2 * count(rook_attacks(from, occupied));
    }
    for from in squares(PieceType::Queen) {
        score += count(queen_attacks(from, occupied));
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;
    use chess_core::{
        castling_rights::CastlingRights,
        move_generator::{MoveFilter, legal_moves},
        notation::fen,
    };

    #[test]
    fn matches_hand_counted_mobility() {
        // These geometry fixtures include positions where the opposing king is attacked.
        for (fen, expected) in [
            ("6k1/8/8/8/8/8/4K3/N7 w - - 0 1", 8),
            ("6k1/8/8/8/8/8/4K3/B7 w - - 0 1", 28),
            ("6k1/8/8/8/8/8/4K3/R7 w - - 0 1", 28),
            ("6k1/8/8/8/8/8/4K3/Q7 w - - 0 1", 21),
            ("7k/3p4/8/5p2/3N4/1P6/8/K7 w - - 0 1", 20),
            ("7k/8/1p3P2/8/3B4/8/8/4K3 w - - 0 1", 32),
            ("7k/8/5p2/8/3B4/8/8/4K3 w - - 0 1", 40),
            ("7k/8/3P4/8/3R4/8/3p4/4K3 w - - 0 1", 20),
            ("7k/8/3P4/8/3Q4/8/3p4/4K3 w - - 0 1", 23),
            ("7k/8/8/8/8/2N1N3/8/4K3 w - - 0 1", 64),
            ("7k/8/8/8/8/2N1N3/8/4K3 b - - 0 1", -64),
            ("4k3/8/2n1n3/8/8/8/8/7K b - - 0 1", 64),
            ("4k3/8/2n1n3/8/8/8/8/7K w - - 0 1", -64),
        ] {
            let (placement, rest) = fen.split_once(' ').unwrap();
            let board = fen::parse_board(placement).unwrap();
            let side = if rest.starts_with('w') {
                Side::White
            } else {
                Side::Black
            };
            let p = Position::new(board, side, CastlingRights::NONE, None, 0, 1);
            assert_eq!(evaluate(&p), expected, "{fen}");
        }
    }

    #[test]
    fn promotions_immediately_change_mobility() {
        let p: Position = "6k1/P7/8/8/8/8/8/4K3 w - - 0 1".parse().unwrap();
        assert_eq!(evaluate(&p), 0);
        for (uci, expected) in [
            ("a7a8n", -8),
            ("a7a8b", -28),
            ("a7a8r", -26),
            ("a7a8q", -20),
        ] {
            let mv = legal_moves(&p, u64::MAX, u64::MAX, MoveFilter::Tactical)
                .find(|mv| mv.to_string() == uci)
                .unwrap();
            assert_eq!(evaluate(&p.make_move(mv).0), expected, "{uci}");
        }
    }
}
