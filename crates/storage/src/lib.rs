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

    pub fn count_orderbook_events(&self, instrument_id: &InstrumentId) -> Result<usize, MarketError> {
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
}

fn parse_interval(s: &str) -> Result<Interval, MarketError> {
    match s {
        "1m" => Ok(Interval::M1),
        "5m" => Ok(Interval::M5),
        "15m" => Ok(Interval::M15),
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
        assert_eq!(store.migration_version().unwrap(), 3);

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
        assert_eq!(restored.migration_version().unwrap(), 3);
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
}
