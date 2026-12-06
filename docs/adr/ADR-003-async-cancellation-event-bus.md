# ADR-003: Bounded Event Bus, Explicit Cancellation & Sequence Recovery

- **Status**: Accepted
- **Date**: 2026-12-06

## Context
Streaming market feeds, order-book deltas, backtests, and local LLM inference must remain responsive, bounded in memory, and resilient to disconnects, duplicate messages, and screen teardown across both Tauri IPC and Android FFI.

## Decision
1. Use bounded `tokio::sync::broadcast` / `mpsc` channels (`crates/market-data` `EventBus`) with explicit capacity (`1024` events default) and tracked lag/dropped counts rather than unbounded queues.
2. Wrap every event in `EventEnvelope<T>` carrying `event_id`, `schema_version`, `source`, `instrument`, `event_time`, `received_at`, optional `sequence`, and `correlation_id`.
3. Deduplicate by `event_id`; track per-instrument order-book `sequence`. On any sequence gap, immediately mark book state invalid (`MarketError::Gap`), emit `DataGap`, and trigger a fresh REST snapshot resync.
4. Propagate explicit cancellation tokens (`CancellationRegistry`) for long-running backtests, refreshes, and AI inference so UI navigation or process shutdown aborts Tokio tasks promptly.

## Consequences
- Prevents OOM under bursty crypto ticks and eliminates silent order-book corruption on dropped WebSocket frames.
