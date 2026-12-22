use chess_core::{perft::perft, position::Position};
use std::{env, process::ExitCode, time::Instant};

const INITIAL: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const SUITE: &[(&str, &str, &[u64])] = &[
    ("Initial", INITIAL, &[20, 400, 8902, 197281]),
    (
        "Kiwipete",
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        &[48, 2039, 97862],
    ),
    (
        "Rook and pawn endgame",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        &[14, 191, 2812, 43238],
    ),
];
const USAGE: &str = "Usage: perft [depth [\"FEN\"]]";

fn measure(position: &Position, depth: u8) -> Result<u64, &'static str> {
    let start = Instant::now();
    let nodes = perft(position, depth).ok_or("node count overflow")?;
    let elapsed = start.elapsed().as_secs_f64();
    let ms = elapsed * 1000.0;
    let nps = nodes as f64 / elapsed.max(1e-9);
    println!("  Depth {depth}: {nodes} nodes, {ms:.2} ms, {nps:.0} nps");
    Ok(nodes)
}

fn run(args: &[String]) -> Result<ExitCode, &'static str> {
    if !args.is_empty() {
        if args.len() == 1 && matches!(args[0].as_str(), "-h" | "--help") {
            println!("{USAGE}\nWithout arguments, verify all reference positions.");
            return Ok(ExitCode::SUCCESS);
        }
        if args.len() > 2 {
            return Err(USAGE);
        }
        let depth = args[0].parse().map_err(|_| USAGE)?;
        let fen = args.get(1).map_or(INITIAL, String::as_str);
        measure(&fen.parse()?, depth)?;
        return Ok(ExitCode::SUCCESS);
    }
    let mut status = ExitCode::SUCCESS;
    for &(name, fen, counts) in SUITE {
        println!("{name}");
        let position = fen.parse()?;
        let mut passed = true;
        for (depth, &expected) in (1u8..).zip(counts) {
            if measure(&position, depth)? != expected {
                eprintln!("FAIL {name} depth {depth}: expected {expected}");
                passed = false;
                status = ExitCode::FAILURE;
            }
        }
        println!("{}", if passed { "PASS" } else { "FAIL" });
    }
    Ok(status)
}

fn main() -> ExitCode {
    run(&env::args().skip(1).collect::<Vec<_>>()).unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::from(2)
    })
}
