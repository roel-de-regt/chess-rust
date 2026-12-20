use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Square(u8);

impl Square {
    pub const fn new(index: u8) -> Self {
        assert!(index < 64);
        Self(index)
    }

    pub const fn from_coordinates(file: u8, rank: u8) -> Self {
        assert!(file <= 7 && rank <= 7);
        Self((rank << 3) | file)
    }

    pub const fn from_mask(mask: u64) -> Self {
        assert!(mask.is_power_of_two());
        Self(mask.trailing_zeros() as u8)
    }

    /// Mirrors the rank while preserving the file (a1 becomes a8).
    pub const fn flip_vertical(self) -> Self {
        Self(self.0 ^ 0b111_000)
    }

    pub const fn index(self) -> u8 {
        self.0
    }
    pub const fn file(self) -> u8 {
        self.0 & 7
    }
    pub const fn rank(self) -> u8 {
        self.0 >> 3
    }
    pub const fn mask(self) -> u64 {
        1u64 << self.0
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}{}",
            (b'a' + self.file()) as char,
            (b'1' + self.rank()) as char
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertical_flip_mirrors_every_rank() {
        for index in 0..64 {
            let square = Square::new(index);
            let flipped = square.flip_vertical();
            assert_eq!(flipped.file(), square.file());
            assert_eq!(flipped.rank(), 7 - square.rank());
            assert_eq!(flipped.flip_vertical(), square);
        }
    }

    #[test]
    fn square_coordinates() {
        let square = Square::new(28);

        assert_eq!(square.file(), 4);
        assert_eq!(square.rank(), 3);
        assert_eq!(square.to_string(), "e4");
        assert_eq!(square.mask(), 1u64 << 28);
    }

    #[test]
    fn square_from_coords() {
        let square = Square::from_coordinates(4, 3);

        assert_eq!(square.index(), 28);
    }

    #[test]
    fn square_from_mask() {
        let square = Square::from_mask(1u64 << 28);

        assert_eq!(square.file(), 4);
        assert_eq!(square.rank(), 3);
    }

    #[test]
    fn round_trip_all_squares() {
        for index in 0..64 {
            let square = Square::new(index);
            let file = index % 8;
            let rank = index / 8;
            let mask = 1u64 << index;

            assert_eq!(square.index(), index);
            assert_eq!(square.file(), file);
            assert_eq!(square.rank(), rank);
            assert_eq!(square.mask(), mask);
            assert_eq!(Square::from_coordinates(file, rank), square);
            assert_eq!(Square::from_mask(mask), square);

            let letter = b"abcdefgh"[file as usize] as char;
            assert_eq!(square.to_string(), format!("{letter}{}", rank + 1));
        }
    }

    #[test]
    #[should_panic]
    fn rejects_out_of_bounds_index() {
        Square::new(64);
    }

    #[test]
    #[should_panic]
    fn rejects_out_of_bounds_file() {
        Square::from_coordinates(8, 0);
    }

    #[test]
    #[should_panic]
    fn rejects_out_of_bounds_rank() {
        Square::from_coordinates(0, 8);
    }

    #[test]
    #[should_panic]
    fn rejects_empty_mask() {
        Square::from_mask(0);
    }

    #[test]
    #[should_panic]
    fn rejects_mask_with_multiple_squares() {
        Square::from_mask(0b11);
    }

    #[test]
    fn square_size() {
        assert_eq!(size_of::<Square>(), 1);
    }
}
