use poker_solver::{CFRTrainer, GameSimulator, Player, Strategy, WebServer};
use std::io::{self, Write};

#[tokio::main]
async fn main() {
    println!("🎮 Poker Solver v0.1.0");
    println!("========================\n");

    loop {
        println!("\nSelect mode:");
        println!("1. Train CFR strategy");
        println!("2. Simulate bot battle");
        println!("3. Train + Simulate + Web dashboard");
        println!("4. Load strategy and simulate");
        println!("5. Exit");
        print!("\nChoice: ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => train_mode().await,
            "2" => simulate_mode().await,
            "3" => full_demo_mode().await,
            "4" => load_and_simulate_mode().await,
            "5" => {
                println!("\n👋 Goodbye!");
                break;
            }
            _ => println!("Invalid choice!"),
        }
    }
}

async fn train_mode() {
    println!("\n[CFR] Starting training...");

    print!("Enter stack size (BB): ");
    io::stdout().flush().unwrap();
    let mut stack_str = String::new();
    io::stdin().read_line(&mut stack_str).unwrap();
    let stack: f32 = stack_str.trim().parse().unwrap_or(10.0);

    print!("Enter number of iterations: ");
    io::stdout().flush().unwrap();
    let mut iter_str = String::new();
    io::stdin().read_line(&mut iter_str).unwrap();
    let iterations: usize = iter_str.trim().parse().unwrap_or(10000);

    let mut trainer = CFRTrainer::new(format!("CFR_{}bb", stack as u32), stack);

    trainer.train_with_callback(iterations, |iter, exploitability| {
        if iter % 5000 == 0 {
            println!("[CFR] Iteration {}/{} - Exploitability: {:.6}", iter, iterations, exploitability);
        }
    });

    println!("\n[CFR] Training complete!");

    let strategy = trainer.get_strategy();
    strategy.print_summary(10);

    print!("\nSave strategy? (y/n): ");
    io::stdout().flush().unwrap();
    let mut save_choice = String::new();
    io::stdin().read_line(&mut save_choice).unwrap();

    if save_choice.trim().eq_ignore_ascii_case("y") {
        let filename = format!("strategy_{}bb.bin", stack as u32);
        trainer.save_strategy(&filename).unwrap();
        println!("Strategy saved to {}", filename);
    }
}

async fn simulate_mode() {
    println!("\n[SIM] Starting bot battle...");

    let stack = 1000.0;
    let p1 = Player::new_random("Random_Bot".to_string(), stack);
    let p2 = Player::new_always_fold("Folder_Bot".to_string(), stack);

    let mut game = GameSimulator::new(p1, p2, 0.5, 1.0);

    print!("Number of hands to simulate: ");
    io::stdout().flush().unwrap();
    let mut hands_str = String::new();
    io::stdin().read_line(&mut hands_str).unwrap();
    let num_hands: usize = hands_str.trim().parse().unwrap_or(100);

    let result = game.simulate_hands(num_hands);
    game.print_results(&result);

    println!("\n[SIM] Recent hands:");
    for hand in game.get_recent_hands(5) {
        println!("  Hand #{}: {} vs {} - Winner: {} (Pot: {:.1}bb)",
            hand.hand_number,
            hand.player1_hand,
            hand.player2_hand,
            hand.winner,
            hand.pot_size
        );
    }
}

async fn full_demo_mode() {
    println!("\n🚀 Running full demo: Train → Simulate → Web Dashboard\n");

    // 1. Train CFR
    println!("[CFR] Training strategy for 10bb push/fold...");
    let mut trainer = CFRTrainer::new("CFR_10bb".to_string(), 10.0);

    trainer.train_with_callback(20000, |iter, exploitability| {
        if iter % 5000 == 0 {
            println!("[CFR] Iteration {}/20000 - Exploitability: {:.6}", iter, exploitability);
        }
    });

    println!("[CFR] Training complete!\n");

    let strategy = trainer.get_strategy();
    strategy.print_summary(5);

    // 2. Create bots and simulate
    println!("\n[SIM] Creating bots...");
    let p1 = Player::new_with_strategy("CFR_Bot".to_string(), 1000.0, strategy.clone());
    let p2 = Player::new_random("Random_Bot".to_string(), 1000.0);

    let mut game = GameSimulator::new(p1, p2, 0.5, 1.0);

    println!("[SIM] Simulating 1000 hands...");
    let result = game.simulate_hands(1000);
    game.print_results(&result);

    // 3. Start web server
    println!("\n[WEB] Starting web dashboard...");
    let mut web_server = WebServer::new();
    web_server.set_game(game);

    println!("[WEB] Dashboard will be available at http://localhost:3000");
    println!("[WEB] Press Ctrl+C to stop\n");

    web_server.start(3000).await;
}

async fn load_and_simulate_mode() {
    print!("Enter strategy file path: ");
    io::stdout().flush().unwrap();
    let mut path = String::new();
    io::stdin().read_line(&mut path).unwrap();
    let path = path.trim();

    match Strategy::load_from_file(path) {
        Ok(strategy) => {
            println!("✓ Strategy loaded successfully!");
            strategy.print_summary(10);

            let p1 = Player::new_with_strategy("CFR_Bot".to_string(), 1000.0, strategy);
            let p2 = Player::new_random("Random_Bot".to_string(), 1000.0);

            let mut game = GameSimulator::new(p1, p2, 0.5, 1.0);

            print!("\nNumber of hands to simulate: ");
            io::stdout().flush().unwrap();
            let mut hands_str = String::new();
            io::stdin().read_line(&mut hands_str).unwrap();
            let num_hands: usize = hands_str.trim().parse().unwrap_or(100);

            let result = game.simulate_hands(num_hands);
            game.print_results(&result);
        }
        Err(e) => {
            println!("✗ Failed to load strategy: {}", e);
        }
    }
}
