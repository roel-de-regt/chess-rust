use super::*;
use crate::castling_rights::CastlingRights;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::side::Side::{Black, White};
use std::collections::HashSet;

const ALL: u64 = u64::MAX;

// Read just the piece placement field of a test position, starting on rank eight.
fn position(placement: &str, side: Side, rights: CastlingRights, ep: Option<Square>) -> Position {
    let mut board = Board::default();
    assert_eq!(placement.split('/').count(), 8);
    for (rank, row) in (0..8).rev().zip(placement.split('/')) {
        let mut file = 0;
        for ch in row.chars() {
            if let Some(skip) = ch.to_digit(10) {
                file += skip as u8;
                continue;
            }
            let color = if ch.is_ascii_uppercase() {
                White
            } else {
                Black
            };
            let kind = match ch.to_ascii_lowercase() {
                'p' => PieceType::Pawn,
                'n' => PieceType::Knight,
                'b' => PieceType::Bishop,
                'r' => PieceType::Rook,
                'q' => PieceType::Queen,
                'k' => PieceType::King,
                _ => panic!("invalid piece {ch}"),
            };
            board.add_piece(
                Square::from_coordinates(file, rank),
                Piece::new(color, kind),
            );
            file += 1;
        }
        assert_eq!(file, 8);
    }
    Position::new(board, side, rights, ep, 0, 1)
}

fn perft(p: &Position, depth: u8) -> usize {
    let moves = legal_moves(p, ALL, ALL, MoveFilter::All);
    if depth == 1 {
        return moves.count();
    }
    moves.map(|mv| perft(&p.make_move(mv).0, depth - 1)).sum()
}

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R";

#[test]
fn starting_position_perft() {
    let p = position(START, White, CastlingRights::ALL, None);
    for (depth, expected) in [(1, 20), (2, 400), (3, 8902), (4, 197281)] {
        assert_eq!(perft(&p, depth), expected);
    }
}

#[test]
fn kiwipete_perft() {
    let p = position(KIWIPETE, White, CastlingRights::ALL, None);
    for (depth, expected) in [(1, 48), (2, 2039), (3, 97862)] {
        assert_eq!(perft(&p, depth), expected);
    }
}

#[test]
fn rook_and_pawn_endgame_perft() {
    let p = position(
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8",
        White,
        CastlingRights::NONE,
        None,
    );
    assert_eq!(perft(&p, 4), 43238);
}

#[test]
fn legal_filters_masks_and_metadata_agree() {
    let p = position(KIWIPETE, White, CastlingRights::ALL, None);
    let moves = |filter| legal_moves(&p, ALL, ALL, filter);
    let all: Vec<_> = moves(MoveFilter::All).collect();
    let tactical: Vec<_> = moves(MoveFilter::Tactical).collect();
    let quiet: Vec<_> = moves(MoveFilter::Quiet).collect();
    assert!(tactical.iter().all(|mv| mv.is_tactical()));
    assert!(quiet.iter().all(|mv| mv.is_quiet()));
    assert_eq!(all, [tactical, quiet].concat());
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len());
    assert_eq!(moves(MoveFilter::None).count(), 0);
    assert_eq!(pseudo_moves(&p, ALL, ALL, MoveFilter::None).count(), 0);
    for mv in all {
        assert_eq!(
            mv.piece_moving(),
            Some(p.board().piece_at(mv.from()).unwrap().piece_type())
        );
        assert_eq!(mv.piece_captured(), None);
        let selected = legal_moves(&p, mv.from().mask(), mv.to().mask(), MoveFilter::All);
        assert!(selected.eq([mv]));
    }
}

#[test]
fn king_and_pawn_attack_geometry() {
    for index in 0..64 {
        let from = Square::new(index);
        for target in 0..64 {
            let to = Square::new(target);
            let dx = from.file().abs_diff(to.file());
            let dy = to.rank() as i8 - from.rank() as i8;
            assert_eq!(
                king_attacks(from) & to.mask() != 0,
                dx.max(dy.unsigned_abs()) == 1
            );
            for (side, forward) in [(White, 1), (Black, -1)] {
                assert_eq!(
                    pawn_attacks(from.mask(), side) & to.mask() != 0,
                    dx == 1 && dy == forward
                );
            }
        }
    }
}

#[test]
fn sliders_stop_at_the_first_blocker_of_either_color() {
    let p = position(
        "k7/8/1p1P4/8/3Q1r2/8/1P6/K7",
        White,
        CastlingRights::NONE,
        None,
    );
    let d4 = Square::new(27);
    let occupied = p.board().occupied();
    assert_eq!(
        queen_attacks(d4, occupied),
        bishop_attacks(d4, occupied) | rook_attacks(d4, occupied)
    );
    let moves: HashSet<_> = pseudo_queen_moves(&p, ALL, ALL, MoveFilter::All)
        .map(|m| m.to_string())
        .collect();
    for target in ["d4b6", "d4f4", "d4d5", "d4c3"] {
        assert!(moves.contains(target));
    }
    for target in ["d4a7", "d4g4", "d4d6", "d4d7", "d4b2", "d4a1"] {
        assert!(!moves.contains(target));
    }
}

#[test]
fn double_push_requires_clear_path_but_only_destination_must_match_mask() {
    for side in [White, Black] {
        let p = position(
            "4k3/pppppppp/8/8/8/8/PPPPPPPP/4K3",
            side,
            CastlingRights::NONE,
            None,
        );
        let rank = if side == White { 3 } else { 4 };
        let pushes = pseudo_pawn_moves(&p, ALL, 0xff << (8 * rank), MoveFilter::Quiet);
        assert_eq!(pushes.filter(|mv| mv.is_double_push()).count(), 8);
    }
    let p = position(
        "4k3/8/8/8/1n6/n7/PP6/4K3",
        White,
        CastlingRights::NONE,
        None,
    );
    let moves: Vec<_> = pseudo_pawn_moves(&p, ALL, ALL, MoveFilter::Quiet)
        .map(|mv| mv.to_string())
        .collect();
    assert_eq!(moves, ["b2b3"]);
}

#[test]
fn quiet_and_capture_promotions_are_all_tactical() {
    for (side, placement, from, forward, capture) in [
        (White, "1r5k/P7/8/8/8/8/8/7K", 48, 56, 57),
        (Black, "7k/8/8/8/8/8/p7/1R5K", 8, 0, 1),
    ] {
        let p = position(placement, side, CastlingRights::NONE, None);
        let mask = Square::new(from).mask();
        assert_eq!(
            pseudo_pawn_moves(&p, mask, ALL, MoveFilter::Quiet).count(),
            0
        );
        for to in [forward, capture] {
            let moves: Vec<_> =
                legal_moves(&p, mask, Square::new(to).mask(), MoveFilter::Tactical).collect();
            assert_eq!(moves.len(), 4);
            for kind in [
                PieceType::Queen,
                PieceType::Rook,
                PieceType::Bishop,
                PieceType::Knight,
            ] {
                assert!(
                    moves.iter().any(
                        |mv| mv.promotion() == Some(kind) && mv.is_capture() == (to == capture)
                    )
                );
            }
        }
    }
}

#[test]
fn en_passant_requires_target_and_victim_and_respects_both_masks() {
    for (side, placement, target) in [
        (White, "7k/8/8/2PpP3/8/8/8/7K", 43),
        (Black, "7k/8/8/8/2pPp3/8/8/7K", 19),
    ] {
        let to = Square::new(target);
        let p = position(placement, side, CastlingRights::NONE, Some(to));
        let captures: Vec<_> = legal_moves(&p, ALL, to.mask(), MoveFilter::Tactical).collect();
        assert_eq!(captures.len(), 2);
        for mv in captures {
            assert!(mv.is_en_passant());
            assert!(pseudo_pawn_moves(&p, mv.from().mask(), ALL, MoveFilter::All).any(|m| m == mv));
        }
        assert_eq!(
            pseudo_pawn_moves(&p, ALL, !to.mask(), MoveFilter::Tactical).count(),
            0
        );
        let expired = position(placement, side, CastlingRights::NONE, None);
        assert_eq!(
            pseudo_pawn_moves(&expired, ALL, ALL, MoveFilter::Tactical).count(),
            0
        );
    }
    let p = position(
        "7k/8/8/2P5/8/8/8/7K",
        White,
        CastlingRights::NONE,
        Some(Square::new(43)),
    );
    assert_eq!(
        pseudo_pawn_moves(&p, ALL, ALL, MoveFilter::Tactical).count(),
        0
    );
}

#[test]
fn en_passant_cannot_expose_a_rook_line() {
    let p = position(
        "7k/8/8/r4pPK/8/8/8/8",
        White,
        CastlingRights::NONE,
        Some(Square::new(45)),
    );
    assert!(pseudo_pawn_moves(&p, ALL, ALL, MoveFilter::All).any(|mv| mv.is_en_passant()));
    assert!(!legal_moves(&p, ALL, ALL, MoveFilter::All).any(|mv| mv.is_en_passant()));
}

#[test]
fn pinned_knight_has_attacks_but_no_legal_moves() {
    let p = position("k3r3/8/8/8/8/8/4N3/4K3", White, CastlingRights::NONE, None);
    assert!(is_square_attacked(p.board(), Square::new(29), White));
    assert_eq!(
        legal_moves(&p, Square::new(12).mask(), ALL, MoveFilter::All).count(),
        0
    );
}

#[test]
fn castling_checks_rights_rooks_paths_and_king_safety() {
    for (placement, rights, expected) in [
        ("4k3/8/8/8/8/8/8/R3K2R", CastlingRights::NONE, 0),
        ("4k3/8/8/8/8/8/8/4K3", CastlingRights::ALL, 0),
        ("4k3/8/8/8/8/8/8/RN2KB1R", CastlingRights::ALL, 0),
        ("1k2r3/8/8/8/8/8/8/R3K2R", CastlingRights::ALL, 0),
        ("1k1r1r2/8/8/8/8/8/8/R3K2R", CastlingRights::ALL, 0),
        ("1kr3r1/8/8/8/8/8/8/R3K2R", CastlingRights::ALL, 0),
        ("1r2k3/8/8/8/8/8/8/R3K2R", CastlingRights::ALL, 2),
        ("4k3/8/8/8/8/8/8/R3K2R", CastlingRights::king_side(White), 1),
    ] {
        let p = position(placement, White, rights, None);
        let castles = legal_moves(&p, ALL, ALL, MoveFilter::Quiet).filter(|mv| mv.is_castling());
        assert_eq!(castles.count(), expected, "{placement}");
    }
    let p = position(
        "r3k2r/8/8/8/8/8/8/4K3",
        Black,
        CastlingRights::both(Black),
        None,
    );
    let castles = legal_moves(&p, ALL, ALL, MoveFilter::Quiet).filter(|mv| mv.is_castling());
    assert_eq!(castles.count(), 2);
}

#[test]
fn checkmate_and_stalemate_have_no_legal_moves() {
    for (placement, in_check) in [
        ("7k/6Q1/5K2/8/8/8/8/8", true),
        ("7k/5Q2/6K1/8/8/8/8/8", false),
    ] {
        let p = position(placement, Black, CastlingRights::NONE, None);
        assert_eq!(
            is_square_attacked(p.board(), p.king_square(), White),
            in_check
        );
        assert_eq!(legal_moves(&p, ALL, ALL, MoveFilter::All).next(), None);
    }
}
