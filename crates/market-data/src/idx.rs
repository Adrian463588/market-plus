//! Authorized IDX equity, broker summary, corporate filing CSV/JSON importers, and KSEI catalog.

use crate::secrets::{build_http_client, send_get_with_retry};
use market_plus_domain::{
    sha256_hex, AssetClass, Bar, BrokerFlowRecord, Filing, FinancialFact, IndexMembership,
    Instrument, InstrumentId, Interval, InvestorType, MarketError, ProviderEntitlement,
    ProviderStatus, SecretStore, VolumeKind,
};
use rust_decimal::Decimal;
use serde::Deserialize;
use std::path::Path;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Authorized IDX importer & key-gated adapter. Never fabricates IDX prices or broker data.
pub struct IdxAdapter {
    secrets: Arc<dyn SecretStore>,
    catalog: Mutex<Option<(std::time::Instant, Vec<Instrument>)>>,
}

impl IdxAdapter {
    pub fn new(secrets: Arc<dyn SecretStore>) -> Self {
        Self {
            secrets,
            catalog: Mutex::new(None),
        }
    }

    pub fn cached_share_catalog(&self) -> Option<Vec<Instrument>> {
        let cache = self.catalog.lock().ok()?;
        let (time, list) = cache.as_ref()?;
        (time.elapsed() < Duration::from_secs(3600)).then(|| list.clone())
    }

    pub async fn public_share_catalog(&self) -> Result<Vec<Instrument>, MarketError> {
        if let Some(list) = self.cached_share_catalog() {
            return Ok(list);
        }
        let client = build_http_client("MarketPlus/2.3", 15);
        let text = send_get_with_retry(
            &client,
            "https://web.ksei.co.id/services/registered-securities/shares?setLocale=id-ID",
        )
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|err| MarketError::Offline(format!("KSEI share register: {err}")))?
        .text()
        .await
        .map_err(|err| MarketError::Offline(format!("KSEI share register: {err}")))?;
        let list = Self::parse_public_share_catalog(&text);
        if list.is_empty() {
            return Err(MarketError::Offline(
                "KSEI share register returned no symbols".into(),
            ));
        }
        if let Ok(mut cache) = self.catalog.lock() {
            *cache = Some((std::time::Instant::now(), list.clone()));
        }
        Ok(list)
    }

    fn parse_public_share_catalog(html: &str) -> Vec<Instrument> {
        html.split("<tr>")
            .filter_map(|row| {
                let (_, linked) =
                    row.split_once("href=\"/services/registered-securities/shares/lc/")?;
                let (symbol, fields) = linked.split_once('\u{22}')?;
                if symbol.len() != 4 || !symbol.bytes().all(|byte| byte.is_ascii_uppercase()) {
                    return None;
                }
                let (_, name_cell) = fields.split_once("<td>")?;
                let (name, _) = name_cell.split_once("</td>")?;
                let name = name.trim().replace("&amp;", "&");
                if name.is_empty() || name.contains('<') {
                    return None;
                }
                Some(Instrument {
                    id: InstrumentId::new("IDX", symbol, AssetClass::Equity, "IDR").ok()?,
                    name,
                    tick_size: Decimal::ONE,
                    lot_size: Decimal::from(100),
                    timezone: "Asia/Jakarta".into(),
                    sector: Some("KSEI share register".into()),
                    active: true,
                })
            })
            .collect()
    }

    pub fn has_licensed_key(&self) -> bool {
        self.secrets
            .get_secret("idx_licensed_api_key")
            .ok()
            .flatten()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
    }

    pub fn status(&self) -> ProviderStatus {
        let has_key = self.has_licensed_key();
        ProviderStatus {
            id: "idx_authorized".into(),
            name: "IDX Equities / Filings / Broker Summary".into(),
            entitlement: if has_key {
                ProviderEntitlement::ApiKeyRequired
            } else {
                ProviderEntitlement::AuthorizedImportOnly
            },
            configured: has_key,
            healthy: true,
            delay_label: if has_key {
                "Licensed Key Configured"
            } else {
                "Authorized CSV/JSON Import Ready (Live API Key Missing)"
            }
            .into(),
            terms_url: "https://data.idx.co.id/".into(),
            last_sync_ts: None,
            last_latency_ms: None,
            last_error: if has_key {
                None
            } else {
                Some("No paid IDX API key in OS vault; use Import Authorized CSV/JSON".into())
            },
        }
    }

    /// Validates import file path and enforces max 25 MB size bound (ADR-006).
    pub fn read_authorized_file(path: &Path) -> Result<String, MarketError> {
        let meta = std::fs::metadata(path)
            .map_err(|e| MarketError::InvalidInput(format!("Cannot access import file: {e}")))?;
        if meta.len() > 25 * 1024 * 1024 {
            return Err(MarketError::InvalidInput(
                "Import file exceeds 25 MB safety limit".into(),
            ));
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "csv" && ext != "json" {
            return Err(MarketError::InvalidInput(
                "Only .csv and .json authorized import files are permitted".into(),
            ));
        }
        std::fs::read_to_string(path)
            .map_err(|e| MarketError::InvalidInput(format!("UTF-8 read failed: {e}")))
    }

    /// Parses IDX daily OHLCV CSV: `date,open,high,low,close,volume`
    pub fn parse_ohlcv_csv(
        instrument: &InstrumentId,
        csv_text: &str,
        received_ts: i64,
    ) -> Result<Vec<Bar>, MarketError> {
        let mut out = Vec::new();
        for (idx, line) in csv_text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || (idx == 0 && trimmed.to_lowercase().starts_with("date")) {
                continue;
            }
            let cols: Vec<&str> = trimmed.split(',').map(|s| s.trim()).collect();
            if cols.len() < 6 {
                return Err(MarketError::InvalidInput(format!(
                    "CSV line {} has fewer than 6 columns",
                    idx + 1
                )));
            }
            let naive = chrono::NaiveDate::parse_from_str(cols[0], "%Y-%m-%d").map_err(|e| {
                MarketError::InvalidInput(format!("Invalid date at line {}: {e}", idx + 1))
            })?;
            // IDX market close 16:00 WIB (09:00 UTC)
            let open_ts = naive
                .and_hms_opt(2, 0, 0)
                .unwrap()
                .and_utc()
                .timestamp_millis();
            let close_ts = naive
                .and_hms_opt(9, 0, 0)
                .unwrap()
                .and_utc()
                .timestamp_millis();
            let bar = Bar {
                instrument_id: instrument.clone(),
                interval: Interval::D1,
                open_ts,
                close_ts,
                open: Decimal::from_str(cols[1])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                high: Decimal::from_str(cols[2])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                low: Decimal::from_str(cols[3])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                close: Decimal::from_str(cols[4])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                volume: Decimal::from_str(cols[5])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "idx_authorized_csv".into(),
                revision: 1,
                is_final: true,
                received_ts,
            };
            bar.validate()?;
            out.push(bar);
        }
        Ok(out)
    }

    /// Parses authorized IDX broker summary CSV:
    /// `session_date,broker_code,segment,investor_type,buy_volume,sell_volume,buy_value,sell_value,avg_buy_price,avg_sell_price`
    pub fn parse_broker_flow_csv(
        instrument: &InstrumentId,
        csv_text: &str,
        available_ts: i64,
    ) -> Result<Vec<BrokerFlowRecord>, MarketError> {
        let mut out = Vec::new();
        for (idx, line) in csv_text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty()
                || (idx == 0 && trimmed.to_lowercase().starts_with("session_date"))
            {
                continue;
            }
            let cols: Vec<&str> = trimmed.split(',').map(|s| s.trim()).collect();
            if cols.len() < 8 {
                return Err(MarketError::InvalidInput(format!(
                    "Broker CSV line {} requires >= 8 columns",
                    idx + 1
                )));
            }
            let inv = match cols[3].to_lowercase().as_str() {
                "foreign" | "asing" | "f" => InvestorType::Foreign,
                "domestic" | "lokal" | "d" => InvestorType::Domestic,
                _ => InvestorType::Unknown,
            };
            out.push(BrokerFlowRecord {
                instrument_id: instrument.clone(),
                provider_id: "idx_authorized_csv".into(),
                session_date: cols[0].to_string(),
                broker_code: cols[1].to_uppercase(),
                segment: cols[2].to_uppercase(),
                investor_type: inv,
                revision: 1,
                buy_volume: Decimal::from_str(cols[4])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                sell_volume: Decimal::from_str(cols[5])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                buy_value: Decimal::from_str(cols[6])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                sell_value: Decimal::from_str(cols[7])
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                avg_buy_price: cols.get(8).and_then(|s| Decimal::from_str(s).ok()),
                avg_sell_price: cols.get(9).and_then(|s| Decimal::from_str(s).ok()),
                available_ts,
            });
        }
        Ok(out)
    }

    pub fn parse_filing_bundle_json(
        instrument: &InstrumentId,
        json_text: &str,
        received_ts: i64,
    ) -> Result<(Filing, Vec<FinancialFact>), MarketError> {
        #[derive(Deserialize)]
        struct FactIn {
            concept: String,
            dimension: Option<String>,
            period_start: String,
            period_end: String,
            value: Option<String>,
            unit: String,
            scale: Option<i64>,
            page: Option<u32>,
        }
        #[derive(Deserialize)]
        struct FilingIn {
            id: String,
            period_end: String,
            published_ts: i64,
            currency: String,
            source_url: String,
            facts: Vec<FactIn>,
        }
        let parsed: FilingIn = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Filing JSON invalid: {e}")))?;
        let filing = Filing {
            id: parsed.id.clone(),
            instrument_id: instrument.clone(),
            period_end: parsed.period_end,
            published_ts: parsed.published_ts,
            received_ts,
            revision: 1,
            currency: parsed.currency,
            source_url: parsed.source_url,
            content_hash: sha256_hex(json_text.as_bytes()),
        };
        let facts = parsed
            .facts
            .into_iter()
            .map(|f| FinancialFact {
                filing_id: parsed.id.clone(),
                concept: f.concept,
                dimension: f.dimension.unwrap_or_else(|| "default".into()),
                period_start: f.period_start,
                period_end: f.period_end,
                value: f.value.and_then(|v| Decimal::from_str(&v).ok()),
                unit: f.unit,
                scale: f.scale.unwrap_or(1),
                page: f.page,
                confidence: 1.0,
            })
            .collect();
        Ok((filing, facts))
    }

    pub fn parse_constituents_csv(
        index_id: &str,
        csv_text: &str,
        available_ts: i64,
    ) -> Result<Vec<IndexMembership>, MarketError> {
        let mut out = Vec::new();
        for (idx, line) in csv_text.lines().enumerate() {
            let t = line.trim();
            if t.is_empty() || (idx == 0 && t.to_lowercase().starts_with("symbol")) {
                continue;
            }
            let cols: Vec<&str> = t.split(',').map(|s| s.trim()).collect();
            if cols.len() < 2 {
                continue;
            }
            let iid = InstrumentId::new("IDX", cols[0], AssetClass::Equity, "IDR")?;
            let valid_from = chrono::NaiveDate::parse_from_str(cols[1], "%Y-%m-%d")
                .map_err(|e| MarketError::InvalidInput(e.to_string()))?
                .and_hms_opt(0, 0, 0)
                .unwrap()
                .and_utc()
                .timestamp_millis();
            let valid_to = cols
                .get(2)
                .filter(|s| !s.is_empty())
                .and_then(|s| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis());
            out.push(IndexMembership {
                index_id: index_id.to_uppercase(),
                instrument_id: iid,
                valid_from,
                valid_to,
                available_ts,
                source: "idx_authorized_csv".into(),
            });
        }
        Ok(out)
    }

    pub async fn fetch_licensed_history(
        &self,
        _instrument: &InstrumentId,
    ) -> Result<Vec<Bar>, MarketError> {
        let _key = self
            .secrets
            .get_secret("idx_licensed_api_key")?
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                MarketError::Entitlement(
                    "IDX live feed requires a licensed API key in OS Credential Manager. Import authorized IDX CSVs for local research.".into(),
                )
            })?;
        Err(MarketError::Entitlement(
            "IDX vendor endpoint URL not configured for supplied key; use authorized CSV import or configure licensed vendor base URL.".into(),
        ))
    }
}
