//! Reference FX adapters (Frankfurter / ECB daily close, Gold Spot, and Twelve Data intraday).

use crate::secrets::{build_http_client, send_get_with_retry, ProviderRateBudget};
use async_trait::async_trait;
use market_plus_domain::{
    AssetClass, Bar, Instrument, InstrumentId, Interval, LiveQuote, MarketDataProvider,
    MarketError, ProviderEntitlement, ProviderStatus, SecretStore, VolumeKind,
};
use reqwest::Client;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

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

/// Cross-checks a primary FX rate against ECB reference close; returns relative percentage divergence
/// when the gap exceeds 1.5%, signaling an indicative/provider mismatch.
pub fn cross_check_ecb_rate(primary_close: f64, ecb_close: f64) -> Option<f64> {
    if !primary_close.is_finite()
        || !ecb_close.is_finite()
        || primary_close <= 0.0
        || ecb_close <= 0.0
    {
        return None;
    }
    let rel_pct = ((primary_close - ecb_close).abs() / ecb_close) * 100.0;
    if rel_pct > 1.5 {
        Some(rel_pct)
    } else {
        None
    }
}
