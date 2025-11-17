use super::{Player, PlayerAction};
use crate::poker::{Card, Hand, HandEvaluator};
use parking_lot::RwLock;
use rand::seq::SliceRandom;
use rand::thread_rng;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandHistory {
    pub hand_number: usize,
    pub player1_hand: String,
    pub player2_hand: String,
    pub actions: Vec<ActionLog>,
    pub winner: String,
    pub pot_size: f32,
    pub board: Vec<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionLog {
    pub player: String,
    pub action: String,
    pub amount: f32,
    pub stack_after: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameResult {
    pub total_hands: usize,
    pub player1_wins: usize,
    pub player2_wins: usize,
    pub player1_stack: f32,
    pub player2_stack: f32,
    pub player1_bb_per_100: f32,
    pub player2_bb_per_100: f32,
}

pub struct GameSimulator {
    pub player1: Arc<RwLock<Player>>,
    pub player2: Arc<RwLock<Player>>,
    pub hand_history: Arc<RwLock<Vec<HandHistory>>>,
    small_blind: f32,
    big_blind: f32,
    evaluator: HandEvaluator,
}

impl GameSimulator {
    pub fn new(player1: Player, player2: Player, small_blind: f32, big_blind: f32) -> Self {
        GameSimulator {
            player1: Arc::new(RwLock::new(player1)),
            player2: Arc::new(RwLock::new(player2)),
            hand_history: Arc::new(RwLock::new(Vec::new())),
            small_blind,
            big_blind,
            evaluator: HandEvaluator::new(),
        }
    }

    /// Simula N mani e ritorna i risultati
    pub fn simulate_hands(&mut self, num_hands: usize) -> GameResult {
        let start_stack_p1 = self.player1.read().stack;
        let start_stack_p2 = self.player2.read().stack;

        let mut p1_wins = 0;
        let mut p2_wins = 0;

        for hand_num in 0..num_hands {
            let winner = self.play_hand(hand_num + 1);

            if winner == self.player1.read().name {
                p1_wins += 1;
            } else if winner == self.player2.read().name {
                p2_wins += 1;
            }

            // Alterna bottone
            // (per semplicità non implementato - sempre P1 button)
        }

        let final_stack_p1 = self.player1.read().stack;
        let final_stack_p2 = self.player2.read().stack;

        let p1_profit = final_stack_p1 - start_stack_p1;
        let p2_profit = final_stack_p2 - start_stack_p2;

        let hands_f32 = num_hands as f32;

        GameResult {
            total_hands: num_hands,
            player1_wins: p1_wins,
            player2_wins: p2_wins,
            player1_stack: final_stack_p1,
            player2_stack: final_stack_p2,
            player1_bb_per_100: (p1_profit / hands_f32) * 100.0,
            player2_bb_per_100: (p2_profit / hands_f32) * 100.0,
        }
    }

    /// Gioca una singola mano
    fn play_hand(&mut self, hand_number: usize) -> String {
        let mut rng = thread_rng();

        // Deal cards
        let mut deck = Card::all_cards();
        deck.shuffle(&mut rng);

        let p1_hand = Hand::new(vec![deck[0], deck[1]]);
        let p2_hand = Hand::new(vec![deck[2], deck[3]]);

        self.player1.write().set_hand(p1_hand.clone());
        self.player2.write().set_hand(p2_hand.clone());

        // Post blinds
        let mut pot = 0.0;
        pot += self.player1.write().remove_chips(self.small_blind);
        pot += self.player2.write().remove_chips(self.big_blind);

        let mut actions = Vec::new();
        let mut board = Vec::new();

        // Player 1 (Button/SB) acts first
        let p1_action = {
            let p1 = self.player1.read();
            p1.decide_action("BTN", pot, self.big_blind - self.small_blind, &mut rng)
        };

        let p1_name = self.player1.read().name.clone();
        let p2_name = self.player2.read().name.clone();

        let winner = match p1_action {
            PlayerAction::Fold => {
                // P1 folds, P2 wins
                let amount = 0.0;
                let p1_stack = self.player1.read().stack;
                actions.push(ActionLog {
                    player: p1_name.clone(),
                    action: "Fold".to_string(),
                    amount,
                    stack_after: p1_stack,
                });

                self.player2.write().add_chips(pot);
                p2_name.clone()
            }
            PlayerAction::Push(amount) => {
                // P1 pushes
                let pushed = self.player1.write().remove_chips(amount);
                pot += pushed;

                actions.push(ActionLog {
                    player: p1_name.clone(),
                    action: "Push".to_string(),
                    amount: pushed,
                    stack_after: self.player1.read().stack,
                });

                // P2 decides
                let to_call = pushed - (self.big_blind - self.small_blind);
                let p2_action = {
                    let p2 = self.player2.read();
                    p2.decide_action("BB", pot, to_call, &mut rng)
                };

                match p2_action {
                    PlayerAction::Fold => {
                        actions.push(ActionLog {
                            player: p2_name.clone(),
                            action: "Fold".to_string(),
                            amount: 0.0,
                            stack_after: self.player2.read().stack,
                        });

                        self.player1.write().add_chips(pot);
                        p1_name.clone()
                    }
                    PlayerAction::Call(amount) => {
                        let called = self.player2.write().remove_chips(amount);
                        pot += called;

                        actions.push(ActionLog {
                            player: p2_name.clone(),
                            action: "Call".to_string(),
                            amount: called,
                            stack_after: self.player2.read().stack,
                        });

                        // Showdown!
                        let winner = self.determine_winner(&p1_hand, &p2_hand, &mut deck, &mut board);

                        if winner == p1_name {
                            self.player1.write().add_chips(pot);
                        } else {
                            self.player2.write().add_chips(pot);
                        }

                        winner
                    }
                    _ => p1_name.clone(), // Shouldn't happen
                }
            }
            _ => {
                // Call non dovrebbe succedere per BTN preflop push/fold
                p2_name.clone()
            }
        };

        // Log hand history
        let history = HandHistory {
            hand_number,
            player1_hand: p1_hand.to_string(),
            player2_hand: p2_hand.to_string(),
            actions,
            winner: winner.clone(),
            pot_size: pot,
            board: board.iter().map(|c| c.to_string()).collect(),
            timestamp: format!("{:?}", Instant::now()),
        };

        self.hand_history.write().push(history);

        winner
    }

    fn determine_winner(&self, hand1: &Hand, hand2: &Hand, deck: &mut [Card], board: &mut Vec<Card>) -> String {
        // Deal 5 community cards
        *board = deck.iter().skip(4).take(5).copied().collect();

        let mut full_hand1 = hand1.cards.clone();
        full_hand1.extend_from_slice(board);

        let mut full_hand2 = hand2.cards.clone();
        full_hand2.extend_from_slice(board);

        let full_h1 = Hand::new(full_hand1);
        let full_h2 = Hand::new(full_hand2);

        let comparison = self.evaluator.compare(&full_h1, &full_h2);

        if comparison > 0 {
            self.player1.read().name.clone()
        } else if comparison < 0 {
            self.player2.read().name.clone()
        } else {
            // Split pot
            self.player1.read().name.clone()
        }
    }

    pub fn get_hand_history(&self) -> Vec<HandHistory> {
        self.hand_history.read().clone()
    }

    pub fn get_recent_hands(&self, n: usize) -> Vec<HandHistory> {
        let history = self.hand_history.read();
        let start = if history.len() > n {
            history.len() - n
        } else {
            0
        };
        history[start..].to_vec()
    }

    pub fn print_results(&self, result: &GameResult) {
        println!("\n=== Game Results ===");
        println!("Total hands: {}", result.total_hands);
        println!(
            "{}: {} wins ({:.1}%)",
            self.player1.read().name,
            result.player1_wins,
            (result.player1_wins as f32 / result.total_hands as f32) * 100.0
        );
        println!(
            "{}: {} wins ({:.1}%)",
            self.player2.read().name,
            result.player2_wins,
            (result.player2_wins as f32 / result.total_hands as f32) * 100.0
        );
        println!("\nStacks:");
        println!("  {}: {:.1}bb ({:+.2} bb/100)",
            self.player1.read().name,
            result.player1_stack,
            result.player1_bb_per_100
        );
        println!("  {}: {:.1}bb ({:+.2} bb/100)",
            self.player2.read().name,
            result.player2_stack,
            result.player2_bb_per_100
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_simulation() {
        let p1 = Player::new_random("Alice".to_string(), 1000.0);
        let p2 = Player::new_random("Bob".to_string(), 1000.0);

        let mut game = GameSimulator::new(p1, p2, 0.5, 1.0);
        let result = game.simulate_hands(10);

        assert_eq!(result.total_hands, 10);
        println!("P1 wins: {}, P2 wins: {}", result.player1_wins, result.player2_wins);
    }
}
