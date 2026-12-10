# Changelog

All notable changes to Market Plus are documented in this file using Semantic Versioning.

## [2.8.0] - 2026-12-10 (Android Sprint 2 Parity Overhaul, Anti-Slop Polish & Live Verification)

### Added
- **Android Interactive Chart Indicators & Pan Persistence (`InteractiveChartCanvas.kt`, `MarketPlusMobileApp.kt`, `MainActivity.kt`)**:
  - Extracted `rsi14` in `loadChartOverlays` and added a native Compose `RSI(14)` sub-pane (with dashed 70/30 reference bands and right-axis pill) alongside toggleable `MA`, `RSI`, and `Vol` chips (`>= 48dp`).
  - Keyed chart zoom/pan state on `(chartKey, interval, fitTrigger)` so incoming bars never reset the viewport, and added a floating `"Latest →"` pill (`Jump to latest bar`) when panned to history.
- **Android IDX Intelligence, Backtesting UI & News Distribution (`crates/ffi`, `QuantForecastSection.kt`, `MarketPlusMobileApp.kt`)**:
  - Exposed `runQuantBacktestConfiguredJson`, `getFundamentalsJson`, `getBrokerFlowJson`, and `importAuthorizedFileJson` over UniFFI (`crates/ffi`).
  - Added `IdxIntelligenceCard` (`P/E`, `P/B`, `ROE`, `Net Margin`, banking `NIM`/`NPL`/`CAR`/`LDR`/`CASA`, fundamental drivers, `Broker Flow Proxy` with `HHI`, top buyers/sellers, foreign net, and authorized file import).
  - Upgraded `QuantBacktestSection` with lookback (`180D`, `1Y`, `All`) & Fee/Slippage bps controls, 7 metrics (`Total Return`, `CAGR`, `Sharpe`, `Win Rate`, `Max DD`, `Profit Factor`, `Trades`), native Compose `BacktestEquityCurveCard`, and expandable `Trade Log`.
  - Upgraded `News & Sentiment` with `MobileSentimentCalculator` (`Bullish`/`Neutral`/`Bearish` proportional bar, catalyst drivers, and clickable URLs via `LocalUriHandler`) and wrapped `Markets` / `Research` in `PullToRefreshBox`.

### Changed
- **Anti-AI-Slop & Mobile UX Polish (`OnDeviceInferenceAdapter.kt`, `MarketPlusState.kt`, `MarketPlusMobileApp.kt`, `QuantForecastSection.kt`)**:
  - Removed all `"Offline summary mode active..."` / `"Download the local model..."` banners and `"Loaded X bars..."` cross-tab telemetry pills; cleared `statusMessage` cleanly across tab navigation.
  - Renamed `"AI Research Consensus"` / `"Research Assistant"` UI headers to `Market Brief` / `Signal Breakdown`, added `MobileStrings.humanizeStrategyReason` (`Trend & Momentum Blend`) + `"BRIEF"` command alias, added `Personal Exposure Summary` in `Journal`, and normalized `-0.00` Profit Factor display.
- **Release Metadata & Live Verification (`Cargo.toml`, `apps/desktop`, `apps/mobile`, `docs/`)**:
  - Bumped SemVer consistently to `2.8.0` (`versionCode 280`, `ENGINE_VERSION = "2.8.0"`, `FORMULA_VERSION = "2.8.0"`).
  - Verified live Android `v2.8.0` flows (`Markets`, `BBCA` Chart + `RSI(14)`, `BBCA` Quantitative Setup + Fundamentals, `BBCA` Equity Curve + Trade Log, `BTCUSDT` Live + `News & Sentiment`, `Journal`, `Settings`, Dark Theme, `1.3x` font scale, `ADB_FATAL_COUNT=0`) and captured updated screenshots.

## [2.7.0] - 2026-12-10 (Sprint 2 Cross-Platform Parity, Charting Fixes & Documentation Overhaul)

### Added
- **Android Sprint 2 Parity (`apps/mobile`, `crates/ffi`)**:
  - Added `MobileCommandParser` (`GP`, `DES`, `FC`, `BT`, `AI`, `JRN`, `FA`, `N`), `MobileMaturedScoreSummary`, `MobileQuantBacktestCard`, and `MobileAiConsensusCard` in `apps/mobile/shared/src/commonMain/.../MarketPlusState.kt` plus unit tests in `StateTests.kt`.
  - Wired UniFFI bindings (`runForecastJson`, `scoreMaturedForecastsJson`, `runQuantBacktestJson`, `runAiAnalystsJson`) inside `MainActivity.kt`.
  - Added `MobileCommandBar`, matured forecast `"Check Past Results"` evaluation, calendar/regime/OOS accuracy readouts in `QuantForecastSection.kt`, `QuantBacktestSection`, and `AiConsensusSection` inside `MarketPlusMobileApp.kt`.
- **Documentation & Visual Assets (`README.md`, `DATABASE.md`, `docs/assets/screenshots/`)**:
  - Updated `DATABASE.md` with migration `0005` tables and full Mermaid ERD.
  - Overhauled root `README.md` with Executive Parity Matrix, pinned technology inventory, Mermaid architecture & ERD diagrams, 4 end-to-end user flows, and verified menu-by-menu screenshots (`docs/assets/screenshots/desktop/` and `android/`).

### Changed
- **Desktop Terminal & Bento UI Polish (`apps/desktop/ui`)**:
  - Consolidated cluttered topbar badges into a single-line `.mp-status-group` pill and compact `CommandBar` across `1440px`, `1280px`, and `1024px`.
  - Removed duplicated nested headers and per-card disclaimers via `embedded` mode (`BentoGrid`, `ForecastCard`, `AiAnalystsPanel`), fixed left sidebar count (`Tracked (N)`), moved `? ? ?` header popovers into a `Glossary:` row, and fixed `.mp-btn-primary:hover:not(:disabled)` WCAG contrast in `tokens.css`.
- **Market Calendars, Backtest Manifest & AI Audit (`crates/domain`, `crates/fundamentals`, `crates/backtest`, `crates/forecast`, `crates/retrieval`)**:
  - Added `IDX_BEI_WIB_2026_V1` / `CRYPTO_24X7_UTC_V1` / `FX_WEEKDAY_UTC_V1` calendar progression, `FORMULA_VERSION` `2.7.0`, `ExperimentManifest`, `CostBreakdown`, `run_cost_sensitivity`, purged embargo folds, `score_matured_entry_checked`, `ReadOnlyAnalystTool` allowlist, FTS5 corpus search, and Obsidian `.md` memo export.
- **Release Metadata & Builds (`Cargo.toml`, `apps/desktop`, `apps/mobile`)**:
  - Bumped SemVer consistently to `2.7.0` (`versionCode 270`, `ENGINE_VERSION = "2.7.0"`), rebuilt `libmarket_plus_ffi.so` (`arm64-v8a`, `x86_64`), Windows NSIS (`Market Plus_2.7.0_x64-setup.exe`), and Android `debug` / `release` APKs.

### Fixed
- **Desktop Chart Bug #1 (Indicators & Markers Across Timeframes)**: Fixed duplicate `loadSymbolData` cancellation via `rangeCodeRef`, ensured sparse `< 60` bar backfill on `1w`/`1M`, and tail-aligned indicators & Wolfe `BUY W5` / `SELL W5` markers (`alignSeriesPoints` and `refLen` offset) in `ChartWorkspace.tsx`.
- **Desktop Chart Bug #2 (Historical Pan Snap-Back)**: Decoupled `chartLifecycle`, `mainAndVolumeSync` (`series.update()` + `savedLogicalRangeRef`), and `overlaysAndMarkersSync`; added `"Jump to Latest →"` guarded by `ignoreRangeUntilRef` against asynchronous `scrollToRealTime()` frames.

### Platforms
- Windows 10/11 `x64` (Rust + Tauri 2 + React 19 + Lightweight Charts 5)
- Android 10+ `arm64-v8a` / `x86_64` (KMP + Jetpack Compose Material 3 + UniFFI 0.28)

## [2.6.0] - 2026-12-10 (Sprint 2 Quant Terminal, 7D/20D Forecast & Local AI Analysts)

### Added & Improved
- **Data Platform & Market Microstructure Rules (`crates/domain`, `crates/market-data`, `crates/storage`, `migrations/0005`)**:
  - Added data-driven `MarketRuleProfile` registry covering IDX BEI ticks, `100`-share lots, `T+2` cash settlement, `ARA/ARB` bounds, asymmetric buy/sell fees, crypto maker/taker, and FX half-spread.
  - Added OpenBB-style `TetProvider` trait, runtime outbound URL allowlist (`allowlist.rs`) + `scripts/check-allowlist-and-licenses.mjs`, Yahoo `CircuitBreaker` + TTL cache + split-jump check, Binance `merge_repaired_klines`, FX `cross_check_ecb_rate`, `DataQualityReport` gating, CSV bar export, and additive SQLite migration `0005_quant_terminal_and_forecast.sql` (append-only `forecast_ledger`, `forecast_evaluations`, `backtest_runs`, `backtest_trials`, `workspace_layouts`).
- **Quantitative Event-Driven Backtester & Parity (`crates/strategy`, `crates/backtest`, `research/`)**:
  - Added declarative TOML/JSON strategy parsing with 4 built-in presets (`sma-cross`, `rsi-mean-reversion`, `donchian-breakout`, `buy-and-hold`), IDX `T+2` settlement queues, `ARA/ARB` & zero-volume fill rejection, Calmar/MaxDD-duration/benchmark alpha-beta-IR metrics, parameter sweeps with Bailey & Lopez de Prado Deflated Sharpe penalty, deterministic `(config_hash, data_hash, engine_version)`, lookahead canary tests, `proptest` fee invariants, and Python parity fixtures matching within `<= 0.1%`.
- **Probabilistic 7D / 20D Forecast Engine (`crates/forecast`)**:
  - Added `<= 30`-feature causal extractor (`h = 7, 20` log-return targets) with zero-lookahead canary tests, `M0` naive empirical quantiles, `M1` EWMA Student-t (`df=5`) bands, `M2` damped ETS/Theta, and `M3` pure-Rust JSON quantile tree evaluator (`ADR-002`) alongside `research/scripts/train_lgbm_quantile.py`.
  - Enforced strict Promotion Gate (`>= 8` folds, 90% block-bootstrap CI excluding `0` vs both `M0` and `M1`, 80% coverage in `[70%, 90%]`), serving M1 bands labeled `"baseline, no edge detected"` when unpromoted.
- **Terminal UX, Multi-Role Local AI & Android (`apps/desktop`, `crates/retrieval`, `crates/ffi`, `apps/mobile`)**:
  - Added `Ctrl/Cmd+K` ARIA `CommandBar` mnemonics (`GP`, `DES`, `FC`, `BT`, `FA`, `N`, `CMP`, `SCR`, `AI`), persisted `BentoGrid` workspace with keyboard reorder, `ForecastCard`, `ComparePanel` (`<= 4` instruments), `DisclaimerNote` on Forecast/Backtest/AI surfaces, and WCAG 2.2 AA contrast verification (`scripts/check-contrast.mjs`).
  - Upgraded `OllamaClient` with loopback-only enforcement, `:cloud` tag filtering, ID-tagged `FactBundle`, `Technical`/`NewsSentiment`/`Risk`/`Synthesizer` roles, 100% numeric faithfulness + banned-phrase guard, deterministic fallback, and golden eval tests (`eval_analysts.rs`).
  - Added UniFFI quant bindings and `QuantForecastSection.kt` on Android (`versionCode 260`, `versionName "2.6.0"`).

## [2.5.0] - 2026-12-07 (Humanized Docs, Security Remediation & Modular Architecture)

### Security
- **Desktop Dev Dependency Remediation (`apps/desktop/ui`)**: Upgraded `vitest` from `^3.0.4` to `^5.1.2`, resolving the three transitive `@vitest/mocker` and `tinypool` advisories without `--force`. Both `npm audit --omit=dev` and `npm audit` report `0` vulnerabilities.

### Added & Improved
- **Dual-Level Concept Explanations Across Apps & Docs**:
  - Added bilingual (EN/ID) `?` Concept Help dialogs in Desktop (`apps/desktop/ui/src/data/conceptGlossary.ts`, `ConceptHelpButton.tsx`) and Material 3 `ModalBottomSheet` help chips (`RSI?`, `CVD / Depth?`, `Broker Summary?`, `Sentiment?`) in Android (`ConceptHelpSheet.kt`), verified live on Samsung Galaxy S20 Ultra (`RRCN3008VYE`).
  - Added [docs/CONCEPTS_AND_FORMULAS.md](docs/CONCEPTS_AND_FORMULAS.md), [docs/USER_GUIDE.md](docs/USER_GUIDE.md), and [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md), and rewrote `README.md`, `ARCHITECTURE.md`, `DATABASE.md`, `QUANT_AI.md`, `SECURITY.md`, `CONTRIBUTING.md`, and `ROADMAP.md` using project-pinned `blader/humanizer` (`v4.0.0`, `a32f24407364c74c812b43c15926d638bee1e072`).
- **Architectural Modularization**:
  - Split `crates/market-data/src/lib.rs` (4,162 LOC) into cohesive submodules (`events.rs`, `secrets.rs`, `crypto.rs`, `fx.rs`, `idx.rs`, `yahoo.rs`, `news.rs`, `indodax.rs`, `tests.rs`) with full `pub use` facade compatibility.
  - Extracted `ScreenerPanel.tsx`, `BacktestPanel.tsx`, `JournalPanel.tsx`, and `SettingsPanel.tsx` from `apps/desktop/ui/src/App.tsx`, and added a Vitest regression test for `ConceptHelpButton` (`10/10` passing).
  - Extracted `CommonComponents.kt`, `DrawToolsSheet.kt`, `SymbolSearchSheet.kt`, and `ConceptHelpSheet.kt` from `apps/mobile/.../MarketPlusMobileApp.kt`.
- **Android Release Version**: Bumped to `versionCode 250`, `versionName "2.5.0"` and verified via same-signature upgrade, `1.0x`/`1.3x`/`2.0x` large-text reflow, landscape chart layout, drawing persistence (`0` cross-symbol bleed), Wi-Fi offline recovery, and `ADB_FATAL_COUNT=0` on physical `RRCN3008VYE`.

## [2.4.0] - 2026-12-06 (S20 Ultra Native UX, Drawing Management, Venue Reconciliation & Desktop Polish)

### Added & Fixed
- **Android Native UX, Drawing Visibility, Landscape & Accessibility (`apps/mobile`, verified on Samsung Galaxy S20 Ultra `RRCN3008VYE`)**:
  - Added `Hide` / `Show` visibility toggle on the selected-drawing bar plus a scrollable `Saved Drawings` manager inside the `Draw` sheet (`rememberModalBottomSheetState(skipPartiallyExpanded = true)` and `FlowRow` header for `Snap`/`Undo`/`Redo` so no buttons clip on phone widths).
  - Auto-dedicated `Chart` landscape viewport (`effectiveFullscreen` + `InteractiveChartCanvas.defaultMinSize(minHeight = 200.dp)`, hiding stacked chrome banners) so full-width candlesticks and price/time axes render cleanly in landscape on `RRCN3008VYE`.
  - Added `MobileMarketSort` (`Default`, `% Move`, `Price` with nulls last) positioned below primary `Markets` actions so `Refresh` / `+ Symbol` remain visible at `2.0x` large-text scaling.
  - Raised Chart timeframe/range/filter chips to `48.dp` minimum touch height and added TalkBack `contentDescription` + `heading()` semantics on watchlist stars, symbol switcher, and screen headers.
- **Venue Reconciliation & Provider Recovery (`crates/market-data`, `crates/application`)**:
  - Added `.no_proxy()` for loopback test endpoints in `TwelveDataFxProvider::with_base_url`.
  - Added `crates/application/tests/reconciliation_and_recovery.rs` proving read-only key rejection, `ProviderRateBudget` recovery, SQLite preservation across HTTP `401` and offline failures, and live `binance_public` `BTCUSDT` CVD/L2 depth reconciliation (`0.0` diff across `300` trades and `50` book rows).
- **Desktop Polish & Verification (`apps/desktop/ui`, `tests/e2e`)**:
  - Added `apps/desktop/ui/public/favicon.svg`, `manualChunks` in `vite.config.ts` (`0` chunk warnings), zero `act(...)` warnings in `App.test.tsx` (`9/9`), and hardened `desktop-ui.mjs` (`1366x768`, `reduced-motion: reduce`, `Screener`, `Console errors: 0`).
  - Enabled `--allow-physical-device` in `android-large-text.py` and added `android-s20-ultra-acceptance.py` for physical `RRCN3008VYE` testing (`COLD 291ms`, `ADB_FATAL_COUNT=0`).

## [2.3.0] - 2026-12-06 (Live Streaming, News Provenance, Accessibility & Signed Upgrade)

### Added & Fixed
- **Live Binance Kline Streaming (`crates/market-data`, `crates/application`, `apps/desktop`)**:
  - Implemented `BinanceProvider::parse_stream_kline`, `stream_klines_to_channel`, reconnect backoff, and gap backfill in `stream_klines_with_backoff`, emitting `"market:kline-update"` Tauri events for Desktop charts (`Live stream` badge + 5s poll fallback).
  - Fixed `#[tauri::command] async fn start_crypto_stream` to execute inside Tauri's Tokio runtime and guarded `MarketPlusEngine::start_crypto_stream` with `tokio::runtime::Handle::try_current()`.
- **Sourced News Sentiment & Rust ML Model Card (`crates/market-data`, `crates/storage`, `crates/application`, `crates/ffi`, `apps/desktop`, `apps/mobile`)**:
  - Added public Yahoo Finance & CoinTelegraph RSS headline ingestion (`parse_rss_timestamp_ms`, `clean_rss_text`, `StoredNewsSentiment`) indexed into SQLite FTS5 for offline grounded fallback citations.
  - Wired Sourced News Sentiment provenance tables and calibrated L2 logistic regression `ModelCard` UI across Desktop (`Sentiment` & `Historical Test`) and Android (`Research` tab), keeping deterministic strategy rules authoritative when ML trails baseline Brier/LogLoss.
- **Native Branding, Provider Catalogs, Screener & Large-Text Accessibility**:
  - Install the original candlestick-plus mark on Windows and Android, with adaptive, round and monochrome launcher resources on Android.
  - Generate API-safe Android UniFFI bindings (`--config crates/ffi/uniffi.toml`) for both `arm64-v8a` and `x86_64`, and run Android lint in CI.
  - Update bundled SQLite to address [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459).
  - Normalize exchange suffixes and currency-pair separators in provider-backed search; browse KSEI share register and Binance/Indodax spot catalogs (`inco`, `antm`, `SHIBA`, `GOLDUSD -> XAUUSD`).
  - Commit SQLite initial state synchronously on Android `MainActivity` startup (`LaunchedEffect(Unit)`), refine bottom navigation spacing for `1.0x`/`1.3x`/`2.0x` large-text scaling (`MarketPlusMobileApp.kt`), fix Desktop `Markets` IDX calendar wire mismatch, and ship cached-history Screener + `v2.3.0` / `versionCode 230` signed release.

## [2.2.0] - 2026-12-06 (Harness-v2 Alignment, Analysis Consistency & Cross-Platform UI Polish)
### Added & Changed
- **Guardrails & Architecture (`scripts/no-mock-guard.sh`, `.github/workflows/ci.yml`, `docs/audit-results.md`, `docs/adr/ADR-008-chart-engine-and-harness-v2-alignment.md`)**:
  - Wired `bash scripts/no-mock-guard.sh` into all 3 CI jobs (`rust`, `desktop-ui`, `android`) and recorded the full 30-item audit (`00-AUDIT.md`) + live endpoint probe (`PASS=18 FAIL=0`).
- **Core Indicators, Causal Pattern Exclusivity & Strategy Consistency (`crates/indicators`, `crates/patterns`, `crates/strategy`, `crates/flow`, `crates/application`, `crates/ffi`)**:
  - Exported `"macd_line"`, `"stoch_k"`, and `"stoch_d"` (`stochastic(bars, 14, 3)?`) in `compute_bundle`; unified `StrategySpec::default()` (`fast_ma: 20, mid_ma: 30, slow_ma: 45`).
  - Added forward-only causal pattern-family mutual exclusion within 15-bar rolling windows (`resolve_conflicting_window_patterns`) preserving zero-repaint prefix invariance.
  - Added `round_for_instrument` tick rounding + `round_dp(4).normalize()` on invalidation levels, explicit `Score ±X/100 (Weak|Moderate|Strong)`, `TP1 < 1.0R` downgrade to `Hold / Watch Levels` (`is_watch_only: true`, `warnings`), Wyckoff vs Spot CVD divergence notes, and bounded-concurrency `fetch_batch_quotes` across Tauri IPC and UniFFI.
- **Desktop Terminal Polish (`apps/desktop/ui`)**:
  - Default `MA20 / MA30 / MA45` overlays, optional `Stoch(14,3)` pane, cross-timeframe drawing loading (`listDrawings(instrumentKey)`), single-key shortcuts (`T`, `H`, `F`, `R`), `Show Plan` dashed entry/stop/target overlay, live batch Watchlist & Markets row quotes, single `DataStateChip`, collapsible `More / Labs` nav + Settings feature flags (`labs.backtest`, `labs.sentiment`, `labs.paperTrading: OFF`), and `ANALYSIS-SPEC §6` right Inspector ordering.
- **Android UI Polish (`apps/mobile`)**:
  - Deleted hardcoded 7-chip Research symbol picker (`D-02`); added tappable TopBar symbol switcher (`<SYMBOL> ▾ · Switch`) + global `SymbolSearchSheet`, single `DataStateChip`, adaptive-decimal batch row quotes on `Markets`, cross-timeframe `listDrawingsJson(key, null)` + `Plan` toggle on `Chart`, `MA20 / MA30 / MA45` defaults, and `ANALYSIS-SPEC §6` Research cards.
- **Verification**: `no-mock-guard: PASS`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, full `cargo test --workspace`, `LIVE_REALITY_GATE=1` (`20/20`, `0` failures), ESLint/tsc/Vitest (`4/4`)/Playwright E2E (`1440px` & `1024px`), native Windows launch (`1456x939`), Windows NSIS (`4,415,941` bytes), and signed Android `v2.2.0` (`versionCode 220`, `27,561,327` bytes) verified on physical `RRCN3008VYE` (`XRPUSDT 1h -> 4h -> relaunch` trendline persistence `2 -> 2`, `D-02` verified, `AUDJPY` zero bleed, `ADB_FATAL_COUNT=0`).

## [2.1.0-rc.1] - 2026-12-06 (Daily Driver & Interactive Charting Overhaul)
### Added & Improved
- **Dynamic Global Symbol Search & Authoritative Switching (`crates/market-data`, `crates/application`, `crates/ffi`, `apps/desktop/src-tauri`)**:
  - Replaced hardcoded symbol lists with live provider-backed search (`BinanceProvider::fetch_spot_catalog` via `/api/v3/exchangeInfo`, `YahooPublicProvider::search_symbols` for IDX `.JK`, `^JKSE`, and FX `=X`, plus dynamic 6-letter FX pairs) and automatic `ensure_instrument` SQLite persistence.
  - Added `Interval::M30` (`30m`), `LiveQuote` endpoints (`fetch_live_quote` with Binance `/api/v3/ticker/24hr` -> Gate.io `/api/v4/spot/tickers` fallback and Yahoo chart meta), and `refresh_bars_range` supporting independent ranges (`1D`, `5D`, `1M`, `3M`, `6M`, `1Y`, `All`) with safe intraday range clamping for Yahoo Finance.
  - Enforced monotonic request-sequence race prevention and immediate buffer clearing across Desktop (`activeReqSeqRef`) and Android (`AtomicLong` + `Job.cancel()`).
- **Desktop Chart-First Research Terminal & 10 Drawing Tools (`apps/desktop/ui`)**:
  - Overhauled `App.tsx` with Chart-First default layout (left Watchlist + `Ctrl+K`/`/` Global Search popover with IDX/Crypto/FX filters, full-height interactive chart + Quote Header, collapsible & resizable Research Inspector synced to active symbol).
  - Created `ChartDrawingOverlay.tsx` synced cleanly to Lightweight Charts v5 supporting all 10 TradingView tools (`trendline`, `hline`, `vline`, `ray`, `channel`, `rect`, `fib`, `brush`, `note`, `measure`) with draggable handles, lock/hide/delete/color/note editing, `Ctrl+Z`/`Ctrl+Y` undo/redo, `Delete`/`Esc`, OHLC magnet snap, and SQLite world-coordinate `{ts, price}` persistence, plus `BarSeries` OHLC style.
- **Android Touch-First Chart Canvas & 10 Drawing Tools (`apps/mobile`)**:
  - Created `InteractiveChartCanvas.kt` featuring a visible right Price Axis with dashed latest-price line & pill, bottom Time Axis, Candles/OHLC/Line styles, Volume sub-pane, MA7/30/50 + Wolfe Wave overlays, pinch-to-zoom, horizontal pan, tap crosshair HUD, and explicit Draw Mode with >=48dp touch-friendly draggable handles across all 10 tools.
  - Added global symbol search & filter chips (`All`, `Watchlist`, `IDX`, `Crypto`, `FX`) on `Markets` and `1m..1M` + `1D..All` strips + Drawing Bottom Sheet + Fullscreen + contextual Research drawer on `Chart`.
- **Verification**: Full 20-symbol live `daily_driver_acceptance` (`0` failures), `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, full `cargo test --workspace` + FFI parity, ESLint/tsc/Vitest (4/4)/Playwright E2E, native Windows `market-plus-desktop.exe` launch + HWND capture, signed `v2.1.0` APK verified on physical `RRCN3008VYE` (`BMRI`, `SOLUSDT 30m`, `AUDJPY 30m`, Trendline restart persistence, zero cross-symbol bleed, `ADB_FATAL_COUNT=0`).

## [2.0.0-rc.1] - 2026-12-06 (Real-Data Integrity, Simulation Retirement & Recommendation Journal)
### Breaking Changes (Why Major `2.0.0`)
- **Retired All Paper Trading / Simulation Execution Surfaces**: Removed `Paper Mode`, `Paper Portfolio`, `Kill Switch`, `Submit Paper Order` / `paper_submit` / `paper_portfolio` / `paper_kill_switch` across Desktop Tauri IPC, Android UniFFI bindings, React UI, and Jetpack Compose navigation; API keys containing trade, withdraw, or order execution scopes are rejected (`MarketError::Unauthorized`).
- **Forward-Only SQLite Schema (`0004_recommendation_journal.sql`)**: Preserves all existing `v3` data (`v3_to_v4_migration_preserves_existing_data`) while adding immutable `recommendation_log` (append-only update/delete triggers), `recommendation_eval`, `manual_position`, and `app_preference`.

### Added & Fixed
- **Resilient Live Providers & Fallback (`crates/market-data`, `crates/flow`)**: Added 5s connect timeout + >=15s request timeout, 3-attempt jittered retry honoring `Retry-After`, 60s sliding `ProviderRateBudget`, Gate.io Spot (`api.gateio.ws/api/v4/spot/*`) fallback for Binance Vision, strict trade-derived `cvd_net: Option<f64>`, `Option<f64>` derivatives/liquidation fields, `save_orderbook_snapshot`, and `test_provider_connection`.
- **IDX Calendar & Corporate Actions (`crates/domain`, `crates/storage`)**: Added BEI WIB session/holiday calendar (`idx_calendar.rs`), Yahoo `events=div,split` corporate action persistence, removed `"2025-12-31"`/`+60d` filing timestamp fabrication, added `TLKM` & `EURUSD`, and documented live IDX Broker Summary licensing in `docs/adr/ADR-007-idx-broker-summary-source.md` (`BLOCKED` until licensed key / authorized CSV).
- **Forex Intraday Honesty & Twelve Data (`crates/market-data`, `crates/strategy`)**: Fixed 5dp non-JPY precision (`100_000`), marked zero-volume & Frankfurter ECB daily rates `VolumeKind::Unavailable` without synthetic OHLC, added `TwelveDataFxProvider`, and replaced hardcoded spread with `observed_spread_pips: Option<f64>` (`None` -> `"Spread N/A on public M5"`).
- **Journal Evaluator & AI Honesty (`crates/storage`, `crates/retrieval`)**: Implemented conservative same-candle SL+TP (`-1.0R`, `same_candle_ambiguous = true`) Journal evaluator, removed canned offline fallback prose (`abstain: true` when Ollama unreachable), added numeric traceability checks, fixed `StrategySpec::default().name`, added WorkManager (`MarketRefreshWorker`), Android Keystore AES/GCM read-only secret storage, Desktop Auto-Refresh Scheduler, and Watchlist persistence.
- **Verification**: Full `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, Desktop ESLint/Vitest/Vite/Playwright, Gradle unit tests/`lintDebug`/`assembleRelease`, 7-symbol live `reality_gate`, independent Python cross-checks (`failures=0`, <= `1e-12` indicator parity), `RRCN3008VYE` physical tests (`ADB_FATAL_COUNT=0`), and 35/35 short soak (`PARTIAL` for overnight soak).

## [1.2.3] - 2026-12-06 (UI/UX Refinement, Symbol-Keyed State & Typed Error Recovery)
### Changed
- **Symbol-Keyed Mobile & Desktop State Isolation**: Keyed equity, crypto, forex, signal, status, and error state by active symbol key (`MarketPlusState.kt`, `MainActivity.kt`, `App.tsx`) so failed live fetches under one symbol never surface stale results or freshness badges from another symbol.
- **Typed Error Model & Recovery (`UiErrorMapper`)**: Replaced raw `msg=` URLs and stack-like error strings with calm plain-language guidance, an accessible `Retry` CTA, and a collapsible technical `Details` disclosure on both Android and Desktop.
- **Verdict-First Hierarchy & Single Primary CTA**: Elevated verdict badge, entry zone, stop-loss, and TP1/TP2 risk-reward tiles (`IntrinsicSize.Min` equal-height cards) on Android Research (`1.3x` font-scale verified) while converting secondary header utilities to `.mp-btn-ghost` and removing duplicate disclaimer pills on Desktop Backtest Lab.
- **WCAG 2.2 AA Contrast & Design System (`DESIGN.md`)**: Added `--mp-border-strong` (`3.05:1` light / `3.27:1` dark), theme-aware `MarketPlusTokens` semantic colors, EN/ID bilingual strings, and documented component/token standards in `DESIGN.md` and `docs/ui-audit/AUDIT.md`.
- **Android CI Compatibility**: Restored executable `100755` permissions on `apps/mobile/gradlew` and added `chmod +x ./gradlew` in `.github/workflows/ci.yml`.

## [1.2.2] - 2026-12-06 (Symmetrical Triangle, Harmonic PRZ, Wolfe Wave 1-3-5/2-4 Channels & Governance)
### Added & Verified
- **Pattern Engine Enrichments (`crates/patterns`)**: Added backward-compatible fields on `DetectedPattern` (`pattern_id`, `confidence`, `prz_low`, `prz_high`, `channel_points`), added `Symmetrical Triangle` continuation detector on converging pivots with neutral prior leg, populated Harmonic PRZ zones + 5 pivot coordinates `[X, A, B, C, D]`, and exported Wolfe Wave `1-3-5` / `2-4` channel coordinates alongside Point-5 `BUY` / `SELL` markers.
- **Desktop & Android Channel Overlays (`ChartWorkspace.tsx`, `MarketPlusState.kt`, `MainActivity.kt`, `MarketPlusMobileApp.kt`)**: Rendered Wolfe Wave `1-3-5` and `2-4` channel trendlines on both Lightweight Charts v5 (dashed `LineSeries`) and Android Compose `TouchCandlestickCanvas`, verified visually on `RRCN3008VYE` (`ADB_FATAL_COUNT=0`).
- **Governance, Branding & Evidence (`docs/DATA_SOURCES.md`, `docs/EVIDENCE.md`, `docs/SKILLS_LOCK.md`, `assets/branding/`)**: Added provenance/redistribution registry (`DATA_SOURCES.md`), recorded exact command exit codes and artifact paths (`EVIDENCE.md`), mirrored pastel banner under `assets/branding/market-plus-banner.{svg,png}`, and verified `0` test-fixture boundary violations & `0` exposed secrets.

## [1.2.1] - 2026-12-06 (UI/UX Polish, Live Signal Sync & Resilient HTTP Retries)
### Changed & Fixed
- **HTTP Retry Resilience & Humanized Signal Copy (`crates/market-data`, `crates/strategy`)**: Added `send_get_with_retry` (one automatic 350ms backoff retry on transport or `408`/`429`/`5xx` errors) across `BinanceProvider`, `YahooPublicProvider`, and `GateDerivativesProvider`, and replaced robotic `"-> score ... (active weight ...)"` text in `evaluate_signal` with clear natural phrasing.
- **Desktop UI/UX Polish (`apps/desktop/ui`)**: Fixed `Data Sources` KPI left border to show `--mp-warning` (amber) instead of green when disconnected, humanized `Research Assistant` and `Backtest Lab` copy, filled the empty pre-run `Backtest Lab` void with a structured 3-card Bento guide (`Strategy Rules`, `Cost & Lot Guardrails`, `Quick Start`), and synchronized the right-side `Signal Inspector` with active `equityReport` / `cryptoFlow` / `forexM5` live analyses.
- **Android Scannable Grids, Compact Numbers & Signal Sync (`apps/mobile`)**: Replaced cramped dot-separated text walls on live `BBCA`, `LTCUSDT`/`BNBUSDT`, and `USDJPY` cards with 2- and 3-column `MetricTile` grids and compact formatted numbers (`485.40M`, `13.61M`, `6,100 IDR`), synchronized `Signal Summary` inside `onRunLiveAnalysis` so it always matches the active live symbol, and added `formatFriendlyError` so transient network issues never leak raw URLs.
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` (`0` warnings), `39/39` Rust tests, ESLint (`0` errors), Vitest (`2/2`), Playwright E2E (`1440px` + `1024px`), `live_acceptance_tests`, signed `v1.2.1` APK (`versionCode = 121`, `apksigner` v2 verified) on `RRCN3008VYE` (`ADB_FATAL_COUNT=0`), and Windows NSIS installer.

## [1.2.0] - 2026-12-06 (Full Pattern Recognition, Fibonacci, Wolfe Wave Signals & Public Release)
### Added
- **Indicators & Fibonacci (`crates/indicators`)**: Added `"sma7"` (`MA7`) and `"volume"` to `compute_bundle`, plus `FibonacciLevels` / `fibonacci_retracements` (`0%`–`100%` ratios across lookback closed bars).
- **Zero-Repainting Reversal, Continuation, Harmonic, Elliott & Wolfe Wave Engine (`crates/patterns`)**:
  - Added causal structural detection for **Reversals** (`Head and Shoulders`, `Inverse Head and Shoulders`, `Double Top/Bottom`), **Continuations** (`Bull/Bear Flag`, `Bullish/Bearish Pennant`, `Ascending/Descending Triangle`), **Harmonics** (`Gartley`, `Butterfly`, `Bat`, `Crab`), **Elliott Wave Impulse** (`0–5` bullish/bearish), and **Wolfe Wave Point-5** (`BUY` / `SELL` signal markers & EPA targets), verified non-repainting across all prefixes.
- **Desktop & Android Chart Visualization (`apps/desktop`, `crates/ffi`, `apps/mobile`)**:
  - Added `fibonacci_levels` Tauri IPC command and `calculate_indicators_json` / `detect_patterns_json` / `fibonacci_levels_json` FFI bindings.
  - Plotted **MA7 / MA30 / MA50**, **Bollinger Bands**, **Fibonacci** dashed retracements, and **green BUY / red SELL triangles at Wolfe Wave Point 5** via Lightweight Charts `createSeriesMarkers` on Desktop and native Canvas `Path` triangles on Android Compose, plus active-card-first Research tab ordering.
- **Release & DevSecOps Ship**: Verified `38/38` Rust workspace tests (`0` clippy warnings, `cargo fmt --check` clean), full secret & Git history scan (`0` exposed tokens/keys), signed `v1.2.0` APK (`RRCN3008VYE` `ADB_FATAL_COUNT=0`), Windows NSIS EXE, and published `https://github.com/Adrian463588/market-plus`.

## [1.1.0] - 2026-12-06 (Live Multi-Asset Market Intelligence)
### Added
- **Live Market Providers (`crates/market-data`)**: Added `YahooPublicProvider` (public IDX `.JK` & intraday FX `=X` charts plus `fundamentals-timeseries` financial statement ingestion), `BinanceProvider::fetch_agg_trades` (real executed aggressor trades), and `GateDerivativesProvider` (Gate.io USDT-M perpetual Open Interest, OI Delta, Funding Rate, and Long/Short Ratios), with unified TLS CA bundle support (`SSL_CERT_FILE`).
- **Crypto Order-Flow & Wyckoff Zone Engine (`crates/flow`)**: Added `analyze_crypto_microstructure` computing aggressor CVD, L2 order-book imbalance and walls, 70% Value Area Volume Profile (`VAL`/`POC`/`VAH`), explicit Accumulation and Distribution price zones, perpetual OI/funding context, directional setups, and non-attribution disclosures.
- **Multi-Horizon Equity & Forex M5 Strategy Engine (`crates/strategy`, `crates/application`)**: Added `compute_equity_trade_setup` (IDX tick-aligned entry/SL/TP1/TP2/R:R combining technicals and fundamentals), `compute_forex_m5_setup` (5-minute EMA9/20/50, RSI14, MACD, ATR14 pips, Bollinger, ADX14 + non-leaky chronological M5 replay), and `MarketPlusEngine::{analyze_equity_live, analyze_crypto_microstructure_live, analyze_forex_m5_live}` plus seeded `LTCUSDT`, `BNBUSDT`, and `USDJPY`.
- **Desktop & Android Live Research UI (`apps/desktop`, `crates/ffi`, `apps/mobile`)**: Exposed live Tauri IPC commands and UniFFI `MobileEngine` methods (`analyze_*_live_json`), adding live equity/crypto/FX M5 research cards on Windows Desktop and one-tap live research cards (`BBCA`, `LTCUSDT`, `BNBUSDT`, `USDJPY`) in Android Compose.
- **Live Acceptance Verification**: Verified against live endpoints on host and physical Android `RRCN3008VYE` (`docs/LIVE_ACCEPTANCE_REPORT.md`, `docs/screenshots/android/live-*.png`, `36/36` workspace tests passing, zero clippy warnings).

## [1.0.0] - 2026-12-06 (Continuation & Verification Enrichment)
### Added
- **Rust Quantitative Core (`crates/*`)**: Canonical `InstrumentId` keying, `rust_decimal` monetary accounting, SQLite WAL migrations (`0001`–`0003`) with point-in-time `as_of` revisions, FTS5 retrieval, immutable append-only `signal`/`signal_evidence` SQLite triggers (`crates/storage`), bounded Tokio `EventBus`, order-book sequence-gap resync, Binance/Frankfurter/CoinGecko/RSS/Fear&Greed adapters, and OS vault + authorized IDX CSV/JSON importers (`crates/market-data`).
- **Indicators & Causal Patterns (`crates/indicators`, `crates/patterns`)**: SMA, EMA, WMA, ALMA, KAMA, LSMA, RSI (Wilder), MACD, Stochastic, ROC, Bollinger Bands (`%B`, bandwidth, squeeze), ATR, Keltner Channel, Supertrend, OBV, Session VWAP, Volume Profile, ADX, Ichimoku, Classic/Fibonacci/Camarilla/Woodie pivots, safe custom expression evaluator, zero-repainting swing pivots, S/R clustering, and multi-timeframe screener.
- **IDX Fundamentals & Flow (`crates/fundamentals`, `crates/flow`)**: Sector-aware financial ratios (with banking NIM/NPL/CAR/LDR/CASA, OCF/NI cash-flow quality, and explicit non-meaningful negative PE handling), accounting reconciliation, DCF sensitivity grid, Comps median summary, winsorized 5th–95th percentile peer ranking, historical LQ45/KOMPAS100 membership, IDX broker-flow concentration skew ($\text{Skew}_{W,3/5}$), composite Bandarmology score $F$, and 5/10/20-day forward event studies.
- **Strategy, Alerts, Backtest & Simulated Paper Trading (`crates/strategy`, `crates/application`, `crates/backtest`, `crates/risk`)**: Versioned deterministic rule engine, persistent Alert Rule CRUD & evaluator (`price_above`, `price_below`, `rsi_above`, `rsi_below`, `signal_flip`), walk-forward IS/OOS backtester with embargo, IDX 100-share lot & BEI tick rules, fees/slippage, double-entry ledger, and `SIMULATED` kill switch.
- **Quantitative ML & Grounded Local AI (`crates/ml`, `crates/retrieval`)**: L2 logistic regression baseline with purge/embargo split, Brier calibration, PSI drift, Model Card, Ollama (`gemma4:e2b`) structured JSON integration, prompt-injection sanitization, citation verification, abstention enforcement, and Markdown/HTML/CSV report export.
- **Windows Tauri 2 Desktop (`apps/desktop`)**: Strict-CSP workstation with asymmetric accented KPI cards, TradingView Lightweight Charts canvas, crisp inline SVG navigation icons, anchored persistent drawings, bar replay, PNG export, Alert Rules manager, natural human-centered EN/ID copy, snap Light/Dark themes (`color-scheme`), empty states, and explicit `<label>` form semantics.
- **Android KMP + Jetpack Compose (`apps/mobile`, `crates/ffi`)**: UniFFI Kotlin bindings compiled for `arm64-v8a` (`versionCode = 102`), Material 3 light/dark status-bar & nav-bar contrast (`WindowCompat`), custom vector tab icons, touch candlestick chart, thousand-separated portfolio metrics, plain-language EN/ID copy, Alert Rule FFI, AES-256-GCM encrypted backup export, and Desktop-vs-Android deterministic signal parity tests.
- **Brand, Reference & E2E Suites**: Pastel GitHub banner (`assets/github-banner.{svg,png}`), FigCraft-generated GitHub social preview (`assets/github-social-preview.png`), Clean-Room Architecture Study & Adoption Ledger (`referencesRepo.md`), synthetic CI fixtures (`tests/fixtures/`), and E2E journey tests (`crates/application/tests/e2e_journeys.rs`).
