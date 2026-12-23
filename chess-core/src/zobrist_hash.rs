//! Deterministic position keys compatible with the C# engine.
use crate::chess_move::ChessMove;
use crate::move_generator::{leaves_king_safe, pawn_attacks};
use crate::move_type::MoveType;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::side::Side;
use crate::square::Square;
use crate::squares::Squares;

struct ZobristKeys {
    pieces: [[u64; 12]; 64],
    castling: [u64; 16],
    en_passant: [u64; 8],
    side_to_move: u64,
}

static ZOBRIST_KEYS: ZobristKeys = ZobristKeys::new();

/// Recomputes a key independently of the cached value. Only a legally
/// available en passant capture affects the key. Neither clock contributes.
pub fn hash(position: &Position) -> u64 {
    let mut key = 0x1983_0f1d_c272_8f26;
    if position.side_to_move() == Side::Black {
        key ^= ZOBRIST_KEYS.side_to_move;
    }
    for piece in Piece::ALL {
        for square in Squares::new(position.board().piece_mask(piece)) {
            key ^= ZOBRIST_KEYS.piece(piece, square);
        }
    }
    key ^ state_key(position)
}

/// Computes the key of `new` from the cached key of `old` and the move between them.
/// Accepts compact moves as well as the enriched move from `Position::make_move`.
/// The new position's cached key is never read.
pub fn incremental_hash(old: &Position, mv: ChessMove, new: &Position) -> u64 {
    let side = old.side_to_move();
    debug_assert_eq!(new.side_to_move(), !side);
    let moving = match mv.piece_moving() {
        Some(kind) => Piece::new(side, kind),
        None => old
            .board()
            .piece_at(mv.from())
            .expect("missing moving piece"),
    };
    let placed = match mv.promotion() {
        Some(kind) => Piece::new(side, kind),
        None => moving,
    };

    let mut key = old.hash() ^ ZOBRIST_KEYS.side_to_move ^ state_key(old) ^ state_key(new);
    key ^= ZOBRIST_KEYS.piece(moving, mv.from()) ^ ZOBRIST_KEYS.piece(placed, mv.to());

    if mv.is_capture() {
        let square = if mv.is_en_passant() {
            Square::from_coordinates(mv.to().file(), mv.from().rank())
        } else {
            mv.to()
        };
        let captured = match mv.piece_captured() {
            Some(kind) => Piece::new(!side, kind),
            None => old
                .board()
                .piece_at(square)
                .expect("missing captured piece"),
        };
        key ^= ZOBRIST_KEYS.piece(captured, square);
    }

    if mv.is_castling() {
        let rook = Piece::new(side, PieceType::Rook);
        let (from, to) = if mv.is_king_side_castling() {
            (7, 5)
        } else {
            (0, 3)
        };
        let rank = mv.from().rank();
        key ^= ZOBRIST_KEYS.piece(rook, Square::from_coordinates(from, rank))
            ^ ZOBRIST_KEYS.piece(rook, Square::from_coordinates(to, rank));
    }
    key
}

fn state_key(position: &Position) -> u64 {
    let rights = ZOBRIST_KEYS.castling[position.castling_rights().index()];
    if let Some(target) = position.en_passant_target()
        && can_capture_en_passant(position, target)
    {
        return rights ^ ZOBRIST_KEYS.en_passant[target.file() as usize];
    }
    rights
}

fn can_capture_en_passant(position: &Position, target: Square) -> bool {
    let board = position.board();
    let side = position.side_to_move();
    let (rank, step) = if side == Side::White { (5, -1) } else { (2, 1) };
    let pawns = board.piece_mask(Piece::new(side, PieceType::Pawn));
    let sources = pawn_attacks(target.mask(), !side) & pawns;
    if sources == 0
        || target.rank() != rank
        || board.is_occupied(target)
        || board.piece_at(target.offset(0, step).unwrap())
            != Some(Piece::new(!side, PieceType::Pawn))
    {
        return false;
    }
    let kings = board.piece_mask(Piece::new(side, PieceType::King));
    if !kings.is_power_of_two() {
        // Partial boards used by the pseudo-move generators may omit kings.
        return false;
    }
    Squares::new(sources).any(|from| {
        let mv =
            ChessMove::new(from, target, MoveType::EnPassant).with_piece_moving(PieceType::Pawn);
        leaves_king_safe(board, side, mv)
    })
}

impl ZobristKeys {
    fn piece(&self, piece: Piece, square: Square) -> u64 {
        self.pieces[square.index()][piece.index()]
    }

    const fn new() -> Self {
        let mut random = SplitMix64::new();
        // Preserve the C# random stream (black king through pawn, then white
        // pawn through king), but store keys in Rust piece order at compile time.
        let mut pieces = [[0; 12]; 64];
        let mut square = 0;
        while square < pieces.len() {
            let mut index = 0;
            while index < 12 {
                let piece = if index < 6 { 11 - index } else { index - 6 };
                pieces[square][piece] = random.next();
                index += 1;
            }
            square += 1;
        }
        Self {
            pieces,
            castling: Self::generate(&mut random),
            en_passant: Self::generate(&mut random),
            side_to_move: random.next(),
        }
    }

    const fn generate<const N: usize>(random: &mut SplitMix64) -> [u64; N] {
        let mut keys: [u64; N] = [0; N];
        let mut index = 0;
        while index < N {
            keys[index] = random.next();
            index += 1;
        }
        keys
    }
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    const fn new() -> Self {
        Self {
            state: 0x0d4c9519e36b8a09u64,
        }
    }

    const fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15u64);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::castling_rights::CastlingRights;
    use crate::move_generator::{MoveFilter, legal_moves};
    use std::collections::HashSet;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn matches_csharp_zobrist_hash() {
        // Recorded from Chess.Core.Notation.Fen.Parse(fen).Hash.
        for (fen, expected) in [
            (START, 0xe76d058d412e6ef3),
            (
                "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
                0x4c54b82a945bd883,
            ),
            ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2", 0x8b7bf6ad73b71473),
            ("4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 2", 0x0661d40ff9ba50cf),
            ("r3k2r/8/8/8/8/8/8/R3K2R b Kq - 0 1", 0x7deda05048bcc603),
        ] {
            let position: Position = fen.parse().unwrap();
            assert_eq!(hash(&position), expected, "{fen}");
            assert_eq!(position.hash(), expected);
        }
    }

    #[test]
    fn side_and_castling_rights_affect_hash_but_clocks_do_not() {
        let initial: Position = START.parse().unwrap();
        let mut keys = HashSet::new();
        for mask in 0..16 {
            let mut rights = CastlingRights::NONE;
            for (i, right) in [
                CastlingRights::king_side(Side::White),
                CastlingRights::queen_side(Side::White),
                CastlingRights::king_side(Side::Black),
                CastlingRights::queen_side(Side::Black),
            ]
            .into_iter()
            .enumerate()
            {
                if mask & (1 << i) != 0 {
                    rights = rights.with(right);
                }
            }
            for side in [Side::White, Side::Black] {
                let key = |half, full| {
                    Position::new(initial.board().clone(), side, rights, None, half, full).hash()
                };
                assert!(keys.insert(key(0, 1)));
                assert_eq!(key(0, 1), key(99, 150));
            }
        }
    }

    #[test]
    fn only_a_legal_en_passant_capture_changes_the_key() {
        for (fen, available) in [
            ("4k3/8/8/3p4/8/8/8/4K3 w - d6 0 2", false),
            ("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 2", false),
            ("k7/8/8/r2pP2K/8/8/8/8 w - d6 0 2", false),
            ("k1r5/8/8/2PpP3/8/8/8/2K5 w - d6 0 2", true),
            ("4k3/8/8/pP6/8/8/8/4K3 w - a6 0 2", true),
            ("4k3/8/8/8/6pP/8/8/4K3 b - h3 0 2", true),
        ] {
            let p: Position = fen.parse().unwrap();
            assert!(p.en_passant_target().is_some());
            let without = Position::new(
                p.board().clone(),
                p.side_to_move(),
                p.castling_rights(),
                None,
                0,
                2,
            );
            assert_eq!(p.hash() != without.hash(), available, "{fen}");
        }
    }

    fn check_moves(old: &Position, depth: u8, seen: &mut u16) {
        for mv in legal_moves(old, u64::MAX, u64::MAX, MoveFilter::All) {
            let (new, played) = old.make_move(mv);
            let expected = hash(&new);
            let compact = ChessMove::from_compact(mv.compact()).unwrap();
            assert_eq!(new.hash(), expected, "cached after {mv}");
            assert_eq!(
                incremental_hash(old, compact, &new),
                expected,
                "compact {mv}"
            );
            assert_eq!(
                incremental_hash(old, played.with_score(123), &new),
                expected,
                "enriched {mv}"
            );
            *seen |= 1 << mv.move_type() as u8;
            if depth > 1 {
                check_moves(&new, depth - 1, seen);
            }
        }
    }

    #[test]
    fn incremental_matches_full_for_every_move_type_and_both_colors() {
        for side in ["w", "b"] {
            let mut seen = 0;
            for placement in ["r3k2r/8/8/8/8/8/8/R3K2R", "r3k2r/1P6/8/8/8/8/1p6/R3K2R"] {
                let p = format!("{placement} {side} KQkq - 0 1").parse().unwrap();
                check_moves(&p, 1, &mut seen);
            }
            let fen = if side == "w" {
                "4k3/8/8/3pP3/8/8/P7/4K3 w - d6 0 2"
            } else {
                "4k3/p7/8/8/3Pp3/8/8/4K3 b - d3 0 2"
            };
            check_moves(&fen.parse().unwrap(), 1, &mut seen);
            assert_eq!(seen, 0xff3f, "all codes except reserved 6 and 7");
        }
    }

    #[test]
    fn incremental_hashes_chain_across_moves_and_en_passant_expiration() {
        for fen in [START, "4k3/3p4/8/4P3/8/8/8/4K3 b - - 0 1"] {
            check_moves(&fen.parse().unwrap(), 3, &mut 0);
        }
    }
}
