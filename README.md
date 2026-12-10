![Market Plus — quantitative market intelligence workstation for Windows and Android](assets/github-banner.png)

# Market Plus (`v2.8.0`)

**Local-first quantitative research workstation and Bloomberg Terminal-inspired analysis suite for Windows and Android.**

Market Plus brings together multi-asset price charting, deterministic technical and fundamental analysis, order-flow diagnostics, walk-forward strategy testing, 7-day and 20-day quantile forecasting, and an append-only Recommendation Journal inside one offline-capable desktop and mobile codebase. Every financial formula, risk rule, and storage invariant lives in a shared Rust core backed by local SQLite WAL storage.

Market Plus never routes live orders, holds custody of funds, or accepts API keys with trade, withdraw, or execution permissions.

---

## 1. Executive Overview & Cross-Platform Parity

Market Plus targets Indonesian equities (IDX), public cryptocurrency pairs, and foreign exchange pairs (`=X` and ECB reference rates) on both **Windows 10/11 (Tauri 2)** and **Android 10+ (Kotlin Multiplatform + Jetpack Compose)**. Rather than hiding missing upstream feeds behind synthetic numbers, missing values stay explicit (`N/A` or `Spread N/A on public M5`), delayed feeds show freshness labels, and AI consensus briefs abstain or fall back to verified deterministic facts whenever no local Ollama model is running.

### Sprint 2 Capability Parity Matrix (Desktop vs. Android)

| Capability Area | Windows Desktop (`Tauri 2 + React 19`) | Android (`KMP + Compose + UniFFI`) | Shared Rust Core Source |
|---|---|---|---|
| **Terminal Command Bar & Mnemonics** | `Ctrl/Cmd+K` ARIA `CommandBar` (`GP`, `DES`, `FC`, `BT`, `CMP`, `SCR`, `FA`, `N`, `AI`) | `MobileCommandBar` in `Research` (`MobileCommandParser`: `GP`, `FC`, `BT`, `BRIEF`/`AI`, `JRN`, `DES`) | `crates/application`, `crates/market-data` |
| **Interactive Chart & 10 Drawings** | Lightweight Charts 5 + Canvas overlay (`Trendline`, `HLine`, `VLine`, `Ray`, `Channel`, `Rect`, `Fib`, `Brush`, `Note`, `Measure`), magnet snap, UTC persistence, live WS `.update()` without pan snap-back | `InteractiveChartCanvas` with `MA`, `RSI(14)` sub-pane & `Vol` toggle chips, `"Latest →"` pan persistence across updates, pinch zoom, price/time axes, Wolfe `BUY`/`SELL` triangles, `DrawToolsSheet` | `crates/indicators`, `crates/patterns`, `crates/storage` |
| **Technical & Causal Patterns** | `20+` indicators (`SMA7/20/30/45/50`, `EMA`, `RSI`, `MACD`, `Stoch`, `BB`, `ATR`, `VWAP`) + causal Wolfe Wave & Signal Inspector | Same Rust indicator & causal pattern engine (`SMA`, `RSI(14)`, Wolfe markers) rendered on chart & Research cards | `crates/indicators`, `crates/patterns` |
| **IDX Fundamentals & Broker Flow** | `Fundamentals` ratios (`P/E`, `P/B`, `ROE`, `NIM`, `NPL`, `CAR`, `LDR`, `CASA`), DCF sensitivity grid, & `IDX Flow` (`HHI`, top buyers/sellers) | `IdxIntelligenceCard` (`P/E`, `P/B`, `ROE`, `Net Margin`, banking `NIM`/`NPL`/`CAR`/`LDR`/`CASA`, drivers, `HHI`, top buyers/sellers, foreign net & authorized CSV/JSON import) | `crates/fundamentals` (`v2.8.0`), `crates/flow` |
| **Crypto Microstructure & FX M5** | `Crypto & FX` Spot CVD (`aggTrades`), sequence-checked L2 order book, Gate perpetual stats, FX M5 setup & replay | `LiveCryptoCard` (CVD, L2 imbalance, Gate OI/funding) & `LiveForexCard` M5 setup in `Research` | `crates/flow`, `crates/market-data` |
| **Walk-Forward Quant Backtesting** | `Historical Test` (`BacktestPanel`) with IS/OOS splits, TOML/JSON presets, IDX `T+2`/ARA-ARB rules, `ExperimentManifest`, `CostBreakdown`, parameter sweep & Deflated Sharpe | `QuantBacktestSection` (presets, `180D`/`1Y`/`All` lookback, Fee/Slippage bps inputs, Return/CAGR/Sharpe/Win/MaxDD/ProfitFactor, Equity Curve canvas, expandable `Trade Log`) | `crates/strategy`, `crates/backtest` (`v2.8.0`) |
| **7D / 20D Quantile Forecasting** | `ForecastCard` (`q10`/`q50`/`q90` cards + accessible `<table>`), M0/M1 Promotion Gate, market calendar/regime/OOS metrics, matured ledger scoring | `QuantForecastSection` (`7D`/`20D`, M0/M1 Promotion Gate, calendar/regime/DirAcc/MAE, `"Past Results"` matured scoring) | `crates/forecast`, `crates/domain/idx_calendar.rs` |
| **News Sentiment & Signal Briefs** | `AiAnalystsPanel` (Technical, NewsSentiment, Risk, Synthesizer via loopback Ollama `127.0.0.1`), 100% numeric traceability, FTS5 corpus search, Obsidian `.md` memo export | `News & Sentiment` distribution bar (`Bullish`/`Neutral`/`Bearish` + catalyst drivers + clickable RSS links) + `Signal Breakdown` & `MarketBriefSection` (deterministic fallback) | `crates/retrieval`, `crates/storage` |
| **Recommendation Journal & Vault** | Immutable `recommendation_log` + conservative same-candle SL/TP evaluator, manual positions, Windows Credential Manager, AES-256-GCM export | Immutable `Journal` tab track record, manual position notes, Android Keystore AES-GCM vault, WorkManager 15m sync | `crates/storage`, `crates/market-data` |

---

## 2. Technology Stack & Framework Breakdown

All dependency versions below reflect the pinned manifests in [Cargo.toml](Cargo.toml), [apps/desktop/ui/package.json](apps/desktop/ui/package.json), [crates/ffi/Cargo.toml](crates/ffi/Cargo.toml), and [apps/mobile/gradle/libs.versions.toml](apps/mobile/gradle/libs.versions.toml).

| Layer | Technologies & Libraries | Version / Standard | Role in System |
|---|---|---|---|
| **Core Quant & Domain Engine** | Rust (`rustc` / `cargo`, Edition `2021`), `rust_decimal` `1`, `proptest` `1` | `2.8.0` (`ENGINE_VERSION = "2.8.0"`) | Point-in-time market rules, indicators, causal patterns, walk-forward backtester, quantile forecasts |
| **Local Persistence & Crypto** | `rusqlite` `0.41` (`bundled` SQLite + `WAL` + `FTS5` + `backup`), `aes-gcm` `0.10`, `pbkdf2` `0.12`, `hmac` `0.12`, `sha2` `0.10` | Migrations `0001`–`0005` | Immutable logs (`recommendation_log`, `forecast_ledger`), FTS5 search, AES-256-GCM bundle exports |
| **Networking & Market Feeds** | `reqwest` `0.12` (`rustls-tls`), `tokio` `1`, `tokio-tungstenite` `0.26` | Outbound URL Allowlist | Binance Vision REST/WS (`data-api.binance.vision`), Gate.io fallback, Yahoo Finance, Frankfurter ECB, RSS |
| **Desktop Host & Frontend** | Tauri `2` (`@tauri-apps/cli` `^2.13.0`, `@tauri-apps/api` `^2.9.0`), React `19`, TypeScript `^5.7.2`, Vite, TradingView `lightweight-charts` `^5.0.0`, custom WCAG 2.2 AA CSS (`tokens.css`) | `2.8.0` (`x64` NSIS installer) | Resizable multi-pane workstation, WebSocket chart streaming, Canvas drawing overlay, Bento terminal grid |
| **Android Client & FFI Bridge** | Kotlin Multiplatform (`2.1.10`), Android Gradle Plugin (`8.13.2`), Jetpack Compose BOM (`2025.02.00`), Material 3, AndroidX WorkManager (`2.10.0`), UniFFI (`0.28` / JNA `5.14.0`) | `versionCode 280`, `versionName "2.8.0"` (`minSdk 29`, `targetSdk 35`) | Shared KMP state models (`commonMain`), `arm64-v8a` & `x86_64` `.so` bindings, touch charting, Keystore secrets |
| **Local AI & Research Sidecar** | Loopback Ollama (`http://127.0.0.1:11434`, `gemma4:e2b`), `Android OnDeviceInferenceAdapter`, Python (`research/`) + LightGBM / Ruff parity scripts | Loopback-only (`:cloud` tags rejected) | Multi-role consensus synthesis constrained to ID-tagged `FactBundle` numbers; offline deterministic parity |
| **Testing & Quality Tooling** | Cargo test & Clippy (`-D warnings`), Vitest `^5.1.2`, ESLint `^9.18.0`, Playwright Core `^1.65.2`, Gradle Lint & Unit Tests, SPDX 2.3 SBOM generator | Zero-mock CI guard | Automated parity, lookahead canaries, WCAG contrast check (`>= 4.5:1`), E2E browser responsiveness |

---

## 3. System Architecture

Market Plus isolates upstream I/O, local storage, quantitative math, and UI presentation inside strict unidirectional layers. Desktop (Tauri IPC) and Android (UniFFI) both drive the exact same `MarketPlusEngine` facade in [crates/application](crates/application/src/lib.rs).

```mermaid
flowchart TD
  subgraph Feeds["External Market Data & Authorized Inputs"]
    direction LR
    CryptoFeed["Binance Vision REST/WS & Gate.io Fallback"]
    EqFxFeed["Yahoo Finance (.JK / =X) & Frankfurter ECB"]
    NewsFeed["Yahoo / CoinTelegraph RSS & F&G"]
    AuthCsv["Authorized CSV / JSON (IDX Filings & Broker Summary)"]
  end

  subgraph Core["Shared Rust Engine (15 Workspace Crates)"]
    Ingest["crates/market-data (TET Traits, URL Allowlist, Circuit Breaker, Vault Secrets)"]
    Store["crates/storage (SQLite WAL, Migrations v1-v5, FTS5 Index, AES-256-GCM)"]
    Quant["crates/{domain, indicators, patterns, fundamentals, flow, strategy, backtest, forecast, ml, risk}"]
    AI["crates/retrieval (ReadOnlyAnalystTool, Prompt Guard, Numeric Traceability, Loopback Ollama)"]
    Facade["crates/application (MarketPlusEngine Facade)"]
  end

  subgraph Targets["Native Platform Applications"]
    IPC["apps/desktop/src-tauri (Tauri 2 CSP Commands & Event Stream)"]
    DesktopUI["apps/desktop/ui (React 19 + Lightweight Charts 5 + Canvas Drawings)"]
    FFI["crates/ffi (UniFFI 0.28 Kotlin Bindings: arm64-v8a / x86_64)"]
    MobileUI["apps/mobile (KMP Shared State + Jetpack Compose Material 3)"]
  end

  Feeds --> Ingest
  Ingest --> Store
  Store --> Facade
  Quant --> Facade
  AI --> Facade
  Facade --> IPC --> DesktopUI
  Facade --> FFI --> MobileUI
```

### Architectural Guarantees
- **Single Mathematical Truth**: Indicator arrays, Wolfe Wave detections, `T+2`/ARA-ARB fills, quantile forecasts, and recommendation grading run strictly in Rust (`<= 0.1%` verified against Python reference tests). TypeScript and Kotlin only format and render.
- **No-Mock Runtime Guard**: Production directories (`crates/`, `apps/desktop/src-tauri/src`, `apps/desktop/ui/src`, `apps/mobile/.../commonMain`, `.../main`) are scanned by [scripts/no-mock-guard.sh](scripts/no-mock-guard.sh) in CI to block synthetic or placeholder feeds.
- **Read-Only Credential Enforcement**: API key registration validates scope metadata and denies keys carrying trade, withdraw, margin, or order-routing permissions; network requests are restricted to an explicit host allowlist in [crates/market-data/src/allowlist.rs](crates/market-data/src/allowlist.rs).

---

## 4. Entity Relationship Diagram (ERD)

The local SQLite WAL schema spans forward-only migrations [0001_initial_schema.sql](migrations/0001_initial_schema.sql) through [0005_quant_terminal_and_forecast.sql](migrations/0005_quant_terminal_and_forecast.sql). See [DATABASE.md](DATABASE.md) for table-level storage invariants and point-in-time (`available_ts <= decision_ts`) revision filtering rules.

```mermaid
erDiagram
  PROVIDER {
    TEXT id PK
    TEXT name
    TEXT entitlement
    TEXT delay_label
    INTEGER retention_days
  }
  INSTRUMENT {
    TEXT id PK "venue:symbol:class:ccy"
    TEXT venue
    TEXT symbol
    TEXT asset_class
    TEXT tick_size
    TEXT lot_size
    TEXT timezone
  }
  BAR {
    TEXT instrument_id PK,FK
    TEXT interval PK
    INTEGER open_ts PK
    TEXT provider_id PK
    INTEGER revision PK
    TEXT open
    TEXT high
    TEXT low
    TEXT close
    TEXT volume_kind
  }
  FILING {
    TEXT id PK
    TEXT instrument_id FK
    TEXT period_end
    INTEGER published_ts
    TEXT source_url
  }
  FACT {
    TEXT filing_id PK,FK
    TEXT concept PK
    TEXT dimension PK
    TEXT period_start PK
    TEXT period_end PK
    TEXT value
  }
  BROKER_FLOW {
    TEXT instrument_id PK,FK
    TEXT provider_id PK
    TEXT session_date PK
    TEXT broker_code PK
    TEXT segment PK
    TEXT investor_type PK
    INTEGER available_ts
  }
  ORDERBOOK_EVENT {
    TEXT venue PK
    TEXT instrument_id PK,FK
    INTEGER sequence PK
    TEXT session_id PK
    TEXT side PK
    TEXT price PK
  }
  DOCUMENT {
    TEXT id PK
    TEXT title
    TEXT source_url
    INTEGER published_ts
    TEXT summary_text
  }
  SENTIMENT {
    TEXT document_id PK,FK
    TEXT model_version PK
    REAL score
    REAL uncertainty
  }
  SIGNAL {
    TEXT id PK
    TEXT instrument_id FK
    TEXT strategy_version
    INTEGER as_of
    TEXT direction
    INTEGER score
    TEXT invalidation_price
  }
  SIGNAL_EVIDENCE {
    TEXT signal_id PK,FK
    TEXT evidence_id PK
    INTEGER available_ts
    TEXT explanation
  }
  RECOMMENDATION_LOG {
    TEXT id PK "append-only trigger"
    TEXT instrument_id FK
    TEXT signal_id
    INTEGER issued_as_of_ts
    REAL entry_low
    REAL stop_loss
    REAL tp1
  }
  RECOMMENDATION_EVAL {
    TEXT rec_id PK,FK
    TEXT status
    REAL realized_r
    INTEGER same_candle_ambiguous
  }
  MANUAL_POSITION {
    TEXT id PK
    TEXT instrument_id FK
    TEXT side
    REAL entry_price
    REAL qty
    TEXT status
  }
  DRAWING {
    TEXT id PK
    TEXT instrument_id FK
    TEXT interval
    TEXT drawing_type
    TEXT anchors_json
    INTEGER hidden
    INTEGER locked
  }
  FORECAST_LEDGER {
    TEXT id PK "append-only trigger"
    TEXT instrument_key
    INTEGER horizon_days
    INTEGER as_of_ts
    INTEGER maturity_ts
    REAL q10_ret
    REAL q50_ret
    REAL q90_ret
  }
  FORECAST_EVALUATIONS {
    TEXT forecast_id PK,FK
    REAL realized_price
    REAL realized_log_ret
    INTEGER in_80_band
    REAL pinball_q50
  }
  BACKTEST_RUNS {
    TEXT run_id PK
    TEXT instrument_key
    TEXT strategy_id
    TEXT config_hash
    TEXT data_hash
    TEXT engine_version
  }
  BACKTEST_TRIALS {
    TEXT sweep_id PK
    TEXT instrument_key
    TEXT strategy_id
    REAL best_sharpe
    REAL deflated_sharpe
  }
  WORKSPACE_LAYOUTS {
    TEXT layout_id PK
    TEXT name
    TEXT tiles_json
  }
  WATCHLIST_ITEM {
    TEXT watchlist_id PK
    TEXT instrument_id PK,FK
    INTEGER sort_order
  }
  ALERT_RULE {
    TEXT id PK
    TEXT instrument_id FK
    TEXT condition_type
    TEXT threshold
  }

  INSTRUMENT ||--o{ BAR : stores
  INSTRUMENT ||--o{ FILING : publishes
  FILING ||--o{ FACT : reports
  INSTRUMENT ||--o{ BROKER_FLOW : logs
  INSTRUMENT ||--o{ ORDERBOOK_EVENT : snapshots
  DOCUMENT ||--o{ SENTIMENT : annotates
  INSTRUMENT ||--o{ SIGNAL : evaluates
  SIGNAL ||--o{ SIGNAL_EVIDENCE : backs
  INSTRUMENT ||--o{ RECOMMENDATION_LOG : audits
  RECOMMENDATION_LOG ||--o| RECOMMENDATION_EVAL : grades
  INSTRUMENT ||--o{ MANUAL_POSITION : tracks
  INSTRUMENT ||--o{ DRAWING : persists
  INSTRUMENT ||--o{ WATCHLIST_ITEM : pins
  INSTRUMENT ||--o{ ALERT_RULE : watches
  FORECAST_LEDGER ||--o| FORECAST_EVALUATIONS : scores
```

---

## 5. End-to-End User Flows

### Flow A — Terminal Command & Multi-Market Intelligence

```mermaid
flowchart LR
  U["User enters command (Ctrl+K or Mobile Command Bar)\ne.g. BBCA.JK GP | BTCUSDT FC 20 | IDX BT sma-cross"] --> Parse["CommandParser parses symbol + mnemonic + arg"]
  Parse --> Resolve["ensure_instrument() resolves symbol in SQLite & provider catalog"]
  Resolve --> Dispatch{Mnemonic Route}
  Dispatch -->|GP| ChartView["Open Interactive Chart + Signal Inspector"]
  Dispatch -->|DES| Bento["Open Terminal Session Overview"]
  Dispatch -->|FC 7 or 20| Forecast["Run M0/M1/M2/M3 Quantile Forecast + Promotion Gate"]
  Dispatch -->|BT preset| Backtest["Run Walk-Forward Backtest (T+2, ARA/ARB, Fees)"]
  Dispatch -->|AI| Analysts["Build FactBundle -> Loopback Ollama or Deterministic Fallback"]
```

### Flow B — Interactive Charting, Live Streaming & Causal Signal Verification

```mermaid
sequenceDiagram
  actor Analyst
  participant UI as ChartWorkspace / Compose Canvas
  participant Engine as Rust MarketPlusEngine
  participant Feed as Binance WS / Yahoo / Gate.io

  Analyst->>UI: Select symbol + timeframe (1m..1M) or range (1D..All)
  UI->>Engine: refresh_bars_range() + calculate_indicators() + detect_patterns()
  Engine->>Feed: Fetch verified OHLCV + store in SQLite WAL
  Feed-->>Engine: Live kline tick ("market:kline-update")
  Engine-->>UI: Stream updated bar (mainAndVolumeSync)
  Note over UI: Incremental series.update() preserves savedLogicalRangeRef;<br/>overlays/BUY W5/SELL W5 markers tail-align via refLen offset
  Analyst->>UI: Draw Trendline / Channel / Fib -> drag anchor
  UI->>Engine: save_drawing() with UTC {ts, price} anchors
```

### Flow C — Quantitative Backtesting & Quantile Forecasting Pipeline

```mermaid
flowchart TD
  Bars["Recorded Real Bars (available_ts <= decision_ts)"] --> Split["Chronological Purged Walk-Forward Folds (embargo >= horizon)"]
  Split --> BT["Event-Driven Backtest (Next-Bar Open, IDX T+2, ARA/ARB, Zero-Vol Reject)"]
  BT --> Sweep["Parameter Sweep + Deflated Sharpe Warning + Cost Sensitivity (0.5x/1x/2x)"]
  Sweep --> Ledger["Persist backtest_runs & ExperimentManifest hashes"]

  Split --> FC["Feature Extractor (<=30 Causal Features) -> M0, M1, M2, M3"]
  FC --> Gate{"Promotion Gate\n>=8 folds & 90% Bootstrap CI > 0 vs M0+M1\n& Coverage in 70%-90%"}
  Gate -->|Pass| Promoted["Serve Candidate Model Band"]
  Gate -->|Fail| Baseline["Serve M1 EWMA Student-t ('baseline, no edge detected')"]
  Promoted --> FLog["Append to immutable forecast_ledger -> Score after maturity_ts"]
  Baseline --> FLog
```

### Flow D — Cross-Platform Desktop ↔ Android Encrypted Workflow

```mermaid
flowchart LR
  Desktop["Windows Desktop Workstation"] -->|"Analyze & Annotate (SQLite WAL)"| Log["recommendation_log & drawings (UTC timestamps)"]
  Log -->|"Settings -> Export Encrypted Bundle (AES-256-GCM, PBKDF2)"| Bundle["Portable .json Bundle (Secrets Excluded)"]
  Bundle -->|"Import into Mobile / Second PC"| Android["Android Client (KMP + Jetpack Compose)"]
  Android -->|"Evaluate setups & forecasts on the go"| Journal["Journal Track Record & Alert Notifications"]
```

---

## 6. Menu-by-Menu Visual Flow & Verified Screenshots

Desktop screenshots below were captured cleanly at `1280×800` from the `v2.7.0` React production bundle via [tests/e2e/capture-readme-screenshots.mjs](tests/e2e/capture-readme-screenshots.mjs). Android screenshots come directly from physical **Samsung Galaxy S20 Ultra** hardware (`RRCN3008VYE`).

### Desktop Application (`Market Plus — Quantitative Research Workstation`)

#### 1. `Terminal`
![Desktop Terminal View](docs/assets/screenshots/desktop/01-terminal.png)
- **Purpose**: Single-workspace executive launchpad uniting quantile projections, active session summary, and multi-role local AI synthesis.
- **Key Capabilities**: `Quantile Forecast` (`7D` / `20D` toggle, M0/M1 baseline Promotion Gate status badge, `MAE`/`RMSE`/`MASE`/directional accuracy, accessible tabular breakdown, and `Check Past Results`), reorderable `BentoGrid` layout persisted in `workspace_layouts`, `Session Overview`, and local `AI Research Consensus` with Obsidian `.md` memo export.
- **User Action Flow**: Select horizon (`7D` or `20D`) -> click `Run 20D Forecast` -> verify Promotion Gate status and OOS metrics -> click `Run Multi-Role Analysts` to synthesize grounded `FactBundle` evidence or `Export Obsidian Memo (.md)`.

#### 2. `Chart` + `Signal Inspector`
![Desktop Chart and Signal Inspector](docs/assets/screenshots/desktop/02-chart.png)
- **Purpose**: Primary TradingView-style charting cockpit with synchronized deterministic verdict inspection and causal pattern attribution.
- **Key Capabilities**: Multi-timeframe (`1m`–`1M`) and range (`1D`–`All`) bar loading, Candlesticks / OHLC / Line styles, `MA7/20/30/45/50`, Bollinger Bands, Volume histogram, `RSI(14)` / `MACD` / `Stoch(14,3)` panes, 10 TradingView drawing tools with UTC anchor persistence, replay scrubber, `"Jump to Latest →"` historical pan anchor, and 4-tab `Signal Inspector` (`Technical`, `Fundamental`, `Flow`, `AI`) plus inline glossary `?` popovers.
- **User Action Flow**: Switch timeframe or pan into historical sessions without losing overlays or resetting the camera -> annotate S/R or trendlines on canvas -> click `Explain Signal` or `Export Report (MD)` in the inspector.

#### 3. `Markets` (Light & Dark Themes)
| Light Mode (`1280×800`) | Dark Mode (`1280×800`) |
|---|---|
| ![Desktop Markets Light](docs/assets/screenshots/desktop/03-markets.png) | ![Desktop Markets Dark](docs/assets/screenshots/desktop/03b-markets-dark.png) |

- **Purpose**: Global symbol management, live provider connection telemetry, and authorized IDX CSV/JSON filing/broker-flow import.
- **Key Capabilities**: Watchlist & tracked instruments table with tabular quotes, connection health banners for public crypto/IDX/FX feeds, global `Ctrl+K` / `/` symbol search, IDX WIB market calendar status, and local file import dropzone.
- **User Action Flow**: Filter left watchlist (`All`, `IDX`, `Crypto`, `FX`) or search provider catalogs -> refresh prices -> import authorized IDX daily OHLCV, financial statements, or broker summary files.

#### 4. `Screener`
![Desktop Screener](docs/assets/screenshots/desktop/04-screener.png)
- **Purpose**: Cross-asset momentum, RSI, moving-average alignment, pattern detection, and threshold alert evaluation.
- **Key Capabilities**: Filter by market (`All markets`, `IDX`, `Crypto`, `FX`), sort (`Top gainers`, `Signal alignment`, `RSI extremes`), inspect latest causal patterns (`Wolfe Wave Bullish`, `Ascending Triangle`), and manage `Price & Signal Alerts`.
- **User Action Flow**: Pick asset scope and ranking -> click `Run Screener` -> click any symbol row to pivot Chart and Signal Inspector cleanly onto that instrument.

#### 5. `Fundamentals`
![Desktop Fundamentals](docs/assets/screenshots/desktop/05-fundamentals.png)
- **Purpose**: Fundamental research workspace tailored for Indonesian equities (`IDX`) and banking sector metrics.
- **Key Capabilities**: `Live Equity Research` combining daily technical levels with fundamental ratings, sector-aware bank ratios (`P/E`, `P/B`, `ROE`, `NIM`, `NPL`, `CAR`, `LDR`, `CASA`, `OCF/NI`), balance-sheet reconciliation status, and interactive 5-year `DCF Sensitivity Grid`.
- **User Action Flow**: Select an IDX equity such as `BBCA` -> click `Load Live Research` -> review reconciled filing drivers and compute intrinsic per-share sensitivity under custom cash flow, growth, and WACC inputs.

#### 6. `IDX Flow`
![Desktop IDX Flow](docs/assets/screenshots/desktop/06-idx-flow.png)
- **Purpose**: Institutional concentration and foreign/domestic net-flow analysis built strictly from authorized IDX broker summary imports.
- **Key Capabilities**: Top buyers and sellers table (`Broker`, `Type`, `Buy Value`, `Sell Value`, `Net Value`), `Bandarmology Score`, `Skew3`/`Skew5`, `HHI Concentration`, foreign net value, and explicit heuristic proxy disclaimer (`ADR-007`).
- **User Action Flow**: Import authorized IDX broker summary `.csv`/`.json` -> open `IDX Flow` -> evaluate top-3/top-5 concentration and foreign vs. domestic flow skew without fabricated live API claims.

#### 7. `Crypto & FX`
![Desktop Crypto and FX](docs/assets/screenshots/desktop/07-crypto-fx.png)
- **Purpose**: Spot microstructure analytics for cryptocurrencies alongside intraday 5-minute (`M5`) setup and historical replay for FX pairs.
- **Key Capabilities**: Spot aggressor Cumulative Volume Delta (`aggTrades`), sequence-checked Level 2 depth (`Fetch Live Depth`), Gate.io perpetual open interest and funding rate, Wyckoff phase accumulation/distribution shelves, and honest FX M5 spread reporting (`Spread N/A on public M5` when keyless).
- **User Action Flow**: Click `Analyze LTCUSDT` (or active crypto pair) for CVD & liquidity zones -> click `Run USDJPY M5` / `Run EURUSD M5` for intraday pip stops, targets, and 5-minute historical replay stats.

#### 8. `Settings`
![Desktop Settings](docs/assets/screenshots/desktop/08-settings.png)
- **Purpose**: Local security vault, cache hygiene, workspace preferences, encrypted backup export, and lab feature flags.
- **Key Capabilities**: Windows Credential Manager key entry enforcing read-only validation, auto-refresh timer & >365-day cache pruning, passphrase-protected `AES-256-GCM` backup export (excluding secrets), workspace diagnostics, and modular toggles for `More / Labs` (`labs.backtest`, `labs.sentiment`, and `labs.paperTrading` permanently locked OFF).
- **User Action Flow**: Store optional read-only keys (`idx_licensed_api_key`, `twelvedata_api_key`, `oanda_v20_api_key`) -> test provider connections -> export an encrypted workspace bundle for cross-device transfer.

#### 9. `More / Labs` (`Historical Test`, `Compare`, `Sentiment`, `Assistant`, `Journal`)
| `Historical Test` (`BacktestPanel`) | `Recommendation Journal` (`JournalPanel`) |
|---|---|
| ![Desktop Historical Test](docs/assets/screenshots/desktop/09-more-labs.png) | ![Desktop Recommendation Journal](docs/assets/screenshots/desktop/09b-journal.png) |

- **Purpose**: Reproducible strategy validation (`Historical Test`), multi-symbol relative performance (`Compare`), FTS5 news sentiment (`Sentiment`), grounded Q&A (`Assistant`), and an immutable signal accountability ledger (`Journal`).
- **Key Capabilities**: 70/30 chronological IS/OOS splits, declarative strategy presets with IDX `T+2` settlement and `ARA/ARB` rules, Deflated Sharpe parameter sweeps, Calibrated Rust ML `ModelCard`, append-only `recommendation_log` evaluated conservatively on subsequent closed bars (`tp1_hit`, `stop_hit`, same-candle `-1.0R`), and manual personal trade note tracking.
- **User Action Flow**: Expand `More / Labs` -> run `Run Historical Test` or `Run Preset` sweep -> inspect `Journal` hit rate and expectancy (`R` multiple) across real market outcomes.

---

### Android Application (`Kotlin Multiplatform + Jetpack Compose`)

Android `v2.8.0` (`versionCode 280`) screenshots below were captured live on `codex_psikotes_api33` (`1080x2340`, `ADB_FATAL_COUNT=0`) against real Binance Spot & Yahoo Finance endpoints (physical Samsung Galaxy S20 Ultra `RRCN3008VYE` preserves its release-signed `v2.5.0` installation pending the external `MARKETPLUS_KEYSTORE_PATH` release certificate).

| `Markets` | `Chart` (MA + RSI + Vol) | `Research` (`BBCA` Setup) | `Journal` | `Settings` |
|---|---|---|---|---|
| ![Android Markets](docs/assets/screenshots/android/01-markets.png) | ![Android Chart](docs/assets/screenshots/android/02-chart.png) | ![Android Research](docs/assets/screenshots/android/03-research.png) | ![Android Journal](docs/assets/screenshots/android/04-journal.png) | ![Android Settings](docs/assets/screenshots/android/05-settings.png) |
| Live crypto & IDX quotes, `PullToRefreshBox`, `>=48dp` chips | Candlesticks, MA20/30/45, Volume, `RSI(14)`, `"Latest →"` pan retention | Entry/SL/TP1/TP2/`R`, humanized drivers, zero nag banners | Track record, `Personal Exposure Summary`, immutable log | Dark/Light toggle, EN/ID, WorkManager, Android Keystore |

#### Android Deep-Workflow Captures (`v2.8.0`)

| `IDX Intelligence` | `On-Device Backtest` (Equity Curve) | `Expandable Trade Log` | `News & Sentiment` (`BTCUSDT`) |
|---|---|---|---|
| ![IDX Intelligence](docs/screenshots/android/android-idx-intelligence.png) | ![Android Backtest Equity Curve](docs/screenshots/android/android-backtest-equity.png) | ![Android Trade Log](docs/screenshots/android/android-backtest-trades.png) | ![Android News Sentiment](docs/screenshots/android/android-news-sentiment.png) |
| `P/E`, `P/B`, `ROE`, banking metrics, & authorized broker import | Configurable lookback, fee/slippage bps, 7 metrics, native Equity Curve | Expandable `Trade Log` with comma-formatted PnL & fees | `Bullish`/`Neutral`/`Bearish` bar, catalysts & clickable RSS links |

---

## 7. End-to-End Full-Stack Development & Delivery Workflow

### Prerequisites
- **Rust toolchain**: `rustc` + `cargo` (Edition 2021) + targets `aarch64-linux-android` and `x86_64-linux-android` for mobile FFI.
- **Node.js & npm**: Node `20+` / `24+` with Edge/Chromium installed for Playwright UI E2E checks.
- **Android SDK & NDK**: `ANDROID_HOME` configured with SDK `35` and NDK `27.0.12077973` (used in [scripts/build-android-ffi.ps1](scripts/build-android-ffi.ps1)).
- **Optional Local Tools**: Local Ollama server (`127.0.0.1:11434`, `gemma4:e2b`) for local LLM synthesis; Python `3.12` / `uv` in [research/](research/README.md) for offline LightGBM quantile training parity.

### Local Development & Migrations
Migrations in [migrations/0001_initial_schema.sql](migrations/0001_initial_schema.sql) through [migrations/0005_quant_terminal_and_forecast.sql](migrations/0005_quant_terminal_and_forecast.sql) apply automatically in forward-only transactional order whenever `MarketPlusEngine::open(db_path)` initializes SQLite.

```powershell
# Desktop dev mode (Vite + Tauri hot reload)
cd apps/desktop/ui
npm ci
npm run dev

# Or run full Tauri desktop app in dev mode from apps/desktop/src-tauri
..\ui\node_modules\.bin\tauri.cmd dev
```

### Testing & Quality Gates (`TEST_PLAN.md` & `QUALITY_GATES.md`)

```powershell
# 1. Rust formatting, strict clippy, and full 15-crate workspace tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. Security, zero-mock, allowlist, license, and WCAG 2.2 AA gates
bash scripts/no-mock-guard.sh
node scripts/check-allowlist-and-licenses.mjs
python scripts/secret_scan.py
node scripts/check-contrast.mjs

# 3. Desktop UI lint, typecheck, unit tests, production build & Playwright E2E
cd apps/desktop/ui
npm run lint
npm run typecheck
npm test
npm run build
npm audit
cd ../../..
node tests/e2e/desktop-ui.mjs

# 4. Android UniFFI cross-compile, KMP unit tests & Android Lint
.\scripts\build-android-ffi.ps1
cd apps/mobile
.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :shared:lintDebug :androidApp:lintDebug --no-daemon
```

### Release Packaging (Windows & Android)

```powershell
# Windows x64 NSIS Installer (target/release/bundle/nsis/Market Plus_2.8.0_x64-setup.exe)
cd apps/desktop/src-tauri
..\ui\node_modules\.bin\tauri.cmd build --bundles nsis

# Android Debug & Release APKs (apps/mobile/androidApp/build/outputs/apk/)
# Set MARKETPLUS_KEYSTORE_PATH, MARKETPLUS_KEYSTORE_PASS, MARKETPLUS_KEY_ALIAS, MARKETPLUS_KEY_PASS for signed release builds
cd apps/mobile
.\gradlew.bat :androidApp:assembleDebug :androidApp:assembleRelease --no-daemon

# SPDX 2.3 SBOM generation
cd ../..
node scripts/gen-release-meta.mjs dist/release
```

---

## 8. Roadmap & Release History

| Milestone | Release Tag | Highlights |
|---|---|---|
| **Sprint 1 (Foundation & Daily-Driver Recovery)** | `v2.0.0` – `v2.5.0` | Retired paper trading execution; forward-only SQLite schemas (`0001`–`0004`); Binance Vision WS + Gate fallback + Yahoo `.JK`/`=X` + ECB feeds; 10-tool Canvas & Compose drawings; dual-level bilingual concept help; Vitest 5 modularization; verified on Windows 11 & Samsung Galaxy S20 Ultra |
| **Sprint 2 Core (Quant Terminal & Forecast Engine)** | `v2.6.0` | `Ctrl+K` ARIA `CommandBar` mnemonics; Bento workspace grid; declarative TOML/JSON strategies; IDX `T+2`/ARA-ARB backtester & Deflated Sharpe sweeps; 7D/20D probabilistic quantile forecasts with M0/M1 Promotion Gate; multi-role loopback Ollama analysts (`FactBundle`); migration `0005` |
| **Sprint 2 Complete (Desktop Parity & Chart Polish)** | `v2.7.0` | Fixed Desktop timeframe/range indicator retention (`alignSeriesPoints`) & historical pan stability (`Jump to Latest →`); decluttered single-line topbar & Bento UI; initial Android Sprint 2 bindings; menu-by-menu documentation & `DATABASE.md` ERD sync |
| **Android Sprint 2 Overhaul & Live Verification** | `v2.8.0` | Full Android parity & UI polish: `InteractiveChartCanvas` `MA`/`RSI(14)`/`Vol` toggles + `"Latest →"` pan persistence, `IdxIntelligenceCard` (banking ratios + broker flow), `QuantBacktestSection` (lookback/fee/slippage, Equity Curve canvas, Trade Log), `News & Sentiment` distribution bar + clickable RSS links, `PullToRefreshBox`, deleted offline/model nag banners, and live emulator `v2.8.0` verification (`0` crashes) |

See [CHANGELOG.md](CHANGELOG.md) for per-version notes and [ROADMAP.md](ROADMAP.md) for remaining external credential and code-signing items.
