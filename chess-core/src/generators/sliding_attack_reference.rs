use crate::square::Square;

const BISHOP_DIRECTIONS: [(i8, i8); 4] = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
const ROOK_DIRECTIONS: [(i8, i8); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Exclude each ray’s last square: a blocker there cannot hide another square.
pub const fn relevant_occupancy_mask(square: Square, diagonal: bool) -> u64 {
    relevant_rays(square, directions(diagonal))
}

pub const fn attacks(square: Square, blockers: u64, diagonal: bool) -> u64 {
    attack_rays(square, blockers, directions(diagonal))
}

const fn directions(diagonal: bool) -> &'static [(i8, i8)] {
    if diagonal {
        &BISHOP_DIRECTIONS
    } else {
        &ROOK_DIRECTIONS
    }
}

const fn relevant_rays(from: Square, directions: &[(i8, i8)]) -> u64 {
    let mut result = 0;
    let mut index = 0;
    while index < directions.len() {
        let (dx, dy) = directions[index];
        let mut current = from;
        while let Some(next) = current.offset(dx, dy) {
            result |= current.mask();
            current = next;
        }
        index += 1;
    }
    result & !from.mask()
}

const fn attack_rays(from: Square, blockers: u64, directions: &[(i8, i8)]) -> u64 {
    let mut result = 0;
    let mut index = 0;
    while index < directions.len() {
        let (dx, dy) = directions[index];
        let mut current = from;
        while let Some(next) = current.offset(dx, dy) {
            let mask = next.mask();
            result |= mask;
            if blockers & mask != 0 {
                break;
            }
            current = next;
        }
        index += 1;
    }

    result
}
