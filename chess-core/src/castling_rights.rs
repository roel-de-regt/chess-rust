use crate::side::Side;

#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CastlingRights(u8);

impl CastlingRights {
    pub const NONE: Self = Self(0);
    pub const ALL: Self = Self(0b1111);

    pub const fn king_side(side: Side) -> Self {
        Self(1 << (side.index() * 2))
    }

    pub const fn queen_side(side: Side) -> Self {
        Self(2 << (side.index() * 2))
    }

    pub const fn both(side: Side) -> Self {
        Self(3 << (side.index() * 2))
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn has_king_side(self, side: Side) -> bool {
        self.contains(Self::king_side(side))
    }

    pub const fn has_queen_side(self, side: Side) -> bool {
        self.contains(Self::queen_side(side))
    }

    pub const fn has_any(self, side: Side) -> bool {
        self.0 & Self::both(side).0 != 0
    }

    /// Returns true if every requested right is present.
    pub const fn contains(self, rights: Self) -> bool {
        self.0 & rights.0 == rights.0
    }

    pub const fn without(self, rights: Self) -> Self {
        Self(self.0 & !rights.0)
    }

    pub const fn with(self, rights: Self) -> Self {
        Self(self.0 | rights.0)
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl std::fmt::Display for CastlingRights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() {
            return f.write_str("-");
        }
        for (right, symbol) in [
            (Self::king_side(Side::White), "K"),
            (Self::queen_side(Side::White), "Q"),
            (Self::king_side(Side::Black), "k"),
            (Self::queen_side(Side::Black), "q"),
        ] {
            if self.contains(right) {
                f.write_str(symbol)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn castling_rights_size() {
        assert_eq!(size_of::<CastlingRights>(), 1);
    }

    #[test]
    fn all_combinations_have_the_expected_fen_and_side_queries() {
        let fen = [
            "-", "K", "Q", "KQ", "k", "Kk", "Qk", "KQk", "q", "Kq", "Qq", "KQq", "kq", "Kkq",
            "Qkq", "KQkq",
        ];
        assert_eq!(CastlingRights::default(), CastlingRights::NONE);
        assert_eq!(CastlingRights::ALL.index(), 15);
        for (index, expected) in fen.into_iter().enumerate() {
            let rights = CastlingRights(index as u8);
            assert_eq!(rights.index(), index);
            assert_eq!(rights.to_string(), expected);
            assert_eq!(rights.is_empty(), index == 0);
            for (side, king, queen) in [(Side::White, 'K', 'Q'), (Side::Black, 'k', 'q')] {
                let k = expected.contains(king);
                let q = expected.contains(queen);
                assert_eq!(rights.has_king_side(side), k);
                assert_eq!(rights.has_queen_side(side), q);
                assert_eq!(rights.has_any(side), k || q);
                assert_eq!(rights.contains(CastlingRights::both(side)), k && q);
            }
        }
    }

    #[test]
    fn rights_operations_are_idempotent_for_every_pair_of_masks() {
        for a in 0..16 {
            for b in 0..16 {
                let rights = CastlingRights(a);
                let mask = CastlingRights(b);
                let added = rights.with(mask);
                let removed = rights.without(mask);
                assert_eq!(rights.contains(mask), a & b == b);
                assert_eq!(added, CastlingRights(a | b));
                assert_eq!(removed, CastlingRights(a & !b));
                assert_eq!(added.with(mask), added);
                assert_eq!(removed.without(mask), removed);
            }
        }
    }
}
