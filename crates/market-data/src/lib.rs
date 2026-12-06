//! Authorized market-data adapters, bounded event bus, sequence-gap recovery,
//! OS credential vault integration, and authorized CSV/JSON importers.

use async_trait::async_trait;
use market_plus_domain::{
    sha256_hex, AssetClass, Bar, BookLevel, BrokerFlowRecord, CorporateAction, EventEnvelope,
    Filing, FinancialFact, IndexMembership, Instrument, InstrumentId, Interval, InvestorType,
    LiveQuote, MarketDataProvider, MarketError, MarketEvent, NewsDocument, OrderBookDelta,
    OrderBookSnapshot, ProviderEntitlement, ProviderStatus, SecretStore, VolumeKind,
};
use reqwest::Client;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::broadcast;

mod indodax;
pub use indodax::IndodaxProvider;

/// Bounded event bus with dedupe tracking and backpressure visibility.
#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<EventEnvelope<MarketEvent>>,
    seen_ids: Arc<Mutex<VecDeque<String>>>,
    seen_set: Arc<Mutex<HashSet<String>>>,
    max_seen: usize,
    dropped_or_deduped: Arc<AtomicU64>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(16));
        Self {
            sender,
            seen_ids: Arc::new(Mutex::new(VecDeque::new())),
            seen_set: Arc::new(Mutex::new(HashSet::new())),
            max_seen: 4096,
            dropped_or_deduped: Arc::new(AtomicU64::new(0)),
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<EventEnvelope<MarketEvent>> {
        self.sender.subscribe()
    }

    /// Publishes an event if not already seen. Returns `Ok(true)` if published, `Ok(false)` if deduped.
    pub fn publish(&self, env: EventEnvelope<MarketEvent>) -> Result<bool, MarketError> {
        {
            let mut set = self
                .seen_set
                .lock()
                .map_err(|_| MarketError::Internal("dedupe lock poisoned".into()))?;
            let mut q = self
                .seen_ids
                .lock()
                .map_err(|_| MarketError::Internal("dedupe queue lock poisoned".into()))?;
            if set.contains(&env.event_id) {
                self.dropped_or_deduped.fetch_add(1, Ordering::Relaxed);
                return Ok(false);
            }
            set.insert(env.event_id.clone());
            q.push_back(env.event_id.clone());
            while q.len() > self.max_seen {
                if let Some(old) = q.pop_front() {
                    set.remove(&old);
                }
            }
        }
        let _ = self.sender.send(env);
        Ok(true)
    }

    pub fn deduped_count(&self) -> u64 {
        self.dropped_or_deduped.load(Ordering::Relaxed)
    }
}

/// Registry of explicit cancellation flags for long-running async jobs.
#[derive(Clone, Default)]
pub struct CancellationRegistry {
    tokens: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
}

impl CancellationRegistry {
    pub fn register(&self, job_id: &str) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut map) = self.tokens.lock() {
            map.insert(job_id.to_string(), flag.clone());
        }
        flag
    }

    pub fn cancel(&self, job_id: &str) -> bool {
        if let Ok(map) = self.tokens.lock() {
            if let Some(flag) = map.get(job_id) {
                flag.store(true, Ordering::SeqCst);
                return true;
            }
        }
        false
    }

    pub fn remove(&self, job_id: &str) {
        if let Ok(mut map) = self.tokens.lock() {
            map.remove(job_id);
        }
    }
}

/// Sequence-checked order-book reconstructor (ADR-003). Never silently drops gaps.
#[derive(Debug, Default)]
pub struct OrderBookReconstructor {
    last_sequence: Option<u64>,
    bids: BTreeMap<String, Decimal>,
    asks: BTreeMap<String, Decimal>,
    invalidated: bool,
}

impl OrderBookReconstructor {
    pub fn apply_snapshot(&mut self, snap: &OrderBookSnapshot) {
        self.bids.clear();
        self.asks.clear();
        for b in &snap.bids {
            if b.quantity > Decimal::ZERO {
                self.bids.insert(pad_price_key(b.price), b.quantity);
            }
        }
        for a in &snap.asks {
            if a.quantity > Decimal::ZERO {
                self.asks.insert(pad_price_key(a.price), a.quantity);
            }
        }
        self.last_sequence = Some(snap.sequence);
        self.invalidated = false;
    }

    pub fn apply_delta(&mut self, delta: &OrderBookDelta) -> Result<(), MarketError> {
        let Some(last) = self.last_sequence else {
            self.invalidated = true;
            return Err(MarketError::Gap(
                "Delta received before initial order-book snapshot".into(),
            ));
        };
        if self.invalidated {
            return Err(MarketError::Gap(
                "Order book is invalidated; snapshot resync required".into(),
            ));
        }
        // Ignore stale deltas already covered by snapshot
        if delta.final_sequence <= last {
            return Ok(());
        }
        let expected_next = last + 1;
        if delta.first_sequence > expected_next {
            self.invalidated = true;
            self.bids.clear();
            self.asks.clear();
            return Err(MarketError::Gap(format!(
                "Order-book sequence gap: expected <= {expected_next}, got {}",
                delta.first_sequence
            )));
        }
        for b in &delta.bids {
            let k = pad_price_key(b.price);
            if b.quantity <= Decimal::ZERO {
                self.bids.remove(&k);
            } else {
                self.bids.insert(k, b.quantity);
            }
        }
        for a in &delta.asks {
            let k = pad_price_key(a.price);
            if a.quantity <= Decimal::ZERO {
                self.asks.remove(&k);
            } else {
                self.asks.insert(k, a.quantity);
            }
        }
        self.last_sequence = Some(delta.final_sequence);
        Ok(())
    }

    pub fn is_valid(&self) -> bool {
        !self.invalidated && self.last_sequence.is_some()
    }

    pub fn sequence(&self) -> Option<u64> {
        self.last_sequence
    }

    pub fn top_levels(&self, depth: usize) -> (Vec<BookLevel>, Vec<BookLevel>) {
        let bids = self
            .bids
            .iter()
            .rev()
            .take(depth)
            .filter_map(|(k, q)| {
                Decimal::from_str(k.trim_start_matches('0'))
                    .ok()
                    .map(|p| BookLevel {
                        price: p,
                        quantity: *q,
                    })
            })
            .collect();
        let asks = self
            .asks
            .iter()
            .take(depth)
            .filter_map(|(k, q)| {
                Decimal::from_str(k.trim_start_matches('0'))
                    .ok()
                    .map(|p| BookLevel {
                        price: p,
                        quantity: *q,
                    })
            })
            .collect();
        (bids, asks)
    }
}

fn pad_price_key(p: Decimal) -> String {
    let s = p.normalize().to_string();
    let (int_part, frac_part) = match s.split_once('.') {
        Some((i, f)) => (i, f),
        None => (s.as_str(), ""),
    };
    if frac_part.is_empty() {
        format!("{int_part:0>18}")
    } else {
        format!("{int_part:0>18}.{frac_part}")
    }
}

/// Deterministic exponential backoff with bounded jitter for WebSocket reconnects.
pub fn compute_reconnect_backoff_ms(attempt: u32, base_ms: u64, max_ms: u64) -> u64 {
    let exp = 1u64.checked_shl(attempt.min(10)).unwrap_or(1024);
    let raw = base_ms.saturating_mul(exp).min(max_ms);
    let jitter = (attempt as u64 * 137) % (raw / 4 + 1);
    (raw + jitter).min(max_ms)
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StreamKlineUpdate {
    pub event_ts: i64,
    pub bar: Bar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KlineStreamMessage {
    Connected {
        reconnected: bool,
    },
    Tick(StreamKlineUpdate),
    Gap {
        expected_open_ts: i64,
        got_open_ts: i64,
    },
    Reconnecting {
        attempt: u32,
        wait_ms: u64,
        reason: String,
    },
}

/// Detects skipped kline intervals between successive stream packets.
pub fn detect_kline_gap(
    prev_open_ts: Option<i64>,
    next_open_ts: i64,
    interval: Interval,
) -> Option<(u64, u64)> {
    let prev = prev_open_ts?;
    let max_step = match interval {
        Interval::Mo1 => 32 * 86_400_000,
        other => other.duration_ms(),
    };
    if next_open_ts > prev.saturating_add(max_step) {
        let expected = prev.saturating_add(interval.duration_ms()).max(0) as u64;
        Some((expected, next_open_ts.max(0) as u64))
    } else {
        None
    }
}

/// In-memory secret store for tests or platforms injecting Keystore externally.
#[derive(Default)]
pub struct InMemorySecretStore {
    map: Mutex<HashMap<String, String>>,
}

impl SecretStore for InMemorySecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, MarketError> {
        let guard = self
            .map
            .lock()
            .map_err(|_| MarketError::Internal("secret lock poisoned".into()))?;
        Ok(guard.get(key).cloned())
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), MarketError> {
        let mut guard = self
            .map
            .lock()
            .map_err(|_| MarketError::Internal("secret lock poisoned".into()))?;
        guard.insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn delete_secret(&self, key: &str) -> Result<(), MarketError> {
        let mut guard = self
            .map
            .lock()
            .map_err(|_| MarketError::Internal("secret lock poisoned".into()))?;
        guard.remove(key);
        Ok(())
    }
}

#[cfg(not(target_os = "android"))]
pub struct OsSecretStore {
    service_name: String,
}

#[cfg(not(target_os = "android"))]
impl Default for OsSecretStore {
    fn default() -> Self {
        Self {
            service_name: "com.adriansyahabidin.marketplus".into(),
        }
    }
}

#[cfg(not(target_os = "android"))]
impl SecretStore for OsSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, MarketError> {
        let entry = keyring::Entry::new(&self.service_name, key)
            .map_err(|e| MarketError::Internal(format!("Keyring init failed: {e}")))?;
        match entry.get_password() {
            Ok(val) => Ok(Some(val)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(MarketError::Unauthorized(format!(
                "Credential store read error: {e}"
            ))),
        }
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), MarketError> {
        if value.trim().is_empty() {
            return Err(MarketError::InvalidInput(
                "Secret value cannot be empty".into(),
            ));
        }
        let entry = keyring::Entry::new(&self.service_name, key)
            .map_err(|e| MarketError::Internal(format!("Keyring init failed: {e}")))?;
        entry
            .set_password(value)
            .map_err(|e| MarketError::Internal(format!("Credential store write error: {e}")))
    }

    fn delete_secret(&self, key: &str) -> Result<(), MarketError> {
        let entry = keyring::Entry::new(&self.service_name, key)
            .map_err(|e| MarketError::Internal(format!("Keyring init failed: {e}")))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(MarketError::Internal(format!(
                "Credential store delete error: {e}"
            ))),
        }
    }
}

/// Aggregated executed trade print from spot exchange with buyer-maker aggressor flag.
#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct AggTrade {
    pub id: u64,
    pub price: f64,
    pub qty: f64,
    pub ts: i64,
    pub is_buyer_maker: bool,
}

/// Perpetual futures positioning & open-interest snapshot.
/// Missing or unprovided fields stay `None` — never fabricated as zero or neutral defaults.
#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct DerivativesStatPoint {
    pub ts_sec: i64,
    pub open_interest: Option<f64>,
    pub mark_price: Option<f64>,
    pub lsr_account: Option<f64>,
    pub lsr_taker: Option<f64>,
    pub top_lsr_size: Option<f64>,
    pub long_liq_usd: Option<f64>,
    pub short_liq_usd: Option<f64>,
}

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct DerivativesSnapshot {
    pub venue: String,
    pub contract: String,
    pub latest_oi: Option<f64>,
    pub oi_delta_pct: Option<f64>,
    pub mark_price: Option<f64>,
    pub funding_rate_pct: Option<f64>,
    pub lsr_account: Option<f64>,
    pub lsr_taker: Option<f64>,
    pub top_lsr_size: Option<f64>,
    pub long_liq_usd: Option<f64>,
    pub short_liq_usd: Option<f64>,
    pub points: Vec<DerivativesStatPoint>,
}

/// Sliding-window per-provider rate budget tracker (60-second window).
#[derive(Debug, Clone)]
pub struct ProviderRateBudget {
    max_per_min: usize,
    timestamps_ms: Arc<Mutex<VecDeque<i64>>>,
}

impl ProviderRateBudget {
    pub fn new(max_per_min: usize) -> Self {
        Self {
            max_per_min: max_per_min.max(1),
            timestamps_ms: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    pub fn try_acquire(&self, provider_id: &str) -> Result<(), MarketError> {
        let now = chrono::Utc::now().timestamp_millis();
        self.try_acquire_at(provider_id, now)
    }

    pub fn try_acquire_at(&self, provider_id: &str, now_ms: i64) -> Result<(), MarketError> {
        let mut q = self
            .timestamps_ms
            .lock()
            .map_err(|_| MarketError::Internal("rate budget lock poisoned".into()))?;
        let cutoff = now_ms - 60_000;
        while q.front().map(|&t| t <= cutoff).unwrap_or(false) {
            q.pop_front();
        }
        if q.len() >= self.max_per_min {
            return Err(MarketError::RateLimited(format!(
                "Local rate budget reached for {provider_id} ({}/min)",
                self.max_per_min
            )));
        }
        q.push_back(now_ms);
        Ok(())
    }
}

/// Validates that any user-supplied API credential declares no trading/withdrawal capability.
/// Market Plus is strictly an analysis tool and refuses execution or transfer permissions.
pub fn validate_readonly_provider_key(key_name: &str, value: &str) -> Result<(), MarketError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(MarketError::InvalidInput(
            "API key value cannot be empty".into(),
        ));
    }
    let lower = trimmed.to_lowercase();
    let forbidden_markers = [
        "trade",
        "withdraw",
        "transfer",
        "place_order",
        "create_order",
        "execute",
        "margin_borrow",
        "futures_write",
        "spot_trade",
        "order:write",
    ];
    if let Some(found) = forbidden_markers.iter().find(|m| lower.contains(**m)) {
        return Err(MarketError::Unauthorized(format!(
            "Refused key for '{key_name}': permission marker '{found}' indicates trading or withdrawal access. Only read-only market-data keys are permitted."
        )));
    }
    Ok(())
}

/// Builds an HTTP client with bounded connect/total timeouts and custom CA bundle from `SSL_CERT_FILE`.
fn build_http_client(user_agent: &str, timeout_secs: u64) -> Client {
    let mut builder = Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(timeout_secs.max(15)))
        .user_agent(user_agent);
    if let Ok(ca_path) = std::env::var("SSL_CERT_FILE") {
        if let Ok(bytes) = std::fs::read(&ca_path) {
            if let Ok(certs) = reqwest::Certificate::from_pem_bundle(&bytes) {
                for cert in certs {
                    builder = builder.add_root_certificate(cert);
                }
            } else if let Ok(cert) = reqwest::Certificate::from_pem(&bytes) {
                builder = builder.add_root_certificate(cert);
            }
        }
    }
    builder.build().unwrap_or_else(|_| Client::new())
}

/// Returns `true` when an HTTP status warrants a short jittered backoff retry.
pub fn should_retry_http_status(status: reqwest::StatusCode) -> bool {
    status.is_server_error() || status.as_u16() == 429 || status.as_u16() == 408
}

/// Sends a GET request up to 3 attempts with deterministic exponential backoff + bounded jitter.
async fn send_get_with_retry(
    client: &Client,
    url: &str,
) -> Result<reqwest::Response, reqwest::Error> {
    let max_attempts = 3u32;
    let mut attempt = 0u32;
    loop {
        match client.get(url).send().await {
            Ok(resp) if should_retry_http_status(resp.status()) && attempt + 1 < max_attempts => {
                let retry_after_ms = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<u64>().ok())
                    .map(|secs| secs.saturating_mul(1000).min(5_000));
                let wait_ms = retry_after_ms
                    .unwrap_or_else(|| compute_reconnect_backoff_ms(attempt, 350, 2_500));
                attempt += 1;
                tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            }
            Ok(resp) => return Ok(resp),
            Err(_err) if attempt + 1 < max_attempts => {
                let wait_ms = compute_reconnect_backoff_ms(attempt, 350, 2_500);
                attempt += 1;
                tokio::time::sleep(Duration::from_millis(wait_ms)).await;
            }
            Err(err) => return Err(err),
        }
    }
}

/// Public Binance Spot adapter (uses `data-api.binance.vision` default public endpoint).
pub struct BinanceProvider {
    client: Client,
    base_url: String,
    rate_budget: ProviderRateBudget,
    last_status: Mutex<ProviderStatus>,
    catalog_cache: Mutex<Option<(std::time::Instant, Vec<Instrument>)>>,
}

impl Default for BinanceProvider {
    fn default() -> Self {
        Self::new("https://data-api.binance.vision")
    }
}

impl BinanceProvider {
    pub fn new(base_url: impl Into<String>) -> Self {
        let client = build_http_client("MarketPlus/2.1.0", 15);
        Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            rate_budget: ProviderRateBudget::new(90),
            last_status: Mutex::new(ProviderStatus {
                id: "binance_public".into(),
                name: "Binance Public Spot".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: true,
                delay_label: "Real-time Public".into(),
                terms_url: "https://developers.binance.com/en/docs/introduction".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: None,
            }),
            catalog_cache: Mutex::new(None),
        }
    }

    fn friendly_crypto_name(base: &str, quote: &str) -> String {
        let asset = match base {
            "BTC" => "Bitcoin",
            "ETH" => "Ethereum",
            "BNB" => "BNB",
            "LTC" => "Litecoin",
            "XRP" => "Ripple (XRP)",
            "SOL" => "Solana",
            "TRX" => "TRON",
            "DOGE" => "Dogecoin",
            "ADA" => "Cardano",
            "AVAX" => "Avalanche",
            "DOT" => "Polkadot",
            "LINK" => "Chainlink",
            "TON" => "Toncoin",
            "SUI" => "Sui",
            other => other,
        };
        format!("{asset} / {quote}")
    }

    pub fn parse_exchange_info_json(json_text: &str) -> Result<Vec<Instrument>, MarketError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct RawFilter {
            filter_type: String,
            tick_size: Option<String>,
            step_size: Option<String>,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct RawSym {
            symbol: String,
            status: String,
            base_asset: String,
            quote_asset: String,
            filters: Option<Vec<RawFilter>>,
        }
        #[derive(Deserialize)]
        struct RawInfo {
            symbols: Vec<RawSym>,
        }
        let parsed: RawInfo = serde_json::from_str(json_text).map_err(|e| {
            MarketError::InvalidInput(format!("Binance exchangeInfo JSON error: {e}"))
        })?;
        let mut out = Vec::new();
        for s in parsed.symbols {
            if s.status != "TRADING" || (s.quote_asset != "USDT" && s.quote_asset != "BTC") {
                continue;
            }
            let Ok(iid) = InstrumentId::new(
                "BINANCE",
                s.symbol.to_uppercase(),
                AssetClass::Crypto,
                s.quote_asset.clone(),
            ) else {
                continue;
            };
            let mut tick = Decimal::new(1, 4);
            let mut lot = Decimal::new(1, 3);
            if let Some(filters) = s.filters {
                for f in filters {
                    if f.filter_type == "PRICE_FILTER" {
                        if let Some(ts) = f.tick_size.and_then(|v| Decimal::from_str(&v).ok()) {
                            if ts > Decimal::ZERO {
                                tick = ts.normalize();
                            }
                        }
                    } else if f.filter_type == "LOT_SIZE" {
                        if let Some(ss) = f.step_size.and_then(|v| Decimal::from_str(&v).ok()) {
                            if ss > Decimal::ZERO {
                                lot = ss.normalize();
                            }
                        }
                    }
                }
            }
            out.push(Instrument {
                id: iid,
                name: Self::friendly_crypto_name(&s.base_asset, &s.quote_asset),
                tick_size: tick,
                lot_size: lot,
                timezone: "UTC".into(),
                sector: Some("Crypto Spot".into()),
                active: true,
            });
        }
        Ok(out)
    }

    pub async fn fetch_spot_catalog(&self) -> Result<Vec<Instrument>, MarketError> {
        if let Ok(guard) = self.catalog_cache.lock() {
            if let Some((at, list)) = guard.as_ref() {
                if at.elapsed() < Duration::from_secs(600) && !list.is_empty() {
                    return Ok(list.clone());
                }
            }
        }
        self.rate_budget.try_acquire("binance_public")?;
        let url = format!("{}/api/v3/exchangeInfo?permissions=SPOT", self.base_url);
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Binance catalog error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let ms = t0.elapsed().as_millis() as u64;
        if !resp.status().is_success() {
            let msg = format!("Binance catalog HTTP {}", resp.status());
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        let list = Self::parse_exchange_info_json(&body)?;
        self.record_outcome(true, ms, None);
        if let Ok(mut guard) = self.catalog_cache.lock() {
            *guard = Some((std::time::Instant::now(), list.clone()));
        }
        Ok(list)
    }

    pub fn parse_ticker_24hr_json(
        instrument: &InstrumentId,
        json_text: &str,
        retrieved_ts: i64,
    ) -> Result<LiveQuote, MarketError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct RawTicker {
            last_price: String,
            price_change_percent: Option<String>,
            bid_price: Option<String>,
            ask_price: Option<String>,
            quote_volume: Option<String>,
            close_time: Option<i64>,
        }
        let parsed: RawTicker = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Binance ticker JSON error: {e}")))?;
        let price = parsed
            .last_price
            .parse::<f64>()
            .map_err(|_| MarketError::InvalidInput("Invalid Binance ticker lastPrice".into()))?;
        Ok(LiveQuote {
            instrument_id: instrument.clone(),
            price,
            change_pct: parsed.price_change_percent.and_then(|s| s.parse().ok()),
            bid: parsed
                .bid_price
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| *v > 0.0),
            ask: parsed
                .ask_price
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| *v > 0.0),
            volume_24h: parsed.quote_volume.and_then(|s| s.parse().ok()),
            provider_id: "binance_public".into(),
            venue: "Binance Spot".into(),
            market_state: "LIVE".into(),
            as_of_ts: parsed.close_time.unwrap_or(retrieved_ts),
            retrieved_ts,
        })
    }

    pub async fn fetch_ticker_24hr(
        &self,
        instrument: &InstrumentId,
    ) -> Result<LiveQuote, MarketError> {
        self.rate_budget.try_acquire("binance_public")?;
        let url = format!(
            "{}/api/v3/ticker/24hr?symbol={}",
            self.base_url, instrument.symbol
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Binance ticker error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let ms = t0.elapsed().as_millis() as u64;
        if !resp.status().is_success() {
            let msg = format!("Binance ticker HTTP {}", resp.status());
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        self.record_outcome(true, ms, None);
        Self::parse_ticker_24hr_json(instrument, &body, chrono::Utc::now().timestamp_millis())
    }

    pub fn parse_klines_json(
        instrument: &InstrumentId,
        interval: Interval,
        json_text: &str,
        received_ts: i64,
    ) -> Result<Vec<Bar>, MarketError> {
        let rows: Vec<Vec<serde_json::Value>> = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Binance kline JSON error: {e}")))?;
        let mut bars = Vec::with_capacity(rows.len());
        for row in rows {
            if row.len() < 7 {
                continue;
            }
            let open_ts = row[0]
                .as_i64()
                .ok_or_else(|| MarketError::InvalidInput("Missing kline open_ts".into()))?;
            let open = parse_dec_val(&row[1])?;
            let high = parse_dec_val(&row[2])?;
            let low = parse_dec_val(&row[3])?;
            let close = parse_dec_val(&row[4])?;
            let volume = parse_dec_val(&row[5])?;
            let close_ts = row[6]
                .as_i64()
                .unwrap_or(open_ts + interval.duration_ms() - 1);
            let bar = Bar {
                instrument_id: instrument.clone(),
                interval,
                open_ts,
                close_ts,
                open,
                high,
                low,
                close,
                volume,
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "binance_public".into(),
                revision: 1,
                is_final: received_ts >= close_ts,
                received_ts,
            };
            bar.validate()?;
            bars.push(bar);
        }
        Ok(bars)
    }

    pub fn parse_depth_json(
        instrument: &InstrumentId,
        json_text: &str,
        received_ts: i64,
    ) -> Result<OrderBookSnapshot, MarketError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct DepthResp {
            last_update_id: u64,
            bids: Vec<[String; 2]>,
            asks: Vec<[String; 2]>,
        }
        let parsed: DepthResp = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Binance depth JSON error: {e}")))?;
        let to_levels = |raw: &[[String; 2]]| -> Result<Vec<BookLevel>, MarketError> {
            raw.iter()
                .map(|[p, q]| {
                    Ok(BookLevel {
                        price: Decimal::from_str(p)
                            .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                        quantity: Decimal::from_str(q)
                            .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                    })
                })
                .collect()
        };
        Ok(OrderBookSnapshot {
            instrument_id: instrument.clone(),
            provider_id: "binance_public".into(),
            sequence: parsed.last_update_id,
            event_ts: received_ts,
            received_ts,
            bids: to_levels(&parsed.bids)?,
            asks: to_levels(&parsed.asks)?,
        })
    }

    pub fn parse_agg_trades_json(json_text: &str) -> Result<Vec<AggTrade>, MarketError> {
        #[derive(Deserialize)]
        struct RawAgg {
            a: u64,
            p: String,
            q: String,
            #[serde(rename = "T")]
            ts: i64,
            m: bool,
        }
        let rows: Vec<RawAgg> = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Binance aggTrades JSON error: {e}")))?;
        Ok(rows
            .into_iter()
            .filter_map(|r| {
                Some(AggTrade {
                    id: r.a,
                    price: r.p.parse().ok()?,
                    qty: r.q.parse().ok()?,
                    ts: r.ts,
                    is_buyer_maker: r.m,
                })
            })
            .collect())
    }

    pub async fn fetch_agg_trades(
        &self,
        instrument: &InstrumentId,
        limit: usize,
    ) -> Result<Vec<AggTrade>, MarketError> {
        if instrument.asset_class != AssetClass::Crypto {
            return Err(MarketError::InvalidInput(
                "BinanceProvider aggTrades only supports Crypto".into(),
            ));
        }
        self.rate_budget.try_acquire("binance_public")?;
        let url = format!(
            "{}/api/v3/aggTrades?symbol={}&limit={}",
            self.base_url,
            instrument.symbol,
            limit.clamp(10, 1000)
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Binance aggTrades error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        let ms = t0.elapsed().as_millis() as u64;
        if !status.is_success() {
            self.record_outcome(false, ms, Some(format!("Binance HTTP {status}")));
            return Err(MarketError::Internal(format!("Binance HTTP {status}")));
        }
        self.record_outcome(true, ms, None);
        Self::parse_agg_trades_json(&body)
    }

    fn record_outcome(&self, ok: bool, latency_ms: u64, err: Option<String>) {
        if let Ok(mut st) = self.last_status.lock() {
            st.healthy = ok;
            st.last_latency_ms = Some(latency_ms);
            st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
            st.last_error = err;
        }
    }

    /// Parses and origin-validates a Binance WebSocket kline packet.
    pub fn parse_stream_kline(
        instrument: &InstrumentId,
        expected_interval: Interval,
        raw_json: &str,
        received_ts: i64,
    ) -> Result<StreamKlineUpdate, MarketError> {
        let v: serde_json::Value = serde_json::from_str(raw_json)
            .map_err(|e| MarketError::InvalidInput(format!("Binance stream JSON error: {e}")))?;
        let event_type = v.get("e").and_then(|x| x.as_str()).unwrap_or_default();
        if event_type != "kline" {
            return Err(MarketError::InvalidInput(format!(
                "Unexpected Binance stream event type '{event_type}'"
            )));
        }
        let event_ts = v
            .get("E")
            .and_then(|x| x.as_i64())
            .ok_or_else(|| MarketError::InvalidInput("Missing Binance stream event_ts".into()))?;
        let k = v
            .get("k")
            .and_then(|x| x.as_object())
            .ok_or_else(|| MarketError::InvalidInput("Missing Binance kline object".into()))?;
        let pkt_symbol = k
            .get("s")
            .or_else(|| v.get("s"))
            .and_then(|x| x.as_str())
            .unwrap_or_default();
        if !pkt_symbol.eq_ignore_ascii_case(&instrument.symbol) {
            return Err(MarketError::InvalidInput(format!(
                "Binance stream symbol mismatch: expected {}, got {}",
                instrument.symbol, pkt_symbol
            )));
        }
        let pkt_interval = k.get("i").and_then(|x| x.as_str()).unwrap_or_default();
        if pkt_interval != expected_interval.as_str() {
            return Err(MarketError::InvalidInput(format!(
                "Binance stream interval mismatch: expected {}, got {}",
                expected_interval.as_str(),
                pkt_interval
            )));
        }
        let open_ts = k
            .get("t")
            .and_then(|x| x.as_i64())
            .ok_or_else(|| MarketError::InvalidInput("Missing kline open_ts".into()))?;
        let close_ts = k
            .get("T")
            .and_then(|x| x.as_i64())
            .ok_or_else(|| MarketError::InvalidInput("Missing kline close_ts".into()))?;
        let open = k
            .get("o")
            .ok_or_else(|| MarketError::InvalidInput("Missing kline open".into()))
            .and_then(parse_dec_val)?;
        let high = k
            .get("h")
            .ok_or_else(|| MarketError::InvalidInput("Missing kline high".into()))
            .and_then(parse_dec_val)?;
        let low = k
            .get("l")
            .ok_or_else(|| MarketError::InvalidInput("Missing kline low".into()))
            .and_then(parse_dec_val)?;
        let close = k
            .get("c")
            .ok_or_else(|| MarketError::InvalidInput("Missing kline close".into()))
            .and_then(parse_dec_val)?;
        let volume = k
            .get("v")
            .ok_or_else(|| MarketError::InvalidInput("Missing kline volume".into()))
            .and_then(parse_dec_val)?;
        let is_final = k
            .get("x")
            .and_then(|x| x.as_bool())
            .ok_or_else(|| MarketError::InvalidInput("Missing kline closed flag".into()))?;

        let bar = Bar {
            instrument_id: instrument.clone(),
            interval: expected_interval,
            open_ts,
            close_ts,
            open,
            high,
            low,
            close,
            volume,
            volume_kind: VolumeKind::ExchangeVolume,
            provider_id: "binance_public".into(),
            revision: 1,
            is_final,
            received_ts,
        };
        bar.validate()?;
        Ok(StreamKlineUpdate { event_ts, bar })
    }

    /// Streams real-time Binance WebSocket klines with reconnect backoff, gap detection, and channel updates.
    pub async fn stream_klines_to_channel(
        &self,
        instrument: InstrumentId,
        interval: Interval,
        bus: EventBus,
        cancel: Arc<AtomicBool>,
        updates: Option<tokio::sync::mpsc::UnboundedSender<KlineStreamMessage>>,
    ) {
        let mut attempt = 0u32;
        let mut last_open_ts: Option<i64> = None;
        let mut has_connected_before = false;
        let ws_url = format!(
            "wss://data-stream.binance.vision:9443/ws/{}@kline_{}",
            instrument.symbol.to_lowercase(),
            interval.as_str()
        );
        while !cancel.load(Ordering::SeqCst) {
            match tokio_tungstenite::connect_async(&ws_url).await {
                Ok((mut ws_stream, _)) => {
                    attempt = 0;
                    if let Some(tx) = &updates {
                        let _ = tx.send(KlineStreamMessage::Connected {
                            reconnected: has_connected_before,
                        });
                    }
                    has_connected_before = true;
                    use futures_util::StreamExt;
                    while !cancel.load(Ordering::SeqCst) {
                        match tokio::time::timeout(Duration::from_secs(30), ws_stream.next()).await
                        {
                            Ok(Some(Ok(msg))) => {
                                if !msg.is_text() {
                                    continue;
                                }
                                let Ok(txt) = msg.into_text() else {
                                    continue;
                                };
                                let now = chrono::Utc::now().timestamp_millis();
                                match Self::parse_stream_kline(&instrument, interval, &txt, now) {
                                    Ok(update) => {
                                        if let Some((expected_seq, got_seq)) = detect_kline_gap(
                                            last_open_ts,
                                            update.bar.open_ts,
                                            interval,
                                        ) {
                                            let _ = bus.publish(EventEnvelope {
                                                event_id: format!(
                                                    "ws:gap:{}:{}:{}",
                                                    instrument.symbol,
                                                    interval.as_str(),
                                                    update.bar.open_ts
                                                ),
                                                schema_version: 1,
                                                source: "binance_ws".into(),
                                                instrument: Some(instrument.clone()),
                                                event_time: update.event_ts,
                                                received_at: now,
                                                sequence: Some(got_seq),
                                                correlation_id: "ws-stream".into(),
                                                payload: MarketEvent::DataGap {
                                                    provider_id: "binance_public".into(),
                                                    instrument_id: instrument.clone(),
                                                    expected_seq,
                                                    got_seq,
                                                },
                                            });
                                            if let Some(tx) = &updates {
                                                let _ = tx.send(KlineStreamMessage::Gap {
                                                    expected_open_ts: expected_seq as i64,
                                                    got_open_ts: got_seq as i64,
                                                });
                                            }
                                        }
                                        last_open_ts = Some(update.bar.open_ts);
                                        let _ = bus.publish(EventEnvelope {
                                            event_id: format!(
                                                "ws:quote:{}:{}:{}",
                                                instrument.symbol,
                                                interval.as_str(),
                                                update.event_ts
                                            ),
                                            schema_version: 1,
                                            source: "binance_ws".into(),
                                            instrument: Some(instrument.clone()),
                                            event_time: update.event_ts,
                                            received_at: now,
                                            sequence: None,
                                            correlation_id: "ws-stream".into(),
                                            payload: MarketEvent::QuoteUpdated {
                                                instrument_id: instrument.clone(),
                                                price: update.bar.close,
                                                ts: update.event_ts,
                                            },
                                        });
                                        if update.bar.is_final {
                                            let _ = bus.publish(EventEnvelope {
                                                event_id: format!(
                                                    "ws:bar:{}:{}:{}:{}",
                                                    instrument.symbol,
                                                    interval.as_str(),
                                                    update.bar.open_ts,
                                                    update.bar.close_ts
                                                ),
                                                schema_version: 1,
                                                source: "binance_ws".into(),
                                                instrument: Some(instrument.clone()),
                                                event_time: update.event_ts,
                                                received_at: now,
                                                sequence: None,
                                                correlation_id: "ws-stream".into(),
                                                payload: MarketEvent::BarClosed(update.bar.clone()),
                                            });
                                        }
                                        if let Some(tx) = &updates {
                                            let _ = tx.send(KlineStreamMessage::Tick(update));
                                        }
                                    }
                                    Err(_) => continue,
                                }
                            }
                            Ok(Some(Err(err))) => {
                                if let Some(tx) = &updates {
                                    let wait_ms =
                                        compute_reconnect_backoff_ms(attempt, 500, 30_000);
                                    let _ = tx.send(KlineStreamMessage::Reconnecting {
                                        attempt,
                                        wait_ms,
                                        reason: err.to_string(),
                                    });
                                }
                                break;
                            }
                            Ok(None) | Err(_) => break,
                        }
                    }
                }
                Err(err) => {
                    attempt = attempt.saturating_add(1);
                    if let Some(tx) = &updates {
                        let wait_ms = compute_reconnect_backoff_ms(attempt, 500, 30_000);
                        let _ = tx.send(KlineStreamMessage::Reconnecting {
                            attempt,
                            wait_ms,
                            reason: err.to_string(),
                        });
                    }
                }
            }
            if cancel.load(Ordering::SeqCst) {
                break;
            }
            let wait_ms = compute_reconnect_backoff_ms(attempt, 500, 30_000);
            tokio::time::sleep(Duration::from_millis(wait_ms)).await;
        }
    }

    /// Connects to Binance public WebSocket kline stream with exponential backoff and cancellation.
    pub async fn stream_klines_with_backoff(
        &self,
        instrument: InstrumentId,
        interval: Interval,
        bus: EventBus,
        cancel: Arc<AtomicBool>,
    ) {
        self.stream_klines_to_channel(instrument, interval, bus, cancel, None)
            .await;
    }
}

#[async_trait]
impl MarketDataProvider for BinanceProvider {
    fn provider_id(&self) -> &str {
        "binance_public"
    }

    fn status(&self) -> ProviderStatus {
        self.last_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| ProviderStatus {
                id: "binance_public".into(),
                name: "Binance Public Spot".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: false,
                delay_label: "Real-time Public".into(),
                terms_url: "https://developers.binance.com/en/docs/introduction".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: Some("status lock error".into()),
            })
    }

    async fn list_instruments(&self) -> Result<Vec<Instrument>, MarketError> {
        Ok(vec![
            Instrument {
                id: InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT")?,
                name: "Bitcoin / Tether USD".into(),
                tick_size: Decimal::from_str("0.01").unwrap(),
                lot_size: Decimal::from_str("0.00001").unwrap(),
                timezone: "UTC".into(),
                sector: Some("Layer-1 Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "ETHUSDT", AssetClass::Crypto, "USDT")?,
                name: "Ethereum / Tether USD".into(),
                tick_size: Decimal::from_str("0.01").unwrap(),
                lot_size: Decimal::from_str("0.0001").unwrap(),
                timezone: "UTC".into(),
                sector: Some("Smart Contract Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "SOLUSDT", AssetClass::Crypto, "USDT")?,
                name: "Solana / Tether USD".into(),
                tick_size: Decimal::from_str("0.01").unwrap(),
                lot_size: Decimal::from_str("0.001").unwrap(),
                timezone: "UTC".into(),
                sector: Some("Layer-1 Crypto".into()),
                active: true,
            },
        ])
    }

    async fn fetch_history(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        if instrument.asset_class != AssetClass::Crypto {
            return Err(MarketError::InvalidInput(
                "BinanceProvider only serves Crypto instruments".into(),
            ));
        }
        self.rate_budget.try_acquire("binance_public")?;
        let url = format!(
            "{}/api/v3/klines?symbol={}&interval={}&limit={}",
            self.base_url,
            instrument.symbol,
            interval.as_str(),
            limit.clamp(1, 1000)
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Binance network error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(format!("Binance response read failed: {e}")))?;
        let ms = t0.elapsed().as_millis() as u64;
        if status.as_u16() == 429 || status.as_u16() == 418 {
            let msg = format!("Binance rate limited ({status})");
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::RateLimited(msg));
        }
        if !status.is_success() {
            let msg = format!("Binance HTTP {status}: {body}");
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        let bars = Self::parse_klines_json(
            instrument,
            interval,
            &body,
            chrono::Utc::now().timestamp_millis(),
        )?;
        self.record_outcome(true, ms, None);
        Ok(bars)
    }

    async fn fetch_order_book(
        &self,
        instrument: &InstrumentId,
        limit: usize,
    ) -> Result<OrderBookSnapshot, MarketError> {
        self.rate_budget.try_acquire("binance_public")?;
        let url = format!(
            "{}/api/v3/depth?symbol={}&limit={}",
            self.base_url,
            instrument.symbol,
            limit.clamp(5, 100)
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Binance depth error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let ms = t0.elapsed().as_millis() as u64;
        if !resp.status().is_success() {
            let msg = format!("Binance depth HTTP {}", resp.status());
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::RateLimited(msg));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        self.record_outcome(true, ms, None);
        Self::parse_depth_json(instrument, &body, chrono::Utc::now().timestamp_millis())
    }
}

/// Public Gate.io Spot adapter (fallback crypto spot venue when Binance Vision is unreachable).
pub struct GateSpotProvider {
    client: Client,
    base_url: String,
    rate_budget: ProviderRateBudget,
    last_status: Mutex<ProviderStatus>,
}

impl Default for GateSpotProvider {
    fn default() -> Self {
        Self::new("https://api.gateio.ws")
    }
}

impl GateSpotProvider {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: build_http_client("MarketPlus/2.0.0", 15),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            rate_budget: ProviderRateBudget::new(60),
            last_status: Mutex::new(ProviderStatus {
                id: "gate_spot".into(),
                name: "Gate.io Public Spot".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: true,
                delay_label: "Real-time Public Spot".into(),
                terms_url: "https://www.gate.io/docs/developers/apiv4/en/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: None,
            }),
        }
    }

    pub fn to_currency_pair(symbol: &str) -> String {
        let up = symbol.trim().to_uppercase();
        if up.contains('_') {
            return up;
        }
        if let Some(base) = up.strip_suffix("USDT") {
            return format!("{base}_USDT");
        }
        format!("{up}_USDT")
    }

    fn record_outcome(&self, ok: bool, latency_ms: u64, err: Option<String>) {
        if let Ok(mut st) = self.last_status.lock() {
            st.healthy = ok;
            st.last_latency_ms = Some(latency_ms);
            st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
            st.last_error = err;
        }
    }

    /// Gate.io `/api/v4/spot/candlesticks` array row format:
    /// `[ts_sec, quote_vol, close, high, low, open, base_vol, is_closed]`
    pub fn parse_candlesticks_json(
        instrument: &InstrumentId,
        interval: Interval,
        json_text: &str,
        received_ts: i64,
    ) -> Result<Vec<Bar>, MarketError> {
        let rows: Vec<Vec<String>> = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Gate spot klines JSON error: {e}")))?;
        let mut bars = Vec::with_capacity(rows.len());
        for row in rows {
            if row.len() < 7 {
                continue;
            }
            let ts_sec = row[0]
                .parse::<i64>()
                .map_err(|e| MarketError::InvalidInput(format!("Gate kline ts error: {e}")))?;
            let open_ts = ts_sec * 1000;
            let close_ts = open_ts + interval.duration_ms() - 1;
            let close =
                Decimal::from_str(&row[2]).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
            let high =
                Decimal::from_str(&row[3]).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
            let low =
                Decimal::from_str(&row[4]).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
            let open =
                Decimal::from_str(&row[5]).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
            let volume =
                Decimal::from_str(&row[6]).map_err(|e| MarketError::InvalidInput(e.to_string()))?;
            let is_closed = row
                .get(7)
                .map(|s| s == "true")
                .unwrap_or(received_ts >= close_ts);
            let bar = Bar {
                instrument_id: instrument.clone(),
                interval,
                open_ts,
                close_ts,
                open,
                high,
                low,
                close,
                volume,
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "gate_spot".into(),
                revision: 1,
                is_final: is_closed,
                received_ts,
            };
            bar.validate()?;
            bars.push(bar);
        }
        bars.sort_by_key(|b| b.open_ts);
        if bars.is_empty() {
            return Err(MarketError::InvalidInput(
                "Gate.io returned 0 valid spot candlesticks".into(),
            ));
        }
        Ok(bars)
    }

    pub fn parse_spot_trades_json(json_text: &str) -> Result<Vec<AggTrade>, MarketError> {
        #[derive(Deserialize)]
        struct RawTrade {
            id: String,
            create_time_ms: Option<String>,
            create_time: Option<String>,
            side: String,
            amount: String,
            price: String,
        }
        let rows: Vec<RawTrade> = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Gate spot trades JSON error: {e}")))?;
        Ok(rows
            .into_iter()
            .filter_map(|r| {
                let ts_ms = r
                    .create_time_ms
                    .as_deref()
                    .and_then(|s| s.parse::<f64>().ok())
                    .map(|f| f as i64)
                    .or_else(|| {
                        r.create_time
                            .as_deref()
                            .and_then(|s| s.parse::<i64>().ok())
                            .map(|s| s * 1000)
                    })?;
                Some(AggTrade {
                    id: r.id.parse().unwrap_or(0),
                    price: r.price.parse().ok()?,
                    qty: r.amount.parse().ok()?,
                    ts: ts_ms,
                    // "sell" taker hits bid => buyer is maker
                    is_buyer_maker: r.side.eq_ignore_ascii_case("sell"),
                })
            })
            .collect())
    }

    pub fn parse_spot_order_book_json(
        instrument: &InstrumentId,
        json_text: &str,
        received_ts: i64,
    ) -> Result<OrderBookSnapshot, MarketError> {
        #[derive(Deserialize)]
        struct GateBook {
            current: Option<u64>,
            update: Option<u64>,
            bids: Vec<[String; 2]>,
            asks: Vec<[String; 2]>,
        }
        let parsed: GateBook = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Gate spot depth JSON error: {e}")))?;
        let to_levels = |raw: &[[String; 2]]| -> Result<Vec<BookLevel>, MarketError> {
            raw.iter()
                .map(|[p, q]| {
                    Ok(BookLevel {
                        price: Decimal::from_str(p)
                            .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                        quantity: Decimal::from_str(q)
                            .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                    })
                })
                .collect()
        };
        Ok(OrderBookSnapshot {
            instrument_id: instrument.clone(),
            provider_id: "gate_spot".into(),
            sequence: parsed
                .update
                .or(parsed.current)
                .unwrap_or(received_ts as u64),
            event_ts: parsed.update.map(|u| u as i64).unwrap_or(received_ts),
            received_ts,
            bids: to_levels(&parsed.bids)?,
            asks: to_levels(&parsed.asks)?,
        })
    }

    pub async fn fetch_agg_trades(
        &self,
        instrument: &InstrumentId,
        limit: usize,
    ) -> Result<Vec<AggTrade>, MarketError> {
        self.rate_budget.try_acquire("gate_spot")?;
        let pair = Self::to_currency_pair(&instrument.symbol);
        let url = format!(
            "{}/api/v4/spot/trades?currency_pair={}&limit={}",
            self.base_url,
            pair,
            limit.clamp(10, 1000)
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Gate spot trades error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        let ms = t0.elapsed().as_millis() as u64;
        if !status.is_success() {
            let msg = format!("Gate spot trades HTTP {status}");
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        self.record_outcome(true, ms, None);
        Self::parse_spot_trades_json(&body)
    }
}

#[async_trait]
impl MarketDataProvider for GateSpotProvider {
    fn provider_id(&self) -> &str {
        "gate_spot"
    }

    fn status(&self) -> ProviderStatus {
        self.last_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| ProviderStatus {
                id: "gate_spot".into(),
                name: "Gate.io Public Spot".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: false,
                delay_label: "Real-time Public Spot".into(),
                terms_url: "https://www.gate.io/docs/developers/apiv4/en/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: Some("status lock error".into()),
            })
    }

    async fn list_instruments(&self) -> Result<Vec<Instrument>, MarketError> {
        Ok(vec![])
    }

    async fn fetch_history(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        if instrument.asset_class != AssetClass::Crypto {
            return Err(MarketError::InvalidInput(
                "GateSpotProvider only serves Crypto instruments".into(),
            ));
        }
        self.rate_budget.try_acquire("gate_spot")?;
        let iv_str = match interval {
            Interval::W1 => "7d",
            Interval::Mo1 => "30d",
            _ => interval.as_str(),
        };
        let pair = Self::to_currency_pair(&instrument.symbol);
        let url = format!(
            "{}/api/v4/spot/candlesticks?currency_pair={}&interval={}&limit={}",
            self.base_url,
            pair,
            iv_str,
            limit.clamp(1, 1000)
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Gate spot network error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        let ms = t0.elapsed().as_millis() as u64;
        if status.as_u16() == 429 {
            let msg = format!("Gate spot rate limited ({status})");
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::RateLimited(msg));
        }
        if !status.is_success() {
            let msg = format!("Gate spot HTTP {status}: {body}");
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        let bars = Self::parse_candlesticks_json(
            instrument,
            interval,
            &body,
            chrono::Utc::now().timestamp_millis(),
        )?;
        self.record_outcome(true, ms, None);
        Ok(bars)
    }

    async fn fetch_order_book(
        &self,
        instrument: &InstrumentId,
        limit: usize,
    ) -> Result<OrderBookSnapshot, MarketError> {
        self.rate_budget.try_acquire("gate_spot")?;
        let pair = Self::to_currency_pair(&instrument.symbol);
        let url = format!(
            "{}/api/v4/spot/order_book?currency_pair={}&limit={}",
            self.base_url,
            pair,
            limit.clamp(5, 100)
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Gate spot depth error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let ms = t0.elapsed().as_millis() as u64;
        if !resp.status().is_success() {
            let msg = format!("Gate spot depth HTTP {}", resp.status());
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        self.record_outcome(true, ms, None);
        Self::parse_spot_order_book_json(instrument, &body, chrono::Utc::now().timestamp_millis())
    }
}

impl GateSpotProvider {
    pub fn parse_spot_ticker_json(
        instrument: &InstrumentId,
        json_text: &str,
        retrieved_ts: i64,
    ) -> Result<LiveQuote, MarketError> {
        #[derive(Deserialize)]
        struct GateTicker {
            last: String,
            lowest_ask: Option<String>,
            highest_bid: Option<String>,
            change_percentage: Option<String>,
            quote_volume: Option<String>,
        }
        let rows: Vec<GateTicker> = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Gate ticker JSON error: {e}")))?;
        let row = rows
            .into_iter()
            .next()
            .ok_or_else(|| MarketError::InvalidInput("Empty Gate spot ticker response".into()))?;
        let price = row
            .last
            .parse::<f64>()
            .map_err(|_| MarketError::InvalidInput("Invalid Gate ticker last price".into()))?;
        Ok(LiveQuote {
            instrument_id: instrument.clone(),
            price,
            change_pct: row.change_percentage.and_then(|s| s.parse().ok()),
            bid: row
                .highest_bid
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| *v > 0.0),
            ask: row
                .lowest_ask
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| *v > 0.0),
            volume_24h: row.quote_volume.and_then(|s| s.parse().ok()),
            provider_id: "gate_spot".into(),
            venue: "Gate.io Spot".into(),
            market_state: "LIVE".into(),
            as_of_ts: retrieved_ts,
            retrieved_ts,
        })
    }

    pub async fn fetch_ticker(&self, instrument: &InstrumentId) -> Result<LiveQuote, MarketError> {
        self.rate_budget.try_acquire("gate_spot")?;
        let pair = Self::to_currency_pair(&instrument.symbol);
        let url = format!(
            "{}/api/v4/spot/tickers?currency_pair={}",
            self.base_url, pair
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Gate spot ticker error: {e}");
            self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
            MarketError::Offline(msg)
        })?;
        let ms = t0.elapsed().as_millis() as u64;
        if !resp.status().is_success() {
            let msg = format!("Gate spot ticker HTTP {}", resp.status());
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        self.record_outcome(true, ms, None);
        Self::parse_spot_ticker_json(instrument, &body, chrono::Utc::now().timestamp_millis())
    }
}

/// Public reference FX provider (Frankfurter / ECB) with explicit `TickVolume` labeling
/// plus OANDA v20 read-only entitlement gating via `SecretStore`.
pub struct FxProvider {
    client: Client,
    secrets: Arc<dyn SecretStore>,
    base_url: String,
    last_status: Mutex<ProviderStatus>,
}

impl FxProvider {
    pub async fn fetch_gold_spot(
        &self,
        instrument: &InstrumentId,
    ) -> Result<LiveQuote, MarketError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct GoldSpot {
            price: f64,
            symbol: String,
            currency: String,
            updated_at: chrono::DateTime<chrono::Utc>,
        }
        let data: GoldSpot =
            send_get_with_retry(&self.client, "https://api.gold-api.com/price/XAU")
                .await
                .and_then(reqwest::Response::error_for_status)
                .map_err(|err| MarketError::Offline(format!("Gold API: {err}")))?
                .json()
                .await
                .map_err(|err| MarketError::InvalidInput(format!("Gold API response: {err}")))?;
        if data.symbol != "XAU"
            || data.currency != "USD"
            || !data.price.is_finite()
            || data.price <= 0.0
        {
            return Err(MarketError::InvalidInput(
                "Gold API did not return a valid XAU/USD quote".into(),
            ));
        }
        Ok(LiveQuote {
            instrument_id: instrument.clone(),
            price: data.price,
            change_pct: None,
            bid: None,
            ask: None,
            volume_24h: None,
            provider_id: "gold_api".into(),
            venue: "Gold API Spot".into(),
            market_state: "Snapshot".into(),
            as_of_ts: data.updated_at.timestamp_millis(),
            retrieved_ts: chrono::Utc::now().timestamp_millis(),
        })
    }

    pub fn new(secrets: Arc<dyn SecretStore>) -> Self {
        let client = build_http_client("MarketPlus/2.0.0", 15);
        Self {
            client,
            secrets,
            base_url: "https://api.frankfurter.app".into(),
            last_status: Mutex::new(ProviderStatus {
                id: "fx_reference".into(),
                name: "Frankfurter FX Reference (ECB Daily Close)".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: true,
                delay_label: "Daily ECB Reference Close (No Intraday Bid/Ask)".into(),
                terms_url: "https://www.frankfurter.app/docs/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: None,
            }),
        }
    }

    pub fn parse_frankfurter_series(
        instrument: &InstrumentId,
        json_text: &str,
        received_ts: i64,
    ) -> Result<Vec<Bar>, MarketError> {
        #[derive(Deserialize)]
        struct Resp {
            rates: BTreeMap<String, BTreeMap<String, f64>>,
        }
        let parsed: Resp = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Frankfurter JSON error: {e}")))?;
        let mut bars = Vec::new();
        for (date_str, map) in parsed.rates {
            let Some(&rate_f64) = map.get(&instrument.quote_currency) else {
                continue;
            };
            let close = Decimal::from_f64_retain(rate_f64)
                .ok_or_else(|| MarketError::InvalidInput("Invalid FX rate value".into()))?;
            let naive = chrono::NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
                .map_err(|e| MarketError::InvalidInput(format!("Bad date {date_str}: {e}")))?;
            let open_ts = naive
                .and_hms_opt(0, 0, 0)
                .unwrap()
                .and_utc()
                .timestamp_millis();
            let close_ts = open_ts + Interval::D1.duration_ms() - 1;
            // Honest daily reference close: do not synthesize OHLC or volume from prior close.
            let bar = Bar {
                instrument_id: instrument.clone(),
                interval: Interval::D1,
                open_ts,
                close_ts,
                open: close,
                high: close,
                low: close,
                close,
                volume: Decimal::ZERO,
                volume_kind: VolumeKind::Unavailable,
                provider_id: "fx_reference".into(),
                revision: 1,
                is_final: true,
                received_ts,
            };
            bar.validate()?;
            bars.push(bar);
        }
        Ok(bars)
    }

    pub fn check_oanda_entitlement(&self) -> Result<String, MarketError> {
        self.secrets
            .get_secret("oanda_v20_api_key")?
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                MarketError::Entitlement(
                    "OANDA v20 key not configured in OS Credential Vault (note: api-fxpractice.oanda.com may also be DNS-filtered on some networks).".into(),
                )
            })
    }
}

/// Twelve Data FX intraday provider (`api.twelvedata.com`), gated behind read-only `twelvedata_api_key`.
pub struct TwelveDataFxProvider {
    client: Client,
    secrets: Arc<dyn SecretStore>,
    base_url: String,
    rate_budget: ProviderRateBudget,
    last_status: Mutex<ProviderStatus>,
}

impl TwelveDataFxProvider {
    pub fn new(secrets: Arc<dyn SecretStore>) -> Self {
        Self::with_base_url(secrets, "https://api.twelvedata.com")
    }

    pub fn with_base_url(secrets: Arc<dyn SecretStore>, base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        let configured = secrets
            .get_secret("twelvedata_api_key")
            .ok()
            .flatten()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        let client = if base_url.starts_with("http://127.0.0.1")
            || base_url.starts_with("http://localhost")
            || base_url.starts_with("http://[::1]")
        {
            Client::builder()
                .no_proxy()
                .connect_timeout(Duration::from_secs(5))
                .timeout(Duration::from_secs(15))
                .user_agent("MarketPlus/2.0.0")
                .build()
                .unwrap_or_else(|_| Client::new())
        } else {
            build_http_client("MarketPlus/2.0.0", 15)
        };
        Self {
            client,
            secrets,
            base_url,
            rate_budget: ProviderRateBudget::new(8),
            last_status: Mutex::new(ProviderStatus {
                id: "twelvedata_fx".into(),
                name: "Twelve Data FX (Intraday M1–H4)".into(),
                entitlement: ProviderEntitlement::ApiKeyRequired,
                configured,
                healthy: configured,
                delay_label: if configured {
                    "API Key Configured (Intraday FX)"
                } else {
                    "Read-Only API Key Required (Not Configured)"
                }
                .into(),
                terms_url: "https://twelvedata.com/terms".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: if configured {
                    None
                } else {
                    Some("Set read-only twelvedata_api_key in Settings for dedicated FX intraday feed.".into())
                },
            }),
        }
    }

    pub fn status(&self) -> ProviderStatus {
        let configured = self
            .secrets
            .get_secret("twelvedata_api_key")
            .ok()
            .flatten()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
        let mut st = self
            .last_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| ProviderStatus {
                id: "twelvedata_fx".into(),
                name: "Twelve Data FX".into(),
                entitlement: ProviderEntitlement::ApiKeyRequired,
                configured,
                healthy: configured,
                delay_label: "API Key Required".into(),
                terms_url: "https://twelvedata.com/terms".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: None,
            });
        st.configured = configured;
        st
    }

    pub fn parse_time_series_json(
        instrument: &InstrumentId,
        interval: Interval,
        json_text: &str,
        received_ts: i64,
    ) -> Result<Vec<Bar>, MarketError> {
        #[derive(Deserialize)]
        struct TdRow {
            datetime: String,
            open: String,
            high: String,
            low: String,
            close: String,
            volume: Option<String>,
        }
        #[derive(Deserialize)]
        struct TdResp {
            values: Option<Vec<TdRow>>,
            message: Option<String>,
        }
        let parsed: TdResp = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Twelve Data JSON error: {e}")))?;
        let values = parsed.values.ok_or_else(|| {
            MarketError::InvalidInput(
                parsed
                    .message
                    .unwrap_or_else(|| "Twelve Data response missing values".into()),
            )
        })?;
        let mut bars = Vec::with_capacity(values.len());
        let dur_ms = interval.duration_ms();
        for row in values {
            let dt = chrono::NaiveDateTime::parse_from_str(&row.datetime, "%Y-%m-%d %H:%M:%S")
                .map(|d| d.and_utc().timestamp_millis())
                .or_else(|_| {
                    chrono::NaiveDate::parse_from_str(&row.datetime, "%Y-%m-%d")
                        .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis())
                })
                .map_err(|e| MarketError::InvalidInput(format!("Bad Twelve Data date: {e}")))?;
            let vol = row
                .volume
                .as_deref()
                .and_then(|s| Decimal::from_str(s).ok())
                .unwrap_or(Decimal::ZERO);
            let bar = Bar {
                instrument_id: instrument.clone(),
                interval,
                open_ts: dt,
                close_ts: dt + dur_ms - 1,
                open: Decimal::from_str(&row.open)
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                high: Decimal::from_str(&row.high)
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                low: Decimal::from_str(&row.low)
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                close: Decimal::from_str(&row.close)
                    .map_err(|e| MarketError::InvalidInput(e.to_string()))?,
                volume: vol,
                volume_kind: if vol > Decimal::ZERO {
                    VolumeKind::TickVolume
                } else {
                    VolumeKind::Unavailable
                },
                provider_id: "twelvedata_fx".into(),
                revision: 1,
                is_final: received_ts >= (dt + dur_ms - 1),
                received_ts,
            };
            bar.validate()?;
            bars.push(bar);
        }
        bars.sort_by_key(|b| b.open_ts);
        Ok(bars)
    }

    pub async fn fetch_history(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        let key = self
            .secrets
            .get_secret("twelvedata_api_key")?
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                MarketError::Entitlement(
                    "Twelve Data FX key not configured; falling back to Yahoo Finance FX chart."
                        .into(),
                )
            })?;
        self.rate_budget.try_acquire("twelvedata_fx")?;
        let pair = if instrument.symbol.len() == 6 {
            format!("{}/{}", &instrument.symbol[..3], &instrument.symbol[3..])
        } else {
            instrument.symbol.clone()
        };
        let iv_str = match interval {
            Interval::M1 => "1min",
            Interval::M5 => "5min",
            Interval::M15 => "15min",
            Interval::M30 => "30min",
            Interval::H1 => "1h",
            Interval::H4 => "4h",
            Interval::D1 => "1day",
            Interval::W1 => "1week",
            Interval::Mo1 => "1month",
        };
        let url = format!(
            "{}/time_series?symbol={}&interval={}&outputsize={}&apikey={}",
            self.base_url,
            pair,
            iv_str,
            limit.clamp(5, 500),
            key.trim()
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Twelve Data network error: {e}");
            if let Ok(mut st) = self.last_status.lock() {
                st.healthy = false;
                st.last_latency_ms = Some(t0.elapsed().as_millis() as u64);
                st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
                st.last_error = Some(msg.clone());
            }
            MarketError::Offline(msg)
        })?;
        let ms = t0.elapsed().as_millis() as u64;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        if let Ok(mut st) = self.last_status.lock() {
            st.healthy = status.is_success();
            st.last_latency_ms = Some(ms);
            st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
            st.last_error = if status.is_success() {
                None
            } else {
                Some(format!("Twelve Data HTTP {status}"))
            };
        }
        if !status.is_success() {
            return Err(MarketError::Internal(format!("Twelve Data HTTP {status}")));
        }
        Self::parse_time_series_json(
            instrument,
            interval,
            &body,
            chrono::Utc::now().timestamp_millis(),
        )
    }
}

#[async_trait]
impl MarketDataProvider for FxProvider {
    fn provider_id(&self) -> &str {
        "fx_reference"
    }

    fn status(&self) -> ProviderStatus {
        self.last_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| ProviderStatus {
                id: "fx_reference".into(),
                name: "Frankfurter FX Reference".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: false,
                delay_label: "Daily ECB Reference".into(),
                terms_url: "https://www.frankfurter.app/docs/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: None,
            })
    }

    async fn list_instruments(&self) -> Result<Vec<Instrument>, MarketError> {
        Ok(vec![
            Instrument {
                id: InstrumentId::new("FX_REF", "USDIDR", AssetClass::Fx, "IDR")?,
                name: "US Dollar / Indonesian Rupiah (ECB Reference)".into(),
                tick_size: Decimal::from(1),
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("Major/EM FX".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("FX_REF", "EURUSD", AssetClass::Fx, "USD")?,
                name: "Euro / US Dollar (ECB Reference)".into(),
                tick_size: Decimal::from_str("0.0001").unwrap(),
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("G10 FX".into()),
                active: true,
            },
        ])
    }

    async fn fetch_history(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        if interval != Interval::D1 {
            self.check_oanda_entitlement()?;
        }
        let base = if instrument.symbol.len() >= 3 {
            &instrument.symbol[..3]
        } else {
            return Err(MarketError::InvalidInput("Invalid FX symbol".into()));
        };
        let end = chrono::Utc::now().date_naive();
        let days = (limit.clamp(5, 365) as i64) * 2;
        let start = end - chrono::Duration::days(days);
        let url = format!(
            "{}/{}..{}?from={}&to={}",
            self.base_url,
            start.format("%Y-%m-%d"),
            end.format("%Y-%m-%d"),
            base,
            instrument.quote_currency
        );
        let t0 = std::time::Instant::now();
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| MarketError::Offline(format!("FX network error: {e}")))?;
        let ms = t0.elapsed().as_millis() as u64;
        if !resp.status().is_success() {
            return Err(MarketError::Internal(format!(
                "Frankfurter HTTP {}",
                resp.status()
            )));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        if let Ok(mut st) = self.last_status.lock() {
            st.healthy = true;
            st.last_latency_ms = Some(ms);
            st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
        }
        let mut bars = Self::parse_frankfurter_series(
            instrument,
            &body,
            chrono::Utc::now().timestamp_millis(),
        )?;
        if bars.len() > limit {
            bars = bars.split_off(bars.len() - limit);
        }
        Ok(bars)
    }
}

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

/// Public Yahoo Finance chart & fundamentals adapter (real delayed/EOD IDX equities and FX M5/D1).
pub struct YahooPublicProvider {
    client: Client,
    base_url: String,
    last_status: Mutex<ProviderStatus>,
}

impl Default for YahooPublicProvider {
    fn default() -> Self {
        Self::new("https://query1.finance.yahoo.com")
    }
}

impl YahooPublicProvider {
    pub fn new(base_url: impl Into<String>) -> Self {
        let client = build_http_client(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) MarketPlus/1.1.0",
            12,
        );
        Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            last_status: Mutex::new(ProviderStatus {
                id: "yahoo_public".into(),
                name: "Yahoo Finance Public Market Feed (IDX EOD / FX Intraday)".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: true,
                delay_label: "Public Market Close / Delayed".into(),
                terms_url: "https://finance.yahoo.com/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: None,
            }),
        }
    }

    pub fn status(&self) -> ProviderStatus {
        self.last_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| ProviderStatus {
                id: "yahoo_public".into(),
                name: "Yahoo Finance Public".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: false,
                delay_label: "Public Market Close".into(),
                terms_url: "https://finance.yahoo.com/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: Some("status lock error".into()),
            })
    }

    pub fn parse_chart_json(
        instrument: &InstrumentId,
        interval: Interval,
        json_text: &str,
        received_ts: i64,
    ) -> Result<Vec<Bar>, MarketError> {
        let root: serde_json::Value = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Yahoo chart JSON error: {e}")))?;
        let res = root
            .pointer("/chart/result/0")
            .ok_or_else(|| MarketError::InvalidInput("Missing Yahoo chart result".into()))?;
        let timestamps = res
            .get("timestamp")
            .and_then(|t| t.as_array())
            .ok_or_else(|| MarketError::InvalidInput("Missing Yahoo timestamps".into()))?;
        let quote = res
            .pointer("/indicators/quote/0")
            .ok_or_else(|| MarketError::InvalidInput("Missing Yahoo quote series".into()))?;
        let opens = quote.get("open").and_then(|v| v.as_array());
        let highs = quote.get("high").and_then(|v| v.as_array());
        let lows = quote.get("low").and_then(|v| v.as_array());
        let closes = quote.get("close").and_then(|v| v.as_array());
        let volumes = quote.get("volume").and_then(|v| v.as_array());

        let (Some(o_arr), Some(h_arr), Some(l_arr), Some(c_arr)) = (opens, highs, lows, closes)
        else {
            return Err(MarketError::InvalidInput(
                "Incomplete OHLC arrays in Yahoo response".into(),
            ));
        };

        let mut bars = Vec::new();
        let dur_ms = interval.duration_ms();

        for (i, ts_val) in timestamps.iter().enumerate() {
            let Some(sec) = ts_val.as_i64() else {
                continue;
            };
            let (Some(of), Some(hf), Some(lf), Some(cf)) = (
                o_arr.get(i).and_then(|x| x.as_f64()),
                h_arr.get(i).and_then(|x| x.as_f64()),
                l_arr.get(i).and_then(|x| x.as_f64()),
                c_arr.get(i).and_then(|x| x.as_f64()),
            ) else {
                continue;
            };
            let vf = volumes
                .and_then(|a| a.get(i))
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0);
            let open_ts = sec * 1000;
            let close_ts = open_ts + dur_ms - 1;
            let to_dec = |v: f64| -> Decimal {
                let (scale, dp) = if instrument.asset_class == AssetClass::Fx {
                    if instrument.quote_currency.eq_ignore_ascii_case("JPY") {
                        (1_000.0, 3u32)
                    } else {
                        (100_000.0, 5u32)
                    }
                } else {
                    (100.0, 2u32)
                };
                Decimal::from_i128_with_scale((v * scale).round() as i128, dp).normalize()
            };
            let vol_kind = if instrument.asset_class == AssetClass::Fx {
                if vf > 0.0 {
                    VolumeKind::TickVolume
                } else {
                    VolumeKind::Unavailable
                }
            } else {
                VolumeKind::ExchangeVolume
            };
            let hi = hf.max(of).max(cf);
            let lo = lf.min(of).min(cf);
            let bar = Bar {
                instrument_id: instrument.clone(),
                interval,
                open_ts,
                close_ts,
                open: to_dec(of),
                high: to_dec(hi),
                low: to_dec(lo),
                close: to_dec(cf),
                volume: Decimal::from_f64_retain(vf.max(0.0)).unwrap_or(Decimal::ZERO),
                volume_kind: vol_kind,
                provider_id: "yahoo_public".into(),
                revision: 1,
                is_final: received_ts >= close_ts,
                received_ts,
            };
            if bar.validate().is_ok() {
                bars.push(bar);
            }
        }
        if bars.is_empty() {
            return Err(MarketError::InvalidInput(
                "Yahoo returned 0 valid completed bars".into(),
            ));
        }
        Ok(bars)
    }

    pub fn parse_chart_events_json(
        instrument: &InstrumentId,
        yahoo_symbol: &str,
        json_text: &str,
        received_ts: i64,
    ) -> Vec<CorporateAction> {
        let Ok(root) = serde_json::from_str::<serde_json::Value>(json_text) else {
            return Vec::new();
        };
        let Some(events) = root.pointer("/chart/result/0/events") else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if let Some(divs) = events.get("dividends").and_then(|d| d.as_object()) {
            for (ts_key, entry) in divs {
                let sec = entry
                    .get("date")
                    .and_then(|x| x.as_i64())
                    .or_else(|| ts_key.parse::<i64>().ok())
                    .unwrap_or(0);
                let amt = entry
                    .get("amount")
                    .and_then(|x| x.as_f64())
                    .and_then(Decimal::from_f64_retain)
                    .unwrap_or(Decimal::ZERO);
                if sec > 0 && amt > Decimal::ZERO {
                    let eff = sec * 1000;
                    out.push(CorporateAction {
                        id: format!("yf-div-{}-{sec}", instrument.symbol.to_lowercase()),
                        instrument_id: instrument.clone(),
                        action_type: "dividend".into(),
                        effective_ts: eff,
                        available_ts: eff.min(received_ts),
                        ratio: Decimal::ONE,
                        cash_amount: amt,
                        source: format!("yahoo_chart_events:{yahoo_symbol}"),
                    });
                }
            }
        }
        if let Some(splits) = events.get("splits").and_then(|s| s.as_object()) {
            for (ts_key, entry) in splits {
                let sec = entry
                    .get("date")
                    .and_then(|x| x.as_i64())
                    .or_else(|| ts_key.parse::<i64>().ok())
                    .unwrap_or(0);
                let num = entry
                    .get("numerator")
                    .and_then(|x| x.as_f64())
                    .unwrap_or(1.0);
                let den = entry
                    .get("denominator")
                    .and_then(|x| x.as_f64())
                    .unwrap_or(1.0);
                if sec > 0 && den > 0.0 && num > 0.0 {
                    let eff = sec * 1000;
                    let ratio = Decimal::from_f64_retain(num / den).unwrap_or(Decimal::ONE);
                    out.push(CorporateAction {
                        id: format!("yf-split-{}-{sec}", instrument.symbol.to_lowercase()),
                        instrument_id: instrument.clone(),
                        action_type: "split".into(),
                        effective_ts: eff,
                        available_ts: eff.min(received_ts),
                        ratio,
                        cash_amount: Decimal::ZERO,
                        source: format!("yahoo_chart_events:{yahoo_symbol}"),
                    });
                }
            }
        }
        out.sort_by_key(|c| c.effective_ts);
        out
    }

    pub async fn fetch_chart_with_events(
        &self,
        instrument: &InstrumentId,
        yahoo_symbol: &str,
        interval: Interval,
        range: &str,
    ) -> Result<(Vec<Bar>, Vec<CorporateAction>), MarketError> {
        let iv_str = match interval {
            Interval::M1 => "1m",
            Interval::M5 => "5m",
            Interval::M15 => "15m",
            Interval::M30 => "30m",
            Interval::H1 => "60m",
            Interval::D1 => "1d",
            Interval::W1 => "1wk",
            Interval::Mo1 => "1mo",
            Interval::H4 => "60m",
        };
        let url = format!(
            "{}/v8/finance/chart/{}?interval={}&range={}&events=div,split",
            self.base_url, yahoo_symbol, iv_str, range
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Yahoo chart error: {e}");
            if let Ok(mut st) = self.last_status.lock() {
                st.healthy = false;
                st.last_latency_ms = Some(t0.elapsed().as_millis() as u64);
                st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
                st.last_error = Some(msg.clone());
            }
            MarketError::Offline(msg)
        })?;
        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        let ms = t0.elapsed().as_millis() as u64;
        if let Ok(mut st) = self.last_status.lock() {
            st.healthy = status.is_success();
            st.last_latency_ms = Some(ms);
            st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
            st.last_error = if status.is_success() {
                None
            } else {
                Some(format!("HTTP {status}"))
            };
        }
        if !status.is_success() {
            return Err(MarketError::Internal(format!("Yahoo HTTP {status}")));
        }
        let now = chrono::Utc::now().timestamp_millis();
        let bars = Self::parse_chart_json(instrument, interval, &body, now)?;
        let actions = Self::parse_chart_events_json(instrument, yahoo_symbol, &body, now);
        Ok((bars, actions))
    }

    pub async fn fetch_chart(
        &self,
        instrument: &InstrumentId,
        yahoo_symbol: &str,
        interval: Interval,
        range: &str,
    ) -> Result<Vec<Bar>, MarketError> {
        let (bars, _) = self
            .fetch_chart_with_events(instrument, yahoo_symbol, interval, range)
            .await?;
        Ok(bars)
    }

    pub fn yahoo_symbol_for(instrument: &InstrumentId) -> String {
        match instrument.asset_class {
            AssetClass::Index if instrument.symbol == "IHSG" => "^JKSE".into(),
            AssetClass::Equity if instrument.venue == "IDX" => format!("{}.JK", instrument.symbol),
            AssetClass::Fx => format!("{}=X", instrument.symbol),
            _ => instrument.symbol.clone(),
        }
    }

    pub fn parse_search_json(json_text: &str) -> Result<Vec<Instrument>, MarketError> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct RawQuote {
            symbol: String,
            shortname: Option<String>,
            longname: Option<String>,
            quote_type: Option<String>,
            exchange: Option<String>,
        }
        #[derive(Deserialize)]
        struct RawSearch {
            quotes: Option<Vec<RawQuote>>,
        }
        let parsed: RawSearch = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Yahoo search JSON error: {e}")))?;
        let mut out = Vec::new();
        for q in parsed.quotes.unwrap_or_default() {
            let sym = q.symbol.trim();
            let name = q
                .longname
                .or(q.shortname)
                .unwrap_or_else(|| sym.to_string());
            let qtype = q.quote_type.as_deref().unwrap_or("");
            let exch = q.exchange.as_deref().unwrap_or("");
            if sym == "^JKSE" {
                if let Ok(iid) = InstrumentId::new("IDX", "IHSG", AssetClass::Index, "IDR") {
                    out.push(Instrument {
                        id: iid,
                        name: "IDX Composite (IHSG)".into(),
                        tick_size: Decimal::new(1, 2),
                        lot_size: Decimal::ONE,
                        timezone: "Asia/Jakarta".into(),
                        sector: Some("Index".into()),
                        active: true,
                    });
                }
            } else if sym.ends_with(".JK") || exch == "JKT" {
                let clean = sym.trim_end_matches(".JK").to_uppercase();
                if clean.len() >= 2 {
                    if let Ok(iid) = InstrumentId::new("IDX", clean, AssetClass::Equity, "IDR") {
                        out.push(Instrument {
                            id: iid,
                            name,
                            tick_size: Decimal::from(5),
                            lot_size: Decimal::from(100),
                            timezone: "Asia/Jakarta".into(),
                            sector: Some("IDX Equity".into()),
                            active: true,
                        });
                    }
                }
            } else if sym.ends_with("=X") || qtype == "CURRENCY" {
                let raw_pair = sym.trim_end_matches("=X").to_uppercase();
                let pair = if raw_pair.len() == 3 {
                    format!("USD{raw_pair}")
                } else {
                    raw_pair
                };
                if pair.len() == 6 {
                    let quote = pair[3..6].to_string();
                    let tick = if quote == "JPY" {
                        Decimal::new(1, 3)
                    } else if quote == "IDR" {
                        Decimal::ONE
                    } else {
                        Decimal::new(1, 4)
                    };
                    if let Ok(iid) = InstrumentId::new("FX_REF", pair, AssetClass::Fx, quote) {
                        out.push(Instrument {
                            id: iid,
                            name,
                            tick_size: tick,
                            lot_size: Decimal::from(1000),
                            timezone: "UTC".into(),
                            sector: Some("FX Reference".into()),
                            active: true,
                        });
                    }
                }
            }
        }
        Ok(out)
    }

    pub async fn search_symbols(&self, query: &str) -> Result<Vec<Instrument>, MarketError> {
        let encoded: String = query
            .trim()
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    (b as char).to_string()
                }
                b' ' => "%20".to_string(),
                other => format!("%{other:02X}"),
            })
            .collect();
        if encoded.is_empty() {
            return Ok(Vec::new());
        }
        let url = format!(
            "{}/v1/finance/search?q={}&quotesCount=15&newsCount=0",
            self.base_url, encoded
        );
        let resp = send_get_with_retry(&self.client, &url)
            .await
            .map_err(|e| MarketError::Offline(format!("Yahoo search error: {e}")))?;
        if !resp.status().is_success() {
            return Err(MarketError::Internal(format!(
                "Yahoo search HTTP {}",
                resp.status()
            )));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        Self::parse_search_json(&body)
    }

    pub fn parse_chart_quote_json(
        instrument: &InstrumentId,
        json_text: &str,
        retrieved_ts: i64,
    ) -> Result<LiveQuote, MarketError> {
        let root: serde_json::Value = serde_json::from_str(json_text)
            .map_err(|e| MarketError::InvalidInput(format!("Yahoo quote JSON error: {e}")))?;
        let meta = root
            .pointer("/chart/result/0/meta")
            .ok_or_else(|| MarketError::InvalidInput("Missing Yahoo chart meta".into()))?;
        let price = meta
            .get("regularMarketPrice")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| MarketError::InvalidInput("Missing regularMarketPrice".into()))?;
        let prev = meta
            .get("chartPreviousClose")
            .or_else(|| meta.get("previousClose"))
            .and_then(|v| v.as_f64())
            .filter(|v| *v > 0.0);
        let change_pct = prev.map(|p| ((price - p) / p) * 100.0);
        let market_time_ms = meta
            .get("regularMarketTime")
            .and_then(|v| v.as_i64())
            .map(|s| s * 1000)
            .unwrap_or(retrieved_ts);
        let market_state = meta
            .get("marketState")
            .and_then(|v| v.as_str())
            .unwrap_or("DELAYED")
            .to_string();
        let vol = meta
            .get("regularMarketVolume")
            .and_then(|v| v.as_f64())
            .filter(|_| instrument.asset_class != AssetClass::Fx);
        Ok(LiveQuote {
            instrument_id: instrument.clone(),
            price,
            change_pct,
            bid: None,
            ask: None,
            volume_24h: vol,
            provider_id: "yahoo_public".into(),
            venue: if instrument.venue == "IDX" {
                "IDX (Yahoo Delayed)".into()
            } else {
                "Yahoo Finance Reference".into()
            },
            market_state,
            as_of_ts: market_time_ms,
            retrieved_ts,
        })
    }

    pub async fn fetch_quote(
        &self,
        instrument: &InstrumentId,
        yahoo_symbol: &str,
    ) -> Result<LiveQuote, MarketError> {
        let url = format!(
            "{}/v8/finance/chart/{}?interval=1d&range=5d",
            self.base_url, yahoo_symbol
        );
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            let msg = format!("Yahoo quote error: {e}");
            if let Ok(mut st) = self.last_status.lock() {
                st.healthy = false;
                st.last_latency_ms = Some(t0.elapsed().as_millis() as u64);
                st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
                st.last_error = Some(msg.clone());
            }
            MarketError::Offline(msg)
        })?;
        let ms = t0.elapsed().as_millis() as u64;
        if let Ok(mut st) = self.last_status.lock() {
            st.healthy = resp.status().is_success();
            st.last_latency_ms = Some(ms);
            st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
        }
        if !resp.status().is_success() {
            return Err(MarketError::Internal(format!(
                "Yahoo quote HTTP {}",
                resp.status()
            )));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        Self::parse_chart_quote_json(instrument, &body, chrono::Utc::now().timestamp_millis())
    }

    pub fn parse_fundamentals_timeseries_json(
        instrument: &InstrumentId,
        yahoo_symbol: &str,
        json_text: &str,
        received_ts: i64,
    ) -> Result<(Filing, Vec<FinancialFact>, Option<f64>), MarketError> {
        let root: serde_json::Value = serde_json::from_str(json_text).map_err(|e| {
            MarketError::InvalidInput(format!("Yahoo fundamentals JSON error: {e}"))
        })?;
        let series_list = root
            .pointer("/timeseries/result")
            .and_then(|v| v.as_array())
            .ok_or_else(|| MarketError::InvalidInput("Missing timeseries result array".into()))?;

        let mut period_end: Option<String> = None;
        let mut shares_outstanding: Option<f64> = None;
        let mut facts = Vec::new();
        let mut q3_notes = Vec::new();

        for series in series_list {
            let Some(type_name) = series.pointer("/meta/type/0").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(arr) = series.get(type_name).and_then(|v| v.as_array()) else {
                continue;
            };
            let Some(latest) = arr.last() else {
                continue;
            };
            let Some(as_of) = latest
                .get("asOfDate")
                .and_then(|v| v.as_str())
                .filter(|s| s.len() >= 10)
                .map(str::to_string)
            else {
                continue;
            };
            let raw = latest
                .pointer("/reportedValue/raw")
                .and_then(|v| v.as_f64());

            if type_name == "annualOrdinarySharesNumber" {
                shares_outstanding = raw;
                continue;
            }
            if type_name == "quarterlyTotalRevenue" || type_name == "quarterlyNetIncome" {
                if let Some(rv) = raw {
                    q3_notes.push((type_name.to_string(), as_of.clone(), rv));
                }
                continue;
            }

            let concept = match type_name {
                "annualTotalRevenue" => "revenue",
                "annualNetIncome" => "net_income",
                "annualTotalAssets" => "total_assets",
                "annualTotalLiabilitiesNetMinorityInterest" => "total_liabilities",
                "annualStockholdersEquity" => "total_equity",
                "annualBasicEPS" => "eps",
                "annualOperatingCashFlow" => "operating_cash_flow",
                _ => continue,
            };
            period_end = Some(as_of.clone());
            facts.push(FinancialFact {
                filing_id: format!("yf-{}-{}", instrument.symbol.to_lowercase(), as_of),
                concept: concept.into(),
                dimension: "default".into(),
                period_start: if concept.contains("total_") {
                    as_of.clone()
                } else {
                    format!("{}-01-01", &as_of[..4])
                },
                period_end: as_of,
                value: raw.and_then(Decimal::from_f64_retain),
                unit: instrument.quote_currency.clone(),
                scale: 1,
                page: Some(1),
                confidence: 1.0,
            });
        }

        let resolved_period_end = period_end
            .or_else(|| q3_notes.first().map(|(_, d, _)| d.clone()))
            .ok_or_else(|| {
                MarketError::InvalidInput("No valid asOfDate in Yahoo fundamentals response".into())
            })?;

        for (qtype, qdate, qval) in q3_notes {
            let concept = if qtype == "quarterlyTotalRevenue" {
                "quarterly_revenue"
            } else {
                "quarterly_net_income"
            };
            facts.push(FinancialFact {
                filing_id: format!(
                    "yf-{}-{}",
                    instrument.symbol.to_lowercase(),
                    resolved_period_end
                ),
                concept: concept.into(),
                dimension: "quarterly".into(),
                period_start: qdate.clone(),
                period_end: qdate,
                value: Decimal::from_f64_retain(qval),
                unit: instrument.quote_currency.clone(),
                scale: 1,
                page: Some(1),
                confidence: 1.0,
            });
        }

        if facts.is_empty() {
            return Err(MarketError::InvalidInput(
                "No fundamental facts returned by Yahoo timeseries".into(),
            ));
        }

        // Use exact reported period_end UTC date capped at received_ts (never fabricate +60d offset).
        let published_ts = chrono::NaiveDate::parse_from_str(&resolved_period_end, "%Y-%m-%d")
            .map(|d| d.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp_millis())
            .unwrap_or(received_ts)
            .min(received_ts);

        let filing = Filing {
            id: format!(
                "yf-{}-{}",
                instrument.symbol.to_lowercase(),
                resolved_period_end
            ),
            instrument_id: instrument.clone(),
            period_end: resolved_period_end,
            published_ts,
            received_ts,
            revision: 1,
            currency: instrument.quote_currency.clone(),
            source_url: format!("https://finance.yahoo.com/quote/{yahoo_symbol}/financials"),
            content_hash: sha256_hex(json_text.as_bytes()),
        };
        for f in &mut facts {
            f.filing_id = filing.id.clone();
        }

        Ok((filing, facts, shares_outstanding))
    }

    pub async fn fetch_fundamentals_timeseries(
        &self,
        instrument: &InstrumentId,
        yahoo_symbol: &str,
    ) -> Result<(Filing, Vec<FinancialFact>, Option<f64>), MarketError> {
        let now_sec = chrono::Utc::now().timestamp();
        let url = format!(
            "{}/ws/fundamentals-timeseries/v1/finance/timeseries/{}?type=annualTotalRevenue,annualNetIncome,annualTotalAssets,annualTotalLiabilitiesNetMinorityInterest,annualStockholdersEquity,annualBasicEPS,annualOrdinarySharesNumber,annualOperatingCashFlow,quarterlyNetIncome,quarterlyTotalRevenue&period1=1640995200&period2={}",
            self.base_url, yahoo_symbol, now_sec
        );
        let resp = send_get_with_retry(&self.client, &url)
            .await
            .map_err(|e| MarketError::Offline(format!("Yahoo fundamentals error: {e}")))?;
        if !resp.status().is_success() {
            return Err(MarketError::Internal(format!(
                "Yahoo fundamentals HTTP {}",
                resp.status()
            )));
        }
        let body = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        Self::parse_fundamentals_timeseries_json(
            instrument,
            yahoo_symbol,
            &body,
            chrono::Utc::now().timestamp_millis(),
        )
    }
}

/// Public Gate.io USDT-M Perpetual Futures adapter (Open Interest, Funding Rate, LSR, Liquidations).
pub struct GateDerivativesProvider {
    client: Client,
    base_url: String,
    rate_budget: ProviderRateBudget,
    last_status: Mutex<ProviderStatus>,
}

impl Default for GateDerivativesProvider {
    fn default() -> Self {
        Self::new("https://api.gateio.ws")
    }
}

impl GateDerivativesProvider {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            client: build_http_client("MarketPlus/2.0.0", 15),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            rate_budget: ProviderRateBudget::new(60),
            last_status: Mutex::new(ProviderStatus {
                id: "gate_futures_usdt".into(),
                name: "Gate.io USDT-M Perpetual Futures".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: true,
                delay_label: "Public Perp Futures Stats (Venue-Scoped)".into(),
                terms_url: "https://www.gate.io/docs/developers/apiv4/en/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: None,
            }),
        }
    }

    pub fn status(&self) -> ProviderStatus {
        self.last_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| ProviderStatus {
                id: "gate_futures_usdt".into(),
                name: "Gate.io USDT-M Perpetual Futures".into(),
                entitlement: ProviderEntitlement::PublicFree,
                configured: true,
                healthy: false,
                delay_label: "Public Perp Futures Stats".into(),
                terms_url: "https://www.gate.io/docs/developers/apiv4/en/".into(),
                last_sync_ts: None,
                last_latency_ms: None,
                last_error: Some("status lock error".into()),
            })
    }

    fn record_outcome(&self, ok: bool, latency_ms: u64, err: Option<String>) {
        if let Ok(mut st) = self.last_status.lock() {
            st.healthy = ok;
            st.last_latency_ms = Some(latency_ms);
            st.last_sync_ts = Some(chrono::Utc::now().timestamp_millis());
            st.last_error = err;
        }
    }

    pub fn parse_derivatives_json(
        contract: &str,
        stats_json: &str,
        funding_json: &str,
    ) -> Result<DerivativesSnapshot, MarketError> {
        #[derive(Deserialize)]
        struct StatRow {
            time: i64,
            open_interest: Option<f64>,
            mark_price: Option<f64>,
            lsr_account: Option<f64>,
            lsr_taker: Option<f64>,
            top_lsr_size: Option<f64>,
            long_liq_usd: Option<f64>,
            short_liq_usd: Option<f64>,
        }
        #[derive(Deserialize)]
        struct FundingRow {
            r: String,
        }
        let stats: Vec<StatRow> = serde_json::from_str(stats_json).map_err(|e| {
            MarketError::InvalidInput(format!("Gate contract_stats JSON error: {e}"))
        })?;
        let fundings: Vec<FundingRow> = serde_json::from_str(funding_json).unwrap_or_default();

        let points: Vec<DerivativesStatPoint> = stats
            .into_iter()
            .map(|s| DerivativesStatPoint {
                ts_sec: s.time,
                open_interest: s.open_interest,
                mark_price: s.mark_price,
                lsr_account: s.lsr_account,
                lsr_taker: s.lsr_taker,
                top_lsr_size: s.top_lsr_size,
                long_liq_usd: s.long_liq_usd,
                short_liq_usd: s.short_liq_usd,
            })
            .collect();

        let first = points
            .first()
            .ok_or_else(|| MarketError::InvalidInput("Gate returned 0 contract stats".into()))?;
        let last = points.last().unwrap_or(first);
        // Gate.io returns stats most-recent-first (`time` descending)
        let (newest, oldest) = if first.ts_sec >= last.ts_sec {
            (first, last)
        } else {
            (last, first)
        };
        let oi_delta_pct = match (newest.open_interest, oldest.open_interest) {
            (Some(new_oi), Some(old_oi)) if old_oi > 1e-9 => {
                Some(((new_oi - old_oi) / old_oi) * 100.0)
            }
            _ => None,
        };
        let funding_rate_pct = fundings
            .first()
            .and_then(|f| f.r.parse::<f64>().ok())
            .map(|v| v * 100.0);

        Ok(DerivativesSnapshot {
            venue: "gate_futures_usdt".into(),
            contract: contract.into(),
            latest_oi: newest.open_interest,
            oi_delta_pct,
            mark_price: newest.mark_price,
            funding_rate_pct,
            lsr_account: newest.lsr_account,
            lsr_taker: newest.lsr_taker,
            top_lsr_size: newest.top_lsr_size,
            long_liq_usd: newest.long_liq_usd,
            short_liq_usd: newest.short_liq_usd,
            points,
        })
    }

    pub async fn fetch_derivatives_snapshot(
        &self,
        contract: &str,
        limit: usize,
    ) -> Result<DerivativesSnapshot, MarketError> {
        self.rate_budget.try_acquire("gate_futures_usdt")?;
        let stats_url = format!(
            "{}/api/v4/futures/usdt/contract_stats?contract={}&limit={}",
            self.base_url,
            contract,
            limit.clamp(2, 50)
        );
        let fund_url = format!(
            "{}/api/v4/futures/usdt/funding_rate?contract={}&limit=3",
            self.base_url, contract
        );
        let t0 = std::time::Instant::now();
        let stats_resp = send_get_with_retry(&self.client, &stats_url)
            .await
            .map_err(|e| {
                let msg = format!("Gate contract_stats error: {e}");
                self.record_outcome(false, t0.elapsed().as_millis() as u64, Some(msg.clone()));
                MarketError::Offline(msg)
            })?;
        let ms = t0.elapsed().as_millis() as u64;
        if !stats_resp.status().is_success() {
            let msg = format!("Gate contract_stats HTTP {}", stats_resp.status());
            self.record_outcome(false, ms, Some(msg.clone()));
            return Err(MarketError::Internal(msg));
        }
        let stats_text = stats_resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;

        let fund_text = match send_get_with_retry(&self.client, &fund_url).await {
            Ok(r) if r.status().is_success() => r.text().await.unwrap_or_else(|_| "[]".into()),
            _ => "[]".into(),
        };
        self.record_outcome(true, ms, None);
        Self::parse_derivatives_json(contract, &stats_text, &fund_text)
    }
}

/// Public Fear & Greed + RSS/Atom news parser with deduplication.
pub struct NewsSentimentFeed {
    client: Client,
}

impl Default for NewsSentimentFeed {
    fn default() -> Self {
        Self {
            client: build_http_client("MarketPlus/2.3", 12),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FearGreedPoint {
    pub value: u32,
    pub classification: String,
    pub timestamp_sec: i64,
}

impl NewsSentimentFeed {
    pub async fn fetch_rss_feed(
        &self,
        source_name: &str,
        url: &str,
        language: &str,
    ) -> Result<Vec<NewsDocument>, MarketError> {
        let resp = send_get_with_retry(&self.client, url)
            .await
            .map_err(|e| MarketError::Offline(format!("RSS fetch failed ({source_name}): {e}")))?;
        let status = resp.status();
        if !status.is_success() {
            return Err(MarketError::Internal(format!(
                "RSS HTTP {status} from {source_name}"
            )));
        }
        let xml = resp
            .text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))?;
        let now = chrono::Utc::now().timestamp_millis();
        Ok(Self::parse_rss_items(source_name, &xml, language, now))
    }

    pub async fn fetch_fear_and_greed(
        &self,
        limit: usize,
    ) -> Result<Vec<FearGreedPoint>, MarketError> {
        #[derive(Deserialize)]
        struct Entry {
            value: String,
            value_classification: String,
            timestamp: String,
        }
        #[derive(Deserialize)]
        struct Resp {
            data: Vec<Entry>,
        }
        let url = format!(
            "https://api.alternative.me/fng/?limit={}",
            limit.clamp(1, 30)
        );
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| MarketError::Offline(format!("Fear & Greed fetch failed: {e}")))?;
        let parsed: Resp = resp
            .json()
            .await
            .map_err(|e| MarketError::InvalidInput(format!("FNG JSON error: {e}")))?;
        Ok(parsed
            .data
            .into_iter()
            .filter_map(|e| {
                Some(FearGreedPoint {
                    value: e.value.parse().ok()?,
                    classification: e.value_classification,
                    timestamp_sec: e.timestamp.parse().ok()?,
                })
            })
            .collect())
    }

    /// Parses simple RSS `<item>` feeds and deduplicates by normalized title+url hash.
    pub fn parse_rss_items(
        source_name: &str,
        xml: &str,
        language: &str,
        received_ts: i64,
    ) -> Vec<NewsDocument> {
        let mut docs = Vec::new();
        let mut seen_hashes = HashSet::new();
        for chunk in xml.split("<item>").skip(1) {
            let end = chunk.find("</item>").unwrap_or(chunk.len());
            let item = &chunk[..end];
            let title = clean_rss_text(&extract_tag(item, "title").unwrap_or_default(), 200);
            let link = extract_tag(item, "link").unwrap_or_default();
            let desc = clean_rss_text(&extract_tag(item, "description").unwrap_or_default(), 320);
            let published_ts = extract_tag(item, "pubDate")
                .and_then(|raw| parse_rss_timestamp_ms(&raw))
                .unwrap_or(received_ts);
            if title.is_empty() {
                continue;
            }
            let hash =
                sha256_hex(format!("{}|{}", title.to_lowercase().trim(), link.trim()).as_bytes());
            if !seen_hashes.insert(hash.clone()) {
                continue;
            }
            docs.push(NewsDocument {
                id: format!("news-{}", &hash[..16]),
                title,
                source_name: source_name.into(),
                source_url: link,
                published_ts,
                received_ts,
                content_hash: hash,
                summary_text: desc,
                language: language.into(),
                rights: "Authorized public RSS summary".into(),
                instrument_tags: Vec::new(),
            });
        }
        docs
    }
}

fn parse_rss_timestamp_ms(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if let Ok(dt) = chrono::DateTime::parse_from_rfc2822(trimmed)
        .or_else(|_| chrono::DateTime::parse_from_rfc3339(trimmed))
    {
        return Some(dt.timestamp_millis());
    }
    let after_comma = trimmed
        .split_once(',')
        .map(|(_, rest)| rest.trim())
        .unwrap_or(trimmed);
    let tokens: Vec<&str> = after_comma.split_whitespace().collect();
    if tokens.len() >= 4 {
        let joined = tokens[..4].join(" ");
        if let Ok(ndt) = chrono::NaiveDateTime::parse_from_str(&joined, "%d %b %Y %H:%M:%S") {
            return Some(ndt.and_utc().timestamp_millis());
        }
    }
    None
}

fn clean_rss_text(raw: &str, max_chars: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let decoded = out
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");
    let collapsed: String = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(max_chars).collect()
}

fn extract_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)? + s;
    let raw = xml[s..e].trim();
    let cleaned = raw
        .trim_start_matches("<![CDATA[")
        .trim_end_matches("]]>")
        .trim();
    Some(cleaned.to_string())
}

fn parse_dec_val(v: &serde_json::Value) -> Result<Decimal, MarketError> {
    if let Some(s) = v.as_str() {
        Decimal::from_str(s).map_err(|e| MarketError::InvalidInput(e.to_string()))
    } else if let Some(f) = v.as_f64() {
        Decimal::from_f64_retain(f)
            .ok_or_else(|| MarketError::InvalidInput("Invalid float decimal".into()))
    } else {
        Err(MarketError::InvalidInput("Missing decimal value".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binance_stream_validates_origin_and_uses_the_exchange_close_flag() {
        let symbol = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let mut packet = serde_json::json!({
            "e": "kline", "E": 1700000040000_i64, "s": "BTCUSDT",
            "k": {
                "s": "BTCUSDT", "i": "1m", "t": 1699999980000_i64, "T": 1700000039999_i64,
                "o": "100", "h": "103", "l": "99", "c": "102", "v": "30.5", "x": false
            }
        });
        let received_ts = 1700000040001;
        let update = BinanceProvider::parse_stream_kline(
            &symbol,
            Interval::M1,
            &packet.to_string(),
            received_ts,
        )
        .unwrap();
        assert_eq!(update.event_ts, 1700000040000);
        assert_eq!(update.bar.received_ts, received_ts);
        assert_eq!(update.bar.close, Decimal::from(102));
        assert_eq!(update.bar.provider_id, "binance_public");
        assert!(!update.bar.is_final);

        packet["k"]["x"] = true.into();
        let closed = BinanceProvider::parse_stream_kline(
            &symbol,
            Interval::M1,
            &packet.to_string(),
            received_ts,
        )
        .unwrap();
        assert!(closed.bar.is_final);
        assert!(BinanceProvider::parse_stream_kline(
            &symbol,
            Interval::M5,
            &packet.to_string(),
            received_ts,
        )
        .is_err());
        packet["k"]["s"] = "ETHUSDT".into();
        assert!(BinanceProvider::parse_stream_kline(
            &symbol,
            Interval::M1,
            &packet.to_string(),
            received_ts,
        )
        .is_err());
    }

    #[test]
    fn binance_stream_rejects_malformed_and_ohlc_violating_packets() {
        let symbol = InstrumentId::new("BINANCE", "SOLUSDT", AssetClass::Crypto, "USDT").unwrap();
        assert!(BinanceProvider::parse_stream_kline(
            &symbol,
            Interval::M1,
            "not-json",
            1_700_000_000_000
        )
        .is_err());
        let invalid_ohlc = serde_json::json!({
            "e": "kline", "E": 1700000040000_i64, "s": "SOLUSDT",
            "k": {
                "s": "SOLUSDT", "i": "1m", "t": 1699999980000_i64, "T": 1700000039999_i64,
                "o": "100", "h": "98", "l": "99", "c": "102", "v": "10", "x": false
            }
        });
        assert!(BinanceProvider::parse_stream_kline(
            &symbol,
            Interval::M1,
            &invalid_ohlc.to_string(),
            1_700_000_000_000
        )
        .is_err());
    }

    #[test]
    fn kline_gap_detector_flags_skipped_intervals_only() {
        assert_eq!(detect_kline_gap(None, 120_000, Interval::M1), None);
        assert_eq!(detect_kline_gap(Some(60_000), 60_000, Interval::M1), None);
        assert_eq!(detect_kline_gap(Some(60_000), 120_000, Interval::M1), None);
        assert_eq!(
            detect_kline_gap(Some(60_000), 240_000, Interval::M1),
            Some((120_000, 240_000))
        );
    }

    #[tokio::test]
    #[ignore = "Requires live Binance WebSocket access"]
    async fn live_binance_ws_receives_real_kline_tick() {
        let provider = BinanceProvider::default();
        let symbol = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let bus = EventBus::new(16);
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let handle = tokio::spawn({
            let cancel = cancel.clone();
            let symbol = symbol.clone();
            async move {
                provider
                    .stream_klines_to_channel(symbol, Interval::M1, bus, cancel, Some(tx))
                    .await;
            }
        });
        let tick = tokio::time::timeout(Duration::from_secs(15), async {
            while let Some(msg) = rx.recv().await {
                if let KlineStreamMessage::Tick(u) = msg {
                    return Some(u);
                }
            }
            None
        })
        .await
        .expect("timed out waiting for live Binance WS tick")
        .expect("stream ended before receiving tick");
        cancel.store(true, Ordering::SeqCst);
        let _ = handle.await;
        assert_eq!(tick.bar.provider_id, "binance_public");
        assert!(tick.bar.close > Decimal::ZERO);
    }

    #[test]
    fn event_bus_deduplicates_event_ids() {
        let bus = EventBus::new(32);
        let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let env = EventEnvelope {
            event_id: "evt-1".into(),
            schema_version: 1,
            source: "binance".into(),
            instrument: Some(id.clone()),
            event_time: 100,
            received_at: 101,
            sequence: Some(1),
            correlation_id: "corr-1".into(),
            payload: MarketEvent::QuoteUpdated {
                instrument_id: id,
                price: Decimal::from(44000),
                ts: 100,
            },
        };
        assert!(bus.publish(env.clone()).unwrap());
        assert!(!bus.publish(env).unwrap());
        assert_eq!(bus.deduped_count(), 1);
    }

    #[test]
    fn orderbook_sequence_gap_invalidates_until_snapshot_resync() {
        let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let mut book = OrderBookReconstructor::default();
        book.apply_snapshot(&OrderBookSnapshot {
            instrument_id: id.clone(),
            provider_id: "binance".into(),
            sequence: 100,
            event_ts: 1000,
            received_ts: 1001,
            bids: vec![BookLevel {
                price: Decimal::from(43990),
                quantity: Decimal::from(2),
            }],
            asks: vec![BookLevel {
                price: Decimal::from(44000),
                quantity: Decimal::from(3),
            }],
        });
        assert!(book.is_valid());

        // Contiguous delta succeeds
        book.apply_delta(&OrderBookDelta {
            instrument_id: id.clone(),
            provider_id: "binance".into(),
            first_sequence: 101,
            final_sequence: 102,
            event_ts: 1002,
            received_ts: 1003,
            bids: vec![BookLevel {
                price: Decimal::from(43995),
                quantity: Decimal::from(1),
            }],
            asks: vec![],
        })
        .unwrap();
        assert_eq!(book.sequence(), Some(102));

        // Gap (105 > 103) invalidates book
        let err = book
            .apply_delta(&OrderBookDelta {
                instrument_id: id.clone(),
                provider_id: "binance".into(),
                first_sequence: 105,
                final_sequence: 106,
                event_ts: 1004,
                received_ts: 1005,
                bids: vec![],
                asks: vec![],
            })
            .unwrap_err();
        assert!(matches!(err, MarketError::Gap(_)));
        assert!(!book.is_valid());

        // Snapshot recovers
        book.apply_snapshot(&OrderBookSnapshot {
            instrument_id: id,
            provider_id: "binance".into(),
            sequence: 107,
            event_ts: 1006,
            received_ts: 1007,
            bids: vec![],
            asks: vec![],
        });
        assert!(book.is_valid());
    }

    #[test]
    fn idx_entitlement_blocks_when_key_missing_and_parses_authorized_csv() {
        let secrets = Arc::new(InMemorySecretStore::default());
        let idx = IdxAdapter::new(secrets);
        assert!(!idx.has_licensed_key());

        let inst = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let csv = "date,open,high,low,close,volume\n2026-12-04,9900,10150,9850,10125,48210000\n";
        let bars = IdxAdapter::parse_ohlcv_csv(&inst, csv, 1_796_500_000_000).unwrap();
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].close, Decimal::from(10125));
    }

    #[test]
    fn rss_deduplicates_identical_articles() {
        let xml = r#"<rss><channel>
            <item><title>IDX Liquidity Update</title><link>https://example.com/1</link><description>Volume up</description></item>
            <item><title>IDX Liquidity Update</title><link>https://example.com/1</link><description>Duplicate</description></item>
        </channel></rss>"#;
        let docs = NewsSentimentFeed::parse_rss_items("PublicRSS", xml, "en", 1000);
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].published_ts, 1000);
    }

    #[test]
    fn rss_parser_extracts_pubdate_and_deduplicates_items() {
        let xml = r#"<rss><channel>
            <item>
              <title><![CDATA[Bitcoin &amp; SOL volume surge]]></title>
              <link>https://example.com/btc-1</link>
              <pubDate>Sat, 05 Dec 2026 12:30:00 +0000</pubDate>
              <description><![CDATA[<p>Strong institutional inflow today.</p>]]></description>
            </item>
            <item>
              <title>Bitcoin &amp; SOL volume surge</title>
              <link>https://example.com/btc-1</link>
              <pubDate>Sat, 05 Dec 2026 12:30:00 +0000</pubDate>
              <description>Dup</description>
            </item>
        </channel></rss>"#;
        let docs = NewsSentimentFeed::parse_rss_items("CoinTelegraph RSS", xml, "en", 9999);
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].title, "Bitcoin & SOL volume surge");
        assert_eq!(docs[0].summary_text, "Strong institutional inflow today.");
        assert_ne!(docs[0].published_ts, 9999);
        assert_eq!(docs[0].published_ts, 1796473800000);
    }

    #[test]
    fn reconnect_backoff_is_bounded() {
        let d0 = compute_reconnect_backoff_ms(0, 500, 30_000);
        let d5 = compute_reconnect_backoff_ms(5, 500, 30_000);
        let d20 = compute_reconnect_backoff_ms(20, 500, 30_000);
        assert!((500..1000).contains(&d0));
        assert!(d5 <= 30_000);
        assert_eq!(d20, 30_000);
    }

    #[test]
    fn parses_yahoo_chart_fundamentals_agg_trades_and_gate_stats() {
        let y_chart = r#"{"chart":{"result":[{"timestamp":[1796346000,1796432400],"indicators":{"quote":[{"open":[6000.0,5975.0],"high":[6150.0,6100.0],"low":[5950.0,5950.0],"close":[5950.0,6100.0],"volume":[1200000,1477573]}]}}]}}"#;
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let bars =
            YahooPublicProvider::parse_chart_json(&bbca, Interval::D1, y_chart, 1_796_600_000_000)
                .unwrap();
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[1].close, Decimal::from(6100));

        let y_fund = r#"{"timeseries":{"result":[{"meta":{"type":["annualTotalRevenue"]},"annualTotalRevenue":[{"asOfDate":"2025-12-31","reportedValue":{"raw":114319648000000.0}}]},{"meta":{"type":["annualOrdinarySharesNumber"]},"annualOrdinarySharesNumber":[{"asOfDate":"2025-12-31","reportedValue":{"raw":123013033200.0}}]}]}}"#;
        let (filing, facts, shares) = YahooPublicProvider::parse_fundamentals_timeseries_json(
            &bbca,
            "BBCA.JK",
            y_fund,
            1_796_600_000_000,
        )
        .unwrap();
        assert_eq!(filing.period_end, "2025-12-31");
        assert_eq!(facts.len(), 1);
        assert!(shares.unwrap() > 1e11);

        let trades_json = r#"[{"a":1,"p":"436.24","q":"1.5","T":1796540267528,"m":false},{"a":2,"p":"436.20","q":"0.5","T":1796540267529,"m":true}]"#;
        let trades = BinanceProvider::parse_agg_trades_json(trades_json).unwrap();
        assert_eq!(trades.len(), 2);
        assert!(!trades[0].is_buyer_maker);

        let gate_stats = r#"[{"time":1796538900,"open_interest":14000000.0,"mark_price":33.0,"lsr_account":2.04,"lsr_taker":0.52,"top_lsr_size":1.15},{"time":1796535300,"open_interest":13800000.0,"mark_price":32.5}]"#;
        let gate_fund = r#"[{"r":"0.0000531"}]"#;
        let snap =
            GateDerivativesProvider::parse_derivatives_json("LTC_USDT", gate_stats, gate_fund)
                .unwrap();
        assert!(snap.oi_delta_pct.unwrap() > 1.0);
        assert!((snap.funding_rate_pct.unwrap() - 0.00531).abs() < 1e-6);
        assert!(snap.long_liq_usd.is_none());

        let partial_snap = GateDerivativesProvider::parse_derivatives_json(
            "LTC_USDT",
            r#"[{"time":1796538900}]"#,
            "",
        )
        .unwrap();
        assert!(partial_snap.latest_oi.is_none());
        assert!(partial_snap.funding_rate_pct.is_none());
        assert!(partial_snap.lsr_account.is_none());

        let ev_json = r#"{"chart":{"result":[{"events":{"dividends":{"1790000000":{"amount":50.0,"date":1790000000}},"splits":{"1780000000":{"date":1780000000,"numerator":5,"denominator":1}}}}]}}"#;
        let cas = YahooPublicProvider::parse_chart_events_json(
            &bbca,
            "BBCA.JK",
            ev_json,
            1_796_600_000_000,
        );
        assert_eq!(cas.len(), 2);
        assert_eq!(cas[0].action_type, "split");
        assert_eq!(cas[1].action_type, "dividend");
        assert_eq!(cas[1].cash_amount, Decimal::from(50));

        let no_date_fund = r#"{"timeseries":{"result":[{"meta":{"type":["annualTotalRevenue"]},"annualTotalRevenue":[{"reportedValue":{"raw":100.0}}]}]}}"#;
        assert!(YahooPublicProvider::parse_fundamentals_timeseries_json(
            &bbca,
            "BBCA.JK",
            no_date_fund,
            1_796_600_000_000
        )
        .is_err());

        let eurusd = InstrumentId::new("FX_REF", "EURUSD", AssetClass::Fx, "USD").unwrap();
        let fx_zero_vol = r#"{"chart":{"result":[{"timestamp":[1796346000],"indicators":{"quote":[{"open":[1.05412],"high":[1.05501],"low":[1.05390],"close":[1.05485],"volume":[0]}]}}]}}"#;
        let fx_bars = YahooPublicProvider::parse_chart_json(
            &eurusd,
            Interval::M5,
            fx_zero_vol,
            1_796_600_000_000,
        )
        .unwrap();
        assert_eq!(fx_bars[0].volume_kind, VolumeKind::Unavailable);
        assert_eq!(fx_bars[0].close, Decimal::from_str("1.05485").unwrap());

        let ecb_json = r#"{"rates":{"2026-12-03":{"JPY":160.1},"2026-12-04":{"JPY":160.7}}}"#;
        let usdjpy = InstrumentId::new("FX_REF", "USDJPY", AssetClass::Fx, "JPY").unwrap();
        let ecb_bars =
            FxProvider::parse_frankfurter_series(&usdjpy, ecb_json, 1_796_600_000_000).unwrap();
        assert_eq!(ecb_bars.len(), 2);
        assert_eq!(ecb_bars[1].open, ecb_bars[1].close);
        assert_eq!(ecb_bars[1].volume, Decimal::ZERO);
        assert_eq!(ecb_bars[1].volume_kind, VolumeKind::Unavailable);

        let td_json = r#"{"meta":{"symbol":"EUR/USD"},"values":[{"datetime":"2026-12-06 10:00:00","open":"1.05400","high":"1.05450","low":"1.05380","close":"1.05425"}]}"#;
        let td_bars = TwelveDataFxProvider::parse_time_series_json(
            &eurusd,
            Interval::M5,
            td_json,
            1_796_600_000_000,
        )
        .unwrap();
        assert_eq!(td_bars[0].provider_id, "twelvedata_fx");
        assert_eq!(td_bars[0].volume_kind, VolumeKind::Unavailable);
    }

    #[test]
    fn retry_status_classification_matches_transient_errors() {
        assert!(should_retry_http_status(
            reqwest::StatusCode::TOO_MANY_REQUESTS
        ));
        assert!(should_retry_http_status(
            reqwest::StatusCode::SERVICE_UNAVAILABLE
        ));
        assert!(should_retry_http_status(
            reqwest::StatusCode::REQUEST_TIMEOUT
        ));
        assert!(!should_retry_http_status(reqwest::StatusCode::OK));
        assert!(!should_retry_http_status(reqwest::StatusCode::BAD_REQUEST));
    }

    #[test]
    fn rate_budget_enforces_60s_sliding_window() {
        let budget = ProviderRateBudget::new(2);
        assert!(budget.try_acquire_at("binance_public", 100_000).is_ok());
        assert!(budget.try_acquire_at("binance_public", 110_000).is_ok());
        let blocked = budget.try_acquire_at("binance_public", 120_000);
        assert!(matches!(blocked, Err(MarketError::RateLimited(_))));
        assert!(budget.try_acquire_at("binance_public", 160_001).is_ok());
    }

    #[test]
    fn readonly_key_guard_rejects_trade_and_withdraw_markers() {
        assert!(validate_readonly_provider_key("twelvedata_api_key", "td_readonly_abc123").is_ok());
        assert!(matches!(
            validate_readonly_provider_key("oanda_v20_api_key", "perm=trade:account1"),
            Err(MarketError::Unauthorized(_))
        ));
        assert!(matches!(
            validate_readonly_provider_key("idx_licensed_api_key", "key_with_withdraw_access"),
            Err(MarketError::Unauthorized(_))
        ));
    }

    #[test]
    fn parses_gate_spot_candlesticks_trades_and_orderbook() {
        let ltc = InstrumentId::new("BINANCE", "LTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let gate_klines = r#"[["1796529600","1568025.31714","33.09","33.25","32.45","32.76","47807.241","true"],["1796544000","621243.72958","32.75","32.91","32.61","32.88","18961.457","false"]]"#;
        let bars = GateSpotProvider::parse_candlesticks_json(
            &ltc,
            Interval::H4,
            gate_klines,
            1_796_550_000_000,
        )
        .unwrap();
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0].provider_id, "gate_spot");
        assert_eq!(bars[1].close, Decimal::from_str("32.75").unwrap());

        let gate_trades = r#"[{"id":"26695514","create_time":"1796548522","create_time_ms":"1796548522563.775","currency_pair":"LTC_USDT","side":"sell","amount":"1.709","price":"32.89"},{"id":"26695513","create_time":"1796548518","create_time_ms":"1796548518524.104","currency_pair":"LTC_USDT","side":"buy","amount":"8.109","price":"32.90"}]"#;
        let trades = GateSpotProvider::parse_spot_trades_json(gate_trades).unwrap();
        assert_eq!(trades.len(), 2);
        assert!(trades[0].is_buyer_maker);
        assert!(!trades[1].is_buyer_maker);

        let gate_book = r#"{"current":1796548534361,"update":1796548534174,"asks":[["32.9","8.27"]],"bids":[["32.89","9.131"]]}"#;
        let book = GateSpotProvider::parse_spot_order_book_json(&ltc, gate_book, 1_796_548_534_500)
            .unwrap();
        assert_eq!(book.provider_id, "gate_spot");
        assert_eq!(book.sequence, 1796548534174);
    }

    #[test]
    fn parses_binance_catalog_ticker_and_yahoo_search_with_m30() {
        assert_eq!(Interval::M30.as_str(), "30m");
        assert_eq!(Interval::M30.duration_ms(), 1_800_000);

        let info_json = r#"{"symbols":[{"symbol":"SOLUSDT","status":"TRADING","baseAsset":"SOL","quoteAsset":"USDT","filters":[{"filterType":"PRICE_FILTER","tickSize":"0.01000000"},{"filterType":"LOT_SIZE","stepSize":"0.00100000"}]},{"symbol":"DEADCOIN","status":"BREAK","baseAsset":"DEAD","quoteAsset":"USDT","filters":[]}]}"#;
        let cat = BinanceProvider::parse_exchange_info_json(info_json).unwrap();
        assert_eq!(cat.len(), 1);
        assert_eq!(cat[0].id.symbol, "SOLUSDT");
        assert_eq!(cat[0].name, "Solana / USDT");

        let sol_id = cat[0].id.clone();
        let t_json = r#"{"lastPrice":"148.52","priceChangePercent":"4.25","bidPrice":"148.51","askPrice":"148.53","quoteVolume":"9876543.21","closeTime":1796550000000}"#;
        let quote =
            BinanceProvider::parse_ticker_24hr_json(&sol_id, t_json, 1_796_550_001_000).unwrap();
        assert_eq!(quote.price, 148.52);
        assert_eq!(quote.market_state, "LIVE");

        let y_search = r#"{"quotes":[{"symbol":"BMRI.JK","longname":"PT Bank Mandiri (Persero) Tbk","quoteType":"EQUITY","exchange":"JKT"},{"symbol":"AUDJPY=X","shortname":"AUD/JPY","quoteType":"CURRENCY"},{"symbol":"^JKSE","shortname":"Jakarta Composite Index","quoteType":"INDEX"}]}"#;
        let y_res = YahooPublicProvider::parse_search_json(y_search).unwrap();
        assert_eq!(y_res.len(), 3);
        assert_eq!(y_res[0].id.canonical_key(), "IDX:BMRI:equity:IDR");
        assert_eq!(y_res[1].id.canonical_key(), "FX_REF:AUDJPY:fx:JPY");
        assert_eq!(y_res[2].id.canonical_key(), "IDX:IHSG:index:IDR");
        assert_eq!(YahooPublicProvider::yahoo_symbol_for(&y_res[2].id), "^JKSE");
    }
}
