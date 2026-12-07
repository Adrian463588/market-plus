# Quantitative research, market flow, and local AI

For paired plain-language explanations and complete mathematical definitions of every formula summarized below, see [docs/CONCEPTS_AND_FORMULAS.md](docs/CONCEPTS_AND_FORMULAS.md).

## Technical indicators

`crates/indicators/src/lib.rs` computes SMA, EMA (`alpha = 2 / (n + 1)` seeded with `SMA(n)`), WMA, ALMA, KAMA, LSMA, ROC, Wilder-smoothed RSI (`0..=100` with explicit flat/zero-loss handling), MACD (`12/26/9`), Stochastic `%K` and `%D`, Bollinger Bands (`SMA20 ± 2 sigma` population standard deviation) with `%B` and squeeze analytics, ATR, Keltner Channel, OBV, ADX, Ichimoku, Supertrend, pivot points, Fibonacci retracements, volume profile, and UTC day-resetting session VWAP. Warm-up indices before sufficient history emit `None`. Indicators describe historical price and volume geometry and never guarantee future direction.

## Broker flow and market microstructure

- **IDX equity broker flow** (`crates/flow/src/lib.rs`): Calculates net broker rupiah value (`buy_value - sell_value`), HHI buy concentration, top-3 and top-5 cohort skew, and foreign flow share across imported CSV/JSON sessions. Broker codes aggregate many individual clients, so concentration proxies never prove beneficial ownership or coordinated intent. Live IDX Broker Summary API access stays blocked unless licensed credentials are supplied (`docs/adr/ADR-007-idx-broker-summary-source.md`).
- **Crypto spot and derivatives** (`crates/market-data/src/crypto.rs`, `crates/flow/src/lib.rs`): Computes order-book imbalance (`(bid_depth - ask_depth) / (bid_depth + ask_depth)`), spread in basis points, executed trade CVD (`is_buyer_maker` signed volume), and optional Gate.io perpetual open interest, funding, and long/short ratios (`Option<f64>`, rendered as `N/A` when unprovided).
- **Foreign exchange** (`crates/market-data/src/fx.rs`, `crates/market-data/src/yahoo.rs`): Combines Frankfurter / ECB daily closes, Yahoo Finance M5/D1 bars, and optional read-only Twelve Data intraday feeds. Public FX feeds report `VolumeKind::Unavailable` and `Spread N/A on public M5`.

## Strategy and walk-forward backtesting

`crates/backtest/src/lib.rs` runs strictly causal walk-forward simulations: signals evaluated on closed bar `t` enter at the open price of bar `t + 1`. History splits chronologically (`70%` in-sample, `5`-bar embargo, untouched out-of-sample test) and applies default costs (`15 bps` fees, `10 bps` slippage) alongside IDX tick/lot normalization. Reports include CAGR, annualized volatility, Sharpe (`risk_free_annual = 0.04`), Sortino, maximum drawdown, win rate, profit factor, buy-and-hold benchmark comparison, and block-bootstrap 95% Sharpe confidence intervals. Past walk-forward metrics never assure future returns.

## AI, statistical models, and abstention boundaries

- **Deterministic priority**: Deterministic indicator, risk, and flow rules (`crates/strategy`, `crates/risk`) generate all signals and entry/invalidation levels.
- **Statistical calibration** (`crates/ml/src/lib.rs`): Fits an advisory L2 logistic baseline with temporal purging and compares Brier score, log loss, balanced accuracy, and PSI drift against a naive baseline without driving automated trades.
- **Local language model** (`crates/retrieval/src/lib.rs`): Indexes RSS articles and evidence into SQLite FTS5, sanitizes prompt-injection attempts in untrusted feed text, and calls local Ollama (`http://127.0.0.1:11434`, configurable model such as `gemma4:e2b`) or checks Android on-device RAM via `OnDeviceInferenceAdapter`. Any missing evidence or ungrounded number forces `abstain: true`. No cloud LLM call happens without user setup.
