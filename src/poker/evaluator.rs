use super::{Card, Hand, HandType};
use std::collections::HashMap;

pub struct HandEvaluator {
    // Lookup table per valutazioni veloci (opzionale per ora)
    _lookup: HashMap<String, u32>,
}

impl HandEvaluator {
    pub fn new() -> Self {
        HandEvaluator {
            _lookup: HashMap::new(),
        }
    }

    pub fn is_valid(&self) -> bool {
        true
    }

    /// Valuta una mano di 5-7 carte e ritorna il tipo e il valore
    pub fn evaluate(&self, cards: &[Card]) -> (HandType, u32) {
        if cards.len() < 5 {
            return (HandType::HighCard, 0);
        }

        // Per ora implementiamo una valutazione base
        // In un solver reale useresti lookup table pre-calcolate
        let mut rank_counts = [0u8; 13];
        let mut suit_counts = [0u8; 4];

        for card in cards {
            rank_counts[card.rank as usize] += 1;
            suit_counts[card.suit as usize] += 1;
        }

        // Check flush
        let is_flush = suit_counts.iter().any(|&count| count >= 5);

        // Check straight
        let is_straight = self.check_straight(&rank_counts);

        // Count pairs, trips, quads
        let mut pairs = 0;
        let mut trips = 0;
        let mut quads = 0;

        for &count in &rank_counts {
            match count {
                2 => pairs += 1,
                3 => trips += 1,
                4 => quads += 1,
                _ => {}
            }
        }

        // Determine hand type
        let hand_type = if is_straight && is_flush {
            HandType::StraightFlush
        } else if quads > 0 {
            HandType::FourOfAKind
        } else if trips > 0 && pairs > 0 {
            HandType::FullHouse
        } else if is_flush {
            HandType::Flush
        } else if is_straight {
            HandType::Straight
        } else if trips > 0 {
            HandType::ThreeOfAKind
        } else if pairs >= 2 {
            HandType::TwoPair
        } else if pairs == 1 {
            HandType::Pair
        } else {
            HandType::HighCard
        };

        // Calculate a numeric value (simplified)
        let value = self.calculate_hand_value(&hand_type, &rank_counts);

        (hand_type, value)
    }

    fn check_straight(&self, rank_counts: &[u8; 13]) -> bool {
        // Check for 5 consecutive ranks
        let mut consecutive = 0;
        for &count in rank_counts.iter() {
            if count > 0 {
                consecutive += 1;
                if consecutive >= 5 {
                    return true;
                }
            } else {
                consecutive = 0;
            }
        }

        // Check for wheel (A-2-3-4-5)
        if rank_counts[12] > 0 && // Ace
           rank_counts[0] > 0 &&  // 2
           rank_counts[1] > 0 &&  // 3
           rank_counts[2] > 0 &&  // 4
           rank_counts[3] > 0
        {
            // 5
            return true;
        }

        false
    }

    fn calculate_hand_value(&self, hand_type: &HandType, rank_counts: &[u8; 13]) -> u32 {
        let base_value = (*hand_type as u32) * 100_000;

        // Add kicker values (simplified) - just sum ranks weighted by count
        let mut kicker_value = 0u32;
        for (rank, &count) in rank_counts.iter().enumerate().rev() {
            if count > 0 {
                // Use addition instead of multiplication to avoid overflow
                kicker_value += (rank as u32 + 1) * (count as u32);
            }
        }

        base_value + kicker_value
    }

    /// Compara due mani e ritorna -1, 0, o 1
    pub fn compare(&self, hand1: &Hand, hand2: &Hand) -> i8 {
        if hand1.cards.len() < 5 || hand2.cards.len() < 5 {
            return 0;
        }

        let (_, value1) = self.evaluate(&hand1.cards);
        let (_, value2) = self.evaluate(&hand2.cards);

        if value1 > value2 {
            1
        } else if value1 < value2 {
            -1
        } else {
            0
        }
    }
}

impl Default for HandEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poker::{Rank, Suit};

    #[test]
    fn test_pair_detection() {
        let evaluator = HandEvaluator::new();
        let cards = vec![
            Card::new(Rank::Ace, Suit::Spades),
            Card::new(Rank::Ace, Suit::Hearts),
            Card::new(Rank::King, Suit::Diamonds),
            Card::new(Rank::Queen, Suit::Clubs),
            Card::new(Rank::Jack, Suit::Spades),
        ];

        let (hand_type, _) = evaluator.evaluate(&cards);
        assert_eq!(hand_type, HandType::Pair);
    }

    #[test]
    fn test_flush_detection() {
        let evaluator = HandEvaluator::new();
        let cards = vec![
            Card::new(Rank::Ace, Suit::Spades),
            Card::new(Rank::King, Suit::Spades),
            Card::new(Rank::Queen, Suit::Spades),
            Card::new(Rank::Jack, Suit::Spades),
            Card::new(Rank::Nine, Suit::Spades),
        ];

        let (hand_type, _) = evaluator.evaluate(&cards);
        assert_eq!(hand_type, HandType::Flush);
    }
}
