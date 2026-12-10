# ADR-003: Reconciliation of v2.6.0 Baseline with Sprint 2 Quantitative Research Specification

- **Status:** Accepted
- **Date:** 2026-12-10
- **Context:** Market Plus v2.6.0 (`main@0e832af`) shipped foundational Sprint 2 capabilities (`MarketRuleProfile`, `QuantBacktest`, `M0..M3` 7D/20D quantile forecasts, CommandBar + BentoGrid UX, and loopback multi-role AI analysts). The `Market Plus Sprint 2` harness package plus `quant_trading_github_repository_reference.md` introduces tightened BSA/quant requirements: explicit market-calendar session progression for H7/H20, strict non-overlapping embargoed walk-forward evaluation, formal backtest `ExperimentManifest` + `CostBreakdown` + ledger conservation, formula versioning + missingness tracking on point-in-time fundamentals, SQLite FTS5 corpus search, Obsidian memo export, explicit read-only AI tool allowlists + audit logging, and WCAG 2.2 AA tabular accessibility.
- **Contradictions Resolved:**
  1. *Product Scope Boundary*: Root mission & v2.5/v2.6 keep zero real-money execution and replaced Paper Mode navigation with an immutable Recommendation Journal; Sprint 2 docs allow optional read-only/paper utilities. Resolution: Keep all UI navigation recommendation/research-only, preserve `BacktestPanel` (`Historical Test`), never introduce live order routing.
  2. *Prioritization*: IDX equities P0 -> Cryptocurrency P1 -> Forex P2 (secondary with explicit tick-volume & calendar caveats).
  3. *Storage*: Continue using SQLite + existing `evidence_fts` (`0002_fts5_evidence.sql`) + `0005_quant_terminal_and_forecast.sql` rather than introducing OpenSearch or destructive migrations.

## Reference Repository Evaluation (`quant_trading_github_repository_reference.md` / `referencesRepo.md`)

| Priority | Reference Repo | Category | Decision | Rationale & Boundary |
|---|---|---|---|---|
| P0 | [nichsedge/idx-bei](https://github.com/nichsedge/idx-bei) | IDX data & flow | **ADAPT / BENCHMARK** | Study IDX flow/session patterns; verify provider terms before live scraping; keep broker summary explicitly labeled statistical proxy only. |
| P0 | [NeaByteLab/IDX-API](https://github.com/NeaByteLab/IDX-API) | IDX SQLite sync | **BENCHMARK** | Reference SQLite normalization schema; reuse existing Rust `0001..0005` migrations. |
| P0 | [baguskto/saham-mcp](https://github.com/baguskto/saham-mcp) / [fzn0x/idx](https://github.com/fzn0x/idx) | IDX screener / MCP | **ADAPT (read-only)** | Adopt read-only research tool concepts (`SearchCorpus`, `ReadFilings`, `ComputeMetrics`); never expose shell/order tools. |
| P1 | [OpenBB-finance/OpenBB](https://github.com/OpenBB-finance/OpenBB) | Terminal architecture | **ADAPT** | Unified workspace widgets, source provenance badges, and export workflows without GPL/paid runtime coupling. |
| P1 | [nautechsystems/nautilus_trader](https://github.com/nautechsystems/nautilus_trader) | Event-driven engine | **ADAPT** | Strict chronological causal ordering, next-bar fills, fees/slippage/spread accounting, ledger conservation (`v2.6.0` ADR-001). |
| P1 | [polakowo/vectorbt](https://github.com/polakowo/vectorbt) | Backtest oracle | **BENCHMARK** | Golden numerical parity fixture (`vectorbt_parity.json`, `<= 0.1%` tolerance) in test suite only. |
| P1 | [TauricResearch/TradingAgents](https://github.com/TauricResearch/TradingAgents) / [virattt/ai-hedge-fund](https://github.com/virattt/ai-hedge-fund) | Multi-role analysts | **ADAPT** | Technical/News/Risk/Synthesizer roles bound strictly to loopback Ollama + verified `FactBundle` IDs (`crates/retrieval/src/analysts.rs`). |
| P1 | [microsoft/qlib](https://github.com/microsoft/qlib) | Quant ML pipeline | **ADAPT (offline worker)** | Walk-forward purged/embargoed evaluation design + offline GBDT JSON export (`research/`). |
| P2 | [ccxt/ccxt](https://github.com/ccxt/ccxt) / [freqtrade/freqtrade](https://github.com/freqtrade/freqtrade) | Crypto workflow | **BENCHMARK** | Compare fee/slippage/orderbook semantics; keep Rust-native allowlisted `Binance`/`Indodax` adapters. |
| P2 | [greyblake/ta-rs](https://github.com/greyblake/ta-rs) / [TA-Lib/ta-lib](https://github.com/TA-Lib/ta-lib) | Indicators | **BENCHMARK** | Canonical indicators remain in `crates/indicators`. |
| P2 | [shiyu-coder/Kronos](https://github.com/shiyu-coder/Kronos) / [AI4Finance-Foundation/FinRL](https://github.com/AI4Finance-Foundation/FinRL) | RL / Foundation | **DEFER** | Deferred until M3 quantile baseline demonstrates consistent OOS edge and weights/license review passes. |

- **Consequences:** All additions extend existing Rust crates (`#[serde(default)]`) and React components with zero breaking changes to `v2.6.0` desktop/mobile IPC or SQLite schemas.
