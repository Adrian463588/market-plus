# Change Proposal: Sprint 2 Quantitative Research & Intelligence Workbench

**Change ID:** `sprint-02-quant-research`  
**Baseline:** `v2.6.0` (`main@0e832af`)  
**Specification Baseline:** Reconciled from `Others/Market%20Plus%20Sprint%202/Market Plus Sprint 2/`

## Why
Building on the `v2.6.0` Quant Terminal baseline (`MarketRuleProfile`, `QuantBacktest`, `M0..M3` 7D/20D quantile forecasts, CommandBar Bento workspace, and loopback multi-role AI analysts), Sprint 2 closes remaining correctness, reproducibility, and accessibility gaps:
- Market-calendar-aware H7/H20 horizons (`IDX_BEI_WIB_2026_V1` skipping weekends & 2026 BEI holidays, `CRYPTO_24X7_UTC_V1`, `FX_WEEKDAY_UTC_V1`)
- Strictly purged/embargoed walk-forward evaluation folds (`test_start = split + horizon_days`) with extended OOS error/calibration metrics (`MAE`, `RMSE`, `directional_accuracy`, `sample_count`, `regime_label`)
- Reproducible backtest `ExperimentManifest` + `CostBreakdown` (fees, slippage, spread, ledger conservation check) + cost sensitivity analysis
- Versioned fundamental ratios (`FORMULA_VERSION`) with concept coverage and point-in-time (`published_ts <= as_of_ts`) restatement proofs
- Explicit read-only AI analyst tool allowlist, audit trail logging, SQLite FTS5 corpus search IPC, and Obsidian-compatible Markdown memo export
- Desktop UI WCAG 2.2 AA tabular forecast alternatives, manifest inspection, FTS5 search, and anti-slop hardening.

## Non-Goals
Real-money order routing, broker execution credentials, custody, cloud LLM fallback, or deleting existing `v2.5.0`/`v2.6.0` persistence schemas.
