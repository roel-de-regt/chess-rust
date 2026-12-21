use crate::square::Square;

/// Builds occupancy-independent attacks for pieces that jump by fixed offsets.
pub(super) const fn generate_leaper_attacks(offsets: &[(i8, i8)]) -> [u64; 64] {
    let mut attacks = [0; 64];
    let mut index = 0;
    while index < attacks.len() {
        let square = Square::new(index as u8);
        let mut i = 0;
        while i < offsets.len() {
            let (dx, dy) = offsets[i];
            if let Some(target) = square.offset(dx, dy) {
                attacks[index] |= target.mask();
            }
            i += 1;
        }
        index += 1;
    }
    attacks
}
