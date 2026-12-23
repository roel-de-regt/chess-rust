//! Standard Algebraic Notation for legal moves in a given position.
use super::symbol;
use crate::chess_move::ChessMove;
use crate::move_generator::{MoveFilter, is_square_attacked, legal_moves};
use crate::piece::Piece;
use crate::piece_type::PieceType;
use crate::position::Position;
use crate::square::Square;
use std::fmt::Write;

/// Parses canonical SAN. Omitted check markers, unnecessary disambiguation,
/// annotations and coordinate notation are rejected.
pub fn parse(position: &Position, text: &str) -> Result<ChessMove, &'static str> {
    let body = text.strip_suffix(['+', '#']).unwrap_or(text);
    let side = position.side_to_move();
    let (kind, targets) = if matches!(body, "O-O" | "O-O-O") {
        (PieceType::King, u64::MAX)
    } else {
        let kind = match body.as_bytes().first() {
            Some(b'N') => PieceType::Knight,
            Some(b'B') => PieceType::Bishop,
            Some(b'R') => PieceType::Rook,
            Some(b'Q') => PieceType::Queen,
            Some(b'K') => PieceType::King,
            Some(b'a'..=b'h') => PieceType::Pawn,
            _ => return Err("invalid SAN piece"),
        };
        let destination = body.split_once('=').map_or(body, |(prefix, _)| prefix);
        let [.., file @ b'a'..=b'h', rank @ b'1'..=b'8'] = destination.as_bytes() else {
            return Err("invalid SAN destination");
        };
        (
            kind,
            Square::from_coordinates(file - b'a', rank - b'1').mask(),
        )
    };
    let sources = position.board().piece_mask(Piece::new(side, kind));
    // Let the generator enforce legality and the formatter enforce canonical spelling.
    legal_moves(position, sources, targets, MoveFilter::All)
        .filter(|mv| {
            mv.is_castling() == body.starts_with('O') && mv.is_capture() == body.contains('x')
        })
        .find(|&mv| format_legal(position, mv, &position.make_move(mv).0) == text)
        .ok_or("illegal, ambiguous or non-canonical SAN")
}

/// Formats a legal move, including a move decoded from its compact representation.
pub fn format(position: &Position, mv: ChessMove) -> Result<String, &'static str> {
    let legal = validate(position, mv)?;
    Ok(format_legal(position, legal, &position.make_move(legal).0))
}

/// Reuses the result of `position.make_move(mv)` for check and mate detection.
/// The caller must supply the corresponding child position.
pub fn format_with_next(
    position: &Position,
    mv: ChessMove,
    next: &Position,
) -> Result<String, &'static str> {
    let legal = validate(position, mv)?;
    Ok(format_legal(position, legal, next))
}

fn validate(position: &Position, mv: ChessMove) -> Result<ChessMove, &'static str> {
    legal_moves(position, mv.from().mask(), mv.to().mask(), MoveFilter::All)
        .find(|candidate| *candidate == mv)
        .ok_or("illegal move")
}

fn format_legal(position: &Position, mv: ChessMove, next: &Position) -> String {
    let mut text = String::with_capacity(9);
    if mv.is_castling() {
        text.push_str(if mv.is_king_side_castling() {
            "O-O"
        } else {
            "O-O-O"
        });
    } else {
        let kind = mv
            .piece_moving()
            .expect("generated moves have a moving piece");
        if kind != PieceType::Pawn {
            text.push(symbol(kind));
            disambiguate(&mut text, position, mv, kind);
        } else if mv.is_capture() {
            text.push(char::from(b'a' + mv.from().file()));
        }
        if mv.is_capture() {
            text.push('x');
        }
        write!(text, "{}", mv.to()).unwrap();
        if let Some(promoted) = mv.promotion() {
            text.push('=');
            text.push(symbol(promoted));
        }
    }

    if is_square_attacked(next.board(), next.king_square(), position.side_to_move()) {
        let reply = legal_moves(next, u64::MAX, u64::MAX, MoveFilter::All).next();
        text.push(if reply.is_some() { '+' } else { '#' });
    }
    text
}

fn disambiguate(text: &mut String, position: &Position, mv: ChessMove, kind: PieceType) {
    let piece = Piece::new(position.side_to_move(), kind);
    let others = position.board().piece_mask(piece) & !mv.from().mask();
    if others == 0 {
        return;
    }
    let mut ambiguous = false;
    let mut same_file = false;
    let mut same_rank = false;
    for other in legal_moves(position, others, mv.to().mask(), MoveFilter::All) {
        ambiguous = true;
        same_file |= other.from().file() == mv.from().file();
        same_rank |= other.from().rank() == mv.from().rank();
    }
    if ambiguous {
        if !same_file || same_rank {
            text.push(char::from(b'a' + mv.from().file()));
        }
        if same_file {
            text.push(char::from(b'1' + mv.from().rank()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notation::fen;

    const INITIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn opening_sequence_ends_in_mate() {
        let mut p = fen::parse(INITIAL).unwrap();
        for san in ["e4", "e5", "Bc4", "Nc6", "Qh5", "Nf6", "Qxf7#"] {
            let mv = parse(&p, san).unwrap();
            let (next, played) = p.make_move(mv);
            assert_eq!(format_with_next(&p, played, &next).unwrap(), san);
            if san.ends_with('#') {
                assert!(parse(&p, "Qxf7").is_err());
                assert!(parse(&p, "Qxf7+").is_err());
            }
            p = next;
        }
        assert_eq!(
            fen::format(&p),
            "r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4"
        );
    }

    #[test]
    fn disambiguates_by_file_rank_or_both_using_only_legal_alternatives() {
        for (fen, san, uci) in [
            ("7k/8/8/8/8/8/8/1N2KN2 w - - 0 1", "Nbd2", "b1d2"),
            ("7k/8/8/8/8/R7/8/R3K3 w - - 0 1", "R1a2", "a1a2"),
            ("7k/8/8/1N6/8/1N3N2/8/4K3 w - - 0 1", "Nb3d4", "b3d4"),
            ("1r5k/8/8/8/8/1N3N2/8/1K6 w - - 0 1", "Nd4", "f3d4"),
        ] {
            let p = fen::parse(fen).unwrap();
            let mv = parse(&p, san).unwrap();
            assert_eq!(mv.to_string(), uci);
            assert_eq!(format(&p, mv).unwrap(), san);
        }
        let p = fen::parse("7k/8/8/1N6/8/1N3N2/8/4K3 w - - 0 1").unwrap();
        for invalid in ["Nd4", "Nbd4", "N3d4"] {
            assert!(parse(&p, invalid).is_err());
        }
    }

    #[test]
    fn castles_en_passant_and_promotions() {
        for (fen, san, uci) in [
            ("5k2/8/8/8/8/8/8/4K2R w K - 0 1", "O-O+", "e1g1"),
            ("r3k3/8/8/8/8/8/8/4K3 b q - 0 1", "O-O-O", "e8c8"),
            ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2", "exd6", "e5d6"),
            ("7k/P7/8/8/8/8/8/4K3 w - - 0 1", "a8=Q+", "a7a8q"),
            ("1r5k/P7/8/8/8/8/8/4K3 w - - 0 1", "axb8=N", "a7b8n"),
            ("7k/8/8/8/8/8/p7/4K3 b - - 0 1", "a1=R+", "a2a1r"),
        ] {
            let p = fen::parse(fen).unwrap();
            let mv = parse(&p, san).unwrap();
            assert_eq!(mv.to_string(), uci);
            assert_eq!(
                format(&p, ChessMove::from_compact(mv.compact()).unwrap()).unwrap(),
                san
            );
        }
    }

    #[test]
    fn rejects_illegal_and_noncanonical_input() {
        let p = fen::parse(INITIAL).unwrap();
        for text in [
            "", "e5", "e2e4", "e4+", "Nxf3", "Ngf3", "e4!", "Nf3 ", "0-0", "O-O", "♘f3", "a9",
            "e4=Q",
        ] {
            assert!(parse(&p, text).is_err(), "{text}");
        }
        assert!(format(&p, ChessMove::NONE).is_err());
        assert!(format(&p, parse(&p, "e4").unwrap()).is_ok());
    }

    #[test]
    fn stalemate_has_no_check_suffix() {
        let p = fen::parse("7k/8/5KQ1/8/8/8/8/8 w - - 0 1").unwrap();
        let mv = parse(&p, "Qf7").unwrap();
        let (next, _) = p.make_move(mv);
        assert!(
            legal_moves(&next, u64::MAX, u64::MAX, MoveFilter::All)
                .next()
                .is_none()
        );
        assert_eq!(format_with_next(&p, mv, &next).unwrap(), "Qf7");
    }

    #[test]
    fn every_legal_move_round_trips() {
        for fen in [
            INITIAL,
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "1r5k/P7/8/8/8/8/8/4K3 w - - 0 1",
        ] {
            let p = fen::parse(fen).unwrap();
            for mv in legal_moves(&p, u64::MAX, u64::MAX, MoveFilter::All) {
                let text = format(&p, mv).unwrap();
                assert_eq!(parse(&p, &text).unwrap(), mv, "{text}");
            }
        }
    }
}
