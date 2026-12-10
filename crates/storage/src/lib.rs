//! SQLite WAL persistence, forward-only migrations, point-in-time as-of queries,
//! FTS5 evidence retrieval, and AES-256-GCM encrypted export/import bundles (zero secrets).

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hmac::Hmac;
use market_plus_domain::{
    sha256_hex, AssetClass, Bar, BrokerFlowRecord, CorporateAction, Drawing, DrawingAnchor,
    EvidenceItem, Filing, FinancialFact, IndexMembership, Instrument, InstrumentId, Interval,
    InvestorType, LedgerEntry, MarketError, NewsDocument, OrderBookSnapshot, OrderSide, PaperFill,
    PaperOrder, PaperOrderStatus, ProviderStatus, SentimentRecord, Signal, SignalDirection,
    VolumeKind,
};
use pbkdf2::pbkdf2;
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::BTreeMap;
use std::path::Path;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

const MIGRATION_0001: &str = include_str!("../../../migrations/0001_initial_schema.sql");
const MIGRATION_0002: &str = include_str!("../../../migrations/0002_fts5_evidence.sql");
const MIGRATION_0003: &str = include_str!("../../../migrations/0003_immutable_signal_triggers.sql");
const MIGRATION_0004: &str = include_str!("../../../migrations/0004_recommendation_journal.sql");
const MIGRATION_0005: &str =
    include_str!("../../../migrations/0005_quant_terminal_and_forecast.sql");

pub mod quant_store;
pub use quant_store::{
    export_bars_csv, ForecastEvaluationRecord, ForecastLedgerEntry, ForecastWithEvaluation,
    StoredBacktestRun, StoredBacktestTrial, WorkspaceLayoutRecord,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub instrument_id: InstrumentId,
    pub condition_type: String,
    pub threshold: f64,
    pub active: bool,
    pub last_triggered_ts: Option<i64>,
    pub created_ts: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredNewsSentiment {
    pub document: NewsDocument,
    pub sentiment: Option<SentimentRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationEntry {
    pub id: String,
    pub signal_id: String,
    pub instrument_id: InstrumentId,
    pub interval: Interval,
    pub provider_id: String,
    pub venue: String,
    pub rule_version: String,
    pub direction: String,
    pub score: i32,
    pub entry_low: f64,
    pub entry_high: f64,
    pub stop_loss: f64,
    pub tp1: f64,
    pub tp2: f64,
    pub horizon: String,
    pub issued_as_of_ts: i64,
    pub retrieved_ts: i64,
    pub freshness_state: String,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationEvalRecord {
    pub rec_id: String,
    pub status: String,
    pub same_candle_ambiguous: bool,
    pub realized_r: Option<f64>,
    pub evaluated_price: Option<f64>,
    pub evaluated_bar_ts: Option<i64>,
    pub evaluated_at_ts: i64,
    pub rule_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationWithEval {
    pub entry: RecommendationEntry,
    pub eval: Option<RecommendationEvalRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalTrackRecord {
    pub total_logged: usize,
    pub evaluated_count: usize,
    pub open_count: usize,
    pub wins: usize,
    pub losses: usize,
    pub expired_count: usize,
    pub no_trade_count: usize,
    pub hit_rate_pct: Option<f64>,
    pub expectancy_r: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualPosition {
    pub id: String,
    pub instrument_id: InstrumentId,
    pub side: String,
    pub entry_price: f64,
    pub qty: f64,
    pub entry_ts: i64,
    pub exit_price: Option<f64>,
    pub exit_ts: Option<i64>,
    pub notes: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportBundle {
    pub schema_version: u32,
    pub exported_ts: i64,
    pub instruments: Vec<Instrument>,
    pub watchlists: Vec<(String, Vec<String>)>,
    pub drawings: Vec<Drawing>,
    pub paper_orders: Vec<PaperOrder>,
    pub paper_fills: Vec<PaperFill>,
    pub ledger_entries: Vec<LedgerEntry>,
    pub bundle_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedExportEnvelope {
    pub format: String,
    pub kdf: String,
    pub iterations: u32,
    pub salt_hex: String,
    pub nonce_hex: String,
    pub ciphertext_hex: String,
}

#[derive(Clone)]
pub struct SqliteResearchStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteResearchStore {
    pub fn open_in_memory() -> Result<Self, MarketError> {
        let conn =
            Connection::open_in_memory().map_err(|e| MarketError::Internal(e.to_string()))?;
        Self::init_conn(conn)
    }

    pub fn open_file(path: impl AsRef<Path>) -> Result<Self, MarketError> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| MarketError::Internal(format!("mkdir failed: {e}")))?;
            }
        }
        let conn =
            Connection::open(path.as_ref()).map_err(|e| MarketError::Internal(e.to_string()))?;
        Self::init_conn(conn)
    }

    fn init_conn(conn: Connection) -> Result<Self, MarketError> {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )
        .map_err(|e| MarketError::Internal(format!("SQLite pragma failed: {e}")))?;
        let store = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        store.run_migrations()?;
        Ok(store)
    }

    pub fn run_migrations(&self) -> Result<(), MarketError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("SQLite lock poisoned".into()))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                applied_ts INTEGER NOT NULL
            );",
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;

        let migrations: &[(i64, &str, &str)] = &[
            (1, "0001_initial_schema", MIGRATION_0001),
            (2, "0002_fts5_evidence", MIGRATION_0002),
            (3, "0003_immutable_signal_triggers", MIGRATION_0003),
            (4, "0004_recommendation_journal", MIGRATION_0004),
            (5, "0005_quant_terminal_and_forecast", MIGRATION_0005),
        ];

        for (ver, name, sql) in migrations {
            let applied: Option<i64> = conn
                .query_row(
                    "SELECT version FROM schema_migrations WHERE version = ?1",
                    params![ver],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            if applied.is_none() {
                let tx = conn
                    .transaction()
                    .map_err(|e| MarketError::Internal(e.to_string()))?;
                tx.execute_batch(sql)
                    .map_err(|e| MarketError::Internal(format!("Migration {name} failed: {e}")))?;
                tx.execute(
                    "INSERT INTO schema_migrations (version, name, applied_ts) VALUES (?1, ?2, ?3)",
                    params![ver, name, chrono::Utc::now().timestamp_millis()],
                )
                .map_err(|e| MarketError::Internal(e.to_string()))?;
                tx.commit()
                    .map_err(|e| MarketError::Internal(e.to_string()))?;
            }
        }
        Ok(())
    }

    pub fn migration_version(&self) -> Result<i64, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )
        .map_err(|e| MarketError::Internal(e.to_string()))
    }

    pub fn upsert_provider(&self, p: &ProviderStatus) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let ent = serde_json::to_string(&p.entitlement).unwrap_or_default();
        let caps = serde_json::json!({
            "configured": p.configured,
            "healthy": p.healthy,
            "last_sync_ts": p.last_sync_ts,
            "last_latency_ms": p.last_latency_ms
        })
        .to_string();
        conn.execute(
            "INSERT INTO provider (id, name, capabilities_json, terms_url, entitlement, delay_label, retention_days)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 365)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               capabilities_json = excluded.capabilities_json,
               terms_url = excluded.terms_url,
               entitlement = excluded.entitlement,
               delay_label = excluded.delay_label",
            params![p.id, p.name, caps, p.terms_url, ent, p.delay_label],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn upsert_instrument(&self, instr: &Instrument) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let key = instr.id.canonical_key();
        conn.execute(
            "INSERT INTO instrument (id, venue, symbol, asset_class, currency, name, tick_size, lot_size, timezone, sector, active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               tick_size = excluded.tick_size,
               lot_size = excluded.lot_size,
               timezone = excluded.timezone,
               sector = excluded.sector,
               active = excluded.active",
            params![
                key,
                instr.id.venue,
                instr.id.symbol,
                instr.id.asset_class.as_str(),
                instr.id.quote_currency,
                instr.name,
                instr.tick_size.to_string(),
                instr.lot_size.to_string(),
                instr.timezone,
                instr.sector,
                if instr.active { 1 } else { 0 }
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_instruments(
        &self,
        asset_class: Option<AssetClass>,
    ) -> Result<Vec<Instrument>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut out = Vec::new();
        let sql = if asset_class.is_some() {
            "SELECT id, name, tick_size, lot_size, timezone, sector, active FROM instrument WHERE asset_class = ?1 ORDER BY venue, symbol"
        } else {
            "SELECT id, name, tick_size, lot_size, timezone, sector, active FROM instrument ORDER BY venue, symbol"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = if let Some(ac) = asset_class {
            stmt.query(params![ac.as_str()])
        } else {
            stmt.query([])
        }
        .map_err(|e| MarketError::Internal(e.to_string()))?;

        while let Some(row) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let id_str: String = row
                .get(0)
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            let id = InstrumentId::parse_canonical(&id_str)?;
            let tick_str: String = row
                .get(2)
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            let lot_str: String = row
                .get(3)
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            out.push(Instrument {
                id,
                name: row
                    .get(1)
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                tick_size: Decimal::from_str(&tick_str).unwrap_or(Decimal::ONE),
                lot_size: Decimal::from_str(&lot_str).unwrap_or(Decimal::ONE),
                timezone: row
                    .get(4)
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                sector: row
                    .get(5)
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                active: row.get::<_, i64>(6).unwrap_or(1) != 0,
            });
        }
        Ok(out)
    }

    pub fn upsert_bars(&self, bars: &[Bar]) -> Result<usize, MarketError> {
        for b in bars {
            b.validate()?;
        }
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let tx = conn
            .transaction()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut count = 0usize;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO bar (instrument_id, interval, open_ts, provider_id, revision, close_ts, open, high, low, close, volume, volume_kind, is_final, received_ts)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                     ON CONFLICT(instrument_id, interval, open_ts, provider_id, revision) DO UPDATE SET
                       close_ts = excluded.close_ts,
                       open = excluded.open,
                       high = excluded.high,
                       low = excluded.low,
                       close = excluded.close,
                       volume = excluded.volume,
                       volume_kind = excluded.volume_kind,
                       is_final = excluded.is_final,
                       received_ts = excluded.received_ts",
                )
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            for b in bars {
                let vk = match b.volume_kind {
                    VolumeKind::ExchangeVolume => "exchange_volume",
                    VolumeKind::TickVolume => "tick_volume",
                    VolumeKind::Unavailable => "unavailable",
                };
                stmt.execute(params![
                    b.instrument_id.canonical_key(),
                    b.interval.as_str(),
                    b.open_ts,
                    b.provider_id,
                    b.revision as i64,
                    b.close_ts,
                    b.open.to_string(),
                    b.high.to_string(),
                    b.low.to_string(),
                    b.close.to_string(),
                    b.volume.to_string(),
                    vk,
                    if b.is_final { 1 } else { 0 },
                    b.received_ts
                ])
                .map_err(|e| MarketError::Internal(e.to_string()))?;
                count += 1;
            }
        }
        tx.commit()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(count)
    }

    /// Point-in-time as-of bar query: returns latest eligible revision where `received_ts <= as_of_ts`
    /// (or all bars if `as_of_ts` is None).
    pub fn query_bars(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        as_of_ts: Option<i64>,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let key = instrument_id.canonical_key();
        let iv = interval.as_str();
        let max_ts = as_of_ts.unwrap_or(i64::MAX);
        let lim = limit.clamp(1, 20_000) as i64;
        let mut stmt = conn
            .prepare(
                "SELECT b.open_ts, b.provider_id, b.revision, b.close_ts, b.open, b.high, b.low, b.close, b.volume, b.volume_kind, b.is_final, b.received_ts
                 FROM bar b
                 INNER JOIN (
                    SELECT open_ts, MAX(revision) AS max_rev
                    FROM bar
                    WHERE instrument_id = ?1 AND interval = ?2 AND received_ts <= ?3
                    GROUP BY open_ts
                 ) latest ON b.open_ts = latest.open_ts AND b.revision = latest.max_rev
                 WHERE b.instrument_id = ?1 AND b.interval = ?2 AND b.received_ts <= ?3
                 GROUP BY b.open_ts
                 ORDER BY b.open_ts DESC
                 LIMIT ?4",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![key, iv, max_ts, lim])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut bars = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let vk_str: String = r.get(9).unwrap_or_else(|_| "exchange_volume".into());
            let volume_kind = match vk_str.as_str() {
                "tick_volume" => VolumeKind::TickVolume,
                "unavailable" => VolumeKind::Unavailable,
                _ => VolumeKind::ExchangeVolume,
            };
            bars.push(Bar {
                instrument_id: instrument_id.clone(),
                interval,
                open_ts: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                provider_id: r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?,
                revision: r.get::<_, i64>(2).unwrap_or(1) as u32,
                close_ts: r.get(3).map_err(|e| MarketError::Internal(e.to_string()))?,
                open: Decimal::from_str(&r.get::<_, String>(4).unwrap_or_default())
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                high: Decimal::from_str(&r.get::<_, String>(5).unwrap_or_default())
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                low: Decimal::from_str(&r.get::<_, String>(6).unwrap_or_default())
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                close: Decimal::from_str(&r.get::<_, String>(7).unwrap_or_default())
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                volume: Decimal::from_str(&r.get::<_, String>(8).unwrap_or_default())
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
                volume_kind,
                is_final: r.get::<_, i64>(10).unwrap_or(1) != 0,
                received_ts: r
                    .get(11)
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
            });
        }
        bars.reverse();
        Ok(bars)
    }

    pub fn save_drawing(&self, d: &Drawing) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let anchors_json =
            serde_json::to_string(&d.anchors).map_err(|e| MarketError::Internal(e.to_string()))?;
        let style_json = serde_json::to_string(&d.style_json)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        conn.execute(
            "INSERT INTO drawing (id, instrument_id, interval, workspace_id, drawing_type, anchors_json, style_json, note, locked, hidden, z_order, revision, updated_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT(id) DO UPDATE SET
               anchors_json = excluded.anchors_json,
               style_json = excluded.style_json,
               note = excluded.note,
               locked = excluded.locked,
               hidden = excluded.hidden,
               z_order = excluded.z_order,
               revision = excluded.revision,
               updated_ts = excluded.updated_ts",
            params![
                d.id,
                d.instrument_id.canonical_key(),
                d.interval.as_str(),
                d.workspace_id,
                d.drawing_type,
                anchors_json,
                style_json,
                d.note,
                if d.locked { 1 } else { 0 },
                if d.hidden { 1 } else { 0 },
                d.z_order,
                d.revision as i64,
                d.updated_ts
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_drawings(
        &self,
        instrument_id: &InstrumentId,
        interval: Option<Interval>,
    ) -> Result<Vec<Drawing>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let key = instrument_id.canonical_key();
        let sql = if interval.is_some() {
            "SELECT id, interval, workspace_id, drawing_type, anchors_json, style_json, note, locked, hidden, z_order, revision, updated_ts
             FROM drawing WHERE instrument_id = ?1 AND interval = ?2 ORDER BY z_order ASC, updated_ts ASC"
        } else {
            "SELECT id, interval, workspace_id, drawing_type, anchors_json, style_json, note, locked, hidden, z_order, revision, updated_ts
             FROM drawing WHERE instrument_id = ?1 ORDER BY z_order ASC, updated_ts ASC"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = if let Some(iv) = interval {
            stmt.query(params![key, iv.as_str()])
        } else {
            stmt.query(params![key])
        }
        .map_err(|e| MarketError::Internal(e.to_string()))?;

        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let iv_str: String = r.get(1).unwrap_or_else(|_| "1d".into());
            let parsed_iv = parse_interval(&iv_str)?;
            let anchors: Vec<DrawingAnchor> =
                serde_json::from_str(&r.get::<_, String>(4).unwrap_or_default())
                    .map_err(|e| MarketError::Internal(e.to_string()))?;
            let style: serde_json::Value =
                serde_json::from_str(&r.get::<_, String>(5).unwrap_or_else(|_| "{}".into()))
                    .unwrap_or_else(|_| serde_json::json!({}));
            out.push(Drawing {
                id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                instrument_id: instrument_id.clone(),
                interval: parsed_iv,
                workspace_id: r.get(2).map_err(|e| MarketError::Internal(e.to_string()))?,
                drawing_type: r.get(3).map_err(|e| MarketError::Internal(e.to_string()))?,
                anchors,
                style_json: style,
                note: r.get(6).ok(),
                locked: r.get::<_, i64>(7).unwrap_or(0) != 0,
                hidden: r.get::<_, i64>(8).unwrap_or(0) != 0,
                z_order: r.get(9).unwrap_or(0),
                revision: r.get::<_, i64>(10).unwrap_or(1) as u32,
                updated_ts: r.get(11).unwrap_or(0),
            });
        }
        Ok(out)
    }

    pub fn delete_drawing(&self, drawing_id: &str) -> Result<bool, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let n = conn
            .execute("DELETE FROM drawing WHERE id = ?1", params![drawing_id])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(n > 0)
    }

    pub fn upsert_watchlist_item(
        &self,
        watchlist_id: &str,
        instrument_id: &InstrumentId,
        sort_order: i32,
    ) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO watchlist_item (watchlist_id, instrument_id, sort_order)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(watchlist_id, instrument_id) DO UPDATE SET sort_order = excluded.sort_order",
            params![watchlist_id, instrument_id.canonical_key(), sort_order],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_watchlist(&self, watchlist_id: &str) -> Result<Vec<InstrumentId>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT instrument_id FROM watchlist_item WHERE watchlist_id = ?1 ORDER BY sort_order ASC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![watchlist_id])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let key: String = r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?;
            out.push(InstrumentId::parse_canonical(&key)?);
        }
        Ok(out)
    }

    pub fn insert_corporate_action(&self, ca: &CorporateAction) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT OR REPLACE INTO corporate_action (id, instrument_id, action_type, effective_ts, available_ts, ratio, cash_amount, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                ca.id,
                ca.instrument_id.canonical_key(),
                ca.action_type,
                ca.effective_ts,
                ca.available_ts,
                ca.ratio.to_string(),
                ca.cash_amount.to_string(),
                ca.source
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn query_corporate_actions(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<Vec<CorporateAction>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, action_type, effective_ts, available_ts, ratio, cash_amount, source
                 FROM corporate_action
                 WHERE instrument_id = ?1
                 ORDER BY effective_ts DESC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![instrument_id.canonical_key()])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            out.push(CorporateAction {
                id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                instrument_id: instrument_id.clone(),
                action_type: r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?,
                effective_ts: r.get(2).map_err(|e| MarketError::Internal(e.to_string()))?,
                available_ts: r.get(3).map_err(|e| MarketError::Internal(e.to_string()))?,
                ratio: Decimal::from_str(&r.get::<_, String>(4).unwrap_or_else(|_| "1".into()))
                    .unwrap_or(Decimal::ONE),
                cash_amount: Decimal::from_str(
                    &r.get::<_, String>(5).unwrap_or_else(|_| "0".into()),
                )
                .unwrap_or(Decimal::ZERO),
                source: r.get(6).map_err(|e| MarketError::Internal(e.to_string()))?,
            });
        }
        Ok(out)
    }

    pub fn upsert_index_membership(&self, m: &IndexMembership) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT OR REPLACE INTO index_membership (index_id, instrument_id, valid_from, valid_to, available_ts, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                m.index_id,
                m.instrument_id.canonical_key(),
                m.valid_from,
                m.valid_to,
                m.available_ts,
                m.source
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn query_index_constituents_as_of(
        &self,
        index_id: &str,
        as_of_ts: i64,
    ) -> Result<Vec<InstrumentId>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT instrument_id FROM index_membership
                 WHERE index_id = ?1 AND available_ts <= ?2 AND valid_from <= ?2
                   AND (valid_to IS NULL OR valid_to > ?2)
                 ORDER BY instrument_id ASC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![index_id, as_of_ts])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let key: String = r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?;
            out.push(InstrumentId::parse_canonical(&key)?);
        }
        Ok(out)
    }

    pub fn upsert_filing_and_facts(
        &self,
        filing: &Filing,
        facts: &[FinancialFact],
    ) -> Result<(), MarketError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let tx = conn
            .transaction()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        tx.execute(
            "INSERT OR REPLACE INTO filing (id, instrument_id, period_end, published_ts, received_ts, revision, currency, source_url, content_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                filing.id,
                filing.instrument_id.canonical_key(),
                filing.period_end,
                filing.published_ts,
                filing.received_ts,
                filing.revision as i64,
                filing.currency,
                filing.source_url,
                filing.content_hash
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        for f in facts {
            tx.execute(
                "INSERT OR REPLACE INTO fact (filing_id, concept, dimension, period_start, period_end, value, unit, scale, page, confidence)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    f.filing_id,
                    f.concept,
                    f.dimension,
                    f.period_start,
                    f.period_end,
                    f.value.map(|v| v.to_string()),
                    f.unit,
                    f.scale,
                    f.page.map(|p| p as i64),
                    f.confidence
                ],
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn query_filings_as_of(
        &self,
        instrument_id: &InstrumentId,
        as_of_ts: i64,
    ) -> Result<Vec<(Filing, Vec<FinancialFact>)>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut f_stmt = conn
            .prepare(
                "SELECT id, period_end, published_ts, received_ts, revision, currency, source_url, content_hash
                 FROM filing
                 WHERE instrument_id = ?1 AND published_ts <= ?2
                 ORDER BY published_ts DESC, revision DESC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut f_rows = f_stmt
            .query(params![instrument_id.canonical_key(), as_of_ts])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut filings = Vec::new();
        while let Some(r) = f_rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            filings.push(Filing {
                id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                instrument_id: instrument_id.clone(),
                period_end: r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?,
                published_ts: r.get(2).map_err(|e| MarketError::Internal(e.to_string()))?,
                received_ts: r.get(3).map_err(|e| MarketError::Internal(e.to_string()))?,
                revision: r.get::<_, i64>(4).unwrap_or(1) as u32,
                currency: r.get(5).map_err(|e| MarketError::Internal(e.to_string()))?,
                source_url: r.get(6).map_err(|e| MarketError::Internal(e.to_string()))?,
                content_hash: r.get(7).map_err(|e| MarketError::Internal(e.to_string()))?,
            });
        }
        let mut results = Vec::with_capacity(filings.len());
        let mut fact_stmt = conn
            .prepare(
                "SELECT concept, dimension, period_start, period_end, value, unit, scale, page, confidence
                 FROM fact WHERE filing_id = ?1",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        for fl in filings {
            let mut fact_rows = fact_stmt
                .query(params![fl.id])
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            let mut facts = Vec::new();
            while let Some(fr) = fact_rows
                .next()
                .map_err(|e| MarketError::Internal(e.to_string()))?
            {
                let val_opt: Option<String> = fr.get(4).ok().flatten();
                facts.push(FinancialFact {
                    filing_id: fl.id.clone(),
                    concept: fr
                        .get(0)
                        .map_err(|e| MarketError::Internal(e.to_string()))?,
                    dimension: fr
                        .get(1)
                        .map_err(|e| MarketError::Internal(e.to_string()))?,
                    period_start: fr
                        .get(2)
                        .map_err(|e| MarketError::Internal(e.to_string()))?,
                    period_end: fr
                        .get(3)
                        .map_err(|e| MarketError::Internal(e.to_string()))?,
                    value: val_opt.and_then(|s| Decimal::from_str(&s).ok()),
                    unit: fr
                        .get(5)
                        .map_err(|e| MarketError::Internal(e.to_string()))?,
                    scale: fr.get(6).unwrap_or(1),
                    page: fr.get::<_, Option<i64>>(7).ok().flatten().map(|p| p as u32),
                    confidence: fr.get(8).unwrap_or(1.0),
                });
            }
            results.push((fl, facts));
        }
        Ok(results)
    }

    pub fn upsert_broker_flows(&self, rows: &[BrokerFlowRecord]) -> Result<usize, MarketError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let tx = conn
            .transaction()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut count = 0usize;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT OR REPLACE INTO broker_flow
                     (instrument_id, provider_id, session_date, broker_code, segment, investor_type, revision, buy_volume, sell_volume, buy_value, sell_value, avg_buy_price, avg_sell_price, available_ts)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                )
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            for b in rows {
                let it = match b.investor_type {
                    InvestorType::Foreign => "foreign",
                    InvestorType::Domestic => "domestic",
                    InvestorType::Unknown => "unknown",
                };
                stmt.execute(params![
                    b.instrument_id.canonical_key(),
                    b.provider_id,
                    b.session_date,
                    b.broker_code,
                    b.segment,
                    it,
                    b.revision as i64,
                    b.buy_volume.to_string(),
                    b.sell_volume.to_string(),
                    b.buy_value.to_string(),
                    b.sell_value.to_string(),
                    b.avg_buy_price.map(|v| v.to_string()),
                    b.avg_sell_price.map(|v| v.to_string()),
                    b.available_ts
                ])
                .map_err(|e| MarketError::Internal(e.to_string()))?;
                count += 1;
            }
        }
        tx.commit()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(count)
    }

    pub fn query_broker_flows_as_of(
        &self,
        instrument_id: &InstrumentId,
        as_of_ts: i64,
    ) -> Result<Vec<BrokerFlowRecord>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT provider_id, session_date, broker_code, segment, investor_type, revision, buy_volume, sell_volume, buy_value, sell_value, avg_buy_price, avg_sell_price, available_ts
                 FROM broker_flow
                 WHERE instrument_id = ?1 AND available_ts <= ?2
                 ORDER BY session_date DESC, broker_code ASC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![instrument_id.canonical_key(), as_of_ts])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let it = match r.get::<_, String>(4).unwrap_or_default().as_str() {
                "foreign" => InvestorType::Foreign,
                "domestic" => InvestorType::Domestic,
                _ => InvestorType::Unknown,
            };
            out.push(BrokerFlowRecord {
                instrument_id: instrument_id.clone(),
                provider_id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                session_date: r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?,
                broker_code: r.get(2).map_err(|e| MarketError::Internal(e.to_string()))?,
                segment: r.get(3).map_err(|e| MarketError::Internal(e.to_string()))?,
                investor_type: it,
                revision: r.get::<_, i64>(5).unwrap_or(1) as u32,
                buy_volume: Decimal::from_str(&r.get::<_, String>(6).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                sell_volume: Decimal::from_str(&r.get::<_, String>(7).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                buy_value: Decimal::from_str(&r.get::<_, String>(8).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                sell_value: Decimal::from_str(&r.get::<_, String>(9).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                avg_buy_price: r
                    .get::<_, Option<String>>(10)
                    .ok()
                    .flatten()
                    .and_then(|s| Decimal::from_str(&s).ok()),
                avg_sell_price: r
                    .get::<_, Option<String>>(11)
                    .ok()
                    .flatten()
                    .and_then(|s| Decimal::from_str(&s).ok()),
                available_ts: r.get(12).unwrap_or(0),
            });
        }
        Ok(out)
    }

    pub fn save_orderbook_snapshot(
        &self,
        session_id: &str,
        snap: &OrderBookSnapshot,
    ) -> Result<usize, MarketError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let tx = conn
            .transaction()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut count = 0usize;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT OR REPLACE INTO orderbook_event
                     (venue, instrument_id, sequence, session_id, side, price, quantity, event_ts, received_ts, is_snapshot)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1)",
                )
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            let key = snap.instrument_id.canonical_key();
            for lvl in snap.bids.iter().take(25) {
                stmt.execute(params![
                    snap.provider_id,
                    key,
                    snap.sequence as i64,
                    session_id,
                    "bid",
                    lvl.price.to_string(),
                    lvl.quantity.to_string(),
                    snap.event_ts,
                    snap.received_ts
                ])
                .map_err(|e| MarketError::Internal(e.to_string()))?;
                count += 1;
            }
            for lvl in snap.asks.iter().take(25) {
                stmt.execute(params![
                    snap.provider_id,
                    key,
                    snap.sequence as i64,
                    session_id,
                    "ask",
                    lvl.price.to_string(),
                    lvl.quantity.to_string(),
                    snap.event_ts,
                    snap.received_ts
                ])
                .map_err(|e| MarketError::Internal(e.to_string()))?;
                count += 1;
            }
        }
        tx.commit()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(count)
    }

    pub fn count_orderbook_events(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<usize, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let cnt: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM orderbook_event WHERE instrument_id = ?1",
                params![instrument_id.canonical_key()],
                |r| r.get(0),
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(cnt.max(0) as usize)
    }

    pub fn upsert_document_and_sentiment(
        &self,
        doc: &NewsDocument,
        sent: Option<&SentimentRecord>,
    ) -> Result<(), MarketError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let tx = conn
            .transaction()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let tags_json = serde_json::to_string(&doc.instrument_tags).unwrap_or_else(|_| "[]".into());
        tx.execute(
            "INSERT OR REPLACE INTO document (id, title, source_name, source_url, published_ts, received_ts, content_hash, summary_text, language, rights, instrument_tags_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                doc.id,
                doc.title,
                doc.source_name,
                doc.source_url,
                doc.published_ts,
                doc.received_ts,
                doc.content_hash,
                doc.summary_text,
                doc.language,
                doc.rights,
                tags_json
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        if let Some(s) = sent {
            let spans = serde_json::to_string(&s.evidence_spans).unwrap_or_else(|_| "[]".into());
            tx.execute(
                "INSERT OR REPLACE INTO sentiment (document_id, model_version, score, uncertainty, language, evidence_spans_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    s.document_id,
                    s.model_version,
                    s.score,
                    s.uncertainty,
                    s.language,
                    spans
                ],
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_documents_with_sentiment(
        &self,
        instrument_key: Option<&str>,
        limit: usize,
    ) -> Result<Vec<StoredNewsSentiment>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let lim = limit.clamp(1, 100) as i64;
        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<StoredNewsSentiment> {
            let tags_raw: String = r.get(10)?;
            let instrument_tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
            let doc_id: String = r.get(0)?;
            let doc = NewsDocument {
                id: doc_id.clone(),
                title: r.get(1)?,
                source_name: r.get(2)?,
                source_url: r.get(3)?,
                published_ts: r.get(4)?,
                received_ts: r.get(5)?,
                content_hash: r.get(6)?,
                summary_text: r.get(7)?,
                language: r.get(8)?,
                rights: r.get(9)?,
                instrument_tags,
            };
            let sent_model: Option<String> = r.get(11)?;
            let sentiment = match sent_model {
                Some(model_version) => {
                    let spans_raw: String = r
                        .get::<_, Option<String>>(15)?
                        .unwrap_or_else(|| "[]".into());
                    let evidence_spans: Vec<String> =
                        serde_json::from_str(&spans_raw).unwrap_or_default();
                    Some(SentimentRecord {
                        document_id: doc_id,
                        model_version,
                        score: r.get::<_, Option<f64>>(12)?.unwrap_or(0.0),
                        uncertainty: r.get::<_, Option<f64>>(13)?.unwrap_or(1.0),
                        language: r
                            .get::<_, Option<String>>(14)?
                            .unwrap_or_else(|| doc.language.clone()),
                        evidence_spans,
                    })
                }
                None => None,
            };
            Ok(StoredNewsSentiment {
                document: doc,
                sentiment,
            })
        };
        let mut out = Vec::new();
        if let Some(key) = instrument_key {
            let mut stmt = conn
                .prepare(
                    "SELECT d.id, d.title, d.source_name, d.source_url, d.published_ts, d.received_ts,
                            d.content_hash, d.summary_text, d.language, d.rights, d.instrument_tags_json,
                            s.model_version, s.score, s.uncertainty, s.language, s.evidence_spans_json
                     FROM document d
                     LEFT JOIN sentiment s ON s.document_id = d.id
                     WHERE d.instrument_tags_json LIKE ?1
                     ORDER BY d.published_ts DESC, d.received_ts DESC
                     LIMIT ?2",
                )
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            let pattern = format!("%\"{key}\"%");
            let rows = stmt
                .query_map(params![pattern, lim], map_row)
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            for row in rows {
                out.push(row.map_err(|e| MarketError::Internal(e.to_string()))?);
            }
        } else {
            let mut stmt = conn
                .prepare(
                    "SELECT d.id, d.title, d.source_name, d.source_url, d.published_ts, d.received_ts,
                            d.content_hash, d.summary_text, d.language, d.rights, d.instrument_tags_json,
                            s.model_version, s.score, s.uncertainty, s.language, s.evidence_spans_json
                     FROM document d
                     LEFT JOIN sentiment s ON s.document_id = d.id
                     ORDER BY d.published_ts DESC, d.received_ts DESC
                     LIMIT ?1",
                )
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            let rows = stmt
                .query_map(params![lim], map_row)
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            for row in rows {
                out.push(row.map_err(|e| MarketError::Internal(e.to_string()))?);
            }
        }
        Ok(out)
    }

    pub fn index_evidence(
        &self,
        evidence_id: &str,
        source: &str,
        available_ts: i64,
        instrument_id: &str,
        title: &str,
        body: &str,
    ) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "DELETE FROM evidence_fts WHERE evidence_id = ?1",
            params![evidence_id],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        conn.execute(
            "INSERT INTO evidence_fts (evidence_id, source, available_ts, instrument_id, title, body)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![evidence_id, source, available_ts, instrument_id, title, body],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn search_evidence(
        &self,
        query: &str,
        instrument_id: Option<&str>,
        as_of_ts: i64,
        limit: usize,
    ) -> Result<Vec<EvidenceItem>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let sanitized: String = query
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == ' ' {
                    c
                } else {
                    ' '
                }
            })
            .collect();
        let trimmed = sanitized
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" OR ");
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let lim = limit.clamp(1, 50) as i64;
        let sql = if instrument_id.is_some() {
            "SELECT evidence_id, source, CAST(available_ts AS INTEGER), title, body
             FROM evidence_fts
             WHERE evidence_fts MATCH ?1 AND CAST(available_ts AS INTEGER) <= ?2 AND instrument_id = ?3
             ORDER BY bm25(evidence_fts) ASC
             LIMIT ?4"
        } else {
            "SELECT evidence_id, source, CAST(available_ts AS INTEGER), title, body
             FROM evidence_fts
             WHERE evidence_fts MATCH ?1 AND CAST(available_ts AS INTEGER) <= ?2
             ORDER BY bm25(evidence_fts) ASC
             LIMIT ?3"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = if let Some(iid) = instrument_id {
            stmt.query(params![trimmed, as_of_ts, iid, lim])
        } else {
            stmt.query(params![trimmed, as_of_ts, lim])
        }
        .map_err(|e| MarketError::Internal(e.to_string()))?;

        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let title: String = r.get(3).unwrap_or_default();
            let body: String = r.get(4).unwrap_or_default();
            out.push(EvidenceItem {
                evidence_id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                source: r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?,
                available_ts: r.get(2).unwrap_or(0),
                snippet: format!("{title}: {body}"),
                numeric_facts: BTreeMap::new(),
            });
        }
        Ok(out)
    }

    pub fn save_signal(&self, sig: &Signal) -> Result<(), MarketError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let tx = conn
            .transaction()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let dir = match sig.direction {
            SignalDirection::Buy => "buy",
            SignalDirection::Sell => "sell",
            SignalDirection::Hold => "hold",
            SignalDirection::Abstain => "abstain",
        };
        tx.execute(
            "INSERT OR IGNORE INTO signal (id, instrument_id, strategy_version, as_of, horizon, direction, score, confidence_type, confidence_value, invalidation_price, freshness, reason, inputs_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                sig.id,
                sig.instrument_id.canonical_key(),
                sig.strategy_version,
                sig.as_of,
                sig.horizon,
                dir,
                sig.score,
                sig.confidence_type,
                sig.confidence_value,
                sig.invalidation_price.map(|d| d.to_string()),
                sig.freshness,
                sig.reason,
                sig.inputs_hash
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        for ev in &sig.evidence {
            tx.execute(
                "INSERT OR IGNORE INTO signal_evidence (signal_id, evidence_id, source, available_ts, contribution, explanation)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    sig.id,
                    ev.evidence_id,
                    ev.source,
                    ev.available_ts,
                    ev.contribution,
                    ev.explanation
                ],
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        }
        tx.commit()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn save_paper_execution(
        &self,
        order: &PaperOrder,
        fill: Option<&PaperFill>,
        entries: &[LedgerEntry],
    ) -> Result<(), MarketError> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let tx = conn
            .transaction()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let side = match order.side {
            OrderSide::Buy => "buy",
            OrderSide::Sell => "sell",
        };
        let status = match order.status {
            PaperOrderStatus::Pending => "pending",
            PaperOrderStatus::Filled => "filled",
            PaperOrderStatus::Rejected => "rejected",
            PaperOrderStatus::Cancelled => "cancelled",
        };
        tx.execute(
            "INSERT INTO paper_order (id, account_id, idempotency_key, instrument_id, side, qty, limit_price, status, rejection_reason, created_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                order.id,
                order.account_id,
                order.idempotency_key,
                order.instrument_id.canonical_key(),
                side,
                order.qty.to_string(),
                order.limit_price.map(|p| p.to_string()),
                status,
                order.rejection_reason,
                order.created_ts
            ],
        )
        .map_err(|e| MarketError::Internal(format!("paper_order failed (idempotency?): {e}")))?;

        if let Some(f) = fill {
            let f_side = match f.side {
                OrderSide::Buy => "buy",
                OrderSide::Sell => "sell",
            };
            tx.execute(
                "INSERT INTO paper_fill (id, order_id, run_id, instrument_id, side, qty, price, fees, slippage, timestamp)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    f.id,
                    f.order_id,
                    f.run_id,
                    f.instrument_id.canonical_key(),
                    f_side,
                    f.qty.to_string(),
                    f.price.to_string(),
                    f.fees.to_string(),
                    f.slippage.to_string(),
                    f.timestamp
                ],
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        }
        for e in entries {
            tx.execute(
                "INSERT INTO ledger_entry (id, account_id, transaction_id, currency, amount, kind, ts)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    e.id,
                    e.account_id,
                    e.transaction_id,
                    e.currency,
                    e.amount.to_string(),
                    e.kind,
                    e.ts
                ],
            )
            .map_err(|err| MarketError::Internal(err.to_string()))?;
        }
        tx.commit()
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_paper_orders(&self, account_id: &str) -> Result<Vec<PaperOrder>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, idempotency_key, instrument_id, side, qty, limit_price, status, rejection_reason, created_ts
                 FROM paper_order WHERE account_id = ?1 ORDER BY created_ts DESC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![account_id])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let iid = InstrumentId::parse_canonical(
                &r.get::<_, String>(2)
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
            )?;
            let side = if r.get::<_, String>(3).unwrap_or_default() == "sell" {
                OrderSide::Sell
            } else {
                OrderSide::Buy
            };
            let status = match r.get::<_, String>(6).unwrap_or_default().as_str() {
                "filled" => PaperOrderStatus::Filled,
                "rejected" => PaperOrderStatus::Rejected,
                "cancelled" => PaperOrderStatus::Cancelled,
                _ => PaperOrderStatus::Pending,
            };
            out.push(PaperOrder {
                id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                account_id: account_id.to_string(),
                idempotency_key: r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?,
                instrument_id: iid,
                side,
                qty: Decimal::from_str(&r.get::<_, String>(4).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                limit_price: r
                    .get::<_, Option<String>>(5)
                    .ok()
                    .flatten()
                    .and_then(|s| Decimal::from_str(&s).ok()),
                status,
                rejection_reason: r.get(7).ok().flatten(),
                created_ts: r.get(8).unwrap_or(0),
                simulated: true,
            });
        }
        Ok(out)
    }

    pub fn list_paper_fills(&self) -> Result<Vec<PaperFill>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, order_id, run_id, instrument_id, side, qty, price, fees, slippage, timestamp
                 FROM paper_fill ORDER BY timestamp DESC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query([])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let iid = InstrumentId::parse_canonical(
                &r.get::<_, String>(3)
                    .map_err(|e| MarketError::Internal(e.to_string()))?,
            )?;
            let side = if r.get::<_, String>(4).unwrap_or_default() == "sell" {
                OrderSide::Sell
            } else {
                OrderSide::Buy
            };
            out.push(PaperFill {
                id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                order_id: r.get(1).ok().flatten(),
                run_id: r.get(2).ok().flatten(),
                instrument_id: iid,
                side,
                qty: Decimal::from_str(&r.get::<_, String>(5).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                price: Decimal::from_str(&r.get::<_, String>(6).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                fees: Decimal::from_str(&r.get::<_, String>(7).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                slippage: Decimal::from_str(&r.get::<_, String>(8).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                timestamp: r.get(9).unwrap_or(0),
                simulated: true,
            });
        }
        Ok(out)
    }

    pub fn list_ledger_entries(&self, account_id: &str) -> Result<Vec<LedgerEntry>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, transaction_id, currency, amount, kind, ts
                 FROM ledger_entry WHERE account_id = ?1 ORDER BY ts ASC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![account_id])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            out.push(LedgerEntry {
                id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                account_id: account_id.to_string(),
                transaction_id: r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?,
                currency: r.get(2).map_err(|e| MarketError::Internal(e.to_string()))?,
                amount: Decimal::from_str(&r.get::<_, String>(3).unwrap_or_default())
                    .unwrap_or(Decimal::ZERO),
                kind: r.get(4).map_err(|e| MarketError::Internal(e.to_string()))?,
                ts: r.get(5).unwrap_or(0),
            });
        }
        Ok(out)
    }

    pub fn record_audit(
        &self,
        correlation_id: &str,
        event_type: &str,
        payload_json: &str,
    ) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO audit_event (event_id, correlation_id, event_type, schema_version, payload_hash, ts)
             VALUES (?1, ?2, ?3, 1, ?4, ?5)",
            params![
                uuid::Uuid::new_v4().to_string(),
                correlation_id,
                event_type,
                sha256_hex(payload_json.as_bytes()),
                chrono::Utc::now().timestamp_millis()
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn backup_to(&self, dest_path: impl AsRef<Path>) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut dst = Connection::open(dest_path.as_ref())
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let backup = rusqlite::backup::Backup::new(&conn, &mut dst)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        backup
            .run_to_completion(128, std::time::Duration::from_millis(5), None)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    /// Exports non-secret workspace state encrypted with AES-256-GCM + PBKDF2-HMAC-SHA256.
    pub fn export_encrypted_bundle(
        &self,
        passphrase: &str,
    ) -> Result<EncryptedExportEnvelope, MarketError> {
        if passphrase.len() < 8 {
            return Err(MarketError::InvalidInput(
                "Passphrase must be at least 8 characters".into(),
            ));
        }
        let instruments = self.list_instruments(None)?;
        let default_wl = self.list_watchlist("default")?;
        let mut drawings = Vec::new();
        for inst in &instruments {
            drawings.extend(self.list_drawings(&inst.id, None)?);
        }
        let paper_orders = self.list_paper_orders("default")?;
        let paper_fills = self.list_paper_fills()?;
        let ledger_entries = self.list_ledger_entries("default")?;

        let mut bundle = ExportBundle {
            schema_version: 1,
            exported_ts: chrono::Utc::now().timestamp_millis(),
            instruments,
            watchlists: vec![(
                "default".into(),
                default_wl.into_iter().map(|i| i.canonical_key()).collect(),
            )],
            drawings,
            paper_orders,
            paper_fills,
            ledger_entries,
            bundle_sha256: String::new(),
        };
        let unsigned_json =
            serde_json::to_vec(&bundle).map_err(|e| MarketError::Internal(e.to_string()))?;
        bundle.bundle_sha256 = sha256_hex(&unsigned_json);
        let plaintext =
            serde_json::to_vec(&bundle).map_err(|e| MarketError::Internal(e.to_string()))?;

        let mut salt = [0u8; 16];
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut salt);
        rand::thread_rng().fill_bytes(&mut nonce_bytes);

        let iterations = 100_000u32;
        let mut key = [0u8; 32];
        pbkdf2::<Hmac<Sha256>>(passphrase.as_bytes(), &salt, iterations, &mut key)
            .map_err(|e| MarketError::Internal(format!("PBKDF2 error: {e}")))?;
        let cipher =
            Aes256Gcm::new_from_slice(&key).map_err(|e| MarketError::Internal(e.to_string()))?;
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce_bytes), plaintext.as_ref())
            .map_err(|e| MarketError::Internal(format!("Encryption failed: {e}")))?;

        Ok(EncryptedExportEnvelope {
            format: "market-plus-encrypted-bundle-v1".into(),
            kdf: "pbkdf2-hmac-sha256".into(),
            iterations,
            salt_hex: hex::encode(salt),
            nonce_hex: hex::encode(nonce_bytes),
            ciphertext_hex: hex::encode(ciphertext),
        })
    }

    pub fn import_encrypted_bundle(
        &self,
        envelope: &EncryptedExportEnvelope,
        passphrase: &str,
    ) -> Result<usize, MarketError> {
        let salt = hex::decode(&envelope.salt_hex)
            .map_err(|e| MarketError::InvalidInput(format!("Bad salt hex: {e}")))?;
        let nonce_bytes = hex::decode(&envelope.nonce_hex)
            .map_err(|e| MarketError::InvalidInput(format!("Bad nonce hex: {e}")))?;
        let ciphertext = hex::decode(&envelope.ciphertext_hex)
            .map_err(|e| MarketError::InvalidInput(format!("Bad ciphertext hex: {e}")))?;

        let mut key = [0u8; 32];
        pbkdf2::<Hmac<Sha256>>(passphrase.as_bytes(), &salt, envelope.iterations, &mut key)
            .map_err(|e| MarketError::Internal(format!("PBKDF2 error: {e}")))?;
        let cipher =
            Aes256Gcm::new_from_slice(&key).map_err(|e| MarketError::Internal(e.to_string()))?;
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_ref())
            .map_err(|_| {
                MarketError::Unauthorized(
                    "Decryption failed: wrong passphrase or tampered bundle".into(),
                )
            })?;
        let bundle: ExportBundle = serde_json::from_slice(&plaintext)
            .map_err(|e| MarketError::InvalidInput(format!("Malformed bundle JSON: {e}")))?;

        let mut imported = 0usize;
        for inst in &bundle.instruments {
            self.upsert_instrument(inst)?;
            imported += 1;
        }
        for (wl_id, items) in &bundle.watchlists {
            for (idx, k) in items.iter().enumerate() {
                if let Ok(iid) = InstrumentId::parse_canonical(k) {
                    self.upsert_watchlist_item(wl_id, &iid, idx as i32)?;
                }
            }
        }
        for d in &bundle.drawings {
            self.save_drawing(d)?;
            imported += 1;
        }
        Ok(imported)
    }

    pub fn upsert_alert_rule(&self, rule: &AlertRule) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO alert_rule (id, instrument_id, condition_type, threshold, active, last_triggered_ts, created_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               condition_type = excluded.condition_type,
               threshold = excluded.threshold,
               active = excluded.active,
               last_triggered_ts = excluded.last_triggered_ts",
            params![
                rule.id,
                rule.instrument_id.canonical_key(),
                rule.condition_type,
                rule.threshold.to_string(),
                if rule.active { 1 } else { 0 },
                rule.last_triggered_ts,
                rule.created_ts
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_alert_rules(
        &self,
        instrument_id: Option<&InstrumentId>,
    ) -> Result<Vec<AlertRule>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let sql = if instrument_id.is_some() {
            "SELECT id, instrument_id, condition_type, threshold, active, last_triggered_ts, created_ts
             FROM alert_rule WHERE instrument_id = ?1 ORDER BY created_ts DESC"
        } else {
            "SELECT id, instrument_id, condition_type, threshold, active, last_triggered_ts, created_ts
             FROM alert_rule ORDER BY created_ts DESC"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = if let Some(iid) = instrument_id {
            stmt.query(params![iid.canonical_key()])
        } else {
            stmt.query([])
        }
        .map_err(|e| MarketError::Internal(e.to_string()))?;

        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let iid_str: String = r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?;
            let thr_str: String = r.get(3).map_err(|e| MarketError::Internal(e.to_string()))?;
            out.push(AlertRule {
                id: r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?,
                instrument_id: InstrumentId::parse_canonical(&iid_str)?,
                condition_type: r.get(2).map_err(|e| MarketError::Internal(e.to_string()))?,
                threshold: thr_str.parse::<f64>().unwrap_or(0.0),
                active: r.get::<_, i64>(4).unwrap_or(1) != 0,
                last_triggered_ts: r.get(5).ok().flatten(),
                created_ts: r.get(6).unwrap_or(0),
            });
        }
        Ok(out)
    }

    pub fn mark_alert_triggered(
        &self,
        rule_id: &str,
        triggered_ts: i64,
    ) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "UPDATE alert_rule SET last_triggered_ts = ?2 WHERE id = ?1",
            params![rule_id, triggered_ts],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn delete_alert_rule(&self, rule_id: &str) -> Result<bool, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let affected = conn
            .execute("DELETE FROM alert_rule WHERE id = ?1", params![rule_id])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(affected > 0)
    }

    /// Reads raw connection for signal immutability verification tests.
    pub fn attempt_signal_mutation_for_test(&self, signal_id: &str) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "UPDATE signal SET score = 99 WHERE id = ?1",
            params![signal_id],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn log_recommendation(&self, rec: &RecommendationEntry) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT OR IGNORE INTO recommendation_log
             (id, signal_id, instrument_id, interval, provider_id, venue, rule_version, direction, score, entry_low, entry_high, stop_loss, tp1, tp2, horizon, issued_as_of_ts, retrieved_ts, freshness_state, rationale)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
            params![
                rec.id,
                rec.signal_id,
                rec.instrument_id.canonical_key(),
                rec.interval.as_str(),
                rec.provider_id,
                rec.venue,
                rec.rule_version,
                rec.direction,
                rec.score,
                rec.entry_low,
                rec.entry_high,
                rec.stop_loss,
                rec.tp1,
                rec.tp2,
                rec.horizon,
                rec.issued_as_of_ts,
                rec.retrieved_ts,
                rec.freshness_state,
                rec.rationale
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_recommendations(
        &self,
        instrument_id: Option<&InstrumentId>,
        limit: usize,
    ) -> Result<Vec<RecommendationWithEval>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let base_sql = "SELECT l.id, l.signal_id, l.instrument_id, l.interval, l.provider_id, l.venue, l.rule_version, l.direction, l.score, l.entry_low, l.entry_high, l.stop_loss, l.tp1, l.tp2, l.horizon, l.issued_as_of_ts, l.retrieved_ts, l.freshness_state, l.rationale,
                               e.status, e.same_candle_ambiguous, e.realized_r, e.evaluated_price, e.evaluated_bar_ts, e.evaluated_at_ts, e.rule_note
                        FROM recommendation_log l
                        LEFT JOIN recommendation_eval e ON l.id = e.rec_id";
        let sql = if instrument_id.is_some() {
            format!(
                "{base_sql} WHERE l.instrument_id = ?1 ORDER BY l.issued_as_of_ts DESC LIMIT ?2"
            )
        } else {
            format!("{base_sql} ORDER BY l.issued_as_of_ts DESC LIMIT ?1")
        };
        let mut stmt = conn
            .prepare(&sql)
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let lim = limit.clamp(1, 500) as i64;
        let mut rows = if let Some(iid) = instrument_id {
            stmt.query(params![iid.canonical_key(), lim])
        } else {
            stmt.query(params![lim])
        }
        .map_err(|e| MarketError::Internal(e.to_string()))?;

        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let iid_str: String = r.get(2).map_err(|e| MarketError::Internal(e.to_string()))?;
            let iv_str: String = r.get(3).map_err(|e| MarketError::Internal(e.to_string()))?;
            let id: String = r.get(0).map_err(|e| MarketError::Internal(e.to_string()))?;
            let eval_status: Option<String> = r.get(19).ok().flatten();
            let eval = eval_status.map(|status| RecommendationEvalRecord {
                rec_id: id.clone(),
                status,
                same_candle_ambiguous: r.get::<_, Option<i64>>(20).ok().flatten().unwrap_or(0) != 0,
                realized_r: r.get(21).ok().flatten(),
                evaluated_price: r.get(22).ok().flatten(),
                evaluated_bar_ts: r.get(23).ok().flatten(),
                evaluated_at_ts: r.get::<_, Option<i64>>(24).ok().flatten().unwrap_or(0),
                rule_note: r
                    .get::<_, Option<String>>(25)
                    .ok()
                    .flatten()
                    .unwrap_or_default(),
            });
            out.push(RecommendationWithEval {
                entry: RecommendationEntry {
                    id,
                    signal_id: r.get(1).unwrap_or_default(),
                    instrument_id: InstrumentId::parse_canonical(&iid_str)?,
                    interval: parse_interval(&iv_str)?,
                    provider_id: r.get(4).unwrap_or_default(),
                    venue: r.get(5).unwrap_or_default(),
                    rule_version: r.get(6).unwrap_or_default(),
                    direction: r.get(7).unwrap_or_default(),
                    score: r.get(8).unwrap_or(0),
                    entry_low: r.get(9).unwrap_or(0.0),
                    entry_high: r.get(10).unwrap_or(0.0),
                    stop_loss: r.get(11).unwrap_or(0.0),
                    tp1: r.get(12).unwrap_or(0.0),
                    tp2: r.get(13).unwrap_or(0.0),
                    horizon: r.get(14).unwrap_or_default(),
                    issued_as_of_ts: r.get(15).unwrap_or(0),
                    retrieved_ts: r.get(16).unwrap_or(0),
                    freshness_state: r.get(17).unwrap_or_default(),
                    rationale: r.get(18).unwrap_or_default(),
                },
                eval,
            });
        }
        Ok(out)
    }

    pub fn evaluate_recommendation_journal(
        &self,
        max_bars_horizon: usize,
    ) -> Result<JournalTrackRecord, MarketError> {
        let recs = self.list_recommendations(None, 500)?;
        let now = chrono::Utc::now().timestamp_millis();
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut bar_stmt = conn
            .prepare(
                "SELECT open_ts, high, low, close FROM bar
                 WHERE instrument_id = ?1 AND interval = ?2 AND open_ts > ?3 AND is_final = 1
                 ORDER BY open_ts ASC LIMIT ?4",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;

        for row in recs {
            let rec = row.entry;
            let dir_lower = rec.direction.to_lowercase();
            let is_bull = dir_lower == "buy" || dir_lower == "long";
            let is_bear = dir_lower == "sell" || dir_lower == "short";
            if !is_bull && !is_bear {
                conn.execute(
                    "INSERT OR REPLACE INTO recommendation_eval
                     (rec_id, status, same_candle_ambiguous, realized_r, evaluated_price, evaluated_bar_ts, evaluated_at_ts, rule_note)
                     VALUES (?1, 'no_trade', 0, NULL, NULL, NULL, ?2, 'Neutral / Hold / No Trade logged without active directional levels.')",
                    params![rec.id, now],
                )
                .map_err(|e| MarketError::Internal(e.to_string()))?;
                continue;
            }

            let entry_mid = (rec.entry_low + rec.entry_high) / 2.0;
            let risk = (entry_mid - rec.stop_loss).abs().max(1e-9);
            let rr1 = ((rec.tp1 - entry_mid).abs() / risk * 100.0).round() / 100.0;
            let rr2 = ((rec.tp2 - entry_mid).abs() / risk * 100.0).round() / 100.0;

            let mut bars_iter = bar_stmt
                .query(params![
                    rec.instrument_id.canonical_key(),
                    rec.interval.as_str(),
                    rec.issued_as_of_ts,
                    max_bars_horizon.max(1) as i64
                ])
                .map_err(|e| MarketError::Internal(e.to_string()))?;

            let mut bars_seen = 0usize;
            let mut last_close = entry_mid;
            let mut last_ts: Option<i64> = None;
            let mut status = "open".to_string();
            let mut ambiguous = false;
            let mut realized_r: Option<f64> = None;
            let mut eval_px: Option<f64> = None;
            let mut eval_ts: Option<i64> = None;
            let mut note = "Awaiting subsequent closed bars.".to_string();
            let mut tp1_reached_earlier = false;

            while let Some(br) = bars_iter
                .next()
                .map_err(|e| MarketError::Internal(e.to_string()))?
            {
                bars_seen += 1;
                let ts: i64 = br.get(0).unwrap_or(0);
                let hi: f64 = br
                    .get::<_, String>(1)
                    .unwrap_or_default()
                    .parse()
                    .unwrap_or(0.0);
                let lo: f64 = br
                    .get::<_, String>(2)
                    .unwrap_or_default()
                    .parse()
                    .unwrap_or(0.0);
                let cl: f64 = br
                    .get::<_, String>(3)
                    .unwrap_or_default()
                    .parse()
                    .unwrap_or(0.0);
                last_close = cl;
                last_ts = Some(ts);

                let (sl_hit, t1_hit, t2_hit) = if is_bull {
                    (lo <= rec.stop_loss, hi >= rec.tp1, hi >= rec.tp2)
                } else {
                    (hi >= rec.stop_loss, lo <= rec.tp1, lo <= rec.tp2)
                };

                if !tp1_reached_earlier && sl_hit && (t1_hit || t2_hit) {
                    status = "stop_hit".into();
                    ambiguous = true;
                    realized_r = Some(-1.0);
                    eval_px = Some(rec.stop_loss);
                    eval_ts = Some(ts);
                    note = "Conservative rule: same candle touched both stop-loss and target; recorded as stop_hit (-1.00R).".into();
                    break;
                }
                if !tp1_reached_earlier && sl_hit {
                    status = "stop_hit".into();
                    realized_r = Some(-1.0);
                    eval_px = Some(rec.stop_loss);
                    eval_ts = Some(ts);
                    note = "Stop-loss level reached on subsequent closed bar (-1.00R).".into();
                    break;
                }
                if t2_hit {
                    status = "target_2_hit".into();
                    realized_r = Some(rr2);
                    eval_px = Some(rec.tp2);
                    eval_ts = Some(ts);
                    note = format!("Target 2 reached on subsequent closed bar (+{rr2:.2}R).");
                    break;
                }
                if t1_hit && !tp1_reached_earlier {
                    tp1_reached_earlier = true;
                    status = "target_1_hit".into();
                    realized_r = Some(rr1);
                    eval_px = Some(rec.tp1);
                    eval_ts = Some(ts);
                    note = format!("Target 1 reached (+{rr1:.2}R); tracking toward Target 2.");
                } else if tp1_reached_earlier && sl_hit {
                    // TP1 was already cleanly hit on an earlier bar; keep target_1_hit win
                    break;
                }
            }

            if status == "open" && bars_seen >= max_bars_horizon.max(1) {
                status = "expired".into();
                let raw_r = if is_bull {
                    (last_close - entry_mid) / risk
                } else {
                    (entry_mid - last_close) / risk
                };
                realized_r = Some((raw_r * 100.0).round() / 100.0);
                eval_px = Some(last_close);
                eval_ts = last_ts;
                note = format!("Expired after {bars_seen} closed bars without hitting SL or TP1.");
            }

            conn.execute(
                "INSERT OR REPLACE INTO recommendation_eval
                 (rec_id, status, same_candle_ambiguous, realized_r, evaluated_price, evaluated_bar_ts, evaluated_at_ts, rule_note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    rec.id,
                    status,
                    if ambiguous { 1 } else { 0 },
                    realized_r,
                    eval_px,
                    eval_ts,
                    now,
                    note
                ],
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        }
        drop(bar_stmt);
        drop(conn);
        self.journal_track_record(None)
    }

    pub fn journal_track_record(
        &self,
        instrument_id: Option<&InstrumentId>,
    ) -> Result<JournalTrackRecord, MarketError> {
        let recs = self.list_recommendations(instrument_id, 500)?;
        let total_logged = recs.len();
        let mut wins = 0usize;
        let mut losses = 0usize;
        let mut expired_count = 0usize;
        let mut no_trade_count = 0usize;
        let mut open_count = 0usize;
        let mut r_samples = Vec::new();

        for row in recs {
            let st = row
                .eval
                .as_ref()
                .map(|e| e.status.as_str())
                .unwrap_or("open");
            match st {
                "target_1_hit" | "target_2_hit" => {
                    wins += 1;
                    if let Some(r) = row.eval.as_ref().and_then(|e| e.realized_r) {
                        r_samples.push(r);
                    }
                }
                "stop_hit" => {
                    losses += 1;
                    if let Some(r) = row.eval.as_ref().and_then(|e| e.realized_r) {
                        r_samples.push(r);
                    }
                }
                "expired" => {
                    expired_count += 1;
                    if let Some(r) = row.eval.as_ref().and_then(|e| e.realized_r) {
                        r_samples.push(r);
                    }
                }
                "no_trade" => no_trade_count += 1,
                _ => open_count += 1,
            }
        }
        let evaluated_count = wins + losses;
        let hit_rate_pct = (evaluated_count > 0)
            .then(|| ((wins as f64 / evaluated_count as f64) * 1000.0).round() / 10.0);
        let expectancy_r = (!r_samples.is_empty()).then(|| {
            let mean = r_samples.iter().sum::<f64>() / r_samples.len() as f64;
            (mean * 100.0).round() / 100.0
        });
        Ok(JournalTrackRecord {
            total_logged,
            evaluated_count,
            open_count,
            wins,
            losses,
            expired_count,
            no_trade_count,
            hit_rate_pct,
            expectancy_r,
        })
    }

    pub fn add_manual_position(&self, pos: &ManualPosition) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT OR REPLACE INTO manual_position
             (id, instrument_id, side, entry_price, qty, entry_ts, exit_price, exit_ts, notes, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                pos.id,
                pos.instrument_id.canonical_key(),
                pos.side,
                pos.entry_price,
                pos.qty,
                pos.entry_ts,
                pos.exit_price,
                pos.exit_ts,
                pos.notes,
                pos.status
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn close_manual_position(
        &self,
        position_id: &str,
        exit_price: f64,
        exit_ts: i64,
    ) -> Result<bool, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let n = conn
            .execute(
                "UPDATE manual_position SET exit_price = ?2, exit_ts = ?3, status = 'closed' WHERE id = ?1",
                params![position_id, exit_price, exit_ts],
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(n > 0)
    }

    pub fn list_manual_positions(&self) -> Result<Vec<ManualPosition>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT id, instrument_id, side, entry_price, qty, entry_ts, exit_price, exit_ts, notes, status
                 FROM manual_position ORDER BY entry_ts DESC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query([])
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        while let Some(r) = rows
            .next()
            .map_err(|e| MarketError::Internal(e.to_string()))?
        {
            let iid_str: String = r.get(1).map_err(|e| MarketError::Internal(e.to_string()))?;
            out.push(ManualPosition {
                id: r.get(0).unwrap_or_default(),
                instrument_id: InstrumentId::parse_canonical(&iid_str)?,
                side: r.get(2).unwrap_or_default(),
                entry_price: r.get(3).unwrap_or(0.0),
                qty: r.get(4).unwrap_or(0.0),
                entry_ts: r.get(5).unwrap_or(0),
                exit_price: r.get(6).ok().flatten(),
                exit_ts: r.get(7).ok().flatten(),
                notes: r.get(8).unwrap_or_default(),
                status: r.get(9).unwrap_or_else(|_| "open".into()),
            });
        }
        Ok(out)
    }

    pub fn prune_retention(&self, retain_days: i64) -> Result<usize, MarketError> {
        let cutoff_ms = chrono::Utc::now().timestamp_millis() - retain_days.max(7) * 86_400_000;
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let d_ob = conn
            .execute(
                "DELETE FROM orderbook_event WHERE received_ts < ?1",
                params![cutoff_ms],
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        // Immutable recommendation_log and signal rows are never deleted by retention pruning.
        Ok(d_ob)
    }

    pub fn attempt_recommendation_mutation_for_test(
        &self,
        rec_id: &str,
    ) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "UPDATE recommendation_log SET score = 99 WHERE id = ?1",
            params![rec_id],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }
}

fn parse_interval(s: &str) -> Result<Interval, MarketError> {
    match s {
        "1m" => Ok(Interval::M1),
        "5m" => Ok(Interval::M5),
        "15m" => Ok(Interval::M15),
        "30m" => Ok(Interval::M30),
        "1h" => Ok(Interval::H1),
        "4h" => Ok(Interval::H4),
        "1d" => Ok(Interval::D1),
        "1w" => Ok(Interval::W1),
        "1M" => Ok(Interval::Mo1),
        other => Err(MarketError::InvalidInput(format!(
            "Unknown interval '{other}'"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_instrument() -> Instrument {
        Instrument {
            id: InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap(),
            name: "Bank Central Asia Tbk".into(),
            tick_size: Decimal::from(25),
            lot_size: Decimal::from(100),
            timezone: "Asia/Jakarta".into(),
            sector: Some("Banking".into()),
            active: true,
        }
    }

    #[test]
    fn migration_and_as_of_revision_invariant() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        assert_eq!(store.migration_version().unwrap(), 5);

        let inst = sample_instrument();
        store.upsert_instrument(&inst).unwrap();

        let b1 = Bar {
            instrument_id: inst.id.clone(),
            interval: Interval::D1,
            open_ts: 1_700_000_000_000,
            close_ts: 1_700_086_400_000,
            open: Decimal::from(9900),
            high: Decimal::from(10000),
            low: Decimal::from(9850),
            close: Decimal::from(9950),
            volume: Decimal::from(100000),
            volume_kind: VolumeKind::ExchangeVolume,
            provider_id: "idx_csv".into(),
            revision: 1,
            is_final: true,
            received_ts: 1_700_086_405_000,
        };
        let b2_rev = Bar {
            close: Decimal::from(9975),
            revision: 2,
            received_ts: 1_700_172_800_000,
            ..b1.clone()
        };
        store.upsert_bars(&[b1, b2_rev]).unwrap();

        // Point-in-time before revision 2 returns revision 1
        let early = store
            .query_bars(&inst.id, Interval::D1, Some(1_700_100_000_000), 10)
            .unwrap();
        assert_eq!(early.len(), 1);
        assert_eq!(early[0].close, Decimal::from(9950));
        assert_eq!(early[0].revision, 1);

        // Point-in-time after revision 2 returns revision 2
        let late = store
            .query_bars(&inst.id, Interval::D1, Some(1_700_200_000_000), 10)
            .unwrap();
        assert_eq!(late.len(), 1);
        assert_eq!(late[0].close, Decimal::from(9975));
        assert_eq!(late[0].revision, 2);
    }

    #[test]
    fn drawing_persistence_and_encrypted_export_roundtrip() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        let inst = sample_instrument();
        store.upsert_instrument(&inst).unwrap();
        store.upsert_watchlist_item("default", &inst.id, 0).unwrap();

        let dr = Drawing {
            id: "dr-1".into(),
            instrument_id: inst.id.clone(),
            interval: Interval::D1,
            workspace_id: "main".into(),
            drawing_type: "trendline".into(),
            anchors: vec![
                DrawingAnchor {
                    ts: 1_700_000_000_000,
                    price: Decimal::from(9800),
                },
                DrawingAnchor {
                    ts: 1_700_086_400_000,
                    price: Decimal::from(10100),
                },
            ],
            style_json: serde_json::json!({"color": "#3455A4"}),
            note: Some("Support".into()),
            locked: false,
            hidden: false,
            z_order: 1,
            revision: 1,
            updated_ts: 1_700_086_405_000,
        };
        store.save_drawing(&dr).unwrap();

        let encrypted = store.export_encrypted_bundle("strong-pass-123").unwrap();
        let target = SqliteResearchStore::open_in_memory().unwrap();
        assert!(target
            .import_encrypted_bundle(&encrypted, "wrong-pass")
            .is_err());
        let imported = target
            .import_encrypted_bundle(&encrypted, "strong-pass-123")
            .unwrap();
        assert!(imported >= 2);
        let restored = target.list_drawings(&inst.id, Some(Interval::D1)).unwrap();
        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].anchors[0].price, Decimal::from(9800));
    }

    #[test]
    fn backup_restore_and_fts5_search() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("primary.sqlite");
        let backup_path = dir.path().join("backup.sqlite");
        let store = SqliteResearchStore::open_file(&db_path).unwrap();
        store
            .index_evidence(
                "EV-FIL-1",
                "idx_filing",
                1_700_000_000_000,
                "IDX:BBCA:equity:IDR",
                "BBCA Q3 Net Profit",
                "Net profit grew 12.4% YoY with NIM 5.7%",
            )
            .unwrap();
        let hits = store
            .search_evidence(
                "profit NIM",
                Some("IDX:BBCA:equity:IDR"),
                1_800_000_000_000,
                5,
            )
            .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].evidence_id, "EV-FIL-1");

        // As-of before publication returns nothing
        let before = store
            .search_evidence("profit", Some("IDX:BBCA:equity:IDR"), 1_600_000_000_000, 5)
            .unwrap();
        assert!(before.is_empty());

        store.backup_to(&backup_path).unwrap();
        let restored = SqliteResearchStore::open_file(&backup_path).unwrap();
        assert_eq!(restored.migration_version().unwrap(), 5);
    }

    #[test]
    fn signal_audit_log_is_immutable_and_alert_rules_persist() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        let inst = sample_instrument();
        store.upsert_instrument(&inst).unwrap();

        let sig = Signal {
            id: "sig-immutable-1".into(),
            instrument_id: inst.id.clone(),
            strategy_version: "ma_alignment_v1@1.2.0".into(),
            as_of: 1_700_000_000_000,
            horizon: "swing_5d".into(),
            direction: SignalDirection::Buy,
            score: 64,
            confidence_type: "rule".into(),
            confidence_value: 0.72,
            invalidation_price: Some(Decimal::from(9600)),
            freshness: "fresh".into(),
            reason: "Trend alignment".into(),
            inputs_hash: "hash-1".into(),
            evidence: vec![market_plus_domain::SignalEvidence {
                evidence_id: "EV-1".into(),
                source: "indicators".into(),
                available_ts: 1_700_000_000_000,
                contribution: 0.4,
                explanation: "Close above SMA20".into(),
            }],
        };
        store.save_signal(&sig).unwrap();
        // Idempotent re-save works even with append-only triggers
        store.save_signal(&sig).unwrap();
        // Mutating an existing signal row is rejected by SQLite trigger
        assert!(store
            .attempt_signal_mutation_for_test("sig-immutable-1")
            .is_err());

        let rule = AlertRule {
            id: "al-1".into(),
            instrument_id: inst.id.clone(),
            condition_type: "price_above".into(),
            threshold: 10000.0,
            active: true,
            last_triggered_ts: None,
            created_ts: 1_700_000_000_000,
        };
        store.upsert_alert_rule(&rule).unwrap();
        let loaded = store.list_alert_rules(Some(&inst.id)).unwrap();
        assert_eq!(loaded.len(), 1);
        store
            .mark_alert_triggered("al-1", 1_700_000_050_000)
            .unwrap();
        assert!(store.list_alert_rules(None).unwrap()[0]
            .last_triggered_ts
            .is_some());
        assert!(store.delete_alert_rule("al-1").unwrap());
    }

    #[test]
    fn orderbook_snapshot_persists_forward_only() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        let inst = sample_instrument();
        store.upsert_instrument(&inst).unwrap();
        let snap = OrderBookSnapshot {
            instrument_id: inst.id.clone(),
            provider_id: "gate_spot".into(),
            sequence: 9001,
            event_ts: 1_796_500_000_000,
            received_ts: 1_796_500_000_100,
            bids: vec![market_plus_domain::BookLevel {
                price: Decimal::from(6100),
                quantity: Decimal::from(10),
            }],
            asks: vec![market_plus_domain::BookLevel {
                price: Decimal::from(6125),
                quantity: Decimal::from(8),
            }],
        };
        let n = store.save_orderbook_snapshot("sess-1", &snap).unwrap();
        assert_eq!(n, 2);
        assert_eq!(store.count_orderbook_events(&inst.id).unwrap(), 2);
    }

    #[test]
    fn journal_conservative_ambiguity_track_record_and_manual_positions() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        let inst = sample_instrument();
        store.upsert_instrument(&inst).unwrap();

        let rec_ambig = RecommendationEntry {
            id: "rec-ambig".into(),
            signal_id: "sig-a".into(),
            instrument_id: inst.id.clone(),
            interval: Interval::D1,
            provider_id: "yahoo_public".into(),
            venue: "IDX".into(),
            rule_version: "ma_alignment_v1@2.0.0".into(),
            direction: "Buy".into(),
            score: 55,
            entry_low: 6000.0,
            entry_high: 6000.0,
            stop_loss: 5800.0,
            tp1: 6300.0,
            tp2: 6600.0,
            horizon: "swing_5d".into(),
            issued_as_of_ts: 1_000_000,
            retrieved_ts: 1_000_100,
            freshness_state: "delayed".into(),
            rationale: "Setup test".into(),
        };
        store.log_recommendation(&rec_ambig).unwrap();
        assert!(store
            .attempt_recommendation_mutation_for_test("rec-ambig")
            .is_err());

        // Single subsequent candle hits BOTH stop_loss (5750 <= 5800) AND tp1 (6350 >= 6300)
        store
            .upsert_bars(&[Bar {
                instrument_id: inst.id.clone(),
                interval: Interval::D1,
                open_ts: 2_000_000,
                close_ts: 88_400_000,
                open: Decimal::from(6000),
                high: Decimal::from(6350),
                low: Decimal::from(5750),
                close: Decimal::from(6100),
                volume: Decimal::from(100_000),
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "yahoo_public".into(),
                revision: 1,
                is_final: true,
                received_ts: 88_500_000,
            }])
            .unwrap();

        let tr = store.evaluate_recommendation_journal(5).unwrap();
        assert_eq!(tr.losses, 1);
        assert_eq!(tr.wins, 0);
        assert_eq!(tr.hit_rate_pct, Some(0.0));
        assert_eq!(tr.expectancy_r, Some(-1.0));
        let listed = store.list_recommendations(Some(&inst.id), 10).unwrap();
        assert!(listed[0].eval.as_ref().unwrap().same_candle_ambiguous);
        assert_eq!(listed[0].eval.as_ref().unwrap().status, "stop_hit");

        store
            .add_manual_position(&ManualPosition {
                id: "mp-1".into(),
                instrument_id: inst.id.clone(),
                side: "buy".into(),
                entry_price: 6000.0,
                qty: 100.0,
                entry_ts: 2_000_000,
                exit_price: None,
                exit_ts: None,
                notes: "Manual note".into(),
                status: "open".into(),
            })
            .unwrap();
        assert!(store
            .close_manual_position("mp-1", 6250.0, 3_000_000)
            .unwrap());
        let positions = store.list_manual_positions().unwrap();
        assert_eq!(positions[0].status, "closed");
        assert_eq!(positions[0].exit_price, Some(6250.0));
    }

    #[test]
    fn v3_to_v4_migration_preserves_existing_data() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("legacy_v3.sqlite");
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.execute_batch(MIGRATION_0001).unwrap();
            conn.execute_batch(MIGRATION_0002).unwrap();
            conn.execute_batch(MIGRATION_0003).unwrap();
            conn.execute_batch(
                "INSERT INTO instrument (id, venue, symbol, asset_class, currency, name, tick_size, lot_size, timezone, active)
                 VALUES ('IDX:BBCA:equity:IDR','IDX','BBCA','equity','IDR','BCA','25','100','Asia/Jakarta',1);
                 INSERT INTO bar (instrument_id, interval, open_ts, provider_id, revision, close_ts, open, high, low, close, volume, volume_kind, is_final, received_ts)
                 VALUES ('IDX:BBCA:equity:IDR','1d',1700000000000,'yahoo_public',1,1700086399999,'6000','6100','5975','6100','1000','exchange_volume',1,1700086400000);
                 INSERT INTO schema_migrations (version, name, applied_ts) VALUES (1,'0001',1),(2,'0002',1),(3,'0003',1);",
            )
            .unwrap();
        }
        let upgraded = SqliteResearchStore::open_file(&db_path).unwrap();
        assert_eq!(upgraded.migration_version().unwrap(), 5);
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let bars = upgraded.query_bars(&bbca, Interval::D1, None, 10).unwrap();
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].close, Decimal::from(6100));
    }

    #[test]
    fn forecast_ledger_is_append_only_and_layouts_persist() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        assert_eq!(store.migration_version().unwrap(), 5);
        let entry = ForecastLedgerEntry {
            id: "fc-1".into(),
            instrument_key: "IDX:BBCA:equity:IDR".into(),
            horizon_days: 7,
            model_name: "M1-EWMA-StudentT".into(),
            promoted: false,
            status_label: "baseline, no edge detected".into(),
            as_of_ts: 1_796_500_000_000,
            maturity_ts: 1_797_104_800_000,
            spot_price: 9500.0,
            q10_ret: -0.04,
            q50_ret: 0.0,
            q90_ret: 0.04,
            q10_price: 9127.0,
            q50_price: 9500.0,
            q90_price: 9888.0,
            pinball_loss_oos: 0.012,
            coverage_80_oos: 0.81,
            created_at_ts: 1_796_500_000_000,
        };
        store.append_forecast_ledger(&entry).unwrap();
        assert!(store.attempt_forecast_mutation_for_test("fc-1").is_err());

        let layout = WorkspaceLayoutRecord {
            layout_id: "default".into(),
            name: "Default Terminal".into(),
            tiles_json: "[\"chart\",\"stats\",\"forecast\",\"backtest\"]".into(),
            updated_at_ts: 1_796_500_000_000,
        };
        store.save_workspace_layout(&layout).unwrap();
        let layouts = store.list_workspace_layouts().unwrap();
        assert_eq!(layouts.len(), 1);
        assert_eq!(layouts[0].layout_id, "default");

        let dir = tempfile::tempdir().unwrap();
        let csv_path = dir.path().join("bars.csv");
        let n = export_bars_csv(&[], &csv_path).unwrap();
        assert_eq!(n, 0);
        assert!(csv_path.exists());
    }

    #[test]
    fn news_document_and_sentiment_roundtrip_by_instrument() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        let btc = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let doc = NewsDocument {
            id: "news-btc-1".into(),
            title: "Bitcoin institutional inflow climbs".into(),
            source_name: "CoinTelegraph RSS".into(),
            source_url: "https://cointelegraph.com/example".into(),
            published_ts: 1_796_500_000_000,
            received_ts: 1_796_500_010_000,
            content_hash: "hash-btc-1".into(),
            summary_text: "Positive inflow across spot venues.".into(),
            language: "en".into(),
            rights: "Authorized public RSS summary".into(),
            instrument_tags: vec![btc.canonical_key()],
        };
        let sent = SentimentRecord {
            document_id: doc.id.clone(),
            model_version: "lexicon_v1".into(),
            score: 0.75,
            uncertainty: 0.33,
            language: "en".into(),
            evidence_spans: vec!["inflow".into()],
        };
        store
            .upsert_document_and_sentiment(&doc, Some(&sent))
            .unwrap();
        let btc_rows = store
            .list_documents_with_sentiment(Some(&btc.canonical_key()), 10)
            .unwrap();
        assert_eq!(btc_rows.len(), 1);
        assert_eq!(btc_rows[0].document.source_name, "CoinTelegraph RSS");
        assert_eq!(btc_rows[0].sentiment.as_ref().unwrap().score, 0.75);
        assert!(store
            .list_documents_with_sentiment(Some("IDX:BBCA:equity:IDR"), 10)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn point_in_time_filings_restatements_and_constituents_respect_as_of() {
        let store = SqliteResearchStore::open_in_memory().unwrap();
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let bmri = InstrumentId::new("IDX", "BMRI", AssetClass::Equity, "IDR").unwrap();
        store
            .upsert_instrument(&Instrument {
                id: bbca.clone(),
                name: "Bank Central Asia".into(),
                tick_size: Decimal::from(25),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            })
            .unwrap();
        store
            .upsert_instrument(&Instrument {
                id: bmri.clone(),
                name: "Bank Mandiri".into(),
                tick_size: Decimal::from(25),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            })
            .unwrap();

        let t1 = 1_790_000_000_000i64;
        let t2 = 1_791_000_000_000i64;
        let t3 = 1_792_000_000_000i64;

        let f_orig = Filing {
            id: "bbca-q3-rev1".into(),
            instrument_id: bbca.clone(),
            period_end: "2026-09-30".into(),
            published_ts: t2,
            received_ts: t2 + 1000,
            revision: 1,
            currency: "IDR".into(),
            source_url: "https://www.idx.co.id".into(),
            content_hash: "rev1".into(),
        };
        let f_restate = Filing {
            id: "bbca-q3-rev2".into(),
            instrument_id: bbca.clone(),
            period_end: "2026-09-30".into(),
            published_ts: t3,
            received_ts: t3 + 1000,
            revision: 2,
            currency: "IDR".into(),
            source_url: "https://www.idx.co.id".into(),
            content_hash: "rev2".into(),
        };
        store
            .upsert_filing_and_facts(
                &f_orig,
                &[FinancialFact {
                    filing_id: f_orig.id.clone(),
                    concept: "net_income".into(),
                    dimension: "default".into(),
                    period_start: "2026-01-01".into(),
                    period_end: "2026-09-30".into(),
                    value: Some(Decimal::from(40_000)),
                    unit: "IDR".into(),
                    scale: 1_000_000_000,
                    page: Some(1),
                    confidence: 1.0,
                }],
            )
            .unwrap();
        store
            .upsert_filing_and_facts(
                &f_restate,
                &[FinancialFact {
                    filing_id: f_restate.id.clone(),
                    concept: "net_income".into(),
                    dimension: "default".into(),
                    period_start: "2026-01-01".into(),
                    period_end: "2026-09-30".into(),
                    value: Some(Decimal::from(41_250)),
                    unit: "IDR".into(),
                    scale: 1_000_000_000,
                    page: Some(1),
                    confidence: 1.0,
                }],
            )
            .unwrap();

        // Before T2: zero filings leaked
        assert!(store.query_filings_as_of(&bbca, t1).unwrap().is_empty());
        // At T2: only rev1 visible with original 40_000 figure
        let at_t2 = store.query_filings_as_of(&bbca, t2).unwrap();
        assert_eq!(at_t2.len(), 1);
        assert_eq!(at_t2[0].0.revision, 1);
        assert_eq!(at_t2[0].1[0].value, Some(Decimal::from(40_000)));
        // At T3: rev2 appears first while rev1 history remains preserved
        let at_t3 = store.query_filings_as_of(&bbca, t3).unwrap();
        assert_eq!(at_t3.len(), 2);
        assert_eq!(at_t3[0].0.revision, 2);

        // Historical LQ45 membership respects valid_to & available_ts
        store
            .upsert_index_membership(&IndexMembership {
                index_id: "LQ45".into(),
                instrument_id: bbca.clone(),
                valid_from: t1,
                valid_to: None,
                available_ts: t1,
                source: "IDX".into(),
            })
            .unwrap();
        store
            .upsert_index_membership(&IndexMembership {
                index_id: "LQ45".into(),
                instrument_id: bmri.clone(),
                valid_from: t1,
                valid_to: Some(t2),
                available_ts: t1,
                source: "IDX".into(),
            })
            .unwrap();
        assert_eq!(
            store
                .query_index_constituents_as_of("LQ45", t1)
                .unwrap()
                .len(),
            2
        );
        let lq_t2 = store.query_index_constituents_as_of("LQ45", t2).unwrap();
        assert_eq!(lq_t2, vec![bbca]);
    }
}
