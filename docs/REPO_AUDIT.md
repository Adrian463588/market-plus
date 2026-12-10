# Repository Brownfield Audit — Sprint 2 (`v2.6.0` -> `feat/sprint-02-quant-research`)

- **Audit Date:** 2026-12-10
- **Baseline Branch / Tag:** `main@0e832af` (`v2.6.0`), continued on `feat/sprint-02-quant-research`
- **Target Platforms:** Windows Desktop (Tauri 2 + React 18 + Vite + Lightweight Charts), Android (KMP + Jetpack Compose + UniFFI `arm64-v8a` / `x86_64`), Shared Core (15-crate Rust workspace).

## 1. Crate & Module Inventory

| Layer / Crate | Role | Key Sprint 2 Deliverables |
|---|---|---|
| `crates/domain` | Canonical types, IDs, calendars, market rules | `idx_calendar.rs` (`IDX_BEI_WIB_2026_V1`, `CRYPTO_24X7_UTC_V1`, `FX_WEEKDAY_UTC_V1`), `market_rules.rs` |
| `crates/storage` | Forward-only SQLite WAL (`0001..0005`), FTS5, audit | `0002_fts5_evidence.sql`, `0004_recommendation_journal.sql`, `0005_quant_terminal_and_forecast.sql`, `quant_store.rs` |
| `crates/market-data` | Allowlisted real HTTP/WS adapters & quality gates | `allowlist.rs`, `tet.rs`, `quality.rs`, `yahoo.rs` breaker/TTL/split-jump, `crypto.rs` repair, `fx.rs` ECB check |
| `crates/fundamentals` | Accounting ratios, banking metrics, comps, DCF | `FORMULA_VERSION = "2.7.0"`, `available_ts`, `coverage_pct`, `missing_concepts`, balance-sheet reconciliation |
| `crates/indicators` & `crates/patterns` | Canonical technical math & causal patterns | Zero-repaint detection, golden cross-check parity `<= 1.59e-12` |
| `crates/strategy` | Versioned declarative configs (no UI eval) | `declarative.rs` (`sma-cross`, `rsi-mean-reversion`, `donchian-breakout`, `buy-and-hold`), causal signals |
| `crates/backtest` | Event-driven next-bar causal simulation | `quant.rs` (`T+2`, `ARA/ARB`, `zero-volume`, `ExperimentManifest`, `CostBreakdown`, `run_cost_sensitivity`, Deflated Sharpe, VectorBT parity `<= 0.1%`) |
| `crates/forecast` | 7D & 20D quantile forecast & walk-forward gate | Strict embargo (`split + horizon`), `M0..M3`, block-bootstrap Promotion Gate, `MAE`/`RMSE`/`MASE`/`DirAcc`, `score_matured_entry_checked` |
| `crates/retrieval` | Loopback Ollama analysts, FTS5, sanitization | `ReadOnlyAnalystTool` allowlist, `validate_role_json`, banned-phrase filter, deterministic fallback |
| `crates/application` | Use-case facade, audit log, corpus & export | `quant_ops.rs` (`search_research_corpus`, `export_research_memo_markdown`, AI consensus audit trail) |
| `crates/ffi` | UniFFI bindings (`arm64-v8a` / `x86_64`) | Sync/async JSON bridges including quant forecasts & analysts |
| `apps/desktop` | Tauri 2 IPC + React Pastel Bento UI | `CommandBar`, `BentoGrid`, `ForecastCard`, `BacktestPanel`, `AiAnalystsPanel`, `ComparePanel` |
| `apps/mobile` | KMP + Compose UI (`versionCode 260`) | `QuantForecastSection.kt` + `ConceptHelpSheet.kt` |

## 2. Reconciled Discrepancies & External Blockers
- **Paper Trading Mode vs Recommendation-Only**: Existing codebase replaced standalone Paper Mode nav with immutable `recommendation_log` + `BacktestPanel` (`Historical Test`). Preserved recommendation-only boundary with zero live order routing.
- **Commercial IDX Broker API & FX Economic Calendar**: Remain honestly `BLOCKED` on commercial licensing / API keys; CSV/JSON authorized import path and `Unavailable` UI states remain active.
- **Physical S20 Ultra Keystore Signing**: Keystore credentials remain outside automated shells; CI/release APK stays unsigned unless locally signed with `apksigner` to protect user DB continuity.
