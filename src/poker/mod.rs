pub mod hand;
pub mod evaluator;
pub mod equity;

pub use hand::{Card, Rank, Suit, Hand, HandType};
pub use evaluator::HandEvaluator;
pub use equity::EquityCalculator;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hand_ranking() {
        let eval = HandEvaluator::new();
        // Test basic hand evaluation
        assert!(eval.is_valid());
    }
}
