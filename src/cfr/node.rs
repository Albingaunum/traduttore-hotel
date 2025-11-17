use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CFRNode {
    pub info_set: String,
    pub regret_sum: Vec<f32>,
    pub strategy_sum: Vec<f32>,
    pub num_actions: usize,
}

impl CFRNode {
    pub fn new(info_set: String, num_actions: usize) -> Self {
        CFRNode {
            info_set,
            regret_sum: vec![0.0; num_actions],
            strategy_sum: vec![0.0; num_actions],
            num_actions,
        }
    }

    /// Ottieni la strategia corrente usando regret matching
    pub fn get_strategy(&mut self, realization_weight: f32) -> Vec<f32> {
        let mut strategy = vec![0.0; self.num_actions];
        let mut normalizing_sum = 0.0;

        // Calcola la somma dei regret positivi
        for i in 0..self.num_actions {
            strategy[i] = if self.regret_sum[i] > 0.0 {
                self.regret_sum[i]
            } else {
                0.0
            };
            normalizing_sum += strategy[i];
        }

        // Normalizza
        if normalizing_sum > 0.0 {
            for i in 0..self.num_actions {
                strategy[i] /= normalizing_sum;
            }
        } else {
            // Se non ci sono regret positivi, strategia uniforme
            for i in 0..self.num_actions {
                strategy[i] = 1.0 / self.num_actions as f32;
            }
        }

        // Accumula strategy_sum per average strategy
        for i in 0..self.num_actions {
            self.strategy_sum[i] += realization_weight * strategy[i];
        }

        strategy
    }

    /// Ottieni la strategia media (usata come output finale)
    pub fn get_average_strategy(&self) -> Vec<f32> {
        let mut avg_strategy = vec![0.0; self.num_actions];
        let normalizing_sum: f32 = self.strategy_sum.iter().sum();

        if normalizing_sum > 0.0 {
            for i in 0..self.num_actions {
                avg_strategy[i] = self.strategy_sum[i] / normalizing_sum;
            }
        } else {
            // Strategia uniforme di default
            for i in 0..self.num_actions {
                avg_strategy[i] = 1.0 / self.num_actions as f32;
            }
        }

        avg_strategy
    }

    /// Aggiorna i regret dopo aver giocato un'azione
    pub fn update_regrets(&mut self, action_utilities: &[f32], action_taken: usize) {
        let action_utility = action_utilities[action_taken];

        for i in 0..self.num_actions {
            let regret = action_utilities[i] - action_utility;
            self.regret_sum[i] += regret;
        }
    }

    /// Reset dei regret (usato in alcune varianti di CFR)
    pub fn reset_regrets(&mut self) {
        for i in 0..self.num_actions {
            if self.regret_sum[i] < 0.0 {
                self.regret_sum[i] = 0.0;
            }
        }
    }

    /// Serializza il nodo in bytes
    pub fn to_bytes(&self) -> Vec<u8> {
        bincode::serialize(self).unwrap_or_default()
    }

    /// Deserializza da bytes
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        bincode::deserialize(bytes).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uniform_strategy() {
        let mut node = CFRNode::new("test".to_string(), 3);
        let strategy = node.get_strategy(1.0);

        // Dovrebbe essere uniforme all'inizio
        assert!((strategy[0] - 1.0 / 3.0).abs() < 0.01);
        assert!((strategy[1] - 1.0 / 3.0).abs() < 0.01);
        assert!((strategy[2] - 1.0 / 3.0).abs() < 0.01);
    }

    #[test]
    fn test_regret_update() {
        let mut node = CFRNode::new("test".to_string(), 2);

        // Azione 0 ha utilità 10, azione 1 ha utilità 5
        // Abbiamo preso azione 1
        let action_utilities = vec![10.0, 5.0];
        node.update_regrets(&action_utilities, 1);

        // Regret per azione 0 dovrebbe essere 10-5 = 5
        assert_eq!(node.regret_sum[0], 5.0);
        // Regret per azione 1 dovrebbe essere 5-5 = 0
        assert_eq!(node.regret_sum[1], 0.0);
    }

    #[test]
    fn test_serialization() {
        let node = CFRNode::new("test".to_string(), 3);
        let bytes = node.to_bytes();
        let recovered = CFRNode::from_bytes(&bytes).unwrap();

        assert_eq!(node.info_set, recovered.info_set);
        assert_eq!(node.num_actions, recovered.num_actions);
    }
}
