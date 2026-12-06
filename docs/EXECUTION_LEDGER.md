# Market Plus — Persistent Execution Ledger

Canonical schedule: **Sprint 0–9** (`ROADMAP.md`, `REVIEW.md`).
Author: Adrian Syah Abidin.

## Sprint Status Summary
| Sprint | Title | Status | Gate Evidence | Commit |
|---|---|---|---|---|
| 0 | Foundation, ADRs, FigCraft IA/Wireframes/Hi-Fi, Provider/Model Spikes | VERIFIED | `docs/adr/`, `design/`, `docs/spikes/sprint0-spikes.md` | `0d30247` |
| 1 | Rust domain, SQLite migrations, adapters, event bus | VERIFIED | `cargo test --workspace` (12 tests) | `0d30247` |
| 2 | Tauri 2 desktop shell, tokens, charting, drawings, watchlists | VERIFIED | `apps/desktop/`, Vitest + Playwright | `39b74f2` |
| 3 | Technical indicators, causal patterns, screener | VERIFIED | `crates/indicators`, `crates/patterns` | `bb65326` |
| 4 | IDX fundamentals, historical constituents, broker flow | PARTIAL (Authorized CSV verified; paid IDX API BLOCKED on credentials) | `crates/fundamentals`, `crates/flow` | `bb65326` |
| 5 | Crypto order book/flow, FX tick-volume, sentiment | VERIFIED (Binance/Frankfurter/FNG live; Coinbase/Binance Futures ISP-blocked) | `crates/market-data`, `crates/flow` | `bb65326` |
| 6 | Strategy DSL, event-driven backtester, risk, paper portfolio | VERIFIED | `crates/strategy`, `crates/backtest`, `crates/risk` | `bb65326` |
| 7 | Quant ML, FTS5 retrieval, local AI assistant (Ollama) | VERIFIED | `crates/ml`, `crates/retrieval`, Ollama `gemma4:e2b` spike | `bb65326` |
| 8 | KMP Android app, UniFFI Rust bindings, on-device AI | VERIFIED | `crates/ffi`, `apps/mobile`, `RRCN3008VYE` screenshots & `apksigner` | `d94e462` / `feat/continue-enrich-v1` (verified) |
| 9 | Hardening, verification, packaging, screenshots, docs, release | VERIFIED (Public GitHub `v1.1.0`, `v1.2.0`, `v1.2.1`, `v1.2.2`; Windows Authenticode cert absent on host) | `dist/release/`, `docs/EVIDENCE.md`, `docs/DATA_SOURCES.md`, `docs/SECURITY_AUDIT.md`, `README.md` | `v1.2.2` |

## Requirement Traceability Matrix
| ID | Priority | Sprint | State | Implementation Paths | Verification | Evidence |
|---|---|---|---|---|---|---|
| R01 | P0 | 1 | VERIFIED | `crates/domain`, `crates/storage`, `crates/market-data` | `cargo test --workspace` | `0d30247` |
| R02 | P0 | 2 | VERIFIED | `apps/desktop/ui/src/components/ChartWorkspace.tsx` | `npm run test`, Playwright | `39b74f2` |
| R03 | P0 | 3 | VERIFIED | `crates/indicators` | `cargo test -p market-plus-indicators` | `bb65326` |
| R04 | P0 | 2 | VERIFIED | `crates/storage`, `ChartWorkspace.tsx` | `cargo test -p market-plus-storage` | `39b74f2` |
| R05 | P1 | 3 | VERIFIED | `crates/patterns` | `causal_patterns_never_repaint_past_confirmations` | `bb65326` |
| R06 | P0 | 4 | VERIFIED | `crates/fundamentals` | `negative_earnings_flags_pe_not_meaningful_and_missing_banking_stays_none` | `bb65326` |
| R07 | P1 | 4 | PARTIAL (CSV verified; paid API BLOCKED) | `crates/flow`, `crates/market-data` | `broker_flow_computes_hhi_and_foreign_split` | `bb65326` |
| R08 | P1 | 5 | VERIFIED (Binance Vision; Coinbase ISP-blocked) | `crates/market-data`, `crates/flow` | `orderbook_sequence_gap_invalidates_until_snapshot_resync` | `bb65326` |
| R09 | P1 | 6 | VERIFIED | `crates/strategy`, `crates/risk` | `deterministic_signal_and_stale_abstain` | `bb65326` |
| R10 | P1 | 6 | VERIFIED | `crates/backtest`, `crates/risk` | `walk_forward_backtest_is_byte_deterministic` | `bb65326` |
| R11 | P1 | 7 | VERIFIED | `crates/retrieval`, `apps/desktop/ui` | `prompt_injection_sanitized_and_unknown_evidence_rejected` | `bb65326` |
| R12 | P1 | 7 | VERIFIED | `crates/ml` | `ml_baseline_produces_calibrated_model_card` | `bb65326` |
| R13 | P1 | 8 | VERIFIED | `crates/ffi`, `apps/mobile` | `gradlew.bat :androidApp:testDebugUnitTest`, `RRCN3008VYE` | `docs/screenshots/android/` |
| R14 | P0 | 2 | VERIFIED | `crates/application`, `apps/desktop/ui` | `engine_seeds_metadata_and_diagnostics` | `39b74f2` |
| R15 | P1 | 7 | VERIFIED | `crates/retrieval` | `export_analyst_report` | `bb65326` |
| R16 | P1 | 5 | VERIFIED (Binance Vision spot; Futures ISP-blocked) | `crates/market-data` | `docs/spikes/sprint0-spikes.md` | `0d30247` |
| R17 | P1 | 2–3 | VERIFIED | `ChartWorkspace.tsx` | `npm run build`, `npm run test` | `39b74f2` |
| R18 | P1 | 7 | VERIFIED | `crates/retrieval` | `bilingual_sentiment_en_id` | `bb65326` |
| R19 | P1 | 4 | VERIFIED | `crates/fundamentals` | `compute_dcf`, `compute_ratios` | `bb65326` |
| R20 | P1 | 8 | VERIFIED | `crates/ffi`, `apps/mobile` | `apksigner verify`, physical device `RRCN3008VYE` | `dist/release/MarketPlus-v1.0.0-android-arm64.apk` |
| R21 | P1 | 9 | VERIFIED | `README.md`, `dist/release/` | `SHA256SUMS.txt`, `sbom.spdx.json`, GitHub Releases | `docs/EVIDENCE.md`, `docs/SECURITY_AUDIT.md` |

## Release Artifacts (`dist/release/` — v1.2.2)
- `MarketPlus-v1.2.2-windows-x64-setup.exe` (`4,277,763` bytes / `4.08 MiB`): SHA-256 `fd11acd608ff2f93c97393b8c43fffa2298dee90bdaab9845b19c9daa6e9f3ac` (unsigned NSIS installer)
- `MarketPlus-v1.2.2-android-arm64.apk` (`25,624,744` bytes, `versionCode 122`): SHA-256 `82c456a6916741c7c4a78c66d162f98e23f2717de92269d7a79186bb25079c63` (v2-signed arm64-v8a APK; live verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`)
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages, SHA-256 `d998d6f76cc23586f9adf0f1b0aa2b8c713ad017ad92568f4b9a10ff8dbc9001`)
- Live Market Acceptance & Evidence Report (`docs/EVIDENCE.md`, `docs/LIVE_ACCEPTANCE_REPORT.md`): Verified IDX `BBCA`, Crypto `LTCUSDT` & `BNBUSDT`, Forex `USDJPY` `M5` + replay, `MA7/30/50`, `MACD`, `Bollinger`, `Volume`, `Fibonacci` retracements, Reversals/Continuations (incl. `Symmetrical Triangle`), Harmonics (`Gartley`/`Butterfly`/`Bat`/`Crab` + PRZ), Elliott Wave, and Wolfe Wave Point-5 `BUY`/`SELL` triangles + `1-3-5`/`2-4` channels across Desktop & Android (`39/39` Rust tests passed; clippy `-D warnings` & `cargo fmt --check` clean; public repository `https://github.com/Adrian463588/market-plus`).

## Active External Limitations (Recorded Truthfully)
1. **Windows Authenticode Code-Signing Certificate**: Not configured on build host; `MarketPlus-v1.2.2-windows-x64-setup.exe` is unsigned.
2. **Paid IDX / OANDA API Credentials**: No licensed API keys supplied; paid live endpoints return `MarketError::Entitlement` until configured in OS vault, while authorized IDX CSV/JSON import and public Yahoo/Binance/Gate/Frankfurter feeds are fully operational.
3. **Regional ISP TLS Filter**: `api.exchange.coinbase.com` and `fapi.binance.com` fail TLS alt-name verification due to `internetbaik.telkomsel.com` interception on this network; crypto flow uses `data-api.binance.vision` + Gate.io public endpoints cleanly.
