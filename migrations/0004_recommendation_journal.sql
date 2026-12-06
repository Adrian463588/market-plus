-- Forward-only migration 0004: Recommendation Journal, Conservative Outcome Evaluation, Manual Position Log, and Daily-Use Preferences

CREATE TABLE IF NOT EXISTS recommendation_log (
    id TEXT PRIMARY KEY,
    signal_id TEXT NOT NULL,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    interval TEXT NOT NULL,
    provider_id TEXT NOT NULL,
    venue TEXT NOT NULL,
    rule_version TEXT NOT NULL,
    direction TEXT NOT NULL,
    score INTEGER NOT NULL,
    entry_low REAL NOT NULL,
    entry_high REAL NOT NULL,
    stop_loss REAL NOT NULL,
    tp1 REAL NOT NULL,
    tp2 REAL NOT NULL,
    horizon TEXT NOT NULL,
    issued_as_of_ts INTEGER NOT NULL,
    retrieved_ts INTEGER NOT NULL,
    freshness_state TEXT NOT NULL,
    rationale TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_rec_instr_asof ON recommendation_log(instrument_id, issued_as_of_ts DESC);

CREATE TRIGGER IF NOT EXISTS trg_rec_no_update
BEFORE UPDATE ON recommendation_log
BEGIN
    SELECT RAISE(ABORT, 'recommendation_log is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_rec_no_delete
BEFORE DELETE ON recommendation_log
BEGIN
    SELECT RAISE(ABORT, 'recommendation_log is append-only');
END;

CREATE TABLE IF NOT EXISTS recommendation_eval (
    rec_id TEXT PRIMARY KEY REFERENCES recommendation_log(id) ON DELETE CASCADE,
    status TEXT NOT NULL,
    same_candle_ambiguous INTEGER NOT NULL DEFAULT 0,
    realized_r REAL,
    evaluated_price REAL,
    evaluated_bar_ts INTEGER,
    evaluated_at_ts INTEGER NOT NULL,
    rule_note TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS manual_position (
    id TEXT PRIMARY KEY,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    side TEXT NOT NULL,
    entry_price REAL NOT NULL,
    qty REAL NOT NULL,
    entry_ts INTEGER NOT NULL,
    exit_price REAL,
    exit_ts INTEGER,
    notes TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'open'
);
CREATE INDEX IF NOT EXISTS idx_manual_pos_status ON manual_position(status, entry_ts DESC);

CREATE TABLE IF NOT EXISTS app_preference (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_ts INTEGER NOT NULL
);
