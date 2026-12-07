# Architecture and interface contracts

## System structure

Market Plus uses a modular monolith in Rust so both platforms share identical calculations and storage rules while native user interfaces stay thin (`ADR-001`, `ADR-002`):

- **Shared Rust core (`crates/`)**: Domain types, technical indicators, causal chart patterns, fundamental ratios, broker and spot order flow, strategy rules, walk-forward backtesting, risk sizing, statistical calibration, SQLite storage, and local FTS5/Ollama evidence retrieval.
- **Desktop (`apps/desktop`)**: Tauri 2 host (`src-tauri`) with restricted Content Security Policy and a React + TypeScript + TradingView Lightweight Charts frontend (`ui`).
- **Android (`apps/mobile`)**: Kotlin Multiplatform shared state module (`shared`) wired through UniFFI (`crates/ffi`) to a Jetpack Compose Material 3 app (`androidApp`).

Market Plus is strictly an analysis and recommendation journal workstation. Order submission, paper trading bots, and brokerage custody are disabled and excluded from all IPC, FFI, and UI surfaces.

```mermaid
flowchart TD
  Feeds["Public APIs & Authorized CSV/JSON (Binance, Gate.io, Yahoo, Frankfurter, IDX CSV)"] --> MD["crates/market-data (Adapters, EventBus, Gap Resync, Vault)"]
  MD --> Store["crates/storage (SQLite WAL, Migrations v1-v4, FTS5, AES-256-GCM Export)"]
  Store --> App["crates/application (MarketPlusEngine Facade)"]
  Quant["crates/{indicators,patterns,fundamentals,flow,strategy,backtest,risk,ml}"] --> App
  AI["crates/retrieval (FTS5 Search, Injection Guard, Local Ollama / Abstain)"] --> App
  App --> IPC["apps/desktop/src-tauri (Tauri 2 Strict CSP IPC)"]
  App --> FFI["crates/ffi (UniFFI Kotlin Bindings)"]
  IPC --> DesktopUI["apps/desktop/ui (React 19 + TS + Lightweight Charts)"]
  FFI --> Mobile["apps/mobile/{shared,androidApp} (KMP + Jetpack Compose M3)"]
```

## Workspace layout

| Directory | Responsibility |
|---|---|
| `crates/domain` | Canonical `InstrumentId` (`venue:symbol:asset_class:quote`), `Bar`, events, and error types |
| `crates/market-data` | Submodules (`crypto`, `fx`, `idx`, `yahoo`, `indodax`, `news`, `events`, `secrets`) |
| `crates/storage` | Bundled `rusqlite` WAL database, forward migrations `0001..0004`, FTS5 index, encrypted export |
| `crates/{indicators,patterns,fundamentals,flow}` | Quantitative technical, causal pattern, financial filing, and flow engines |
| `crates/{strategy,backtest,risk,ml,retrieval}` | Deterministic setups, walk-forward replay, L2 logistic calibration, evidence guard |
| `crates/application` | Unified `MarketPlusEngine` orchestration facade, journaling, diagnostics, live gates |
| `crates/ffi` | UniFFI bindings exported to Android (`arm64-v8a` and `x86_64`) |
| `apps/desktop` | Tauri 2 binary and modular React 19 UI panels |
| `apps/mobile` | KMP shared state and Jetpack Compose UI components and bottom sheets |

## Interface contracts and async safety

- **Canonical identity**: Instruments always key by `venue:symbol:asset_class:quote` (for example `IDX:BBCA:equity:IDR` or `BINANCE:BTCUSDT:crypto:USDT`) rather than bare ticker strings.
- **Explicit errors**: Backend commands return typed `MarketError` variants (`Unauthorized`, `Entitlement`, `RateLimited`, `Stale`, `Gap`, `InvalidInput`, `Offline`, `Internal`), mapped cleanly in Desktop and Android UIs with user-readable retry states.
- **Sequence and cancellation integrity (`ADR-003`)**: `OrderBookReconstructor` invalidates stale books on sequence gaps until a fresh snapshot arrives. Async Binance WebSocket tasks honor `CancellationRegistry` flags and run safely inside Tauri's async command executor.
- **Read-only credentials (`ADR-006`)**: User keys live in Windows Credential Manager (`keyring`) or Android Keystore (`AES/GCM`) and fail validation whenever trading, withdrawal, or transfer scopes appear.

## Research and journal sequence

```mermaid
sequenceDiagram
  participant UI as Desktop or Android UI
  participant Core as Rust Engine
  participant Feed as Market Data Adapter
  participant DB as SQLite WAL
  participant AI as Local AI / Abstain Guard
  UI->>Core: Open symbol or refresh feed
  Core->>DB: Read cached bars, drawings, and entitlement
  opt Public or licensed feed online
    Core->>Feed: Fetch bars, quotes, or order book
    Feed-->>Core: Timestamped market payload
    Core->>DB: Validate and upsert bars & flow
  end
  Core->>Core: Compute deterministic indicators, patterns, and risk levels
  Core->>DB: Append immutable recommendation_log entry
  Core-->>UI: Snapshot + freshness badge
  UI->>Core: Request explanation
  Core->>AI: Retrieved FTS5 evidence IDs + schema
  AI-->>Core: Cited explanation or abstain
  Core-->>UI: Validated prose or Model Unavailable
```
