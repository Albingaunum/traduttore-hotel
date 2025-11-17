# 🎮 Poker Solver - CFR Push/Fold Trainer

Un solver preflop competitivo basato su **Counterfactual Regret Minimization (CFR)** per situazioni push/fold nel poker Texas Hold'em.

## ✨ Features

- **CFR Training**: Implementazione completa di Vanilla CFR con regret matching
- **Bot System**: Sistema di bot configurabili che giocano tra loro
- **Real-time Visualization**: Dashboard web per vedere le mani in tempo reale
- **Equity Calculator**: Calcolo monte carlo dell'equity preflop
- **Hand Evaluator**: Valutazione completa delle mani poker
- **Strategy Persistence**: Salvataggio e caricamento strategie in formato binario
- **Performance Metrics**: Statistiche dettagliate su winrate, bb/100, e convergenza

## 🚀 Quick Start

### Compilazione

```bash
# Build in modalità release (ottimizzato)
cargo build --release

# Run con cargo
cargo run --release
```

### Utilizzo

Il programma offre 4 modalità:

```
1. Train CFR strategy          - Allena una nuova strategia CFR
2. Simulate bot battle         - Fa giocare bot tra loro
3. Train + Simulate + Web      - Demo completo con dashboard
4. Load strategy and simulate  - Carica strategia salvata e simula
5. Exit
```

### Esempio: Training + Simulazione + Dashboard

```bash
cargo run --release
# Seleziona opzione 3

# Il programma:
# 1. Allenerà una strategia CFR per 20k iterazioni
# 2. Creerà due bot (CFR_Bot vs Random_Bot)
# 3. Simulerà 1000 mani
# 4. Avvierà dashboard web su http://localhost:3000
```

## 📁 Struttura Progetto

```
poker-solver/
├── src/
│   ├── poker/          # Core poker (carte, valutazione, equity)
│   │   ├── hand.rs
│   │   ├── evaluator.rs
│   │   └── equity.rs
│   ├── cfr/            # Algoritmo CFR
│   │   ├── node.rs
│   │   ├── trainer.rs
│   │   └── strategy.rs
│   ├── bot/            # Bot e game simulator
│   │   ├── player.rs
│   │   └── game_simulator.rs
│   └── visualizer/     # Web server e API
│       └── web_server.rs
├── www/                # Frontend dashboard
│   ├── index.html
│   ├── style.css
│   └── app.js
├── tests/              # Integration tests
├── benches/            # Benchmarks
└── config.toml         # Configurazione
```

## 🧪 Testing

```bash
# Run test suite
cargo test

# Run test con output
cargo test -- --nocapture

# Run benchmarks
cargo bench
```

## 📊 Dashboard Web

Il dashboard web mostra in real-time:

- **Bot Performance**: Stack, winrate, numero di vittorie
- **Recent Hands**: Ultime mani giocate con azioni dettagliate
- **Win Rate Chart**: Grafico evoluzione winrate nel tempo
- **Strategy Heatmap**: (Coming soon) Visualizzazione push/fold matrix

Accedi a: `http://localhost:3000` quando il server è attivo.

## 🎯 Come Funziona il CFR

### Regret Matching

Ogni nodo CFR mantiene:
- `regret_sum`: Somma cumulativa dei regret per ogni azione
- `strategy_sum`: Somma cumulativa delle strategie (per average strategy)

Ad ogni iterazione:
1. Calcola strategia corrente usando regret positivi
2. Simula una mano seguendo la strategia
3. Aggiorna i regret basandosi sui risultati
4. La strategia converge verso Nash Equilibrium

### Push/Fold Model

Modello semplificato preflop:
- **BTN (Button)**: Può Fold o Push
- **BB (Big Blind)**: Può Fold o Call il push

Info set: `{hand}_{position}_{stack_size}`
Esempio: `AKs_BTN_10bb`

## 💾 Salvataggio Strategie

Le strategie vengono salvate in formato binario (usando `bincode`):

```rust
// Salvare
trainer.save_strategy("strategy_10bb.bin")?;

// Caricare
let strategy = Strategy::load_from_file("strategy_10bb.bin")?;
```

## 🔧 Configurazione

Modifica `config.toml` per personalizzare:

```toml
[cfr]
iterations = 100000    # Numero di iterazioni training

[simulation]
starting_stacks = [10.0, 10.0]
hands_to_simulate = 10000

[web]
port = 3000
update_interval_ms = 100
```

## 📈 Performance

Su un sistema moderno:
- **CFR Training**: ~500-1000 iterazioni/secondo
- **Equity Calculation**: ~100ms per 1000 simulazioni
- **Hand Simulation**: ~1000 mani/secondo

Ottimizzazioni implementate:
- Lookup tables per hand ranking
- f32 invece di f64 (risparmio memoria)
- Parallel processing ready (rayon)

## 🎓 Apprendimento

### Esempi di Output Attesi

```
🎮 Poker Solver v0.1.0
========================

[CFR] Training...
[CFR] Iteration 5000/20000 - Exploitability: 0.341
[CFR] Iteration 10000/20000 - Exploitability: 0.156
[CFR] Training complete!

[SIM] Starting bot battle...
[SIM] Results after 1000 hands:
  CFR_Bot: +124bb (12.4 bb/100)
  Random_Bot: -124bb (-12.4 bb/100)

[WEB] Dashboard running at http://localhost:3000
```

## 🚧 Roadmap

- [ ] CFR+ implementation (convergenza più veloce)
- [ ] Multi-threaded training con rayon
- [ ] Lookup table pre-calcolate per equity
- [ ] Strategy heatmap visualization
- [ ] Benchmark vs strategie Nash note
- [ ] Export strategie in formato standard
- [ ] Support per più stack sizes
- [ ] Ante e straddle support

## 📝 Note Tecniche

### Algoritmo CFR

Implementa **Vanilla CFR** base. Varianti future:
- **CFR+**: Regret positivi invece di reset
- **Linear CFR**: Peso lineare alle iterazioni recenti
- **Monte Carlo CFR**: Sampling per giochi grandi

### Equity Calculation

Usa **Monte Carlo simulation**:
- Simula N runout random (default: 100-1000)
- Valuta ogni hand sul board generato
- Conta vittorie/sconfitte/split

Per performance migliori, si potrebbero usare lookup table pre-calcolate.

## 🤝 Contributing

Contributi benvenuti! Aree di interesse:
- Ottimizzazioni performance
- Varianti CFR (CFR+, MCCFR)
- Visualizzazioni migliori
- Testing e validazione

## 📄 License

MIT License - Vedi LICENSE file per dettagli

## 🙏 Acknowledgments

- Algoritmo CFR: [Zinkevich et al., 2007](http://modelai.gettysburg.edu/2013/cfr/cfr.pdf)
- Poker hand evaluation: Algoritmi standard community

---

**Made with ❤️ by Feddy**

Per domande o supporto, apri una issue su GitHub!
