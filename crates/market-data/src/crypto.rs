//! Public cryptocurrency spot and perpetual-futures market data adapters (Binance Vision & Gate.io).

use crate::events::{
    compute_reconnect_backoff_ms, detect_kline_gap, EventBus, KlineStreamMessage, StreamKlineUpdate,
};
use crate::secrets::{build_http_client, send_get_with_retry, ProviderRateBudget};
use async_trait::async_trait;
use market_plus_domain::{
    AssetClass, Bar, BookLevel, EventEnvelope, Instrument, InstrumentId, Interval, LiveQuote,
    MarketDataProvider, MarketError, MarketEvent, OrderBookSnapshot, ProviderEntitlement,
    ProviderStatus, VolumeKind,
};
use reqwest::Client;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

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

/// Merges REST-backfilled klines into an existing stream buffer, returning `(merged_bars, repaired_count)`.
pub fn merge_repaired_klines(existing: &[Bar], backfill: &[Bar]) -> (Vec<Bar>, usize) {
    let mut map: std::collections::BTreeMap<i64, Bar> =
        existing.iter().cloned().map(|b| (b.open_ts, b)).collect();
    let mut repaired = 0usize;
    for b in backfill {
        if !map.contains_key(&b.open_ts) {
            repaired += 1;
        }
        map.entry(b.open_ts).or_insert_with(|| b.clone());
    }
    (map.into_values().collect(), repaired)
}

#[cfg(test)]
mod gap_repair_tests {
    use super::*;

    #[test]
    fn merges_missing_backfill_bars_and_counts_repairs() {
        let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let mk = |ts: i64| Bar {
            instrument_id: id.clone(),
            interval: Interval::H1,
            open_ts: ts,
            close_ts: ts + 3_599_999,
            open: Decimal::from(50_000),
            high: Decimal::from(50_100),
            low: Decimal::from(49_900),
            close: Decimal::from(50_050),
            volume: Decimal::from(10),
            volume_kind: VolumeKind::ExchangeVolume,
            provider_id: "binance_public".into(),
            revision: 1,
            is_final: true,
            received_ts: ts + 3_600_000,
        };
        let (merged, repaired) =
            merge_repaired_klines(&[mk(0), mk(7_200_000)], &[mk(3_600_000), mk(7_200_000)]);
        assert_eq!(merged.len(), 3);
        assert_eq!(repaired, 1);
    }
}
