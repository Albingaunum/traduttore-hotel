use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use super::CFRNode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionType {
    Fold,
    Call,
    Push,
}

impl ActionType {
    pub fn all_actions() -> Vec<ActionType> {
        vec![ActionType::Fold, ActionType::Call, ActionType::Push]
    }

    pub fn to_string(&self) -> &str {
        match self {
            ActionType::Fold => "Fold",
            ActionType::Call => "Call",
            ActionType::Push => "Push",
        }
    }
}

/// Rappresenta una strategia completa (collezione di CFR nodes)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Strategy {
    pub nodes: HashMap<String, CFRNode>,
    pub name: String,
}

impl Strategy {
    pub fn new(name: String) -> Self {
        Strategy {
            nodes: HashMap::new(),
            name,
        }
    }

    /// Ottieni o crea un nodo per un info_set
    pub fn get_or_create_node(&mut self, info_set: String, num_actions: usize) -> &mut CFRNode {
        self.nodes
            .entry(info_set.clone())
            .or_insert_with(|| CFRNode::new(info_set, num_actions))
    }

    /// Ottieni la probabilità di ogni azione per un dato info_set
    pub fn get_action_probabilities(&self, info_set: &str) -> Option<Vec<f32>> {
        self.nodes.get(info_set).map(|node| node.get_average_strategy())
    }

    /// Scegli un'azione basandosi sulla strategia corrente
    pub fn sample_action(&self, info_set: &str, rng: &mut impl rand::Rng) -> Option<usize> {
        let probs = self.get_action_probabilities(info_set)?;

        let r: f32 = rng.gen();
        let mut cumulative = 0.0;

        for (i, &prob) in probs.iter().enumerate() {
            cumulative += prob;
            if r < cumulative {
                return Some(i);
            }
        }

        Some(probs.len() - 1)
    }

    /// Salva la strategia su file binario
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let bytes = bincode::serialize(&self).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
        })?;

        let mut file = File::create(path)?;
        file.write_all(&bytes)?;
        Ok(())
    }

    /// Carica la strategia da file binario
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let mut file = File::open(path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;

        bincode::deserialize(&bytes).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
        })
    }

    /// Ottieni statistiche sulla strategia
    pub fn get_stats(&self) -> StrategyStats {
        let total_nodes = self.nodes.len();
        let mut avg_push_freq = 0.0;
        let mut avg_fold_freq = 0.0;

        for node in self.nodes.values() {
            let avg_strat = node.get_average_strategy();
            if avg_strat.len() >= 3 {
                avg_fold_freq += avg_strat[0];
                avg_push_freq += avg_strat[2];
            }
        }

        if total_nodes > 0 {
            avg_push_freq /= total_nodes as f32;
            avg_fold_freq /= total_nodes as f32;
        }

        StrategyStats {
            total_nodes,
            avg_push_frequency: avg_push_freq,
            avg_fold_frequency: avg_fold_freq,
        }
    }

    /// Stampa la strategia in formato leggibile
    pub fn print_summary(&self, top_n: usize) {
        println!("\n=== Strategy: {} ===", self.name);
        println!("Total nodes: {}", self.nodes.len());

        let stats = self.get_stats();
        println!("Avg Push Frequency: {:.2}%", stats.avg_push_frequency * 100.0);
        println!("Avg Fold Frequency: {:.2}%", stats.avg_fold_frequency * 100.0);

        println!("\nTop {} info sets:", top_n);
        let mut sorted_nodes: Vec<_> = self.nodes.iter().collect();
        sorted_nodes.sort_by(|a, b| a.0.cmp(b.0));

        for (info_set, node) in sorted_nodes.iter().take(top_n) {
            let avg_strat = node.get_average_strategy();
            println!("  {}: Fold={:.2}% Call={:.2}% Push={:.2}%",
                info_set,
                avg_strat.get(0).unwrap_or(&0.0) * 100.0,
                avg_strat.get(1).unwrap_or(&0.0) * 100.0,
                avg_strat.get(2).unwrap_or(&0.0) * 100.0,
            );
        }
    }
}

#[derive(Debug, Clone)]
pub struct StrategyStats {
    pub total_nodes: usize,
    pub avg_push_frequency: f32,
    pub avg_fold_frequency: f32,
}

/// Strategia random per testing
pub fn create_random_strategy(name: String) -> Strategy {
    Strategy::new(name)
}

/// Strategia sempre fold
pub fn create_always_fold_strategy(name: String) -> Strategy {
    Strategy::new(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_creation() {
        let mut strategy = Strategy::new("test".to_string());
        let _node = strategy.get_or_create_node("AA_BTN_10bb".to_string(), 3);

        assert_eq!(strategy.nodes.len(), 1);
    }

    #[test]
    fn test_strategy_save_load() {
        let mut strategy = Strategy::new("test".to_string());
        strategy.get_or_create_node("test_node".to_string(), 3);

        let path = "/tmp/test_strategy.bin";
        strategy.save_to_file(path).unwrap();

        let loaded = Strategy::load_from_file(path).unwrap();
        assert_eq!(loaded.nodes.len(), strategy.nodes.len());
        assert_eq!(loaded.name, strategy.name);
    }
}
