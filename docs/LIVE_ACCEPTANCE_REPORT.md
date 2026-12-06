# Live Market Acceptance Report — Market Plus v1.2.0

Executed cleanly via `cargo run -p market-plus-application --example live_acceptance_tests` against live public market APIs (`query1.finance.yahoo.com`, `data-api.binance.vision`, `api.gateio.ws`) on **2026-12-06T07:41Z** with **Zero-Mock** enforcement.

## Acceptance Test A — IDX Equity `BBCA` (`IDX:BBCA:equity:IDR`)

- **Price Source**: Yahoo Finance Public Chart (`BBCA.JK`, `476` daily bars through `2026-12-04`)
- **Latest OHLCV (`2026-12-04`)**: Open `5,975` · High `6,100` · Low `5,950` · Close `6,100` · Volume `147,757,300` IDR
- **Moving Averages, Bands & Fibonacci (`120d` Swing `4,740–6,850`)**:
  - `MA7`: `6,021.43` · `MA30`: `5,484.50` · `MA50`: `5,604.60` · `MA200`: `6,204.40` · `EMA20`: `5,777.18`
  - `MACD(12,26,9)`: `166.81` (Signal `114.31`, Hist `+52.50`) · `Bollinger(20,2)`: `5,190.62 – 6,251.88` (Mid `5,721.25`) · `RSI14`: `62.08` · `ADX14`: `32.08`
  - `Fibonacci Retracements`: `23.6% = 5,237.96` · `38.2% = 5,546.02` · `50.0% = 5,795.00` · `61.8% = 6,043.98` · `78.6% = 6,398.46`
  - **Live Detected Structural/Harmonic Patterns**: `Head and Shoulders`, `Bullish Pennant`, `Bearish Crab`, `Double Bottom`, `Bull Flag`, `Bear Flag`, `Descending Triangle`
- **Fundamentals Source**: Yahoo Finance Public Timeseries (`FY2025-12-31` + `Q3 2026`)
  - Shares Outstanding: `123,013,033,200` · Market Cap: `750.38T IDR`
  - P/E Ratio: `13.04x` · P/B Ratio: `2.67x` · ROE: `20.44%` · ROA: `3.63%` · Net Margin: `50.33%` · FCF: `77.51T IDR`
  - Fundamental Rating: **Buy** (`70.0 / 100`)
- **Actionable Signal & Trade Levels (IDX 25-IDR Tick Aligned)**:
  - Signal: **Buy** (confidence `0.36`) · Entry Zone: `5,950 – 6,100 IDR` · Stop-Loss: `5,450 IDR` · TP1: `6,425 IDR` (`0.70R`) · TP2: `6,775 IDR` (`1.30R`)

## Acceptance Test B — Crypto Market Flow & Patterns

### B1. `LTCUSDT` (`BINANCE:LTCUSDT:crypto:USDT` + Gate.io `LTC_USDT`)
- **MAs & Fibonacci (`H4`, 120-bar Swing `31.13–45.68`)**: `MA7 32.72` · `MA30 38.72` · `MA50 40.71` · `Fib 61.8% = 40.12`
- **Live Detected Patterns**: `Double Top/Bottom`, `Ascending/Descending Triangle`, `Bull Flag`, `Bearish Bat`, `Bullish Gartley`, `Head and Shoulders`, `Elliott Wave Impulse (Bearish)`
- **Spot & Mark**: Spot `32.76 USDT` · Gate.io Mark `32.79 USDT` · Best Bid/Ask `32.75 / 32.76` (spread `3.05 bps`)
- **Spot Order Flow (`500 aggTrades`)**: Buy Aggressor `1,833.89 LTC` · Sell Aggressor `2,885.03 LTC` · Net CVD `-1,051.14 LTC` (`-34,455.37 USDT`, `Sell Aggressor Dominance`)
- **L2 Liquidity**: Bid Depth `8,576.39` vs Ask Depth `8,023.70` (Imbalance `+3.33%`; bid wall `32.67`, ask wall `32.79`)
- **Perpetual Futures (`Gate.io LTC_USDT`)**: Open Interest `13,686,800` (`Δ -4.03%`) · Funding `+0.0053%` · Account LSR `2.05` · Taker LSR `1.61`
- **Volume Profile & Wyckoff Zones**: `VAL 39.01` · `POC 43.56` · `VAH 45.07`
  - **Accumulation Zone**: `38.07 – 39.78 USDT` (`82.9%` lower-shelf volume)
  - **Distribution Zone**: `44.30 – 46.01 USDT` (`27.1%` upper-shelf volume)
  - Regime: `Wyckoff Equilibrium / Two-Way Rotation` · `Balanced Liquidity Provision Around POC`
- **Trade Setup**: **Neutral** · Entry `31.99 – 33.36` · Stop-Loss `29.86` · TP1 `37.62` (`1.76R`) · TP2 `42.74` (`3.58R`)

### B2. `BNBUSDT` (`BINANCE:BNBUSDT:crypto:USDT` + Gate.io `BNB_USDT`)
- **MAs & Fibonacci (`H4`, 120-bar Swing `398.65–599.42`)**: `MA7 430.67` · `MA30 505.84` · `MA50 525.00` · `Fib 61.8% = 522.73`
- **Live Detected Patterns**: `Wolfe Wave (Bullish P5)` [BUY], `Wolfe Wave (Bearish P5)` [SELL], `Head and Shoulders`, `Inverse Head and Shoulders`, `Bullish Pennant`, `Ascending/Descending Triangle`, `Bear Flag`
- **Spot & Mark**: Spot `434.51 USDT` · Gate.io Mark `435.20 USDT` · Best Bid/Ask `434.51 / 434.52` (spread `0.23 bps`)
- **Spot Order Flow (`500 aggTrades`)**: Buy Aggressor `92.12 BNB` · Sell Aggressor `393.43 BNB` · Net CVD `-301.31 BNB` (`-130,984.77 USDT`, `Sell Aggressor Dominance`)
- **L2 Liquidity**: Bid Depth `538.92` vs Ask Depth `409.35` (Imbalance `+13.66%`; bid wall `434.28`, ask wall `434.98`)
- **Perpetual Futures (`Gate.io BNB_USDT`)**: Open Interest `482,020,716` (`Δ +0.16%`) · Funding `-0.0004%` · Account LSR `1.88` · Taker LSR `2.40`
- **Volume Profile & Wyckoff Zones**: `VAL 499.04` · `POC 553.41` · `VAH 599.42`
  - **Accumulation Zone**: `486.71 – 509.13 USDT` (`72.5%` lower-shelf volume)
  - **Distribution Zone**: `589.33 – 605.41 USDT` (`41.9%` upper-shelf volume)
  - Regime: `Wyckoff Accumulation / Spring Demand` · `Balanced Liquidity Provision Around POC`
- **Trade Setup**: **Neutral** · Entry `424.42 – 442.36` · Stop-Loss `396.39` · TP1 `498.41` (`1.76R`) · TP2 `553.41` (`3.24R`)

> Microstructure metrics reflect observed public spot/perpetual liquidity and order flow without attributing identity to specific market makers.

## Acceptance Test C — Forex `USD/JPY` `M5` + Causal Replay

- **Source & Coverage**: Yahoo Finance Public Chart (`USDJPY=X`, `1,416` completed M5 candles through `2026-12-04T21:59:59Z`)
- **M5 Technicals & Fibonacci (`120-bar` Swing `160.367–161.091`)**: Last Close `160.706` · `EMA9 160.702` > `EMA20 160.683` > `EMA50 160.665` · `RSI14 56.93` · `MACD Hist +0.0052` · `ATR14 4.34 pips` · `ADX14 16.36` · `BB(20,2) 160.580 – 160.752` · `Fib 61.8% = 160.814`
- **Live Detected Patterns (`500 M5 bars`)**: Multiple causal `Wolfe Wave (Bullish P5)` [BUY] and `Wolfe Wave (Bearish P5)` [SELL] Point-5 markers, `Double Top/Bottom`, `Ascending/Descending Triangle`
- **M5 Trade Setup**: **Long** (confidence `0.61`) · Entry `160.706` · Stop-Loss `160.626` (`8.0 pips`) · TP1 `160.826` (`12.0 pips`, `1.50R`) · TP2 `160.898` (`19.2 pips`, `2.40R`) · Spread `1.5 pips`
- **Non-Leaky Chronological M5 Replay**:
  - `1,416` closed M5 bars evaluated strictly bar-by-bar with `t+1` open fills and `1.5`-pip spread deduction
  - `48` closed trades (`17` wins / `31` losses, `35.4%` win rate), Net `-9.7 pips`, Profit Factor `0.97`, Max Drawdown `85.6 pips`

---

## `v2.0.0-rc.1` 7-Symbol Reality Gate & Device Acceptance Update (`2026-12-06`)

Executed via `$env:LIVE_REALITY_GATE='1'; cargo run -p market-plus-application --example reality_gate` (`docs/reality/evidence/reality_gate_summary.json`), verified independently via `python scratch/reality_gate_crosscheck.py` (`docs/reality/evidence/crosscheck_report.json`, `failures=0`), and executed end-to-end on physical Samsung Android hardware `RRCN3008VYE` (`docs/reality/evidence/android_device_report.json`, `ADB_FATAL_COUNT=0`).

- **Equities (`BBCA` & `TLKM`)**: Both verified live from Yahoo Finance Public Chart (`6,100 IDR` and `2,120 IDR`, `0.0%` independent close delta, `0.0` Python indicator delta, BEI tick-bracket aligned). Live IDX Broker Summary API remains **BLOCKED_LICENSING** (`docs/adr/ADR-007-idx-broker-summary-source.md`).
- **Crypto (`LTCUSDT`, `BNBUSDT`, `ETHUSDT`)**: Spot `32.96 / 443.19 / 1,409.13 USDT` (`0.21% / 0.047% / 0.090%` vs independent Gate.io Spot closes), `500` executed trades for trade-derived `cvd_net`, Gate.io perpetual OI & funding (`Option<f64>`), `<= 1.59e-12` Python indicator parity.
- **Forex M5 (`USDJPY` & `EURUSD`)**: Live `160.706` (`3dp`, `pip_size = 0.01`) and `1.08295` (`5dp`, `pip_size = 0.0001`), `<= 0.26%` vs Frankfurter ECB daily reference, `VolumeKind::Unavailable`, and honest `observed_spread_pips: null` (`Spread N/A on public M5`).
- **Offline Failure & Recovery (`RRCN3008VYE`)**: Wi-Fi disabled (`svc wifi disable`) -> `"Could not reach live market data | Check your internet connection and tap Retry."` (`device_offline.png`), previous real analysis preserved without fake fallback data, Wi-Fi restored (`svc wifi enable`), `ADB_FATAL_COUNT=0`.
- **Short Multi-Cycle Soak (`PARTIAL`)**: `35/35` HTTP 200 OK across `5` cycles / `250.72s`, `0` errors, `0` 429s, latency avg `306.2ms` (`docs/reality/evidence/soak_short_report.json`). Full multi-hour overnight soak remains outside short-session scope.
