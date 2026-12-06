//! UniFFI Kotlin bindings exposing bounded batch operations from `MarketPlusEngine` (ADR-002, ADR-003).
//! Zero per-tick JNI callbacks; all async calls execute on an internal Tokio runtime with cancellation.

use market_plus_application::MarketPlusEngine;
use market_plus_domain::{
    AssetClass, Drawing, DrawingAnchor, InstrumentId, Interval, MarketError, OrderSide, SecretStore,
};
use market_plus_strategy::StrategySpec;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiMarketError {
    #[error("Invalid input: {msg}")]
    InvalidInput { msg: String },
    #[error("Entitlement required: {msg}")]
    Entitlement { msg: String },
    #[error("Offline: {msg}")]
    Offline { msg: String },
    #[error("Rate limited: {msg}")]
    RateLimited { msg: String },
    #[error("Internal error: {msg}")]
    Internal { msg: String },
}

impl From<MarketError> for FfiMarketError {
    fn from(e: MarketError) -> Self {
        match e {
            MarketError::InvalidInput(msg) => Self::InvalidInput { msg },
            MarketError::Entitlement(msg) | MarketError::Unauthorized(msg) => {
                Self::Entitlement { msg }
            }
            MarketError::Offline(msg) => Self::Offline { msg },
            MarketError::RateLimited(msg) => Self::RateLimited { msg },
            MarketError::Stale(msg) | MarketError::Gap(msg) | MarketError::Internal(msg) => {
                Self::Internal { msg }
            }
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiInstrument {
    pub canonical_key: String,
    pub venue: String,
    pub symbol: String,
    pub asset_class: String,
    pub quote_currency: String,
    pub name: String,
    pub timezone: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiBar {
    pub open_ts: i64,
    pub close_ts: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub volume_kind: String,
    pub provider_id: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiSignalSummary {
    pub instrument_key: String,
    pub direction: String,
    pub score: i32,
    pub strategy_version: String,
    pub invalidation_price: Option<String>,
    pub freshness: String,
    pub reason: String,
    pub evidence_json: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiExplanation {
    pub as_of: String,
    pub thesis: String,
    pub evidence_ids: Vec<String>,
    pub risks: Vec<String>,
    pub abstain: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FfiAlertRule {
    pub id: String,
    pub instrument_key: String,
    pub condition_type: String,
    pub threshold: f64,
    pub active: bool,
    pub last_triggered_ts: Option<i64>,
}

#[derive(Default)]
struct FfiSecretStore {
    map: Mutex<HashMap<String, String>>,
}

impl SecretStore for FfiSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, MarketError> {
        Ok(self.map.lock().ok().and_then(|m| m.get(key).cloned()))
    }
    fn set_secret(&self, key: &str, value: &str) -> Result<(), MarketError> {
        if let Ok(mut m) = self.map.lock() {
            m.insert(key.to_string(), value.to_string());
        }
        Ok(())
    }
    fn delete_secret(&self, key: &str) -> Result<(), MarketError> {
        if let Ok(mut m) = self.map.lock() {
            m.remove(key);
        }
        Ok(())
    }
}

#[derive(uniffi::Object)]
pub struct MobileEngine {
    engine: MarketPlusEngine,
    runtime: tokio::runtime::Runtime,
}

#[uniffi::export]
impl MobileEngine {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Arc<Self>, FfiMarketError> {
        let p = PathBuf::from(db_path);
        let engine =
            MarketPlusEngine::open_with_secrets(Some(&p), Arc::new(FfiSecretStore::default()))?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .map_err(|e| FfiMarketError::Internal { msg: e.to_string() })?;
        Ok(Arc::new(Self { engine, runtime }))
    }

    pub fn list_instruments(&self) -> Result<Vec<FfiInstrument>, FfiMarketError> {
        let list = self.engine.list_instruments(None)?;
        Ok(list
            .into_iter()
            .map(|i| FfiInstrument {
                canonical_key: i.id.canonical_key(),
                venue: i.id.venue,
                symbol: i.id.symbol,
                asset_class: i.id.asset_class.as_str().to_string(),
                quote_currency: i.id.quote_currency,
                name: i.name,
                timezone: i.timezone,
            })
            .collect())
    }

    pub fn get_bars(
        &self,
        instrument_key: String,
        interval: String,
        limit: u32,
    ) -> Result<Vec<FfiBar>, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let bars = self.engine.get_bars(&iid, iv, None, limit as usize)?;
        Ok(bars.into_iter().map(to_ffi_bar).collect())
    }

    pub fn refresh_bars(
        &self,
        instrument_key: String,
        interval: String,
        limit: u32,
    ) -> Result<Vec<FfiBar>, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let bars = self
            .runtime
            .block_on(self.engine.refresh_bars(&iid, iv, limit as usize))?;
        Ok(bars.into_iter().map(to_ffi_bar).collect())
    }

    pub fn evaluate_signal(
        &self,
        instrument_key: String,
        interval: String,
    ) -> Result<FfiSignalSummary, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let sig = self.engine.evaluate_signal(
            &iid,
            iv,
            &StrategySpec::default(),
            None,
            7 * 86_400_000,
        )?;
        Ok(FfiSignalSummary {
            instrument_key,
            direction: format!("{:?}", sig.direction).to_lowercase(),
            score: sig.score,
            strategy_version: sig.strategy_version,
            invalidation_price: sig.invalidation_price.map(|d| d.to_string()),
            freshness: sig.freshness,
            reason: sig.reason,
            evidence_json: serde_json::to_string(&sig.evidence).unwrap_or_else(|_| "[]".into()),
        })
    }

    pub fn explain_grounded(
        &self,
        instrument_key: String,
        interval: String,
        query: String,
        language: String,
    ) -> Result<FfiExplanation, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let exp = self
            .runtime
            .block_on(self.engine.explain_grounded(&iid, iv, &query, &language))?;
        Ok(FfiExplanation {
            as_of: exp.as_of,
            thesis: exp.thesis,
            evidence_ids: exp.evidence_ids,
            risks: exp.risks,
            abstain: exp.abstain,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save_trendline(
        &self,
        id: String,
        instrument_key: String,
        interval: String,
        ts1: i64,
        price1: String,
        ts2: i64,
        price2: String,
    ) -> Result<(), FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let p1 =
            Decimal::from_str(&price1).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
        let p2 =
            Decimal::from_str(&price2).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
        let d = Drawing {
            id,
            instrument_id: iid,
            interval: iv,
            workspace_id: "mobile".into(),
            drawing_type: "trendline".into(),
            anchors: vec![
                DrawingAnchor { ts: ts1, price: p1 },
                DrawingAnchor { ts: ts2, price: p2 },
            ],
            style_json: serde_json::json!({"color": "#3455A4"}),
            note: None,
            locked: false,
            hidden: false,
            z_order: 1,
            revision: 1,
            updated_ts: chrono::Utc::now().timestamp_millis(),
        };
        self.engine.save_drawing(&d)?;
        Ok(())
    }

    pub fn submit_paper_order(
        &self,
        idempotency_key: String,
        instrument_key: String,
        side: String,
        qty: String,
        price: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let s = if side.eq_ignore_ascii_case("sell") {
            OrderSide::Sell
        } else {
            OrderSide::Buy
        };
        let q = Decimal::from_str(&qty).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
        let p = Decimal::from_str(&price).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
        let ord = self
            .engine
            .paper_submit(&idempotency_key, &iid, s, q, p, false)?;
        Ok(serde_json::to_string(&ord).unwrap_or_default())
    }

    pub fn paper_portfolio_json(&self) -> Result<String, FfiMarketError> {
        let snap = self.engine.paper_portfolio()?;
        Ok(serde_json::to_string(&snap).unwrap_or_default())
    }

    pub fn toggle_kill_switch(&self, active: bool) -> Result<bool, FfiMarketError> {
        Ok(self.engine.paper_kill_switch(active)?)
    }

    pub fn export_encrypted_bundle_json(
        &self,
        passphrase: String,
    ) -> Result<String, FfiMarketError> {
        let env = self.engine.export_encrypted_bundle(&passphrase)?;
        Ok(serde_json::to_string(&env).unwrap_or_default())
    }

    pub fn import_encrypted_bundle_json(
        &self,
        envelope_json: String,
        passphrase: String,
    ) -> Result<u32, FfiMarketError> {
        let env: market_plus_storage::EncryptedExportEnvelope =
            serde_json::from_str(&envelope_json)
                .map_err(|e| MarketError::InvalidInput(e.to_string()))?;
        let n = self.engine.import_encrypted_bundle(&env, &passphrase)?;
        Ok(n as u32)
    }

    pub fn seed_demo_instrument_check(&self) -> bool {
        InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").is_ok()
    }

    pub fn create_alert_rule(
        &self,
        instrument_key: String,
        condition_type: String,
        threshold: f64,
    ) -> Result<FfiAlertRule, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let rule = self
            .engine
            .create_alert_rule(&iid, &condition_type, threshold)?;
        Ok(FfiAlertRule {
            id: rule.id,
            instrument_key: rule.instrument_id.canonical_key(),
            condition_type: rule.condition_type,
            threshold: rule.threshold,
            active: rule.active,
            last_triggered_ts: rule.last_triggered_ts,
        })
    }

    pub fn list_alert_rules(
        &self,
        instrument_key: String,
    ) -> Result<Vec<FfiAlertRule>, FfiMarketError> {
        let iid = if instrument_key.is_empty() {
            None
        } else {
            Some(InstrumentId::parse_canonical(&instrument_key)?)
        };
        let rules = self.engine.list_alert_rules(iid.as_ref())?;
        Ok(rules
            .into_iter()
            .map(|r| FfiAlertRule {
                id: r.id,
                instrument_key: r.instrument_id.canonical_key(),
                condition_type: r.condition_type,
                threshold: r.threshold,
                active: r.active,
                last_triggered_ts: r.last_triggered_ts,
            })
            .collect())
    }

    pub fn evaluate_alerts_json(
        &self,
        instrument_key: String,
        interval: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let events = self.engine.evaluate_alerts(&iid, iv)?;
        Ok(serde_json::to_string(&events).unwrap_or_else(|_| "[]".into()))
    }

    pub fn analyze_equity_live_json(
        &self,
        instrument_key: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let report = self
            .runtime
            .block_on(self.engine.analyze_equity_live(&iid))?;
        Ok(serde_json::to_string(&report).unwrap_or_else(|_| "{}".into()))
    }

    pub fn analyze_crypto_live_json(
        &self,
        instrument_key: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let report = self
            .runtime
            .block_on(self.engine.analyze_crypto_microstructure_live(&iid))?;
        Ok(serde_json::to_string(&report).unwrap_or_else(|_| "{}".into()))
    }

    pub fn analyze_forex_m5_live_json(
        &self,
        instrument_key: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let report = self
            .runtime
            .block_on(self.engine.analyze_forex_m5_live(&iid))?;
        Ok(serde_json::to_string(&report).unwrap_or_else(|_| "{}".into()))
    }

    pub fn calculate_indicators_json(
        &self,
        instrument_key: String,
        interval: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let bundle = self.engine.calculate_indicators(&iid, iv, 200)?;
        Ok(serde_json::to_string(&bundle).unwrap_or_else(|_| "{}".into()))
    }

    pub fn detect_patterns_json(
        &self,
        instrument_key: String,
        interval: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let (patterns, clusters) = self.engine.detect_patterns(&iid, iv, 200)?;
        Ok(serde_json::to_string(&(patterns, clusters)).unwrap_or_else(|_| "[[],[]]".into()))
    }

    pub fn fibonacci_levels_json(
        &self,
        instrument_key: String,
        interval: String,
    ) -> Result<String, FfiMarketError> {
        let iid = InstrumentId::parse_canonical(&instrument_key)?;
        let iv = parse_interval(&interval)?;
        let fib = self.engine.fibonacci_levels(&iid, iv, 120)?;
        Ok(serde_json::to_string(&fib).unwrap_or_else(|_| "null".into()))
    }
}

fn to_ffi_bar(b: market_plus_domain::Bar) -> FfiBar {
    use rust_decimal::prelude::ToPrimitive;
    FfiBar {
        open_ts: b.open_ts,
        close_ts: b.close_ts,
        open: b.open.to_f64().unwrap_or(0.0),
        high: b.high.to_f64().unwrap_or(0.0),
        low: b.low.to_f64().unwrap_or(0.0),
        close: b.close.to_f64().unwrap_or(0.0),
        volume: b.volume.to_f64().unwrap_or(0.0),
        volume_kind: format!("{:?}", b.volume_kind),
        provider_id: b.provider_id,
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
            "Unsupported interval '{other}'"
        ))),
    }
}
