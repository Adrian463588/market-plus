//! IDX broker-flow accumulation/distribution proxies (without beneficial-owner claims)
//! and crypto order-book microstructure metrics (R07, R08, FL-01..FL-04).

use market_plus_domain::{BrokerFlowRecord, InvestorType, OrderBookSnapshot};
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
}
