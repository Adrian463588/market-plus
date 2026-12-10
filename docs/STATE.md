# Market Plus — Phase 0 to Phase 5 state inventory (`v2.6.0` verified)

Updated after Sprint 2 Quant Research & Hardening (`feat/sprint-02-quant-research`, `2026-12-10`; base `v2.6.0` on `main@0e832af`).
Primary Android target device: **Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, Android API 33)** (currently running release-signed `v2.5.0`, `versionCode 250`).

## 1. Acceptance and feature classification

| ID | Scope | Sprint 2 (`v2.6.0`) status | Evidence / file locations | Remaining work / honest disclosure |
|---|---|---|---|---|
| **E1** | Data platform, TET trait, Yahoo breaker/TTL/split-jump, MarketRules, `DataQualityReport`, `0005` migration | **Completed** | `crates/domain/src/market_rules.rs`, `crates/market-data/src/{tet,allowlist,quality}.rs`, `migrations/0005_quant_terminal_and_forecast.sql`, `scripts/check-allowlist-and-licenses.mjs` (`0` violations, `560` crates `0` copyleft) | Commercial IDX Broker API (`ADR-007`) & FX calendar remain blocked without licensed keys |
| **E2 / E6.1** | Event-driven quant backtester (`T+2`, `ARA/ARB`, zero-vol rejection), 4 built-ins, sweeps/Deflated Sharpe, parity | **Completed** | `crates/strategy/src/declarative.rs`, `crates/backtest/src/quant.rs`, `crates/backtest/tests/quant_tests.rs`, `research/scripts/gen_parity_fixtures.py` (`<= 0.1%` parity, lookahead canary, `proptest` PASS) | None |
| **E3 / E6.2** | 7D/20D probabilistic quantile forecast (`M0`/`M1`/`M2`/`M3`), Promotion Gate, append-only `forecast_ledger` | **Completed** | `crates/forecast/`, `research/scripts/train_lgbm_quantile.py`, `corpus/experiments/EXP-001-forecast-7d-20d.md` | Optional `3.8` Kronos foundation sidecar deferred (`P2`) |
| **E5** | Loopback Ollama multi-role AI analysts (`Technical`, `News/Sentiment`, `Risk`, `Synthesizer`), faithfulness evals | **Completed** | `crates/retrieval/src/analysts.rs`, `crates/retrieval/tests/eval_analysts.rs` (`:cloud` filtered, 100% numeric validator, deterministic fallback) | None |
| **E4 (Desktop)** | `CommandBar` mnemonics, `BentoGrid`, `ForecastCard`, `ComparePanel`, `DisclaimerNote`, WCAG 2.2 AA, NSIS `v2.6.0` | **Completed** | `apps/desktop/ui/src/{utils/commandParser.ts,components/*}`, `scripts/check-contrast.mjs` (`>= 4.5:1`), `17/17` Vitest PASS, Playwright `Console errors: 0`, `MarketPlus-v2.6.0-windows-x64-setup.exe` installed & verified `1456x939` outside repo | Unsigned NSIS installer (commercial Authenticode cert absent on host) |
| **E4 (Android)** | UniFFI `arm64-v8a`/`x86_64`, `QuantForecastSection.kt` (`versionCode 260`) | **Completed (Unsigned Release APK)** | `:shared:testDebugUnitTest`, `:androidApp:testDebugUnitTest`, `:androidApp:lintDebug`, `:androidApp:lintVitalRelease`, `:androidApp:assembleRelease` (`BUILD SUCCESSFUL`), `MarketPlus-v2.6.0-android-arm64-unsigned.apk` (`37,338,522` B) | Release keystore passphrase omitted from automated shell env (`RRCN3008VYE` kept on user's release-signed `v2.5.0` DB without data loss); sign APK before sideloading |
| **E7** | OpenSpec archive, `blader/humanizer` docs, SPDX SBOM (`967` pkgs), `SHA256SUMS.txt` | **Completed** | `openspec/changes/archive/sprint-2-quant-terminal/`, `README.md`, `CHANGELOG.md`, `RELEASE_NOTES.md`, `dist/release/{sbom.spdx.json,SHA256SUMS.txt}` | None |

## 2. Preserved baseline behaviors (regression verified)

- Rust workspace compilation (`14` crates), `no-mock-guard.sh` enforcement, read-only API key rejection (`trade`/`withdraw`/`transfer`/`order`/`execute`), zero brokerage execution UI/FFI.
- SQLite `v1->v4` schema, `recommendation_log` immutability triggers, cross-timeframe drawing anchors, and symbol-isolated UI state (`selectedKey` / `activeReqSeqRef` / `symbolLoadJob`).
- Tauri `async fn start_crypto_stream` + `Handle::try_current()` guard and `uniffi.toml` Android bindings (`arm64-v8a`, `x86_64`) matching release signing cert `e30a28bda8a6b1eea850b3287c5ba7be4f8f5a75e096c8b0f84e719379aca75d`.
