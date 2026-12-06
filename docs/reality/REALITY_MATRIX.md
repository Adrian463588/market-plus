# Market Plus — Reality Audit & Verification Matrix (`feature/real-data-sprint` -> `v2.0.0-rc.1`)

**Updated:** 2026-12-06  
**Verified Physical Device:** Samsung `RRCN3008VYE` (`ADB_FATAL_COUNT=0`, live Wi-Fi & offline Wi-Fi-cut verified)  
**Core Rule:** Real or nothing. No invented numbers, no unlabelled interpolation, no canned fallback prose, no silent zero defaults.

## Live Reality Gate Verification Evidence
- **Rust 7-Symbol Reality Gate (`examples/reality_gate.rs`)**: `LIVE_REALITY_GATE=1 cargo run -p market-plus-application --example reality_gate` -> [reality_gate_summary.json](file:///d:/SEMESTER13/KodeProject/MarketPlus/MarketPlus/MarketPlus/docs/reality/evidence/reality_gate_summary.json) (all 7 symbols: `BBCA`, `TLKM`, `LTCUSDT`, `BNBUSDT`, `ETHUSDT`, `USDJPY` M5, `EURUSD` M5 + 7 logged recommendations + 6 provider checks).
- **Independent Python Cross-Check & Indicator Parity (`scratch/reality_gate_crosscheck.py`)**: [crosscheck_report.json](file:///d:/SEMESTER13/KodeProject/MarketPlus/MarketPlus/MarketPlus/docs/reality/evidence/crosscheck_report.json) (`failures=0`: `BBCA`/`TLKM` 0.0% close diff & `0.0` indicator delta; `LTCUSDT`/`BNBUSDT`/`ETHUSDT` <= 0.21% Binance-vs-Gate close diff & <= `1.59e-12` indicator delta; `USDJPY`/`EURUSD` <= 0.26% vs ECB reference & `observed_spread_pips: null` honesty).
- **Physical Android Proof (`RRCN3008VYE`)**: [android_device_report.json](file:///d:/SEMESTER13/KodeProject/MarketPlus/MarketPlus/MarketPlus/docs/reality/evidence/android_device_report.json) (`ADB_FATAL_COUNT=0`; live captures `device_bbca.png`, `device_tlkm.png`, `device_ltcusdt.png`, `device_bnbusdt.png`, `device_ethusdt.png`, `device_usdjpy.png`, `device_eurusd.png`, `device_journal.png`, `device_settings.png`, and offline recovery `device_offline.png`).
- **Short Multi-Cycle Live Soak (`scratch/run_short_soak.py`)**: [soak_short_report.json](file:///d:/SEMESTER13/KodeProject/MarketPlus/MarketPlus/MarketPlus/docs/reality/evidence/soak_short_report.json) — **PARTIAL** (`5` cycles, `250.72s`, `35/35` HTTP 200 OK, `0` errors, `0` HTTP 429s, `0` crashes, latency min `125.7ms` / avg `306.2ms` / max `1055.2ms`; full overnight/IDX-session soak remains outside short session bounds).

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

## Reality Matrix (Final `feature/real-data-sprint` Status)

| Feature | Provider & Endpoint | Auth | Latest Verified Result | Freshness | Fallback Chain | Final Status |
|---|---|---|---|---|---|---|
| **Crypto: Spot Candles** | Primary: Binance Vision (`data-api.binance.vision/api/v3/klines`)<br>Fallback: Gate.io Spot (`api.gateio.ws/api/v4/spot/candlesticks`) | Public read-only | `LTCUSDT`, `BNBUSDT`, `ETHUSDT` verified in `reality_gate_summary.json` & `RRCN3008VYE`; Binance/Gate <= 0.21% diff | Live | Binance Vision -> Gate.io Spot (`spot_venue` labeled) -> Cached (stale) | **PASS** |
| **Crypto: Trades & AggTrades (CVD)** | Primary: Binance Vision (`/api/v3/aggTrades`)<br>Fallback: Gate.io Spot (`/api/v4/spot/trades`) | Public read-only | `500` real trades fetched; `cvd_net: Option<f64>` (`None` if empty) | Live | Binance Vision -> Gate.io Spot -> `Unavailable (no executed trades)` | **PASS** |
| **Crypto: Order Book Depth (L2)** | Primary: Binance Vision (`/api/v3/depth`)<br>Fallback: Gate.io Spot (`/api/v4/spot/order_book`) | Public read-only | Live L2 depth + forward `orderbook_event` SQLite snapshots (`save_orderbook_snapshot`) | Live + Forward DB | Binance Vision -> Gate.io Spot -> Unavailable | **PASS** |
| **Crypto: Open Interest & Funding** | Gate.io Futures (`contract_stats`, `funding_rate`) | Public read-only | `Option<f64>` fields; `derivatives_status` reported explicitly | `<= 1h` | `None` if unavailable (`0.0`/`1.0`/`0.5` defaults removed) | **PASS** |
| **Crypto: LSR & Liquidations** | Gate.io Futures (`lsr_account`, `lsr_taker`, `long_liq_usd`, `short_liq_usd`) | Public read-only | Exposed as `Option<f64>` cleanly (`null` when API omits) | `<= 1h` | `None` (no silent zeroing) | **PASS** |
| **IDX: EOD & Intraday Prices** | Yahoo Finance (`{SYM}.JK`, `events=div,split`) + Authorized CSV/Licensed Key | Public / Read-only key | `BBCA` (`6100.0`), `TLKM` (`2120.0`) 0.0% diff vs independent Yahoo check; BEI tick & 100-share lot aligned | EOD / Delayed `15m` | Yahoo Public -> Licensed IDX Key -> Authorized CSV -> Cached (stale) | **PASS** |
| **IDX: Trading Calendar & Corporate Actions** | Built-in BEI WIB Calendar (`crates/domain/src/idx_calendar.rs`) + Yahoo `events=div,split` -> `corporate_action` | Deterministic + Public | Mon–Thu / Fri sessions + 2026 holidays unit-tested; `corporate_actions_count` surfaced | Exact WIB (`UTC+7`) | Official schedule + Yahoo `div,split` + CSV | **PASS** |
| **IDX: LQ45 & Financial Statements** | Authorized CSV (`index_membership`) + Yahoo Timeseries (`fundamentals-timeseries`) + Filing JSON | Public / File | `asOfDate` / `published_ts` strictly parsed (no hardcoded `"2025-12-31"` or `+60d`) | Quarterly / Annual | Yahoo -> Filing JSON import | **PASS** |
| **IDX: Broker Summary & Foreign Flow** | **Live API: BLOCKED** (no free official public API; see [ADR-007](file:///d:/SEMESTER13/KodeProject/MarketPlus/MarketPlus/MarketPlus/docs/adr/ADR-007-idx-broker-summary-source.md)). Authorized CSV parser (`parse_broker_flow_csv`) tested | Commercial BEI / Broker export | Live API returns `BLOCKED`; authorized CSV import persists & computes HHI/Bandarmology | EOD (`16:00 WIB`) | Authorized CSV / Licensed key only (never scraped) | **BLOCKED (Live API)** / **PASS (CSV)** |
| **Forex: M5 Candles & Spread Honesty** | Yahoo Finance (`USDJPY=X`, `EURUSD=X`), Twelve Data (`twelvedata_api_key`), OANDA v20 (`oanda_v20_api_key`) | Public / Read-only key | `USDJPY` (`160.706`, 3dp), `EURUSD` (`1.08295`, 5dp) <= 0.26% vs Frankfurter ECB; `observed_spread_pips: null` on Yahoo (`"Spread N/A on public M5"`) | M5 (`<= 5m`) | Twelve Data (keyed) -> Yahoo Chart; Frankfurter daily close-only (`VolumeKind::Unavailable`) | **PASS** |
| **Forex: Economic Calendar** | No key-free unauthenticated official endpoint | API key required | No fake calendar events synthesized | N/A | Marked `BLOCKED` | **BLOCKED** |
| **Sentiment / News & Local AI** | Alternative.me F&G + RSS + Local Ollama (`gemma4:e2b`) | Public / Loopback | `Model Unavailable` reported honestly (`abstain: true`, zero canned offline prose); numeric traceability verified | On-demand | Abstain when Ollama unreachable | **PASS** |
| **Recommendation Journal** | Forward-only SQLite `0004_recommendation_journal.sql` (`recommendation_log` append-only triggers + conservative `evaluate_recommendation_journal`) | Local SQLite | Same-candle SL+TP conservative `-1.0R`, 7 live entries logged & verified in Desktop E2E + Android `RRCN3008VYE` | Local + Evaluable | Immutable log preserves pre-existing `v3` data | **PASS** |
| **Extended Live Soak (>4h)** | Real public HTTP endpoints (`scratch/run_short_soak.py`) | Public read-only | `35/35` requests OK across `250.72s` (`5` cycles, `0` errors, `0` 429s) | In-session soak | Run multi-hour/overnight soak in dedicated target environment | **PARTIAL** |
