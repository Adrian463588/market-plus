# Market Plus — Data Sources & Provenance Registry

All market data adapters live strictly in `crates/market-data` and normalize into `(venue, symbol, asset_class, quote_currency)` composite keys with explicit `available_ts`, `as_of`, and `provider_id`. Missing or entitlement-blocked data returns explicit `UNAVAILABLE` / `MarketError::Entitlement` — never synthetic zeros or fabricated prices.

| Provider / Endpoint | Asset Classes | Auth & Entitlement | Rate / Redistribution Notes | Verification Evidence |
|---|---|---|---|---|
| **Binance Vision Public Spot** (`https://data-api.binance.vision`) | Crypto (`BTCUSDT`, `ETHUSDT`, `LTCUSDT`, `BNBUSDT`) | Unauthenticated public read-only | Public market OHLCV (`klines`), L2 order book (`depth`), executed `aggTrades`; subject to exchange fair-use limits. Microstructure carries explicit non-attribution disclosure. | Live tested (`live_acceptance_tests`), `BinanceProvider::parse_*` unit tests |
| **Gate.io Futures Public** (`https://api.gateio.ws`) | Crypto USDT-M Perps (`LTC_USDT`, `BNB_USDT`) | Unauthenticated public read-only | Public Open Interest (`contract_stats`), funding rate, long/short account & taker ratios; fallback when `fapi.binance.com` is ISP-filtered. | Live tested (`live_acceptance_tests`), `parse_derivatives_json` test |
| **Yahoo Finance Public Chart & Timeseries** (`https://query1.finance.yahoo.com`) | IDX Equities (`BBCA.JK`), FX Intraday (`USDJPY=X` M5) | Unauthenticated public read-only | Daily OHLCV + `fundamentals-timeseries` (annual/quarterly IFRS metrics without crumb) and M5 FX intraday bars; educational/research use subject to Yahoo ToS. | Live tested (`476` BBCA bars `2026-12-04`, `1,416` USDJPY M5 bars) |
| **Frankfurter / ECB Reference FX** (`https://api.frankfurter.app`) | FX (`USD/IDR`, `USD/JPY`) | Unauthenticated public read-only (ECB Open Data) | Daily official ECB reference rates; labeled explicitly with `VolumeKind::TickVolume`. | `FxProvider` unit tests & live adapter |
| **Alternative.me Fear & Greed** (`https://api.alternative.me/fng/`) | Sentiment Index | Unauthenticated public read-only | Public sentiment index (`value`, `classification`, UTC timestamp). | `NewsSentimentFeed` |
| **Authorized Local CSV/JSON Importer** (`IdxAdapter`) | IDX Equities & Broker Summary | User-owned file import | Supports OHLCV CSV, financial statements, `LQ45`/`KOMPAS100` effective-date rosters, and BEI `RG` broker summary. No licensed datasets are committed to Git. | `idx_entitlement_blocks_when_key_missing_and_parses_authorized_csv` |
| **Paid Licensed IDX / OANDA v20** | Live IDX Level-2 / OANDA Stream | User OS Keyring (`$IDX_API_KEY`, `$OANDA_API_KEY`) | Strictly blocked (`MarketError::Entitlement`) when key is absent in OS vault (`keyring` / Android Keystore). | Unit entitlement-gate tests |

## Offline Cache & Test Fixture Boundary
- Offline SQLite WAL cache (`crates/storage`) serves persisted records labeled with exact `provider_id` and `as_of` timestamps.
- Synthetic test fixtures exist **only** under `tests/fixtures/` (`*.fixture.json` / `.csv`), never imported by production `src/` bundles or release builds.
