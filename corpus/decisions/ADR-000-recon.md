# ADR-000: Repo Recon Findings (Resolved `[VERIFY]` Baseline)

- **Date**: 2026-12-10
- **Status**: Accepted (baseline `main@397eb23`, `v2.5.0`)
- **Author**: Sprint 2 Execution

## 1. Workspace Layout & Crate Inventory
- Root `Cargo.toml` (`version = "2.5.0"`, `edition = "2021"`, `resolver = "2"`):
  - Crates: `domain`, `storage`, `market-data`, `indicators`, `patterns`, `fundamentals`, `flow`, `strategy`, `backtest`, `risk`, `ml`, `retrieval`, `application`, `ffi` (+ `forecast` added in Sprint 2).
  - Desktop Rust host: `apps/desktop/src-tauri` (Tauri 2).
- Desktop Frontend (`apps/desktop/ui`, **not** `apps/desktop`):
  - React `^19.0.0`, TypeScript `^5.7.2`, Vite, Lightweight Charts `^5.0.0`, Vitest `^5.1.2`, ESLint `^9.18.0`, Playwright Core `^1.65.2`.
  - Commands: `npm --prefix apps/desktop/ui run {lint,typecheck,test,build}` and `npm --prefix apps/desktop/ui audit`.
- Mobile (`apps/mobile`):
  - `shared`: KMP shared state + Android UniFFI bindings (`market_plus_ffi.kt`).
  - `androidApp`: Jetpack Compose Material 3 (`compileSdk = 35`, `minSdk = 29`, `targetSdk = 35`, `versionCode = 250`, `versionName = "2.5.0"`).
  - Physical acceptance target: Samsung Galaxy S20 Ultra (`RRCN3008VYE`), no emulator.

## 2. Database Schema & Migrations
- SQLite WAL via `rusqlite = "0.41"` (`bundled`).
- Existing additive migrations in `migrations/`:
  - `0001_initial_schema.sql`: instruments, bars, fundamentals, broker_flow, signals, recommendations, alerts, audit.
  - `0002_fts5_evidence.sql`: FTS5 index over news/evidence.
  - `0003_immutable_signal_triggers.sql`: append-only SQLite triggers on `signals`.
  - `0004_recommendation_journal.sql`: recommendation journal & manual position log.
  - Sprint 2 adds `0005_quant_terminal_and_forecast.sql` (append-only `forecast_ledger` + triggers, `forecast_evaluations`, `backtest_runs`, `backtest_trials`, `workspace_layouts`).

## 3. Existing ML, Backtest & AI Baseline
- `crates/ml`: L2-regularized logistic next-bar classifier outputting `ModelCard` (Brier, LogLoss, Balanced Accuracy, PSI drift, calibration bins), rendered on Desktop & Android. Kept intact; Sprint 2 adds 7D/20D probabilistic quantile forecasting (`crates/forecast`) alongside it.
- `crates/backtest`: Causal `t -> t+1` open fills with IDX tick/lot helpers; extended in Sprint 2 for declarative TOML strategies, T+2 settlement, ARA/ARB limits, zero-volume rejection, sweeps, Deflated Sharpe, and `vectorbt` parity fixtures.
- `crates/retrieval`: Loopback Ollama client (`127.0.0.1:11434`), prompt-injection sanitizer, citation ID & number checker, offline abstention; extended in Sprint 2 for multi-role `FactBundle` analysts, `:cloud` tag filtering, and banned-phrase filtering.

## 4. Resolved `[VERIFY]` Items
- `[VERIFY]` Frontend framework & npm path -> React 19 + Vite in `apps/desktop/ui`.
- `[VERIFY]` Outbound host allowlist vs Indonesian ISP reachability -> Reconciled to retain `data-api.binance.vision`, `data-stream.binance.vision`, `api.gateio.ws`, `web.ksei.co.id`, `api.frankfurter.app`, `api.gold-api.com`, `api.alternative.me`, `cointelegraph.com`, `feeds.finance.yahoo.com` alongside Yahoo `query1`/`query2`/`fc`, Binance `api`/`stream`, `indodax.com`, `www.ecb.europa.eu`, and loopback Ollama `127.0.0.1:11434` / `localhost:11434`. Remote `:cloud` Ollama tags are filtered out.
- `[VERIFY]` Kotlin module style -> Single-activity Compose M3 (`MarketPlusMobileApp.kt`) + extracted sheets (`CommonComponents.kt`, `ConceptHelpSheet.kt`, `DrawToolsSheet.kt`, `SymbolSearchSheet.kt`, `InteractiveChartCanvas.kt`) + `MarketPlusState.kt`.
- `[VERIFY]` Local tools -> `python 3.12`, `uv`, `ruff`, `ollama` (local `gemma4:e2b`, `gemma4:e4b`, `qwen2.5-coder:3b`, `qwen3-4b-fleet`, `qwen3-8b-fleet`), `gh`, `adb` (`RRCN3008VYE`) installed; `cargo-deny`/`cargo-audit` not on PATH -> substituted with `deny.toml` + `scripts/check-allowlist-and-licenses.mjs` + SPDX SBOM.
