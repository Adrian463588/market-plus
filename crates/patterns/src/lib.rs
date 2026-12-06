//! Strictly causal chart patterns, swing-pivot support/resistance clustering,
//! candlestick patterns, and multi-timeframe screener (R05, IN-06..IN-08).
//! No future bars are ever inspected to label historical confirmation.

use market_plus_domain::{Bar, InstrumentId, VolumeKind};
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
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub pattern_id: String,
    #[serde(default)]
    pub confidence: f64,
    #[serde(default)]
    pub marker_index: Option<usize>,
    #[serde(default)]
    pub signal_marker: Option<String>,
    #[serde(default)]
    pub target_price: Option<f64>,
    #[serde(default)]
    pub prz_low: Option<f64>,
    #[serde(default)]
    pub prz_high: Option<f64>,
    #[serde(default)]
    pub channel_points: Vec<(usize, f64)>,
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

#[allow(clippy::too_many_arguments)]
fn make_pattern(
    name: impl Into<String>,
    category: impl Into<String>,
    bias: PatternBias,
    detected_at_index: usize,
    confirmed_ts: i64,
    invalidation_price: f64,
    tolerance_pct: f64,
    rule_explanation: impl Into<String>,
) -> DetectedPattern {
    let name_s = name.into();
    let cat_s = category.into();
    let slug: String = name_s
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let pattern_id = format!("pat-{cat_s}-{detected_at_index}-{slug}");
    DetectedPattern {
        name: name_s,
        bias,
        detected_at_index,
        confirmed_ts,
        invalidation_price,
        tolerance_pct,
        rule_explanation: rule_explanation.into(),
        causal: true,
        category: cat_s,
        pattern_id,
        confidence: 0.72,
        marker_index: None,
        signal_marker: None,
        target_price: None,
        prz_low: None,
        prz_high: None,
        channel_points: Vec::new(),
    }
}

fn check_structural_suffix(
    alt: &[SwingPivot],
    conf_idx: usize,
    conf_ts: i64,
    bars: &[Bar],
    out: &mut Vec<DetectedPattern>,
) {
    let m = alt.len();
    // 4-pivot alternating windows: Triangles & Pennants (handles ending on high or low)
    if m >= 4 {
        let q = &alt[(m - 4)..];
        let (q0, q1, q2, q3) = (&q[0], &q[1], &q[2], &q[3]);
        if q3.index.saturating_sub(q0.index) <= 65 {
            let (h1, h2, l1, l2) = if q0.is_high {
                (q0.price, q2.price, q1.price, q3.price)
            } else {
                (q1.price, q3.price, q0.price, q2.price)
            };
            let hi_diff = (h2 - h1).abs() / h1.max(1e-9);
            let lo_diff = (l2 - l1).abs() / l1.max(1e-9);
            let prior_close = bars[q0.index.saturating_sub(6)]
                .close
                .to_f64()
                .unwrap_or(q0.price);
            if hi_diff <= 0.015 && l2 > l1 * 1.005 {
                let mut pat = make_pattern(
                    "Ascending Triangle",
                    "continuation",
                    PatternBias::Bullish,
                    conf_idx,
                    conf_ts,
                    l2 * 0.99,
                    0.015,
                    "Flat upper resistance with rising swing lows",
                );
                pat.target_price = Some(h2 + (h1 - l1).max(0.0));
                out.push(pat);
            } else if lo_diff <= 0.015 && h2 < h1 * 0.995 {
                let mut pat = make_pattern(
                    "Descending Triangle",
                    "continuation",
                    PatternBias::Bearish,
                    conf_idx,
                    conf_ts,
                    h2 * 1.01,
                    0.015,
                    "Flat lower support with falling swing highs",
                );
                pat.target_price = Some((l2 - (h1 - l1).max(0.0)).max(0.0));
                out.push(pat);
            } else if h2 < h1 * 0.995 && l2 > l1 * 1.005 {
                if q0.price > prior_close * 1.03 {
                    let mut pat = make_pattern(
                        "Bullish Pennant",
                        "continuation",
                        PatternBias::Bullish,
                        conf_idx,
                        conf_ts,
                        l2 * 0.99,
                        0.03,
                        "Converging pennant consolidation following bullish leg",
                    );
                    pat.channel_points = vec![
                        (q0.index, q0.price),
                        (q1.index, q1.price),
                        (q2.index, q2.price),
                        (q3.index, q3.price),
                    ];
                    out.push(pat);
                } else if q0.price < prior_close * 0.97 {
                    let mut pat = make_pattern(
                        "Bearish Pennant",
                        "continuation",
                        PatternBias::Bearish,
                        conf_idx,
                        conf_ts,
                        h2 * 1.01,
                        0.03,
                        "Converging pennant consolidation following bearish leg",
                    );
                    pat.channel_points = vec![
                        (q0.index, q0.price),
                        (q1.index, q1.price),
                        (q2.index, q2.price),
                        (q3.index, q3.price),
                    ];
                    out.push(pat);
                } else {
                    let mut pat = make_pattern(
                        "Symmetrical Triangle",
                        "continuation",
                        PatternBias::Neutral,
                        conf_idx,
                        conf_ts,
                        (h2 + l2) * 0.5,
                        0.025,
                        "Converging lower highs and higher lows narrowing range",
                    );
                    pat.confidence = 0.68;
                    pat.channel_points = vec![
                        (q0.index, q0.price),
                        (q1.index, q1.price),
                        (q2.index, q2.price),
                        (q3.index, q3.price),
                    ];
                    out.push(pat);
                }
            }
        }
    }

    // 5-pivot alternating windows: H&S, Inv H&S, Harmonics (XABCD), Wolfe Wave (1-5)
    if m >= 5 {
        let p = &alt[(m - 5)..];
        let (p0, p1, p2, p3, p4) = (&p[0], &p[1], &p[2], &p[3], &p[4]);
        let same_side_tol = 0.04;

        // 1. Head & Shoulders (H-L-H-L-H) and Inverse Head & Shoulders (L-H-L-H-L)
        if p0.is_high && !p1.is_high && p2.is_high && !p3.is_high && p4.is_high {
            let shoulder_diff = (p0.price - p4.price).abs() / p0.price.max(1e-9);
            if p2.price > p0.price * 1.01
                && p2.price > p4.price * 1.01
                && shoulder_diff <= same_side_tol
            {
                let neckline = (p1.price + p3.price) * 0.5;
                let mut pat = make_pattern(
                    "Head and Shoulders",
                    "reversal",
                    PatternBias::Bearish,
                    conf_idx,
                    conf_ts,
                    p4.price * 1.005,
                    same_side_tol,
                    format!(
                        "Head {:.2} above symmetric shoulders ({:.2} / {:.2}), neckline {:.2}",
                        p2.price, p0.price, p4.price, neckline
                    ),
                );
                pat.target_price = Some((neckline - (p2.price - neckline)).max(0.0));
                out.push(pat);
            }
        } else if !p0.is_high && p1.is_high && !p2.is_high && p3.is_high && !p4.is_high {
            let shoulder_diff = (p0.price - p4.price).abs() / p0.price.max(1e-9);
            if p2.price < p0.price * 0.99
                && p2.price < p4.price * 0.99
                && shoulder_diff <= same_side_tol
            {
                let neckline = (p1.price + p3.price) * 0.5;
                let mut pat = make_pattern(
                    "Inverse Head and Shoulders",
                    "reversal",
                    PatternBias::Bullish,
                    conf_idx,
                    conf_ts,
                    p4.price * 0.995,
                    same_side_tol,
                    format!(
                        "Head {:.2} below symmetric shoulders ({:.2} / {:.2}), neckline {:.2}",
                        p2.price, p0.price, p4.price, neckline
                    ),
                );
                pat.target_price = Some(neckline + (neckline - p2.price));
                out.push(pat);
            }
        }

        // 3. Harmonics (X-A-B-C-D: Gartley, Butterfly, Bat, Crab)
        let is_bull_xabcd = !p0.is_high
            && p1.is_high
            && !p2.is_high
            && p3.is_high
            && !p4.is_high
            && p1.price > p0.price
            && p2.price < p1.price
            && p3.price > p2.price
            && p4.price < p3.price;
        let is_bear_xabcd = p0.is_high
            && !p1.is_high
            && p2.is_high
            && !p3.is_high
            && p4.is_high
            && p1.price < p0.price
            && p2.price > p1.price
            && p3.price < p2.price
            && p4.price > p3.price;
        if is_bull_xabcd || is_bear_xabcd {
            let xa = (p1.price - p0.price).abs().max(1e-9);
            let ab = (p2.price - p1.price).abs();
            let bc = (p3.price - p2.price).abs().max(1e-9);
            let xd = (p4.price - p0.price).abs();
            let r_ab = ab / xa;
            let r_bc = bc / ab.max(1e-9);
            // Signed XD ratio: if D stays between X and A => retracement < 1.0; if D extends beyond X => > 1.0
            let extends_beyond_x = if is_bull_xabcd {
                p4.price < p0.price
            } else {
                p4.price > p0.price
            };
            let ad_ratio = if extends_beyond_x {
                1.0 + xd / xa
            } else {
                1.0 - (xd / xa)
            };
            let harm_bias = if is_bull_xabcd {
                PatternBias::Bullish
            } else {
                PatternBias::Bearish
            };
            let side_label = if is_bull_xabcd { "Bullish" } else { "Bearish" };
            let target_382 = if is_bull_xabcd {
                p4.price + (p1.price - p4.price).abs() * 0.382
            } else {
                p4.price - (p4.price - p1.price).abs() * 0.382
            };

            let matched_name = if (0.35..=0.95).contains(&r_bc) {
                if (0.55..=0.68).contains(&r_ab) && (0.72..=0.84).contains(&ad_ratio) {
                    Some("Gartley")
                } else if (0.35..=0.55).contains(&r_ab) && (0.84..=0.94).contains(&ad_ratio) {
                    Some("Bat")
                } else if (0.72..=0.84).contains(&r_ab) && (1.20..=1.68).contains(&ad_ratio) {
                    Some("Butterfly")
                } else if (0.35..=0.66).contains(&r_ab) && (1.50..=1.72).contains(&ad_ratio) {
                    Some("Crab")
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(hname) = matched_name {
                let mut pat = make_pattern(
                    format!("{side_label} {hname}"),
                    "harmonic",
                    harm_bias,
                    conf_idx,
                    conf_ts,
                    if is_bull_xabcd {
                        p4.price * 0.985
                    } else {
                        p4.price * 1.015
                    },
                    0.04,
                    format!(
                        "XABCD harmonic ratio AB/XA={r_ab:.3}, BC/AB={r_bc:.3}, AD/XA={ad_ratio:.3}"
                    ),
                );
                let prz_pad = (xa * 0.02).max(p4.price * 0.004);
                pat.confidence = 0.78;
                pat.prz_low = Some((p4.price - prz_pad).max(0.0));
                pat.prz_high = Some(p4.price + prz_pad);
                pat.channel_points = vec![
                    (p0.index, p0.price),
                    (p1.index, p1.price),
                    (p2.index, p2.price),
                    (p3.index, p3.price),
                    (p4.index, p4.price),
                ];
                pat.target_price = Some(target_382);
                out.push(pat);
            }
        }

        // 4. Wolfe Wave (1-2-3-4-5) with BUY / SELL triangle marker at Point 5
        // Bullish P5: L1 - H2 - L3 - H4 - L5 wedge down
        if !p0.is_high && p1.is_high && !p2.is_high && p3.is_high && !p4.is_high {
            let dt13 = (p2.index.saturating_sub(p0.index)).max(1) as f64;
            let dt24 = (p3.index.saturating_sub(p1.index)).max(1) as f64;
            let slope13 = (p2.price - p0.price) / dt13;
            let slope24 = (p3.price - p1.price) / dt24;
            let line13_at_5 = p0.price + slope13 * (p4.index.saturating_sub(p0.index) as f64);
            if p2.price < p0.price
                && p3.price < p1.price
                && p3.price > p0.price
                && slope24 < slope13
                && p4.price <= line13_at_5 * 1.012
            {
                let dt14 = (p3.index.saturating_sub(p0.index)).max(1) as f64;
                let epa_target =
                    p0.price + ((p3.price - p0.price) / dt14) * ((p4.index - p0.index + 6) as f64);
                let mut pat = make_pattern(
                    "Wolfe Wave (Bullish P5)",
                    "wolfe_wave",
                    PatternBias::Bullish,
                    conf_idx,
                    conf_ts,
                    p4.price * 0.99,
                    0.012,
                    format!(
                        "Converging 1-5 wedge complete at P5 ({:.2}); BUY signal targeting EPA ~{:.2}",
                        p4.price, epa_target
                    ),
                );
                pat.confidence = 0.80;
                pat.marker_index = Some(p4.index);
                pat.signal_marker = Some("BUY".into());
                pat.target_price = Some(epa_target.max(p3.price));
                pat.channel_points = vec![
                    (p0.index, p0.price),
                    (p1.index, p1.price),
                    (p2.index, p2.price),
                    (p3.index, p3.price),
                    (p4.index, p4.price),
                ];
                out.push(pat);
            }
        }
        // Bearish P5: H1 - L2 - H3 - L4 - H5 wedge up
        if p0.is_high && !p1.is_high && p2.is_high && !p3.is_high && p4.is_high {
            let dt13 = (p2.index.saturating_sub(p0.index)).max(1) as f64;
            let dt24 = (p3.index.saturating_sub(p1.index)).max(1) as f64;
            let slope13 = (p2.price - p0.price) / dt13;
            let slope24 = (p3.price - p1.price) / dt24;
            let line13_at_5 = p0.price + slope13 * (p4.index.saturating_sub(p0.index) as f64);
            if p2.price > p0.price
                && p3.price > p1.price
                && p3.price < p0.price
                && slope24 > slope13
                && p4.price >= line13_at_5 * 0.988
            {
                let dt14 = (p3.index.saturating_sub(p0.index)).max(1) as f64;
                let epa_target =
                    p0.price + ((p3.price - p0.price) / dt14) * ((p4.index - p0.index + 6) as f64);
                let mut pat = make_pattern(
                    "Wolfe Wave (Bearish P5)",
                    "wolfe_wave",
                    PatternBias::Bearish,
                    conf_idx,
                    conf_ts,
                    p4.price * 1.01,
                    0.012,
                    format!(
                        "Converging 1-5 wedge complete at P5 ({:.2}); SELL signal targeting EPA ~{:.2}",
                        p4.price, epa_target
                    ),
                );
                pat.confidence = 0.80;
                pat.marker_index = Some(p4.index);
                pat.signal_marker = Some("SELL".into());
                pat.target_price = Some(epa_target.min(p3.price).max(0.0));
                pat.channel_points = vec![
                    (p0.index, p0.price),
                    (p1.index, p1.price),
                    (p2.index, p2.price),
                    (p3.index, p3.price),
                    (p4.index, p4.price),
                ];
                out.push(pat);
            }
        }
    }

    // 5. 6-pivot Elliott Wave Impulse (0-1-2-3-4-5)
    if m >= 6 {
        let e = &alt[(m - 6)..];
        let (w0, w1, w2, w3, w4, w5) = (&e[0], &e[1], &e[2], &e[3], &e[4], &e[5]);
        if !w0.is_high && w1.is_high && !w2.is_high && w3.is_high && !w4.is_high && w5.is_high {
            let l1 = w1.price - w0.price;
            let l3 = w3.price - w2.price;
            let l5 = w5.price - w4.price;
            if l1 > 0.0
                && w2.price > w0.price
                && w3.price > w1.price
                && w4.price > w1.price
                && w5.price > w3.price * 0.99
                && l3 > l1.min(l5)
            {
                let mut pat = make_pattern(
                    "Elliott Wave Impulse (Bullish)",
                    "elliott_wave",
                    PatternBias::Bullish,
                    conf_idx,
                    conf_ts,
                    w4.price,
                    0.01,
                    format!(
                        "Valid 5-wave bullish impulse ({:.2} -> {:.2}), W2 above W0, W4 above W1",
                        w0.price, w5.price
                    ),
                );
                pat.target_price = Some(w4.price);
                out.push(pat);
            }
        } else if w0.is_high
            && !w1.is_high
            && w2.is_high
            && !w3.is_high
            && w4.is_high
            && !w5.is_high
        {
            let l1 = w0.price - w1.price;
            let l3 = w2.price - w3.price;
            let l5 = w4.price - w5.price;
            if l1 > 0.0
                && w2.price < w0.price
                && w3.price < w1.price
                && w4.price < w1.price
                && w5.price < w3.price * 1.01
                && l3 > l1.min(l5)
            {
                let mut pat = make_pattern(
                    "Elliott Wave Impulse (Bearish)",
                    "elliott_wave",
                    PatternBias::Bearish,
                    conf_idx,
                    conf_ts,
                    w4.price,
                    0.01,
                    format!(
                        "Valid 5-wave bearish impulse ({:.2} -> {:.2}), W2 below W0, W4 below W1",
                        w0.price, w5.price
                    ),
                );
                pat.target_price = Some(w4.price);
                out.push(pat);
            }
        }
    }
}

/// Causal candlestick + structural/harmonic/Elliott/Wolfe chart patterns evaluated strictly on `bars[0..=i]`.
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
            out.push(make_pattern(
                "Doji",
                "candlestick",
                PatternBias::Neutral,
                i,
                curr.close_ts,
                cl,
                0.12,
                "Body <= 12% of high-low bar range",
            ));
        }

        // Hammer (long lower shadow >= 2x body, close near high)
        let lower_shadow = co.min(cc) - cl;
        let upper_shadow = ch - co.max(cc);
        if body > 0.0 && lower_shadow >= 2.0 * body && upper_shadow <= 0.5 * body {
            out.push(make_pattern(
                "Hammer",
                "candlestick",
                PatternBias::Bullish,
                i,
                curr.close_ts,
                cl,
                0.02,
                "Lower shadow >= 2x body with small upper wick",
            ));
        }

        // Bullish / Bearish Engulfing
        if pc < po && cc > co && co <= pc && cc >= po {
            out.push(make_pattern(
                "Bullish Engulfing",
                "candlestick",
                PatternBias::Bullish,
                i,
                curr.close_ts,
                cl,
                0.01,
                "Bullish candle body engulfs prior bearish candle body",
            ));
        } else if pc > po && cc < co && co >= pc && cc <= po {
            out.push(make_pattern(
                "Bearish Engulfing",
                "candlestick",
                PatternBias::Bearish,
                i,
                curr.close_ts,
                ch,
                0.01,
                "Bearish candle body engulfs prior bullish candle body",
            ));
        }

        // Morning / Evening Star (3-bar causal)
        if i >= 2 {
            let b0 = &bars[i - 2];
            let b0o = b0.open.to_f64().unwrap_or(0.0);
            let b0c = b0.close.to_f64().unwrap_or(0.0);
            let p_body = (pc - po).abs();
            let b0_body = (b0c - b0o).abs();
            if b0c < b0o && p_body < 0.35 * b0_body && cc > co && cc > (b0o + b0c) / 2.0 {
                out.push(make_pattern(
                    "Morning Star",
                    "candlestick",
                    PatternBias::Bullish,
                    i,
                    curr.close_ts,
                    prev.low.to_f64().unwrap_or(cl).min(cl),
                    0.02,
                    "3-bar bullish reversal closing above bar-0 midpoint",
                ));
            } else if b0c > b0o && p_body < 0.35 * b0_body && cc < co && cc < (b0o + b0c) / 2.0 {
                out.push(make_pattern(
                    "Evening Star",
                    "candlestick",
                    PatternBias::Bearish,
                    i,
                    curr.close_ts,
                    prev.high.to_f64().unwrap_or(ch).max(ch),
                    0.02,
                    "3-bar bearish reversal closing below bar-0 midpoint",
                ));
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
                out.push(make_pattern(
                    "Bull Flag",
                    "continuation",
                    PatternBias::Bullish,
                    i,
                    curr.close_ts,
                    cons_lo,
                    0.05,
                    "Impulse >= +4% followed by <=5% consolidation breakout",
                ));
            } else if pole_ret <= -0.04
                && cc < cons_lo
                && (cons_hi - cons_lo) / cons_hi.max(1e-9) <= 0.05
            {
                out.push(make_pattern(
                    "Bear Flag",
                    "continuation",
                    PatternBias::Bearish,
                    i,
                    curr.close_ts,
                    cons_hi,
                    0.05,
                    "Impulse <= -4% followed by <=5% consolidation breakdown",
                ));
            }
        }
    }

    // Strictly causal Double Top / Bottom + Structural / Harmonic / Elliott / Wolfe Wave forward pass
    let pivots = causal_swing_pivots(bars, 2, 2);
    let highs: Vec<&SwingPivot> = pivots.iter().filter(|p| p.is_high).collect();
    for w in highs.windows(2) {
        let diff_pct = (w[0].price - w[1].price).abs() / w[0].price.max(1e-9);
        if diff_pct <= 0.025 && w[1].index > w[0].index + 2 {
            out.push(make_pattern(
                "Double Top",
                "reversal",
                PatternBias::Bearish,
                w[1].confirmed_at_index,
                w[1].ts,
                w[1].price * 1.01,
                0.025,
                "Two confirmed swing highs within 2.5% tolerance",
            ));
        }
    }
    let lows: Vec<&SwingPivot> = pivots.iter().filter(|p| !p.is_high).collect();
    for w in lows.windows(2) {
        let diff_pct = (w[0].price - w[1].price).abs() / w[0].price.max(1e-9);
        if diff_pct <= 0.025 && w[1].index > w[0].index + 2 {
            out.push(make_pattern(
                "Double Bottom",
                "reversal",
                PatternBias::Bullish,
                w[1].confirmed_at_index,
                w[1].ts,
                w[1].price * 0.99,
                0.025,
                "Two confirmed swing lows within 2.5% tolerance",
            ));
        }
    }

    // Forward-only alternating pivot scanner (never mutates prior confirmation history -> zero-repaint)
    let mut alt: Vec<SwingPivot> = Vec::new();
    for piv in pivots {
        let updated = match alt.last_mut() {
            None => {
                alt.push(piv.clone());
                true
            }
            Some(last) if last.is_high != piv.is_high => {
                alt.push(piv.clone());
                true
            }
            Some(last) if piv.is_high && piv.price > last.price => {
                *last = piv.clone();
                true
            }
            Some(last) if !piv.is_high && piv.price < last.price => {
                *last = piv.clone();
                true
            }
            _ => false,
        };
        if updated {
            check_structural_suffix(&alt, piv.confirmed_at_index, piv.ts, bars, &mut out);
        }
    }

    out.sort_by(|a, b| {
        a.detected_at_index
            .cmp(&b.detected_at_index)
            .then_with(|| b.confidence.total_cmp(&a.confidence))
    });
    resolve_conflicting_window_patterns(out)
}

/// Forward-only causal mutual-exclusion filter: within a 15-bar rolling window, opposing-bias
/// patterns in the same structural family (continuations, double extremums, head & shoulders)
/// are mutually exclusive without repainting prefixes.
fn resolve_conflicting_window_patterns(patterns: Vec<DetectedPattern>) -> Vec<DetectedPattern> {
    let mut kept: Vec<DetectedPattern> = Vec::with_capacity(patterns.len());
    let mut last_cont: Option<(usize, PatternBias)> = None;
    let mut last_double: Option<(usize, PatternBias)> = None;
    let mut last_hs: Option<(usize, PatternBias)> = None;
    for pat in patterns {
        let is_directional = pat.bias == PatternBias::Bullish || pat.bias == PatternBias::Bearish;
        if is_directional {
            let slot = if pat.category == "continuation" {
                Some(&mut last_cont)
            } else if pat.name == "Double Top" || pat.name == "Double Bottom" {
                Some(&mut last_double)
            } else if pat.name == "Head and Shoulders" || pat.name == "Inverse Head and Shoulders" {
                Some(&mut last_hs)
            } else {
                None
            };
            if let Some(tracker) = slot {
                if let Some((prev_idx, prev_bias)) = *tracker {
                    if pat.detected_at_index.saturating_sub(prev_idx) <= 15 && pat.bias != prev_bias
                    {
                        continue;
                    }
                }
                *tracker = Some((pat.detected_at_index, pat.bias));
            }
        }
        kept.push(pat);
    }
    kept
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
    #[serde(default)]
    pub provider_id: Option<String>,
    #[serde(default)]
    pub as_of_ts: Option<i64>,
    #[serde(default)]
    pub relative_volume: Option<f64>,
    #[serde(default)]
    pub change_comparable: Option<bool>,
}

pub fn evaluate_screener(instrument_id: &InstrumentId, bars: &[Bar]) -> Option<ScreenerRow> {
    let end = bars.iter().rposition(|bar| bar.is_final)?;
    let last = &bars[end];
    let start = bars[..end]
        .iter()
        .rposition(|bar| !bar.is_final || bar.provider_id != last.provider_id)
        .map_or(0, |index| index + 1);
    let bars = &bars[start..=end];
    let relative_volume = bars
        .len()
        .checked_sub(21)
        .filter(|_| last.volume_kind == VolumeKind::ExchangeVolume)
        .and_then(|start| {
            let prior = &bars[start..bars.len() - 1];
            if prior.iter().any(|bar| bar.volume_kind != last.volume_kind) {
                return None;
            }
            let total = prior
                .iter()
                .map(|bar| bar.volume)
                .sum::<rust_decimal::Decimal>();
            (total > rust_decimal::Decimal::ZERO)
                .then(|| (last.volume * rust_decimal::Decimal::from(20) / total).to_f64())
                .flatten()
        });
    let cs = closes(bars);
    let last_close = *cs.last()?;
    let prev_close = if cs.len() >= 2 {
        cs[cs.len() - 2]
    } else {
        last_close
    };
    let change_comparable = cs.len() >= 2 && prev_close > 0.0;
    let change_pct = if change_comparable {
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
        provider_id: Some(last.provider_id.clone()),
        as_of_ts: Some(last.close_ts),
        relative_volume,
        change_comparable: Some(change_comparable),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, Interval};
    use rust_decimal::Decimal;

    #[test]
    fn screener_reports_relative_exchange_volume_for_closed_bars_from_one_feed() {
        let mut bars = mk_ohlc(&[(100.0, 102.0, 99.0, 101.0); 22]);
        bars[20].volume = Decimal::from(2000);
        bars[21].is_final = false;
        let instrument = bars[0].instrument_id.clone();
        let row = evaluate_screener(&instrument, &bars).unwrap();
        let report = serde_json::to_value(&row).unwrap();
        assert_eq!(report["relative_volume"].as_f64(), Some(2.0));
        assert_eq!(report["as_of_ts"].as_i64(), Some(bars[20].close_ts));

        bars[19].provider_id = "other_feed".into();
        let row = evaluate_screener(&instrument, &bars).unwrap();
        let report = serde_json::to_value(row).unwrap();
        assert!(report["relative_volume"].is_null());
        assert_eq!(report["change_comparable"].as_bool(), Some(false));
    }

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

    fn bars_from_anchors(anchors: &[(usize, f64)]) -> Vec<Bar> {
        let last_idx = anchors.last().unwrap().0 + 3;
        let mut pts = vec![anchors[0].1; last_idx + 1];
        for w in anchors.windows(2) {
            let (i0, v0) = w[0];
            let (i1, v1) = w[1];
            let steps = (i1 - i0).max(1) as f64;
            for k in 0..=(i1 - i0) {
                pts[i0 + k] = v0 + (v1 - v0) * (k as f64 / steps);
            }
        }
        for i in (anchors.last().unwrap().0 + 1)..=last_idx {
            let prev = anchors[anchors.len() - 2].1;
            let last = anchors[anchors.len() - 1].1;
            let step = if last < prev { 1.5 } else { -1.5 };
            pts[i] = pts[i - 1] + step;
        }
        let rows: Vec<(f64, f64, f64, f64)> =
            pts.iter().map(|&p| (p, p + 0.2, p - 0.2, p)).collect();
        mk_ohlc(&rows)
    }

    #[test]
    fn detects_reversals_continuations_harmonics_elliott_and_wolfe_markers() {
        // 1. Head and Shoulders + Wolfe Bearish? Keep dedicated series per pattern for clarity.
        let hs = bars_from_anchors(&[
            (0, 95.0),
            (4, 110.0),
            (8, 100.0),
            (12, 120.0),
            (16, 100.0),
            (20, 110.5),
            (24, 96.0),
        ]);
        let hs_pats = detect_causal_patterns(&hs);
        assert!(hs_pats.iter().any(|p| p.name == "Head and Shoulders"));

        // 2. Inverse Head and Shoulders
        let ihs = bars_from_anchors(&[
            (0, 115.0),
            (4, 100.0),
            (8, 110.0),
            (12, 90.0),
            (16, 110.0),
            (20, 100.2),
            (24, 116.0),
        ]);
        assert!(detect_causal_patterns(&ihs)
            .iter()
            .any(|p| p.name == "Inverse Head and Shoulders"));

        // 3. Ascending Triangle
        let asc = bars_from_anchors(&[
            (0, 98.0),
            (4, 110.0),
            (8, 100.0),
            (12, 110.2),
            (16, 104.0),
            (20, 110.0),
        ]);
        assert!(detect_causal_patterns(&asc)
            .iter()
            .any(|p| p.name == "Ascending Triangle"));

        // 4. Descending Triangle
        let dsc = bars_from_anchors(&[
            (0, 112.0),
            (4, 100.0),
            (8, 110.0),
            (12, 100.1),
            (16, 106.0),
            (20, 100.2),
        ]);
        assert!(detect_causal_patterns(&dsc)
            .iter()
            .any(|p| p.name == "Descending Triangle"));

        // 4b. Bullish & Bearish Pennant
        let bpen =
            bars_from_anchors(&[(0, 90.0), (6, 112.0), (10, 102.0), (14, 109.0), (18, 104.0)]);
        assert!(detect_causal_patterns(&bpen)
            .iter()
            .any(|p| p.name == "Bullish Pennant"));
        let rpen =
            bars_from_anchors(&[(0, 120.0), (6, 98.0), (10, 108.0), (14, 101.0), (18, 106.0)]);
        assert!(detect_causal_patterns(&rpen)
            .iter()
            .any(|p| p.name == "Bearish Pennant"));

        // 4c. Symmetrical Triangle (neutral prior leg within +-3%, converging lower highs + higher lows)
        let sym_tri =
            bars_from_anchors(&[(0, 112.5), (4, 114.0), (8, 96.0), (12, 111.0), (16, 100.0)]);
        assert!(detect_causal_patterns(&sym_tri)
            .iter()
            .any(|p| p.name == "Symmetrical Triangle"));

        // 5. Bullish Gartley (X=100, A=200, B=138.2, C=175, D=121.4 -> AB/XA=0.618, AD/XA=0.786)
        let gartley = bars_from_anchors(&[
            (0, 105.0),
            (4, 100.0),
            (10, 200.0),
            (15, 138.2),
            (20, 175.0),
            (25, 121.4),
        ]);
        let g_pats = detect_causal_patterns(&gartley);
        let g_hit = g_pats
            .iter()
            .find(|p| p.name == "Bullish Gartley")
            .expect("missing Bullish Gartley");
        assert!(!g_hit.pattern_id.is_empty());
        assert!(g_hit.prz_low.unwrap() < g_hit.prz_high.unwrap());
        assert_eq!(g_hit.channel_points.len(), 5);

        // 6. Bullish Bat (X=100, A=200, B=155, C=180, D=111.4 -> AB/XA=0.45, AD/XA=0.886)
        let bat = bars_from_anchors(&[
            (0, 105.0),
            (4, 100.0),
            (10, 200.0),
            (15, 155.0),
            (20, 180.0),
            (25, 111.4),
        ]);
        assert!(detect_causal_patterns(&bat)
            .iter()
            .any(|p| p.name == "Bullish Bat"));

        // 7. Bullish Butterfly (X=100, A=200, B=121.4, C=175, D=73.0 -> AB/XA=0.786, AD/XA=1.27)
        let bfly = bars_from_anchors(&[
            (0, 105.0),
            (4, 100.0),
            (10, 200.0),
            (15, 121.4),
            (20, 175.0),
            (25, 73.0),
        ]);
        assert!(detect_causal_patterns(&bfly)
            .iter()
            .any(|p| p.name == "Bullish Butterfly"));

        // 8. Bullish Crab (X=100, A=200, B=140, C=180, D=38.2 -> AB/XA=0.60, AD/XA=1.618)
        let crab = bars_from_anchors(&[
            (0, 105.0),
            (4, 100.0),
            (10, 200.0),
            (15, 140.0),
            (20, 180.0),
            (25, 38.2),
        ]);
        assert!(detect_causal_patterns(&crab)
            .iter()
            .any(|p| p.name == "Bullish Crab"));

        // 9. Elliott Wave Impulse Bullish (W0=100, W1=120, W2=110, W3=145, W4=130, W5=155)
        let elliott = bars_from_anchors(&[
            (0, 105.0),
            (4, 100.0),
            (8, 120.0),
            (12, 110.0),
            (17, 145.0),
            (21, 130.0),
            (26, 155.0),
        ]);
        assert!(detect_causal_patterns(&elliott)
            .iter()
            .any(|p| p.name == "Elliott Wave Impulse (Bullish)"));

        // 10. Bullish Wolfe Wave (P1=100@4, P2=120@9, P3=95@14, P4=112@19, P5=90@24 -> BUY triangle at idx 24)
        let wolfe_bull = bars_from_anchors(&[
            (0, 110.0),
            (4, 100.0),
            (9, 120.0),
            (14, 95.0),
            (19, 112.0),
            (24, 90.0),
        ]);
        let wb_pats = detect_causal_patterns(&wolfe_bull);
        let wb = wb_pats
            .iter()
            .find(|p| p.name == "Wolfe Wave (Bullish P5)")
            .expect("missing bullish wolfe wave");
        assert_eq!(wb.signal_marker.as_deref(), Some("BUY"));
        assert_eq!(wb.marker_index, Some(24));
        assert_eq!(wb.channel_points.len(), 5);
        assert!(wb.confidence > 0.5);

        // 11. Bearish Wolfe Wave (P1=120@4, P2=100@9, P3=125@14, P4=108@19, P5=130@24 -> SELL triangle at idx 24)
        let wolfe_bear = bars_from_anchors(&[
            (0, 110.0),
            (4, 120.0),
            (9, 100.0),
            (14, 125.0),
            (19, 108.0),
            (24, 130.0),
        ]);
        let ws_pats = detect_causal_patterns(&wolfe_bear);
        let ws = ws_pats
            .iter()
            .find(|p| p.name == "Wolfe Wave (Bearish P5)")
            .expect("missing bearish wolfe wave");
        assert_eq!(ws.signal_marker.as_deref(), Some("SELL"));
        assert_eq!(ws.marker_index, Some(24));

        // 12. Verify zero repainting across every prefix of a rich series
        for t in 1..=elliott.len() {
            let pref = detect_causal_patterns(&elliott[..t]);
            let full = detect_causal_patterns(&elliott);
            let exp: Vec<_> = full
                .iter()
                .filter(|p| p.detected_at_index < t)
                .map(|p| (&p.name, p.detected_at_index))
                .collect();
            let act: Vec<_> = pref
                .iter()
                .map(|p| (&p.name, p.detected_at_index))
                .collect();
            assert_eq!(act, exp, "Repaint detected in rich series at prefix {t}");
        }

        // 13. Mutual exclusion: conflicting directional triangles within 15 bars do not co-exist
        let raw_conflict = vec![
            make_pattern(
                "Ascending Triangle",
                "continuation",
                PatternBias::Bullish,
                30,
                1_700_000_030_000,
                100.0,
                0.85,
                "bull",
            ),
            make_pattern(
                "Descending Triangle",
                "continuation",
                PatternBias::Bearish,
                35,
                1_700_000_035_000,
                105.0,
                0.80,
                "bear",
            ),
        ];
        let resolved = resolve_conflicting_window_patterns(raw_conflict);
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].name, "Ascending Triangle");
    }
}
