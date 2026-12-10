## ADDED Requirements
### Requirement: Standard models and provenance
Every provider SHALL implement or map into standard models via the TET (`transform_query` -> `extract` -> `transform_data`) boundary carrying `source`, `fetched_at`, `adjusted`, and `repaired` flags.

### Requirement: Graceful degradation and Market Rules Registry
On provider failure the system SHALL serve cached data marked stale with a circuit breaker cooldown and SHALL NOT fabricate values. Trading rules (IDX tick ladder, 100-lot, T+2 settlement, ARA/ARB bands, asymmetric fees, holidays; Crypto maker/taker; FX half-spread) SHALL come from a data-driven `MarketRuleProfile` registry in `market-plus-domain`.

#### Scenario: Throttled
- **WHEN** Yahoo returns HTTP 429 or 5xx repeatedly
- **THEN** cached candles are served with a stale badge and the per-host circuit breaker opens

### Requirement: Host allowlist and DataQualityReport
The application SHALL contact only hosts in the reconciled outbound allowlist (`query1.finance.yahoo.com`, `query2.finance.yahoo.com`, `fc.yahoo.com`, `feeds.finance.yahoo.com`, `api.binance.com`, `data-api.binance.vision`, `stream.binance.com`, `data-stream.binance.vision`, `developers.binance.com`, `api.gateio.ws`, `www.gate.io`, `indodax.com`, `www.ecb.europa.eu`, `api.frankfurter.app`, `www.frankfurter.app`, `api.twelvedata.com`, `twelvedata.com`, `web.ksei.co.id`, `data.idx.co.id`, `api.gold-api.com`, `api.alternative.me`, `alternative.me`, `cointelegraph.com`, `127.0.0.1:11434`, `localhost:11434`). Backtests and forecasts SHALL surface a `DataQualityReport` flagging missing bars, zero-volume streaks, split jumps, and staleness.
