# Changelog

All notable changes to Market Plus are documented in this file using Semantic Versioning.

## [1.0.0] - 2026-12-06
### Added
- **Rust Quantitative Core (`crates/*`)**: Canonical `InstrumentId` keying, `rust_decimal` monetary accounting, SQLite WAL migrations with point-in-time `as_of` revisions and FTS5 retrieval (`crates/storage`), bounded Tokio `EventBus`, order-book sequence-gap resync, Binance/Frankfurter/CoinGecko/RSS/Fear&Greed adapters, and OS vault + authorized IDX CSV/JSON importers (`crates/market-data`).
- **Indicators & Causal Patterns (`crates/indicators`, `crates/patterns`)**: SMA, EMA, WMA, RSI (Wilder), MACD, Stochastic, ROC, Bollinger Bands, ATR, Keltner Channel, OBV, Session VWAP, Volume Profile, ADX, Ichimoku, Classic/Fibonacci/Camarilla pivots, safe custom expression evaluator, zero-repainting swing pivots, S/R clustering, and multi-timeframe screener.
- **IDX Fundamentals & Flow (`crates/fundamentals`, `crates/flow`)**: Sector-aware financial ratios (with banking NIM/NPL/CAR and explicit non-meaningful negative PE handling), accounting reconciliation, DCF sensitivity grid, peer rating, historical LQ45/KOMPAS100 membership, and IDX broker-flow accumulation proxies with non-attribution disclaimer.
- **Strategy, Backtest & Simulated Paper Trading (`crates/strategy`, `crates/backtest`, `crates/risk`)**: Versioned deterministic rule engine, walk-forward IS/OOS backtester with embargo, IDX 100-share lot & BEI tick rules, fees/slippage, double-entry ledger, and `SIMULATED` kill switch.
- **Quantitative ML & Grounded Local AI (`crates/ml`, `crates/retrieval`)**: L2 logistic regression baseline with purge/embargo split, Brier calibration, PSI drift, Model Card, Ollama (`gemma4:e2b`) structured JSON integration, prompt-injection sanitization, citation verification, abstention enforcement, and Markdown/HTML/CSV report export.
- **Windows Tauri 2 Desktop (`apps/desktop`)**: Strict-CSP workstation with pastel Bento Grid + dense TradingView Lightweight Charts canvas, anchored persistent drawings, bar replay, PNG export, EN/ID i18n, Light/Dark themes, and keyboard navigation.
- **Android KMP + Jetpack Compose (`apps/mobile`, `crates/ffi`)**: UniFFI Kotlin bindings compiled for `arm64-v8a`, Material 3 touch candlestick chart, `SIMULATED` paper portfolio, AES-256-GCM encrypted workspace export/import, and on-device capability check.
