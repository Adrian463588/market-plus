//! Public Yahoo Finance chart, corporate action events, and fundamentals timeseries adapter.

use crate::allowlist::{validate_outbound_url, CircuitBreaker};
use crate::secrets::{build_http_client, send_get_with_retry};
use crate::tet::{NormalizedBarSeries, ProviderProvenance, TetProvider};
use async_trait::async_trait;
use market_plus_domain::{
    sha256_hex, AssetClass, Bar, CorporateAction, Filing, FinancialFact, Instrument, InstrumentId,
    Interval, LiveQuote, MarketError, ProviderEntitlement, ProviderStatus, VolumeKind,
};
use reqwest::Client;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone)]
struct CachedChart {
    fetched_at_ms: i64,
    bars: Vec<Bar>,
    actions: Vec<CorporateAction>,
}

/// Public Yahoo Finance chart & fundamentals adapter (real delayed/EOD IDX equities and FX M5/D1).
pub struct YahooPublicProvider {
    client: Client,
    base_url: String,
    last_status: Mutex<ProviderStatus>,
    breaker: CircuitBreaker,
    cache: Mutex<HashMap<String, CachedChart>>,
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
            breaker: CircuitBreaker::new(4, 60_000),
            cache: Mutex::new(HashMap::new()),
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
        let now_ms = chrono::Utc::now().timestamp_millis();
        let cache_key = format!("{yahoo_symbol}:{}:{range}", interval.as_str());
        let ttl_ms = match interval {
            Interval::M1 | Interval::M5 | Interval::M15 | Interval::M30 => 30_000,
            Interval::H1 | Interval::H4 => 5 * 60_000,
            Interval::D1 | Interval::W1 | Interval::Mo1 => 6 * 3_600_000,
        };
        if let Ok(guard) = self.cache.lock() {
            if let Some(hit) = guard.get(&cache_key) {
                if now_ms - hit.fetched_at_ms <= ttl_ms {
                    return Ok((hit.bars.clone(), hit.actions.clone()));
                }
            }
        }
        if !self.breaker.allow_request(now_ms) {
            if let Ok(guard) = self.cache.lock() {
                if let Some(hit) = guard.get(&cache_key) {
                    return Ok((hit.bars.clone(), hit.actions.clone()));
                }
            }
            return Err(MarketError::RateLimited(
                "Yahoo circuit breaker open; retry after cooldown".into(),
            ));
        }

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
        validate_outbound_url(&url)?;
        let t0 = std::time::Instant::now();
        let resp = send_get_with_retry(&self.client, &url).await.map_err(|e| {
            self.breaker.record_failure(now_ms);
            let msg = format!("Yahoo chart error: {e}");
            if let Ok(mut st) = self.last_status.lock() {
                st.healthy = false;
                st.last_latency_ms = Some(t0.elapsed().as_millis() as u64);
                st.last_sync_ts = Some(now_ms);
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
            st.last_sync_ts = Some(now_ms);
            st.last_error = if status.is_success() {
                None
            } else {
                Some(format!("HTTP {status}"))
            };
        }
        if !status.is_success() {
            self.breaker.record_failure(now_ms);
            if status.as_u16() == 429 {
                return Err(MarketError::RateLimited(
                    "Yahoo HTTP 429 Too Many Requests".into(),
                ));
            }
            return Err(MarketError::Internal(format!("Yahoo HTTP {status}")));
        }
        self.breaker.record_success();
        let now = chrono::Utc::now().timestamp_millis();
        let bars = Self::parse_chart_json(instrument, interval, &body, now)?;
        let actions = Self::parse_chart_events_json(instrument, yahoo_symbol, &body, now);
        if let Ok(mut guard) = self.cache.lock() {
            guard.insert(
                cache_key,
                CachedChart {
                    fetched_at_ms: now,
                    bars: bars.clone(),
                    actions: actions.clone(),
                },
            );
        }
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

    /// Detects unadjusted corporate-action / split jumps (> 45% single-bar move) in chart history.
    pub fn detect_split_jumps(bars: &[Bar]) -> Vec<i64> {
        bars.windows(2)
            .filter_map(|w| {
                let prev = w[0].close.to_f64().unwrap_or(0.0);
                let cur = w[1].close.to_f64().unwrap_or(0.0);
                if prev > 0.0 && ((cur - prev).abs() / prev) > 0.45 {
                    Some(w[1].open_ts)
                } else {
                    None
                }
            })
            .collect()
    }
}

#[async_trait]
impl TetProvider for YahooPublicProvider {
    type Query = String;

    fn provider_id(&self) -> &'static str {
        "yahoo_public"
    }

    fn transform_query(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Self::Query, MarketError> {
        let yahoo_symbol = Self::yahoo_symbol_for(instrument);
        let iv_str = match interval {
            Interval::M1 => "1m",
            Interval::M5 => "5m",
            Interval::M15 => "15m",
            Interval::M30 => "30m",
            Interval::H1 | Interval::H4 => "60m",
            Interval::D1 => "1d",
            Interval::W1 => "1wk",
            Interval::Mo1 => "1mo",
        };
        let range = if limit > 365 { "2y" } else { "1y" };
        let url = format!(
            "{}/v8/finance/chart/{}?interval={}&range={}&events=div,split",
            self.base_url, yahoo_symbol, iv_str, range
        );
        validate_outbound_url(&url)?;
        Ok(url)
    }

    async fn extract(&self, query: &Self::Query) -> Result<String, MarketError> {
        validate_outbound_url(query)?;
        let resp = send_get_with_retry(&self.client, query)
            .await
            .map_err(|e| MarketError::Offline(format!("Yahoo TET error: {e}")))?;
        if !resp.status().is_success() {
            return Err(MarketError::Internal(format!(
                "Yahoo HTTP {}",
                resp.status()
            )));
        }
        resp.text()
            .await
            .map_err(|e| MarketError::Offline(e.to_string()))
    }

    fn transform_data(
        &self,
        instrument: &InstrumentId,
        interval: Interval,
        raw_payload: &str,
        fetched_at: i64,
    ) -> Result<NormalizedBarSeries, MarketError> {
        let bars = Self::parse_chart_json(instrument, interval, raw_payload, fetched_at)?;
        let jumps = Self::detect_split_jumps(&bars);
        let mut warnings = Vec::new();
        if !jumps.is_empty() {
            warnings.push(format!(
                "Yahoo raw-vs-close split/dividend jump detected at {} timestamp(s).",
                jumps.len()
            ));
        }
        let adjusted = serde_json::from_str::<serde_json::Value>(raw_payload)
            .ok()
            .and_then(|v| {
                v.pointer("/chart/result/0/indicators/adjclose/0/adjclose")
                    .cloned()
            })
            .is_some();
        Ok(NormalizedBarSeries {
            bars,
            provenance: ProviderProvenance {
                source: "yahoo_public".into(),
                fetched_at,
                adjusted,
                repaired: false,
                raw_payload_hash: sha256_hex(raw_payload.as_bytes()),
            },
            warnings,
        })
    }
}
