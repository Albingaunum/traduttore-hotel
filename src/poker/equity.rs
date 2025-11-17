use super::{Card, Hand, HandEvaluator};
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::collections::HashSet;

pub struct EquityCalculator {
    evaluator: HandEvaluator,
}

impl EquityCalculator {
    pub fn new() -> Self {
        EquityCalculator {
            evaluator: HandEvaluator::new(),
        }
    }

    /// Calcola l'equity di hand1 vs hand2 usando Monte Carlo simulation
    /// Returns (equity_hand1, equity_hand2, tie_probability)
    pub fn calculate_equity(
        &self,
        hand1: &Hand,
        hand2: &Hand,
        simulations: usize,
    ) -> (f32, f32, f32) {
        if hand1.cards.len() != 2 || hand2.cards.len() != 2 {
            return (0.5, 0.5, 0.0);
        }

        let mut wins1 = 0;
        let mut wins2 = 0;
        let mut ties = 0;

        // Crea il deck escludendo le carte già usate
        let used_cards: HashSet<_> = hand1
            .cards
            .iter()
            .chain(hand2.cards.iter())
            .copied()
            .collect();

        let mut deck: Vec<Card> = Card::all_cards()
            .into_iter()
            .filter(|c| !used_cards.contains(c))
            .collect();

        let mut rng = thread_rng();

        for _ in 0..simulations {
            // Shuffle e prendi 5 carte per il board
            deck.shuffle(&mut rng);
            let board: Vec<Card> = deck.iter().take(5).copied().collect();

            // Combina hand + board
            let mut full_hand1 = hand1.cards.clone();
            full_hand1.extend_from_slice(&board);

            let mut full_hand2 = hand2.cards.clone();
            full_hand2.extend_from_slice(&board);

            // Valuta le mani
            let (_, value1) = self.evaluator.evaluate(&full_hand1);
            let (_, value2) = self.evaluator.evaluate(&full_hand2);

            if value1 > value2 {
                wins1 += 1;
            } else if value2 > value1 {
                wins2 += 1;
            } else {
                ties += 1;
            }
        }

        let total = simulations as f32;
        (
            (wins1 as f32 + ties as f32 / 2.0) / total,
            (wins2 as f32 + ties as f32 / 2.0) / total,
            ties as f32 / total,
        )
    }

    /// Calcola l'equity contro un range di mani
    /// Per ora semplificato - calcola vs una mano random
    pub fn calculate_equity_vs_range(
        &self,
        hand: &Hand,
        _range: &[String], // Range in formato "AA", "AKs", etc.
        simulations: usize,
    ) -> f32 {
        // Semplificazione: calcola vs 2 carte random
        let used_cards: HashSet<_> = hand.cards.iter().copied().collect();

        let available_cards: Vec<Card> = Card::all_cards()
            .into_iter()
            .filter(|c| !used_cards.contains(c))
            .collect();

        let mut rng = thread_rng();
        let mut total_equity = 0.0;
        let samples = 100; // Numero di mani random da testare

        for _ in 0..samples {
            // Seleziona 2 carte random per l'avversario
            let villain_cards = available_cards
                .choose_multiple(&mut rng, 2)
                .copied()
                .collect::<Vec<_>>();
            let villain_hand = Hand::new(villain_cards);

            let (equity, _, _) = self.calculate_equity(hand, &villain_hand, simulations / samples);
            total_equity += equity;
        }

        total_equity / samples as f32
    }

    /// Versione veloce con lookup table preflop (169 combos)
    /// Per ora ritorna valori approssimativi
    pub fn get_preflop_equity_fast(&self, hand1_notation: &str, hand2_notation: &str) -> f32 {
        // Lookup table semplificata per alcune mani comuni
        // In un solver vero, useresti una lookup table completa pre-calcolata
        let equity_table = Self::build_simple_equity_table();

        let key = format!("{}vs{}", hand1_notation, hand2_notation);
        *equity_table.get(&key).unwrap_or(&0.5)
    }

    fn build_simple_equity_table() -> std::collections::HashMap<String, f32> {
        let mut table = std::collections::HashMap::new();

        // Alcune equity comuni (approssimate)
        // AA vs KK
        table.insert("AAvsKK".to_string(), 0.82);
        table.insert("KKvsAA".to_string(), 0.18);

        // AK vs QQ
        table.insert("AKsvsQQ".to_string(), 0.47);
        table.insert("AKovsQQ".to_string(), 0.45);

        // Pocket pairs vs overcards
        table.insert("QQvsAKo".to_string(), 0.55);
        table.insert("QQvsAKs".to_string(), 0.53);

        table
    }
}

impl Default for EquityCalculator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_equity_calculation() {
        let calc = EquityCalculator::new();

        // AA vs KK - AA dovrebbe vincere ~80%
        let aa = Hand::from_str("As Ad").unwrap();
        let kk = Hand::from_str("Ks Kd").unwrap();

        let (equity_aa, equity_kk, _) = calc.calculate_equity(&aa, &kk, 1000);

        println!("AA equity: {:.2}%", equity_aa * 100.0);
        println!("KK equity: {:.2}%", equity_kk * 100.0);

        assert!(equity_aa > 0.75); // AA dovrebbe avere >75% equity
        assert!(equity_kk < 0.25); // KK dovrebbe avere <25% equity
    }

    #[test]
    fn test_coinflip() {
        let calc = EquityCalculator::new();

        // AK vs QQ - dovrebbe essere ~50/50
        let ak = Hand::from_str("As Kd").unwrap();
        let qq = Hand::from_str("Qh Qc").unwrap();

        let (equity_ak, equity_qq, _) = calc.calculate_equity(&ak, &qq, 1000);

        println!("AK equity: {:.2}%", equity_ak * 100.0);
        println!("QQ equity: {:.2}%", equity_qq * 100.0);

        // Dovrebbero essere entrambi vicini a 50%
        assert!(equity_ak > 0.40 && equity_ak < 0.60);
        assert!(equity_qq > 0.40 && equity_qq < 0.60);
    }
}
