-- Forward-only migration 0002: Local FTS5 evidence retrieval index
CREATE VIRTUAL TABLE IF NOT EXISTS evidence_fts USING fts5(
    evidence_id UNINDEXED,
    source UNINDEXED,
    available_ts UNINDEXED,
    instrument_id UNINDEXED,
    title,
    body
);
