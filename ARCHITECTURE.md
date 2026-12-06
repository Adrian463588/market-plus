# Architecture and interface contracts
## Decisions
Modular monolith first; Rust domain/application/adapters separated. Tauri 2 + TypeScript chart renderer (Rust backend; web renderer is deliberately not pure Rust). KMP common code for presentation state/use cases; Android Compose; UniFFI Kotlin bindings to Rust for compute. Do not promise iOS until FFI and lifecycle tested. SQLite with migrations (SQLx candidate); Parquet/DuckDB analytics on desktop, SQLite cache on Android; optional OpenSearch for indexed filings/news, not required for MVP. OpenSearch is retrieval, not a quote feed. No server mandatory. Optional desktop/mobile encrypted bundle sync first; network sync later with pairing and TLS.

```mermaid
flowchart TD
 A[Licensed feeds / public APIs / authorized files] --> B[Provider adapters]
 B --> C[Normalize and validate]
 C --> D[(SQLite metadata + Parquet history)]
 C --> E[Typed bounded event bus]
 D --> F[Rust research core]
 E --> F
 F --> G[Indicators / fundamentals / flow / risk / backtest]
 D --> H[Local evidence retrieval]
 H --> I[Ollama or LiteRT-LM]
 G --> I
 G --> J[Tauri IPC / UniFFI]
 I --> J
 J --> K[Windows UI]
 J --> L[Android Compose]
 G --> M[Paper execution only]
```

## Workspace
`apps/desktop/src-tauri`, `apps/desktop/ui`, `apps/mobile/{shared,androidApp}`, `crates/{domain,application,market-data,storage,indicators,patterns,fundamentals,flow,strategy,backtest,risk,ml,retrieval,ffi}`, `contracts/`, `migrations/`, `tests/{golden,contract,e2e}`, `docs/`, `specs/`. Rust core cannot depend on UI, database drivers or provider schemas. Platform adapters implement ports. Prefer Tokio, reqwest, serde, tracing, rust_decimal for monetary records, rustls, keyring, SQLx, Arrow/Parquet. Use f64 for indicators with documented tolerances. Validate dependency Android target support; DuckDB stays desktop initially.

## Contracts
InstrumentId = venue + symbol + asset class + quote currency; never key by ticker alone. Candle = instrument, interval, open_time, close_time, OHLCV, source, revision, final flag, received_at. Events: BarClosed, QuoteUpdated, BookSnapshot, BookDelta, FilingAvailable, BrokerFlowUpdated, SignalComputed, PaperOrderSubmitted, PaperFill, DataGap, DataStale. Envelope event_id, schema_version, source, instrument, event_time, received_at, sequence optional, correlation_id. Bounded queues, explicit backpressure, dedupe, replay checkpoints, transactional outbox for durable events; no Kafka for MVP. Do not silently drop book deltas. On gap invalidate book and request snapshot.

Ports: MarketData.history/subscribe/capabilities; Fundamentals.filings/as_of; BrokerFlow.daily; Sentiment.documents; ResearchStore.query_as_of; ModelInference.generate(evidence, schema); PaperExecution.submit/cancel. UI commands: list_instruments, get_bars, calculate_indicators, save_drawing, research_snapshot, start_backtest, cancel_job, paper_submit, export_report. All commands validate inputs and return typed errors (Unauthorized, Entitlement, RateLimited, Stale, Gap, InvalidInput, Offline, Internal). Paginated results, cancellation and job progress. Tauri restricted capabilities/CSP; no remote pages with IPC. FFI uses bounded batches, typed records, no per-tick JNI calls, cancellation and explicit ownership.

## Sequence: research
```mermaid
sequenceDiagram
 participant U as User
 participant V as UI
 participant C as Rust core
 participant P as Provider
 participant S as Store
 participant L as Local AI
 U->>V: Open symbol and as-of date
 V->>C: research_snapshot
 C->>S: Read cached data and entitlement
 opt Refresh permitted
 C->>P: Fetch missing history / filings
 P-->>C: Data + source timestamps
 C->>S: Validate and persist
 end
 C->>C: Compute indicators and evidence
 C-->>V: Snapshot + freshness
 U->>V: Explain thesis
 V->>C: Request grounded explanation
 C->>L: Evidence IDs + constrained output schema
 L-->>C: Structured explanation
 C->>C: Validate citations and numbers
 C-->>V: Explanation or abstention
```
## Sequence: paper strategy
```mermaid
sequenceDiagram
 participant F as Feed
 participant E as Event engine
 participant S as Strategy
 participant R as Risk
 participant P as Paper broker
 F->>E: Final bar event
 E->>S: Point-in-time features
 S->>R: Candidate paper intent
 alt Fresh data and within limits
 R->>P: Idempotent simulated order
 P-->>E: Fill at next eligible price with costs
 else Rejected
 R-->>E: Rejection evidence
 end
 E->>E: Persist audit and update portfolio
```
## Security
Read-only market API keys, OS credential vault/Android Keystore-backed encryption, redact logs, no credentials in repo or prompts, dependency lockfiles and SBOM, TLS verification, API quota controls, source content untrusted, prompt injection isolation, local model tools read-only, file import size/path checks, signed release when signing credentials available. No withdrawal or live order privileges. Threat model: malicious filing, poisoned feed, credential theft, IPC misuse, tampered model, dependency compromise, stale signals. Mitigations verified by tests. Model artifact hashes and license metadata.


## Reconciled decisions and lifecycle
- ADR-001: Tauri 2 + TypeScript chart renderer is the baseline, as in S2/S3 and the original harness; Iced/Flowsurface/FerroChart from S1/S4 are alternatives subject to a measured spike, not additional mandatory desktop frameworks.
- ADR-002: Rust owns computation, data normalization, persistence and signals. KMP commonMain owns UI state and orchestration; Android Jetpack Compose handles presentation. UniFFI Android bindings first; Gobley/commonMain generation is a spike, not a guaranteed capability. Do not duplicate authoritative SQLite tables in Room. Hilt or Koin is chosen only after a DI spike.
- ADR-003: explicit cancellation token and bounded event channels across FFI; close subscriptions when screen or process is destroyed, abort Tokio tasks on cancellation, test disconnect/reconnect and backpressure.
- ADR-004: local AI explanations and sentiment classification are advisory. Only versioned deterministic rules emit research signals; statistical models may supply validated features. No real orders.
- ADR-005: OpenSearch is optional desktop retrieval, not a market-data provider. Default SQLite FTS5 and cached evidence remain available offline.

```mermaid
sequenceDiagram
 participant UI as Compose or Tauri
 participant Core as Rust core
 participant Feed as Authorized data adapter
 participant DB as SQLite
 participant AI as Local inference
 UI->>Core: Request as-of analysis
 Core->>Feed: Refresh when authorized
 Feed-->>Core: Timestamped data
 Core->>DB: Validate and persist
 Core->>Core: Calculate deterministic factors
 Core-->>UI: Signal and evidence IDs
 UI->>Core: Explain signal
 Core->>AI: Read-only evidence and schema
 AI-->>Core: Structured explanation
 Core-->>UI: Validated explanation or abstain
```
