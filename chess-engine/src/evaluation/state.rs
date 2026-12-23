/// Accumulated material and positional scores from White's perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EvaluationState {
    pub middlegame: i32,
    pub endgame: i32,
    /// Total phase weight of both sides. Promotions can take it above 24.
    pub phase: i32,
}

impl EvaluationState {
    pub const MAX_PHASE: i32 = 24;

    /// Interpolates in centipawns, truncating towards zero as in the C# engine.
    pub const fn score(self) -> i32 {
        let phase = if self.phase > Self::MAX_PHASE {
            Self::MAX_PHASE
        } else {
            self.phase
        };
        (self.middlegame * phase + self.endgame * (Self::MAX_PHASE - phase)) / Self::MAX_PHASE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_size() {
        assert_eq!(size_of::<EvaluationState>(), 12);
    }

    #[test]
    fn phase_interpolates_and_caps_only_the_blend() {
        for (phase, expected) in [(0, -60), (6, -20), (12, 20), (18, 60), (24, 100), (28, 100)] {
            let state = EvaluationState {
                middlegame: 100,
                endgame: -60,
                phase,
            };
            assert_eq!(state.score(), expected);
        }
    }
}
