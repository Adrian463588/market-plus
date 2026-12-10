-- Forward-only migration 0005: Sprint 2 Quant Terminal
-- Adds append-only forecast_ledger, forecast_evaluations, backtest_runs, backtest_trials, and workspace_layouts.

CREATE TABLE IF NOT EXISTS forecast_ledger (
    id TEXT PRIMARY KEY,
    instrument_key TEXT NOT NULL,
    horizon_days INTEGER NOT NULL,
    model_name TEXT NOT NULL,
    promoted INTEGER NOT NULL DEFAULT 0,
    status_label TEXT NOT NULL,
    as_of_ts INTEGER NOT NULL,
    maturity_ts INTEGER NOT NULL,
    spot_price REAL NOT NULL,
    q10_ret REAL NOT NULL,
    q50_ret REAL NOT NULL,
    q90_ret REAL NOT NULL,
    q10_price REAL NOT NULL,
    q50_price REAL NOT NULL,
    q90_price REAL NOT NULL,
    pinball_loss_oos REAL NOT NULL,
    coverage_80_oos REAL NOT NULL,
    created_at_ts INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_forecast_ledger_instr ON forecast_ledger(instrument_key, horizon_days, created_at_ts DESC);

CREATE TRIGGER IF NOT EXISTS trg_forecast_ledger_no_update
BEFORE UPDATE ON forecast_ledger
BEGIN
    SELECT RAISE(ABORT, 'forecast_ledger is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_forecast_ledger_no_delete
BEFORE DELETE ON forecast_ledger
BEGIN
    SELECT RAISE(ABORT, 'forecast_ledger is append-only');
END;

CREATE TABLE IF NOT EXISTS forecast_evaluations (
    forecast_id TEXT PRIMARY KEY REFERENCES forecast_ledger(id) ON DELETE CASCADE,
    realized_price REAL NOT NULL,
    realized_log_ret REAL NOT NULL,
    in_80_band INTEGER NOT NULL,
    pinball_q10 REAL NOT NULL,
    pinball_q50 REAL NOT NULL,
    pinball_q90 REAL NOT NULL,
    scored_at_ts INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS backtest_runs (
    run_id TEXT PRIMARY KEY,
    instrument_key TEXT NOT NULL,
    strategy_id TEXT NOT NULL,
    config_hash TEXT NOT NULL,
    data_hash TEXT NOT NULL,
    engine_version TEXT NOT NULL,
    report_json TEXT NOT NULL,
    created_at_ts INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_backtest_runs_hashes ON backtest_runs(config_hash, data_hash, engine_version);

CREATE TABLE IF NOT EXISTS backtest_trials (
    sweep_id TEXT PRIMARY KEY,
    instrument_key TEXT NOT NULL,
    strategy_id TEXT NOT NULL,
    trial_count INTEGER NOT NULL,
    best_sharpe REAL NOT NULL,
    deflated_sharpe REAL NOT NULL,
    warning TEXT NOT NULL,
    created_at_ts INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS workspace_layouts (
    layout_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    tiles_json TEXT NOT NULL,
    updated_at_ts INTEGER NOT NULL
);
