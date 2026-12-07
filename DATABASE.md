# Logical schema and persistence

Market Plus persists market bars, drawings, financial filings, news sentiment, and journal entries in local SQLite storage with foreign keys enabled and Write-Ahead Logging (`WAL`) active (`migrations/0001_initial_schema.sql` through `migrations/0004_recommendation_journal.sql`). Monetary price quantities use canonical decimal strings or scaled integers, and timestamps store UTC epoch milliseconds (`i64`). Access stays scoped to configured provider entitlements and retention rules.

For a plain-language introduction to how SQLite WAL protects local research data, see [docs/CONCEPTS_AND_FORMULAS.md](docs/CONCEPTS_AND_FORMULAS.md#sqlite-wal-write-ahead-logging).

```mermaid
erDiagram
  INSTRUMENT ||--o{ BAR : has
  INSTRUMENT ||--o{ FILING : publishes
  FILING ||--o{ FACT : contains
  INSTRUMENT ||--o{ BROKER_FLOW : records
  INSTRUMENT ||--o{ SIGNAL : generates
  SIGNAL ||--o{ SIGNAL_EVIDENCE : cites
  SIGNAL ||--o{ RECOMMENDATION_LOG : journals
  RECOMMENDATION_LOG ||--o| RECOMMENDATION_EVAL : evaluates
  INSTRUMENT ||--o{ DRAWING : annotates
  INSTRUMENT ||--o{ MANUAL_POSITION : tracks
```

| Table | Key and important fields |
|---|---|
| `provider` | `id` PK, name, capabilities, terms URL, entitlement, delay label, retention |
| `instrument` | `id` PK (`venue:symbol:asset_class:quote`), tick size, lot size, timezone, sector |
| `bar` | `instrument_id`, `interval`, `open_ts`, `provider_id`, `revision` composite PK; `close_ts`, OHLCV, `volume_kind`, `final`, `received_ts` |
| `corporate_action` | `id` PK, `instrument_id`, `action_type`, `effective_ts`, `available_ts`, ratio, `cash_amount`, source |
| `index_membership` | `index_id`, `instrument_id`, `valid_from` composite PK; `valid_to`, `available_ts`, source |
| `filing` | `id` PK, `instrument_id`, `period_end`, `published_ts`, `received_ts`, `revision`, currency, `source_url`, `content_hash` |
| `fact` | `filing_id`, `concept`, `dimension`, `period_start`, `period_end` composite key; value, unit, scale, page, confidence |
| `broker_flow` | `instrument_id`, `provider_id`, `session_date`, `broker_code`, `segment`, `investor_type`, `revision` composite PK; buy/sell volume/value, avg prices, `available_ts` |
| `orderbook_event` | venue/instrument/sequence key, `event_ts`, `received_ts`, bids/asks levels, snapshot flag |
| `document` | `id` PK, source URL, `published_ts`, `received_ts`, `content_hash`, summary text, rights, indexed in FTS5 |
| `sentiment` | `document_id`, `model_version` PK; score, uncertainty, language, evidence spans |
| `signal` | `id` PK, `instrument_id`, `strategy_version`, `as_of`, horizon, direction, confidence/score, reason |
| `signal_evidence` | `signal_id`, `evidence_id` PK; source, `available_ts`, contribution, explanation |
| `backtest_run` | `id` PK, strategy/version, `dataset_hash`, seed, split, cost settings, metrics, status |
| `recommendation_log` | `id` PK, `signal_id`, `instrument_id`, `issued_as_of_ts`, entry low/high, stop-loss, targets, append-only triggers blocking UPDATE/DELETE |
| `recommendation_eval` | `recommendation_id` PK, evaluation status, `realized_r`, conservative same-candle flag, evaluated timestamp |
| `manual_position` | `id` PK, `instrument_id`, side, entry price, qty, notes, status, optional exit price |
| `drawing` | `id` PK, `instrument_id`, `drawing_type`, UTC time/price `anchors_json`, style, hidden/locked flags, revision |
| `watchlist_item` | `watchlist_id`, `instrument_id` PK; sort order |
| `alert_rule` | `id` PK, `instrument_id`, condition type, threshold, `last_triggered_ts` |

## Point-in-time invariant

Historical queries filter by `available_ts <= decision_ts` and pick the latest eligible revision so backtests and signal snapshots never leak future revisions backward in time. Exported encrypted bundles (`AES-256-GCM`) record schema version and artifact hashes while excluding credential-vault secrets. Migration safety (`v1` through `v4`) is verified by automated tests in [crates/storage/src/lib.rs](crates/storage/src/lib.rs).
