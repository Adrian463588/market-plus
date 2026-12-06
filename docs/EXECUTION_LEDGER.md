# Market Plus — Persistent Execution Ledger

Canonical schedule: **Sprint 0–9** (`ROADMAP.md`, `REVIEW.md`).
Author: Adrian Syah Abidin.

## Sprint 10 — Native recovery and market research

Baseline `f330afe` / `v2.2.0`. The working tree contained one manual screenshot archive, checkpointed in `1f5045b`. The native UX brief and screenshots supplied the acceptance targets. The existing chart, search, watchlist, journal, and drawing implementation determined where to extend the app.

The follow-up reproduced the Windows blank screen by selecting EUR/USD and opening Markets. The deployed WebView2 bundle raised `TypeError: Cannot read properties of undefined (reading 'wib_date')`. The native command returns a flat calendar record, and the desktop view now renders that contract. The regression test uses the exact wire shape. The follow-up also verified case-insensitive INCO and ANTM, SHIBA through Indodax with 20 daily bars, EUR/USD and a Gold API spot quote for GOLDUSD. Use the live catalog tests in `crates/application/tests/e2e_journeys.rs` to recheck the current universe.

| Acceptance | Status | Evidence or remaining work |
|---|---|---|
| T01 Windows launch | Partial | Published `v2.2.0` NSIS hash matched the release. Silent install returned 0 and the installed WebView2 window responded when launched from outside the repository. Existing SQLite data was present. The reported startup failure did not reproduce. |
| T02 Android lifecycle | Partial | Physical Samsung API 33 presented the existing `v2.2.0` activity. The candidate debug signer differs from the certificate on the published APK. A same-signature upgrade requires the original signing key. |
| T03 Installed icons | Implemented | FigCraft source [app-icon.figcraft](../design/figcraft/app-icon.figcraft) and [1024px export](../design/exports/app-icon.png). Windows ICO contains 16, 24, 32, 48, 64 and 256 px. Android includes adaptive, round, monochrome, density and splash resources. |
| T04 Provider catalog and symbol switch | Partial | The live searches verified INCO, ANTM, SHIBA, EUR/USD and GOLDUSD. The catalog test exercises KSEI, Binance and Indodax. Full parity with every requested marketplace and broker remains open. |
| T05 Streaming | Pending | Established provider adapters and runtime quote refresh remain available. Subscription, reconnect and gap recovery acceptance for the visible chart remains open. |
| T06 Drawing and restart | Partial | Existing persistence and regression tests still apply. Full mouse and touch matrix across all drawing tools remains open. |
| T07 Equity research | Partial | IDX history verified. Desktop screener uses observed cached bars. Live broker-level data requires a licensed entitlement. Fundamental values need independent filing reconciliation. |
| T08 Crypto flow | Partial | Spot candle history verified and existing flow components preserved. Venue-level independent CVD and depth reconciliation remains open. |
| T09 Technical and causal analysis | Partial | Existing indicator and causal pattern tests cover the engine. Candidate adds a closed-bar, same-provider relative volume calculation. |
| T10 Model, news and AI | Partial | Real BBCA and SOLUSDT model evaluation recorded below. News provenance and comprehensive offline AI flow remain open. |
| T11 FX | Partial | AUD/JPY and EUR/USD historical candles came from Yahoo Finance. Real-time spread and economic calendar remain entitlement-gated. |
| T12 UX and accessibility | Partial | [FigCraft desktop screener](../design/figcraft/screener.figcraft) uses the existing tokens. Android adaptive layouts, TalkBack and full font-scale checks remain open. |
| T13 Recovery and regression | Partial | The repository's migration, drawing, journal, indicator, provider parser, and AI grounding tests cover prior implementations. Extended soak and native offline/expired-key coverage remain open. |
| T14 Release | Open | Candidate version `2.3.0` / Android `versionCode 230`. Publish after the native and signing requirements are satisfied. |

### Baseline failures and warnings

- `./gradlew.bat lintDebug` identified three API 33 calls in generated UniFFI code at minSdk 29. Android-specific generation plus its annotation dependency resolved the errors.
- `ktlintCheck` did not exist. The project uses Android Lint. No Detekt task is configured.
- The baseline UI tests passed with React `act` warnings. Vite reported the existing 500 kB chunk warning.

### Real historical model evaluation

`cargo test -p market-plus-application --test e2e_journeys provider_catalog_history_and_model_report_use_real_observations -- --ignored --nocapture` used public provider histories on 6 December 2026. The target is positive next-bar direction, with 20 warm-up bars, a 70% chronological training split, training-only scaling, five purged bars, and a held-out test set. The dataset identifier hashes the instrument, row count, and last timestamp.

| Symbol and source | Train / test | Brier model / baseline | Log loss model / baseline | Balanced accuracy model / baseline |
|---|---:|---:|---:|---:|
| BBCA 1d · Yahoo Finance | 318 / 132 | 0.268142 / 0.254171 | 0.732733 / 0.701679 | 0.497585 / 0.500000 |
| SOLUSDT 1d · Binance Spot | 334 / 139 | 0.253157 / 0.250681 | 0.699498 / 0.694512 | 0.471739 / 0.500000 |

BBCA's 75 cases in the 0.2–0.4 bin averaged a prediction of 0.331 and an observed frequency of 0.480. All 139 SOLUSDT test cases fell in the 0.4–0.6 bin, with an average prediction of 0.473 and an observed frequency of 0.496. Production signals remain deterministic.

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
| 9 | Hardening, verification, packaging, screenshots, docs, release | VERIFIED (Public GitHub `v1.1.0`–`v1.2.3`; `v2.0.0-rc.1` real-data integrity prerelease; Windows Authenticode cert absent on host) | `dist/release/`, `docs/reality/REALITY_MATRIX.md`, `docs/EVIDENCE.md`, `README.md` | `v2.0.0-rc.1` |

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

## Release Artifacts (`dist/release/` — `v2.0.0-rc.1`)
- `MarketPlus-v2.0.0-rc.1-windows-x64-setup.exe` (`4,343,643` bytes / `4.14 MiB`): SHA-256 `1235a793697686ef848defcb00184e507a8d396464e80fddc6dd228663901067` (unsigned NSIS installer)
- `MarketPlus-v2.0.0-rc.1-android-arm64.apk` (`27,004,271` bytes, `versionCode 200`): SHA-256 `f4259a9a38cc75e0adaf98d043fad9ed2a9662d6abe39885c618d12c58f7bd52` (v2-signed arm64-v8a APK; live verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`)
- `SHA256SUMS.txt` (`340` bytes) & `sbom.spdx.json` (`160,649` bytes, `887` SPDX packages, SHA-256 `abed00d339e4121abba59c235bdff4a8c56de16427d54a2dec46036ab92ebfc7`)
- Reality Gate & Device Verification (`docs/reality/REALITY_MATRIX.md`, `docs/EVIDENCE.md`): Verified IDX `BBCA` & `TLKM`, Crypto `LTCUSDT`, `BNBUSDT`, `ETHUSDT`, Forex `USDJPY` `M5` & `EURUSD` `M5`, Recommendation Journal (`0004_recommendation_journal.sql`), independent Python cross-checks (`failures=0`), physical `RRCN3008VYE` screenshots & offline Wi-Fi-cut recovery (`ADB_FATAL_COUNT=0`), and 5-cycle live soak (`35/35` OK, `PARTIAL` for full overnight soak).

## Active External Limitations (Recorded Truthfully)
1. **Windows Authenticode Code-Signing Certificate**: Not configured on build host; `MarketPlus-v1.2.2-windows-x64-setup.exe` is unsigned.
2. **Paid IDX / OANDA API Credentials**: No licensed API keys supplied; paid live endpoints return `MarketError::Entitlement` until configured in OS vault, while authorized IDX CSV/JSON import and public Yahoo/Binance/Gate/Frankfurter feeds are fully operational.
3. **Regional ISP TLS Filter**: `api.exchange.coinbase.com` and `fapi.binance.com` fail TLS alt-name verification due to `internetbaik.telkomsel.com` interception on this network; crypto flow uses `data-api.binance.vision` + Gate.io public endpoints cleanly.
