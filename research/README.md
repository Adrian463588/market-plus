# Market Plus Quantitative Research Sidecar (`research/`)

Strictly isolated development-time sidecar using `uv` and `ruff`. Never imported by Rust crates, Tauri desktop, or Android KMP.

## Purpose
1. `scripts/gen_parity_fixtures.py` — Independent Python reference implementation generating equity curves and metrics (Sharpe, Sortino, Calmar, MaxDD) for `crates/backtest/tests/fixtures/vectorbt_parity.json`.
2. `scripts/train_lgbm_quantile.py` — Walk-forward quantile gradient-boosted tree trainer exporting pure-JSON tree coefficients for `crates/forecast` (`ADR-002`) and logging experiment notes in `corpus/experiments/`.

## Usage
```bash
uv run --project research python research/scripts/gen_parity_fixtures.py
uv run --project research python research/scripts/train_lgbm_quantile.py
ruff check research
```
