use poker_solver::*;
use poker_solver::poker::{Rank, Suit, HandType};
use poker_solver::bot::PlayerAction;

#[test]
fn test_full_workflow() {
    // Test 1: Create and train a CFR strategy
    let mut trainer = CFRTrainer::new("test_strategy".to_string(), 10.0);
    trainer.train(100); // Just 100 iterations for testing

    let strategy = trainer.get_strategy();
    assert!(!strategy.nodes.is_empty(), "Strategy should have nodes after training");

    // Test 2: Create players with strategy
    let p1 = Player::new_with_strategy("CFR_Bot".to_string(), 100.0, strategy.clone());
    let p2 = Player::new_random("Random_Bot".to_string(), 100.0);

    // Test 3: Simulate games
    let mut game = GameSimulator::new(p1, p2, 0.5, 1.0);
    let result = game.simulate_hands(10);

    assert_eq!(result.total_hands, 10, "Should have played 10 hands");
    assert!(
        result.player1_wins + result.player2_wins <= 10,
        "Total wins should not exceed total hands"
    );

    // Test 4: Check hand history
    let history = game.get_hand_history();
    assert_eq!(history.len(), 10, "Should have 10 hands in history");
}

#[test]
fn test_strategy_save_load() {
    let mut trainer = CFRTrainer::new("save_test".to_string(), 10.0);
    trainer.train(50);

    let path = "/tmp/test_strategy_save.bin";
    trainer.save_strategy(path).expect("Should save successfully");

    let loaded = Strategy::load_from_file(path).expect("Should load successfully");
    assert_eq!(loaded.name, "save_test");
    assert!(!loaded.nodes.is_empty());
}

#[test]
fn test_equity_calculator() {
    let calc = EquityCalculator::new();

    // AA vs KK - AA should win ~80%
    let aa = Hand::from_str("As Ad").unwrap();
    let kk = Hand::from_str("Ks Kd").unwrap();

    let (equity_aa, equity_kk, _) = calc.calculate_equity(&aa, &kk, 1000);

    assert!(equity_aa > 0.75, "AA should have >75% equity vs KK");
    assert!(equity_kk < 0.25, "KK should have <25% equity vs AA");
    assert!((equity_aa + equity_kk - 1.0).abs() < 0.01, "Equities should sum to ~1.0");
}

#[test]
fn test_hand_evaluation() {
    let evaluator = HandEvaluator::new();

    // Create a flush
    let flush_cards = vec![
        Card::new(Rank::Ace, Suit::Spades),
        Card::new(Rank::King, Suit::Spades),
        Card::new(Rank::Queen, Suit::Spades),
        Card::new(Rank::Jack, Suit::Spades),
        Card::new(Rank::Nine, Suit::Spades),
    ];

    let (hand_type, _) = evaluator.evaluate(&flush_cards);
    assert_eq!(hand_type, HandType::Flush);

    // Create a pair
    let pair_cards = vec![
        Card::new(Rank::Ace, Suit::Spades),
        Card::new(Rank::Ace, Suit::Hearts),
        Card::new(Rank::King, Suit::Diamonds),
        Card::new(Rank::Queen, Suit::Clubs),
        Card::new(Rank::Jack, Suit::Spades),
    ];

    let (hand_type, _) = evaluator.evaluate(&pair_cards);
    assert_eq!(hand_type, HandType::Pair);
}

#[test]
fn test_cfr_regret_matching() {
    let mut node = CFRNode::new("test_node".to_string(), 3);

    // Initially should have uniform strategy
    let strategy = node.get_strategy(1.0);
    for prob in &strategy {
        assert!((prob - 1.0 / 3.0).abs() < 0.01, "Should be uniform initially");
    }

    // Update regrets - action 0 was best
    let action_utilities = vec![10.0, 5.0, 3.0];
    node.update_regrets(&action_utilities, 1); // We took action 1

    // Regret for action 0 should be 10-5 = 5
    assert_eq!(node.regret_sum[0], 5.0);
    // Regret for action 1 should be 5-5 = 0
    assert_eq!(node.regret_sum[1], 0.0);
    // Regret for action 2 should be 3-5 = -2
    assert_eq!(node.regret_sum[2], -2.0);
}

#[test]
fn test_player_behaviors() {
    let mut rng = rand::thread_rng();

    // Test always fold player
    let folder = Player::new_always_fold("Folder".to_string(), 100.0);
    let action = folder.decide_action("BTN", 10.0, 5.0, &mut rng);
    assert!(matches!(action, PlayerAction::Fold));

    // Test always call player
    let caller = Player::new_always_call("Caller".to_string(), 100.0);
    let action = caller.decide_action("BB", 10.0, 5.0, &mut rng);
    assert!(matches!(action, PlayerAction::Call(_)));
}

#[test]
fn test_preflop_notation() {
    let hand1 = Hand::from_str("As Ks").unwrap();
    assert_eq!(hand1.to_preflop_notation(), Some("AKs".to_string()));

    let hand2 = Hand::from_str("Ah Kd").unwrap();
    assert_eq!(hand2.to_preflop_notation(), Some("AKo".to_string()));

    let hand3 = Hand::from_str("Qh Qd").unwrap();
    assert_eq!(hand3.to_preflop_notation(), Some("QQ".to_string()));

    let hand4 = Hand::from_str("7s 2h").unwrap();
    assert_eq!(hand4.to_preflop_notation(), Some("72o".to_string()));
}
