# Market Plus — Phase 0 Reality Audit Matrix (Baseline `main@87a421c` -> Target `feature/real-data-sprint`)

**Audit Date:** 2026-12-06  
**Verified Physical Device:** Samsung `RRCN3008VYE` (Indonesian Wi-Fi / Telkomsel ISP routing)  
**Core Rule:** Real or nothing. No invented numbers, no unlabelled interpolation, no canned fallback prose, no silent zero defaults.

## Phase 0 Android Failure Reproduction & Root Cause (`RRCN3008VYE`)
- **Manifest & TLS Check**: `AndroidManifest.xml` declares `INTERNET` and `ACCESS_NETWORK_STATE`; `crates/market-data` compiles `reqwest` with `rustls-tls` (`webpki-roots`). Neither permission nor TLS root store is missing.
- **Live Network Diagnostic on `RRCN3008VYE` (`ping` / DNS / Telkomsel ISP)**:
  - ISP DNS (`internetbaik.telkomsel.com` -> `202.3.218.139`) sinkholes `api.binance.com`, `api.kraken.com`, `api.coinbase.com`, `api.okx.com`, `api.kucoin.com`, `api.bybit.com`, `api.bitget.com`, and `api-fxpractice.oanda.com`.
  - Meanwhile `data-api.binance.vision` (`13.196.61.188`), `api.gateio.ws` (`13.114.131.104`), `indodax.com`, `query1.finance.yahoo.com` (`180.222.114.12`), `api.twelvedata.com`, `api.frankfurter.app`, and `api.alternative.me` resolve to real IPs and serve live JSON over HTTPS.
  - Why `LTCUSDT` intermittently failed on Android with `error sending request for url (https://data-api.binance.vision/api/v3/klines?...)`: `build_http_client` lacked a `connect_timeout`, `send_get_with_retry` only retried once after a fixed `350ms` (no jittered backoff, no per-provider rate budget), and `MarketPlusEngine` had **no fallback chain** to a second real public spot provider (`api.gateio.ws/api/v4/spot/*`) when `data-api.binance.vision` dropped/reset packets on mobile/residential Wi-Fi.

## Reality Audit Findings in Baseline Production Code
1. `crates/market-data/src/lib.rs`:
   - `GateDerivativesProvider::parse_derivatives_json` defaults missing OI/funding/LSR/liq fields to `0.0`/`1.0`/`0.5` and swallows funding fetch errors into `"[]"`.
   - `YahooPublicProvider::parse_fundamentals_timeseries_json` defaults missing `asOfDate` to `"2025-12-31"` and fabricates `published_ts = period_end + 60d`.
   - `YahooPublicProvider::parse_chart_json` labels FX bars with `volume = 0` as `VolumeKind::TickVolume` instead of `VolumeKind::Unavailable`.
   - `FxProvider::parse_frankfurter_series` synthesizes `open = prev_close`, `volume = 1`, `TickVolume` from daily ECB close-only rates.
2. `crates/application/src/lib.rs`:
   - `analyze_forex_m5_live` passes hardcoded `1.5` pip spread even though Yahoo FX Chart returns no bid/ask spread.
   - `analyze_crypto_microstructure_live` swallows Gate.io derivatives errors with `.ok()` without reporting status.
3. `crates/retrieval/src/lib.rs`:
   - `OllamaClient::explain_grounded` silently returns `deterministic_grounded_fallback` prose when Ollama is offline instead of abstaining/reporting model unavailable; lacks numeric traceability verification; `export_analyst_report` still states `"Research / Simulated Only"`.
4. `crates/strategy/src/lib.rs`:
   - `StrategySpec::default().name` hardcodes `"Bullish MA20/30/45 Alignment + RSI Filter"` regardless of score sign (`BL-01`).
5. `apps/desktop/ui` & `apps/mobile`:
   - Retains Paper Mode / Paper Portfolio / Kill Switch / `SIMULATED` badges and `"44000"` paper fallback price; hardcodes `"Binance Spot & Gate.io OI"` and `"Offline summary mode"`.

## Reality Matrix (Baseline -> Target Sprint Status)

| Feature | Provider & Endpoint | Auth | Real Call Verified Today (Phase 0 Baseline) | Freshness Target | Fallback Chain | Baseline Status |
|---|---|---|---|---|---|---|
| **Crypto: Spot Candles** | Primary: Binance Vision (`data-api.binance.vision/api/v3/klines`)<br>Fallback: Gate.io Spot (`api.gateio.ws/api/v4/spot/candlesticks`) | Public read-only | `binance_eth_h4` HTTP OK (`360`B), `gate_spot_kline` HTTP OK (`270`B) | Live (`< 60s` / bar close) | Binance Vision -> Gate.io Spot (labeled) -> Cached (stale) | **PARTIAL** (no fallback chain yet) |
| **Crypto: Trades & AggTrades (CVD)** | Primary: Binance Vision (`/api/v3/aggTrades`)<br>Fallback: Gate.io Spot (`/api/v4/spot/trades`) | Public read-only | `gate_spot_trades` HTTP OK (`550`B) | Live (`< 60s`) | Binance Vision -> Gate.io Spot -> Unavailable | **PARTIAL** (needs Gate fallback & non-OHLCV strictness) |
| **Crypto: Order Book Depth (L2)** | Primary: Binance Vision (`/api/v3/depth`)<br>Fallback: Gate.io Spot (`/api/v4/spot/order_book`) | Public read-only | `gate_spot_book` HTTP OK (`255`B) | Live snapshot + forward SQLite storage | Binance Vision -> Gate.io Spot -> Unavailable | **PARTIAL** (needs forward DB persistence) |
| **Crypto: Open Interest** | Gate.io Futures (`api.gateio.ws/api/v4/futures/usdt/contract_stats`) | Public read-only | Verified in `live_acceptance_tests` (`LTC_USDT`, `BNB_USDT`) | `<= 1h` | Venue-labeled (`None` if failed) | **PARTIAL** (silently defaults `0.0` / `.ok()`) |
| **Crypto: Funding Rate** | Gate.io Futures (`api.gateio.ws/api/v4/futures/usdt/funding_rate`) | Public read-only | Verified in `live_acceptance_tests` | `<= 8h` | Venue-labeled (`None` if failed) | **PARTIAL** (swallows HTTP fail to `[]`) |
| **Crypto: Long/Short Ratio & Taker Volume** | Gate.io Futures (`contract_stats` `lsr_account`, `lsr_taker`, `top_lsr_size`) | Public read-only | Verified (`lsr_account`, `lsr_taker`) | `<= 1h` | `None` if omitted by API | **PARTIAL** (silently defaults `1.0`/`0.5`) |
| **Crypto: Liquidations** | Gate.io Futures (`contract_stats` `long_liq_usd`, `short_liq_usd`) | Public read-only | Parsed in `StatRow` | `<= 1h` | `None` if unavailable | **FAKE** (parsed then discarded; defaults `0.0`) |
| **IDX: EOD Prices** | Yahoo Finance (`query1.finance.yahoo.com/v8/finance/chart/{SYM}.JK?interval=1d`) + Authorized CSV/Licensed Key | Public EOD / Read-only key | `BBCA.JK` (`476` bars), `TLKM.JK` HTTP OK (`1536`B) | EOD (`16:00 WIB`) | Yahoo Public -> Licensed IDX -> Authorized CSV -> Cached | **REAL** |
| **IDX: Intraday Prices** | Yahoo Finance (`1m`/`5m`/`15m`/`60m`) + Licensed IDX Key | Public delayed (`~15m`) | `YahooPublicProvider::fetch_chart` | Delayed `15m` during WIB session | Yahoo delayed -> Authorized CSV | **PARTIAL** (no WIB session/holiday label) |
| **IDX: LQ45 & Kompas100 Constituents** | Authorized CSV importer (`IdxAdapter::parse_constituents_csv` + `index_membership` table) | User authorized file | Parser & DB table exist | Semiannual (Feb/Aug BEI rebalance) | None (authorized import only) | **PARTIAL** (no `query_index_constituents_as_of` wired) |
| **IDX: Financial Statements** | Yahoo Timeseries (`fundamentals-timeseries/v1/finance/timeseries/{SYM}.JK`) + IDX Filing JSON import | Public read-only / File | `BBCA.JK` verified (`FY2025-12-31` + `Q3`) | Quarterly / Annual filing | Yahoo -> Filing JSON import | **PARTIAL** (hardcoded `"2025-12-31"` & `+60d` fallback) |
| **IDX: Corporate Actions** | Yahoo Chart (`events=div,split`) + `corporate_action` table | Public read-only | `yahoo_bbca_events` HTTP OK (`12` dividends) | EOD / Ex-date | Authorized CSV / Yahoo `events` | **MISSING** (DB table exists, adapter not wired) |
| **IDX: Broker Summary & Foreign Flow** | **Live API: BLOCKED** (no free official public API). Authorized CSV (`IdxAdapter::parse_broker_flow_csv`) works. | Licensed BEI / Broker export | `parse_broker_flow_csv` unit tested; live BEI host requires commercial license | EOD (`16:00 WIB`) | Authorized CSV import (never mocked) | **BLOCKED** (needs ADR-007 & Settings status) |
| **IDX: Trading Calendar / Sessions** | Official IDX WIB hours + 2026 Indonesia holidays | Built-in deterministic schedule | None in baseline | Exact WIB (`UTC+7`) | Official BEI calendar module | **MISSING** |
| **Forex: M1–H4 Candles** | Yahoo Finance (`USDJPY=X`, `EURUSD=X`), Twelve Data (`api.twelvedata.com`, keyed), OANDA v20 (ISP-blocked on ID) | Public / Read-only key | `yahoo_usdjpy_m5` (`24984`B), `yahoo_eurusd_m5` (`25676`B) | M5 (`<= 5m`) | Twelve Data (if key) -> Yahoo Chart | **PARTIAL** (zero volume mislabeled `TickVolume`; Frankfurter interpolates) |
| **Forex: Live Bid / Ask & Spread** | OANDA v20 (`api-fxpractice.oanda.com`, ISP-blocked) / Twelve Data `quote` | Read-only API key | `api-fxpractice.oanda.com` sinkholed on Telkomsel | Live quote | `observed_spread_pips: None` on Yahoo | **FAKE** (`1.5` pips hardcoded as observed spread) |
| **Forex: Economic Calendar** | No unauthenticated/free official key-free endpoint configured in repo | Commercial/API key | Not implemented | Scheduled events | Mark `BLOCKED` / `MISSING` | **BLOCKED** |
| **Sentiment / News** | Alternative.me F&G (`api.alternative.me/fng/`) + Public RSS (`parse_rss_items`) | Public read-only | `fng` HTTP OK (`313`B) | Daily / On refresh | Cached with timestamp | **PARTIAL** |
| **Local AI Research Assistant** | Local Ollama (`http://127.0.0.1:11434`, `gemma4:e2b`) | Local loopback | Abstains on empty evidence; falls back to canned text when Ollama offline | On-demand | Report `Model Unavailable` cleanly (never canned text) | **PARTIAL** (canned offline fallback & untraceable numbers) |
