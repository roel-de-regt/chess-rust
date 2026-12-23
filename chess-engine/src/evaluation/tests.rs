use super::{
    AdvancedEvaluator, EvaluationState, Evaluator, PositionalEvaluator as Eval, StandardEvaluator,
    mobility, pawn_structure,
};
use chess_core::{
    chess_move::ChessMove,
    move_generator::{MoveFilter, legal_moves},
    piece::Piece,
    position::Position,
    side::Side,
    squares::Squares,
};

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

#[test]
fn initial_position_is_balanced_at_full_phase() {
    let p = Position::initial();
    let state = Eval::initialize(&p);
    assert_eq!(
        state,
        EvaluationState {
            middlegame: 0,
            endgame: 0,
            phase: 24
        }
    );
    assert_eq!(Eval::evaluate(&p, state), 0);
    assert_eq!(size_of::<Eval>(), 0);
}

#[test]
fn black_weights_are_negated_vertical_reflections() {
    use super::piece_square_tables::weight;
    for white in Piece::ALL.into_iter().filter(|p| p.side() == Side::White) {
        let black = Piece::new(Side::Black, white.piece_type());
        for square in Squares::all() {
            let w = weight(white, square);
            let b = weight(black, square.flip_vertical());
            assert_eq!(w.middlegame, -b.middlegame);
            assert_eq!(w.endgame, -b.endgame);
        }
    }
}

#[test]
fn matches_csharp_position_evaluator() {
    // White-relative components and side-relative score from Chess.Engine.Evaluators.
    for (fen, middlegame, endgame, phase, score) in [
        (KIWIPETE, 100, 100, 24, 100),
        (
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            -20,
            -20,
            4,
            -20,
        ),
        ("4k3/8/8/8/3K4/8/8/8 w - - 0 1", -40, 70, 0, 70),
        ("4k3/8/8/8/3K4/8/8/8 b - - 0 1", -40, 70, 0, -70),
        ("4k3/8/8/8/3K4/8/8/1N6 w - - 0 1", 240, 350, 1, 345),
        ("1n6/8/8/3k4/8/8/8/4K3 b - - 0 1", -240, -350, 1, 345),
        ("1n6/8/8/3k4/8/8/8/4K3 w - - 0 1", -240, -350, 1, -345),
        ("1r5k/P7/8/8/8/8/8/4K3 w - - 0 1", -370, -330, 2, -333),
        (
            "4k1nr/4n1p1/5p1p/1pQbB3/P2P2P1/R1P1PN2/3K1P1R/5q2 b - - 0 32",
            445,
            475,
            19,
            -451,
        ),
    ] {
        let p = fen.parse().unwrap();
        let state = Eval::initialize(&p);
        assert_eq!(
            state,
            EvaluationState {
                middlegame,
                endgame,
                phase
            },
            "{fen}"
        );
        assert_eq!(Eval::evaluate(&p, state), score, "{fen}");
    }
}

fn check_update(
    p: &Position,
    state: EvaluationState,
    mv: ChessMove,
) -> (Position, EvaluationState) {
    let (next, played) = p.make_move(mv);
    let expected = Eval::initialize(&next);
    let updated = Eval::update(p, state, played);
    let compact = ChessMove::from_compact(mv.compact()).unwrap();
    assert_eq!(updated, expected, "enriched {mv}");
    assert_eq!(Eval::update(p, state, compact), expected, "compact {mv}");
    assert_eq!(Eval::update(p, state, mv), expected, "generated {mv}");
    for candidate in [compact, played] {
        assert_eq!(StandardEvaluator::update(p, state, candidate), expected);
        assert_eq!(AdvancedEvaluator::update(p, state, candidate), expected);
    }
    (next, updated)
}

fn play(p: &Position, state: EvaluationState, uci: &str) -> (Position, EvaluationState) {
    let mv = legal_moves(p, u64::MAX, u64::MAX, MoveFilter::All)
        .find(|mv| mv.to_string() == uci)
        .unwrap();
    check_update(p, state, mv)
}

#[test]
fn special_moves_have_the_expected_phase_deltas() {
    for (fen, uci, delta) in [
        ("4k3/8/8/8/8/8/P7/4K3 w - - 0 1", "a2a3", 0),
        ("4k3/8/8/8/8/8/P7/4K3 w - - 0 1", "a2a4", 0),
        ("4k3/8/8/8/3n4/2P5/8/4K3 w - - 0 1", "c3d4", -1),
        ("4k3/8/8/8/3P4/2p5/8/4K3 b - - 0 1", "c3c2", 0),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6", 0),
        ("4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 1", "e4d3", 0),
        ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "e1g1", 0),
        ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "e1c1", 0),
        ("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1", "e8g8", 0),
        ("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1", "e8c8", 0),
        ("7k/P7/8/8/8/8/8/4K3 w - - 0 1", "a7a8n", 1),
        ("7k/P7/8/8/8/8/8/4K3 w - - 0 1", "a7a8b", 1),
        ("7k/P7/8/8/8/8/8/4K3 w - - 0 1", "a7a8r", 2),
        ("7k/P7/8/8/8/8/8/4K3 w - - 0 1", "a7a8q", 4),
        ("1r5k/P7/8/8/8/8/8/4K3 w - - 0 1", "a7b8q", 2),
        ("4k3/8/8/8/8/8/p7/1R5K b - - 0 1", "a2b1n", -1),
    ] {
        let p = fen.parse().unwrap();
        let state = Eval::initialize(&p);
        let (_, updated) = play(&p, state, uci);
        assert_eq!(updated.phase - state.phase, delta, "{uci}");
    }
}

#[test]
fn promotion_above_full_phase_survives_recapture() {
    let p = "r1bqkbnr/1Ppppppp/1n6/8/8/8/P1PPPPPP/RNBQKBNR w KQkq - 0 1"
        .parse()
        .unwrap();
    let (next, promoted) = play(&p, Eval::initialize(&p), "b7b8q");
    assert_eq!(promoted.phase, 28);
    assert_eq!(promoted.score(), promoted.middlegame);
    let (_, recaptured) = play(&next, promoted, "a8b8");
    assert_eq!(recaptured.phase, 24);
}

#[test]
fn incremental_matches_recalculation_in_move_trees() {
    fn visit(p: &Position, state: EvaluationState, depth: u8, seen: &mut u16) {
        for mv in legal_moves(p, u64::MAX, u64::MAX, MoveFilter::All) {
            let (next, updated) = check_update(p, state, mv);
            *seen |= 1 << mv.move_type() as u8;
            if depth > 1 {
                visit(&next, updated, depth - 1, seen);
            }
        }
    }
    let mut seen = 0;
    for (fen, depth) in [
        (Position::INITIAL_FEN, 3),
        (KIWIPETE, 2),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2", 2),
        ("1r5k/P7/8/8/8/8/8/4K3 w - - 0 1", 2),
        ("4k3/8/8/8/8/8/p7/1R5K b - - 0 1", 2),
    ] {
        let p = fen.parse().unwrap();
        visit(&p, Eval::initialize(&p), depth, &mut seen);
    }
    assert_eq!(seen, 0xff3f, "all move types except reserved codes 6 and 7");
}

#[test]
fn incremental_state_does_not_drift_over_seeded_games() {
    let mut seed = 0xe7a1u32;
    for _ in 0..4 {
        let mut p = Position::initial();
        let mut state = Eval::initialize(&p);
        for _ in 0..64 {
            let mut moves: Vec<_> = legal_moves(&p, u64::MAX, u64::MAX, MoveFilter::All).collect();
            if moves.is_empty() {
                break;
            }
            moves.sort_unstable_by_key(|mv| mv.compact());
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mv = moves[seed as usize % moves.len()];
            (p, state) = check_update(&p, state, mv);
        }
    }
}

#[test]
fn standard_and_advanced_match_csharp_scores() {
    // FEN, mobility, pawn structure, standard, advanced.
    for (fen, mobility_score, pawn_score, standard, advanced) in [
        (Position::INITIAL_FEN, 0, 0, 0, 0),
        (KIWIPETE, 15, 12, 115, 127),
        (
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            -2,
            -12,
            -22,
            -34,
        ),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2", 0, 20, 5, 25),
        ("1r5k/P7/8/8/8/8/8/4K3 w - - 0 1", -26, 120, -359, -239),
        (
            "1rq1krn1/4p1b1/2p2ppp/p2P1P1P/Pp1n4/1P1P1P2/1RP2K1R/1NBQ1BN1 b - - 0 19",
            -19,
            6,
            -435,
            -429,
        ),
        (
            "4k1nr/4n1p1/5p1p/1pQbB3/P2P2P1/R1P1PN2/3K1P1R/5q2 b - - 0 32",
            9,
            -20,
            -442,
            -462,
        ),
    ] {
        let p = fen.parse().unwrap();
        let state = Eval::initialize(&p);
        assert_eq!(StandardEvaluator::initialize(&p), state);
        assert_eq!(AdvancedEvaluator::initialize(&p), state);
        assert_eq!(mobility::evaluate(&p), mobility_score, "{fen}");
        assert_eq!(pawn_structure::evaluate(&p), pawn_score, "{fen}");
        assert_eq!(StandardEvaluator::evaluate(&p, state), standard, "{fen}");
        assert_eq!(AdvancedEvaluator::evaluate(&p, state), advanced, "{fen}");
    }
}
