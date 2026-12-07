# Quantitative concepts, formulas, and limitations

Market Plus exposes technical indicators, order-flow summaries, historical backtesting, and local language-model explanations. None of these tools predict future market prices or guarantee profits. Each entry below pairs a plain-language summary with the exact calculation implemented in Rust, along with its assumptions and boundaries.

## Candlestick (OHLCV)

**Simple explanation**

A candlestick summarizes trading activity inside one fixed time window, such as 15 minutes or 1 trading day. The wide body connects the opening price to the closing price. Thin lines above and below the body mark the highest and lowest traded prices in that window.

**Technical explanation**

Market Plus stores each candle in the `Bar` struct ([domain/src/lib.rs](../crates/domain/src/lib.rs)) with decimal `open`, `high`, `low`, `close`, and `volume`, UTC epoch millisecond timestamps (`open_ts`, `close_ts`, `received_ts`), provider ID, revision number, and `VolumeKind` (`ExchangeVolume`, `TickVolume`, or `Unavailable`). Intervals enforce canonical millisecond spans (such as `1m` = 60,000 ms, `30m` = 1,800,000 ms, `1d` = 86,400,000 ms).

- Assumptions: `high >= max(open, close)` and `low <= min(open, close)` on validated bars.
- Limitations: Candles compress tick-by-tick order execution inside the window and do not show resting limit orders above or below traded prices.

## Simple Moving Average (SMA) and Exponential Moving Average (EMA)

**Simple explanation**

A Simple Moving Average averages the closing prices of the last N bars equally so short-term price noise smooths out. An Exponential Moving Average reacts sooner to recent price changes because it assigns heavier weight to newer closes.

**Technical explanation**

Implemented in `sma` and `ema` ([indicators/src/lib.rs](../crates/indicators/src/lib.rs)):

$$\text{SMA}_i(n) = \frac{1}{n} \sum_{k=i-n+1}^{i} \text{close}_k$$

$$\text{EMA}_{n-1}(n) = \text{SMA}_{n-1}(n), \qquad \alpha = \frac{2}{n+1}, \qquad \text{EMA}_i(n) = \alpha \cdot \text{close}_i + (1 - \alpha)\,\text{EMA}_{i-1}(n)$$

Warm-up indices before $n-1$ return `None` (`null` in JSON) so partial averages never masquerade as full-window values.

- Assumptions: Equally spaced bars inside the selected timeframe.
- Limitations: Moving averages follow past prices with lag and whipsaw repeatedly during sideways markets.

## Relative Strength Index (RSI)

**Simple explanation**

RSI compares the average size of recent upward closes against recent downward closes on a 0 to 100 scale. Readings near or above 70 often appear after stretched upward runs; readings near or below 30 follow sustained drops.

**Technical explanation**

Implemented in `rsi` ([indicators/src/lib.rs](../crates/indicators/src/lib.rs)) with Wilder smoothing over period $n$ (default 14):

$$\text{gain}_i = \max(\text{close}_i - \text{close}_{i-1}, 0), \qquad \text{loss}_i = \max(\text{close}_{i-1} - \text{close}_i, 0)$$

Initial averages at bar $n$ use plain arithmetic means of the first $n$ price changes. Each subsequent bar updates:

$$\overline{G}_i = \frac{\overline{G}_{i-1}(n - 1) + \text{gain}_i}{n}, \qquad \overline{L}_i = \frac{\overline{L}_{i-1}(n - 1) + \text{loss}_i}{n}$$

$$\text{RS}_i = \frac{\overline{G}_i}{\overline{L}_i}, \qquad \text{RSI}_i = 100 - \frac{100}{1 + \text{RS}_i}$$

Edge cases: when both $|\overline{G}_i| \le 10^{-15}$ and $|\overline{L}_i| \le 10^{-15}$, Market Plus returns `50.0`; when $|\overline{L}_i| \le 10^{-15}$ with positive average gain, it returns `100.0`. Warm-up indices `0..n` return `None`.

- Assumptions: Continuous closing series without synthetic gap filling.
- Limitations: RSI can remain above 70 or below 30 throughout strong trends and never guarantees a reversal on its own.

## Moving Average Convergence Divergence (MACD)

**Simple explanation**

MACD tracks the spacing between a fast 12-bar exponential average and a slower 26-bar exponential average. Comparing that spacing to its own 9-bar average shows whether trend momentum is strengthening or cooling off.

**Technical explanation**

Implemented in `macd` ([indicators/src/lib.rs](../crates/indicators/src/lib.rs)) with default `(fast, slow, signal) = (12, 26, 9)` and constraint $0 < \text{fast} < \text{slow}$:

$$\text{MACD}_i = \text{EMA}_i(12) - \text{EMA}_i(26)$$

$$\text{Signal}_i = \text{EMA}_9(\text{MACD}), \qquad \text{Histogram}_i = \text{MACD}_i - \text{Signal}_i$$

- Limitations: MACD responds to price momentum after a turn has already started and produces frequent false crosses in narrow ranges.

## Session Volume-Weighted Average Price (VWAP)

**Simple explanation**

Session VWAP is the volume-weighted average price paid since the start of the current trading day. Trades with heavy volume pull VWAP toward their price much more than tiny trades.

**Technical explanation**

Implemented in `session_vwap` ([indicators/src/lib.rs](../crates/indicators/src/lib.rs)). Counters reset whenever `open_ts.div_euclid(86_400_000)` crosses a UTC day boundary. For each bar with typical price $P_i = (\text{high}_i + \text{low}_i + \text{close}_i)/3$ and volume $V_i$:

$$\text{VWAP}_i = \frac{\sum_{t \le i} P_t V_t}{\sum_{t \le i} V_t}$$

Returns `None` while cumulative session volume is $\le 10^{-12}$.

- Limitations: Public FX reference feeds report `VolumeKind::Unavailable` (zero exchange volume), so session VWAP stays empty on those pairs.

## Cumulative Volume Delta (CVD)

**Simple explanation**

CVD keeps a running tally of aggressive market buys minus aggressive market sells across executed trades. Rising CVD while price holds flat suggests buyers are willing to cross the spread faster than sellers.

**Technical explanation**

Implemented in `compute_trade_cvd` ([flow/src/lib.rs](../crates/flow/src/lib.rs)) using venue `aggTrades` records (`is_buyer_maker` boolean):

$$\text{CVD} = \sum_{k} s_k \cdot q_k, \qquad s_k = \begin{cases} +1 & \text{if } \text{is\_buyer\_maker}_k = \text{false} \\ -1 & \text{if } \text{is\_buyer\_maker}_k = \text{true} \end{cases}$$

Reconciled against raw public Binance Vision payloads (`BTCUSDT`, 300 trades) to `0.0` rounding difference (`-1.425`).

- Limitations: Reflects only executed trades from the sampled spot venue window and cannot distinguish hedged derivatives flows from directional spot conviction.

## Level 2 market depth

**Simple explanation**

Level 2 market depth shows the ladder of waiting buy orders below market price and waiting sell orders above it, along with how many units sit at each price step.

**Technical explanation**

`OrderBookReconstructor` ([market-data/src/events.rs](../crates/market-data/src/events.rs)) initializes bids and asks from an exchange snapshot, then applies sequence-checked deltas strictly when `first_sequence <= last_sequence + 1`. Any sequence gap invalidates the local book, clears stale tiers, and requires a fresh snapshot before consumers read top levels.

- Limitations: Limit orders can be added or cancelled in milliseconds, so resting liquidity at any price tier is temporary.

## Order-book imbalance

**Simple explanation**

Order-book imbalance checks whether there is more visible buying size on the bids or selling size on the asks near the current spread.

**Technical explanation**

Implemented in `compute_order_book_metrics` ([flow/src/lib.rs](../crates/flow/src/lib.rs)):

$$\text{Imbalance} = \frac{\sum \text{bid\_qty} - \sum \text{ask\_qty}}{\sum \text{bid\_qty} + \sum \text{ask\_qty}} \in [-1, +1]$$

Reconciled against live `binance_public` 50-level snapshots (`BTCUSDT`, `-0.0469`, `0.0` difference).

- Limitations: High-frequency quoting changes depth constantly; short-term bid or ask heavy books do not guarantee sustained direction.

## Broker summary (IDX)

**Simple explanation**

IDX broker summary groups daily equity volume and rupiah value by brokerage firm code, showing which brokers finished the window as net buyers or net sellers and how concentrated buying activity was.

**Technical explanation**

Implemented in `analyze_broker_flow` ([flow/src/lib.rs](../crates/flow/src/lib.rs)):

- Per-broker net value: $\text{Net}_b = \text{BuyValue}_b - \text{SellValue}_b$.
- Gross buy concentration via Herfindahl-Hirschman Index: $\text{HHI} = \sum_b \left(\frac{\text{BuyValue}_b}{\sum_j \text{BuyValue}_j}\right)^2$.
- Top-cohort skew: $\text{Skew}_N = \operatorname{clamp}\left(\frac{\sum_{i=1}^N \text{BuyNet}_i - \sum_{i=1}^N |\text{SellNet}_i|}{\text{Denom}}, -1, +1\right)$.
- Composite bandarmology score: $100 \cdot \operatorname{clamp}(0.75 \cdot \text{Skew}_3 + 0.25 \cdot \text{ForeignFlowNorm}, -1, +1)$.

- Assumptions and legal/analytical disclaimer: IDX broker codes aggregate thousands of separate retail and institutional accounts. High concentration is a descriptive flow proxy and never identifies beneficial ownership, coordination, or hidden intent. Live commercial IDX Broker Summary API feeds remain blocked unless licensed credentials are supplied ([ADR-007](adr/ADR-007-idx-broker-summary-source.md)); authorized CSV imports work locally.

## Market-maker analysis (liquidity proxies)

**Simple explanation**

Neither retail traders nor software can see who controls liquidity behind an order book. Market Plus tracks public footprints instead: order-book imbalance, executed trade delta, perpetual futures open interest, funding rates, or imported IDX broker concentration.

**Technical explanation**

`DerivativesSnapshot` ([market-data/src/crypto.rs](../crates/market-data/src/crypto.rs)) records `Option<f64>` fields (`latest_oi`, `oi_delta_pct`, `funding_rate_pct`, `lsr_account`, `lsr_taker`, `long_liq_usd`, `short_liq_usd`) so unavailable fields render explicitly as `N/A` instead of `0`. Wyckoff regime labels summarize price trend plus volume concentration without making identity claims.

## Walk-forward historical backtesting

**Simple explanation**

Walk-forward testing avoids tuning a strategy on the same bars used to grade it. Market Plus splits price history chronologically: it runs the fixed rule on earlier bars, skips a buffer gap, then measures performance on the later unseen bars with trading fees and exchange lot rules included.

**Technical explanation**

Implemented in `run_walk_forward_backtest` ([backtest/src/lib.rs](../crates/backtest/src/lib.rs)):

- Causal execution: indicator/signal evaluated at closed bar $t$ executes strictly at next eligible bar $t+1$ open (zero lookahead bias).
- Chronological split: default `in_sample_ratio = 0.70`, `embargo_bars = 5`, plus untouched out-of-sample segment.
- Friction and exchange rules: default `fee_bps = 15.0`, `slippage_bps = 10.0`, `position_fraction = 0.90`, IDX price tick and 100-share lot normalization for equities.
- Reported metrics: CAGR, annualized volatility, Sharpe (`risk_free_annual = 0.04`), Sortino, max drawdown, win rate, profit factor, buy-and-hold benchmark, and block-bootstrap 95% Sharpe confidence interval.

- Limitations: Walk-forward historical simulation reflects recorded data and fixed cost assumptions only. Future slippage, halts, and liquidity can differ sharply.

## Sentiment analysis and evidence abstention

**Simple explanation**

Market Plus fetches public news RSS feeds and the crypto Fear & Greed index, stores articles locally with timestamps and source links, and withholds AI explanations whenever relevant evidence is missing.

**Technical explanation**

Implemented in `NewsSentimentFeed` ([market-data/src/news.rs](../crates/market-data/src/news.rs)) and [retrieval/src/lib.rs](../crates/retrieval/src/lib.rs). Headlines are deduplicated by `sha256(lowercase_title | link)`, indexed in SQLite FTS5, and stripped of control directives before local Ollama inference. Citation and numeric guards verify every evidence ID and numeric figure in an explanation against retrieved SQLite rows; unknown figures or zero evidence force `abstain: true`.

- Limitations: Yahoo Finance RSS returns zero headlines for many Indonesian `.JK` tickers (such as `BBCA.JK`). Market Plus displays the empty state instead of inventing commentary.

## SQLite WAL (Write-Ahead Logging)

**Simple explanation**

SQLite WAL lets Market Plus read charts and write incoming quotes or saved drawings at the same time without corrupting your local database if the app closes unexpectedly.

**Technical explanation**

Implemented in [storage/src/lib.rs](../crates/storage/src/lib.rs) and `migrations/0001..0004`. `PRAGMA journal_mode=WAL` writes page changes to `market_plus.db-wal` before checkpointing into the main database file. `migrations/0004_recommendation_journal.sql` attaches SQLite triggers preventing updates or deletions on `recommendation_log` rows so historical track records stay audit-clean.

## WebSocket reconnection and gap backfill

**Simple explanation**

Live crypto streams occasionally disconnect when networks switch or exchanges rotate sockets. Market Plus pauses briefly with growing retry delays, reconnects automatically, and checks timestamps to detect any skipped candles.

**Technical explanation**

`compute_reconnect_backoff_ms` and `detect_kline_gap` ([market-data/src/events.rs](../crates/market-data/src/events.rs)) cap exponential backoff (`base_ms * 2^attempt` bounded by `max_ms`) with deterministic jitter and emit `KlineStreamMessage::Gap` whenever `next_open_ts > prev_open_ts + max_step`, triggering REST backfill when the socket resumes.

- Limitations: On networks where ISP DNS filters block Binance WebSocket endpoints, Market Plus falls back to Gate.io Spot polling and labels the active provider honestly.
