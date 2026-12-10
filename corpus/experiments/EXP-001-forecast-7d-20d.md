# EXP-001: 7D & 20D Quantile Forecast Calibration & Promotion Gate

- **Date**: 2026-12-10
- **Config hash**: `d7f5187ef30f`
- **Runtime inference**: `[[ADR-002-forecast-inference]]` (pure-Rust JSON decision-stump GBDT)
- **Baseline benchmark**: `M0` empirical quantiles & `M1` EWMA Student-t (`df=5`)
- **Result**: Random-walk benchmark fails the Promotion Gate as required (`status_label = "baseline, no edge detected"`), confirming the gate prevents overfitted promotion when OOS pinball loss CI does not beat both M0 and M1.
