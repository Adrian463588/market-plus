# Logical schema and persistence

Market Plus persists market bars, drawings, financial filings, news sentiment, recommendation journal records, walk-forward backtests, and quantile forecasts in local SQLite storage with foreign keys enabled and Write-Ahead Logging (`WAL`) active (`migrations/0001_initial_schema.sql` through `migrations/0005_quant_terminal_and_forecast.sql`). Monetary quantities use canonical decimal strings or scaled integers, and timestamps store UTC epoch milliseconds (`i64`). Access stays scoped to configured read-only provider entitlements and retention rules.

For a plain-language introduction to how SQLite WAL protects local research data, see [docs/CONCEPTS_AND_FORMULAS.md](docs/CONCEPTS_AND_FORMULAS.md#sqlite-wal-write-ahead-logging).

```mermaid
erDiagram
  INSTRUMENT ||--o{ BAR : has
  INSTRUMENT ||--o{ CORPORATE_ACTION : records
  INSTRUMENT ||--o{ INDEX_MEMBERSHIP : belongs_to
  INSTRUMENT ||--o{ FILING : publishes
  FILING ||--o{ FACT : contains
  INSTRUMENT ||--o{ BROKER_FLOW : records
  INSTRUMENT ||--o{ ORDERBOOK_EVENT : streams
  DOCUMENT ||--o{ SENTIMENT : scores
  INSTRUMENT ||--o{ SIGNAL : generates
  SIGNAL ||--o{ SIGNAL_EVIDENCE : cites
  INSTRUMENT ||--o{ RECOMMENDATION_LOG : journals
  RECOMMENDATION_LOG ||--o| RECOMMENDATION_EVAL : evaluates
  INSTRUMENT ||--o{ MANUAL_POSITION : tracks
  INSTRUMENT ||--o{ DRAWING : annotates
  INSTRUMENT ||--o{ WATCHLIST_ITEM : pins
  INSTRUMENT ||--o{ ALERT_RULE : monitors
  INSTRUMENT ||--o{ FORECAST_LEDGER : forecasts
  FORECAST_LEDGER ||--o| FORECAST_EVALUATIONS : scores
  INSTRUMENT ||--o{ BACKTEST_RUNS : tests
  INSTRUMENT ||--o{ BACKTEST_TRIALS : sweeps
```

| Migration | Table | Key and important fields |
|---|---|---|
| `0001` | `provider` | `id` PK, name, capabilities JSON, terms URL, entitlement, delay label, retention days |
| `0001` | `instrument` | `id` PK (`venue:symbol:asset_class:quote`), tick size, lot size, timezone, sector |
| `0001` | `bar` | `(instrument_id, interval, open_ts, provider_id, revision)` PK; `close_ts`, OHLCV, `volume_kind`, `is_final`, `received_ts` |
| `0001` | `corporate_action` | `id` PK, `instrument_id` FK, `action_type`, `effective_ts`, `available_ts`, ratio, `cash_amount`, source |
| `0001` | `index_membership` | `(index_id, instrument_id, valid_from)` PK; `valid_to`, `available_ts`, source |
| `0001` | `filing` | `id` PK, `instrument_id` FK, `period_end`, `published_ts`, `received_ts`, `revision`, currency, `source_url`, `content_hash` |
| `0001` | `fact` | `(filing_id, concept, dimension, period_start, period_end)` PK; value, unit, scale, page, confidence |
| `0001` | `broker_flow` | `(instrument_id, provider_id, session_date, broker_code, segment, investor_type, revision)` PK; buy/sell volume & value, avg prices, `available_ts` |
| `0001` | `orderbook_event` | `(venue, instrument_id, sequence, session_id, side, price)` PK; `event_ts`, `received_ts`, quantity, `is_snapshot` |
| `0001` | `document` | `id` PK, title, source name/URL, `published_ts`, `received_ts`, `content_hash`, summary text, rights, indexed in FTS5 (`0002`) |
| `0001` | `sentiment` | `(document_id, model_version)` PK; score, uncertainty, language, `evidence_spans_json` |
| `0001` | `signal` | `id` PK, `instrument_id` FK, `strategy_version`, `as_of`, horizon, direction, score, confidence, invalidation price, reason |
| `0001` | `signal_evidence` | `(signal_id, evidence_id)` PK; source, `available_ts`, contribution, explanation |
| `0001` | `backtest_run` | `id` PK, strategy/version, `dataset_hash`, seed, splits, cost settings, metrics, status (legacy `v1` runner) |
| `0001` | `drawing` | `id` PK, `instrument_id` FK, interval, `drawing_type`, UTC `{ts, price}` `anchors_json`, style, hidden/locked flags |
| `0001` | `watchlist_item` | `(watchlist_id, instrument_id)` PK; sort order |
| `0001` | `alert_rule` | `id` PK, `instrument_id` FK, condition type, threshold, `last_triggered_ts` |
| `0001` | `audit_event` | `event_id` PK, action metadata & AI analyst execution audit trail |
| `0004` | `recommendation_log` | `id` PK, `signal_id`, `instrument_id` FK, `issued_as_of_ts`, entry low/high, stop-loss, targets, append-only SQLite triggers blocking UPDATE/DELETE |
| `0004` | `recommendation_eval` | `rec_id` PK/FK, evaluation status, `realized_r`, conservative same-candle flag, evaluated timestamp |
| `0004` | `manual_position` | `id` PK, `instrument_id` FK, side, entry price, qty, notes, status, optional exit price |
| `0004` | `app_preference` | `key` PK, value, `updated_ts` |
| `0005` | `forecast_ledger` | `id` PK, `instrument_key`, `horizon_days`, `model_name`, `promoted`, `status_label`, `as_of_ts`, `maturity_ts`, spot & `q10`/`q50`/`q90` bounds, OOS pinball/coverage, append-only SQLite triggers blocking UPDATE/DELETE |
| `0005` | `forecast_evaluations` | `forecast_id` PK/FK (`forecast_ledger`), `realized_price`, `realized_log_ret`, `in_80_band`, quantile pinball losses, `scored_at_ts` |
| `0005` | `backtest_runs` | `run_id` PK, `instrument_key`, `strategy_id`, `config_hash`, `data_hash`, `engine_version`, `report_json` (`ExperimentManifest`, `CostBreakdown`), `created_at_ts` |
| `0005` | `backtest_trials` | `sweep_id` PK, `instrument_key`, `strategy_id`, `trial_count`, `best_sharpe`, `deflated_sharpe`, warning |
| `0005` | `workspace_layouts` | `layout_id` PK, name, `tiles_json` (persisted Bento tile ordering & sizing), `updated_at_ts` |

## Point-in-time invariant

Historical queries filter by `available_ts <= decision_ts` and pick the latest eligible revision so backtests and signal snapshots never leak future revisions backward in time. Exported encrypted bundles (`AES-256-GCM`) record schema version and artifact hashes while excluding credential-vault secrets. Forward-only migration safety (`v1` through `v5`) and append-only ledger triggers are verified by automated tests in [crates/storage/src/lib.rs](crates/storage/src/lib.rs).
