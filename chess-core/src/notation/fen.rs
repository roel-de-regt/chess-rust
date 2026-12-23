//! Forsyth–Edwards Notation for standard chess.
use crate::board::Board;
use crate::castling_rights::CastlingRights;
use crate::move_generator::is_square_attacked;
use crate::move_generator::legal_en_passant_target;
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::side::Side::{Black, White};
use crate::square::Square;
use std::fmt::Write;
use std::str::FromStr;

/// Parses a six-field FEN, preserving the supplied en passant target.
pub fn parse(text: &str) -> Result<Position, &'static str> {
    text.parse()
}

/// Formats the piece placement field from rank eight to rank one.
pub fn format_board(board: &Board) -> String {
    let mut text = String::with_capacity(71);
    for rank in (0..8).rev() {
        let mut empty = 0;
        for file in 0..8 {
            let Some(piece) = board.piece_at(Square::from_coordinates(file, rank)) else {
                empty += 1;
                continue;
            };
            if empty != 0 {
                text.push(char::from(b'0' + empty));
                empty = 0;
            }
            let symbol = super::symbol(piece.piece_type());
            text.push(if piece.side() == White {
                symbol
            } else {
                symbol.to_ascii_lowercase()
            });
        }
        if empty != 0 {
            text.push(char::from(b'0' + empty));
        }
        if rank != 0 {
            text.push('/');
        }
    }
    text
}

/// Matches the C# engine by including only legally capturable en passant targets.
pub fn format(position: &Position) -> String {
    format_with_target(position, legal_en_passant_target(position))
}

/// Preserves the raw en passant target after a double push, even without a capturer.
pub fn format_raw(position: &Position) -> String {
    format_with_target(position, position.en_passant_target())
}

fn format_with_target(position: &Position, target: Option<Square>) -> String {
    let mut text = format_board(position.board());
    let turn = if position.side_to_move() == White {
        'w'
    } else {
        'b'
    };
    write!(text, " {turn} {} ", position.castling_rights()).unwrap();
    match target {
        Some(square) => write!(text, "{square}").unwrap(),
        None => text.push('-'),
    }
    write!(
        text,
        " {} {}",
        position.half_move_clock(),
        position.full_move_number()
    )
    .unwrap();
    text
}

/// Parses the piece placement field alone, allowing partial boards.
pub fn parse_board(text: &str) -> Result<Board, &'static str> {
    let mut board = Board::default();
    let mut rows = text.split('/');
    for rank in (0..8).rev() {
        let row = rows.next().ok_or("expected eight ranks")?;
        let mut file = 0;
        for ch in row.chars() {
            if file >= 8 {
                return Err("rank too long");
            }
            if matches!(ch, '1'..='8') {
                file += ch as u8 - b'0';
                continue;
            }
            let side = if ch.is_ascii_uppercase() {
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
                _ => return Err("invalid piece"),
            };
            board.add_piece(Square::from_coordinates(file, rank), Piece::new(side, kind));
            file += 1;
        }
        if file != 8 {
            return Err("expected eight files per rank");
        }
    }
    if rows.next().is_some() {
        return Err("expected eight ranks");
    }
    Ok(board)
}

/// Parses six-field standard chess FEN. Checks structural invariants needed
/// by move generation, without attempting to prove game history.
impl FromStr for Position {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let fields: Vec<_> = text.split_whitespace().collect();
        let [pieces, turn, castles, target, half, full] = fields.as_slice() else {
            return Err("expected six FEN fields");
        };
        let board = parse_board(pieces)?;
        let side = match *turn {
            "w" => White,
            "b" => Black,
            _ => return Err("expected w or b"),
        };
        for color in [White, Black] {
            if board
                .piece_mask(Piece::new(color, PieceType::King))
                .count_ones()
                != 1
            {
                return Err("expected one king per side");
            }
            if board.piece_mask(Piece::new(color, PieceType::Pawn)) & 0xff00_0000_0000_00ff != 0 {
                return Err("pawn on a back rank");
            }
        }
        if is_square_attacked(&board, board.king_square(!side), side) {
            return Err("opposing king is in check");
        }
        let mut rights = CastlingRights::NONE;
        if *castles != "-" {
            for symbol in castles.chars() {
                let (color, rank) = if symbol.is_ascii_uppercase() {
                    (White, 0)
                } else {
                    (Black, 7)
                };
                let (right, file) = match symbol.to_ascii_lowercase() {
                    'k' => (CastlingRights::king_side(color), 7),
                    'q' => (CastlingRights::queen_side(color), 0),
                    _ => return Err("invalid castling right"),
                };
                if rights.contains(right)
                    || board.king_square(color) != Square::from_coordinates(4, rank)
                    || board.piece_at(Square::from_coordinates(file, rank))
                        != Some(Piece::new(color, PieceType::Rook))
                {
                    return Err("duplicate or inconsistent castling right");
                }
                rights = rights.with(right);
            }
        }
        let ep = match target.as_bytes() {
            b"-" => None,
            [file @ b'a'..=b'h', rank @ (b'3' | b'6')] => {
                let square = Square::from_coordinates(file - b'a', rank - b'1');
                let (expected, dir) = if side == White { (5, 1) } else { (2, -1) };
                if square.rank() != expected
                    || board.is_occupied(square)
                    || board.is_occupied(square.offset(0, dir).unwrap())
                    || board.piece_at(square.offset(0, -dir).unwrap())
                        != Some(Piece::new(!side, PieceType::Pawn))
                {
                    return Err("inconsistent en passant target");
                }
                Some(square)
            }
            _ => return Err("invalid en passant target"),
        };
        let half = half.parse().map_err(|_| "invalid halfmove clock")?;
        let full = full.parse().map_err(|_| "invalid fullmove number")?;
        if full == 0 {
            return Err("fullmove number must be positive");
        }
        Ok(Position::new(board, side, rights, ep, half, full))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::perft::perft;

    #[test]
    fn reads_black_to_move_with_castling_and_en_passant() {
        let p: Position = "4k2r/8/8/8/3pP3/8/8/4K3 b k e3 0 17".parse().unwrap();
        assert_eq!(p.side_to_move(), Black);
        assert_eq!(p.castling_rights(), CastlingRights::king_side(Black));
        assert_eq!(p.en_passant_target(), Some(Square::new(20)));
        assert_eq!(p.half_move_clock(), 0);
        assert_eq!(p.full_move_number(), 17);
        assert_eq!(perft(&p, 0), Some(1));
    }

    #[test]
    fn rejects_invalid_perft_inputs() {
        for fen in [
            "invalid",
            "8/8/8/8/8/8/8/8 w - - 0 1",
            "4k3/8/8/8/8/8/8/4K4 w - - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w K - 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - e6 0 1",
            "4k3/8/8/8/8/8/8/4K3 w - - 0 0",
            "4k3/8/8/8/8/8/4R3/4K3 w - - 0 1",
        ] {
            assert!(fen.parse::<Position>().is_err(), "{fen}");
        }
    }

    #[test]
    fn board_placement_round_trips_without_kings() {
        for text in ["8/8/8/8/8/8/8/8", "8/1p6/8/8/8/8/6P1/8"] {
            assert_eq!(format_board(&parse_board(text).unwrap()), text);
        }
    }

    #[test]
    fn full_positions_round_trip_all_fields() {
        for text in [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R b Kq - 98 125",
            "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2",
            "4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 2",
        ] {
            let p = parse(text).unwrap();
            assert_eq!(format(&p), text);
            assert_eq!(parse(&format_raw(&p)).unwrap(), p);
        }
    }

    #[test]
    fn raw_format_preserves_uncapturable_and_pinned_en_passant_targets() {
        for text in [
            "4k3/8/8/3p4/8/8/8/4K3 w - d6 0 2",
            "k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 2",
        ] {
            let p = parse(text).unwrap();
            assert_eq!(format_raw(&p), text);
            assert_eq!(format(&p), text.replace(" d6 ", " - "));
            assert_eq!(parse(&format(&p)).unwrap().hash(), p.hash());
        }
    }
}
