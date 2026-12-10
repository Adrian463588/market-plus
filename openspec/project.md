# Project Context (OpenSpec)

- **Product**: Market Plus (`v2.5.0` -> `v2.6.0`), local-first quantitative research and recommendation terminal for IDX equities (`.JK`, `^JKSE`), spot crypto, and FX. Zero live order placement, zero custody, zero cloud LLMs, zero telemetry, zero subscriptions.
- **Rust Workspace**: 14 library/FFI crates (`domain`, `storage`, `market-data`, `indicators`, `patterns`, `fundamentals`, `flow`, `strategy`, `backtest`, `risk`, `ml`, `forecast` [added Sprint 2], `retrieval`, `application`, `ffi`) + `apps/desktop/src-tauri`.
- **Desktop Frontend**: React 19 + TypeScript 5.7 + Vite + Lightweight Charts 5 + Tauri 2 in `apps/desktop/ui` (`npm --prefix apps/desktop/ui ...`).
- **Mobile**: Kotlin Multiplatform (`apps/mobile/shared`) + Jetpack Compose Material 3 (`apps/mobile/androidApp`, `versionCode 250` -> `260`) via UniFFI (`arm64-v8a`, `x86_64`). Verified physical device: Samsung Galaxy S20 Ultra (`RRCN3008VYE`).
- **Persistence**: SQLite WAL (`rusqlite` bundled), additive migrations `0001..0004` preserved + `0005` (`forecast_ledger`, `forecast_evaluations`, `backtest_runs`, `backtest_trials`, `workspace_layouts`).
- **Verification**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm --prefix apps/desktop/ui run lint`, `typecheck`, `test`, `build`, `audit`, `ruff check research`, `scripts/no-mock-guard.sh`, `scripts/check-allowlist-and-licenses.mjs`, `scripts/secret_scan.py`, Gradle `:androidApp:lintDebug testDebugUnitTest assembleRelease`.
