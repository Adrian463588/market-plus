//! Strictly causal chart patterns, swing-pivot support/resistance clustering,
//! candlestick patterns, and multi-timeframe screener (R05, IN-06..IN-08).
//! No future bars are ever inspected to label historical confirmation.

use market_plus_domain::{Bar, InstrumentId};
use market_plus_indicators::{closes, ema, rsi, sma};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatternBias {
    Bullish,
    Bearish,
    Neutral,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedPattern {
    pub name: String,
    pub bias: PatternBias,
    pub detected_at_index: usize,
    pub confirmed_ts: i64,
    pub invalidation_price: f64,
    pub tolerance_pct: f64,
    pub rule_explanation: String,
    pub causal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportResistanceCluster {
    pub level: f64,
    pub touches: usize,
    pub kind: String,
    pub confirmed_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwingPivot {
    pub index: usize,
    pub confirmed_at_index: usize,
    pub ts: i64,
    pub price: f64,
    pub is_high: bool,
}

/// Detects swing highs and lows strictly after `right_window` subsequent bars close.
/// Confirmed at `pivot_idx + right_window` — guaranteed zero repainting.
pub fn causal_swing_pivots(
    bars: &[Bar],
    left_window: usize,
    right_window: usize,
) -> Vec<SwingPivot> {
    let mut pivots = Vec::new();
    if bars.len() < left_window + right_window + 1 {
        return pivots;
    }
    for i in left_window..(bars.len() - right_window) {
        let hi = bars[i].high.to_f64().unwrap_or(0.0);
        let lo = bars[i].low.to_f64().unwrap_or(0.0);
        let is_swing_high = (i - left_window..i)
            .chain((i + 1)..=(i + right_window))
            .all(|j| bars[j].high.to_f64().unwrap_or(0.0) < hi);
        let is_swing_low = (i - left_window..i)
            .chain((i + 1)..=(i + right_window))
            .all(|j| bars[j].low.to_f64().unwrap_or(0.0) > lo);
        let conf_idx = i + right_window;
        if is_swing_high {
            pivots.push(SwingPivot {
                index: i,
                confirmed_at_index: conf_idx,
                ts: bars[conf_idx].close_ts,
                price: hi,
                is_high: true,
            });
        }
        if is_swing_low {
            pivots.push(SwingPivot {
                index: i,
                confirmed_at_index: conf_idx,
                ts: bars[conf_idx].close_ts,
                price: lo,
                is_high: false,
            });
        }
    }
    pivots
}

/// Clusters confirmed swing pivots within `tolerance_pct` (e.g. 0.015 = 1.5%).
pub fn cluster_support_resistance(
    bars: &[Bar],
    left_window: usize,
    right_window: usize,
    tolerance_pct: f64,
) -> Vec<SupportResistanceCluster> {
    let pivots = causal_swing_pivots(bars, left_window, right_window);
    let mut clusters: Vec<SupportResistanceCluster> = Vec::new();
    for pv in pivots {
        let kind = if pv.is_high { "resistance" } else { "support" };
        if let Some(existing) = clusters.iter_mut().find(|c| {
            c.kind == kind && ((c.level - pv.price).abs() / c.level.max(1e-9)) <= tolerance_pct
        }) {
            let n = existing.touches as f64;
            existing.level = (existing.level * n + pv.price) / (n + 1.0);
            existing.touches += 1;
            existing.confirmed_ts = existing.confirmed_ts.max(pv.ts);
        } else {
            clusters.push(SupportResistanceCluster {
                level: pv.price,
                touches: 1,
                kind: kind.into(),
                confirmed_ts: pv.ts,
            });
        }
    }
    clusters.sort_by_key(|a| std::cmp::Reverse(a.touches));
    clusters
}

/// Causal candlestick + structural chart patterns evaluated bar-by-bar using only `bars[0..=i]`.
pub fn detect_causal_patterns(bars: &[Bar]) -> Vec<DetectedPattern> {
    let mut out = Vec::new();
    let n = bars.len();
    for i in 1..n {
        let prev = &bars[i - 1];
        let curr = &bars[i];
        let po = prev.open.to_f64().unwrap_or(0.0);
        let pc = prev.close.to_f64().unwrap_or(0.0);
        let co = curr.open.to_f64().unwrap_or(0.0);
        let ch = curr.high.to_f64().unwrap_or(0.0);
        let cl = curr.low.to_f64().unwrap_or(0.0);
        let cc = curr.close.to_f64().unwrap_or(0.0);
        let range = (ch - cl).max(1e-9);
        let body = (cc - co).abs();

        // Doji
        if body / range <= 0.12 {
            out.push(DetectedPattern {
                name: "Doji".into(),
                bias: PatternBias::Neutral,
                detected_at_index: i,
                confirmed_ts: curr.close_ts,
                invalidation_price: cl,
                tolerance_pct: 0.12,
                rule_explanation: "Body <= 12% of high-low bar range".into(),
                causal: true,
            });
        }

        // Hammer (long lower shadow >= 2x body, close near high)
        let lower_shadow = co.min(cc) - cl;
        let upper_shadow = ch - co.max(cc);
        if body > 0.0 && lower_shadow >= 2.0 * body && upper_shadow <= 0.5 * body {
            out.push(DetectedPattern {
                name: "Hammer".into(),
                bias: PatternBias::Bullish,
                detected_at_index: i,
                confirmed_ts: curr.close_ts,
                invalidation_price: cl,
                tolerance_pct: 0.02,
                rule_explanation: "Lower shadow >= 2x body with small upper wick".into(),
                causal: true,
            });
        }

        // Bullish / Bearish Engulfing
        if pc < po && cc > co && co <= pc && cc >= po {
            out.push(DetectedPattern {
                name: "Bullish Engulfing".into(),
                bias: PatternBias::Bullish,
                detected_at_index: i,
                confirmed_ts: curr.close_ts,
                invalidation_price: cl,
                tolerance_pct: 0.01,
                rule_explanation: "Bullish candle body engulfs prior bearish candle body".into(),
                causal: true,
            });
        } else if pc > po && cc < co && co >= pc && cc <= po {
            out.push(DetectedPattern {
                name: "Bearish Engulfing".into(),
                bias: PatternBias::Bearish,
                detected_at_index: i,
                confirmed_ts: curr.close_ts,
                invalidation_price: ch,
                tolerance_pct: 0.01,
                rule_explanation: "Bearish candle body engulfs prior bullish candle body".into(),
                causal: true,
            });
        }

        // Morning / Evening Star (3-bar causal)
        if i >= 2 {
            let b0 = &bars[i - 2];
            let b0o = b0.open.to_f64().unwrap_or(0.0);
            let b0c = b0.close.to_f64().unwrap_or(0.0);
            let p_body = (pc - po).abs();
            let b0_body = (b0c - b0o).abs();
            if b0c < b0o && p_body < 0.35 * b0_body && cc > co && cc > (b0o + b0c) / 2.0 {
                out.push(DetectedPattern {
                    name: "Morning Star".into(),
                    bias: PatternBias::Bullish,
                    detected_at_index: i,
                    confirmed_ts: curr.close_ts,
                    invalidation_price: prev.low.to_f64().unwrap_or(cl).min(cl),
                    tolerance_pct: 0.02,
                    rule_explanation: "3-bar bullish reversal closing above bar-0 midpoint".into(),
                    causal: true,
                });
            } else if b0c > b0o && p_body < 0.35 * b0_body && cc < co && cc < (b0o + b0c) / 2.0 {
                out.push(DetectedPattern {
                    name: "Evening Star".into(),
                    bias: PatternBias::Bearish,
                    detected_at_index: i,
                    confirmed_ts: curr.close_ts,
                    invalidation_price: prev.high.to_f64().unwrap_or(ch).max(ch),
                    tolerance_pct: 0.02,
                    rule_explanation: "3-bar bearish reversal closing below bar-0 midpoint".into(),
                    causal: true,
                });
            }
        }

        // Causal Bull/Bear Flag breakout: 5-bar impulse (>=4%) + 4..=8 bar tight channel + breakout
        if i >= 12 {
            let pole_start = bars[i - 10].close.to_f64().unwrap_or(0.0);
            let pole_end = bars[i - 5].close.to_f64().unwrap_or(0.0);
            let pole_ret = if pole_start > 0.0 {
                (pole_end - pole_start) / pole_start
            } else {
                0.0
            };
            let cons_slice = &bars[(i - 4)..i];
            let cons_hi = cons_slice
                .iter()
                .map(|b| b.high.to_f64().unwrap_or(0.0))
                .fold(f64::NEG_INFINITY, f64::max);
            let cons_lo = cons_slice
                .iter()
                .map(|b| b.low.to_f64().unwrap_or(0.0))
                .fold(f64::INFINITY, f64::min);
            if pole_ret >= 0.04 && cc > cons_hi && (cons_hi - cons_lo) / cons_hi.max(1e-9) <= 0.05 {
                out.push(DetectedPattern {
                    name: "Bull Flag".into(),
                    bias: PatternBias::Bullish,
                    detected_at_index: i,
                    confirmed_ts: curr.close_ts,
                    invalidation_price: cons_lo,
                    tolerance_pct: 0.05,
                    rule_explanation: "Impulse >= +4% followed by <=5% consolidation breakout"
                        .into(),
                    causal: true,
                });
            } else if pole_ret <= -0.04
                && cc < cons_lo
                && (cons_hi - cons_lo) / cons_hi.max(1e-9) <= 0.05
            {
                out.push(DetectedPattern {
                    name: "Bear Flag".into(),
                    bias: PatternBias::Bearish,
                    detected_at_index: i,
                    confirmed_ts: curr.close_ts,
                    invalidation_price: cons_hi,
                    tolerance_pct: 0.05,
                    rule_explanation: "Impulse <= -4% followed by <=5% consolidation breakdown"
                        .into(),
                    causal: true,
                });
            }
        }
    }

    // Causal Double Top / Double Bottom from confirmed swing pivots
    let pivots = causal_swing_pivots(bars, 2, 2);
    let highs: Vec<&SwingPivot> = pivots.iter().filter(|p| p.is_high).collect();
    for w in highs.windows(2) {
        let diff_pct = (w[0].price - w[1].price).abs() / w[0].price.max(1e-9);
        if diff_pct <= 0.025 && w[1].index > w[0].index + 2 {
            out.push(DetectedPattern {
                name: "Double Top".into(),
                bias: PatternBias::Bearish,
                detected_at_index: w[1].confirmed_at_index,
                confirmed_ts: w[1].ts,
                invalidation_price: w[1].price * 1.01,
                tolerance_pct: 0.025,
                rule_explanation: "Two confirmed swing highs within 2.5% tolerance".into(),
                causal: true,
            });
        }
    }
    let lows: Vec<&SwingPivot> = pivots.iter().filter(|p| !p.is_high).collect();
    for w in lows.windows(2) {
        let diff_pct = (w[0].price - w[1].price).abs() / w[0].price.max(1e-9);
        if diff_pct <= 0.025 && w[1].index > w[0].index + 2 {
            out.push(DetectedPattern {
                name: "Double Bottom".into(),
                bias: PatternBias::Bullish,
                detected_at_index: w[1].confirmed_at_index,
                confirmed_ts: w[1].ts,
                invalidation_price: w[1].price * 0.99,
                tolerance_pct: 0.025,
                rule_explanation: "Two confirmed swing lows within 2.5% tolerance".into(),
                causal: true,
            });
        }
    }
    out.sort_by_key(|p| p.detected_at_index);
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenerRow {
    pub instrument_id: InstrumentId,
    pub last_close: f64,
    pub change_pct: f64,
    pub rsi14: Option<f64>,
    pub sma20: Option<f64>,
    pub sma50: Option<f64>,
    pub bullish_alignment: bool,
    pub latest_pattern: Option<String>,
}

pub fn evaluate_screener(instrument_id: &InstrumentId, bars: &[Bar]) -> Option<ScreenerRow> {
    if bars.is_empty() {
        return None;
    }
    let cs = closes(bars);
    let last_close = *cs.last()?;
    let prev_close = if cs.len() >= 2 {
        cs[cs.len() - 2]
    } else {
        last_close
    };
    let change_pct = if prev_close > 0.0 {
        ((last_close - prev_close) / prev_close) * 100.0
    } else {
        0.0
    };
    let s20 = sma(&cs, 20).ok()?.last().copied().flatten();
    let s50 = sma(&cs, 50).ok()?.last().copied().flatten();
    let e20 = ema(&cs, 20).ok()?.last().copied().flatten();
    let r14 = rsi(&cs, 14).ok()?.last().copied().flatten();
    let bullish_alignment = match (s20, s50, e20) {
        (Some(a), Some(b), Some(e)) => last_close > a && a > b && last_close > e,
        (Some(a), None, _) => last_close > a,
        _ => false,
    };
    let latest_pattern = detect_causal_patterns(bars).last().map(|p| p.name.clone());
    Some(ScreenerRow {
        instrument_id: instrument_id.clone(),
        last_close,
        change_pct,
        rsi14: r14,
        sma20: s20,
        sma50: s50,
        bullish_alignment,
        latest_pattern,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, Interval, VolumeKind};
    use rust_decimal::Decimal;

    fn mk_ohlc(rows: &[(f64, f64, f64, f64)]) -> Vec<Bar> {
        let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        rows.iter()
            .enumerate()
            .map(|(i, &(o, h, l, c))| Bar {
                instrument_id: id.clone(),
                interval: Interval::D1,
                open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                open: Decimal::from_f64_retain(o).unwrap(),
                high: Decimal::from_f64_retain(h).unwrap(),
                low: Decimal::from_f64_retain(l).unwrap(),
                close: Decimal::from_f64_retain(c).unwrap(),
                volume: Decimal::from(1000),
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "fixture".into(),
                revision: 1,
                is_final: true,
                received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
            })
            .collect()
    }

    #[test]
    fn causal_patterns_never_repaint_past_confirmations() {
        let rows = vec![
            (100.0, 102.0, 99.0, 101.0),
            (101.0, 104.0, 100.0, 103.0),
            (103.0, 110.0, 102.0, 108.0), // swing high candidate
            (108.0, 109.0, 104.0, 105.0),
            (105.0, 106.0, 101.0, 102.0), // confirms idx 2 at idx 4
            (102.0, 104.0, 100.0, 103.0),
            (103.0, 115.0, 102.0, 114.0),
        ];
        let full = mk_ohlc(&rows);
        let full_patterns = detect_causal_patterns(&full);
        for t in 1..=full.len() {
            let prefix_patterns = detect_causal_patterns(&full[..t]);
            let expected: Vec<_> = full_patterns
                .iter()
                .filter(|p| p.detected_at_index < t)
                .map(|p| (&p.name, p.detected_at_index))
                .collect();
            let actual: Vec<_> = prefix_patterns
                .iter()
                .map(|p| (&p.name, p.detected_at_index))
                .collect();
            assert_eq!(actual, expected, "Repaint detected at prefix length {t}");
        }
    }
}
