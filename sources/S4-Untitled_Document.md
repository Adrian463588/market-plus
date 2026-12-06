Below is a complete, production-oriented blueprint: a **Product Requirements Document (PRD)** , a **reference-repository shortlist**, a **skills & methodology activation plan**, and a **GitHub repository specification** for a cross-platform (Windows + Android) trading platform built in **Rust** and **Kotlin Multiplatform / Compose Multiplatform**, with local LLM intelligence, broker-summary accumulation/distribution analytics, and a TradingView-class open charting experience.

---

# Part 1 — Product Requirements Document (PRD)

## 1. Executive Summary

The proposed platform — working title **Aperture Markets** — is a Windows desktop and Android application that unifies technical analysis, fundamental analysis, market-maker (bandarmologi) intelligence, crypto sentiment, and local-LLM-driven signal synthesis into one open, unrestricted workspace. It is designed as a portfolio-grade artefact for investment-bank engineering review: every layer is specified, testable, and traceable to a reference implementation or a verified library.

The platform consumes multi-asset market data (IDX equities, crypto CEX/DEX venues, forex), computes a full indicator suite, exposes a manual annotation canvas, and runs local models (Gemma 4 E2B via Ollama on Windows; LiteRT-LM/KMP or Llamatik on Android) to produce structured, explainable buy/sell signals rather than opaque “AI black boxes.”

---

## 2. Project Overview

| Dimension | Description |
|---|---|
| **Product name** | Aperture Markets (working title) |
| **Platforms** | Windows desktop (Rust native), Android (KMP + Compose Multiplatform) |
| **Primary users** | Retail-to-semi-professional traders, market analysts, engineering reviewers evaluating bank-grade architecture |
| **Core value proposition** | One open platform that combines TradingView-style charting, MetaTrader-style automated signals, broker-summary accumulation/distribution analytics, and local LLM reasoning — without subscription walls or closed indicator ecosystems |
| **Differentiator** | Broker-summary bandarmologi for IDX, crypto market-maker sentiment, and fully local LLM inference with structured JSON output |
| **Deployment model** | Offline-first on mobile; local-first on desktop with optional cloud data APIs |

---

## 3. Goals and Non-Goals

### 3.1 Goals

1. Deliver a **production-grade charting surface** with candlestick/OHLC/Heikin-Ashi/line/area/histogram series, multi-pane layouts, drawing tools (trendlines, Fibonacci, channels, pitchforks, patterns), and annotation persistence.
2. Implement a **complete technical-indicator engine** in Rust with Kotlin/Swift bindings, covering SMA/EMA/WMA, MACD, RSI, Stochastic, Bollinger Bands, ATR, ADX, Ichimoku, pivot points, and Fibonacci retracement.
3. Integrate **fundamental analysis** for IDX-listed companies (LQ45 / Kompas 100) using quarterly financial statements, ratios, and point-in-time fundamentals.
4. Provide **broker-summary accumulation/distribution analytics** for IDX using broker flow data, foreign flow, and bandarmologi heuristics.
5. Provide **crypto market-maker sentiment** using order-flow, open interest, funding rates, long/short ratios, and social sentiment APIs.
6. Run **local LLMs** on both platforms with structured JSON schema output and function calling, producing explainable signal objects.
7. Ship a **pastel, accessible, low-cognitive-load UI** with consistent design tokens and micro-interactions.
8. Follow **spec-driven development** (GitHub Spec Kit or OpenSpec), TDD, Clean Architecture, and event-driven design.

### 3.2 Non-Goals

- Direct order execution to brokers or exchanges in v1 (signals and analysis only).
- Regulatory licensing as an investment adviser.
- Real-time tick-by-tick HFT execution latency.
- Web or iOS deployment in the initial release (KMP architecture preserves the path).

---

## 4. Personas

| Persona | Primary need | Key features used |
|---|---|---|
| **Andi — IDX swing trader** | Know whether a stock is being accumulated or distributed before entering | Broker summary, bandarmologi phase detection, LQ45 fundamentals, MA/RSI confluence |
| **Maya — crypto analyst** | Gauge market-maker positioning and social sentiment across CEX venues | Order-flow, OI/funding, long-short ratio, crypto sentiment API, local LLM synthesis |
| **Rizky — engineering reviewer at a bank** | Verify architectural rigour, test coverage, and spec traceability | PRD, sequence diagrams, schema, CI pipelines, coverage reports |
| **Sari — discretionary chartist** | Draw levels, annotate setups, and save chart state | Drawing canvas, multi-pane sync, JSON state persistence |

---

## 5. Functional Requirements

### 5.1 Charting & Visualisation

| ID | Requirement | Priority |
|---|---|---|
| CHT-01 | Render candlestick, OHLC, Heikin-Ashi, line, area, baseline, and histogram series | Must |
| CHT-02 | Support multiple synchronized panes with independent price scales and draggable dividers | Must |
| CHT-03 | Provide 20+ drawing tools: trendlines, channels, Fibonacci retracements, pitchforks, Gann fans, Elliott waves, ranges, positions, text | Must |
| CHT-04 | Persist chart state (viewport, drawings, indicators) to JSON and restore across sessions | Must |
| CHT-05 | Support linear, logarithmic, percentage, and indexed price scales | Should |
| CHT-06 | Provide crosshair sync, price markers, and screenshot export | Should |

The Rust ecosystem already provides charting libraries that meet CHT-01 through CHT-06: **FerroChart** is a GPU-rendered financial chart library with 30 built-in indicators, 29 drawing tools, multi-pane sync, JSON state persistence, and a single Rust core that runs on native backends (Metal, Vulkan, DirectX 12) and WebAssembly. **feather-charts** is an Iced-native port of TradingView Lightweight Charts with six series, synchronized panes, and editable primitives.

### 5.2 Technical Indicators

| ID | Requirement | Priority |
|---|---|---|
| IND-01 | Compute SMA/EMA/WMA/ALMA/KAMA/LSMA incrementally (stateful, candle-by-candle) | Must |
| IND-02 | Compute MACD, RSI, Stochastic oscillator, Bollinger Bands, ATR, ADX, Ichimoku | Must |
| IND-03 | Compute pivot points (standard, Fibonacci, Camarilla, Woodie) | Must |
| IND-04 | Compute Fibonacci retracement levels from swing highs/lows | Must |
| IND-05 | Detect chart patterns (flags, pennants, triangles, head-and-shoulders) | Should |
| IND-06 | Expose indicator values to the LLM signal engine as typed structs | Must |

**Nova** (Rust) provides stateful, incremental technical analysis with cross-language bindings for Kotlin, Swift, Python, and JavaScript. **TA-Lib** remains the reference implementation for standard indicators (MACD, RSI, Stochastic, Bollinger Bands) and offers Rust bindings. **wickra** is a streaming-first Rust core with native bindings. For standard oscillators, TA-Lib or a Rust-native reimplementation should be used; Nova is strongest for adaptive and under-used indicators.

### 5.3 Fundamental Analysis (IDX)

| ID | Requirement | Priority |
|---|---|---|
| FUN-01 | Fetch quarterly financial statements for LQ45 / Kompas 100 constituents | Must |
| FUN-02 | Compute valuation ratios (PER, PBV, EV/EBITDA), profitability ratios (ROE, ROA, margins), and leverage ratios | Must |
| FUN-03 | Compare latest quarter against trailing four-quarter trend and sector median | Must |
| FUN-04 | Generate a fundamental signal object (`bullish` / `neutral` / `bearish`) with contributing factors | Must |
| FUN-05 | Support point-in-time fundamentals to avoid look-ahead bias in backtesting | Should |

The **Sectors API** provides IDX quarterly financial statements, company reports, valuation data, and a stock screener, all in JSON with an API key. The **jv-idx-mcp** server exposes `get_stock_fundamental` (balance sheet, income statement, ratios from IndoPremier) and `get_company_profile` from idx.co.id. These can serve as primary or fallback data sources.

### 5.4 Broker-Summary Accumulation & Distribution (IDX)

| ID | Requirement | Priority |
|---|---|---|
| BRK-01 | Ingest broker summary data: top buyers/sellers by lot volume, net value, average buy/sell price, and foreign flow | Must |
| BRK-02 | Classify each broker as accumulating or distributing using net-value sign, buy dominance, average-price spread, and consistency over a rolling window | Must |
| BRK-03 | Compute a **bandarmologi phase score** in `[-100, +100]` with thresholds: `<= -15` big distribution, `-15 < x <= -5` distribution, `-5 < x < +5` neutral, `+5 <= x < +15` accumulation, `>= +15` big accumulation | Must |
| BRK-04 | Identify top accumulating and distributing broker codes per symbol over configurable windows (1D, 1W, 1M) | Must |
| BRK-05 | Feed the phase score and broker rankings into the LLM signal engine as structured context | Must |

The bandarmologi approach is well-established in the Indonesian market: broker summary data reveals whether large brokers or foreign investors are accumulating or distributing, using net value (`buy_value - sell_value`), buy dominance, average buy-vs-sell price spread, and consistency of active days. The **Sectors API** exposes broker summary per stock, top buyers and sellers, broker activity by code, accumulation and distribution, and daily foreign flow. The **jv-idx-mcp** server provides `get_broker_summary`, `get_broker_flow`, and `get_broker_flow_cumulative` tools.

### 5.5 Crypto Market-Maker Sentiment

| ID | Requirement | Priority |
|---|---|---|
| CRY-01 | Ingest order-book snapshots, open interest, funding rates, and long/short ratios from CEX connectors | Must |
| CRY-02 | Compute a market-maker positioning score from OI delta, funding-rate sign, LSR deviation, and order-book imbalance | Must |
| CRY-03 | Ingest social sentiment from a verified API (Reddit and X/Twitter coverage) | Should |
| CRY-04 | Combine market-maker positioning and social sentiment into a composite crypto signal | Must |
| CRY-05 | Support at least Binance, Coinbase, and one DEX venue via a unified connector abstraction | Must |

**digdigdig3** is a unified async Rust API for 43+ exchange connectors covering crypto CEX, DEX, stocks, and forex, with REST and WebSocket support and a three-tier data-depth model (L1 price/OHLCV → L2 order book → L3 execution). The **crypto-analyzer** project demonstrates a market-maker-perspective analysis pipeline using Binance public APIs, OI, funding rates, long/short ratio, and multi-timeframe technicals. The **Adanos** SDK provides Reddit and X/Twitter crypto sentiment with mention-level data.

### 5.6 Local LLM Signal Engine

| ID | Requirement | Priority |
|---|---|---|
| LLM-01 | On Windows, call a local Ollama daemon at `http://localhost:11434` with structured JSON schema output (`format` field) | Must |
| LLM-02 | On Android, run Gemma 4 E2B (or equivalent) via LiteRT-LM/KMP, Llamatik, or a compatible KMP inference engine | Must |
| LLM-03 | Constrain model output to a `SignalObject` JSON schema: `{ action, confidence, horizon, contributing_factors[], risk_flags[], explanation }` | Must |
| LLM-04 | Use function calling to let the model request additional indicator or fundamental data before emitting a signal | Should |
| LLM-05 | Never send raw user portfolio data off-device; all inference is local | Must |

Ollama’s native API supports `/api/chat` with a `format` field that accepts a full JSON Schema, constraining the model to emit conforming JSON, and a `tools` array for function calling. On Android, **litertlm-kmp** wraps Google’s LiteRT-LM for running Gemma-family models on-device, with stateful KV-cache sessions, function calling (typed Kotlin schema → OpenAPI JSON), and hardware-tier gating; Gemma 4 E2B is ~2.6 GB and Apache-2.0. **Llamatik** is a Kotlin Foundation Grant winner that provides a single Kotlin API for Android, iOS, Desktop, and WASM, with an agent framework, RAG, and streaming. Gemma 4 E2B has 2.3B active parameters, 5.1B total, 128K context, and text/image/audio modalities.

### 5.7 Mobile Architecture

| ID | Requirement | Priority |
|---|---|---|
| MOB-01 | Share domain logic, networking, and indicator orchestration via `commonMain` | Must |
| MOB-02 | Use Compose Multiplatform for UI on Android (and desktop preview) | Must |
| MOB-03 | Use Room (with BundledSQLiteDriver) for local storage and Koin for DI | Must |
| MOB-04 | Use Ktor with WebSockets for real-time data streams | Must |
| MOB-05 | Use `kotlinx-datetime` instead of `java.time` in common code | Must |
| MOB-06 | Use per-module resource namespaces in multi-module Compose projects | Must |

The **Gainful** reference architecture validates Clean Architecture + MVI + Room + Ktor + Koin on KMP, and documents the three main pitfalls: `java.time` unavailability in `commonMain`, iOS static framework configuration, and resource ID collisions across Gradle modules. Ktor’s WebSocket client allows a single shared WebSocket layer with `expect`/`actual` for reconnection and message parsing.

### 5.8 Rust ↔ Kotlin Interop

| ID | Requirement | Priority |
|---|---|---|
| FFI-01 | Expose the Rust indicator and analytics engine to Kotlin via UniFFI with a single `commonMain` binding | Must |
| FFI-02 | Build the Rust crate as a shared library (`cdylib`/`staticlib`) and link it into the KMP framework | Must |
| FFI-03 | Annotate UniFFI-generated data classes with `@kotlinx.Serializable` | Should |

The **UniFFI Kotlin Multiplatform bindings** fork generates a single `commonMain` binding for iOS, Android, and Desktop, avoiding JVM-only JNA dependencies. **Gobley** provides a Gradle plugin that automatically builds and links Rust libraries to Kotlin projects via UniFFI, detecting kotlinx-serialization and annotating generated data classes.

---

## 6. Non-Functional Requirements

| Category | Requirement | Target |
|---|---|---|
| **Performance** | Chart pan/zoom at 60 fps with 1M bars; indicator update latency < 16 ms | Must |
| **Performance** | Cold start on Windows < 2 s; Android < 3 s | Should |
| **Reliability** | No panics in public Rust API; no unsafe in core charting | Must |
| **Reliability** | WebSocket auto-reconnect with exponential backoff | Must |
| **Security** | API keys stored in OS keychain / Android Keystore; never logged | Must |
| **Security** | No telemetry from local LLM inference | Must |
| **Accessibility** | WCAG 2.2 AA contrast for all data text; reduced-motion respect | Must |
| **Offline** | Mobile app fully functional for cached data and on-device inference | Must |
| **Testability** | Unit, integration, property-based, and E2E tests in CI | Must |
| **Maintainability** | Clean Architecture, SOLID, DRY, KISS, YAGNI; backward-compatible public APIs | Must |
| **Localisation** | English and Bahasa Indonesia in v1 | Should |

---

## 7. Core Features

### 7.1 Unified Signal Dashboard

A single screen that aggregates:

- **Technical confluence score** (indicator alignment across timeframes)
- **Fundamental signal** (latest quarter + trend)
- **Bandarmologi phase** (accumulation/distribution score and top brokers)
- **Crypto market-maker score** (OI, funding, LSR, order-book imbalance)
- **Social sentiment score** (Reddit/X)
- **LLM synthesis** (`SignalObject` with explanation)

The dashboard is the primary decision surface. It must be readable at a glance and drillable to every contributing factor.

### 7.2 Chart Workspace

- Multi-pane chart with synchronized pan/zoom
- 20+ drawing tools with undo/redo
- Indicator overlays and sub-panes
- Save/load chart state to JSON
- Export PNG
- Crosshair readout with OHLCV and indicator values

### 7.3 Bandarmologi Explorer (IDX)

- Per-symbol broker summary table (top buyers/sellers, net value, average price)
- Phase score gauge with thresholds
- Rolling accumulation/distribution trend chart
- Foreign-flow overlay
- Broker-code leaderboard across windows

### 7.4 Crypto Market-Maker Radar

- OI and funding-rate chart
- Long/short ratio deviation
- Order-book imbalance heatmap
- Social sentiment time series
- Composite market-maker score

### 7.5 Local AI Analyst

- Ask questions about the current symbol: “Why is this a sell?”
- Receive a structured `SignalObject` with contributing factors and risk flags
- Function calling to request additional data
- Fully offline on mobile

---

## 8. User Flows

### 8.1 Flow A — IDX Swing Trade Decision

```
Launch app → Select “IDX” universe → Search BBCA
→ Dashboard loads: technical score, fundamental signal, bandarmologi phase
→ User taps “Bandarmologi” → Broker table + phase gauge
→ User taps “Chart” → Candlestick with MA20/MA45/MA30, RSI pane
→ User draws a Fibonacci retracement from swing low to high
→ User taps “AI Analyst” → LLM receives structured context
→ SignalObject returned: action=BUY, confidence=0.72, factors=[...], risk_flags=[...]
→ User saves chart state and exports PNG
```

### 8.2 Flow B — Crypto Market-Maker Scan

```
Launch app → Select “Crypto” → Choose Binance USDT-M perpetuals
→ Scan list shows symbols ranked by composite MM score
→ User opens BTCUSDT → Radar shows OI ↑, funding positive, LSR 2.1, order-book bid-heavy
→ Social sentiment tab shows Reddit mentions trending positive
→ User taps “AI Analyst” → SignalObject: action=HOLD, confidence=0.58, risk_flags=[“funding overheating”]
→ User adds symbol to watchlist
```

### 8.3 Flow C — Annotation and Review

```
Open chart → Select “Trendline” tool → Draw line across two swing lows
→ Select “Fibonacci” → Auto-levels appear between swing points
→ Add text annotation “Breakout retest”
→ Save state → Later reopen → All drawings restored
```

### 8.4 Flow D — Offline Mobile Analysis

```
Launch Android app (no network) → Cached OHLCV and indicator values load
→ On-device Gemma 4 E2B runs via LiteRT-LM
→ User asks “Is this accumulation?” → LLM returns SignalObject with explanation
→ No data leaves the device
```

---

## 9. Architecture

### 9.1 High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                        Presentation Layer                            │
│  Windows: Rust + Iced/egui          Android: Compose Multiplatform   │
│  ┌──────────────────────┐          ┌──────────────────────────────┐ │
│  │ Charting Widget      │          │ Dashboard / Chart Canvas     │ │
│  │ Dashboard / Radar    │          │ Bandarmologi / AI Analyst    │ │
│  └──────────────────────┘          └──────────────────────────────┘ │
└──────────────────────────────┬──────────────────────────────────────┘
                               │  ViewModels (MVI)
┌──────────────────────────────▼──────────────────────────────────────┐
│                        Domain Layer (KMP commonMain)                │
│  ┌─────────────┐ ┌──────────────┐ ┌──────────────┐ ┌─────────────┐ │
│  │ Signal      │ │ Indicator    │ │ Bandarmologi │ │ Fundamental │ │
│  │ Orchestrator│ │ Engine (FFI) │ │ Analyzer     │ │ Analyzer    │ │
│  └─────────────┘ └──────────────┘ └──────────────┘ └─────────────┘ │
│  ┌─────────────┐ ┌──────────────┐ ┌──────────────┐ ┌─────────────┐ │
│  │ Crypto MM   │ │ Sentiment    │ │ LLM Gateway  │ │ Chart State │ │
│  │ Analyzer    │ │ Analyzer     │ │ (local)      │ │ Manager     │ │
│  └─────────────┘ └──────────────┘ └──────────────┘ └─────────────┘ │
└──────────────────────────────┬──────────────────────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────────┐
│                        Data Layer                                   │
│  ┌─────────────┐ ┌──────────────┐ ┌──────────────┐ ┌─────────────┐ │
│  │ Market Data │ │ Fundamental  │ │ Broker Flow  │ │ Sentiment   │ │
│  │ Connectors  │ │ Connectors   │ │ Connectors   │ │ Connectors  │ │
│  │ (Rust)      │ │ (Ktor/Rust)  │ │ (Ktor/Rust)  │ │ (Ktor)      │ │
│  └─────────────┘ └──────────────┘ └──────────────┘ └─────────────┘ │
│  ┌─────────────┐ ┌──────────────┐ ┌──────────────┐ ┌─────────────┐ │
│  │ Room /      │ │ JSON Chart   │ │ API Key      │ │ Ollama /    │ │
│  │ SQLite Cache│ │ State Store  │ │ Vault        │ │ LiteRT-LM   │ │
│  └─────────────┘ └──────────────┘ └──────────────┘ └─────────────┘ │
└─────────────────────────────────────────────────────────────────────┘
```

### 9.2 Rust Core Responsibilities

- Chart rendering (FerroChart or feather-charts)
- Stateful indicator computation (Nova, TA-Lib bindings, or native Rust)
- Bandarmologi phase scoring
- Crypto market-maker scoring
- Data normalisation and connector abstraction (digdigdig3 / tvdata-rs)
- Exposed to Kotlin via UniFFI

### 9.3 Kotlin Multiplatform Responsibilities

- Domain orchestration and use cases
- LLM gateway abstraction (`expect`/`actual`: Ollama on Windows, LiteRT-LM/Llamatik on Android)
- Room caching
- Ktor networking and WebSocket streams
- Compose UI
- DI with Koin

### 9.4 Event-Driven Backbone

The platform uses an internal event bus for:

- `MarketDataTick`
- `IndicatorUpdated`
- `SignalGenerated`
- `ChartStateChanged`
- `BrokerFlowIngested`

Rust connectors emit events; domain analyzers consume them. **barter-rs** is an open-source Rust framework for event-driven live-trading and backtesting systems. **NautilusTrader** provides a production-grade Rust-native event-driven backtesting engine with deterministic architecture. **Athenas-Pallas** is another lightweight Rust event-driven backtesting framework.

---

## 10. Sequence Diagrams

### 10.1 Sequence: IDX Signal Generation

```
User                UI (KMP)           Domain Orchestrator      Rust Core (FFI)         Data Connectors        LLM Gateway
 │                    │                       │                       │                       │                     │
 │ Tap "Analyze"      │                       │                       │                       │                     │
 ├───────────────────>│                       │                       │                       │                     │
 │                    │ generateSignal(sym)   │                       │                       │                     │
 │                    ├──────────────────────>│                       │                       │                     │
 │                    │                       │ fetchOHLCV(sym)       │                       │                     │
 │                    │                       ├──────────────────────────────────────────────>│                     │
 │                    │                       │<──────────────────────────────────────────────┤                     │
 │                    │                       │ computeIndicators()   │                       │                     │
 │                    │                       ├──────────────────────>│                       │                     │
 │                    │                       │<──────────────────────┤                       │                     │
 │                    │                       │ fetchBrokerSummary()  │                       │                     │
 │                    │                       ├──────────────────────────────────────────────>│                     │
 │                    │                       │<──────────────────────────────────────────────┤                     │
 │                    │                       │ computeBandarmologi() │                       │                     │
 │                    │                       ├──────────────────────>│                       │                     │
 │                    │                       │<──────────────────────┤                       │                     │
 │                    │                       │ fetchFundamentals()   │                       │                     │
 │                    │                       ├──────────────────────────────────────────────>│                     │
 │                    │                       │<──────────────────────────────────────────────┤                     │
 │                    │                       │ buildContext()        │                       │                     │
 │                    │                       │────────────────────────────────────────────────────────────────────>│
 │                    │                       │                       │                       │   SignalObject JSON │
 │                    │                       │<────────────────────────────────────────────────────────────────────┤
 │                    │<──────────────────────┤                       │                       │                     │
 │<───────────────────┤ render SignalObject   │                       │                       │                     │
```

### 10.2 Sequence: Crypto Market-Maker Scan

```
User          UI          Crypto MM Analyzer       Exchange Connector        Sentiment API        LLM Gateway
 │             │                  │                       │                       │                   │
 │ Scan BTC    │                  │                       │                       │                   │
 ├────────────>│                  │                       │                       │                   │
 │             │ scan(symbols)    │                       │                       │                   │
 │             ├─────────────────>│                       │                       │                   │
 │             │                  │ subscribeOHLCV()      │                       │                   │
 │             │                  ├──────────────────────>│                       │                   │
 │             │                  │ subscribeOI/Funding() │                       │                   │
 │             │                  ├──────────────────────>│                       │                   │
 │             │                  │ fetchSentiment()      │                       │                   │
 │             │                  ├──────────────────────────────────────────────>│                   │
 │             │                  │<──────────────────────────────────────────────┤                   │
 │             │                  │ computeMMScore()      │                       │                   │
 │             │                  │ buildContext()        │                       │                   │
 │             │                  ├──────────────────────────────────────────────────────────────────>│
 │             │                  │                       │                       │  SignalObject     │
 │             │                  │<──────────────────────────────────────────────────────────────────┤
 │             │<─────────────────┤                       │                       │                   │
 │<────────────┤ render ranked list                      │                       │                   │
```

### 10.3 Sequence: Chart Annotation Save

```
User             Chart Canvas          Chart State Manager          Room / File Store
 │                    │                        │                          │
 │ Draw trendline     │                        │                          │
 ├───────────────────>│                        │                          │
 │                    │ onDrawingChanged()     │                          │
 │                    ├───────────────────────>│                          │
 │                    │                        │ serializeToJson()        │
 │                    │                        ├─────────────────────────>│
 │                    │                        │                          │ persist
 │                    │                        │<─────────────────────────┤
 │                    │                        │ emit StateSaved          │
 │<───────────────────┤ toast "Saved"          │                          │
```

---

## 11. Database Schema

### 11.1 Core Tables (SQLite / Room)

```sql
-- Instruments
CREATE TABLE instruments (
    id              TEXT PRIMARY KEY,          -- "IDX:BBCA", "BINANCE:BTCUSDT"
    symbol          TEXT NOT NULL,
    asset_class     TEXT NOT NULL CHECK (asset_class IN ('equity','crypto','forex')),
    exchange        TEXT NOT NULL,
    currency        TEXT NOT NULL,
    name            TEXT,
    sector          TEXT,
    created_at      INTEGER NOT NULL,
    updated_at      INTEGER NOT NULL
);

-- OHLCV bars (partitioned by instrument + timeframe)
CREATE TABLE ohlcv (
    instrument_id   TEXT NOT NULL REFERENCES instruments(id),
    timeframe       TEXT NOT NULL,             -- "1m","5m","1h","4h","1d","1w"
    open_time       INTEGER NOT NULL,
    open            REAL NOT NULL,
    high            REAL NOT NULL,
    low             REAL NOT NULL,
    close           REAL NOT NULL,
    volume          REAL NOT NULL,
    turnover        REAL,
    PRIMARY KEY (instrument_id, timeframe, open_time)
);

-- Indicator snapshots (stateful output per bar)
CREATE TABLE indicator_values (
    instrument_id   TEXT NOT NULL,
    timeframe       TEXT NOT NULL,
    indicator       TEXT NOT NULL,             -- "SMA", "MACD", "RSI", "BBANDS"
    params_hash     TEXT NOT NULL,             -- hash of parameters
    open_time       INTEGER NOT NULL,
    value_json      TEXT NOT NULL,             -- typed JSON for multi-output indicators
    PRIMARY KEY (instrument_id, timeframe, indicator, params_hash, open_time)
);

-- Broker summary (IDX bandarmologi)
CREATE TABLE broker_summary (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    instrument_id   TEXT NOT NULL REFERENCES instruments(id),
    trade_date      TEXT NOT NULL,             -- ISO date
    broker_code     TEXT NOT NULL,
    buy_lot         REAL NOT NULL,
    sell_lot        REAL NOT NULL,
    buy_value       REAL NOT NULL,
    sell_value      REAL NOT NULL,
    net_value       REAL NOT NULL,             -- buy_value - sell_value
    avg_buy_price   REAL,
    avg_sell_price  REAL,
    foreign_flag    INTEGER NOT NULL DEFAULT 0,
    UNIQUE(instrument_id, trade_date, broker_code)
);

-- Bandarmologi phase scores
CREATE TABLE bandarmologi_scores (
    instrument_id   TEXT NOT NULL,
    trade_date      TEXT NOT NULL,
    window_days     INTEGER NOT NULL,
    phase_score     REAL NOT NULL,             -- -100..+100
    phase_label     TEXT NOT NULL,             -- big_distribution..big_accumulation
    top_accumulators_json TEXT,
    top_distributors_json TEXT,
    PRIMARY KEY (instrument_id, trade_date, window_days)
);

-- Fundamental snapshots
CREATE TABLE fundamentals (
    instrument_id   TEXT NOT NULL,
    period_end      TEXT NOT NULL,             -- "2026-Q3"
    statement_type  TEXT NOT NULL,             -- "balance","income","cashflow","ratios"
    data_json       TEXT NOT NULL,
    created_at      INTEGER NOT NULL,
    PRIMARY KEY (instrument_id, period_end, statement_type)
);

-- Crypto market-maker snapshots
CREATE TABLE crypto_mm_snapshots (
    instrument_id   TEXT NOT NULL,
    snapshot_time   INTEGER NOT NULL,
    open_interest   REAL,
    funding_rate    REAL,
    long_short_ratio REAL,
    orderbook_imbalance REAL,
    mm_score        REAL,
    sentiment_score REAL,
    PRIMARY KEY (instrument_id, snapshot_time)
);

-- Signals (audit trail)
CREATE TABLE signals (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    instrument_id   TEXT NOT NULL,
    timeframe       TEXT NOT NULL,
    generated_at    INTEGER NOT NULL,
    action          TEXT NOT NULL CHECK (action IN ('BUY','SELL','HOLD')),
    confidence      REAL NOT NULL,
    horizon         TEXT,
    contributing_factors_json TEXT NOT NULL,
    risk_flags_json TEXT NOT NULL,
    explanation     TEXT NOT NULL,
    model_id        TEXT NOT NULL,
    prompt_hash     TEXT
);

-- Chart state
CREATE TABLE chart_states (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    instrument_id   TEXT NOT NULL,
    timeframe       TEXT NOT NULL,
    state_json      TEXT NOT NULL,             -- viewport, drawings, indicators
    updated_at      INTEGER NOT NULL
);

-- Watchlists
CREATE TABLE watchlists (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    name            TEXT NOT NULL UNIQUE,
    created_at      INTEGER NOT NULL
);

CREATE TABLE watchlist_items (
    watchlist_id    INTEGER NOT NULL REFERENCES watchlists(id),
    instrument_id   TEXT NOT NULL REFERENCES instruments(id),
    added_at        INTEGER NOT NULL,
    PRIMARY KEY (watchlist_id, instrument_id)
);
```

### 11.2 Indexes

```sql
CREATE INDEX idx_ohlcv_lookup ON ohlcv(instrument_id, timeframe, open_time DESC);
CREATE INDEX idx_broker_date ON broker_summary(instrument_id, trade_date DESC);
CREATE INDEX idx_bandar_date ON bandarmologi_scores(instrument_id, trade_date DESC);
CREATE INDEX idx_signals_instrument ON signals(instrument_id, generated_at DESC);
```

### 11.3 Room/KMP Notes

Room in KMP requires `BundledSQLiteDriver` and packages the database file into the app rather than creating it on first launch. All schema migrations must be versioned and tested.

---

## 12. Tech Stack

### 12.1 Rust (Windows + Shared Core)

| Concern | Choice | Rationale |
|---|---|---|
| Charting | **FerroChart** or **feather-charts** | GPU rendering, drawing tools, multi-pane, JSON state |
| Indicators | **Nova** + **TA-Lib** bindings | Stateful incremental + reference-standard oscillators |
| Data connectors | **digdigdig3** | 43+ unified exchange connectors, async Rust |
| TradingView data | **tvdata-rs** | Screener, fundamentals, OHLCV via TradingView surfaces |
| Backtesting | **barter-rs** or **NautilusTrader** | Event-driven, deterministic |
| FFI | **UniFFI** (KMP fork) or **Gobley** | Single `commonMain` binding for Android/iOS/Desktop |
| Async runtime | Tokio | Ecosystem standard |
| HTTP/WebSocket | reqwest + tokio-tungstenite | Mature, async |

### 12.2 Kotlin Multiplatform (Android)

| Concern | Choice | Rationale |
|---|---|---|
| UI | Compose Multiplatform | Declarative, cross-platform |
| Architecture | Clean Architecture + MVI | Testable, predictable state |
| DI | Koin | Lightweight, KMP-friendly |
| Local DB | Room (BundledSQLiteDriver) | Compile-time verified SQL |
| Networking | Ktor (HTTP + WebSockets) | Type-safe, shared |
| Datetime | kotlinx-datetime | `java.time` unavailable in commonMain |
| Testing | Kotest + MockK + Turbine | Multiplatform assertions, mocking, Flow testing |
| LLM | LiteRT-LM/KMP or Llamatik | On-device Gemma 4 E2B |
| Charting | `kline-chart-kmp` or `chartkit-kmp` | Native Canvas candlestick without WebView |

### 12.3 LLM

| Platform | Engine | Model | Output constraint |
|---|---|---|---|
| Windows | Ollama (`/api/chat`) | Gemma 4 E2B (`gemma4:e2b`) | JSON Schema `format` + tools |
| Android | LiteRT-LM/KMP or Llamatik | Gemma 4 E2B (Apache-2.0, ~2.6 GB) | Typed `ToolSchema` → OpenAPI JSON |

### 12.4 Data APIs

| Data type | Primary | Fallback |
|---|---|---|
| IDX OHLCV | Sectors API | tvdata-rs |
| IDX fundamentals | Sectors API / jv-idx-mcp | IndoPremier via MCP |
| IDX broker summary | Sectors API / jv-idx-mcp | Invezgo API |
| Crypto OHLCV/order book | digdigdig3 (Binance, Coinbase) | Exchange native REST/WS |
| Crypto sentiment | Adanos API | Reddit API direct |
| Forex | digdigdig3 (OANDA, Dukascopy) | — |

---

## 13. Reference GitHub Repositories (20+)

These repositories are selected to accelerate implementation through reverse engineering, pattern extraction, and direct dependency where licensing permits.

| # | Repository | Relevance | Use |
|---|---|---|---|
| 1 | **0x0077/ferrochart** | GPU financial charts in Rust, 30 indicators, 29 drawing tools, JSON state | Core charting engine for Windows |
| 2 | **nimanoori22/feather-charts** | Iced port of TradingView Lightweight Charts | Alternative charting for Iced UI |
| 3 | **ZENG3LD/digdigdig3** | 43+ unified exchange connectors in async Rust | Multi-venue data ingestion |
| 4 | **deepentropy/tvscreener** (referenced by tvdata-rs) | TradingView screener field registry | Fundamental scanning |
| 5 | **supertypeai/sectors_api_docs** | IDX/SGX/KLSE market data, broker summary, fundamentals | Primary IDX data source |
| 6 | **ibpme/jv-idx-mcp** | MCP server for IDX broker flow, fundamentals, TA-Lib | Broker-summary and fundamental tools |
| 7 | **ferranpons/llamatik** | KMP on-device LLM SDK with agent framework | Android LLM inference |
| 8 | **sagar-develop/litertlm-kmp** | Gemma on-device via LiteRT-LM, function calling | Android Gemma 4 E2B runtime |
| 9 | **john-rocky/litert-lm-kmp** | LLM inference on Android/iOS/JVM via LiteRT-LM | Alternative KMP LLM runtime |
| 10 | **adanos-software/adanos-python-sdk** (and JSR SDK) | Reddit/X crypto sentiment API | Crypto social sentiment |
| 11 | **NeoJubao/crypto-analyzer** | Market-maker-perspective crypto analysis with Binance data | MM scoring heuristics |
| 12 | **nautechsystems/nautilus_trader** | Production-grade Rust event-driven trading engine | Backtesting and event architecture |
| 13 | **barter-rs/barter-rs** | Rust event-driven live-trading and backtesting framework | Event bus and backtest engine |
| 14 | **DevomB/Athenas-Pallas** | Lightweight Rust event-driven backtesting | Simpler backtesting alternative |
| 15 | **Nova TA** (crates.io/crates/nova-ta) | Stateful incremental indicators with Kotlin/Swift bindings | Indicator engine for FFI |
| 16 | **wickra-lib/wickra** | Streaming-first Rust indicators, MIT/Apache-2.0 | Streaming indicator alternative |
| 17 | **TA-Lib/ta-lib** | Reference-standard technical analysis (C/C++/Rust) | Oscillator reference and validation |
| 18 | **Yoke (Gainful) — KMP financial tracker** | Clean Architecture + MVI + Room + Ktor + Koin | KMP architecture blueprint |
| 19 | **patrykandpatrick/vico** | Compose Multiplatform chart library with candlestick layer | Lightweight Compose chart alternative |
| 20 | **kline-chart-kmp / chartkit-kmp** | Native KMP candlestick charts on Canvas | Mobile chart rendering |
| 21 | **akshay2211/DrawBox** | KMP drawing library with SVG export, undo/redo | Annotation canvas components |
| 22 | **supertypeai/sectors_api_docs** | Already listed — broker summary and foreign flow | Bandarmologi data |
| 23 | **michaelshimeles/terminal-rs** | Bloomberg-style Rust terminal with GPU charts | UI inspiration and chart integration patterns |
| 24 | **tradingview-rs (bitbytelabio)** | Async Rust data source for TradingView | OHLCV and fundamentals |

> **Licensing discipline**: before integrating any repository, verify its SPDX licence, security posture, and maintenance cadence. FerroChart is Apache-2.0/MIT; Nova is MIT/Apache-2.0; digdigdig3 is MIT/Apache-2.0; litertlm-kmp is AGPL-3.0 with a commercial option; Llamatik is a Kotlin Foundation project with its own licence terms. AGPL dependencies must not be statically linked into proprietary distributions without legal review.

---

## 14. Skills & Methodology Activation Plan

The mandatory skills and methodologies are activated selectively, with provenance and compatibility checks before installation.

### 14.1 Specification & Context

| Skill / Method | Role in this project | Activation |
|---|---|---|
| **GitHub Spec Kit** | Full Specify → Plan → Tasks → Implement loop; constitution, spec, plan, tasks artefacts | Primary spec workflow; 115k+ stars, 30+ agent support |
| **OpenSpec** | Lightweight delta-based change proposals for brownfield iteration | Secondary; used after v1 baseline |
| **Context Engineering / Harness Engineering** | Constrain LLM prompts with typed schemas, retrieved indicator context, and tool definitions | Applied in `LLMGateway` |
| **TDD** | Red-green-refactor for Rust core and Kotlin domain logic | Enforced in CI |
| **Event-Driven Architecture** | Internal event bus for ticks, indicator updates, signals | Applied in Rust core and domain layer |

### 14.2 Codebase Intelligence

| Skill | Role | Activation |
|---|---|---|
| **Graphify / Gstack** | Dependency graph of Rust crates and KMP modules | Run on CI to detect cycles and orphan modules |
| **Understand Anything** | Generate architecture summaries from source | Use during onboarding and PR review |
| **Caveman** | Efficient context compression for large codebase queries | Use when querying the codebase with an agent |

### 14.3 Reverse Engineering

| Tool | Role | Activation |
|---|---|---|
| **Ghidra 12.1.4** | Decompile native trading binaries to understand execution semantics | Only for authorised binaries; not used on exchange infrastructure |
| **JADX** | Decompile Android APKs to study charting and indicator implementations | Only for open-source or authorised APKs |
| **Reverse Engineer Anything / Reverse Skill** | Structured reverse-engineering workflows | Applied to reference repositories to extract patterns |
| **AI RE plugins (Ghidra MCP, IDA Pro plugins)** | Accelerate decompilation analysis | Optional, with security review |

### 14.4 UI/UX & Copywriting

| Skill | Role | Activation |
|---|---|---|
| **Impeccable / Taste Skill / UI/UX Pro Max** | Design token generation, spacing, typography, micro-interactions | Applied in design system module |
| **Unslop** | Remove generic AI-generated UI patterns and copy | PR review gate |
| **Humanizer / anti-slop** | Ensure copy is concise, natural, and user-friendly | Applied to all user-facing strings |
| **Platform design guidelines** | Windows Fluent + Android Material 3 | Respect platform conventions |

### 14.5 Additional Capabilities

| Skill | Role |
|---|---|
| **Google Skills** | Gemini/Vertex patterns for potential cloud fallback (not v1) |
| **OpenAI Skills** | Structured output and function-calling patterns |
| **Awesome Claude Skills / Vercel Agent Skills** | Agent workflow patterns for code review and refactoring |
| **Skills Leaderboard verified skills** | Only install skills with verified provenance, permission scopes, and no conflicting workflows |

> **Security rule**: every skill installation must pass a provenance check (signed source, pinned commit), a permission audit (no broad filesystem/network access unless justified), and a compatibility check against the existing workflow. Redundant skills are rejected.

---

## 15. Development Workflow (TDD + Spec-Driven)

```
1. Spec Kit: /specify → write spec.md (user stories, acceptance criteria)
2. Spec Kit: /plan → write plan.md (architecture, dependencies, risks)
3. Spec Kit: /tasks → decompose into tasks.md
4. For each task:
   a. Write failing test (Rust: cargo test; Kotlin: Kotest)
   b. Implement minimal code to pass
   c. Refactor under green
   d. Run clippy (Rust) + detekt (Kotlin) + ktlint
5. Integration tests: connector mocks, FFI round-trip, Room migrations
6. E2E: Compose UI tests + Rust headless chart tests
7. Security: cargo-audit, cargo-deny, dependency scanning
8. Regression: golden-image tests for charts; snapshot tests for SignalObject
9. CI gate: all checks green before merge
```

**Test tooling**: Rust uses `cargo test` + `tokio::test` + `criterion` for benchmarks; Kotlin uses Kotest + MockK + Robolectric + Turbine for Flow testing. FFI round-trip tests must verify that every UniFFI-exposed type serialises identically across languages.

---

## 16. Security & Compliance

| Control | Implementation |
|---|---|
| API key storage | Windows Credential Manager; Android Keystore via EncryptedSharedPreferences |
| LLM privacy | No network calls during inference; prompts and outputs never leave device |
| Data at rest | SQLCipher or OS-level encryption for Room; optional encryption for Rust cache |
| Transport | TLS 1.3 minimum; certificate pinning for exchange WebSockets |
| Dependency audit | `cargo-audit`, `cargo-deny`, OWASP Dependency-Check for Gradle |
| Secret scanning | GitHub secret scanning + pre-commit hook |
| SBOM | CycloneDX generated on release |

---

## 17. Pastel Design System

The UI uses a calm, pastel palette with high-contrast data accents, following the 2026 fintech direction of muted pastels, soft shadows, spacious layouts, and light-mode-first design.

### 17.1 Colour Tokens

| Token | Hex | Usage |
|---|---|---|
| `--canvas` | `#FBFBFD` | App background |
| `--surface` | `#FFFFFF` | Cards, panels |
| `--surface-muted` | `#F4F5F9` | Secondary panels |
| `--primary` | `#4A4E69` | Primary text, navigation |
| `--secondary` | `#9A8C98` | Secondary text |
| `--accent-bull` | `#7ECF1C` | Bullish data, buy signals |
| `--accent-bear` | `#E07A7A` | Bearish data, sell signals |
| `--accent-info` | `#7BA7C9` | Neutral highlights, links |
| `--accent-warn` | `#E5B567` | Warnings, funding overheating |
| `--border` | `#E5E5E5` | Dividers |
| `--shadow` | `rgba(34,34,59,0.06)` | Soft card shadow |

The **Periwinkle Frost** palette (`#22223B`, `#4A4E69`, `#9A8C98`, `#C9BBCF`, `#E5E5E5`) is a validated pastel-cool foundation for fintech apps that need to feel approachable yet secure. The **Nordic Breeze** palette provides pastel blue and cyan tones for trust and clarity in complex dashboards.

### 17.2 Typography & Spacing

- **UI font**: Inter or Manrope (variable), 14–16 px body, 12 px captions
- **Numeric font**: JetBrains Mono or IBM Plex Mono for price and indicator readouts
- **Spacing scale**: 4, 8, 12, 16, 24, 32, 48 px
- **Radius**: 8 px for cards, 6 px for inputs, 4 px for chart tooltips
- **Motion**: 150–200 ms ease-out for panel transitions; reduced-motion respected

---

## 18. GitHub Repository Specification

### 18.1 Repository Metadata

| Field | Value |
|---|---|
| **Name** | `aperture-markets` |
| **Description** | Cross-platform trading intelligence: Rust-powered charting, IDX bandarmologi, crypto market-maker analytics, and local LLM signals on Windows and Android. |
| **Topics** | `rust`, `kotlin-multiplatform`, `compose-multiplatform`, `trading`, `technical-analysis`, `bandarmologi`, `idx`, `crypto`, `local-llm`, `ollama`, `gemma`, `charting`, `clean-architecture`, `event-driven` |
| **Licence** | Apache-2.0 (with AGPL review gate for any AGPL dependency) |
| **Releases** | SemVer; `v0.1.0-alpha` for first internal, `v1.0.0` for public |

### 18.2 README Structure

```markdown
# Aperture Markets

> Open, local-first trading intelligence for IDX equities, crypto, and forex.

[Badges: build | coverage | version | licence]

## Screenshots

| Dashboard | Chart Workspace | Bandarmologi |
|---|---|---|
| ![Dashboard](docs/screenshots/dashboard.png) | ![Chart](docs/screenshots/chart.png) | ![Bandarmologi](docs/screenshots/bandarmologi.png) |

## Project Overview

Aperture Markets combines TradingView-class charting, MetaTrader-style
automated signals, IDX broker-summary bandarmologi, crypto market-maker
sentiment, and fully local LLM reasoning — on Windows and Android.

## Features

- GPU-rendered multi-pane charts with 29 drawing tools
- Stateful indicator engine (Rust) with Kotlin bindings
- IDX fundamental analysis for LQ45 / Kompas 100
- Broker-summary accumulation/distribution scoring
- Crypto OI/funding/LSR/order-book market-maker scoring
- Reddit/X crypto sentiment integration
- Local Gemma 4 E2B inference with structured JSON signals
- Pastel, accessible, offline-first mobile UI

## User Flow

```mermaid
flowchart LR
    A[Launch] --> B{Asset Class}
    B -->|IDX| C[Search Symbol]
    B -->|Crypto| D[Scan MM Radar]
    C --> E[Dashboard]
    D --> E
    E --> F[Chart + Annotations]
    E --> G[AI Analyst]
    F --> H[Save / Export]
    G --> H
```

## How to Use

### Windows
1. Install Rust 1.85+ and Ollama.
2. `ollama pull gemma4:e2b`
3. `cargo run --release -p aperture-desktop`

### Android
1. Install Android Studio with KMP plugin.
2. Open `/mobile` and sync Gradle.
3. Run `:androidApp:assembleDebug`.
4. Download Gemma 4 E2B on first launch.

## Architecture

See [`docs/architecture.md`](docs/architecture.md) for the full C4 model,
sequence diagrams, and ADRs.

## Tech Stack

| Layer | Technology |
|---|---|
| Desktop | Rust, FerroChart, Iced |
| Mobile | Kotlin Multiplatform, Compose Multiplatform, Ktor, Room, Koin |
| Indicators | Nova + TA-Lib bindings (Rust) |
| Data | digdigdig3, Sectors API, jv-idx-mcp, Adanos |
| LLM | Ollama (Windows), LiteRT-LM/KMP (Android) |

## Testing

```bash
cargo test --workspace
./gradlew :mobile:allTests
cargo clippy -- -D warnings
cargo audit
```

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md). All PRs require a linked spec
task, passing CI, and a security review for new dependencies.

## Author

**Your Name** — [GitHub](https://github.com/your-handle) · [LinkedIn](...)
```

### 18.3 Release Notes Template

```markdown
## v1.0.0 — Initial Public Release

### Added
- Multi-pane charting with 29 drawing tools
- Stateful indicator engine with FFI bindings
- IDX bandarmologi phase scoring
- Crypto market-maker radar
- Local Gemma 4 E2B signal synthesis

### Validation
- 1,200+ unit tests, 180 integration tests, 24 E2E flows
- Golden-image chart regression: 0 drift
- `cargo audit` clean; SBOM attached

### Known Limitations
- Forex connectors are read-only
- iOS target is scaffolded but not shipped
- AGPL review pending for `litertlm-kmp` if statically linked

### Documentation
- [Architecture](docs/architecture.md)
- [Data sources](docs/data-sources.md)
- [LLM schemas](docs/llm-schemas.md)
```

### 18.4 CI/CD Pipeline

| Stage | Commands |
|---|---|
| Lint | `cargo fmt --check`, `cargo clippy -- -D warnings`, `ktlint`, `detekt` |
| Type check | `cargo check`, `./gradlew compileKotlinMetadata` |
| Unit tests | `cargo test`, `./gradlew allTests` |
| Integration | connector mocks, FFI round-trip, Room migration tests |
| E2E | Compose UI tests, Rust headless chart golden tests |
| Security | `cargo audit`, `cargo deny check`, dependency scanning |
| Release | Tag `v*` → build Windows binary + Android APK + SBOM → GitHub Release |

---

## 19. Risks & Mitigations

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| IDX data vendor rate limits or pricing | Medium | High | Abstract behind connector trait; support multiple vendors; cache aggressively |
| Bandarmologi signal false positives | High | Medium | Require multi-window confluence; expose contributing factors; never present as certainty |
| LLM hallucinated signals | Medium | High | JSON Schema constraint + low temperature + evidence-only prompting + explicit risk flags |
| AGPL contamination from litertlm-kmp | Medium | High | Legal review before static linking; prefer commercial licence or alternative runtime |
| KMP resource ID collisions | Medium | Low | Per-module resource namespaces from day one |
| Rust FFI memory safety | Low | High | UniFFI-generated safe bindings; no `unsafe` in core; Miri in CI |
| Chart performance regression | Medium | Medium | Criterion benchmarks; golden-image tests; LOD pyramid |

---

## 20. Roadmap

| Phase | Scope | Exit criteria |
|---|---|---|
| **v0.1** | Rust charting + indicators + FFI; KMP shell | Chart renders 1M bars at 60 fps; FFI round-trip tests pass |
| **v0.2** | IDX data + fundamentals + bandarmologi | Phase scores reproducible; broker table loads |
| **v0.3** | Crypto connectors + MM radar | Binance + Coinbase streams stable for 24 h |
| **v0.4** | Local LLM (Windows Ollama) + SignalObject | JSON Schema enforced; explanations grounded |
| **v0.5** | Android LLM + offline mode | Gemma 4 E2B runs on Pixel 8a; no network calls |
| **v1.0** | Polish, pastel design system, E2E, release | All tests green; SBOM; README complete |

---

# Part 2 — Immediate Next Steps

1. **Initialize the repository** with the metadata, topics, README scaffold, and Apache-2.0 licence.
2. **Bootstrap Spec Kit** and generate `constitution.md`, `spec.md`, `plan.md`, and `tasks.md` for v0.1.
3. **Create the Rust workspace** with crates: `aperture-chart`, `aperture-indicators`, `aperture-connectors`, `aperture-bandarmologi`, `aperture-crypto-mm`, `aperture-ffi`.
4. **Create the KMP project** with modules: `shared` (commonMain), `androidApp`, `desktopPreview`, and `domain`, `data`, `presentation` packages.
5. **Run the first TDD cycle** on the Rust indicator engine: write a failing test for SMA(20), implement, refactor.
6. **Add CI** with lint, test, audit, and SBOM stages.
7. **Design-review the pastel token set** against WCAG 2.2 AA before building screens.
8. **Legal-review** every AGPL and GPL dependency before integration.

This blueprint is intentionally implementation-independent at the UI level but rigorous at the data, domain, and FFI boundaries — exactly the traceability a bank engineering reviewer expects, and exactly the openness the retail trader needs.