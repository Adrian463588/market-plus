//! IDX broker-flow accumulation/distribution proxies (without beneficial-owner claims)
//! and crypto order-book microstructure metrics (R07, R08, FL-01..FL-04).

use market_plus_domain::{Bar, BrokerFlowRecord, InvestorType, OrderBookSnapshot};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokerRankRow {
    pub broker_code: String,
    pub investor_type: InvestorType,
    pub buy_value: f64,
    pub sell_value: f64,
    pub net_value: f64,
    pub net_volume: f64,
    pub avg_buy_price: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokerFlowSummary {
    pub window_sessions: usize,
    pub total_traded_value: f64,
    pub foreign_net_value: f64,
    pub domestic_net_value: f64,
    pub top_buyers: Vec<BrokerRankRow>,
    pub top_sellers: Vec<BrokerRankRow>,
    pub hhi_concentration: f64,
    pub accumulation_proxy: f64,
    pub skew_top3: f64,
    pub skew_top5: f64,
    pub foreign_flow_norm: f64,
    pub bandarmology_score: f64,
    pub phase_label: String,
    pub disclaimer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventStudyHorizon {
    pub days: usize,
    pub sample_count: usize,
    pub mean_return_pct: f64,
    pub median_return_pct: f64,
    pub positive_hit_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventStudyReport {
    pub horizons: Vec<EventStudyHorizon>,
    pub methodology_note: String,
}

pub fn analyze_broker_flow(
    records: &[BrokerFlowRecord],
    total_market_traded_value: Option<f64>,
    price_change_pct: f64,
    top_n: usize,
) -> BrokerFlowSummary {
    let mut by_broker: HashMap<String, BrokerRankRow> = HashMap::new();
    let mut sessions = std::collections::HashSet::new();
    let mut foreign_net = 0.0;
    let mut domestic_net = 0.0;
    let mut gross_buy_sum = 0.0;

    for r in records {
        sessions.insert(r.session_date.clone());
        let bv = r.buy_value.to_f64().unwrap_or(0.0);
        let sv = r.sell_value.to_f64().unwrap_or(0.0);
        let bvol = r.buy_volume.to_f64().unwrap_or(0.0);
        let svol = r.sell_volume.to_f64().unwrap_or(0.0);
        let net_v = bv - sv;
        gross_buy_sum += bv;
        match r.investor_type {
            InvestorType::Foreign => foreign_net += net_v,
            InvestorType::Domestic => domestic_net += net_v,
            InvestorType::Unknown => {}
        }
        let entry = by_broker
            .entry(r.broker_code.clone())
            .or_insert_with(|| BrokerRankRow {
                broker_code: r.broker_code.clone(),
                investor_type: r.investor_type,
                buy_value: 0.0,
                sell_value: 0.0,
                net_value: 0.0,
                net_volume: 0.0,
                avg_buy_price: r.avg_buy_price.and_then(|d| d.to_f64()),
            });
        entry.buy_value += bv;
        entry.sell_value += sv;
        entry.net_value += net_v;
        entry.net_volume += bvol - svol;
    }

    let mut rows: Vec<BrokerRankRow> = by_broker.into_values().collect();
    let hhi = if gross_buy_sum > 0.0 {
        rows.iter()
            .map(|r| {
                let s = r.buy_value / gross_buy_sum;
                s * s
            })
            .sum()
    } else {
        0.0
    };

    rows.sort_by(|a, b| {
        b.net_value
            .partial_cmp(&a.net_value)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let top_buyers: Vec<BrokerRankRow> = rows
        .iter()
        .filter(|r| r.net_value > 0.0)
        .take(top_n)
        .cloned()
        .collect();
    let mut top_sellers: Vec<BrokerRankRow> =
        rows.iter().filter(|r| r.net_value < 0.0).cloned().collect();
    top_sellers.sort_by(|a, b| {
        a.net_value
            .partial_cmp(&b.net_value)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    top_sellers.truncate(top_n);

    let all_sellers_desc: Vec<f64> = {
        let mut negs: Vec<f64> = rows
            .iter()
            .filter(|r| r.net_value < 0.0)
            .map(|r| -r.net_value)
            .collect();
        negs.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        negs
    };
    let all_buyers_desc: Vec<f64> = rows
        .iter()
        .filter(|r| r.net_value > 0.0)
        .map(|r| r.net_value)
        .collect();

    let pw_pos: f64 = all_buyers_desc.iter().sum();
    let pw_neg: f64 = all_sellers_desc.iter().sum();
    let pw = if pw_pos > 1e-9 {
        pw_pos
    } else {
        pw_neg.max(1.0)
    };

    let skew_for_n = |n: usize| -> f64 {
        if pw_pos <= 1e-9 && pw_neg <= 1e-9 {
            return 0.0;
        }
        let nb: f64 = all_buyers_desc.iter().take(n).sum();
        let ns: f64 = all_sellers_desc.iter().take(n).sum();
        ((nb - ns) / pw).clamp(-1.0, 1.0)
    };
    let skew_top3 = skew_for_n(3);
    let skew_top5 = skew_for_n(5);
    let foreign_flow_norm = if pw_pos > 1e-9 || pw_neg > 1e-9 {
        (foreign_net / pw).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let bandarmology_score = 100.0 * (0.75 * skew_top3 + 0.25 * foreign_flow_norm).clamp(-1.0, 1.0);

    // Track selected top cohort net flow vs consistent traded value denominator
    let top_cohort_net: f64 = top_buyers.iter().take(3).map(|b| b.net_value).sum::<f64>()
        + top_sellers.iter().take(3).map(|s| s.net_value).sum::<f64>();
    let denom = total_market_traded_value.unwrap_or(gross_buy_sum).max(1.0);
    let proxy = (top_cohort_net / denom).clamp(-1.0, 1.0);

    let phase_label = if bandarmology_score >= 50.0 && price_change_pct.abs() < 4.0 {
        "Big Accumulation"
    } else if bandarmology_score >= 15.0 && price_change_pct < 4.0 {
        "Accumulation"
    } else if bandarmology_score >= 15.0 && price_change_pct >= 4.0 {
        "Markup"
    } else if bandarmology_score <= -50.0 && price_change_pct.abs() < 4.0 {
        "Big Distribution"
    } else if bandarmology_score <= -15.0 && price_change_pct > -4.0 {
        "Distribution"
    } else if bandarmology_score <= -15.0 && price_change_pct <= -4.0 {
        "Markdown"
    } else {
        "Neutral"
    };

    BrokerFlowSummary {
        window_sessions: sessions.len(),
        total_traded_value: denom,
        foreign_net_value: foreign_net,
        domestic_net_value: domestic_net,
        top_buyers,
        top_sellers,
        hhi_concentration: hhi,
        accumulation_proxy: proxy,
        skew_top3,
        skew_top5,
        foreign_flow_norm,
        bandarmology_score,
        phase_label: phase_label.into(),
        disclaimer: "Broker codes aggregate multiple clients; estimated accumulation/distribution proxies do not identify beneficial owners or market-maker intent.".into(),
    }
}

/// Computes non-leaky forward 5-, 10-, and 20-bar event-study return statistics from signal bar indices.
pub fn compute_flow_event_study(
    bars: &[market_plus_domain::Bar],
    signal_indices: &[usize],
) -> EventStudyReport {
    let horizons = [5usize, 10, 20]
        .into_iter()
        .map(|days| {
            let mut rets = Vec::new();
            for &idx in signal_indices {
                if let (Some(b0), Some(b1)) = (bars.get(idx), bars.get(idx + days)) {
                    let c0 = b0.close.to_f64().unwrap_or(0.0);
                    let c1 = b1.close.to_f64().unwrap_or(0.0);
                    if c0 > 1e-12 {
                        rets.push(((c1 - c0) / c0) * 100.0);
                    }
                }
            }
            let sample_count = rets.len();
            if sample_count == 0 {
                return EventStudyHorizon {
                    days,
                    sample_count: 0,
                    mean_return_pct: 0.0,
                    median_return_pct: 0.0,
                    positive_hit_rate: 0.0,
                };
            }
            let mean_return_pct = rets.iter().sum::<f64>() / sample_count as f64;
            let pos = rets.iter().filter(|&&r| r > 0.0).count();
            let positive_hit_rate = pos as f64 / sample_count as f64;
            rets.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let median_return_pct = if sample_count % 2 == 1 {
                rets[sample_count / 2]
            } else {
                (rets[sample_count / 2 - 1] + rets[sample_count / 2]) / 2.0
            };
            EventStudyHorizon {
                days,
                sample_count,
                mean_return_pct,
                median_return_pct,
                positive_hit_rate,
            }
        })
        .collect();

    EventStudyReport {
        horizons,
        methodology_note: "Forward EOD close-to-close returns measured strictly after EOD broker summary availability (no intraday look-ahead).".into(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookMetrics {
    pub spread_bps: f64,
    pub bid_depth_total: f64,
    pub ask_depth_total: f64,
    pub imbalance: f64,
    pub best_bid: f64,
    pub best_ask: f64,
}

pub fn compute_order_book_metrics(snap: &OrderBookSnapshot) -> Option<OrderBookMetrics> {
    let best_bid = snap
        .bids
        .iter()
        .filter_map(|b| b.price.to_f64())
        .fold(0.0f64, f64::max);
    let best_ask = snap
        .asks
        .iter()
        .filter_map(|a| a.price.to_f64())
        .filter(|&p| p > 0.0)
        .fold(f64::INFINITY, f64::min);
    if best_bid <= 0.0 || !best_ask.is_finite() {
        return None;
    }
    let mid = (best_bid + best_ask) / 2.0;
    let spread_bps = ((best_ask - best_bid) / mid) * 10_000.0;
    let bid_depth: f64 = snap
        .bids
        .iter()
        .map(|b| b.quantity.to_f64().unwrap_or(0.0))
        .sum();
    let ask_depth: f64 = snap
        .asks
        .iter()
        .map(|a| a.quantity.to_f64().unwrap_or(0.0))
        .sum();
    let total = bid_depth + ask_depth;
    let imbalance = if total > 0.0 {
        (bid_depth - ask_depth) / total
    } else {
        0.0
    };
    Some(OrderBookMetrics {
        spread_bps,
        bid_depth_total: bid_depth,
        ask_depth_total: ask_depth,
        imbalance,
        best_bid,
        best_ask,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePrint {
    pub price: f64,
    pub qty: f64,
    pub is_buyer_maker: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DerivInput {
    pub venue: String,
    pub contract: String,
    pub open_interest: Option<f64>,
    pub oi_delta_pct: Option<f64>,
    pub funding_rate_pct: Option<f64>,
    pub lsr_account: Option<f64>,
    pub lsr_taker: Option<f64>,
    pub top_lsr_size: Option<f64>,
    pub mark_price: Option<f64>,
    pub long_liq_usd: Option<f64>,
    pub short_liq_usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneRange {
    pub low: f64,
    pub high: f64,
    pub midpoint: f64,
    pub volume_share_pct: f64,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CryptoTradeSetup {
    pub direction: String,
    pub confidence: f64,
    pub entry_zone_low: f64,
    pub entry_zone_high: f64,
    pub stop_loss: f64,
    pub take_profit_1: f64,
    pub take_profit_2: f64,
    pub risk_reward_1: f64,
    pub risk_reward_2: f64,
    pub reasoning: Vec<String>,
    #[serde(default)]
    pub is_watch_only: bool,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CryptoMicrostructureAnalysis {
    pub symbol: String,
    pub as_of: String,
    pub retrieved_ts: i64,
    pub spot_provider: String,
    pub spot_venue: String,
    pub spot_price: f64,
    pub mark_price: Option<f64>,
    pub trade_count: usize,
    pub buy_aggressor_volume: f64,
    pub sell_aggressor_volume: f64,
    pub cvd_net: Option<f64>,
    pub cvd_notional_usdt: Option<f64>,
    pub cvd_bias: String,
    pub best_bid: f64,
    pub best_ask: f64,
    pub spread_bps: f64,
    pub bid_depth_total: f64,
    pub ask_depth_total: f64,
    pub orderbook_imbalance: f64,
    pub bid_wall_price: Option<f64>,
    pub ask_wall_price: Option<f64>,
    pub poc_price: f64,
    pub vah_price: f64,
    pub val_price: f64,
    pub derivatives_venue: Option<String>,
    pub derivatives_contract: Option<String>,
    pub derivatives_status: String,
    pub open_interest: Option<f64>,
    pub oi_delta_pct: Option<f64>,
    pub funding_rate_pct: Option<f64>,
    pub lsr_account: Option<f64>,
    pub lsr_taker: Option<f64>,
    pub top_lsr_size: Option<f64>,
    pub long_liq_usd: Option<f64>,
    pub short_liq_usd: Option<f64>,
    pub wyckoff_phase: String,
    pub market_maker_regime: String,
    pub accumulation_zone: ZoneRange,
    pub distribution_zone: ZoneRange,
    pub setup: CryptoTradeSetup,
    pub disclaimer: String,
}

fn round_price(v: f64, spot: f64) -> f64 {
    let scale = if spot >= 10.0 { 100.0 } else { 1000.0 };
    (v * scale).round() / scale
}

/// Computes live spot order flow (aggressor CVD, L2 imbalance, Volume Profile POC/VAH/VAL),
/// perpetual futures positioning (OI, OI Delta, funding, LSR), explicit Wyckoff
/// Accumulation & Distribution price zones, and a directional setup without entity attribution.
pub fn analyze_crypto_microstructure(
    symbol: &str,
    as_of_iso: &str,
    bars: &[Bar],
    order_book: &OrderBookSnapshot,
    trades: &[TradePrint],
    deriv: Option<&DerivInput>,
) -> Result<CryptoMicrostructureAnalysis, String> {
    if bars.is_empty() {
        return Err("bars cannot be empty for crypto microstructure analysis".into());
    }
    let ob = compute_order_book_metrics(order_book)
        .ok_or_else(|| "order book snapshot lacks valid best bid/ask".to_string())?;

    let spot_price = bars
        .last()
        .and_then(|b| b.close.to_f64())
        .filter(|&p| p > 0.0)
        .unwrap_or((ob.best_bid + ob.best_ask) / 2.0);

    // Bid/ask liquidity walls
    let bid_wall_price = order_book
        .bids
        .iter()
        .filter_map(|lvl| Some((lvl.price.to_f64()?, lvl.quantity.to_f64()?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p);
    let ask_wall_price = order_book
        .asks
        .iter()
        .filter_map(|lvl| Some((lvl.price.to_f64()?, lvl.quantity.to_f64()?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p);

    // Real aggressor CVD from executed trades (`is_buyer_maker == false` => buyer lifted ask).
    // Never invent CVD from OHLCV if executed trades are empty.
    let mut buy_vol = 0.0;
    let mut sell_vol = 0.0;
    let mut cvd_notional_val = 0.0;
    for t in trades {
        if t.is_buyer_maker {
            sell_vol += t.qty;
            cvd_notional_val -= t.price * t.qty;
        } else {
            buy_vol += t.qty;
            cvd_notional_val += t.price * t.qty;
        }
    }
    let has_trades = !trades.is_empty();
    let total_trade_vol = buy_vol + sell_vol;
    let cvd_net_raw = buy_vol - sell_vol;
    let cvd_net = has_trades.then_some((cvd_net_raw * 1000.0).round() / 1000.0);
    let cvd_notional_usdt = has_trades.then_some((cvd_notional_val * 100.0).round() / 100.0);
    let cvd_ratio = if has_trades && total_trade_vol > 0.0 {
        cvd_net_raw / total_trade_vol
    } else {
        0.0
    };
    let cvd_bias = if !has_trades {
        "Unavailable (no executed trades)".to_string()
    } else if cvd_ratio > 0.06 {
        "Buy Aggressor Dominance".to_string()
    } else if cvd_ratio < -0.06 {
        "Sell Aggressor Dominance".to_string()
    } else {
        "Balanced Two-Way Flow".to_string()
    };

    // Volume Profile across up to 120 most recent bars
    let start_idx = bars.len().saturating_sub(120);
    let window = &bars[start_idx..];
    let mut min_low = f64::INFINITY;
    let mut max_high = f64::NEG_INFINITY;
    let mut tr_sum = 0.0;
    let mut tr_count = 0usize;
    for (idx, b) in window.iter().enumerate() {
        let lo = b.low.to_f64().unwrap_or(spot_price);
        let hi = b.high.to_f64().unwrap_or(spot_price);
        let cl = b.close.to_f64().unwrap_or(spot_price);
        if lo < min_low {
            min_low = lo;
        }
        if hi > max_high {
            max_high = hi;
        }
        if idx + 14 >= window.len() {
            let prev_close = if idx > 0 {
                window[idx - 1].close.to_f64().unwrap_or(cl)
            } else {
                cl
            };
            let tr = (hi - lo)
                .max((hi - prev_close).abs())
                .max((lo - prev_close).abs());
            tr_sum += tr;
            tr_count += 1;
        }
    }
    let atr = if tr_count > 0 {
        (tr_sum / tr_count as f64).max(spot_price * 0.005)
    } else {
        spot_price * 0.015
    };
    if !min_low.is_finite() || !max_high.is_finite() || max_high <= min_low {
        min_low = spot_price * 0.96;
        max_high = spot_price * 1.04;
    }

    const BUCKETS: usize = 24;
    let step = (max_high - min_low) / BUCKETS as f64;
    let mut profile = [0.0f64; BUCKETS];
    let mut total_bar_vol = 0.0;
    for b in window {
        let lo = b.low.to_f64().unwrap_or(spot_price);
        let hi = b.high.to_f64().unwrap_or(spot_price);
        let vol = b.volume.to_f64().unwrap_or(0.0).max(0.0);
        if vol <= 0.0 {
            continue;
        }
        total_bar_vol += vol;
        let b0 =
            (((lo - min_low) / step).floor() as isize).clamp(0, (BUCKETS - 1) as isize) as usize;
        let b1 =
            (((hi - min_low) / step).floor() as isize).clamp(0, (BUCKETS - 1) as isize) as usize;
        let span = (b1 - b0 + 1) as f64;
        for slot in &mut profile[b0..=b1] {
            *slot += vol / span;
        }
    }

    let (poc_idx, _) = profile
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .unwrap_or((BUCKETS / 2, &0.0));
    let mut left = poc_idx;
    let mut right = poc_idx;
    let mut va_vol = profile[poc_idx];
    let target_va = total_bar_vol * 0.70;
    while va_vol < target_va && (left > 0 || right + 1 < BUCKETS) {
        let left_v = if left > 0 { profile[left - 1] } else { -1.0 };
        let right_v = if right + 1 < BUCKETS {
            profile[right + 1]
        } else {
            -1.0
        };
        if right_v > left_v && right + 1 < BUCKETS {
            right += 1;
            va_vol += profile[right];
        } else if left > 0 {
            left -= 1;
            va_vol += profile[left];
        } else {
            break;
        }
    }

    let poc_price = round_price(min_low + (poc_idx as f64 + 0.5) * step, spot_price);
    let val_price = round_price(min_low + left as f64 * step, spot_price);
    let vah_price = round_price(min_low + (right as f64 + 1.0) * step, spot_price);

    let lower_vol: f64 = profile[..=poc_idx].iter().sum();
    let upper_vol: f64 = profile[poc_idx..].iter().sum();
    let lower_share = if total_bar_vol > 0.0 {
        (lower_vol / total_bar_vol) * 100.0
    } else {
        50.0
    };
    let upper_share = if total_bar_vol > 0.0 {
        (upper_vol / total_bar_vol) * 100.0
    } else {
        50.0
    };

    // Accumulation & Distribution Zones anchored around VAL / VAH and bid/ask clusters
    let acc_low = round_price((val_price - 0.55 * atr).max(min_low), spot_price);
    let acc_high = round_price(
        bid_wall_price
            .filter(|&w| w > acc_low && w < poc_price)
            .unwrap_or((val_price + 0.45 * atr).min(poc_price * 0.996))
            .max(acc_low + step * 0.5),
        spot_price,
    );
    let dist_high = round_price((vah_price + 0.55 * atr).min(max_high * 1.01), spot_price);
    let dist_low = round_price(
        ask_wall_price
            .filter(|&w| w < dist_high && w > poc_price)
            .unwrap_or((vah_price - 0.45 * atr).max(poc_price * 1.004))
            .min(dist_high - step * 0.5),
        spot_price,
    );

    let accumulation_zone = ZoneRange {
        low: acc_low,
        high: acc_high,
        midpoint: round_price((acc_low + acc_high) / 2.0, spot_price),
        volume_share_pct: (lower_share * 10.0).round() / 10.0,
        rationale: format!(
            "Anchored around 70% Value Area Low ({val_price:.2}) and lower-shelf demand ({lower_share:.1}% of window volume)."
        ),
    };
    let distribution_zone = ZoneRange {
        low: dist_low,
        high: dist_high,
        midpoint: round_price((dist_low + dist_high) / 2.0, spot_price),
        volume_share_pct: (upper_share * 10.0).round() / 10.0,
        rationale: format!(
            "Anchored around 70% Value Area High ({vah_price:.2}) and upper-shelf supply ({upper_share:.1}% of window volume)."
        ),
    };

    // Composite microstructure score (-1.0 .. +1.0)
    let mut score = 0.0;
    score += (cvd_ratio * 1.8).clamp(-0.35, 0.35);
    score += (ob.imbalance * 0.9).clamp(-0.25, 0.25);

    if spot_price <= accumulation_zone.high * 1.005 {
        score += 0.20;
    } else if spot_price >= distribution_zone.low * 0.995 {
        score -= 0.20;
    } else if spot_price > poc_price {
        score += 0.08;
    } else {
        score -= 0.08;
    }

    let mut reasoning = Vec::new();
    if has_trades {
        reasoning.push(format!(
            "Spot CVD: {cvd_net_raw:+.2} base units ({cvd_bias}; buys {buy_vol:.2} vs sells {sell_vol:.2} across {} executed trades).",
            trades.len()
        ));
    } else {
        reasoning.push("Spot CVD: Unavailable (no executed trades returned).".into());
    }
    reasoning.push(format!(
        "L2 Order Book: imbalance {imbalance:+.1}% (spread {spread:.2} bps; bid depth {bd:.2} vs ask depth {ad:.2}).",
        imbalance = ob.imbalance * 100.0,
        spread = ob.spread_bps,
        bd = ob.bid_depth_total,
        ad = ob.ask_depth_total,
    ));
    reasoning.push(format!(
        "Volume Profile: VAL {val_price:.2} | POC {poc_price:.2} | VAH {vah_price:.2}."
    ));

    if let Some(d) = deriv {
        let oi_d = d.oi_delta_pct.unwrap_or(0.0);
        if oi_d > 0.3 && spot_price >= poc_price {
            score += 0.15;
        } else if oi_d > 0.3 && spot_price < poc_price {
            score -= 0.15;
        }
        if let Some(fr) = d.funding_rate_pct {
            if fr > 0.03 {
                score -= 0.10; // crowded longs
            } else if fr < -0.02 {
                score += 0.10; // short squeeze fuel
            }
        }
        if let Some(lsrt) = d.lsr_taker {
            if lsrt > 1.1 {
                score += 0.08;
            } else if lsrt > 0.0 && lsrt < 0.9 {
                score -= 0.08;
            }
        }
        let oi_str = d
            .open_interest
            .map(|v| format!("{v:.0}"))
            .unwrap_or_else(|| "N/A".into());
        let oidelta_str = d
            .oi_delta_pct
            .map(|v| format!("{v:+.2}%"))
            .unwrap_or_else(|| "N/A".into());
        let fr_str = d
            .funding_rate_pct
            .map(|v| format!("{v:+.4}%"))
            .unwrap_or_else(|| "N/A".into());
        let lsra_str = d
            .lsr_account
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "N/A".into());
        let lsrt_str = d
            .lsr_taker
            .map(|v| format!("{v:.2}"))
            .unwrap_or_else(|| "N/A".into());
        reasoning.push(format!(
            "{} ({}) OI {} (Δ {}), Funding {}, Account LSR {}, Taker LSR {}.",
            d.venue, d.contract, oi_str, oidelta_str, fr_str, lsra_str, lsrt_str
        ));
    }

    let oi_delta = deriv.and_then(|d| d.oi_delta_pct).unwrap_or(0.0);
    let wyckoff_phase =
        if spot_price <= accumulation_zone.high && (cvd_ratio > 0.0 || ob.imbalance > 0.05) {
            "Wyckoff Accumulation / Spring Demand"
        } else if spot_price >= distribution_zone.low && (cvd_ratio < 0.0 || ob.imbalance < -0.05) {
            "Wyckoff Distribution / Supply Overhang"
        } else if spot_price > poc_price && oi_delta > 0.25 && cvd_ratio >= 0.0 {
            "Wyckoff Markup / Long Expansion"
        } else if spot_price < poc_price && oi_delta > 0.25 && cvd_ratio <= 0.0 {
            "Wyckoff Markdown / Short Expansion"
        } else {
            "Wyckoff Equilibrium / Two-Way Rotation"
        }
        .to_string();

    let market_maker_regime = if ob.imbalance > 0.15 && cvd_ratio < -0.05 {
        "Passive Bid Absorption (Bids Absorbing Market Sells)"
    } else if ob.imbalance < -0.15 && cvd_ratio > 0.05 {
        "Passive Ask Absorption (Asks Absorbing Market Buys)"
    } else if ob.imbalance > 0.15 && cvd_ratio >= 0.05 {
        "Bid-Side Support & Aggressive Lifting"
    } else if ob.imbalance < -0.15 && cvd_ratio <= -0.05 {
        "Ask-Side Pressure & Aggressive Hitting"
    } else {
        "Balanced Liquidity Provision Around POC"
    }
    .to_string();

    let direction = if score >= 0.14 {
        "Long"
    } else if score <= -0.14 {
        "Short"
    } else {
        "Neutral"
    }
    .to_string();
    let confidence = (score.abs() * 1.4).clamp(0.25, 0.92);

    let (entry_low, entry_high, stop_loss, tp1, tp2) = if direction == "Long" {
        let e_low = round_price(
            (spot_price - 0.55 * atr).max(min_low - 0.25 * atr),
            spot_price,
        );
        let e_high = round_price((spot_price + 0.15 * atr).max(e_low), spot_price);
        let sl = round_price((e_low - 1.35 * atr).min(spot_price - 1.5 * atr), spot_price);
        let t1 = round_price(
            (e_high + 1.5 * atr).max(val_price.min(e_high + 2.5 * atr)),
            spot_price,
        );
        let t2 = round_price(
            (t1 + 1.5 * atr).max(poc_price.min(t1 + 3.0 * atr)),
            spot_price,
        );
        (e_low, e_high, sl, t1, t2)
    } else if direction == "Short" {
        let e_high = round_price(
            (spot_price + 0.55 * atr).min(max_high + 0.25 * atr),
            spot_price,
        );
        let e_low = round_price((spot_price - 0.15 * atr).min(e_high), spot_price);
        let sl = round_price(
            (e_high + 1.35 * atr).max(spot_price + 1.5 * atr),
            spot_price,
        );
        let t1 = round_price(
            (e_low - 1.5 * atr).min(vah_price.max(e_low - 2.5 * atr)),
            spot_price,
        );
        let t2 = round_price(
            (t1 - 1.5 * atr).min(poc_price.max(t1 - 3.0 * atr)),
            spot_price,
        );
        (e_low, e_high, sl, t1, t2)
    } else {
        let e_low = round_price(
            (spot_price - 0.45 * atr).min(accumulation_zone.low),
            spot_price,
        );
        let e_high = round_price((spot_price + 0.35 * atr).max(e_low), spot_price);
        let sl = round_price(e_low - 1.25 * atr, spot_price);
        let t1 = round_price(
            (e_high + 1.5 * atr).max(val_price.min(e_high + 2.5 * atr)),
            spot_price,
        );
        let t2 = round_price(
            (t1 + 1.5 * atr).max(poc_price.min(t1 + 3.0 * atr)),
            spot_price,
        );
        (e_low, e_high, sl, t1, t2)
    };

    let entry_mid = (entry_low + entry_high) / 2.0;
    let risk = (entry_mid - stop_loss).abs().max(spot_price * 0.002);
    let rr1 = (((tp1 - entry_mid).abs() / risk) * 100.0).round() / 100.0;
    let rr2 = (((tp2 - entry_mid).abs() / risk) * 100.0).round() / 100.0;

    let mut warnings = Vec::new();
    let mut is_watch_only = direction == "Neutral";
    if is_watch_only {
        warnings.push(
            "Neutral verdict: showing Watch levels (Accumulation / Distribution bounds) without a directional trade plan."
                .into(),
        );
    } else if rr1 < 1.0 {
        warnings.push(format!(
            "Reward below risk (TP1 {rr1:.2}R < 1.00R) — downgraded to Neutral watch-only."
        ));
        is_watch_only = true;
    }
    if wyckoff_phase.contains("Accumulation") && cvd_bias.contains("Sell") {
        let div = "Flow divergence: Wyckoff structure shows absorption at Accumulation support despite net Sell Aggressor CVD.";
        reasoning.push(div.into());
        warnings.push(div.into());
    } else if wyckoff_phase.contains("Distribution") && cvd_bias.contains("Buy") {
        let div = "Flow divergence: Wyckoff structure warns of Distribution supply overhang despite net Buy Aggressor CVD.";
        reasoning.push(div.into());
        warnings.push(div.into());
    }

    let deriv_status = if deriv.is_some() {
        "Live".to_string()
    } else {
        "Unavailable".to_string()
    };
    Ok(CryptoMicrostructureAnalysis {
        symbol: symbol.to_string(),
        as_of: as_of_iso.to_string(),
        retrieved_ts: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(order_book.received_ts),
        spot_provider: order_book.provider_id.clone(),
        spot_venue: if order_book.provider_id == "gate_spot" {
            "Gate.io Spot (fallback)".into()
        } else {
            "Binance Spot".into()
        },
        spot_price: round_price(spot_price, spot_price),
        mark_price: deriv
            .and_then(|d| d.mark_price)
            .map(|m| round_price(m, spot_price)),
        trade_count: trades.len(),
        buy_aggressor_volume: (buy_vol * 1000.0).round() / 1000.0,
        sell_aggressor_volume: (sell_vol * 1000.0).round() / 1000.0,
        cvd_net,
        cvd_notional_usdt,
        cvd_bias,
        best_bid: ob.best_bid,
        best_ask: ob.best_ask,
        spread_bps: (ob.spread_bps * 100.0).round() / 100.0,
        bid_depth_total: (ob.bid_depth_total * 1000.0).round() / 1000.0,
        ask_depth_total: (ob.ask_depth_total * 1000.0).round() / 1000.0,
        orderbook_imbalance: (ob.imbalance * 10_000.0).round() / 10_000.0,
        bid_wall_price,
        ask_wall_price,
        poc_price,
        vah_price,
        val_price,
        derivatives_venue: deriv.map(|d| d.venue.clone()),
        derivatives_contract: deriv.map(|d| d.contract.clone()),
        derivatives_status: deriv_status,
        open_interest: deriv.and_then(|d| d.open_interest),
        oi_delta_pct: deriv
            .and_then(|d| d.oi_delta_pct)
            .map(|v| (v * 100.0).round() / 100.0),
        funding_rate_pct: deriv
            .and_then(|d| d.funding_rate_pct)
            .map(|v| (v * 10_000.0).round() / 10_000.0),
        lsr_account: deriv.and_then(|d| d.lsr_account),
        lsr_taker: deriv.and_then(|d| d.lsr_taker),
        top_lsr_size: deriv.and_then(|d| d.top_lsr_size),
        long_liq_usd: deriv.and_then(|d| d.long_liq_usd),
        short_liq_usd: deriv.and_then(|d| d.short_liq_usd),
        wyckoff_phase,
        market_maker_regime,
        accumulation_zone,
        distribution_zone,
        setup: CryptoTradeSetup {
            direction,
            confidence: (confidence * 100.0).round() / 100.0,
            entry_zone_low: entry_low,
            entry_zone_high: entry_high,
            stop_loss,
            take_profit_1: tp1,
            take_profit_2: tp2,
            risk_reward_1: rr1,
            risk_reward_2: rr2,
            reasoning,
            is_watch_only,
            warnings,
        },
        disclaimer: "Microstructure flow metrics (aggressor CVD, L2 depth imbalance, Volume Profile VAH/POC/VAL, OI delta, funding) describe public exchange liquidity and order flow without attributing identity to specific market makers.".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, BookLevel, InstrumentId};
    use rust_decimal::Decimal;

    #[test]
    fn broker_flow_computes_hhi_and_foreign_split() {
        let iid = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let rows = vec![
            BrokerFlowRecord {
                instrument_id: iid.clone(),
                provider_id: "idx_csv".into(),
                session_date: "2026-12-05".into(),
                broker_code: "ZP".into(),
                segment: "RG".into(),
                investor_type: InvestorType::Foreign,
                revision: 1,
                buy_volume: Decimal::from(1000),
                sell_volume: Decimal::from(200),
                buy_value: Decimal::from(10_000_000),
                sell_value: Decimal::from(2_000_000),
                avg_buy_price: Some(Decimal::from(10000)),
                avg_sell_price: Some(Decimal::from(10000)),
                available_ts: 1000,
            },
            BrokerFlowRecord {
                instrument_id: iid,
                provider_id: "idx_csv".into(),
                session_date: "2026-12-05".into(),
                broker_code: "CC".into(),
                segment: "RG".into(),
                investor_type: InvestorType::Domestic,
                revision: 1,
                buy_volume: Decimal::from(200),
                sell_volume: Decimal::from(1000),
                buy_value: Decimal::from(2_000_000),
                sell_value: Decimal::from(10_000_000),
                avg_buy_price: Some(Decimal::from(10000)),
                avg_sell_price: Some(Decimal::from(10000)),
                available_ts: 1000,
            },
        ];
        let summary = analyze_broker_flow(&rows, None, 1.2, 5);
        assert!(summary.foreign_net_value > 0.0);
        assert!(summary.domestic_net_value < 0.0);
        assert!(summary.hhi_concentration > 0.5);
        assert!(summary.disclaimer.contains("beneficial owners"));
        assert!((-1.0..=1.0).contains(&summary.skew_top3));
        assert!((-100.0..=100.0).contains(&summary.bandarmology_score));
    }

    #[test]
    fn bandarmology_skew_score_big_accumulation_and_event_study() {
        let iid = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let make_rec = |code: &str, inv: InvestorType, bv: i64, sv: i64| BrokerFlowRecord {
            instrument_id: iid.clone(),
            provider_id: "idx_csv".into(),
            session_date: "2026-12-05".into(),
            broker_code: code.into(),
            segment: "RG".into(),
            investor_type: inv,
            revision: 1,
            buy_volume: Decimal::from(bv / 10_000),
            sell_volume: Decimal::from(sv / 10_000),
            buy_value: Decimal::from(bv),
            sell_value: Decimal::from(sv),
            avg_buy_price: Some(Decimal::from(10_000)),
            avg_sell_price: Some(Decimal::from(10_000)),
            available_ts: 1000,
        };
        let recs = vec![
            make_rec("ZP", InvestorType::Foreign, 90_000_000, 10_000_000),
            make_rec("AK", InvestorType::Foreign, 60_000_000, 10_000_000),
            make_rec("BK", InvestorType::Foreign, 50_000_000, 10_000_000),
            make_rec("YP", InvestorType::Domestic, 10_000_000, 40_000_000),
        ];
        let s = analyze_broker_flow(&recs, Some(210_000_000.0), 1.0, 5);
        // Pw = 80M + 50M + 40M = 170M; NB_3 = 170M; NS_3 = 30M => Skew = 140/170 ~= 0.8235; FN = 1.0 => F = 86.76
        assert!((s.skew_top3 - (140.0 / 170.0)).abs() < 1e-6);
        assert!(s.bandarmology_score > 80.0);
        assert_eq!(s.phase_label, "Big Accumulation");

        let bars: Vec<market_plus_domain::Bar> = (0..30)
            .map(|i| market_plus_domain::Bar {
                instrument_id: iid.clone(),
                interval: market_plus_domain::Interval::D1,
                open_ts: i * 86_400_000,
                close_ts: (i + 1) * 86_400_000 - 1,
                open: Decimal::from(100 + i),
                high: Decimal::from(101 + i),
                low: Decimal::from(99 + i),
                close: Decimal::from(100 + i),
                volume: Decimal::from(1000),
                volume_kind: market_plus_domain::VolumeKind::ExchangeVolume,
                provider_id: "fixture".into(),
                revision: 1,
                is_final: true,
                received_ts: (i + 1) * 86_400_000,
            })
            .collect();
        let es = compute_flow_event_study(&bars, &[0, 5]);
        assert_eq!(es.horizons.len(), 3);
        assert_eq!(es.horizons[0].days, 5);
        assert_eq!(es.horizons[0].sample_count, 2);
        assert!(es.horizons[0].mean_return_pct > 0.0);
        assert!((es.horizons[0].positive_hit_rate - 1.0).abs() < 1e-9);
    }

    #[test]
    fn order_book_imbalance_and_spread() {
        let iid = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let snap = OrderBookSnapshot {
            instrument_id: iid,
            provider_id: "binance".into(),
            sequence: 1,
            event_ts: 1,
            received_ts: 2,
            bids: vec![BookLevel {
                price: Decimal::from(10000),
                quantity: Decimal::from(6),
            }],
            asks: vec![BookLevel {
                price: Decimal::from(10010),
                quantity: Decimal::from(4),
            }],
        };
        let m = compute_order_book_metrics(&snap).unwrap();
        assert!((m.imbalance - 0.2).abs() < 1e-9);
        assert!(m.spread_bps > 9.0 && m.spread_bps < 11.0);
    }

    #[test]
    fn crypto_microstructure_computes_cvd_profile_zones_and_setup() {
        let iid = InstrumentId::new("BINANCE", "LTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let bars: Vec<Bar> = (0..30)
            .map(|i| {
                let p = 80.0 + (i as f64) * 0.2;
                Bar {
                    instrument_id: iid.clone(),
                    interval: market_plus_domain::Interval::H4,
                    open_ts: i as i64 * 14_400_000,
                    close_ts: (i as i64 + 1) * 14_400_000,
                    open: Decimal::from_f64_retain(p).unwrap(),
                    high: Decimal::from_f64_retain(p + 0.8).unwrap(),
                    low: Decimal::from_f64_retain(p - 0.6).unwrap(),
                    close: Decimal::from_f64_retain(p + 0.3).unwrap(),
                    volume: Decimal::from(1000 + i as i64 * 25),
                    volume_kind: market_plus_domain::VolumeKind::ExchangeVolume,
                    provider_id: "binance".into(),
                    revision: 0,
                    is_final: true,
                    received_ts: (i as i64 + 1) * 14_400_000,
                }
            })
            .collect();
        let snap = OrderBookSnapshot {
            instrument_id: iid,
            provider_id: "binance".into(),
            sequence: 10,
            event_ts: 1,
            received_ts: 2,
            bids: vec![
                BookLevel {
                    price: Decimal::from_f64_retain(86.0).unwrap(),
                    quantity: Decimal::from(120),
                },
                BookLevel {
                    price: Decimal::from_f64_retain(82.5).unwrap(),
                    quantity: Decimal::from(500),
                },
            ],
            asks: vec![
                BookLevel {
                    price: Decimal::from_f64_retain(86.05).unwrap(),
                    quantity: Decimal::from(60),
                },
                BookLevel {
                    price: Decimal::from_f64_retain(88.0).unwrap(),
                    quantity: Decimal::from(350),
                },
            ],
        };
        let trades = vec![
            TradePrint {
                price: 86.05,
                qty: 40.0,
                is_buyer_maker: false,
            },
            TradePrint {
                price: 86.06,
                qty: 25.0,
                is_buyer_maker: false,
            },
            TradePrint {
                price: 86.00,
                qty: 15.0,
                is_buyer_maker: true,
            },
        ];
        let deriv = DerivInput {
            venue: "Gate.io".into(),
            contract: "LTC_USDT".into(),
            open_interest: Some(420_000.0),
            oi_delta_pct: Some(1.85),
            funding_rate_pct: Some(0.0085),
            lsr_account: Some(1.42),
            lsr_taker: Some(1.25),
            top_lsr_size: Some(1.38),
            mark_price: Some(86.04),
            long_liq_usd: Some(12500.0),
            short_liq_usd: Some(8400.0),
        };
        let out = analyze_crypto_microstructure(
            "LTCUSDT",
            "2026-12-06T00:00:00Z",
            &bars,
            &snap,
            &trades,
            Some(&deriv),
        )
        .unwrap();
        assert_eq!(out.buy_aggressor_volume, 65.0);
        assert_eq!(out.sell_aggressor_volume, 15.0);
        assert_eq!(out.cvd_net, Some(50.0));
        assert!(out.val_price <= out.poc_price && out.poc_price <= out.vah_price);
        assert!(out.accumulation_zone.low < out.accumulation_zone.high);
        assert!(out.distribution_zone.low < out.distribution_zone.high);
        assert!(out.accumulation_zone.high <= out.distribution_zone.low);
        assert_eq!(out.setup.direction, "Long");
        assert!(out.setup.take_profit_1 > out.setup.entry_zone_high);
        assert!(out.setup.stop_loss < out.setup.entry_zone_low);

        let no_trades = analyze_crypto_microstructure(
            "LTCUSDT",
            "2026-12-06T00:00:00Z",
            &bars,
            &snap,
            &[],
            None,
        )
        .unwrap();
        assert!(no_trades.cvd_net.is_none());
        assert!(no_trades.cvd_bias.starts_with("Unavailable"));
        assert_eq!(no_trades.derivatives_status, "Unavailable");
    }
}
