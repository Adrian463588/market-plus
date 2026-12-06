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

## User journeys
1. First run → choose market/provider → enter credential in OS vault if necessary → validate entitlement → fetch real history → open workspace. No key: show import or public crypto route, not fabricated data.
2. Research → pick BBCA or another symbol → chart → indicators/drawings → filings → broker-flow panel → evidence-backed thesis → export.
3. Quant → choose universe/as-of date → define strategy → validate → backtest → compare baseline → review risk → paper mode → monitor/replay.
4. Mobile → select symbol → cached chart → refresh → inspect signal evidence → local AI explanation → export notes.
5. Fault → stale/gap/licensing error → disable dependent signals → show recovery action → resume only after validation.

## Fundamental module
Income statement, balance sheet, cash flows; revenue, margins, EPS, ROE/ROA, ROIC, leverage, liquidity, FCF, PE/PB/EV-EBITDA with sector-aware applicability. Banks: NIM, NPL, CAR, cost-to-income when disclosed. DCF uses user assumptions and sensitivity grid; disclose currency, units, discount rate and terminal assumptions. Historical constituent membership and filing availability prevent survivorship/lookahead. Missing ratios are null, not zero; negative earnings flags PE as not meaningful.

## Signal semantics
Signals are research hypotheses, not trading instructions. A versioned rules engine produces direction, horizon, evidence, conflicts, invalidation condition and confidence semantics. Confidence is not probability unless calibrated. Combine technical, fundamental, flow and sentiment only with defined horizon and availability; missing required input → abstain. No LLM arithmetic or direct execution. Pattern detection uses only confirmed pivots available at decision time. Backtests execute at next eligible observation, not same close unless explicitly modeled.

## Nonfunctional targets (proposed, benchmark before claiming)
Desktop 10k cached bars p95 load <1 s and pan frame p95 <33 ms on recorded target hardware; incremental indicator update p95 <20 ms for one symbol/20 indicators; Android cached chart p95 <2 s on named test device; no main-thread network or inference. Data gaps and stale flags tested. Crash-free target 99.5% in pilot, not a current claim. WCAG AA contrast on desktop, TalkBack semantics, keyboard navigation, 48dp touch targets. Local-first; user controls retention and model download.

## Out of scope
Real-money execution, custody, high-frequency colocated trading, guaranteed returns, unrestricted redistribution, proprietary Pine compatibility claims, identity attribution from broker codes, paid-feed bypass. Future live execution requires separate legal, security, risk and broker approval.

## Success criteria
Three real-data journeys (IDX research, crypto replay, FX historical analysis), reproducible strategy report, independently validated indicators, desktop installer and Android APK with checksums, documented limitations. No unresolved critical/high security finding at release. All P0 tests pass; blocked data entitlements explicitly recorded.


## Consolidated requirement detail (source S2)
The following source-derived requirement IDs and acceptance examples supplement R01–R15. Source phase labels P0–P6 are historical planning labels; the sprint crosswalk in ROADMAP.md governs delivery. Where source targets conflict, REVIEW.md governs. AI ratings are research labels, not order instructions. No live orders. Source language referring to samples means clearly labelled permitted fixtures, not production fallback. Historical source targets are stretch targets until benchmarked.

### 4. Requirements

Priority uses MoSCoW: **M** must, **S** should, **C** could.

#### 4.1 Data layer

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

#### 4.2 Charting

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

#### 4.3 Indicators and patterns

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

#### 4.4 Signals, backtesting, alerts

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

#### 4.5 Flow, fundamentals, sentiment, AI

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

#### 4.6 Experience

| ID | Requirement | Pri | Phase |
| --- | --- | --- | --- |
| UX-01 | Pastel design system with light and dark themes and shared tokens across platforms | M | P1 |
| UX-02 | Watchlists, instrument search, and recent symbols | M | P1 |
| UX-03 | Onboarding: choose markets, add provider keys, load a sample dataset | M | P1 |
| UX-04 | Indonesian and English UI strings | S | P3 |
| UX-05 | Keyboard shortcuts on desktop; screen reader labels and focus order on both platforms | M | P1 |
| UX-06 | Empty, loading, offline, and error states for every screen | M | P1 |

#### 4.7 Non-functional requirements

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

### 5. Core features

#### F1. Open chart workstation

A candlestick workspace with pan and zoom, indicator panes, and a drawing toolbar. Drawings are saved with the instrument and timeframe and carry a stable id so they sync between desktop exports and mobile imports.

**Acceptance criteria**

- *Given* a chart with a trend line drawn, *when* the user changes timeframe and returns, *then* the trend line reappears at the same price and time coordinates.
- *Given* 5,000 candles and MA20, MA30, MA45, *when* the user pans continuously for 10 seconds, *then* frame time stays under 16.7 ms at the 95th percentile on the reference laptop.

#### F2. Indicator library

Open, documented, tested indicators (IN-01 to IN-09). Each indicator ships with its formula in the docs, a parameter schema, and a golden vector generated from TA-Lib so reviewers can trust the numbers.

#### F3. Signal bots

A rule-based engine evaluates each instrument on every closed bar. Rules are plain configuration; for example "bullish alignment" means close above MA20, MA20 above MA30, MA30 above MA45, and MA45 rising. Bots emit a signal with a score and the factors that fired. The engine is the same code on desktop and Android (ADR-02).

**Acceptance criteria**

- *Given* identical candles and rule version, *when* the engine runs on desktop and on Android, *then* the signal score is identical.
- *Given* a backtest run twice with the same seed and data manifest, *then* the trade list and metrics are byte-identical.

#### F4. Market-flow view (accumulation and distribution)

For IDX stocks, the view ranks brokers by net value, shows concentration, foreign versus domestic flow, average cost of the dominant buyers versus the current price, and a phase label: Accumulation, Markup, Distribution, or Markdown. Section 10.1 defines the model and its limits. For crypto the same screen shows order-flow proxies instead of broker codes.

#### F5. Fundamental rating

For LQ45 and Kompas100 constituents, the app reads the latest financial report, computes the metric set, ranks it against index peers and the sector, and shows a Buy, Hold, or Sell rating with the three factors that drove it. A newly filed report triggers a recompute and a "rating changed" notice.

#### F6. Sentiment

Headlines and posts are scored by a local classifier (a small finance model or Gemma 4 E2B with a JSON schema, whichever wins the evaluation in P4). The screen shows the score trend, top sources, and the headlines behind it.

#### F7. Local AI assistant

The model explains signals in plain language, summarises news, and extracts fields from report text. It has no authority over the signal. Its answers cite the factor breakdown it was given, and the UI shows that breakdown beside the text.

#### F8. Backtest lab

Pick a strategy file, universe, and period; get an equity curve, drawdown chart, trade list, and the metrics in SG-05, with in-sample and out-of-sample results side by side. Reports export to Markdown and CSV so they can live in the repo.

### 6. User flows

Three flows carry the product: first run to first signal, reading market flow for an IDX stock, and screening fundamentals. They are written in Mermaid so the same source renders in the GitHub README.

#### 6.1 First run to first signal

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

#### 6.2 Market-flow review (IDX)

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

#### 6.3 Fundamental screening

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


## Additional requirement coverage from S1, S3 and S4
| ID | Capability | Acceptance | Sprint |
|---|---|---|---|
| R16 | Crypto long/short ratio, funding and OI; optional Coinbase and DEX adapters | Distinguish venue, instrument and timestamp; missing data never inferred; DEX adapter only after entitlement and contract tests | 5 |
| R17 | Advanced chart drawings (ray, freehand, pitchfork, Gann, wave annotations, measurement), replay and PNG | Core tools in S2; advanced tools staged in S3; anchor persistence, undo/redo, attribution | 2–3 |
| R18 | Multilingual local research, structured evidence and optional read-only agent tools | JSON validation, citations, no unrestricted tool execution; offline fallback | 7 |
| R19 | Fundamental research reports, valuation sensitivities and banking metrics | Documented formulas, filing provenance and sector-aware null handling | 4 |
| R20 | Android lifecycle, offline import/export and device capability | Cancellation propagation, explicit export permissions and parity tests | 8 |
| R21 | Release and portfolio evidence | Real screenshots, reproducibility manifest, versioned releases, description and topics | 9 |
