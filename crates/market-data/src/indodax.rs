//! Public Indodax cryptocurrency spot market adapter.

use crate::secrets::{build_http_client, send_get_with_retry, ProviderRateBudget};
use market_plus_domain::{
    AssetClass, Bar, Instrument, InstrumentId, Interval, LiveQuote, MarketError, VolumeKind,
};
use reqwest::Client;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::sync::Mutex;
use std::time::Duration;

const BASE: &str = "https://indodax.com";
const PROVIDER: &str = "indodax_public";

pub struct IndodaxProvider {
    client: Client,
    catalog: Mutex<Option<(std::time::Instant, Vec<Instrument>)>>,
    budget: ProviderRateBudget,
}

impl Default for IndodaxProvider {
    fn default() -> Self {
        Self {
            client: build_http_client("MarketPlus/2.3", 15),
            catalog: Mutex::new(None),
            budget: ProviderRateBudget::new(60),
        }
    }
}

impl IndodaxProvider {
    async fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T, MarketError> {
        self.budget.try_acquire(PROVIDER)?;
        send_get_with_retry(&self.client, &format!("{BASE}/{path}"))
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|err| MarketError::Offline(format!("Indodax: {err}")))?
            .json()
            .await
            .map_err(|err| MarketError::InvalidInput(format!("Indodax response: {err}")))
    }

    pub async fn fetch_catalog(&self) -> Result<Vec<Instrument>, MarketError> {
        if let Ok(cache) = self.catalog.lock() {
            if let Some((time, list)) = &*cache {
                if time.elapsed() < Duration::from_secs(600) {
                    return Ok(list.clone());
                }
            }
        }
        #[derive(Deserialize)]
        struct Pair {
            symbol: String,
            base_currency: String,
            description: String,
            coingecko_id: Option<String>,
            price_precision: Option<Decimal>,
            quantity_increment: Option<Decimal>,
            is_maintenance: Option<u8>,
        }
        let pairs: Vec<Pair> = self.get("api/pairs").await?;
        let list: Vec<Instrument> = pairs
            .into_iter()
            .filter_map(|pair| {
                if pair.is_maintenance == Some(1) {
                    return None;
                }
                let id = InstrumentId::new(
                    "INDODAX",
                    pair.symbol,
                    AssetClass::Crypto,
                    pair.base_currency,
                )
                .ok()?;
                let name = pair
                    .coingecko_id
                    .filter(|s| !s.is_empty())
                    .map_or(pair.description.clone(), |slug| {
                        format!("{} · {}", slug.replace('-', " "), pair.description)
                    });
                Some(Instrument {
                    id,
                    name,
                    tick_size: pair.price_precision.filter(|v| *v > Decimal::ZERO)?,
                    lot_size: pair.quantity_increment.filter(|v| *v > Decimal::ZERO)?,
                    timezone: "Asia/Jakarta".into(),
                    sector: Some("Indodax Spot".into()),
                    active: true,
                })
            })
            .collect();
        if list.is_empty() {
            return Err(MarketError::Offline(
                "Indodax returned no active markets".into(),
            ));
        }
        if let Ok(mut cache) = self.catalog.lock() {
            *cache = Some((std::time::Instant::now(), list.clone()));
        }
        Ok(list)
    }

    pub async fn fetch_quote(&self, instrument: &InstrumentId) -> Result<LiveQuote, MarketError> {
        #[derive(Deserialize)]
        struct Response {
            ticker: serde_json::Value,
        }
        let quote = instrument.quote_currency.to_ascii_lowercase();
        let base = instrument
            .symbol
            .strip_suffix(&instrument.quote_currency)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                MarketError::InvalidInput("Indodax pair lacks a quote currency".into())
            })?;
        let data: Response = self
            .get(&format!("api/ticker/{}_{quote}", base.to_ascii_lowercase()))
            .await?;
        let read = |key: &str| {
            data.ticker
                .get(key)
                .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()))
                .filter(|v| v.is_finite() && *v > 0.0)
        };
        let price = read("last")
            .ok_or_else(|| MarketError::InvalidInput("Indodax quote lacks a price".into()))?;
        let as_of_ts = data.ticker["server_time"]
            .as_i64()
            .and_then(|ts| ts.checked_mul(1000))
            .ok_or_else(|| {
                MarketError::InvalidInput("Indodax quote lacks its server timestamp".into())
            })?;
        Ok(LiveQuote {
            instrument_id: instrument.clone(),
            price,
            change_pct: None,
            bid: read("buy"),
            ask: read("sell"),
            volume_24h: read(&format!("vol_{quote}")),
            provider_id: PROVIDER.into(),
            venue: "Indodax Spot".into(),
            market_state: "Snapshot".into(),
            as_of_ts,
            retrieved_ts: chrono::Utc::now().timestamp_millis(),
        })
    }

    pub async fn fetch_history(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        let timeframe = match interval {
            Interval::M1 => "1",
            Interval::M15 => "15",
            Interval::M30 => "30",
            Interval::H1 => "60",
            Interval::H4 => "240",
            Interval::D1 => "1D",
            Interval::W1 => "1W",
            _ => {
                return Err(MarketError::Entitlement(
                    "Indodax history supports 1m, 15m, 30m, 1h, 4h, 1d and 1w".into(),
                ))
            }
        };
        #[derive(Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Candle {
            time: i64,
            open: Decimal,
            high: Decimal,
            low: Decimal,
            close: Decimal,
            volume: Decimal,
        }
        let now = chrono::Utc::now().timestamp_millis();
        let limit = limit.clamp(1, 1000);
        let from = (now - interval.duration_ms() * limit as i64) / 1000;
        let candles: Vec<Candle> = self
            .get(&format!(
                "tradingview/history_v2?symbol={}&tf={timeframe}&from={from}&to={}",
                instrument.symbol,
                now / 1000,
            ))
            .await?;
        let mut bars = Vec::with_capacity(candles.len());
        for candle in candles {
            let Some(open_ts) = candle.time.checked_mul(1000) else {
                continue;
            };
            let Some(close_ts) = open_ts.checked_add(interval.duration_ms() - 1) else {
                continue;
            };
            let bar = Bar {
                instrument_id: instrument.clone(),
                interval,
                open_ts,
                close_ts,
                open: candle.open,
                high: candle.high,
                low: candle.low,
                close: candle.close,
                volume: candle.volume,
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: PROVIDER.into(),
                revision: 1,
                is_final: close_ts <= now,
                received_ts: now,
            };
            bar.validate()?;
            bars.push(bar);
        }
        bars.sort_by_key(|bar| bar.open_ts);
        if bars.is_empty() {
            return Err(MarketError::Offline(
                "Indodax returned no candles for this pair and range".into(),
            ));
        }
        let first = bars.len().saturating_sub(limit);
        Ok(bars.split_off(first))
    }
}
