use crate::cfr::Strategy;
use crate::poker::Hand;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PlayerAction {
    Fold,
    Call(f32),
    Push(f32),
}

impl fmt::Display for PlayerAction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PlayerAction::Fold => write!(f, "Fold"),
            PlayerAction::Call(amount) => write!(f, "Call {:.1}bb", amount),
            PlayerAction::Push(amount) => write!(f, "Push {:.1}bb", amount),
        }
    }
}

pub struct Player {
    pub name: String,
    pub stack: f32,
    pub hand: Option<Hand>,
    strategy: Option<Strategy>,
    behavior: PlayerBehavior,
}

#[derive(Clone, Debug)]
enum PlayerBehavior {
    CFRStrategy,
    Random,
    AlwaysFold,
    AlwaysCall,
}

impl Player {
    pub fn new_with_strategy(name: String, stack: f32, strategy: Strategy) -> Self {
        Player {
            name,
            stack,
            hand: None,
            strategy: Some(strategy),
            behavior: PlayerBehavior::CFRStrategy,
        }
    }

    pub fn new_random(name: String, stack: f32) -> Self {
        Player {
            name,
            stack,
            hand: None,
            strategy: None,
            behavior: PlayerBehavior::Random,
        }
    }

    pub fn new_always_fold(name: String, stack: f32) -> Self {
        Player {
            name,
            stack,
            hand: None,
            strategy: None,
            behavior: PlayerBehavior::AlwaysFold,
        }
    }

    pub fn new_always_call(name: String, stack: f32) -> Self {
        Player {
            name,
            stack,
            hand: None,
            strategy: None,
            behavior: PlayerBehavior::AlwaysCall,
        }
    }

    pub fn set_hand(&mut self, hand: Hand) {
        self.hand = Some(hand);
    }

    pub fn get_hand(&self) -> Option<&Hand> {
        self.hand.as_ref()
    }

    /// Decide un'azione basandosi sulla strategia
    pub fn decide_action(
        &self,
        position: &str,
        pot: f32,
        to_call: f32,
        rng: &mut impl Rng,
    ) -> PlayerAction {
        match self.behavior {
            PlayerBehavior::CFRStrategy => self.decide_with_strategy(position, pot, to_call, rng),
            PlayerBehavior::Random => self.decide_random(to_call, rng),
            PlayerBehavior::AlwaysFold => PlayerAction::Fold,
            PlayerBehavior::AlwaysCall => {
                if to_call > 0.0 && to_call <= self.stack {
                    PlayerAction::Call(to_call)
                } else {
                    PlayerAction::Fold
                }
            }
        }
    }

    fn decide_with_strategy(
        &self,
        position: &str,
        _pot: f32,
        to_call: f32,
        rng: &mut impl Rng,
    ) -> PlayerAction {
        if let (Some(strategy), Some(hand)) = (&self.strategy, &self.hand) {
            let info_set = format!(
                "{}_{}_{}bb",
                hand.to_preflop_notation().unwrap_or_default(),
                position,
                self.stack as u32
            );

            if let Some(action_idx) = strategy.sample_action(&info_set, rng) {
                return match action_idx {
                    0 => PlayerAction::Fold,
                    1 => {
                        if to_call > 0.0 {
                            PlayerAction::Call(to_call.min(self.stack))
                        } else {
                            PlayerAction::Fold
                        }
                    }
                    2 => PlayerAction::Push(self.stack),
                    _ => PlayerAction::Fold,
                };
            }
        }

        // Fallback a random
        self.decide_random(to_call, rng)
    }

    fn decide_random(&self, to_call: f32, rng: &mut impl Rng) -> PlayerAction {
        let r: f32 = rng.gen();

        if r < 0.33 {
            PlayerAction::Fold
        } else if r < 0.66 && to_call > 0.0 && to_call <= self.stack {
            PlayerAction::Call(to_call)
        } else {
            PlayerAction::Push(self.stack)
        }
    }

    pub fn add_chips(&mut self, amount: f32) {
        self.stack += amount;
    }

    pub fn remove_chips(&mut self, amount: f32) -> f32 {
        let removed = amount.min(self.stack);
        self.stack -= removed;
        removed
    }

    pub fn is_all_in(&self) -> bool {
        self.stack <= 0.0
    }

    /// Statistiche del giocatore
    pub fn get_stats(&self) -> PlayerStats {
        PlayerStats {
            name: self.name.clone(),
            stack: self.stack,
            behavior: format!("{:?}", self.behavior),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerStats {
    pub name: String,
    pub stack: f32,
    pub behavior: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poker::Hand;

    #[test]
    fn test_player_creation() {
        let player = Player::new_random("Test".to_string(), 100.0);
        assert_eq!(player.stack, 100.0);
        assert_eq!(player.name, "Test");
    }

    #[test]
    fn test_chip_management() {
        let mut player = Player::new_random("Test".to_string(), 100.0);
        player.add_chips(50.0);
        assert_eq!(player.stack, 150.0);

        let removed = player.remove_chips(75.0);
        assert_eq!(removed, 75.0);
        assert_eq!(player.stack, 75.0);
    }

    #[test]
    fn test_always_fold_player() {
        let player = Player::new_always_fold("Folder".to_string(), 100.0);
        let mut rng = rand::thread_rng();

        let action = player.decide_action("BTN", 10.0, 5.0, &mut rng);
        assert!(matches!(action, PlayerAction::Fold));
    }
}
