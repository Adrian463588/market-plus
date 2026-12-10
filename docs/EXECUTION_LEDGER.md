# Market Plus — Persistent Execution Ledger

Canonical schedule: **Sprint 0–9** (`ROADMAP.md`, `REVIEW.md`).
Author: Adrian Syah Abidin.

## Sprint 16 — Android Sprint 2 Parity Overhaul, Anti-Slop Polish & `v2.8.0` release

- **Branch**: `feat/sprint-02-quant-research`
- **SemVer**: `v2.8.0` (Android `versionCode 280`, `versionName "2.8.0"`, synced across Cargo/Tauri/NPM/Gradle/Core engine & formula versions).
- **Delivered**:
  - Added configured on-device backtest parameters (`run_quant_backtest_preset_with_limit`) and UniFFI exports (`runQuantBacktestConfiguredJson`, `getFundamentalsJson`, `getBrokerFlowJson`, `importAuthorizedFileJson`) in Rust core/FFI (`cargo fmt --all -- --check` & `cargo clippy --workspace --all-targets -- -D warnings` pass; `cargo test --workspace` `85` passed, `0` failed, `5` ignored).
  - Upgraded `InteractiveChartCanvas.kt` with `MA`, `RSI(14)` sub-pane (`70`/`30` bands + live pill), `Vol` toggles (`>= 48dp`), `(chartKey, interval, fitTrigger)` pan/zoom persistence across live ticks, and `"Latest →"` pill.
  - Upgraded Android Research with `IdxIntelligenceCard` (`P/E`, `P/B`, `ROE`, banking metrics, Broker Flow HHI proxy & authorized CSV/JSON import), configured `QuantBacktestSection` (lookback/fee/slippage, 7 normalized metrics, native Equity Curve canvas, expandable comma-formatted Trade Log), clickable Yahoo RSS `News & Sentiment` (`Bullish`/`Neutral`/`Bearish` proportional bar + drivers), `PullToRefreshBox`, single `Personal Exposure Summary` in `Journal`, and humanized copy (`MobileStrings.humanizeStrategyReason`, `-0.00` PF normalization).
  - Verified live on `codex_psikotes_api33` (`1080x2340`) across Markets (Crypto live + IDX delayed), Chart, BBCA & BTCUSDT Research, Fundamentals/Broker Flow, Backtest Equity/Trades, News & Sentiment, Journal, Settings, Dark mode, and `1.3x` font scaling (`0` FATAL/SIGABRT in `logcat`), refreshed 12 Android screenshots across `docs/assets/screenshots/android/`, `docs/screenshots/android/`, and `docs/ui-audit/after/`, and removed 3 obsolete PNGs.
  - Re-ran Desktop Vitest/Lint/TSC/Contrast/Playwright E2E, Windows NSIS build (`Market Plus_2.8.0_x64-setup.exe` `4,818,360` B), Android APK/AAB build (`BUILD SUCCESSFUL in 3m 19s`), and zero-mock/allowlist/license/secret guards.
- **External Blockers**: `MARKETPLUS_KEYSTORE_PATH` absent on host (keeps physical Galaxy S20 Ultra `RRCN3008VYE` untouched on release-signed `v2.5.0` without wiping app data); Windows Authenticode certificate; commercial IDX broker-summary HTTP API key.

## Sprint 13 — Documentation humanization, Vitest 5 remediation, modularization & `v2.5.0` release

Baseline `af32c40` (`main` after PR #7 / `v2.4.0`). Executed on branch `feat/sprint-13-humanize-harden` using project-pinned `blader/humanizer` (`v4.0.0`, `a32f24407364c74c812b43c15926d638bee1e072`) and physical **Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, `420` dpi)**.

| Acceptance | Status | Target / Evidence |
|---|---|---|
| Dependency & security remediation (`apps/desktop/ui`) | Verified | Upgraded `vitest` from `3.2.7` (`^3.0.4`) to `^5.1.2` without `--force`; `npm audit --omit=dev` and `npm audit` both report `0` vulnerabilities (resolved all 3 `@vitest/mocker`/`tinypool` advisories); `secret_scan.py` (`0` findings across `305` files & history); `no-mock-guard: PASS` |
| Architectural modularization & dual-level concept help | Verified | Split `crates/market-data/src/lib.rs` (4,162 LOC) into `events.rs`, `secrets.rs`, `crypto.rs`, `fx.rs`, `idx.rs`, `yahoo.rs`, `news.rs`, `indodax.rs`, `tests.rs`; extracted `ScreenerPanel.tsx`, `BacktestPanel.tsx`, `JournalPanel.tsx`, `SettingsPanel.tsx` + `ConceptHelpButton.tsx`/`conceptGlossary.ts` (Vitest `10/10`, Playwright `Console errors: 0`); extracted `CommonComponents.kt`, `DrawToolsSheet.kt`, `SymbolSearchSheet.kt` + `ConceptHelpSheet.kt` (`S20U_CONCEPT_SHEET_PASS` on `RRCN3008VYE`) |
| Documentation humanization & dual-level formulas | Verified | Pinned `.agents/skills/humanizer/{SKILL.md,LICENSE}`; created `docs/CONCEPTS_AND_FORMULAS.md` (14 Simple + Technical formulas & limits), `docs/USER_GUIDE.md`, `docs/TROUBLESHOOTING.md`; rewrote `README.md`, `ARCHITECTURE.md`, `DATABASE.md`, `QUANT_AI.md`, `SECURITY.md`, `CONTRIBUTING.md`, `ROADMAP.md` (`0` humanizer AI tells) |
| Windows `v2.5.0` build & outside-repo launch (`T01`) | Verified | `MarketPlus-v2.5.0-windows-x64-setup.exe` (`4,706,784` B, unsigned, SHA-256 `99d285f5bab784ec901bee937fe3cf750677ff7ed617d214263594d22d50b628`), silent `/S` `EXIT=0`, `$env:LOCALAPPDATA\Programs\Market Plus\market-plus-desktop.exe` (`VERSION=2.5.0`, `.lnk` `ICON=,0`), `$env:TEMP` dual launch (`RESPONDING=True`, `1456x939` `PrintWindow` live `BTCUSDT 46,508.66` capture), SQLite + WAL (`1,122,304` + `4,140,632` B) preserved |
| Physical S20 Ultra `v2.5.0` (`versionCode 250`) (`T02`/`T06`/`T12`/`T13`) | Verified | `MarketPlus-v2.5.0-android-arm64.apk` (`36,580,694` B, SHA-256 `5254d53149ca1f09f76cf9a29ac7ae30f87f8863696a28586259b58b33cf849a`, `apksigner` v2 `e30a28bda8...`), same-signature upgrade on `RRCN3008VYE`, `android-large-text.py` `PASS` (`1.0x`/`1.3x`/`2.0x`), `android-s20-ultra-acceptance.py` `PASS` (`COLD 214ms`, landscape `[116, 295, 2200, 890]`, drawings `3 -> 4 -> 4` + `0` bleed `BBCA`, Wi-Fi offline/recovery `PASS`, `ADB_FATAL_COUNT=0`) |
| Live T08, WS, Reality Gate, Benchmarks & `v2.5.0` Release (`T08`/`T14`) | Verified | Live `T08` (`300` trades, `50` L2 rows, seq `104747550176`, `cvd_abs_diff=0.0`, `imbalance_abs_diff=0.0`), live WS `4.35s`, `LIVE_REALITY_GATE=1` (`20/20`, `0` failures), `--release benchmark_suite` (`INDICATORS p50=35.799 p95=38.966`, `SQLITE_QUERY p50=26.807`, `BACKTEST_5Y p50=65.518`), `sbom.spdx.json` (`206,989` B, `966` packages, SHA-256 `8a4f317ec6d8eddbd460dc121d45bddcb2c83c7054d7a397f4984b22ceea2c47`), `SHA256SUMS.txt` (`292` B, SHA-256 `bb1c476361266b68e58420220c8d1673d7d61057e33c8f3d355734b81c35066a`) |

## Sprint 12 — Physical S20 Ultra acceptance, venue reconciliation & desktop polish (`v2.4.0`)

Baseline `3f777f2` (`main` after PR #6 / `v2.3.0`). Executed on branch `feat/sprint-12-s20u-hardening` using **Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, `420` dpi)** for all Android hardware gates.

| Acceptance | Status | Target / Evidence |
|---|---|---|
| T01 Windows launch & install | Verified | `MarketPlus-v2.4.0-windows-x64-setup.exe` (`4,695,622` bytes, SHA-256 `0f691a3442813a9ef9958385c0e3ea761aa91b74a970fecb9ceba36ae9599261`, unsigned); silent `/S` install (`VERSION=2.4.0`), Start Menu `.lnk` verified (`LNK_ICON=,0`), `$env:TEMP` dual launch (`EXITED=False`, `RESPONDING=True`), `PrintWindow` `1456x939` (`dist/sprint-12/evidence/windows-installed-v240.png`), SQLite WAL (`4,096` + `3,534,992` B) preserved |
| T02 / T03 / T06 / T12 S20 Ultra Native Lifecycle, Drawings, Icons & Accessibility | Verified | `MarketPlus-v2.4.0-android-arm64.apk` (`36,386,130` bytes, `versionCode 240`, SHA-256 `25527104e2791ffe5a80a697da40f81c97646d23dfcdc843ee2ac1ba7bb9e309`, `apksigner` v2 `e30a28bda8...`), same-signature upgrade on `RRCN3008VYE`, `android-large-text.py --allow-physical-device` (`PASS` `1.0x`/`1.3x`/`2.0x`), `android-s20-ultra-acceptance.py` (`COLD 291ms`, landscape chart `[116, 295, 2200, 890]`, `Draw` `skipPartiallyExpanded` + `Saved Drawings` `Hide`/`Show` + `2 -> 3 -> 3` persistence + `0` bleed on `BBCA`, `>= 48dp` & TalkBack semantics, Dark/Light toggle, `T03` Recents icon, `ADB_FATAL_COUNT=0`) |
| T07 / EQ-01..03 Screener & Sort | Verified (API BLOCKED) | Android `Markets` Sort (`Default`, `% Move`, `Price` with nulls last) + Desktop `Screener` Playwright flow; paid IDX Broker Summary remains `BLOCKED` (`ADR-007`) |
| T08 Live Crypto CVD & Depth Reconciliation | Verified | `reconciliation_and_recovery.rs::live_crypto_cvd_and_depth_reconcile_against_raw_venue_payload` (`binance_public` `BTCUSDT`: `300` trades, `50` L2 depth rows, `cvd_abs_diff=0.0`, `imbalance_abs_diff=0.0` -> `dist/sprint-12/evidence/t08_crypto_flow_reconciliation.json`) |
| T12 Desktop UI, Favicon, Chunking & Tests | Verified | Added `apps/desktop/ui/public/favicon.svg`, `manualChunks` in `vite.config.ts` (`0` chunk warnings), clean `act(...)` Vitest (`9/9`, `0` stderr warnings), Playwright `1440px`/`1366px`/`1024px` + `reduced-motion` (`Console errors: 0`) |
| T13 Recovery & Offline Integrity | Verified | `readonly_key_validation_and_rate_budget_recovery`, loopback HTTP `401` + closed-port offline preserving SQLite bars/drawings/journal, plus S20 Ultra Wi-Fi disable/refresh/enable recovery (`PASS`, `ADB_FATAL_COUNT=0`) |
| T14 Benchmarks, SBOM & `v2.4.0` Release | Verified | `benchmark_suite`, `LIVE_REALITY_GATE=1` (`20/20`, `0` failures), `live_binance_ws_receives_real_kline_tick` (`3.16s`), `sbom.spdx.json` (`211,041` B, `984` packages), `SHA256SUMS.txt` (`289` B), `secret_scan.py` (`0`), `no-mock-guard: PASS`, PR CI & GitHub Release `v2.4.0` |

## Sprint 11 — Streaming, news provenance, accessibility, and signed v2.3.0 release

Baseline `310a09d` (`main` after PR #5) plus manual checkpoint `b9425c9` (`MarketPlusMobileApp.kt` large-text navigation reflow, `crates/market-data/src/lib.rs` WebSocket kline close/origin test, `tests/e2e/android-large-text.py`).

| Acceptance | Status | Target / Evidence |
|---|---|---|
| T01 Windows launch & install | Verified | Rebuilt `MarketPlus-v2.3.0-windows-x64-setup.exe` (`4,697,064` bytes, SHA-256 `b5d76e202ac5199324c89559d76deb1ca4d7e2bb871f25b36b5c887cbb1106cf`, unsigned) after fixing `#[tauri::command] async fn start_crypto_stream`; silent `/S` install exit `0` (`VERSION=2.3.0`, Start Menu shortcut verified); launched outside repo from `$env:TEMP` across 2 runs (`RESPONDING=True`, `PrintWindow` capture `1456x939` with `Live stream` badge), SQLite DB + WAL (`4,096` + `3,386,672` bytes) preserved across restart |
| T02 Android lifecycle & signed upgrade | Verified | Signed `MarketPlus-v2.3.0-android-arm64.apk` (`36,353,362` bytes, `versionCode 230`, SHA-256 `474f264d0ec6861987f46c43bd4af9d9eef680756688a414e57d44fc2a807101`, `apksigner verify` v2 signer `e30a28bd...`) same-signature upgrade via `adb install -r` over `v2.2.0` on physical `RRCN3008VYE` (`COLD 493ms`, `ADB_FATAL_COUNT=0`, existing `33 logged` journal & chart state preserved) |
| T05 Live Binance streaming | Verified | `BinanceProvider::parse_stream_kline`, `stream_klines_to_channel`, reconnect backoff & gap backfill (`stream_klines_with_backoff`); live WS test `live_binance_ws_receives_real_kline_tick` passed (`3.43s`); async Tauri command + `tokio::runtime::Handle::try_current()` guard prevents sync panic (`start_crypto_stream_rejects_non_binance_and_no_runtime_without_panic`, `start_crypto_stream_starts_and_stops_inside_tokio_runtime`); Desktop Chart displays green `Live stream` badge |
| T10 Model, news provenance & offline AI | Verified | Public Yahoo Finance & CoinTelegraph RSS ingestion (`parse_rss_timestamp_ms`, `StoredNewsSentiment`, FTS5 evidence indexing), Desktop `Sentiment` & `Historical Test` ModelCard UI + Android `RRCN3008VYE` live RSS + ML Evaluation screen (`Brier: 0.2471 (baseline 0.2505)`), and offline Ollama `abstain: true` test (`offline_ai_cites_stored_news_evidence_and_abstains_without_bars`) |
| T12 UX and large-text accessibility | Verified | Preserved `--config crates/ffi/uniffi.toml` in `scripts/build-android-ffi.ps1`, regenerated `arm64-v8a` + `x86_64` `.so` & bindings, verified `tests/e2e/android-large-text.py` at `1.0x`/`1.3x`/`2.0x` on `emulator-5580` (`PASS`) and Playwright UI + a11y + responsive checks (`desktop-ui.mjs`) |
| T14 Verification & `v2.3.0` release | Verified | Workspace fmt/clippy/tests green, `no-mock-guard: PASS`, `LIVE_REALITY_GATE=1` (`20/20`), catalog/ML e2e (`3/3`), Gradle `:shared:testDebugUnitTest` + `:androidApp:testDebugUnitTest` + `:shared:lintDebug` + `:androidApp:lintDebug` + `:androidApp:lintVitalRelease`, SPDX SBOM (`984` packages incl. Gradle), `SHA256SUMS.txt`, secret scan (`0` findings), PR CI & GitHub Release `v2.3.0` |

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
