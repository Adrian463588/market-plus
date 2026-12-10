# Design: Sprint 2 Quantitative Research & Intelligence Workbench

## Architecture Preservation
- Reuse existing crates: `domain`, `storage`, `market-data`, `fundamentals`, `indicators`, `strategy`, `backtest`, `forecast`, `retrieval`, `application`, `ffi`.
- Preserve all forward-only migrations `0001..0005` (`#[serde(default)]` for any additive struct fields so existing serialized JSON and UniFFI/Tauri boundaries remain backward-compatible).
- Prioritize P0 IDX equities -> P1 Crypto -> P2 Forex (with tick-volume/calendar caveats).

## Key Design Decisions
1. **Calendar Session Arithmetic (`crates/domain/src/idx_calendar.rs`)**: Single pure Rust source of truth for `IDX_BEI_WIB_2026_V1`, `CRYPTO_24X7_UTC_V1`, and `FX_WEEKDAY_UTC_V1`, consumed by both `market-plus-forecast` and `market-plus-backtest`.
2. **Strict Embargoed Walk-Forward (`crates/forecast/src/eval.rs`)**: Eliminate tight-window overlap fallback; require `test_start = split + horizon_days` so zero overlapping future targets leak into fold evaluation, and expose `MAE`, `RMSE`, `MASE`, `directional_accuracy`, `sample_count`, and `regime_label`.
3. **Deterministic Ledger Conservation & Sensitivity (`crates/backtest/src/quant.rs`)**: Account for spread (`spread_bps`), brokerage fee, and slippage per fill, checking `|final_equity - (initial_capital + gross_pnl - fees - slippage - spread_cost)| <= 1e-2` while preserving default `spread_bps = 0.0` parity with the VectorBT golden fixture.
4. **FTS5 Research Corpus & Audit (`crates/application/src/quant_ops.rs` + `crates/retrieval/src/analysts.rs`)**: Leverage existing `evidence_fts` (`0002_fts5_evidence.sql`) and `audit_event` (`0001_initial_schema.sql`) rather than adding OpenSearch.
5. **Accessible Desktop Workbench (`apps/desktop/ui`)**: Pair quantile cards with an accessible tabular numeric view, manifest inspector + copy action, real FTS5 corpus search panel, and Markdown export.
