# Sprint 2 Implementation Tasks (`sprint-02-quant-research`)

- [x] **T0**: Reconcile `v2.6.0` (`main@0e832af`) against `Market Plus Sprint 2` and record `ADR-003` (`4c4ed54`).
- [x] **T1**: Add market-calendar session arithmetic (`IDX_BEI_WIB_2026_V1`, `CRYPTO_24X7_UTC_V1`, `FX_WEEKDAY_UTC_V1`) in `crates/domain/src/idx_calendar.rs` + unit tests (`4c4ed54`).
- [x] **T2**: Add `FORMULA_VERSION`, `available_ts`, `coverage_pct`, and `missing_concepts` in `crates/fundamentals/src/lib.rs` + PIT restatement/constituent tests in `crates/storage/src/lib.rs` (`7b272af`).
- [x] **T3**: Add `ExperimentManifest`, `CostBreakdown`, ledger conservation checks, and `run_cost_sensitivity` in `crates/backtest/src/quant.rs` + parity/determinism/cost tests in `crates/backtest/tests/quant_tests.rs` (`2aab3ce`).
- [x] **T4**: Enforce calendar-aware `maturity_ts`, strict embargo folds, `MAE`/`RMSE`/`directional_accuracy`/`sample_count`/`regime_label`, and `score_matured_entry_checked` in `crates/forecast/src/eval.rs` + unit tests (`7bcc6ad`).
- [x] **T5**: Add `ReadOnlyAnalystTool` allowlist & prompt-injection hardening in `crates/retrieval/src/analysts.rs`, audit logging + FTS5 corpus search + Obsidian Markdown export in `crates/application/src/quant_ops.rs` & Tauri/IPC + tests (`f51b9d1`).
- [x] **T6**: Surface calendar/OOS metrics table, `ExperimentManifest` + copy action, FTS5 corpus search, and `.md` export in Desktop UI (`ForecastCard`, `BacktestPanel`, `AiAnalystsPanel`, `QuantTerminal.test.tsx`) (`c70abf9`).
- [x] **T7**: Execute full Rust/Desktop/Android/Security/Contrast/E2E gates and update `docs/REQUIREMENTS_TRACEABILITY.md`, `docs/REPO_AUDIT.md`, `docs/RISK_REGISTER.md`, `docs/EVIDENCE.md`, `docs/STATE.md`, and `CHANGELOG.md`.
- [x] **T8**: Achieve Android Sprint 2 Research parity (`MobileCommandParser`, matured forecast scoring, `QuantBacktestSection`, `AiConsensusSection`), fix Desktop chart indicator/pan retention, bump SemVer to `2.7.0` (`versionCode 270`), update `DATABASE.md` ERD, and overhaul `README.md` with menu-by-menu visual assets.
