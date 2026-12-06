# ADR-005: Storage Engine (Bundled SQLite WAL + Forward Migrations)

- **Status**: Accepted
- **Date**: 2026-12-06

## Context
`DATABASE.md` specifies SQLite metadata/transactional state with FTS5 and WAL mode, shared across Windows MSVC and Android `aarch64-linux-android`. Compile-time SQLite macro crates (`sqlx` offline/DB-check) or dynamically linked system `libsqlite3` often complicate Android NDK cross-compilation.

## Decision
Use **`rusqlite` with `bundled` and `fts5` features** inside `crates/storage`, paired with forward-only SQL migrations in `migrations/` (`0001_initial_schema.sql`, `0002_fts5_evidence.sql`) applied transactionally with `schema_migrations` tracking.
- Enable `PRAGMA foreign_keys = ON;` and `PRAGMA journal_mode = WAL;` on connection open.
- Represent monetary/price/volume quantities canonically as exact decimal strings in SQLite and `rust_decimal::Decimal` in Rust domain structs; timestamps as UTC epoch milliseconds (`i64`).
- Enforce point-in-time invariants (`available_ts <= decision_ts`, latest eligible revision) at the repository query layer.
- Support CSV/JSON analytical exports and AES-256-GCM encrypted backup/sync bundles (explicitly excluding all credentials).

## Consequences
- Zero external SQLite shared library dependency on Windows or Android; deterministic single-file compilation on all target architectures.
