# Logical schema and persistence
SQLite metadata and transactional state, Parquet partitioned by venue/asset/interval/year/month for bulk history; DuckDB desktop analytical queries. Foreign keys enabled, WAL for desktop, migration tests. Decimal values encoded canonical decimal strings or scaled integers; timestamps UTC epoch milliseconds. All data access scoped by entitlement and retention.

```mermaid
erDiagram
 INSTRUMENT ||--o{ BAR : has
 INSTRUMENT ||--o{ FILING : publishes
 FILING ||--o{ FACT : contains
 INSTRUMENT ||--o{ BROKER_FLOW : records
 INSTRUMENT ||--o{ SIGNAL : generates
 STRATEGY ||--o{ BACKTEST_RUN : evaluates
 BACKTEST_RUN ||--o{ PAPER_FILL : simulates
 INSTRUMENT ||--o{ DRAWING : annotates
 SIGNAL ||--o{ SIGNAL_EVIDENCE : cites
```
| Table | Key and important fields |
|---|---|
| provider | id PK, name, capabilities, terms_url, entitlement, delay, retention |
| instrument | id PK, venue, symbol, asset_class, currency, tick_size, lot_size, timezone; unique venue/symbol/class/currency |
| bar | instrument_id, interval, open_ts, provider_id, revision composite PK; close_ts, o,h,l,c,v, final, received_ts |
| corporate_action | id PK, instrument_id, type, effective_ts, available_ts, ratio, cash_amount, source |
| index_membership | index_id, instrument_id, valid_from composite PK; valid_to, available_ts, source |
| filing | id PK, instrument_id, period_end, published_ts, received_ts, revision, currency, source_url, content_hash |
| fact | filing_id, concept, dimension, period_start, period_end composite key; value, unit, scale, page, confidence |
| broker_flow | instrument_id, provider_id, session_date, broker_code, segment, investor_type, revision composite PK; buy/sell volume/value, avg prices, available_ts |
| orderbook_event | venue/instrument/sequence/session key, event_ts, received_ts, side, price, quantity, snapshot flag; partitioned history |
| document | id PK, source_url, published_ts, received_ts, hash, text_ref, rights |
| sentiment | document_id, model_version PK; score, uncertainty, language, evidence spans |
| strategy | id/version PK; canonical rules, parameters, risk policy, content_hash |
| signal | id PK, instrument_id, strategy_version, as_of, horizon, direction, confidence_type/value, freshness, reason |
| signal_evidence | signal_id, evidence_id PK; source, available_ts, contribution, explanation |
| backtest_run | id PK, strategy/version, dataset hash, seed, split, costs, benchmark, metrics, status |
| paper_order | id PK, account_id, idempotency_key unique, instrument_id, side, qty, limit_price, status, created_ts |
| paper_fill | id PK, order_id nullable, run_id nullable, qty, price, fees, slippage, timestamp |
| ledger_entry | id PK, account_id, transaction_id, currency, amount, kind, ts |
| drawing | id PK, instrument_id, workspace_id, type, anchors_json, style_json, revision |
| watchlist_item | watchlist_id/instrument_id PK, sort_order |
| audit_event | event_id PK, correlation_id, event_type, schema_version, payload_hash, ts |

As-of invariant: source availability and historical revision known at decision time; use `available_ts <= decision_ts` and select latest eligible revision. Distinguish ingestion timestamp from published timestamp; when publication history unknown, conservative availability or exclude. Never rewrite original data silently. Persist raw artifact hashes and adjustment methodology. Index bars by instrument/interval/open_ts, facts by concept/period, filings by instrument/published_ts, signals by instrument/as_of. Export manifest includes schema version and hashes; migration rollback via backup/restore.
