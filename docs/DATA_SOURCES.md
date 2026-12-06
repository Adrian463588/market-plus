# Market Plus — Data Sources & Provenance Registry

All market data adapters live strictly in `crates/market-data` and normalize into `(venue, symbol, asset_class, quote_currency)` composite keys with explicit `available_ts`, `as_of`, and `provider_id`. Missing or entitlement-blocked data returns explicit `UNAVAILABLE` / `MarketError::Entitlement` — never synthetic zeros or fabricated prices.

| Provider / Endpoint | Asset Classes | Auth & Entitlement | Rate / Redistribution Notes | Verification Evidence |
|---|---|---|---|---|
| **Binance Vision Public Spot** (`https://data-api.binance.vision`) | Crypto (All Spot Pairs + `BTCUSDT`, `ETHUSDT`, `LTCUSDT`, `BNBUSDT`, `SOLUSDT`, `XRPUSDT`, `TRXUSDT`, `DOGEUSDT`) | Unauthenticated public read-only | Primary crypto OHLCV (`klines` incl. `30m`), `/api/v3/exchangeInfo` Spot catalog discovery (10m cache), `/api/v3/ticker/24hr` live quotes, L2 order book (`depth`), executed `aggTrades`; `cvd_net: Option<f64>`. | Live tested (`daily_driver_acceptance.json`, `RRCN3008VYE`), unit tests (`parses_binance_catalog_ticker_and_yahoo_search_with_m30`) |
| **Gate.io Public Spot** (`https://api.gateio.ws/api/v4/spot/*`) | Crypto Spot fallback | Unauthenticated public read-only | Automatic fallback for `candlesticks` and `tickers` when Binance Vision drops/timeouts (`spot_venue` labeled explicitly in UI & Journal). | Live tested (`test_provider_connection`, `reality_gate_crosscheck.py` <= 0.21% vs Binance) |
| **Gate.io Futures Public** (`https://api.gateio.ws/api/v4/futures/usdt/*`) | Crypto USDT-M Perps (`LTC_USDT`, `BNB_USDT`, `ETH_USDT`) | Unauthenticated public read-only | Public Open Interest (`contract_stats`), funding rate, LSR & liquidations (`Option<f64>` — omitted/unavailable fields stay `None`). | Live tested (`reality_gate`), `parse_derivatives_json` test |
| **Yahoo Finance Public Chart, Search & Timeseries** (`https://query1.finance.yahoo.com`) | IDX Equities & Index (`BBCA.JK`, `BMRI.JK`, `BBRI.JK`, `BBNI.JK`, `TLKM.JK`, `^JKSE`), FX Intraday (`AUDJPY=X`, `USDJPY=X`, `EURUSD=X`, `GBPUSD=X`, `AUDUSD=X`, `USDIDR=X`) | Unauthenticated public read-only | Global `/v1/finance/search` discovery, OHLCV with intraday range clamping (`1m<=5d`, `5m-30m<=1mo`, `1h-4h<=6mo`), live chart meta quotes, `events=div,split` -> `corporate_action` + `fundamentals-timeseries`. | Live tested across 12 IDX/FX symbols in `daily_driver_acceptance.json` & `RRCN3008VYE` |
| **Twelve Data FX** (`https://api.twelvedata.com`) | FX Intraday (`M1`–`H4`) | User read-only key (`twelvedata_api_key`) | Primary FX intraday source when user-configured in OS keyring / Android Keystore; falls back to Yahoo FX Chart when unconfigured. | `TwelveDataFxProvider` unit tests + `test_provider_connection("twelvedata_fx")` |
| **Frankfurter / ECB Reference FX** (`https://api.frankfurter.app`) | FX Reference (`USD/IDR`, `USD/JPY`, `EUR/USD`) | Unauthenticated public read-only (ECB Open Data) | Daily official ECB reference close only (`open=high=low=close`, `volume=0`, `VolumeKind::Unavailable`; zero synthetic OHLC). | `FxProvider` unit tests & live cross-check (`<= 0.26%` vs M5) |
| **Alternative.me Fear & Greed** (`https://api.alternative.me/fng/`) | Sentiment Index | Unauthenticated public read-only | Public sentiment index (`value`, `classification`, UTC timestamp). | `NewsSentimentFeed` + `test_provider_connection("alternative_fng")` |
| **Authorized Local CSV/JSON Importer** (`IdxAdapter`) | IDX Equities & Broker Summary | User-owned file import | Supports OHLCV CSV, financial statements, `LQ45`/`KOMPAS100` effective-date rosters, and BEI `RG` broker summary. No licensed datasets are committed to Git. | `idx_entitlement_blocks_when_key_missing_and_parses_authorized_csv` |
| **Paid Licensed IDX / OANDA v20 / FX Economic Calendar** | Live IDX Broker Summary / OANDA Stream / Calendar | User OS Keyring (`idx_licensed_api_key`, `oanda_v20_api_key`, trade/withdraw keys rejected) | Strictly **BLOCKED** (`MarketError::Entitlement`) when key absent; see [ADR-007](file:///d:/SEMESTER13/KodeProject/MarketPlus/MarketPlus/MarketPlus/docs/adr/ADR-007-idx-broker-summary-source.md). | `validate_readonly_provider_key` + `idx_market_status` |

## Offline Cache & Test Fixture Boundary
- Offline SQLite WAL cache (`crates/storage`) serves persisted records labeled with exact `provider_id` and `as_of` timestamps.
- Synthetic test fixtures exist **only** under `tests/fixtures/` (`*.fixture.json` / `.csv`), never imported by production `src/` bundles or release builds.
## Sprint 10 catalog additions

| Source | Candidate coverage |
|---|---|
| [KSEI public share register](https://web.ksei.co.id/services/registered-securities/shares?setLocale=id-ID) | Security metadata used for IDX discovery. Quotes and candles still depend on the corresponding Yahoo Finance or authorized IDX feed. Register coverage can differ from the exchange's active trading list. |
| [Indodax public REST API](https://github.com/btcid/indodax-official-api-docs/blob/master/Public-RestAPI.md) | Active spot pair metadata, externally observed price increments, quotes and OHLC. Candle intervals are 1m, 15m, 30m, 1h, 4h, 1d and 1w. |
| [Gold API](https://gold-api.com/docs) | Timestamped XAU/USD spot snapshots in USD per troy ounce. Historical candles use the configured Twelve Data entitlement. |

The app continues to use Binance Spot and Yahoo Finance for supported instrument search. It has no full-feed parity with CoinGecko, Pintu, Ajaib, MIFX or Finex. The live IDX broker summary remains entitlement-gated.
