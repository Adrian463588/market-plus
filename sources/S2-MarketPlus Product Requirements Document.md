# MarketPlus: Product Requirements Document

**Working title:** MarketPlus (rename freely) · **Version:** 0.1 draft · **Date:** 6 December 2026 · **Author:** Reyna · **Status:** Draft for review

> **Disclaimer.** MarketLens is a research and analytics tool. Signals are decision support, not investment advice. Version 1 does not place real orders.

## 0. Reading notes

- **Model name.** I read "Gemma 4 E2B8" as **Gemma 4 E2B**, Google's "effective 2B" edge model (text and image input, 128K context, Apache 2.0). Ollama runs it as `gemma4:e2b`.
- **Verified vs assumed.** Items marked *(verified)* were checked against live sources while writing this PRD (December 2026). Items marked *(re-verify)* come from general knowledge and must be checked before you depend on them. The reference-repo table in section 15 uses the same marking.
- **Not done in this document.** The GitHub repository is not created, no skills or MCP servers are installed, and no code is built or tested here. Section 16 is the ready-to-execute plan for those steps.
- **Assumptions.**
  - A1: MVP markets are IDX equities and major crypto pairs. Forex arrives later because it has no central volume.
  - A2: Local-first. No cloud backend; user data stays on the device.
  - A3: Data providers are "bring your own key" adapters. The repo never redistributes licensed market data.
  - A4: Paper trading only in v1. No broker order routing.
  - A5: One author, so scope is phased and every phase must end in something demonstrable.

## 1. Overview

### 1.1 Problem

Retail traders and junior analysts in Indonesia juggle a charting site, a broker app, a spreadsheet of financial ratios, and Telegram groups to judge whether a stock is being accumulated or distributed. Existing tools are closed (TradingView's engine, MetaTrader's signal system), paywalled at the useful tiers, and none combine technical analysis, fundamentals, IDX broker-summary flow, and sentiment into one explainable signal.

### 1.2 Vision

An open, local-first analysis workstation: a TradingView-style chart with drawing tools, a library of open indicators, automated signal bots, and a market-flow view that shows who is accumulating or distributing. Every signal must be explainable and backtestable.

### 1.3 Product summary

| Item | Description |
| --- | --- |
| Platforms | Windows desktop (Rust core) and Android (Kotlin Multiplatform, Jetpack Compose) |
| Markets | IDX stocks (LQ45, Kompas100 first), crypto, forex |
| Analysis | Technical, fundamental, broker-flow (market-maker proxy), sentiment |
| AI | Local models only: Gemma 4 E2B through Ollama on Windows, on-device Gemma 4 E2B or equivalent on Android |
| Output | Explainable buy/sell/neutral signals with a score, factor breakdown, and backtest evidence |
| Design | Clean, minimal, pastel palette, WCAG 2.2 AA text contrast |

### 1.4 Personas

| Persona | Needs |
| --- | --- |
| **Dewi, IDX swing trader** | Fast chart, MA20/30/45 alignment, S&R, broker accumulation view, alerts on her watchlist |
| **Raka, crypto trader** | Multi-exchange charts, funding and order-flow proxies, sentiment, bot signals |
| **Anika, analyst reviewing a portfolio project** | Clear architecture, reproducible backtests, honest limits, clean repo |
| **Contributor** | Easy build, documented module boundaries, good first issues |

### 1.5 Success metrics

| Area | Metric | Target |
| --- | --- | --- |
| Product | Time from launch to first rendered chart (cached data) | under 3 s cold start on a mid-range laptop |
| Product | Signal explanation shows every contributing factor | 100% of signals |
| Engineering | Line coverage on core crates and shared Kotlin modules | 90% or higher |
| Engineering | Indicator outputs match TA-Lib golden vectors | within 1e-9 for deterministic indicators |
| Portfolio | Reproducible backtest report with out-of-sample results | published in the repo with a seed and a data manifest |
| Quality | Crash-free sessions on Android | 99.5% or higher in beta |

## 2. Goals and non-goals

**Goals**

1. One deterministic, explainable signal engine shared by desktop and mobile.
2. An open chart with professional drawing tools and indicators.
3. IDX-specific market-flow analysis from broker summary data.
4. Local AI for explanation and sentiment, never for the buy/sell decision itself.
5. Engineering evidence that a reviewer can verify: tests, benchmarks, CI, ADRs.

**Non-goals (v1)**

- Live order execution or custody of funds.
- Cloud accounts, social features, or copy trading.
- Claiming predictive accuracy. The product reports measured backtest statistics and their limits.
- Reproducing any proprietary platform's code or assets.

## 3. Scope and phasing

The full wish list is too large for one release. Each phase ends in a demo and a tagged release.

| Phase | Scope | Exit criteria |
| --- | --- | --- |
| **P0 Foundations** | Repo, CI, design tokens, three spikes: Rust-to-Kotlin bindings, Gemma E2B on Android, IDX data feasibility | Each spike recorded as an ADR with a go/no-go |
| **P1 Desktop core** | Tauri shell, data layer (IDX end-of-day plus Binance), chart, core indicators, drawings | Usable chart; golden-vector tests green |
| **P2 Signals and backtest** | Composite signal engine, MA alignment, S&R, flag pattern, backtester, alerts | Reproducible backtest report on an LQ45 subset plus BTC and ETH |
| **P3 Flow and fundamentals** | Broker accumulation/distribution, fundamental rating for LQ45 and Kompas100 | Flow and fundamental scores appear in the signal breakdown |
| **P4 Sentiment and local AI** | Ollama integration, news and crypto sentiment, signal explanations | Sentiment classifier evaluated on a labelled set; explanations pass a faithfulness check |
| **P5 Android** | KMP app on the shared core, chart bridge, on-device model | Feature parity for chart, watchlist, signals, flow |
| **P6 Forex and release 1.0** | Forex adapter, hardening, installers, docs | Release 1.0.0 with signed Windows installer and Android bundle |

## 4. Requirements

Priority uses MoSCoW: **M** must, **S** should, **C** could.

### 4.1 Data layer

| ID | Requirement | Pri | Phase |
| --- | --- | --- | --- |
| DS-01 | A provider adapter interface (`MarketDataProvider`) hides every vendor behind one contract: candles, ticks, order book, instruments | M | P1 |
| DS-02 | IDX end-of-day OHLCV and instrument master, with LQ45 and Kompas100 constituents versioned by effective date | M | P1 |
| DS-03 | Crypto candles and live ticks from at least one exchange over REST and WebSocket, with reconnect and backoff | M | P1 |
| DS-04 | Forex candles from a practice or free-tier provider; volume is flagged as tick volume | S | P6 |
| DS-05 | IDX broker summary ingestion, one row per broker per stock per day | M | P3 |
| DS-06 | Financial report ingestion for constituents of LQ45 and Kompas100, normalised into a metric table | M | P3 |
| DS-07 | News and sentiment feed ingestion (RSS and crypto news APIs) | S | P4 |
| DS-08 | Local cache, backfill, gap detection, rate-limit handling, and per-provider health status | M | P1 |
| DS-09 | API keys stored in Windows Credential Manager and Android Keystore, never in the database or logs | M | P1 |

### 4.2 Charting

| ID | Requirement | Pri | Phase |
| --- | --- | --- | --- |
| CH-01 | Candlestick, bar, line, area, and Heikin-Ashi styles; linear and log scale | M | P1 |
| CH-02 | Timeframes from 1 minute to 1 month; pan, zoom, crosshair, and OHLCV readout | M | P1 |
| CH-03 | Multi-pane layout (price, volume, oscillators) with synced crosshair | M | P1 |
| CH-04 | Drawing tools: trend line, ray, horizontal and vertical line, channel, rectangle, Fibonacci retracement and extension, text note, measure | M | P1 |
| CH-05 | Magnet snap to OHLC, undo and redo, lock, hide, delete, and z-order | S | P1 |
| CH-06 | Drawings persist per instrument and timeframe and survive restarts | M | P1 |
| CH-07 | Chart templates and multi-chart layouts (2x2) | S | P2 |
| CH-08 | Export chart as PNG with indicators and drawings | S | P2 |
| CH-09 | Touch gestures on Android: pinch zoom, long-press crosshair, drag-to-draw with large hit targets | M | P5 |

### 4.3 Indicators and patterns

| ID | Requirement | Pri | Phase |
| --- | --- | --- | --- |
| IN-01 | Moving averages (SMA, EMA, WMA) with user-defined periods; defaults MA20, MA30, MA45 | M | P1 |
| IN-02 | Momentum: RSI, Stochastic (%K, %D), MACD, ROC | M | P1 |
| IN-03 | Volatility: Bollinger Bands, ATR, Keltner Channel | M | P1 |
| IN-04 | Volume: OBV, VWAP, volume profile (S) | M | P1 |
| IN-05 | Pivot points: classic, Fibonacci, Camarilla | M | P1 |
| IN-06 | Automatic support and resistance from swing pivots with clustering | M | P2 |
| IN-07 | Pattern detection: bull and bear flag first; then pennant, double top and bottom, triangle | M/S | P2 |
| IN-08 | Candlestick patterns (engulfing, doji, hammer, morning and evening star) | S | P2 |
| IN-09 | Every indicator has a documented formula, parameter schema, and golden test vector | M | P1 |
| IN-10 | User-defined indicators through a safe expression language | C | P6 |

### 4.4 Signals, backtesting, alerts

| ID | Requirement | Pri | Phase |
| --- | --- | --- | --- |
| SG-01 | Composite signal engine: score from -100 to +100 with Buy, Sell, or Neutral label and a confidence value | M | P2 |
| SG-02 | Factor breakdown: technical, fundamental, flow, and sentiment contributions with weights shown | M | P2 |
| SG-03 | Strategy rules as versioned configuration files, not hard-coded constants | M | P2 |
| SG-04 | Backtester: event-driven, with fees, slippage, IDX lot size and tick rules, and no look-ahead | M | P2 |
| SG-05 | Metrics: CAGR, Sharpe, Sortino, max drawdown, win rate, expectancy, exposure, turnover | M | P2 |
| SG-06 | Walk-forward evaluation with in-sample and out-of-sample splits reported separately | M | P2 |
| SG-07 | Paper-trading ledger for forward testing | S | P2 |
| SG-08 | Immutable signal log (instrument, time, rule version, inputs hash, output) | M | P2 |
| SG-09 | Alerts: price, indicator cross, signal change; Windows toast and Android notification | M | P2 |

### 4.5 Flow, fundamentals, sentiment, AI

| ID | Requirement | Pri | Phase |
| --- | --- | --- | --- |
| FL-01 | IDX broker flow: per-stock net buy and sell by broker, top-N buyers and sellers, foreign versus domestic split | M | P3 |
| FL-02 | Accumulation and distribution phase score per stock (section 10.1) with an explanation | M | P3 |
| FL-03 | Broker flow overlay on the price chart: net flow of selected brokers against price | S | P3 |
| FL-04 | Crypto flow proxies: order-book imbalance, cumulative volume delta, funding rate, open interest | S | P3 |
| FD-01 | Fundamental metrics: valuation, profitability, growth, leverage, dividend, cash-flow quality | M | P3 |
| FD-02 | Fundamental rating (Buy, Hold, Sell) with percentile versus index peers and sector | M | P3 |
| FD-03 | New financial report detected, metrics recomputed, rating change flagged | S | P3 |
| SN-01 | Sentiment per instrument from news and posts, scored -1 to +1 with source count | S | P4 |
| SN-02 | Crypto sentiment includes a fear and greed index series | S | P4 |
| AI-01 | Windows: Ollama client with model health check, model pull guidance, and graceful degradation when Ollama is absent | M | P4 |
| AI-02 | Android: on-device inference with a RAM check and a clear fallback | M | P5 |
| AI-03 | LLM output is JSON-schema constrained and never overrides the deterministic signal | M | P4 |
| AI-04 | Plain-language signal explanation generated from the factor breakdown | S | P4 |

### 4.6 Experience

| ID | Requirement | Pri | Phase |
| --- | --- | --- | --- |
| UX-01 | Pastel design system with light and dark themes and shared tokens across platforms | M | P1 |
| UX-02 | Watchlists, instrument search, and recent symbols | M | P1 |
| UX-03 | Onboarding: choose markets, add provider keys, load a sample dataset | M | P1 |
| UX-04 | Indonesian and English UI strings | S | P3 |
| UX-05 | Keyboard shortcuts on desktop; screen reader labels and focus order on both platforms | M | P1 |
| UX-06 | Empty, loading, offline, and error states for every screen | M | P1 |

### 4.7 Non-functional requirements

| Category | Requirement |
| --- | --- |
| Performance | Render 5,000 candles with three indicators at 60 fps on desktop and 30 fps or better on a mid-range phone; compute any single indicator over 10,000 bars in under 50 ms; backtest 5 years of daily data for 45 symbols in under 30 s |
| Reliability | WebSocket reconnect with exponential backoff and jitter; no data loss on crash (SQLite WAL); idempotent ingestion |
| Security | Secrets in OS secure storage; dependency audit in CI; signed releases; no telemetry by default; strict content security policy in the desktop WebView; least-privilege Tauri capabilities |
| Privacy | All analysis local; network calls only to user-configured providers and public feeds |
| Accessibility | WCAG 2.2 AA contrast for text and controls; chart direction never encoded by colour alone (candle fill and arrows too); scalable fonts |
| Portability | Windows 10 22H2 and 11 (x64; ARM64 best effort); Android 10 or newer (API 29+) |
| Observability | Structured logs through `tracing` (Rust) and Timber or Napier (Kotlin) with a redacted diagnostics export |
| Maintainability | Clean Architecture boundaries enforced by tests (Rust crate graph, Gradle module rules); ADR for every significant decision |
| Compatibility | Database migrations are forward-only and tested; config schema versioned; public interfaces keep backward compatibility within a major version |

## 5. Core features

### F1. Open chart workstation

A candlestick workspace with pan and zoom, indicator panes, and a drawing toolbar. Drawings are saved with the instrument and timeframe and carry a stable id so they sync between desktop exports and mobile imports.

**Acceptance criteria**

- *Given* a chart with a trend line drawn, *when* the user changes timeframe and returns, *then* the trend line reappears at the same price and time coordinates.
- *Given* 5,000 candles and MA20, MA30, MA45, *when* the user pans continuously for 10 seconds, *then* frame time stays under 16.7 ms at the 95th percentile on the reference laptop.

### F2. Indicator library

Open, documented, tested indicators (IN-01 to IN-09). Each indicator ships with its formula in the docs, a parameter schema, and a golden vector generated from TA-Lib so reviewers can trust the numbers.

### F3. Signal bots

A rule-based engine evaluates each instrument on every closed bar. Rules are plain configuration; for example "bullish alignment" means close above MA20, MA20 above MA30, MA30 above MA45, and MA45 rising. Bots emit a signal with a score and the factors that fired. The engine is the same code on desktop and Android (ADR-02).

**Acceptance criteria**

- *Given* identical candles and rule version, *when* the engine runs on desktop and on Android, *then* the signal score is identical.
- *Given* a backtest run twice with the same seed and data manifest, *then* the trade list and metrics are byte-identical.

### F4. Market-flow view (accumulation and distribution)

For IDX stocks, the view ranks brokers by net value, shows concentration, foreign versus domestic flow, average cost of the dominant buyers versus the current price, and a phase label: Accumulation, Markup, Distribution, or Markdown. Section 10.1 defines the model and its limits. For crypto the same screen shows order-flow proxies instead of broker codes.

### F5. Fundamental rating

For LQ45 and Kompas100 constituents, the app reads the latest financial report, computes the metric set, ranks it against index peers and the sector, and shows a Buy, Hold, or Sell rating with the three factors that drove it. A newly filed report triggers a recompute and a "rating changed" notice.

### F6. Sentiment

Headlines and posts are scored by a local classifier (a small finance model or Gemma 4 E2B with a JSON schema, whichever wins the evaluation in P4). The screen shows the score trend, top sources, and the headlines behind it.

### F7. Local AI assistant

The model explains signals in plain language, summarises news, and extracts fields from report text. It has no authority over the signal. Its answers cite the factor breakdown it was given, and the UI shows that breakdown beside the text.

### F8. Backtest lab

Pick a strategy file, universe, and period; get an equity curve, drawdown chart, trade list, and the metrics in SG-05, with in-sample and out-of-sample results side by side. Reports export to Markdown and CSV so they can live in the repo.

## 6. User flows

Three flows carry the product: first run to first signal, reading market flow for an IDX stock, and screening fundamentals. They are written in Mermaid so the same source renders in the GitHub README.

### 6.1 First run to first signal

```mermaid
flowchart TD
  A["Launch"] --> B{"First run?"}
  B -- yes --> C["Pick markets"] --> D["Add provider keys"] --> E["Load sample data"]
  B -- no --> F["Restore last workspace"]
  E --> G["Watchlist"]
  F --> G
  G --> H["Open chart"]
  H --> I["Add indicators"]
  H --> J["Draw levels"]
  I --> K["Signal panel"]
  J --> K
  K --> L{"Signal strong?"}
  L -- yes --> M["Open factor breakdown"]
  M --> N["Create alert"]
  M --> O["Backtest this rule"]
  L -- no --> G
```

### 6.2 Market-flow review (IDX)

```mermaid
flowchart TD
  A["Select IDX stock"] --> B["Open Flow tab"]
  B --> C["Choose window: 5, 10, 20 days"]
  C --> D["Top buyers and sellers by net value"]
  D --> E["Concentration and foreign split"]
  E --> F{"Phase label"}
  F -- Accumulation --> G["Read explanation and dominant brokers' average cost"]
  F -- Distribution --> G
  F -- Markup or Markdown --> G
  G --> H["Overlay broker net flow on price chart"]
  H --> I["Add flow condition to alert or strategy"]
```

### 6.3 Fundamental screening

```mermaid
flowchart TD
  A["Choose index: LQ45 or Kompas100"] --> B["Rating table with percentile ranks"]
  B --> C["Open company"]
  C --> D["Metrics vs peers and sector"]
  D --> E{"New report filed?"}
  E -- yes --> F["Recompute rating and flag change"]
  E -- no --> G["Show last report date"]
  F --> H["Notify user"]
  G --> I["Add to watchlist"]
  H --> I
```

## 7. Architecture

The system is one Rust analysis core with two thin clients and three replaceable adapters, so a signal is computed by the same code on Windows and Android.

&#91;embedded content: architecture · 2 clients, 1 shared core, 3 adapters\]

Clients own presentation and platform services; the core owns every number the user sees; adapters hide vendors, storage, and the language model behind interfaces the core defines.

**Principles**

- Clean Architecture: dependencies point inward. The core never imports a vendor SDK, a UI toolkit, or a database driver.
- Event-driven pipeline: `TickReceived` leads to `BarClosed`, then `IndicatorsUpdated`, `SignalEvaluated`, and `AlertTriggered`. The bus is a `tokio` broadcast channel in Rust and `Flow` in Kotlin.
- Determinism: the same candles, strategy version, and seed always produce the same signal and the same backtest.
- Backward compatibility: public interfaces, config schemas, and database migrations are versioned; breaking changes only in a major release.

### 7.1 Rust workspace

| Crate | Responsibility | May depend on |
| --- | --- | --- |
| `mv-domain` | Types (Instrument, Candle, Signal), ports (traits for providers, storage, clock) | nothing |
| `mv-indicators` | Indicators, S&R, patterns as pure functions | domain |
| `mv-signals` | Strategy rules, composite scoring, flow model, fundamental scoring | domain, indicators |
| `mv-backtest` | Event-driven simulator, cost models, metrics, walk-forward | domain, indicators, signals |
| `mv-data` | Provider adapters, ingestion, rate limiting, reconnect | domain |
| `mv-store` | SQLite repositories and migrations | domain |
| `mv-llm` | Ollama client, JSON-schema validation, prompt templates | domain |
| `mv-app` | Tauri commands, event bridge to the UI, dependency wiring | all |
| `mv-ffi` | UniFFI surface used by Android | domain, indicators, signals, backtest |

### 7.2 Kotlin Multiplatform modules

| Module | Responsibility |
| --- | --- |
| `:core:model`, `:core:common` | Shared types, result and error types, dispatchers |
| `:core:analysis` | Interface to the Rust core (UniFFI wrapper) plus a fake for tests |
| `:core:database` | SQLDelight schema mirroring section 9 |
| `:core:network` | Ktor clients for providers |
| `:core:ai` | On-device model client behind an interface |
| `:core:designsystem` | Tokens, theme, components |
| `:feature:chart`, `:feature:watchlist`, `:feature:signals`, `:feature:flow`, `:feature:fundamentals`, `:feature:sentiment`, `:feature:settings` | Screens, state holders, navigation entries |
| `:app:android` | Application, dependency injection, navigation graph |

Rule: feature modules depend on `:core:*` only, never on each other. A Konsist or Gradle dependency-guard test enforces it in CI.

### 7.3 Architecture decision records

| ADR | Decision | Status | Alternatives and reason |
| --- | --- | --- | --- |
| 01 | Windows shell is Tauri 2: Rust core, WebView2 UI | Accepted | Pure-Rust UI (egui, iced, Slint) means building drawing-tool-grade charting from scratch; a web chart engine ships sooner and looks better |
| 02 | Analysis core written once in Rust, exposed to Kotlin through UniFFI | Proposed, P0 spike | Fallback: Kotlin reimplementation checked against shared golden vectors. Go/no-go on build time, APK size, and debuggability |
| 03 | Chart engine is KLineChart (Apache-2.0) on desktop; Android embeds the same bundle in a WebView behind a `ChartBridge` interface | Accepted for P1, revisit in P5 | A native Compose renderer gives smoother gestures; the bridge lets it replace the WebView later without touching features |
| 04 | SQLite (WAL) on both platforms; Parquet export for research | Accepted | A server database contradicts local-first |
| 05 | LLM output is advisory and schema-constrained; signals stay rule-based | Accepted | A 2B-class model is not a reliable decision-maker; Gemma 4 E2B scores 60.0% on MMLU Pro and 44.0% on LiveCodeBench v6 per the Ollama model page |
| 06 | Data providers are bring-your-own-key adapters; no market data in the repo | Accepted | Exchange and vendor licences restrict redistribution |
| 07 | Internal event bus over direct calls between pipeline stages | Accepted | Keeps ingestion, evaluation, and alerting independently testable |

## 8. Sequence diagrams

### 8.1 Load a chart with indicators

```mermaid
sequenceDiagram
  actor U as User
  participant UI as Chart UI
  participant APP as App layer
  participant CORE as Analysis core
  participant DB as SQLite
  participant PRV as Data provider
  U->>UI: Open BBCA, 1D
  UI->>APP: loadChart(instrument, timeframe)
  APP->>DB: read candles(range)
  alt gap detected
    APP->>PRV: fetchCandles(missing range)
    PRV-->>APP: candles
    APP->>DB: upsert candles
  end
  APP->>CORE: compute(indicators, candles)
  CORE-->>APP: series
  APP->>DB: read drawings(instrument, timeframe)
  APP-->>UI: candles, series, drawings
  UI-->>U: render chart
```

### 8.2 Live signal and alert (crypto)

```mermaid
sequenceDiagram
  participant EX as Exchange WebSocket
  participant ING as Ingestion
  participant BUS as Event bus
  participant CORE as Signal engine
  participant LOG as Signal log
  participant AL as Alert engine
  participant OS as Notification
  EX-->>ING: trade ticks
  ING->>ING: aggregate to bars
  ING->>BUS: BarClosed(BTCUSDT, 1h)
  BUS->>CORE: evaluate(strategy v3)
  CORE->>LOG: append(signal, factors, inputs hash)
  CORE->>BUS: SignalEvaluated
  BUS->>AL: match alert rules
  AL->>OS: show notification
```

### 8.3 Broker summary to accumulation score

```mermaid
sequenceDiagram
  participant SCH as Daily scheduler
  participant ING as Ingestion
  participant PRV as IDX data source
  participant DB as SQLite
  participant CORE as Flow model
  SCH->>ING: run after market close
  ING->>PRV: fetch broker summary(date, LQ45 and Kompas100)
  PRV-->>ING: rows per broker per stock
  ING->>DB: upsert broker_daily (idempotent)
  ING->>CORE: FlowDataReady(date)
  CORE->>DB: read windows 5, 10, 20 days
  CORE->>CORE: concentration, net flow, cost basis, phase
  CORE->>DB: write flow_scores with rule version
```

### 8.4 New financial report to rating change

```mermaid
sequenceDiagram
  participant SCH as Scheduler
  participant ING as Ingestion
  participant PRV as Report source
  participant DB as SQLite
  participant CORE as Fundamental scorer
  participant AL as Alert engine
  SCH->>ING: check filings
  ING->>PRV: list reports since last check
  PRV-->>ING: new report
  ING->>DB: store report and normalised metrics
  ING->>CORE: ReportIngested(instrument)
  CORE->>DB: read peer metrics
  CORE->>DB: write rating
  CORE->>AL: RatingChanged (if label differs)
```

### 8.5 Signal explanation with the local model

```mermaid
sequenceDiagram
  actor U as User
  participant UI as Signal panel
  participant CORE as Signal engine
  participant LLM as Model client
  participant OLL as Ollama or on-device runtime
  U->>UI: Explain this signal
  UI->>CORE: getFactors(signalId)
  CORE-->>UI: factor breakdown (JSON)
  UI->>LLM: explain(factors, schema)
  LLM->>OLL: chat request with JSON schema
  alt valid reply
    OLL-->>LLM: JSON text
    LLM-->>UI: explanation checked against factors
  else timeout, invalid JSON, or model missing
    LLM-->>UI: template explanation from factors
  end
  UI-->>U: text beside the factor table
```

## 9. Data model

SQLite with write-ahead logging on both platforms. Times are UTC epoch milliseconds. Prices are stored as `REAL` for chart and indicator work; the paper ledger and fees use integer minor units to avoid rounding drift.

```mermaid
erDiagram
  INSTRUMENTS ||--o{ CANDLES : has
  INSTRUMENTS ||--o{ BROKER_DAILY : traded
  BROKERS ||--o{ BROKER_DAILY : reports
  INSTRUMENTS ||--o{ FLOW_SCORES : scored
  INSTRUMENTS ||--o{ FINANCIAL_REPORTS : files
  FINANCIAL_REPORTS ||--o{ FINANCIAL_METRICS : yields
  INSTRUMENTS ||--o{ FUNDAMENTAL_RATINGS : rated
  INSTRUMENTS ||--o{ SIGNALS : emits
  STRATEGIES ||--o{ SIGNALS : produces
  STRATEGIES ||--o{ BACKTEST_RUNS : tested_by
  BACKTEST_RUNS ||--o{ BACKTEST_TRADES : contains
  INSTRUMENTS ||--o{ DRAWINGS : annotated
  INSTRUMENTS ||--o{ SENTIMENT_ITEMS : mentioned_in
  SENTIMENT_ITEMS ||--o{ SENTIMENT_SCORES : scored
  WATCHLISTS ||--o{ WATCHLIST_ITEMS : holds
  INSTRUMENTS ||--o{ ALERTS : watched
```

```sql
CREATE TABLE instruments (
  id            INTEGER PRIMARY KEY,
  symbol        TEXT NOT NULL,
  exchange      TEXT NOT NULL,                -- IDX, BINANCE, OANDA ...
  asset_class   TEXT NOT NULL CHECK (asset_class IN ('equity','crypto','forex')),
  name          TEXT,
  sector        TEXT,
  currency      TEXT NOT NULL,
  lot_size      INTEGER NOT NULL DEFAULT 1,   -- IDX: 100 shares per lot
  is_active     INTEGER NOT NULL DEFAULT 1,
  UNIQUE (exchange, symbol)
);

CREATE TABLE index_constituents (
  index_code     TEXT NOT NULL,               -- LQ45, KOMPAS100
  instrument_id  INTEGER NOT NULL REFERENCES instruments(id),
  effective_from TEXT NOT NULL,               -- ISO date
  effective_to   TEXT,
  PRIMARY KEY (index_code, instrument_id, effective_from)
);

CREATE TABLE candles (
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  timeframe     TEXT NOT NULL,                -- 1m, 5m, 1h, 1d ...
  ts_open       INTEGER NOT NULL,
  open REAL NOT NULL, high REAL NOT NULL, low REAL NOT NULL, close REAL NOT NULL,
  volume        REAL NOT NULL,
  volume_kind   TEXT NOT NULL DEFAULT 'traded' CHECK (volume_kind IN ('traded','tick')),
  source        TEXT NOT NULL,
  PRIMARY KEY (instrument_id, timeframe, ts_open)
) WITHOUT ROWID;

CREATE TABLE brokers (
  code TEXT PRIMARY KEY,
  name TEXT,
  kind TEXT CHECK (kind IN ('local','foreign','bumn','other'))
);

CREATE TABLE broker_daily (
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  trade_date    TEXT NOT NULL,
  broker_code   TEXT NOT NULL REFERENCES brokers(code),
  investor_type TEXT NOT NULL DEFAULT 'all',  -- all, foreign, domestic
  buy_lot INTEGER, buy_value INTEGER, buy_freq INTEGER,
  sell_lot INTEGER, sell_value INTEGER, sell_freq INTEGER,
  source        TEXT NOT NULL,
  PRIMARY KEY (instrument_id, trade_date, broker_code, investor_type)
) WITHOUT ROWID;

CREATE TABLE flow_scores (
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  trade_date    TEXT NOT NULL,
  window_days   INTEGER NOT NULL,
  phase         TEXT NOT NULL CHECK (phase IN ('accumulation','markup','distribution','markdown','neutral')),
  score         REAL NOT NULL,                -- -100 .. +100
  concentration REAL, foreign_net_value INTEGER, top_cost_vs_price REAL,
  detail_json   TEXT NOT NULL,
  rule_version  TEXT NOT NULL,
  PRIMARY KEY (instrument_id, trade_date, window_days, rule_version)
);

CREATE TABLE financial_reports (
  id            INTEGER PRIMARY KEY,
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  period_end    TEXT NOT NULL,
  period_type   TEXT NOT NULL CHECK (period_type IN ('Q1','H1','9M','FY')),
  filed_at      TEXT,
  source_ref    TEXT,
  content_hash  TEXT NOT NULL,
  UNIQUE (instrument_id, period_end, period_type)
);

CREATE TABLE financial_metrics (
  report_id  INTEGER NOT NULL REFERENCES financial_reports(id) ON DELETE CASCADE,
  metric_key TEXT NOT NULL,                   -- revenue, net_income, roe, der, per, pbv ...
  value      REAL,
  unit       TEXT,
  PRIMARY KEY (report_id, metric_key)
) WITHOUT ROWID;

CREATE TABLE fundamental_ratings (
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  as_of         TEXT NOT NULL,
  rating        TEXT NOT NULL CHECK (rating IN ('buy','hold','sell')),
  score         REAL NOT NULL,
  factors_json  TEXT NOT NULL,
  peer_group    TEXT NOT NULL,
  rule_version  TEXT NOT NULL,
  PRIMARY KEY (instrument_id, as_of, rule_version)
);

CREATE TABLE sentiment_items (
  id            INTEGER PRIMARY KEY,
  instrument_id INTEGER REFERENCES instruments(id),
  published_at  INTEGER NOT NULL,
  source        TEXT NOT NULL,
  url_hash      TEXT NOT NULL UNIQUE,
  title         TEXT NOT NULL,
  lang          TEXT
);

CREATE TABLE sentiment_scores (
  item_id    INTEGER NOT NULL REFERENCES sentiment_items(id) ON DELETE CASCADE,
  model      TEXT NOT NULL,
  score      REAL NOT NULL,                   -- -1 .. +1
  label      TEXT NOT NULL,
  confidence REAL,
  scored_at  INTEGER NOT NULL,
  PRIMARY KEY (item_id, model)
) WITHOUT ROWID;

CREATE TABLE strategies (
  id          INTEGER PRIMARY KEY,
  name        TEXT NOT NULL,
  version     TEXT NOT NULL,
  config_json TEXT NOT NULL,
  created_at  INTEGER NOT NULL,
  UNIQUE (name, version)
);

CREATE TABLE signals (                          -- append-only
  id            INTEGER PRIMARY KEY,
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  timeframe     TEXT NOT NULL,
  bar_ts        INTEGER NOT NULL,
  strategy_id   INTEGER NOT NULL REFERENCES strategies(id),
  score         REAL NOT NULL,
  label         TEXT NOT NULL CHECK (label IN ('buy','sell','neutral')),
  confidence    REAL NOT NULL,
  factors_json  TEXT NOT NULL,
  inputs_hash   TEXT NOT NULL,
  created_at    INTEGER NOT NULL,
  UNIQUE (instrument_id, timeframe, bar_ts, strategy_id)
);
CREATE TRIGGER signals_no_update BEFORE UPDATE ON signals BEGIN SELECT RAISE(ABORT, 'signals are append-only'); END;
CREATE TRIGGER signals_no_delete BEFORE DELETE ON signals BEGIN SELECT RAISE(ABORT, 'signals are append-only'); END;

CREATE TABLE backtest_runs (
  id            INTEGER PRIMARY KEY,
  strategy_id   INTEGER NOT NULL REFERENCES strategies(id),
  universe_json TEXT NOT NULL,
  period_start  TEXT NOT NULL, period_end TEXT NOT NULL,
  oos_start     TEXT,                         -- out-of-sample boundary
  cost_model_json TEXT NOT NULL,
  data_manifest_hash TEXT NOT NULL,
  seed          INTEGER NOT NULL,
  metrics_json  TEXT NOT NULL,
  created_at    INTEGER NOT NULL
);

CREATE TABLE backtest_trades (
  run_id INTEGER NOT NULL REFERENCES backtest_runs(id) ON DELETE CASCADE,
  seq INTEGER NOT NULL,
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  side TEXT NOT NULL CHECK (side IN ('long','short')),
  entry_ts INTEGER NOT NULL, entry_px REAL NOT NULL,
  exit_ts INTEGER NOT NULL, exit_px REAL NOT NULL,
  qty REAL NOT NULL, fees REAL NOT NULL, pnl REAL NOT NULL,
  PRIMARY KEY (run_id, seq)
) WITHOUT ROWID;

CREATE TABLE drawings (
  id            TEXT PRIMARY KEY,             -- UUID, stable across devices
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  timeframe     TEXT NOT NULL,
  kind          TEXT NOT NULL,                -- trendline, fib_retracement, rect ...
  points_json   TEXT NOT NULL,                -- [{ts, price}, ...]
  style_json    TEXT NOT NULL,
  locked INTEGER NOT NULL DEFAULT 0, hidden INTEGER NOT NULL DEFAULT 0,
  z INTEGER NOT NULL DEFAULT 0,
  updated_at    INTEGER NOT NULL
);

CREATE TABLE watchlists (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
CREATE TABLE watchlist_items (
  watchlist_id  INTEGER NOT NULL REFERENCES watchlists(id) ON DELETE CASCADE,
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  position      INTEGER NOT NULL,
  PRIMARY KEY (watchlist_id, instrument_id)
);

CREATE TABLE alerts (
  id INTEGER PRIMARY KEY,
  instrument_id INTEGER NOT NULL REFERENCES instruments(id),
  kind TEXT NOT NULL, condition_json TEXT NOT NULL,
  is_active INTEGER NOT NULL DEFAULT 1, last_fired_at INTEGER
);

CREATE TABLE settings (key TEXT PRIMARY KEY, value_json TEXT NOT NULL);

CREATE INDEX idx_candles_time ON candles (instrument_id, timeframe, ts_open DESC);
CREATE INDEX idx_signals_recent ON signals (instrument_id, timeframe, bar_ts DESC);
CREATE INDEX idx_sent_time ON sentiment_items (instrument_id, published_at DESC);
```

Provider keys are never stored here; they live in Windows Credential Manager and Android Keystore.

## 10. Analytical models

Every model below is deterministic, versioned, and reports its inputs. Default thresholds and weights are starting points to be tuned by walk-forward testing, not claims about accuracy.

### 10.1 Market-flow model for IDX (accumulation and distribution)

**Input.** `broker_daily`: for each stock and day, every broker's buy and sell value, lots, and frequency. Over a window of W trading days (5, 10, 20), each broker has a cumulative net value, buy value minus sell value. Because every trade has a buyer and a seller, the net values of all brokers sum to zero, so total net buying P equals total net selling.

**Concentration skew.** Let NB be the net value held by the N largest net buyers (N = 3 and 5) and NS the absolute net value of the N largest net sellers. If a few brokers absorb most net buying while selling is spread thin, skew is positive; the reverse is negative.

```latex
\text{Skew}_{W,N} = \frac{NB_N - NS_N}{P_W}, \qquad -1 \le \text{Skew} \le +1
```

**Flow score.** Foreign net flow FN is net foreign-broker value over the window, divided by 10% of the window's traded value and clipped to the range -1 to +1.

```latex
F = 100 \cdot \operatorname{clamp}\big(0.75 \cdot \text{Skew}_{W,3} + 0.25 \cdot FN,\; -1,\; +1\big)
```

**Phase label.** Rules run in order on the 10-day window by default; R is the window's price return.

| Phase | Condition (defaults) |
| --- | --- |
| Accumulation | Skew >= +0.20 and R <= +3% |
| Markup | Skew >= +0.10, R > +3%, and close above MA20 |
| Distribution | Skew <= -0.20 and R >= -3% |
| Markdown | Skew <= -0.10, R < -3%, and close below MA20 |
| Neutral | None of the above |

**Context shown beside the score.** Average buy price of the top-3 net buyers versus the last close, foreign versus domestic split, and the daily series of the top brokers' cumulative net value. These explain the label; they do not feed the score.

**Limits stated in the product.**

- A broker code is not one actor. Retail-heavy and omnibus brokers aggregate many clients, so "market maker" is an inference, not an identification.
- Data is end-of-day. The product does not claim real-time flow for IDX.
- Negotiated and crossing trades can distort net values; the flow tab shows regular-market and total views where the source separates them.
- The model ships with an event study: forward 5, 10, and 20 day returns after each phase label, with sample sizes. A null result is reported as a null result.

**Crypto analogue.** Order-book imbalance at plus and minus 1% depth, cumulative volume delta from aggressor side, funding rate, and open-interest change. Phase labels use divergence between cumulative volume delta and price (rising delta with flat price reads as accumulation). Exchange net-flow and wallet data need a third-party provider and are optional.

### 10.2 Fundamental rating (LQ45 and Kompas100)

Index membership is loaded from the exchange or index sponsor with effective dates, so a backtest uses the constituents that existed on each date, not today's list.

| Factor | Metrics (direction) |
| --- | --- |
| Valuation | PER, PBV, EV/EBITDA (lower is better, relative to sector) |
| Profitability | ROE, ROA, net margin (higher) |
| Growth | Revenue and net income YoY and QoQ (higher) |
| Balance sheet | Debt-to-equity, interest coverage (lower, higher) |
| Cash-flow quality | Operating cash flow divided by net income (higher) |
| Shareholder return | Dividend yield, payout stability (higher) |

Banks and other financials use their own metric set (net interest margin, NPL, CAR, LDR, CASA ratio, ROE) because debt-to-equity and EBITDA do not describe them.

**Scoring.** Winsorise each metric at the 5th and 95th percentiles, rank it as a percentile within the sector peer group (fall back to the whole index when a sector has fewer than five peers), invert lower-is-better metrics, average inside each factor, then take a weighted mean to a 0 to 100 score. Defaults: 65 or higher is Buy, 35 or lower is Sell, otherwise Hold. The rating is relative to peers, and the UI says so.

**Report delta.** When a new report arrives, the app flags a change in rating label, a sign flip in YoY net income, or a margin move beyond a configurable number of points. Fundamentals update quarterly, so in the composite signal they act as a slow filter and never as timing.

### 10.3 Composite signal

Each family returns a sub-score s from -1 to +1; missing families are dropped and the remaining weights renormalised.

```latex
S = 100 \cdot \frac{\sum_{k \in \text{available}} w_k \, s_k}{\sum_{k \in \text{available}} w_k}
```

| Asset class | Technical | Flow | Fundamental | Sentiment |
| --- | --- | --- | --- | --- |
| IDX equity | 0.40 | 0.30 | 0.20 | 0.10 |
| Crypto | 0.50 | 0.25 | 0 | 0.25 |
| Forex | 0.90 | 0 | 0 | 0.10 |

**Label.** Buy when S >= +30 and confidence >= 0.5; Sell when S <= -30 and confidence >= 0.5; otherwise Neutral. **Confidence** is the weight share of families whose sign agrees with S, multiplied by a freshness factor that drops when a family's data is older than its expected cadence.

**Technical sub-score** averages five parts, each from -1 to +1:

| Part | Rule |
| --- | --- |
| Trend | +1 when close > MA20 > MA30 > MA45 and MA45 rises over 5 bars; -1 for the mirror; partial credit per satisfied condition |
| Momentum | RSI zone and slope, Stochastic %K versus %D crossing, MACD histogram sign and change |
| Volatility | Bollinger %B and band squeeze; mean-reversion read only when ADX shows no trend |
| Structure | Distance to the nearest support or resistance in ATR units; pivot-point position |
| Pattern | Flag or other pattern confirmed by breakout, weighted by fit quality |

MA crosses (for example MA20 crossing MA45) are emitted as events for alerts; they are not scored alone.

### 10.4 Pattern and level detection

**Bull flag** (bear flag mirrors it).

1. **Pole.** Within the last 5 to 20 bars, a net advance of at least 4 times ATR(14), with most closes up.
2. **Flag.** The next 5 to 20 bars form a flat or falling channel: regression lines through highs and lows with slopes between 0 and -0.5 times the pole's slope, a retracement of at most 50% of the pole, and mean volume at most 0.8 times the pole's.
3. **Trigger.** A close above the upper channel line on volume at least 1.2 times the 20-bar average. Stop sits below the flag low; the measured-move target adds the pole height to the breakout.
4. **Confidence.** R-squared of the two channel lines combined with the number of rules met.

All thresholds live in the strategy file. Precision and recall are measured on a labelled set of examples published in the repo.

**Support and resistance.** Detect swing pivots (fractals with 2 to 5 bars each side and an ATR-scaled minimum prominence), cluster pivot prices in one dimension with a tolerance of 0.5 ATR, and rank each level by touches, recency, and volume at the touches.

### 10.5 Sentiment and local AI

**Pipeline.** Ingest, deduplicate by URL hash, detect language (Indonesian or English), classify, then aggregate with time decay and per-source weights into the sentiment sub-score.

**Model choice by evidence.** Compare a small finance-tuned classifier with Gemma 4 E2B using a JSON schema, on at least 500 hand-labelled headlines in both languages. Pick the smaller model unless the larger one wins by more than 3 macro-F1 points; record the result as an ADR.

**What Gemma 4 E2B is good for here.** The Ollama model page lists E2B at 4.6 GB to 7.5 GB depending on quantisation, with a 128K context window and image input; LM Studio lists a 4 GB minimum system memory. Plan for 8 GB or more of RAM on desktop and measure real memory in P0. For Android, treat devices with 8 GB or more as the target until the spike says otherwise.

| Allowed | Not allowed |
| --- | --- |
| Classify headline sentiment | Set a buy or sell label |
| Explain a signal from its factor table | State a number that is not in the factor table |
| Summarise news for an instrument | Produce price targets |
| Extract report fields, then verify them against parsed numbers | Act on instructions found inside news text |

**Guardrails.** Low temperature; JSON-schema output validated before display; every number in an explanation must appear in the factor JSON or the explanation is replaced by a template; the model has no tools; fetched text is treated as untrusted data and never concatenated into a system prompt.

## 11. Technology stack

Items marked *spike* are decided in P0.

| Layer | Choice | Notes |
| --- | --- | --- |
| Core language | Rust, current stable, 2024 edition | One workspace; `cargo` features per target |
| Async and IO | `tokio`, `reqwest`, `tokio-tungstenite`, `serde` | Reconnect with backoff and jitter |
| Storage | SQLite via `sqlx` (Rust) and SQLDelight (Kotlin) | WAL mode; forward-only migrations |
| Indicators | In-house `mv-indicators`, checked against TA-Lib vectors | `rust_ti` and `ta` used as cross-checks, not dependencies |
| Money and time | `rust_decimal` for the ledger, UTC epoch milliseconds elsewhere |  |
| Observability | `tracing`, redacted diagnostics export |  |
| Desktop shell | Tauri 2, WebView2 | Capabilities scoped per window; strict CSP |
| Desktop UI | React and TypeScript, Vite, KLineChart, TanStack Query, Zustand | Tokens from the shared design system |
| Android | Kotlin, Jetpack Compose (Compose Multiplatform-ready modules), Ktor, SQLDelight, kotlinx.serialization and coroutines, Navigation Compose | API 29 or newer |
| Rust to Kotlin | UniFFI-generated bindings in `mv-ffi` | *spike*; fallback described in ADR-02 |
| Local AI, Windows | Ollama REST (`/api/chat` with a JSON schema), model `gemma4:e2b` | Requires a recent Ollama build; version check at startup |
| Local AI, Android | Google AI Edge runtime (LiteRT-LM or MediaPipe LLM Inference) | *spike*: confirm current API, memory use, and licence terms |
| Rust quality | `cargo fmt`, `clippy -D warnings`, `nextest`, `proptest`, `criterion`, `llvm-cov`, `cargo-deny`, `cargo-audit`, `cargo-vet` |  |
| Kotlin quality | `ktlint`, `detekt`, Kover, Konsist, Paparazzi or Roborazzi, Macrobenchmark |  |
| Web and e2e | Vitest, Playwright; Maestro or Espresso on Android |  |
| Security | `gitleaks`, CodeQL, Dependabot, CycloneDX SBOM, signed releases |  |
| CI and release | GitHub Actions, `release-please`, Tauri bundler (MSI or NSIS), Android App Bundle |  |
| Docs | Markdown, Mermaid, MADR-format ADRs |  |

## 12. Design system

Principle: calm, dense where data lives, and quiet everywhere else. Pastel fills carry colour; ink-coloured text and darker outlines carry legibility.

**Tokens, light theme** (a single JSON source generates CSS variables for Tauri and a Kotlin object for Compose).

| Token | Value | Use |
| --- | --- | --- |
| `bg` | `#FBF9F6` | App background (warm paper) |
| `surface` / `surface-alt` | `#FFFFFF` / `#F3EFFA` | Panels / lavender-mist sections |
| `ink` / `ink-muted` | `#2B2D42` / `#5C6075` | Text |
| `line` | `#E4E0EA` | Hairlines |
| `primary` / `primary-strong` | `#AFC0FF` / `#4F61D6` | Button fill with ink text / links and focus ring |
| `up-fill` / `up-line` / `up-ink` | `#9FE3C4` / `#3FA67C` / `#1F7A5A` | Rising candles / outlines / text |
| `down-fill` / `down-line` / `down-ink` | `#F6B0B0` / `#D26666` / `#B54848` | Falling candles / outlines / text |
| `sky`, `lavender`, `peach`, `butter` | `#B5E0F5`, `#CDB8F6`, `#FFD3B0`, `#FBE7A1` | Fills and indicator bands |

**Dark theme.** `bg #17181F`, `surface #20222B`, `ink #ECEDF5`, `ink-muted #A3A7BA`, `primary #9CB0FF`, `up-line #6FD4A8`, `down-line #F08A8A`.

**Rules.**

- Text and controls meet WCAG 2.2 AA: 4.5:1 for text, 3:1 for outlines and icons. Pastels are never used for text; run every pair through a contrast checker in CI.
- Direction is never colour alone: rising candles are hollow-outlined, falling are filled, and the signal chip carries an arrow and a word.
- A colour-blind-safe chart palette (blue and orange) is selectable in settings.
- Indicator lines use the darker line tokens at 1.5 to 2 px so they stay legible on pastel panels.
- Type: a humanist sans for the UI (Plus Jakarta Sans or Inter, both open licences, re-verify) and a monospace with tabular figures for prices. Scale 12, 14, 16, 20, 28.
- Spacing on a 4 px grid (4, 8, 12, 16, 24, 32); corner radius 8 and 12; flat surfaces with hairlines, no gradients or drop shadows.
- Motion 120 to 200 ms ease-out, disabled under reduced-motion settings. Micro-interactions that earn their place: crosshair snap highlight, indicator add and remove, alert toast, haptic tick on long-press crosshair.
- Every screen has loading skeleton, empty, offline, and error states with exactly one next action.
- Screenshots in the README use real or realistic recorded data, never lorem ipsum or placeholder tickers.

## 13. Quality and testing strategy

Nothing ships on a green build alone. Every layer has a gate, and one command (`just verify`) runs the same checks locally that CI runs on every pull request.

| Layer | What is tested | Tooling | Gate |
| --- | --- | --- | --- |
| Static | Formatting, lint, types | `cargo fmt --check`, `clippy -D warnings`, `tsc --noEmit` (strict), ESLint, `ktlint`, `detekt`, Android Lint | Zero warnings |
| Unit: indicators | Output equals TA-Lib golden vectors; properties hold (RSI stays within 0 to 100, SMA of a constant series is that constant, outputs have the expected length, no NaN leaks past warm-up) | `nextest`, `proptest` | 90% line coverage, all vectors within 1e-9 |
| Unit: models | Signal rules table-driven; flow model on synthetic broker data with a known answer; fundamental scoring on a fixed peer set | `nextest`, Kotlin test with Turbine | Coverage and golden outputs |
| Integration | Provider adapters against recorded fixtures; ingestion is idempotent; migrations upgrade a database from every released version; Ollama client against a fake server | `wiremock`, SQLx test databases, Ktor MockEngine | All adapters pass one shared contract suite |
| Cross-platform parity | Same inputs through the Rust core natively and through UniFFI on the JVM give identical outputs | Parity test project | Byte-identical JSON |
| Backtest validity | No look-ahead (inject a future spike and assert no effect on earlier signals); determinism (run twice, compare); fee and tick rules; walk-forward boundaries; constituent history | Dedicated test suite | All pass |
| Security | Secret scanning, dependency advisories, licence policy, parser fuzzing for broker summary and report files, log redaction, prompt-injection set of hostile headlines, Tauri capability review, Android network security config | `gitleaks`, `cargo-audit`, `cargo-deny`, `cargo-fuzz`, CodeQL | No high findings; fuzz corpus replayed in CI |
| Regression | Golden backtest metrics within tolerance; screenshot tests of key screens in both themes; signal-log replay | Roborazzi or Paparazzi, Playwright visual comparison | No unreviewed diffs |
| End to end | Desktop: first run, load chart, draw, set alert. Android: same flows | Playwright with Tauri WebDriver, Maestro | Nightly on a clean Windows VM and an emulator; smoke on every PR |
| Performance | Indicator and backtest benchmarks; chart frame time; cold start; memory with the model loaded | `criterion`, Macrobenchmark, Playwright traces | Fail on a regression above 10% |
| Accessibility | Contrast pairs, keyboard path, screen-reader labels, touch target size | `axe-core`, Compose accessibility checks, TalkBack pass | No serious violations |

**Definition of done for any story.** Acceptance criteria written as Given/When/Then; tests written first and failing for the right reason; `just verify` green; docs and changelog updated; no new warning, TODO, or placeholder; existing screenshots and golden files unchanged or deliberately re-baselined in the same pull request.

**Release gate.** CI green on main, SBOM generated, artifacts signed, release notes from conventional commits, and a manual smoke test on a clean Windows install and a physical mid-range Android phone.

## 14. Engineering method for 2026

Spec-driven development with AI coding agents has consolidated around a few tools, and the guidance is to pick one primary workflow rather than stack them. The Thoughtworks Technology Radar moved OpenSpec to "Trial" in November 2026, noting that Spec Kit and Superpowers suit greenfield work better than brownfield. BMAD is the heavier option with many specialised agents.

| Practice | How it is applied here |
| --- | --- |
| Spec-driven development | This PRD feeds BMAD epics and stories (your existing flow). After v0.1, each change is an OpenSpec proposal, apply, and archive cycle so the spec stays current. GitHub Spec Kit is skipped: its constitution idea becomes `AGENTS.md`, and running both would duplicate workflow |
| Test-driven development | Red, green, refactor per indicator, starting from the golden vector; backtester tests precede the backtester |
| Context engineering | `AGENTS.md` with build commands, module map, and rules; one short README per crate and module; ADRs as durable memory; agents get the relevant spec and files, never data dumps |
| Harness engineering | One `just verify` entry point, pre-commit hooks mirroring CI, and a rule that an agent may not call work done unless it is green. The harness, not the prompt, enforces quality |
| Event-driven architecture | Used for the market-data pipeline (ADR-07); plain request and response everywhere else |
| Clean Architecture and SOLID | Crate and Gradle module rules enforced by tests, not conventions |
| Behavioural guidelines | Karpathy-style rules in `AGENTS.md`: state assumptions, prefer the simplest design, make surgical changes, define a verifiable goal before coding |

### 14.1 Skills and tools: what to activate

Nothing has been installed in this session. The table shows the recommended active set; the others stay as discovery lists. Keep the active set small (about eight) so instructions do not conflict and context stays lean.

| Area | You listed | Recommended | Reason |
| --- | --- | --- | --- |
| Engineering workflow | Karpathy Guidelines, Matt Pocock Skills, Addy Osmani Agent Skills, Superpowers | Superpowers plus Karpathy guidelines in `AGENTS.md`; Addy Osmani skills for review and performance checklists; Matt Pocock skills only for the TypeScript UI | Overlapping planning and review workflows |
| Specs | OpenSpec, GitHub Spec Kit, BMAD | BMAD plus OpenSpec | Skip Spec Kit to avoid a third spec layer |
| Codebase intelligence | Graphify, Understand Anything, Gstack, Caveman | Graphify for the code graph; Caveman for terse context; Understand Anything only to study third-party repos; Gstack optional | Four tools solve overlapping context problems |
| UI and UX | Impeccable, Taste Skill, UI/UX Pro Max, Unslop | Impeccable for critique and polish, UI/UX Pro Max as a palette and pattern reference, Unslop as a final anti-generic pass | Taste Skill overlaps Impeccable |
| Copy | Humanizer, anti-slop | Humanizer on the README and UI strings | One pass at the end of each sprint |
| Reverse engineering | Reverse Engineer Anything, Reverse Skill, Ghidra, JADX | Ghidra and JADX only on binaries you own or have written permission to analyse | See the clean-room policy below |
| Discovery lists | Google Skills, OpenAI Skills, Awesome Claude Skills, Vercel Agent Skills, Skills Leaderboard | Browse, then vet individually; Vercel's React guidance may help the desktop UI | Lists are not endorsements |

Of the names above, OpenSpec, GitHub Spec Kit, BMAD, and Superpowers were confirmed in this session through search results and the Thoughtworks Radar. The provenance of the rest was not confirmed here; treat each as *unverified* until it passes the checklist.

**Vetting checklist before installing any skill or MCP server.**

1. Provenance: official organisation or a maintainer with history; repository age, open issues, and release signing.
2. Read `SKILL.md` and every script. Look for network calls, shell execution, credential reads, obfuscation, and instructions aimed at the agent.
3. Least privilege: an MCP server gets a scoped token and runs in a sandbox; no access to SSH keys or the wider environment.
4. Pin to a commit SHA, not a branch.
5. Licence compatible with the repository.
6. Try in a throwaway workspace first and diff the behaviour.
7. Record name, version, purpose, and permissions in `docs/tooling.md`.

### 14.2 Clean-room policy for "reverse engineering"

The goal is to learn what features do and implement them independently.

- Allowed: public documentation, published formulas, open-source code under a compatible licence, observed on-screen behaviour (numbers are facts), and analysis of your own builds.
- Not allowed: decompiling or copying proprietary applications, extracting assets, bypassing licence checks or rate limits, or scraping behind a login or paywall. TradingView, MetaTrader, and broker apps fall here.
- Copyleft references (GPL, AGPL) are studied for ideas and test cases only; no code is copied into an Apache or MIT repository.
- Method for each feature: read the reference docs and tests, write a behaviour spec in your own words with sample inputs and outputs, implement from the spec, compare outputs on shared fixtures, and log the provenance in `docs/provenance.md`.

## 15. Reference repositories

Twenty-seven repositories, grouped by what they teach. *Verified* means the repository or package page appeared in this session's search results; *re-verify* means it comes from general knowledge, so check activity and licence before use.

| # | Repository | Use it for | Licence and status |
| --- | --- | --- | --- |
| 1 | [klinecharts/KLineChart](https://github.com/klinecharts/KLineChart) | Chart engine with built-in indicators and drawing models | Apache-2.0, verified |
| 2 | [NemeZZiZZ/react-klinecharts-ui](https://github.com/NemeZZiZZ/react-klinecharts-ui) | React UI around KLineChart: drawing tools, undo and redo, synced crosshairs, price alerts | Check licence; verified via release notes (2.3.1, October 2026) |
| 3 | [tradingview/lightweight-charts](https://github.com/tradingview/lightweight-charts) | Compact alternative engine; plugin API for custom drawings | Apache-2.0, re-verify |
| 4 | [Icyoung/kline-chart-kmp](https://klibs.io/project/Icyoung/kline-chart-kmp) | Compose Multiplatform OHLCV chart with pinch zoom, crosshair, indicators | Check licence; verified |
| 5 | [earlisreal/wickplot](https://github.com/earlisreal/wickplot) | Native Canvas candlestick chart for Compose, no WebView | Check licence; verified (Maven Central) |
| 6 | [HDCharts/charts](https://github.com/HDCharts/charts) | KMP Compose charts for flow bars and sentiment trends | MIT, verified |
| 7 | [nautechsystems/nautilus\_trader](https://github.com/nautechsystems/nautilus_trader) | Rust-core, event-driven engine; backtest and live parity; supply-chain practices | LGPL-3.0 (re-verify), verified |
| 8 | [barter-rs/barter-rs](https://github.com/barter-rs/barter-rs) | Rust trading framework structure | Re-verify |
| 9 | [ChironMind/RustTI](https://github.com/ChironMind/RustTI) | Pure-Rust library with 70+ indicators; cross-check values | Verified (docs.rs, version 2.2.0) |
| 10 | [greyblake/ta-rs](https://github.com/greyblake/ta-rs) | Streaming `next()` indicator API design | MIT, verified; last crates.io release 2021 |
| 11 | [TA-Lib/ta-lib](https://github.com/TA-Lib/ta-lib) | Source of golden test vectors | Re-verify |
| 12 | [tauri-apps/tauri](https://github.com/tauri-apps/tauri) | Desktop shell, capabilities, bundler | Re-verify |
| 13 | [mozilla/uniffi-rs](https://github.com/mozilla/uniffi-rs) | Rust-to-Kotlin bindings | Re-verify |
| 14 | [freqtrade/freqtrade](https://github.com/freqtrade/freqtrade) | Strategy interface, backtesting, hyperopt, protections | GPL-3.0, study only (re-verify) |
| 15 | [hummingbot/hummingbot](https://github.com/hummingbot/hummingbot) | Market-making connectors, order-book handling, rate limits | Apache-2.0 (re-verify) |
| 16 | [QuantConnect/Lean](https://github.com/QuantConnect/Lean) | Fee, slippage, and brokerage models; event-driven engine | Apache-2.0 (re-verify) |
| 17 | [kernc/backtesting.py](https://github.com/kernc/backtesting.py) | Compact definitions of performance metrics | AGPL-3.0, study only (re-verify) |
| 18 | [OpenBB-finance/OpenBB](https://github.com/OpenBB-finance/OpenBB) | Provider abstraction and data standardisation | AGPL-3.0, study only (re-verify) |
| 19 | [ccxt/ccxt](https://github.com/ccxt/ccxt) | Normalising exchange symbols, limits, and error types | MIT (re-verify) |
| 20 | [ranaroussi/yfinance](https://github.com/ranaroussi/yfinance) | Prototype end-of-day `.JK` data; unofficial, check terms | Apache-2.0 (re-verify) |
| 21 | [fzn0x/idx](https://github.com/fzn0x/idx) | CLI and MCP server exposing IDX broker summary, foreign flow, technical signals; shows which IDX fields exist | Check licence; verified |
| 22 | [NeaByteLab/IDX-API](https://github.com/NeaByteLab/IDX-API) | Pipeline that syncs IDX data into SQLite; schema reference | Check licence; verified |
| 23 | [ollama/ollama](https://github.com/ollama/ollama) | Local runtime, REST API, structured output | MIT (re-verify); `gemma4:e2b` verified on the Ollama library |
| 24 | [AI4Finance-Foundation/FinGPT](https://github.com/AI4Finance-Foundation/FinGPT) | Financial sentiment data and approaches | Re-verify |
| 25 | [cameronsjo/spec-compare](https://github.com/cameronsjo/spec-compare) | Comparison of spec-driven development tools (updated July 2026) | Verified |
| 26 | [Fission-AI/OpenSpec](https://github.com/Fission-AI/OpenSpec) | Spec deltas workflow | Verified via Thoughtworks Radar and DEV article |
| 27 | [github/spec-kit](https://github.com/github/spec-kit) | Reference for constitution-style rules | Verified via DEV article |

**Data-source note for IDX flow.** Broker-level statistics exist in licensed terminals, and a LSEG developer thread says per-broker cumulative trade data is reachable through dedicated instrument codes rather than a simple endpoint. Retail apps such as Pluang describe their broker data as built from the exchange's daily broker trading data and refreshed once a day. Plan P3 around end-of-day data and decide the source before building (open question 1).

## 16. GitHub repository plan

The repository is not created yet. This is the exact configuration to apply.

**Name:** `marketlens` (check availability). **Description:** Open, local-first market analysis workstation: TradingView-style charts, explainable buy and sell signals, IDX broker flow and fundamentals, with local AI. Rust core; Windows and Android apps.

**Topics:** `trading`, `technical-analysis`, `backtesting`, `algorithmic-trading`, `rust`, `tauri`, `kotlin-multiplatform`, `jetpack-compose`, `android`, `windows`, `candlestick-chart`, `indonesia-stock-exchange`, `cryptocurrency`, `forex`, `sentiment-analysis`, `ollama`, `gemma`, `local-first`, `fintech`, `idx`.

**Layout**

```text
marketlens/
  README.md  LICENSE  CHANGELOG.md  AGENTS.md  justfile
  CONTRIBUTING.md  SECURITY.md  CODE_OF_CONDUCT.md
  .github/  workflows/ (ci, security, release)  ISSUE_TEMPLATE/  CODEOWNERS  dependabot.yml
  crates/   mv-domain  mv-indicators  mv-signals  mv-backtest  mv-data  mv-store  mv-llm  mv-app  mv-ffi
  apps/     desktop/ (Tauri + React)   android/ (KMP modules)
  design/   tokens.json
  strategies/  *.toml (versioned rules)
  fixtures/    golden vectors, synthetic broker data, recorded API responses
  docs/     prd.md  adr/  user-flows.md  provenance.md  tooling.md  screenshots/
```

**README outline**

```text
# MarketLens                       <- hero screenshot (light and dark)
badges: release version, CI, coverage, licence
One-paragraph overview and the "not investment advice" line
Release: v0.x.y  (what is new, link to CHANGELOG)
Features (grouped: chart, indicators, signals, flow, fundamentals, sentiment, local AI)
Screenshots (captured from automated runs with realistic data)
User flows (Mermaid diagrams from section 6)
Architecture (diagram from section 7)
Install: Windows MSI, Android APK or AAB, requirements, optional Ollama and model pull
How to use: first run, provider keys, watchlist, chart and drawings,
  signals and factor breakdown, flow tab, fundamentals, backtest lab, alerts
Data sources and limits (what is end-of-day, what each provider needs)
Development: build, `just verify`, test layers, contributing
Roadmap and release history
Author: Reyna (name, role, links you choose to publish)
Licence and disclaimer
```

**Repository settings**

- Licence: Apache-2.0 recommended (patent grant); MIT if you prefer brevity. Keep copyleft references out of the code.
- Main branch protected: pull request required, status checks required, signed commits, linear history.
- Trunk-based development with short-lived branches and Conventional Commits. Each sprint ends with README and CHANGELOG updates, a semantic version bump, merge, push, and a GitHub Release.
- Releases carry notes, checksums, an SBOM, a signed Windows installer, and an Android bundle. Windows code signing needs a certificate; budget for it before v1.0.0.

| Release | Phase | Headline |
| --- | --- | --- |
| v0.1.0 | P1 | Desktop chart, indicators, drawings, IDX and crypto data |
| v0.2.0 | P2 | Signals, backtest lab, alerts |
| v0.3.0 | P3 | Broker flow and fundamental ratings |
| v0.4.0 | P4 | Sentiment and local AI explanations |
| v0.5.0 | P5 | Android app |
| v1.0.0 | P6 | Forex, hardening, signed installers |

## 17. Risks, legal notes, and open questions

| Risk | Mitigation |
| --- | --- |
| Data licensing and terms of service (exchange data, scraping) | Bring-your-own-key adapters, official sources where possible, no market data in the repo, synthetic fixtures, legal check before a public launch |
| Signals read as investment advice; advisory activity can be regulated in Indonesia (re-verify with OJK rules or counsel) | Analytics framing, no personalised recommendations, no order execution, disclaimers in the app and README |
| Misleading backtests | Costs and lot rules modelled, walk-forward with out-of-sample reporting, a note on multiple testing, published seeds and data manifests |
| Broker-flow over-interpretation | Limits shown in the UI; event study published, including null results |
| Small-model errors | Advisory role only, schema validation, number checks, template fallback |
| Solo-developer scope | Phased releases; cut order if time runs short: forex, user-defined indicators, native Android chart, crypto flow proxies |
| On-device memory on phones | RAM check, optional feature, graceful fallback |
| UniFFI or WebView2 friction | P0 spikes with ADR fallbacks; WebView2 bootstrapper in the installer |
| Supply chain (crates, npm, Gradle, skills, MCP servers) | Lockfiles, `cargo-deny`, `cargo-vet`, Dependabot, vetting checklist in section 14 |

**Open questions**

1. Which source will provide IDX broker summary and financial reports: a licensed vendor, a third-party API, or manual import? This decides how real P3 can be.
2. Apache-2.0 or MIT for the repository?
3. Is 8 GB RAM the right minimum for on-device AI on Android, or should the feature be limited to newer devices?
4. Is iOS out of scope for v1? The Kotlin modules could add it later.
5. Do you want the name MarketLens, or a different name before the repository is created?

## 18. Sources

Checked on 6 December 2026 through search results, not full-page reads; re-verify anything you plan to depend on.

- [Gemma 4 in the Ollama library](https://registry.ollama.ai/library/gemma4): variants, sizes, 128K context, benchmark table
- [Gemma 4 announcement, Google](https://blog.google/innovation-and-ai/technology/developers-tools/gemma-4)
- [Gemma 4 E2B in LM Studio](https://lmstudio.ai/models/google/gemma-4-e2b): memory minimum
- [KLineChart](https://github.com/klinecharts/KLineChart) and [react-klinecharts-ui releases](https://github.com/NemeZZiZZ/react-klinecharts-ui/releases)
- [NautilusTrader on PyPI](https://pypi.org/project/nautilus-trader)
- [RustTI on docs.rs](https://docs.rs/crate/rust_ti/latest) and [ta on docs.rs](https://docs.rs/crate/ta/latest)
- [kline-chart-kmp on klibs.io](https://klibs.io/project/Icyoung/kline-chart-kmp), [wickplot on Maven Central](https://central.sonatype.com/artifact/io.github.earlisreal/wickplot), [HDCharts/charts](https://github.com/HDCharts/charts)
- [fzn0x/idx wiki](https://github.com/fzn0x/idx/wiki) and [NeaByteLab/IDX-API](https://github.com/NeaByteLab/IDX-API)
- [LSEG developer thread on IDX broker data](https://community.developers.refinitiv.com/discussion/54133/does-idxs-cumulative-trade-for-broker-foreign-investor-available-in-any-api) and [Pluang broker activity FAQ](https://pluang.com/en/faq/indonesian-stocks/indonesian-stocks-information/apa-itu-tab-broker-activity-saham-indonesia-di-pluang)
- [Thoughtworks Radar: OpenSpec](https://www.thoughtworks.com/radar/tools/openspec) and [Spec Kit vs BMAD vs OpenSpec](https://dev.to/willtorber/spec-kit-vs-bmad-vs-openspec-choosing-an-sdd-framework-in-2026-d3j)
