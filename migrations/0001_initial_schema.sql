-- Forward-only migration 0001: Market Plus canonical schema (DATABASE.md)
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    applied_ts INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS provider (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    capabilities_json TEXT NOT NULL,
    terms_url TEXT NOT NULL,
    entitlement TEXT NOT NULL,
    delay_label TEXT NOT NULL,
    retention_days INTEGER NOT NULL DEFAULT 365
);

CREATE TABLE IF NOT EXISTS instrument (
    id TEXT PRIMARY KEY,
    venue TEXT NOT NULL,
    symbol TEXT NOT NULL,
    asset_class TEXT NOT NULL,
    currency TEXT NOT NULL,
    name TEXT NOT NULL,
    tick_size TEXT NOT NULL,
    lot_size TEXT NOT NULL,
    timezone TEXT NOT NULL,
    sector TEXT,
    active INTEGER NOT NULL DEFAULT 1,
    UNIQUE(venue, symbol, asset_class, currency)
);

CREATE TABLE IF NOT EXISTS bar (
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    interval TEXT NOT NULL,
    open_ts INTEGER NOT NULL,
    provider_id TEXT NOT NULL,
    revision INTEGER NOT NULL DEFAULT 1,
    close_ts INTEGER NOT NULL,
    open TEXT NOT NULL,
    high TEXT NOT NULL,
    low TEXT NOT NULL,
    close TEXT NOT NULL,
    volume TEXT NOT NULL,
    volume_kind TEXT NOT NULL,
    is_final INTEGER NOT NULL DEFAULT 1,
    received_ts INTEGER NOT NULL,
    PRIMARY KEY (instrument_id, interval, open_ts, provider_id, revision)
);
CREATE INDEX IF NOT EXISTS idx_bar_lookup ON bar(instrument_id, interval, open_ts);

CREATE TABLE IF NOT EXISTS corporate_action (
    id TEXT PRIMARY KEY,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    action_type TEXT NOT NULL,
    effective_ts INTEGER NOT NULL,
    available_ts INTEGER NOT NULL,
    ratio TEXT NOT NULL,
    cash_amount TEXT NOT NULL,
    source TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_ca_instr ON corporate_action(instrument_id, available_ts);

CREATE TABLE IF NOT EXISTS index_membership (
    index_id TEXT NOT NULL,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    valid_from INTEGER NOT NULL,
    valid_to INTEGER,
    available_ts INTEGER NOT NULL,
    source TEXT NOT NULL,
    PRIMARY KEY (index_id, instrument_id, valid_from)
);
CREATE INDEX IF NOT EXISTS idx_im_lookup ON index_membership(index_id, available_ts);

CREATE TABLE IF NOT EXISTS filing (
    id TEXT PRIMARY KEY,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    period_end TEXT NOT NULL,
    published_ts INTEGER NOT NULL,
    received_ts INTEGER NOT NULL,
    revision INTEGER NOT NULL DEFAULT 1,
    currency TEXT NOT NULL,
    source_url TEXT NOT NULL,
    content_hash TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_filing_pub ON filing(instrument_id, published_ts);

CREATE TABLE IF NOT EXISTS fact (
    filing_id TEXT NOT NULL REFERENCES filing(id) ON DELETE CASCADE,
    concept TEXT NOT NULL,
    dimension TEXT NOT NULL DEFAULT 'default',
    period_start TEXT NOT NULL,
    period_end TEXT NOT NULL,
    value TEXT,
    unit TEXT NOT NULL,
    scale INTEGER NOT NULL DEFAULT 1,
    page INTEGER,
    confidence REAL NOT NULL DEFAULT 1.0,
    PRIMARY KEY (filing_id, concept, dimension, period_start, period_end)
);
CREATE INDEX IF NOT EXISTS idx_fact_concept ON fact(concept, period_end);

CREATE TABLE IF NOT EXISTS broker_flow (
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    provider_id TEXT NOT NULL,
    session_date TEXT NOT NULL,
    broker_code TEXT NOT NULL,
    segment TEXT NOT NULL DEFAULT 'RG',
    investor_type TEXT NOT NULL DEFAULT 'unknown',
    revision INTEGER NOT NULL DEFAULT 1,
    buy_volume TEXT NOT NULL,
    sell_volume TEXT NOT NULL,
    buy_value TEXT NOT NULL,
    sell_value TEXT NOT NULL,
    avg_buy_price TEXT,
    avg_sell_price TEXT,
    available_ts INTEGER NOT NULL,
    PRIMARY KEY (instrument_id, provider_id, session_date, broker_code, segment, investor_type, revision)
);
CREATE INDEX IF NOT EXISTS idx_bf_instr_date ON broker_flow(instrument_id, session_date, available_ts);

CREATE TABLE IF NOT EXISTS orderbook_event (
    venue TEXT NOT NULL,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    sequence INTEGER NOT NULL,
    session_id TEXT NOT NULL,
    side TEXT NOT NULL,
    price TEXT NOT NULL,
    quantity TEXT NOT NULL,
    event_ts INTEGER NOT NULL,
    received_ts INTEGER NOT NULL,
    is_snapshot INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (venue, instrument_id, sequence, session_id, side, price)
);

CREATE TABLE IF NOT EXISTS document (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    source_name TEXT NOT NULL,
    source_url TEXT NOT NULL,
    published_ts INTEGER NOT NULL,
    received_ts INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    summary_text TEXT NOT NULL,
    language TEXT NOT NULL DEFAULT 'en',
    rights TEXT NOT NULL,
    instrument_tags_json TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE IF NOT EXISTS sentiment (
    document_id TEXT NOT NULL REFERENCES document(id) ON DELETE CASCADE,
    model_version TEXT NOT NULL,
    score REAL NOT NULL,
    uncertainty REAL NOT NULL,
    language TEXT NOT NULL,
    evidence_spans_json TEXT NOT NULL,
    PRIMARY KEY (document_id, model_version)
);

CREATE TABLE IF NOT EXISTS strategy (
    id TEXT NOT NULL,
    version TEXT NOT NULL,
    name TEXT NOT NULL,
    canonical_rules_json TEXT NOT NULL,
    parameters_json TEXT NOT NULL,
    risk_policy_json TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    created_ts INTEGER NOT NULL,
    PRIMARY KEY (id, version)
);

CREATE TABLE IF NOT EXISTS signal (
    id TEXT PRIMARY KEY,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    strategy_version TEXT NOT NULL,
    as_of INTEGER NOT NULL,
    horizon TEXT NOT NULL,
    direction TEXT NOT NULL,
    score INTEGER NOT NULL,
    confidence_type TEXT NOT NULL,
    confidence_value REAL NOT NULL,
    invalidation_price TEXT,
    freshness TEXT NOT NULL,
    reason TEXT NOT NULL,
    inputs_hash TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_signal_asof ON signal(instrument_id, as_of);

CREATE TABLE IF NOT EXISTS signal_evidence (
    signal_id TEXT NOT NULL REFERENCES signal(id) ON DELETE CASCADE,
    evidence_id TEXT NOT NULL,
    source TEXT NOT NULL,
    available_ts INTEGER NOT NULL,
    contribution REAL NOT NULL,
    explanation TEXT NOT NULL,
    PRIMARY KEY (signal_id, evidence_id)
);

CREATE TABLE IF NOT EXISTS backtest_run (
    id TEXT PRIMARY KEY,
    strategy_id TEXT NOT NULL,
    strategy_version TEXT NOT NULL,
    dataset_hash TEXT NOT NULL,
    seed INTEGER NOT NULL,
    split_json TEXT NOT NULL,
    costs_json TEXT NOT NULL,
    benchmark TEXT NOT NULL,
    metrics_json TEXT NOT NULL,
    status TEXT NOT NULL,
    created_ts INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS paper_order (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL,
    idempotency_key TEXT NOT NULL UNIQUE,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    side TEXT NOT NULL,
    qty TEXT NOT NULL,
    limit_price TEXT,
    status TEXT NOT NULL,
    rejection_reason TEXT,
    created_ts INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS paper_fill (
    id TEXT PRIMARY KEY,
    order_id TEXT REFERENCES paper_order(id) ON DELETE SET NULL,
    run_id TEXT REFERENCES backtest_run(id) ON DELETE SET NULL,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    side TEXT NOT NULL,
    qty TEXT NOT NULL,
    price TEXT NOT NULL,
    fees TEXT NOT NULL,
    slippage TEXT NOT NULL,
    timestamp INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS ledger_entry (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL,
    transaction_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    amount TEXT NOT NULL,
    kind TEXT NOT NULL,
    ts INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_ledger_acct ON ledger_entry(account_id, ts);

CREATE TABLE IF NOT EXISTS drawing (
    id TEXT PRIMARY KEY,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    interval TEXT NOT NULL,
    workspace_id TEXT NOT NULL,
    drawing_type TEXT NOT NULL,
    anchors_json TEXT NOT NULL,
    style_json TEXT NOT NULL,
    note TEXT,
    locked INTEGER NOT NULL DEFAULT 0,
    hidden INTEGER NOT NULL DEFAULT 0,
    z_order INTEGER NOT NULL DEFAULT 0,
    revision INTEGER NOT NULL DEFAULT 1,
    updated_ts INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_drawing_instr ON drawing(instrument_id, interval);

CREATE TABLE IF NOT EXISTS watchlist_item (
    watchlist_id TEXT NOT NULL,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    sort_order INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (watchlist_id, instrument_id)
);

CREATE TABLE IF NOT EXISTS alert_rule (
    id TEXT PRIMARY KEY,
    instrument_id TEXT NOT NULL REFERENCES instrument(id) ON DELETE CASCADE,
    condition_type TEXT NOT NULL,
    threshold TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1,
    last_triggered_ts INTEGER,
    created_ts INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_event (
    event_id TEXT PRIMARY KEY,
    correlation_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    payload_hash TEXT NOT NULL,
    ts INTEGER NOT NULL
);
