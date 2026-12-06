# Market Plus — Feature Inventory and Acceptance Checklist

**Audit Date:** 2026-12-06 (Harness-v2 Alignment Release `v2.2.0` on `feature/harness-v2-alignment`).  
**Honesty Rule:** Only items backed by verified code and passing tests/builds are marked `[x]`. Items that are partially implemented, blocked by missing external credentials/hardware/ISP filters, or deferred stretch targets remain unchecked `[ ]` with explicit status notes.

## Summary Verification Matrix
- **Rust Workspace (`cargo test --workspace`)**: **100% test binaries passing** (`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` `0` warnings/errors, `no-mock-guard: PASS`), `MA20/30/45`, `Stoch(14,3)` + `macd_line`, causal pattern exclusivity, `round_for_instrument`, `TP1 >= 1.0R` Hold/Watch downgrade, and bounded `fetch_batch_quotes`.
- **Desktop Workstation (`apps/desktop`)**: `MA20/30/45` default overlays, `Stoch(14,3)` pane, cross-timeframe drawing loading, `T/H/F/R` shortcuts, `Show Plan` dashed overlay, batch Watchlist & Markets quotes, single `DataStateChip`, collapsible `More / Labs` nav (`labs.paperTrading: OFF`), `ANALYSIS-SPEC §6` right Inspector ordering, ESLint (`0` errors/warnings), `tsc --noEmit`, Vitest (`4/4`), Playwright E2E, native Windows launch verified (`windows_native_terminal.png`), and NSIS installer `MarketPlus-v2.2.0-windows-x64-setup.exe` (`4,415,941` bytes).
- **Android KMP (`apps/mobile`)**: Tappable TopBar `<SYMBOL> ▾` -> global `SymbolSearchSheet` everywhere (deleted hardcoded 7-chip Research picker `D-02`), single `DataStateChip`, adaptive batch row quotes, cross-timeframe `listDrawingsJson(key, null)` + `Plan` chart overlay, `ADB_FATAL_COUNT=0` across `Markets`, `BMRI`, `XRPUSDT 1h -> 4h` trendline + restart persistence (`2 -> 2`), and `AUDJPY` zero bleed on `RRCN3008VYE`, `:androidApp:lintDebug`, signed `:androidApp:assembleRelease` (`versionCode = 220`, `apksigner` v2 verified -> `MarketPlus-v2.2.0-android-arm64.apk`, `27,561,327` bytes).
- **Live Daily Driver Gate**: 20 symbols (`BBCA`, `BMRI`, `BBRI`, `BBNI`, `TLKM`, `IHSG`, `XRPUSDT`, `SOLUSDT`, `TRXUSDT`, `DOGEUSDT`, `BTCUSDT`, `ETHUSDT`, `LTCUSDT`, `BNBUSDT`, `AUDJPY`, `USDJPY`, `EURUSD`, `GBPUSD`, `AUDUSD`, `USDIDR`) verified with `0` failures in `docs/reality/evidence/daily_driver_acceptance.json` (`sha256=2cbbb23382d0b46516804c55bff1a6ff2ad729bef16ee2e96f8e2f2422ce43bb`). IDX Live Broker Summary & FX Economic Calendar remain `BLOCKED`.

## How to use

The [Sprint 10 ledger](EXECUTION_LEDGER.md#sprint-10--native-recovery-and-market-research) tracks native recovery and market research acceptance for the 2.3.0 candidate.
For each checkbox record platform, requirement ID, status (verified / partial / missing / blocked / deferred), source path, test ID and evidence. A screen alone is not completion. Verify real data → core → UI → persistence → failure recovery. Preserve existing user changes.

## Precedence and conflict resolutions
- Market Plus/PRD.md, REVIEW.md and ROADMAP.md from MarketPlus.zip govern conflicts; older harness and four research documents are supporting evidence.
- Keep current working framework and storage; Tauri/React and KMP/Compose/UniFFI are target architecture, not a mandate to rewrite working alternatives. Rust owns domain persistence; Room is an optional UI cache.
- Signals are deterministic; assistant explains, never overrides. Missing required inputs cause abstention; optional input renormalization is explicit.
- FX is staged in sprint 5 with release hardening in 9; feeds are entitlement-dependent. No live orders in v1.
- Model tags, RAM, chart FPS, TLS versions, exact indicator tolerances and OS support must be verified. Strict source targets are stretch goals; use canonical benchmark baseline. Broker-flow and crypto metrics are proxies, not proof of identity or intent.
- Optional OpenSearch is a read-only research retrieval adapter, not a required cloud service. Do not expose local portfolio data.
- All checkboxes below are initially unchecked, including already implemented features until evidence confirms them.

# Market Plus — Complete Feature Specification (Core, Windows Desktop & Android APK)

> **Scope:** Consolidated feature blueprint synthesized from the attached Market Plus engineering harness and PRD specifications.  
> **Positioning:** Local-first, open-source multi-asset quantitative research workstation, charting platform, IDX broker-flow analyzer, crypto market-maker intelligence suite, Recommendation Journal, and on-device AI research assistant.  
> **v2.0.0-rc.1 Boundaries:** Strictly analysis & recommendations only (zero paper trading, zero real-money broker order routing, zero custody, and read-only bring-your-own-key adapters that reject trade/withdraw keys).

---

## 1. Platform Overview & Shared Architecture

Market Plus is designed around a **shared Rust analytical core** compiled natively for Windows Desktop and linked into Android via **Mozilla UniFFI / Gobley (Kotlin Multiplatform)**. This guarantees deterministic, byte-identical indicator, flow, and signal calculations across both platforms while allowing each client to deliver a native user experience.

| Platform | Tech Stack | Primary Role | Local AI Runtime |
| --- | --- | --- | --- |
| **Shared Core Engine** | Rust, Tokio, `rust_decimal`, SQLite (WAL), DuckDB, Parquet, Candle / ONNX Runtime | Market data normalization, technical indicators, pattern detection, IDX Bandarmology, fundamental scoring, crypto microstructure, composite signals, backtesting, paper trading, risk engine | Statistical ML (Candle / ONNX) & structured LLM prompt/schema orchestration |
| **Windows Desktop App** | Rust + Tauri 2 (or native Iced/GPU backend), React/TypeScript, Lightweight Charts / KLineChart / FerroChart | Full Bloomberg/TradingView-style research workstation, multi-chart analysis, backtest lab, financial modeling, automated paper bots, deep microstructure terminal | **Ollama** (`http://localhost:11434`) running **Gemma 4 E2B** (default) / **E4B** (optional upgrade) |
| **Android APK** | Kotlin Multiplatform (KMP), Jetpack Compose, Material 3, Ktor, Room / SQLDelight, Koin, UniFFI | Offline-first mobile market intelligence, touch-optimized charting, watchlist & alert hub, Bandarmologi explorer, crypto MM radar, on-device AI analyst | **Google LiteRT-LM** (`litertlm-kmp`) or **Llamatik** running **Gemma 4 E2B** on-device |

---

## 2. Core Features to Be Implemented (Shared Engine & Domain Capabilities)

### 2.1 Multi-Asset Market Data & Ingestion Engine
- [x] **Unified Provider Adapter Contract (`MarketDataProvider`):** Verified in `crates/domain` & `crates/market-data` (`BinanceProvider`, `FxProvider`, `IdxAdapter`).
- [ ] **Asset Class Coverage (Partial — live IDX & Coinbase/Binance Futures blocked/entitlement-gated):**
  - [x] **Indonesian Equities (IDX — P0 Priority, CSV/JSON verified):** `IdxAdapter` enforces 100-share lots, BEI tick rules, and `LQ45`/`KOMPAS100` effective-date constituents (`idx_entitlement_blocks_when_key_missing_and_parses_authorized_csv`, `e2e_idx_research_signal_event_study_and_grounded_report`). Live paid IDX API BLOCKED without license key.
  - [ ] **Cryptocurrency (Partial):** `BinanceProvider` public spot REST/WS (`data-api.binance.vision`) & `CoinGecko` verified; Coinbase & Binance USDT-M Futures (`fapi.binance.com`) BLOCKED by ISP TLS interception (`docs/spikes/sprint0-spikes.md`).
  - [x] **Forex (P1):** `FxProvider` via public `api.frankfurter.app` with explicit `VolumeKind::TickVolume` (`crates/market-data`); OANDA v20 intraday key-gated (`MarketError::Entitlement`).
- [x] **Bring-Your-Own-Key (BYOK) Integration:** OS keyring (`OsSecretStore`) + `IdxAdapter`/`FxProvider` entitlement checks (`crates/market-data`).
- [ ] **Resilience & Local-First Persistence (SQLite WAL + EventBus verified; DuckDB/Parquet deferred):**
  - [x] Automatic WebSocket reconnection with exponential backoff and jitter (`reconnect_backoff_is_bounded`).
  - [x] Sequence-gap detection, snapshot resync, idempotent ingestion, bounded `EventBus`, and provider health (`orderbook_sequence_gap_invalidates_until_snapshot_resync`, `event_bus_deduplicates_event_ids`).
  - [x] Transactional storage & FTS5 search in **SQLite (WAL mode)** (`crates/storage`); DuckDB/Parquet columnar analytics DEFERRED.
  - [x] **Point-in-time provenance:** Enforced `available_ts <= as_of` and `published_ts <= as_of` queries (`migration_and_as_of_revision_invariant`, `backup_restore_and_fts5_search`).

### 2.2 Technical Analysis, Indicators & Pattern Recognition
- [x] **Moving Averages:** SMA (`20/30/45/50/200`), EMA, WMA, ALMA, KAMA, and LSMA (`golden_sma_ema_rsi_macd_bollinger`, `golden_alma_kama_lsma_supertrend_woodie_and_bb_pctb`).
- [x] **Momentum Oscillators:** RSI, MACD, Stochastic (`%K`, `%D`), ROC (`crates/indicators`).
- [x] **Volatility Indicators:** Bollinger Bands (`%B`, bandwidth, squeeze), ATR, Keltner Channels.
- [x] **Trend Indicators:** ADX, Ichimoku Cloud, Supertrend.
- [x] **Volume Indicators:** OBV, Session VWAP, Volume Profile.
- [x] **Price Levels & Pivots:** Classic, Fibonacci, Camarilla, and Woodie pivots; S/R fractal clustering (`cluster_support_resistance`).
- [x] **Chart Pattern Recognition (Core Causal Set):** Causal Bull/Bear Flag, Double Top/Bottom, Candlestick swing pivots (`causal_patterns_never_repaint_past_confirmations`); Elliott Wave / H&S / Gann stretch items DEFERRED.
- [x] **Custom Safe Expression Evaluator (`eval_safe_expression`):** Arithmetic + `sma`/`ema`/`wma`/`alma`/`kama`/`lsma`/`rsi` (`safe_expression_evaluates_and_blocks_invalid_identifiers`).

### 2.3 Fundamental Analysis & Equity Research (IDX Focus)
- [x] **Financial Statement Ingestion & Normalization:** `Filing`, `FinancialFact`, balance-sheet reconciliation (`crates/fundamentals`, `e2e_idx_research_signal_event_study_and_grounded_report`).
- [x] **Ratio & Factor Analytics (incl. Banking LDR & CASA + OCF/NI):** PE/PBV/EV-EBITDA, ROE/ROA/Net Margin, D/E, Current Ratio, FCF, `cash_flow_quality`, NIM, NPL, CAR, LDR, CASA, Cost-to-Income.
- [x] **Relative Peer Rating Engine & Comps:** 5th–95th percentile winsorization + peer rank + top 3 drivers + sector Comps median (`peer_winsorization_ranking_and_comps_summary`).
- [x] **DCF Valuation & Sensitivity Grid:** Multi-WACC/terminal-growth sensitivity matrix (`compute_dcf`).
- [x] **Point-in-Time Integrity:** `query_filings_as_of` (`published_ts <= as_of`).

### 2.4 Indonesian Broker-Flow Intelligence (Bandarmology)
- [x] **Broker Summary Ingestion & Rolling Flow:** `parse_broker_flow_csv`, foreign vs. domestic split, `RG` segment separation.
- [x] **Concentration Skew & Composite Flow Score:** $\text{Skew}_{W,3/5}$, $FN$, $F = 100 \cdot \operatorname{clamp}(0.75 \cdot \text{Skew}_{W,3} + 0.25 \cdot FN, -1, 1)$, Big Accumulation/Distribution phases (`bandarmology_skew_score_big_accumulation_and_event_study`).
- [x] **Statistical Honesty & 5/10/20-Day Event Studies:** Non-beneficial-owner disclaimer + `compute_flow_event_study` (`e2e_idx_research_signal_event_study_and_grounded_report`).

### 2.5–2.9 Composite Signal, AI, Security & Cross-Platform Controls
- [x] **Composite Signal Engine & Immutable SQLite Audit Log:** `evaluate_signal` + `0003_immutable_signal_triggers.sql` (`signal_audit_log_is_immutable_and_alert_rules_persist`).
- [x] **Alert Rule Engine & Evaluators:** `create_alert_rule`, `list_alert_rules`, `delete_alert_rule`, `evaluate_alerts` (`e2e_alerts_backtest_reproducibility_and_paper_kill_switch`, Tauri IPC + UI + FFI).
- [x] **Deterministic Seeded Walk-Forward Backtest Lab & Simulated Paper Broker:** `run_walk_forward_backtest`, `PaperBrokerEngine` double-entry ledger, IDX lot/tick validation, hard Kill Switch (`idx_lot_tick_kill_switch_and_double_entry_balance`).
- [x] **Calibrated ML Baseline + Local Ollama (`gemma4:e2b`) Guardrails:** `train_and_evaluate_baseline`, prompt-injection filter, numeric/evidence citation validator, empty-evidence abstention, EN/ID sentiment, Markdown/HTML/CSV report export.
- [x] **Security & Local Compliance:** OS keyring (`keyring`), strict WebView2 CSP, AES-256-GCM bundle export/import excluding secrets (`parity.rs`), SPDX SBOM (`887` packages), v2-signed Android APK; Windows Authenticode certificate & `cargo-audit` CLI absent locally (BLOCKED).

---

## 3. Windows Desktop Application Platform Features

The Windows desktop application is positioned as a **full institutional quantitative research workstation** built on **Rust + Tauri 2** (with WebView2 + React/TypeScript frontend or native Rust GPU charting) supporting **Windows 10 (22H2+) and Windows 11 (x64; ARM64 best-effort)**.

### 3.1 Workstation Layout & Multi-Window Productivity
- [x] **Pastel Bento Workspace:** 3-column workstation (`208px` nav / fluid canvas / `320px` Evidence & Signal Inspector), dark/light themes, dense financial tables (`apps/desktop/ui/src/App.tsx`). Multi-panel drag-resizing & 2x2 synced multi-chart grids DEFERRED as future workstation stretch items.
- [x] **Keyboard-Driven Controls:** Keyboard shortcuts modal (`Shift+?`, navigation shortcuts) & accessible `:focus-visible` traversal (`App.test.tsx`, `tests/e2e/desktop-ui.mjs`).

### 3.2 Pro-Grade Interactive Financial Charting & Drawing Suite
- [x] **High-Performance Canvas Rendering & Multi-Pane Toggles:** TradingView Lightweight Charts v5 candlestick/volume/EMA20/Bollinger/RSI/MACD overlays, crosshair, timeframe selector, and historical bar replay (`ChartWorkspace.tsx`). 60 fps 1M-bar profiler & native GPU FerroChart DEFERRED.
- [x] **Core Anchored Drawings & Export:** Persisted trendline & horizontal level drawings (`save_drawing`/`list_drawings`/`delete_drawing`), undo/delete, SQLite persistence across sessions, and PNG canvas export; 20–29 extended Gann/Pitchfork/Elliott tools DEFERRED.

### 3.3 Quantitative Research, Backtest Lab & Paper-Bot Workstation
- [x] **Interactive Walk-Forward Backtest Lab:** Configures deterministic seed, IS/OOS splits, IDX lot/tick constraints, fees/slippage, Markdown/CSV exports (`crates/backtest`, Backtest Lab tab). Parquet export DEFERRED.
- [x] **Paper-Trading Control Center & Double-Entry Ledger:** Submit simulated orders (`paper_submit`), enforce pre-trade risk caps & hard Kill Switch, double-entry ledger (`crates/risk`, Paper Portfolio tab).

### 3.4 Deep Fundamental Modeling & Institutional Reporting
- [x] **Company Statements, Banking Metrics & DCF Sensitivity Workbench:** Renders P/E, P/B, ROE, NIM, NPL, CAR, LDR, CASA, OCF/NI, accounting reconciliation, 15-cell WACC/growth DCF grid, and cited Markdown/HTML/CSV analyst reports.

### 3.5 Crypto Microstructure & Order-Flow Terminal
- [ ] **Order-Book Depth & Imbalance (Partial):** Live Binance Vision L2 bid/ask ladder, spread in bps, and imbalance verified (`get_order_book`); Heatmap DOM canvas, footprint clusters, & USDT-M futures OI/funding scanner BLOCKED/DEFERRED (`fapi.binance.com` ISP-blocked).

### 3.6 Desktop Local AI & Analytical Data Infrastructure
- [x] **Ollama Daemon (`gemma4:e2b`) + FTS5 Grounded Retrieval:** Connects to local Ollama `/api/chat` with strict JSON Schema output (`docs/spikes/sprint0-spikes.md`), health telemetry, prompt-injection stripping, and automatic deterministic fallback; DuckDB/ChromaDB/OpenSearch adapters DEFERRED.

### 3.7 Windows OS Integration & Distribution
- [x] **Windows Credential Manager & Hardened Tauri 2 Shell:** OS `keyring` secret storage, strict WebView2 CSP (`default-src 'self'`), least-privilege `core:default` capabilities. Native OS toast popups DEFERRED (in-app alert evaluator & status banner active).
- [ ] **Packaging (Unsigned Local Verified Candidate):** NSIS installer `MarketPlus-v1.0.0-windows-x64-setup.exe` (`4,191,004` bytes) built and checksummed; commercial Authenticode signing BLOCKED (no EV/OV cert on build host).

---

## 4. Android APK Platform Features

### 4.1 Native Mobile UX & Adaptive Multi-Surface Design
- [x] **Jetpack Compose + Material 3 Pastel UI:** Light/Dark pastel theme, swipe/bottom-nav across Markets, Touch Chart, Research, and `SIMULATED` Paper Portfolio (`apps/mobile/androidApp`, verified on `RRCN3008VYE`).

### 4.2 Touch-Optimized Mobile Charting & Annotations
- [x] **Native Compose Candlestick Canvas & Gestures:** Touch-pan/zoom, trendline persistence via Rust UniFFI (`save_trendline`), and haptic/crosshair exploration (`docs/screenshots/android/android-chart.png`).

### 4.3 Shared Rust Core Parity (UniFFI / KMP Bridge)
- [x] **Single Source of Truth & Byte-Identical Signals:** `crates/ffi` compiled cleanly to `arm64-v8a` `libmarket_plus_ffi.so`; verified byte-identical `MarketPlusEngine` vs. `MobileEngine` signals and FFI alert rules in `crates/ffi/tests/parity.rs`.

### 4.4 Offline-First Storage & On-Device Local AI
- [x] **Offline SQLite Cache + Hardware RAM Gating (`OnDeviceInferenceAdapter`):** Detects 10.6 GB RAM on `RRCN3008VYE` and serves offline cached bars & grounded deterministic explanations with AES-256-GCM zero-secret export/import. Live bundled `.litertlm` Gemma weights not bundled in APK (user/runtime download adapter staged).

### 4.5 Android OS Integration, Quality & APK Packaging
- [x] **Verified Signed APK (`versionCode = 101`):** `gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :androidApp:lintDebug :androidApp:assembleRelease` passed; `apksigner verify` v2 signature passed; upgrade install (`adb install -r`) verified on `RRCN3008VYE` (`ADB_FATAL_COUNT=0`). Android App Bundle (`.aab`) not needed for sideload GitHub Release.

---

## 5. Cross-Platform Feature Parity Matrix (Desktop vs. Android APK)

| Feature Module | Shared Rust Core | Windows Desktop App | Android APK |
| --- | --- | --- | --- |
| **Multi-Asset Data Ingestion (IDX, Crypto, FX)** | Unified adapters, normalization | Full (REST/WS + bulk backfill) | Full (Ktor REST/WS + offline cache) |
| **Local Storage & Caching** | Schema & migrations | SQLite (WAL) + DuckDB + Parquet | SQLite (Room / SQLDelight) |
| **Candlestick & Multi-Pane Charting** | Indicator & series math | Full (60 fps, 2x2 grids, 1M bars) | Mobile-adapted (30–60 fps, touch/haptics) |
| **Drawing Tools & Annotations** | JSON state schema | Full (20–29 tools, snap, templates, replay) | Core touch tools + JSON import/export |
| **Technical Indicators (MA, RSI, MACD, etc.)** | 100% shared (TA-Lib parity) | Full | Full (identical via UniFFI) |
| **Chart & Candlestick Pattern Detection** | 100% shared | Full | Full (identical via UniFFI) |
| **IDX Broker-Flow / Bandarmology** | Skew, phase score, foreign flow | Full workstation tables & chart overlays | Full Bandarmologi Explorer & gauge UI |
| **IDX Fundamental Ratings (LQ45 / KOMPAS100)** | Peer ranking, ratios, bank metrics | Full + DCF / Comps / Sensitivity models | Full ratings, ratios, filing alerts |
| **Crypto Market-Maker Intelligence** | OI, funding, LSR, imbalance, CVD | Full + L2 Heatmap DOM & Footprint charts | Crypto MM Radar cards & trend charts |
| **News & Social Sentiment** | Deduplication, scoring, decay | Full feed + divergence analytics | Full feed + sentiment cards |
| **Composite Signal Engine & Audit Log** | 100% shared deterministic engine | Full + immutable signal log | Full + immutable signal log |
| **Strategy Builder & Backtest Lab** | Event-driven simulator | Full interactive Lab + walk-forward + exports | View saved backtest summaries (Desktop primary) |
| **Automated Paper-Trading Bots** | Paper ledger & hard risk limits | Full bot runner & trade journal | Monitor ledger / status (Desktop primary) |
| **Local AI Assistant (Gemma 4)** | Schema validation & guardrails | Ollama (E2B / E4B) + RAG + full reports | LiteRT-LM / Llamatik (E2B) offline chat |
| **Alerts & OS Notifications** | Alert condition evaluator | Windows Toast notifications | Android native notifications |
| **Secure Credential Storage** | Vault abstraction | Windows Credential Manager | Android Keystore |
| **Localization & Pastel Design System** | Shared `tokens.json` | Light/Dark, EN/ID, WCAG 2.2 AA | Light/Dark, EN/ID, WCAG 2.2 AA, TalkBack |

---

## 6. Consolidated Release & Implementation Roadmap

| Release | Sprint / Phase | Platform Focus | Key Features Delivered |
| --- | --- | --- | --- |
| **Foundation** | Sprint 0 / P0 | Core & Both | Repository setup, CI/CD, design tokens, provider/licensing audit, spikes for UniFFI, Android Gemma 4 E2B, and IDX data sources |
| **`v0.1.0`** | Sprint 1–3 / P1 | Core + Desktop | Rust backend engine, SQLite/Parquet storage, IDX & Binance ingestion, Windows charting workstation, drawing tools, core technical indicators (TA-Lib parity), pattern detection |
| **`v0.2.0`** | Sprint 4 / P2–P3 | Core + Desktop | LQ45 & KOMPAS100 fundamental ingestion, banking ratios, peer ratings, IDX broker-summary Bandarmology phase engine & overlays |
| **`v0.3.0`** | Sprint 5 / P3 | Core + Desktop | Crypto L2 order-book imbalance, CVD, Heatmap DOM, OI/funding/LSR radar, social/news sentiment integration |
| **`v0.4.0`** | Sprint 6 / P2 | Core + Desktop | Composite multi-factor signal engine, versioned strategy configs, deterministic walk-forward Backtest Lab, automated paper-trading bots, risk limits, alerts |
| **`v0.5.0`** | Sprint 7 / P4 | Core + Desktop | Local ML regime models (Candle/ONNX), Windows Ollama + Gemma 4 E2B/E4B integration, RAG search, grounded financial research reports, DCF/Comps tooling |
| **`v0.6.0`** | Sprint 8 / P5 | Android APK | KMP + Jetpack Compose Android app, Rust UniFFI parity bridge, touch charting, Bandarmologi Explorer, Crypto MM Radar, offline cache, LiteRT-LM Gemma 4 E2B on-device inference |
| **`v1.0.0`** | Sprint 9 / P6 | Both Platforms | Forex adapter, security & prompt-injection hardening, accessibility/screenshot regression, full E2E verification, SBOM, signed Windows Installer (EXE/MSI) and Android APK/AAB |

---

## 7. Explicit v1 Non-Goals & Governance Guardrails

- [x] **No Live Order Execution:** Verified 0 live order endpoints across workspace (`docs/SECURITY_AUDIT.md`, `simulated: true` enforced in `crates/risk`).
- [x] **No Investment Advice Claims:** Deterministic decision-support framing, Bandarmology non-beneficial-owner disclaimers, and explicit abstain paths active across UI/reports.
- [x] **No Proprietary Code or Data Redistribution:** Clean-room implementation only (`referencesRepo.md`); zero licensed feeds or secrets committed (`0` static scan hits).

## Additional canonical acceptance gates
# Market Plus | Product requirements
Status: proposed baseline • 2026-12-06 • target v0.1.0–v1.0.0

## Purpose and scope
Local-first research workstation for IDX equities (LQ45/KOMPAS100), global equities, crypto and FX. Desktop Windows and Android share deterministic Rust analytics. Users: equity analyst, quant developer, independent researcher. Research and paper trading are default; no live execution in v1. No guarantee of profitability or optimal entry/exit. No subscription imposed by the application, but external data licensing and quotas remain.

## Requirements and acceptance
| ID | Priority | Capability | Acceptance evidence |
|---|---|---|---|
| R01 | P0 | Instrument master, watchlists, exchange calendar, historical OHLCV, streaming where entitled | Real provider ingestion; reconnect/gap recovery; UTC timestamps, exchange session labels; missing values visible |
| R02 | P0 | Candles, line, OHLC, zoom, crosshair, multi-timeframe, adjustable panes | 10k bars interactive; mobile pinch and pan; chart and table agree |
| R03 | P0 | SMA 20/30/45/50/200, EMA, RSI, MACD, stochastic, Bollinger, ATR, VWAP, OBV, ADX, Ichimoku, pivots | Explicit formula/version/parameters, warm-up nulls, golden parity tests against independent implementation |
| R04 | P0 | Trendline, horizontal level, channel, rectangle, Fibonacci, notes, undo/redo | Time/price anchored, persisted across sessions and zoom; mobile touch editing |
| R05 | P1 | Flag/pennant, triangle, double top/bottom, head-and-shoulders, Elliott-wave candidate labels, support/resistance | Explain rules, tolerance, confirmation time; no retrospective repainting; false-positive evaluation |
| R06 | P0 | Financial statements, annual/quarterly, YoY/QoQ, ratios, DCF, peers, historical index constituents | Original filing link/page, published_at and restatement history; accounting reconciliation; sector-specific templates |
| R07 | P1 | IDX broker summary/foreign flows, concentration, accumulation/distribution candidates | Licensed provider or authorized CSV; reconcile net volume/value; no broker-to-beneficial-owner attribution |
| R08 | P1 | Crypto order book/trades, spread, depth, imbalance, CVD, funding/open interest when available, sentiment | Snapshot+delta sequence check; exchange scope; freshness; sentiment source and uncertainty |
| R09 | P1 | Rules, signal screener, alerts, historical replay, paper bot | Buy/sell/hold/abstain evidence; closed-bar decisions; fees/slippage; no actual orders |
| R10 | P1 | Backtesting, walk-forward, benchmarks, risk, portfolio and trade journal | Point-in-time data; out-of-sample results; reproducible run manifest; drawdown, turnover, Sharpe, costs |
| R11 | P1 | Local AI research assistant, filing/news retrieval, report generation | Every factual claim links to evidence; abstain if unavailable; no write/execution tools; injection tests |
| R12 | P1 | ML feature pipeline and calibrated signal models | Temporal split with purge/embargo where needed, baseline comparison, model card, drift and calibration |
| R13 | P1 | Android watchlist, chart, research, signals, local inference; encrypted export/import | Core parity, offline cache, explicit sync conflict resolution; no secret in export |
| R14 | P0 | Settings, provider capabilities, diagnostics, data provenance | Entitlements, timestamps, error states, credential storage, rate-limit status |
| R15 | P1 | Analyst report export, reproducibility bundle | HTML/CSV/Markdown with citations, model/data/strategy versions and as-of timestamp |



# Delivery roadmap and gates
Each sprint is a proposed 1–2 week planning unit, not a promised duration. Exit requires actual evidence and no broken prior features.
| Sprint | Scope | Exit gate |
|---|---|---|
| 0 | Discovery, repo, data rights, threat model, skills lock, Figma IA, provider proof | Real public crypto sample + authorized IDX/FX access plan; CI baseline; ADRs |
| 1 | Rust domain, persistence, migrations, feed normalization, event replay | Real history, gap/reconnect tests, point-in-time queries |
| 2 | Desktop shell, design system, chart, drawing and watchlists | Real chart, persisted annotations, keyboard/accessibility, performance trace |
| 3 | Indicators and patterns, screener | Golden parity, causal pattern tests, multi-timeframe alignment |
| 4 | IDX fundamentals and broker flow | Real filing trace, ratios reconciled, licensed flow or explicitly blocked |
| 5 | Crypto and FX, sentiment data | Order-book sequence tests, venue-specific evidence, FX provider contract |
| 6 | Strategy DSL, backtest, portfolio/risk, paper bot | Reproducible report, fees and out-of-sample tests, kill switch |
| 7 | ML and local AI, evidence retrieval | Baseline comparison, calibration, citation and injection evaluation |
| 8 | KMP Android, Rust FFI, LiteRT-LM, offline/export | Device instrumentation, desktop parity, memory/thermal tests |
| 9 | Hardening, end-to-end integration, documentation and release | Windows installer/APK, SBOM, checksums, actual screenshots, no critical/high findings |

Release targets: v0.1.0 research/chart MVP (S0–3), v0.2.0 equity/flow (S4), v0.3.0 multi-asset (S5), v0.4.0 quant/paper (S6), v0.5.0 AI (S7), v0.6.0 Android (S8), v1.0.0 after S9 and evidence review. Version tags only after gates; no fake releases.


## Legacy phase crosswalk (S2)
| Source phase | Canonical sprint(s) |
|---|---|
| P0 foundations | 0 |
| P1 desktop core | 1–3 |
| P2 signals/backtest | 3, 6 |
| P3 flow/fundamentals | 4–5 |
| P4 sentiment/local AI | 5, 7 |
| P5 Android | 8 (FFI/device spike in 0) |
| P6 Forex/release | 5, 9 |
Do not treat legacy phases as a second schedule. Sprint 0 may revise sequencing through an ADR; no release until relevant gates pass.
