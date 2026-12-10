//! Core domain models, canonical identifiers, typed errors, event envelopes, and port traits
//! for Market Plus. Zero dependencies on UI frameworks, SQLite drivers, or HTTP clients.

use async_trait::async_trait;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;
use thiserror::Error;

pub mod idx_calendar;
pub mod market_rules;

/// Asset class supported across desktop and mobile research workstations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetClass {
    Equity,
    Crypto,
    Fx,
    Index,
}

impl AssetClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Equity => "equity",
            Self::Crypto => "crypto",
            Self::Fx => "fx",
            Self::Index => "index",
        }
    }
}

/// Canonical instrument identifier: venue + symbol + asset_class + quote_currency.
/// Never key instruments by ticker alone.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct InstrumentId {
    pub venue: String,
    pub symbol: String,
    pub asset_class: AssetClass,
    pub quote_currency: String,
}

impl InstrumentId {
    pub fn new(
        venue: impl Into<String>,
        symbol: impl Into<String>,
        asset_class: AssetClass,
        quote_currency: impl Into<String>,
    ) -> Result<Self, MarketError> {
        let venue = venue.into().trim().to_uppercase();
        let symbol = symbol.into().trim().to_uppercase();
        let quote_currency = quote_currency.into().trim().to_uppercase();
        if venue.is_empty() || symbol.is_empty() || quote_currency.is_empty() {
            return Err(MarketError::InvalidInput(
                "InstrumentId requires non-empty venue, symbol, and quote_currency".into(),
            ));
        }
        Ok(Self {
            venue,
            symbol,
            asset_class,
            quote_currency,
        })
    }

    pub fn canonical_key(&self) -> String {
        format!(
            "{}:{}:{}:{}",
            self.venue,
            self.symbol,
            self.asset_class.as_str(),
            self.quote_currency
        )
    }

    pub fn parse_canonical(key: &str) -> Result<Self, MarketError> {
        let parts: Vec<&str> = key.split(':').collect();
        if parts.len() != 4 {
            return Err(MarketError::InvalidInput(format!(
                "Invalid canonical InstrumentId '{key}'"
            )));
        }
        let asset_class = match parts[2] {
            "equity" => AssetClass::Equity,
            "crypto" => AssetClass::Crypto,
            "fx" => AssetClass::Fx,
            "index" => AssetClass::Index,
            other => {
                return Err(MarketError::InvalidInput(format!(
                    "Unknown asset class '{other}'"
                )))
            }
        };
        Self::new(parts[0], parts[1], asset_class, parts[3])
    }
}

impl fmt::Display for InstrumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonical_key())
    }
}

/// Supported OHLCV timeframes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Interval {
    #[serde(rename = "1m")]
    M1,
    #[serde(rename = "5m")]
    M5,
    #[serde(rename = "15m")]
    M15,
    #[serde(rename = "30m")]
    M30,
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "4h")]
    H4,
    #[serde(rename = "1d")]
    D1,
    #[serde(rename = "1w")]
    W1,
    #[serde(rename = "1M")]
    Mo1,
}

impl Interval {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::M1 => "1m",
            Self::M5 => "5m",
            Self::M15 => "15m",
            Self::M30 => "30m",
            Self::H1 => "1h",
            Self::H4 => "4h",
            Self::D1 => "1d",
            Self::W1 => "1w",
            Self::Mo1 => "1M",
        }
    }

    pub fn duration_ms(&self) -> i64 {
        match self {
            Self::M1 => 60_000,
            Self::M5 => 300_000,
            Self::M15 => 900_000,
            Self::M30 => 1_800_000,
            Self::H1 => 3_600_000,
            Self::H4 => 14_400_000,
            Self::D1 => 86_400_000,
            Self::W1 => 604_800_000,
            Self::Mo1 => 2_592_000_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VolumeKind {
    ExchangeVolume,
    TickVolume,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Instrument {
    pub id: InstrumentId,
    pub name: String,
    pub tick_size: Decimal,
    pub lot_size: Decimal,
    pub timezone: String,
    pub sector: Option<String>,
    pub active: bool,
}

/// Normalized OHLCV bar with strict provenance and revision tracking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bar {
    pub instrument_id: InstrumentId,
    pub interval: Interval,
    pub open_ts: i64,
    pub close_ts: i64,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub volume: Decimal,
    pub volume_kind: VolumeKind,
    pub provider_id: String,
    pub revision: u32,
    pub is_final: bool,
    pub received_ts: i64,
}

impl Bar {
    pub fn validate(&self) -> Result<(), MarketError> {
        if self.open_ts >= self.close_ts {
            return Err(MarketError::InvalidInput(
                "Bar open_ts must be < close_ts".into(),
            ));
        }
        if self.high < self.low
            || self.high < self.open
            || self.high < self.close
            || self.low > self.open
            || self.low > self.close
        {
            return Err(MarketError::InvalidInput("Bar violates OHLC bounds".into()));
        }
        if self.open <= Decimal::ZERO || self.low <= Decimal::ZERO || self.volume < Decimal::ZERO {
            return Err(MarketError::InvalidInput(
                "Bar prices must be positive and volume non-negative".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderEntitlement {
    PublicFree,
    ApiKeyRequired,
    AuthorizedImportOnly,
    LicensedPaid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderStatus {
    pub id: String,
    pub name: String,
    pub entitlement: ProviderEntitlement,
    pub configured: bool,
    pub healthy: bool,
    pub delay_label: String,
    pub terms_url: String,
    pub last_sync_ts: Option<i64>,
    pub last_latency_ms: Option<u64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorporateAction {
    pub id: String,
    pub instrument_id: InstrumentId,
    pub action_type: String,
    pub effective_ts: i64,
    pub available_ts: i64,
    pub ratio: Decimal,
    pub cash_amount: Decimal,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexMembership {
    pub index_id: String,
    pub instrument_id: InstrumentId,
    pub valid_from: i64,
    pub valid_to: Option<i64>,
    pub available_ts: i64,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filing {
    pub id: String,
    pub instrument_id: InstrumentId,
    pub period_end: String,
    pub published_ts: i64,
    pub received_ts: i64,
    pub revision: u32,
    pub currency: String,
    pub source_url: String,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinancialFact {
    pub filing_id: String,
    pub concept: String,
    pub dimension: String,
    pub period_start: String,
    pub period_end: String,
    pub value: Option<Decimal>,
    pub unit: String,
    pub scale: i64,
    pub page: Option<u32>,
    pub confidence: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvestorType {
    Foreign,
    Domestic,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrokerFlowRecord {
    pub instrument_id: InstrumentId,
    pub provider_id: String,
    pub session_date: String,
    pub broker_code: String,
    pub segment: String,
    pub investor_type: InvestorType,
    pub revision: u32,
    pub buy_volume: Decimal,
    pub sell_volume: Decimal,
    pub buy_value: Decimal,
    pub sell_value: Decimal,
    pub avg_buy_price: Option<Decimal>,
    pub avg_sell_price: Option<Decimal>,
    pub available_ts: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookLevel {
    pub price: Decimal,
    pub quantity: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderBookSnapshot {
    pub instrument_id: InstrumentId,
    pub provider_id: String,
    pub sequence: u64,
    pub event_ts: i64,
    pub received_ts: i64,
    pub bids: Vec<BookLevel>,
    pub asks: Vec<BookLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderBookDelta {
    pub instrument_id: InstrumentId,
    pub provider_id: String,
    pub first_sequence: u64,
    pub final_sequence: u64,
    pub event_ts: i64,
    pub received_ts: i64,
    pub bids: Vec<BookLevel>,
    pub asks: Vec<BookLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewsDocument {
    pub id: String,
    pub title: String,
    pub source_name: String,
    pub source_url: String,
    pub published_ts: i64,
    pub received_ts: i64,
    pub content_hash: String,
    pub summary_text: String,
    pub language: String,
    pub rights: String,
    pub instrument_tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SentimentRecord {
    pub document_id: String,
    pub model_version: String,
    pub score: f64,
    pub uncertainty: f64,
    pub language: String,
    pub evidence_spans: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawingAnchor {
    pub ts: i64,
    pub price: Decimal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Drawing {
    pub id: String,
    pub instrument_id: InstrumentId,
    pub interval: Interval,
    pub workspace_id: String,
    pub drawing_type: String,
    pub anchors: Vec<DrawingAnchor>,
    pub style_json: serde_json::Value,
    pub note: Option<String>,
    pub locked: bool,
    pub hidden: bool,
    pub z_order: i32,
    pub revision: u32,
    pub updated_ts: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalDirection {
    Buy,
    Sell,
    Hold,
    Abstain,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignalEvidence {
    pub evidence_id: String,
    pub source: String,
    pub available_ts: i64,
    pub contribution: f64,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signal {
    pub id: String,
    pub instrument_id: InstrumentId,
    pub strategy_version: String,
    pub as_of: i64,
    pub horizon: String,
    pub direction: SignalDirection,
    pub score: i32,
    pub confidence_type: String,
    pub confidence_value: f64,
    pub invalidation_price: Option<Decimal>,
    pub freshness: String,
    pub reason: String,
    pub inputs_hash: String,
    pub evidence: Vec<SignalEvidence>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperOrderStatus {
    Pending,
    Filled,
    Rejected,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaperOrder {
    pub id: String,
    pub account_id: String,
    pub idempotency_key: String,
    pub instrument_id: InstrumentId,
    pub side: OrderSide,
    pub qty: Decimal,
    pub limit_price: Option<Decimal>,
    pub status: PaperOrderStatus,
    pub rejection_reason: Option<String>,
    pub created_ts: i64,
    pub simulated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaperFill {
    pub id: String,
    pub order_id: Option<String>,
    pub run_id: Option<String>,
    pub instrument_id: InstrumentId,
    pub side: OrderSide,
    pub qty: Decimal,
    pub price: Decimal,
    pub fees: Decimal,
    pub slippage: Decimal,
    pub timestamp: i64,
    pub simulated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub id: String,
    pub account_id: String,
    pub transaction_id: String,
    pub currency: String,
    pub amount: Decimal,
    pub kind: String,
    pub ts: i64,
}

/// Typed event envelope for bounded event bus and replay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventEnvelope<T> {
    pub event_id: String,
    pub schema_version: u16,
    pub source: String,
    pub instrument: Option<InstrumentId>,
    pub event_time: i64,
    pub received_at: i64,
    pub sequence: Option<u64>,
    pub correlation_id: String,
    pub payload: T,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum MarketEvent {
    BarClosed(Bar),
    QuoteUpdated {
        instrument_id: InstrumentId,
        price: Decimal,
        ts: i64,
    },
    BookSnapshot(OrderBookSnapshot),
    BookDelta(OrderBookDelta),
    FilingAvailable(Filing),
    BrokerFlowUpdated {
        instrument_id: InstrumentId,
        session_date: String,
    },
    SignalComputed(Signal),
    PaperOrderSubmitted(PaperOrder),
    PaperFill(PaperFill),
    DataGap {
        provider_id: String,
        instrument_id: InstrumentId,
        expected_seq: u64,
        got_seq: u64,
    },
    DataStale {
        provider_id: String,
        instrument_id: InstrumentId,
        last_ts: i64,
    },
}

/// Typed application errors enforced across IPC, FFI, and providers.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", content = "message", rename_all = "snake_case")]
pub enum MarketError {
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Entitlement required: {0}")]
    Entitlement(String),
    #[error("Rate limited: {0}")]
    RateLimited(String),
    #[error("Stale data: {0}")]
    Stale(String),
    #[error("Sequence or history gap: {0}")]
    Gap(String),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    #[error("Offline: {0}")]
    Offline(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Port for secret storage (Windows Credential Manager / Android Keystore).
pub trait SecretStore: Send + Sync {
    fn get_secret(&self, key: &str) -> Result<Option<String>, MarketError>;
    fn set_secret(&self, key: &str, value: &str) -> Result<(), MarketError>;
    fn delete_secret(&self, key: &str) -> Result<(), MarketError>;
}

/// Port for market data providers.
#[async_trait]
pub trait MarketDataProvider: Send + Sync {
    fn provider_id(&self) -> &str;
    fn status(&self) -> ProviderStatus;
    async fn list_instruments(&self) -> Result<Vec<Instrument>, MarketError>;
    async fn fetch_history(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError>;
    async fn fetch_order_book(
        &self,
        _instrument: &InstrumentId,
        _limit: usize,
    ) -> Result<OrderBookSnapshot, MarketError> {
        Err(MarketError::Entitlement(format!(
            "Order book not supported by provider {}",
            self.provider_id()
        )))
    }
}

/// Grounded AI output contract — advisory only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroundedExplanation {
    pub as_of: String,
    pub thesis: String,
    pub evidence_ids: Vec<String>,
    pub risks: Vec<String>,
    pub conflicting_evidence: Vec<String>,
    pub missing_data: Vec<String>,
    pub abstain: bool,
}

/// Real latest market quotation with full provenance and session state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveQuote {
    pub instrument_id: InstrumentId,
    pub price: f64,
    pub change_pct: Option<f64>,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
    pub volume_24h: Option<f64>,
    pub provider_id: String,
    pub venue: String,
    pub market_state: String,
    pub as_of_ts: i64,
    pub retrieved_ts: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceItem {
    pub evidence_id: String,
    pub source: String,
    pub available_ts: i64,
    pub snippet: String,
    pub numeric_facts: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn instrument_id_canonical_roundtrip() {
        let id = InstrumentId::new("idx", "bbca", AssetClass::Equity, "idr").unwrap();
        assert_eq!(id.canonical_key(), "IDX:BBCA:equity:IDR");
        let parsed = InstrumentId::parse_canonical(&id.canonical_key()).unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn instrument_id_rejects_empty_fields() {
        assert!(InstrumentId::new("", "BBCA", AssetClass::Equity, "IDR").is_err());
        assert!(InstrumentId::new("IDX", "", AssetClass::Equity, "IDR").is_err());
    }

    proptest! {
        #[test]
        fn bar_validation_rejects_inverted_high_low(
            low in 100i64..10000i64,
            delta in 1i64..500i64,
        ) {
            let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
            let valid = Bar {
                instrument_id: id.clone(),
                interval: Interval::H1,
                open_ts: 1_700_000_000_000,
                close_ts: 1_700_003_600_000,
                open: Decimal::from(low),
                high: Decimal::from(low + delta),
                low: Decimal::from(low),
                close: Decimal::from(low + delta),
                volume: Decimal::from(10),
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "binance".into(),
                revision: 1,
                is_final: true,
                received_ts: 1_700_003_601_000,
            };
            prop_assert!(valid.validate().is_ok());

            let invalid = Bar {
                high: Decimal::from(low - 1),
                ..valid
            };
            prop_assert!(invalid.validate().is_err());
        }
    }
}
