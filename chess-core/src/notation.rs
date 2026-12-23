//! Standard chess position and move notation.
//!
//! ```
//! use chess_core::notation::{fen, san};
//!
//! let position = fen::parse("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1")?;
//! let mv = san::parse(&position, "e4")?;
//! assert_eq!(san::format(&position, mv)?, "e4");
//! let (next, _) = position.make_move(mv);
//! assert_eq!(fen::format(&next), "4k3/8/8/8/4P3/8/8/4K3 b - - 0 1");
//! # Ok::<(), &'static str>(())
//! ```

pub mod fen;
pub mod san;

use crate::piece_type::PieceType;

fn symbol(kind: PieceType) -> char {
    match kind {
        PieceType::Pawn => 'P',
        PieceType::Knight => 'N',
        PieceType::Bishop => 'B',
        PieceType::Rook => 'R',
        PieceType::Queen => 'Q',
        PieceType::King => 'K',
    }
}
