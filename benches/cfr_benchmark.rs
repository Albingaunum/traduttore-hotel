use criterion::{black_box, criterion_group, criterion_main, Criterion};
use poker_solver::*;

fn benchmark_cfr_iteration(c: &mut Criterion) {
    let mut trainer = CFRTrainer::new("bench".to_string(), 10.0);

    c.bench_function("cfr_single_iteration", |b| {
        b.iter(|| {
            trainer.train(black_box(1));
        })
    });
}

fn benchmark_equity_calculation(c: &mut Criterion) {
    let calc = EquityCalculator::new();
    let hand1 = Hand::from_str("As Kd").unwrap();
    let hand2 = Hand::from_str("Qh Qc").unwrap();

    c.bench_function("equity_calc_1000_sims", |b| {
        b.iter(|| {
            calc.calculate_equity(
                black_box(&hand1),
                black_box(&hand2),
                black_box(1000)
            )
        })
    });
}

fn benchmark_hand_evaluation(c: &mut Criterion) {
    let evaluator = HandEvaluator::new();
    let cards = vec![
        Card::new(Rank::Ace, Suit::Spades),
        Card::new(Rank::King, Suit::Spades),
        Card::new(Rank::Queen, Suit::Hearts),
        Card::new(Rank::Jack, Suit::Diamonds),
        Card::new(Rank::Ten, Suit::Clubs),
    ];

    c.bench_function("hand_evaluation", |b| {
        b.iter(|| {
            evaluator.evaluate(black_box(&cards))
        })
    });
}

fn benchmark_game_simulation(c: &mut Criterion) {
    c.bench_function("simulate_100_hands", |b| {
        b.iter(|| {
            let p1 = Player::new_random("P1".to_string(), 1000.0);
            let p2 = Player::new_random("P2".to_string(), 1000.0);
            let mut game = GameSimulator::new(p1, p2, 0.5, 1.0);
            game.simulate_hands(black_box(100))
        })
    });
}

criterion_group!(
    benches,
    benchmark_cfr_iteration,
    benchmark_equity_calculation,
    benchmark_hand_evaluation,
    benchmark_game_simulation
);
criterion_main!(benches);
