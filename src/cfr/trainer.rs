use super::{ActionType, Strategy};
use crate::poker::{Card, EquityCalculator, Hand};
use indicatif::{ProgressBar, ProgressStyle};
use parking_lot::RwLock;
use rand::seq::SliceRandom;
use rand::thread_rng;
use rand::Rng;
use std::sync::Arc;

pub struct CFRTrainer {
    pub strategy: Arc<RwLock<Strategy>>,
    equity_calc: EquityCalculator,
    stack_size: f32, // in BB
}

impl CFRTrainer {
    pub fn new(strategy_name: String, stack_size: f32) -> Self {
        CFRTrainer {
            strategy: Arc::new(RwLock::new(Strategy::new(strategy_name))),
            equity_calc: EquityCalculator::new(),
            stack_size,
        }
    }

    /// Esegue il training CFR per N iterazioni
    pub fn train(&mut self, iterations: usize) {
        let pb = ProgressBar::new(iterations as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("[CFR] {bar:40.cyan/blue} {pos}/{len} - Iter: {msg}")
                .unwrap()
                .progress_chars("=>-"),
        );

        for i in 0..iterations {
            self.run_iteration();

            if i % 1000 == 0 {
                pb.set_position(i as u64);
                pb.set_message(format!("{}", i));
            }
        }

        pb.finish_with_message("Training complete!");
    }

    /// Esegue il training con callback per monitoraggio
    pub fn train_with_callback<F>(&mut self, iterations: usize, mut callback: F)
    where
        F: FnMut(usize, f32),
    {
        let pb = ProgressBar::new(iterations as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("[CFR] {bar:40.cyan/blue} {pos}/{len} - Exploitability: {msg}")
                .unwrap()
                .progress_chars("=>-"),
        );

        for i in 0..iterations {
            self.run_iteration();

            if i % 1000 == 0 {
                let exploitability = self.calculate_exploitability();
                callback(i, exploitability);
                pb.set_position(i as u64);
                pb.set_message(format!("{:.6}", exploitability));
            }
        }

        pb.finish_with_message("Training complete!");
    }

    /// Esegue una singola iterazione di CFR
    fn run_iteration(&mut self) {
        let mut rng = thread_rng();

        // Sample due mani random
        let mut deck = Card::all_cards();
        deck.shuffle(&mut rng);

        let p1_hand = Hand::new(vec![deck[0], deck[1]]);
        let p2_hand = Hand::new(vec![deck[2], deck[3]]);

        // Simula entrambi i player
        let pot = 1.5; // SB + BB
        self.cfr_recursive(&p1_hand, &p2_hand, pot, true, 1.0, 1.0);
    }

    /// CFR ricorsivo per push/fold
    fn cfr_recursive(
        &mut self,
        p1_hand: &Hand,
        p2_hand: &Hand,
        pot: f32,
        is_p1_turn: bool,
        p1_prob: f32,
        p2_prob: f32,
    ) -> f32 {
        // Info set: hand_position_stack
        let current_hand = if is_p1_turn { p1_hand } else { p2_hand };
        let position = if is_p1_turn { "BTN" } else { "BB" };
        let info_set = format!(
            "{}_{}_{}bb",
            current_hand.to_preflop_notation().unwrap_or_default(),
            position,
            self.stack_size as u32
        );

        // Per semplicità, azioni: [Fold, Call, Push]
        // BTN: può Fold o Push
        // BB (after push): può Fold o Call
        let num_actions = if is_p1_turn { 2 } else { 2 }; // Fold/Push per BTN, Fold/Call per BB

        let mut strategy = self.strategy.write();
        let node = strategy.get_or_create_node(info_set.clone(), num_actions);

        let realization_weight = if is_p1_turn { p1_prob } else { p2_prob };
        let action_probs = node.get_strategy(realization_weight);
        drop(strategy); // Release write lock

        // Calcola utility per ogni azione
        let mut action_utilities = vec![0.0; num_actions];

        for action_idx in 0..num_actions {
            let action = if is_p1_turn {
                if action_idx == 0 {
                    ActionType::Fold
                } else {
                    ActionType::Push
                }
            } else {
                if action_idx == 0 {
                    ActionType::Fold
                } else {
                    ActionType::Call
                }
            };

            let utility = self.get_action_utility(
                p1_hand,
                p2_hand,
                pot,
                is_p1_turn,
                action,
                p1_prob,
                p2_prob,
                action_probs[action_idx],
            );

            action_utilities[action_idx] = utility;
        }

        // Sample un'azione basandosi sulla strategia
        let mut rng = thread_rng();
        let r: f32 = rng.gen();
        let mut cumulative = 0.0;
        let mut action_taken = 0;

        for (i, &prob) in action_probs.iter().enumerate() {
            cumulative += prob;
            if r < cumulative {
                action_taken = i;
                break;
            }
        }

        let utility = action_utilities[action_taken];

        // Aggiorna i regret
        let mut strategy = self.strategy.write();
        if let Some(node) = strategy.nodes.get_mut(&info_set) {
            node.update_regrets(&action_utilities, action_taken);
        }
        drop(strategy);

        if is_p1_turn { utility } else { -utility }
    }

    fn get_action_utility(
        &mut self,
        p1_hand: &Hand,
        p2_hand: &Hand,
        pot: f32,
        is_p1_turn: bool,
        action: ActionType,
        p1_prob: f32,
        p2_prob: f32,
        action_prob: f32,
    ) -> f32 {
        match action {
            ActionType::Fold => {
                // Perdi il pot
                if is_p1_turn {
                    -(pot / 2.0) // Perdi lo small blind
                } else {
                    -(pot - 0.5) // Perdi il big blind
                }
            }
            ActionType::Push => {
                // BTN pusha, ora tocca al BB
                if is_p1_turn {
                    // Simula la risposta del BB
                    let new_pot = pot + self.stack_size;
                    -self.cfr_recursive(
                        p1_hand,
                        p2_hand,
                        new_pot,
                        false,
                        p1_prob * action_prob,
                        p2_prob,
                    )
                } else {
                    0.0 // Push non è un'opzione per BB
                }
            }
            ActionType::Call => {
                // BB calla il push - showdown!
                if !is_p1_turn {
                    let total_pot = pot + self.stack_size;
                    let (equity_p1, _, _) = self.equity_calc.calculate_equity(p1_hand, p2_hand, 100);

                    // Utility dal punto di vista di P1
                    // P2 vince se equity_p2 > equity_p1
                    let p1_ev = equity_p1 * total_pot - self.stack_size;
                    -p1_ev // Inverti per P2
                } else {
                    0.0 // Call non è un'opzione per BTN
                }
            }
        }
    }

    /// Calcola l'exploitability approssimativa della strategia corrente
    fn calculate_exploitability(&self) -> f32 {
        let strategy = self.strategy.read();

        if strategy.nodes.is_empty() {
            return 1.0;
        }

        // Semplificazione: calcola la varianza media dei regret
        let mut total_variance = 0.0;
        let mut count = 0;

        for node in strategy.nodes.values() {
            let avg_regret: f32 = node.regret_sum.iter().sum::<f32>() / node.num_actions as f32;
            let variance: f32 = node
                .regret_sum
                .iter()
                .map(|&r| (r - avg_regret).powi(2))
                .sum::<f32>()
                / node.num_actions as f32;

            total_variance += variance.sqrt();
            count += 1;
        }

        if count > 0 {
            total_variance / count as f32
        } else {
            1.0
        }
    }

    /// Ottieni una copia della strategia corrente
    pub fn get_strategy(&self) -> Strategy {
        self.strategy.read().clone()
    }

    /// Salva la strategia su file
    pub fn save_strategy(&self, path: &str) -> std::io::Result<()> {
        let strategy = self.strategy.read();
        strategy.save_to_file(path)
    }

    /// Carica una strategia da file
    pub fn load_strategy(&mut self, path: &str) -> std::io::Result<()> {
        let loaded = Strategy::load_from_file(path)?;
        *self.strategy.write() = loaded;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trainer_creation() {
        let trainer = CFRTrainer::new("test".to_string(), 10.0);
        assert_eq!(trainer.stack_size, 10.0);
    }

    #[test]
    fn test_single_iteration() {
        let mut trainer = CFRTrainer::new("test".to_string(), 10.0);
        trainer.run_iteration();

        let strategy = trainer.strategy.read();
        assert!(!strategy.nodes.is_empty());
    }

    #[test]
    fn test_training() {
        let mut trainer = CFRTrainer::new("test".to_string(), 10.0);
        trainer.train(100);

        let strategy = trainer.strategy.read();
        println!("Trained {} nodes", strategy.nodes.len());
        assert!(!strategy.nodes.is_empty());
    }
}
