use crate::square::Square;

/// Iterates over set bits in ascending square order.
#[derive(Debug, Clone, Copy)]
pub struct Squares {
    mask: u64,
}

impl Squares {
    pub const fn all() -> Self {
        Self::new(!0)
    }

    /// Zero-based rank, from file a to h.
    pub const fn rank(rank: u8) -> Self {
        assert!(rank < 8);
        Self::new(0xff << (rank * 8))
    }

    /// Zero-based file, from rank 1 to 8.
    pub const fn file(file: u8) -> Self {
        assert!(file < 8);
        Self::new(0x0101_0101_0101_0101 << file)
    }

    pub const fn new(mask: u64) -> Self {
        Self { mask }
    }
}

impl Iterator for Squares {
    type Item = Square;

    #[inline]
    fn next(&mut self) -> Option<Square> {
        if self.mask == 0 {
            return None;
        }
        let square = Square::new(self.mask.trailing_zeros() as u8);
        self.mask &= self.mask - 1;
        Some(square)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let count = self.mask.count_ones() as usize;
        (count, Some(count))
    }
}

impl ExactSizeIterator for Squares {}
impl std::iter::FusedIterator for Squares {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_and_files_visit_eight_squares_in_order() {
        for index in 0..8 {
            assert!(
                Squares::rank(index).eq((0..8).map(|file| Square::from_coordinates(file, index)))
            );
            assert!(
                Squares::file(index).eq((0..8).map(|rank| Square::from_coordinates(index, rank)))
            );
        }
    }

    #[test]
    #[should_panic]
    fn rejects_rank_outside_the_board() {
        let _ = Squares::rank(8);
    }

    #[test]
    #[should_panic]
    fn rejects_file_outside_the_board() {
        let _ = Squares::file(8);
    }

    #[test]
    fn empty_and_single_bit_masks() {
        assert_eq!(Squares::new(0).next(), None);
        for index in 0..64 {
            let square = Square::new(index);
            assert!(Squares::new(square.mask()).eq([square]));
        }
    }

    #[test]
    fn ascending_order_exact_length_and_fused_exhaustion() {
        let mut squares = Squares::new(u64::MAX);
        for index in 0..64 {
            assert_eq!(squares.len(), 64 - index as usize);
            assert_eq!(squares.next(), Some(Square::new(index)));
        }
        assert_eq!(squares.size_hint(), (0, Some(0)));
        assert_eq!(squares.next(), None);
        assert_eq!(squares.next(), None);
    }
}
