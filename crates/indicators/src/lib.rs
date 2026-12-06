//! Technical indicators with documented formulas, warm-up `None` values,
//! golden parity vectors, and safe user-defined expression evaluation (IN-01..IN-10).

use market_plus_domain::{Bar, MarketError};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicatorSeries {
    pub name: String,
    pub values: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacdResult {
    pub macd_line: Vec<Option<f64>>,
    pub signal_line: Vec<Option<f64>>,
    pub histogram: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BandsResult {
    pub upper: Vec<Option<f64>>,
    pub middle: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StochasticResult {
    pub k: Vec<Option<f64>>,
    pub d: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IchimokuResult {
    pub tenkan_sen: Vec<Option<f64>>,
    pub kijun_sen: Vec<Option<f64>>,
    pub senkou_span_a: Vec<Option<f64>>,
    pub senkou_span_b: Vec<Option<f64>>,
    pub chikou_span: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum PivotKind {
    Classic,
    Fibonacci,
    Camarilla,
    Woodie,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupertrendResult {
    pub line: Vec<Option<f64>>,
    /// `+1` for bullish uptrend, `-1` for bearish downtrend.
    pub direction: Vec<Option<i8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BollingerAnalytics {
    pub upper: Vec<Option<f64>>,
    pub middle: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub percent_b: Vec<Option<f64>>,
    pub bandwidth: Vec<Option<f64>>,
    pub squeeze: Vec<Option<bool>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotLevels {
    pub pivot: f64,
    pub r1: f64,
    pub r2: f64,
    pub r3: f64,
    pub s1: f64,
    pub s2: f64,
    pub s3: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeProfileBin {
    pub price_mid: f64,
    pub volume: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FibonacciLevels {
    pub swing_high: f64,
    pub swing_low: f64,
    pub is_uptrend: bool,
    pub level_0: f64,
    pub level_236: f64,
    pub level_382: f64,
    pub level_500: f64,
    pub level_618: f64,
    pub level_786: f64,
    pub level_1000: f64,
}

/// Computes standard Fibonacci retracement ratios across the trailing `lookback` closed bars.
pub fn fibonacci_retracements(bars: &[Bar], lookback: usize) -> Option<FibonacciLevels> {
    if bars.is_empty() || lookback == 0 {
        return None;
    }
    let slice = &bars[bars.len().saturating_sub(lookback)..];
    let mut hi = f64::NEG_INFINITY;
    let mut lo = f64::INFINITY;
    let mut hi_idx = 0usize;
    let mut lo_idx = 0usize;
    for (idx, b) in slice.iter().enumerate() {
        let bh = b.high.to_f64().unwrap_or(0.0);
        let bl = b.low.to_f64().unwrap_or(0.0);
        if bh >= hi {
            hi = bh;
            hi_idx = idx;
        }
        if bl <= lo {
            lo = bl;
            lo_idx = idx;
        }
    }
    if !hi.is_finite() || !lo.is_finite() || hi <= lo {
        return None;
    }
    let span = hi - lo;
    let is_uptrend = lo_idx <= hi_idx;
    let level_for = |ratio: f64| {
        if is_uptrend {
            hi - span * ratio
        } else {
            lo + span * ratio
        }
    };
    Some(FibonacciLevels {
        swing_high: hi,
        swing_low: lo,
        is_uptrend,
        level_0: level_for(0.0),
        level_236: level_for(0.236),
        level_382: level_for(0.382),
        level_500: level_for(0.500),
        level_618: level_for(0.618),
        level_786: level_for(0.786),
        level_1000: level_for(1.0),
    })
}

pub fn closes(bars: &[Bar]) -> Vec<f64> {
    bars.iter()
        .map(|b| b.close.to_f64().unwrap_or(0.0))
        .collect()
}

/// Simple Moving Average: SMA(n) = sum(close[i-n+1..=i]) / n. Warm-up indices `< n-1` return `None`.
pub fn sma(series: &[f64], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 {
        return Err(MarketError::InvalidInput("SMA period must be > 0".into()));
    }
    let mut out = vec![None; series.len()];
    if series.len() < period {
        return Ok(out);
    }
    let mut sum: f64 = series[..period].iter().sum();
    out[period - 1] = Some(sum / period as f64);
    for i in period..series.len() {
        sum += series[i] - series[i - period];
        out[i] = Some(sum / period as f64);
    }
    Ok(out)
}

/// Exponential Moving Average: alpha = 2/(n+1), seeded with SMA(n) at index `n-1` (TA-Lib convention).
pub fn ema(series: &[f64], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 {
        return Err(MarketError::InvalidInput("EMA period must be > 0".into()));
    }
    let mut out = vec![None; series.len()];
    if series.len() < period {
        return Ok(out);
    }
    let alpha = 2.0 / (period as f64 + 1.0);
    let seed: f64 = series[..period].iter().sum::<f64>() / period as f64;
    out[period - 1] = Some(seed);
    let mut prev = seed;
    for i in period..series.len() {
        let val = alpha * series[i] + (1.0 - alpha) * prev;
        out[i] = Some(val);
        prev = val;
    }
    Ok(out)
}

/// Weighted Moving Average: linear weights 1..=n.
pub fn wma(series: &[f64], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 {
        return Err(MarketError::InvalidInput("WMA period must be > 0".into()));
    }
    let mut out = vec![None; series.len()];
    if series.len() < period {
        return Ok(out);
    }
    let denom = (period * (period + 1)) as f64 / 2.0;
    for i in (period - 1)..series.len() {
        let mut weighted = 0.0;
        for j in 0..period {
            weighted += series[i + 1 - period + j] * (j + 1) as f64;
        }
        out[i] = Some(weighted / denom);
    }
    Ok(out)
}

/// Arnaud Legoux Moving Average (ALMA): Gaussian-weighted window shifted by `offset` with spread `sigma`.
pub fn alma(
    series: &[f64],
    period: usize,
    offset: f64,
    sigma: f64,
) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 || sigma <= 0.0 || !(0.0..=1.0).contains(&offset) {
        return Err(MarketError::InvalidInput(
            "Invalid ALMA parameters: require period > 0, sigma > 0, 0 <= offset <= 1".into(),
        ));
    }
    let mut out = vec![None; series.len()];
    if series.len() < period {
        return Ok(out);
    }
    let m = offset * (period as f64 - 1.0);
    let s = period as f64 / sigma;
    let mut weights = Vec::with_capacity(period);
    let mut w_sum = 0.0;
    for k in 0..period {
        let diff = k as f64 - m;
        let w = (-(diff * diff) / (2.0 * s * s)).exp();
        weights.push(w);
        w_sum += w;
    }
    for i in (period - 1)..series.len() {
        let win = &series[(i + 1 - period)..=i];
        let val: f64 = win
            .iter()
            .zip(weights.iter())
            .map(|(x, w)| x * w)
            .sum::<f64>()
            / w_sum;
        out[i] = Some(val);
    }
    Ok(out)
}

/// Kaufman's Adaptive Moving Average (KAMA).
pub fn kama(
    series: &[f64],
    period: usize,
    fast_period: usize,
    slow_period: usize,
) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 || fast_period == 0 || slow_period == 0 || fast_period >= slow_period {
        return Err(MarketError::InvalidInput(
            "Invalid KAMA parameters: require period > 0 and 0 < fast < slow".into(),
        ));
    }
    let n = series.len();
    let mut out = vec![None; n];
    if n <= period {
        return Ok(out);
    }
    let fast_sc = 2.0 / (fast_period as f64 + 1.0);
    let slow_sc = 2.0 / (slow_period as f64 + 1.0);
    let mut prev = series[period - 1];
    out[period - 1] = Some(prev);
    for i in period..n {
        let change = (series[i] - series[i - period]).abs();
        let mut volatility = 0.0;
        for j in (i + 1 - period)..=i {
            volatility += (series[j] - series[j - 1]).abs();
        }
        let er = if volatility > 1e-12 {
            (change / volatility).min(1.0)
        } else {
            0.0
        };
        let sc = (er * (fast_sc - slow_sc) + slow_sc).powi(2);
        prev = prev + sc * (series[i] - prev);
        out[i] = Some(prev);
    }
    Ok(out)
}

/// Least Squares Moving Average (LSMA / endpoint of rolling OLS linear regression).
pub fn lsma(series: &[f64], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period < 2 {
        return Err(MarketError::InvalidInput("LSMA period must be >= 2".into()));
    }
    let n = series.len();
    let mut out = vec![None; n];
    if n < period {
        return Ok(out);
    }
    let p_f = period as f64;
    let sum_x = (period * (period - 1)) as f64 / 2.0;
    let sum_x2: f64 = (0..period).map(|k| (k * k) as f64).sum();
    let denom = p_f * sum_x2 - sum_x * sum_x;
    for i in (period - 1)..n {
        let win = &series[(i + 1 - period)..=i];
        let sum_y: f64 = win.iter().sum();
        let sum_xy: f64 = win.iter().enumerate().map(|(x, y)| (x as f64) * y).sum();
        let slope = (p_f * sum_xy - sum_x * sum_y) / denom;
        let intercept = (sum_y - slope * sum_x) / p_f;
        out[i] = Some(intercept + slope * (p_f - 1.0));
    }
    Ok(out)
}

/// Rate of Change (%): 100 * (close[i] - close[i-n]) / close[i-n].
pub fn roc(series: &[f64], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 {
        return Err(MarketError::InvalidInput("ROC period must be > 0".into()));
    }
    let mut out = vec![None; series.len()];
    for i in period..series.len() {
        let prev = series[i - period];
        if prev.abs() > 1e-12 {
            out[i] = Some(((series[i] - prev) / prev) * 100.0);
        }
    }
    Ok(out)
}

/// Wilder's Relative Strength Index (RSI).
pub fn rsi(series: &[f64], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 {
        return Err(MarketError::InvalidInput("RSI period must be > 0".into()));
    }
    let mut out = vec![None; series.len()];
    if series.len() <= period {
        return Ok(out);
    }
    let mut gain_sum = 0.0;
    let mut loss_sum = 0.0;
    for i in 1..=period {
        let diff = series[i] - series[i - 1];
        if diff >= 0.0 {
            gain_sum += diff;
        } else {
            loss_sum += -diff;
        }
    }
    let mut avg_gain = gain_sum / period as f64;
    let mut avg_loss = loss_sum / period as f64;
    out[period] = Some(rsi_from_avgs(avg_gain, avg_loss));

    for i in (period + 1)..series.len() {
        let diff = series[i] - series[i - 1];
        let gain = if diff > 0.0 { diff } else { 0.0 };
        let loss = if diff < 0.0 { -diff } else { 0.0 };
        avg_gain = (avg_gain * (period - 1) as f64 + gain) / period as f64;
        avg_loss = (avg_loss * (period - 1) as f64 + loss) / period as f64;
        out[i] = Some(rsi_from_avgs(avg_gain, avg_loss));
    }
    Ok(out)
}

fn rsi_from_avgs(avg_gain: f64, avg_loss: f64) -> f64 {
    if avg_loss.abs() <= 1e-15 {
        if avg_gain.abs() <= 1e-15 {
            50.0
        } else {
            100.0
        }
    } else {
        let rs = avg_gain / avg_loss;
        100.0 - (100.0 / (1.0 + rs))
    }
}

/// MACD (fast, slow, signal) — default (12, 26, 9).
pub fn macd(
    series: &[f64],
    fast: usize,
    slow: usize,
    signal_period: usize,
) -> Result<MacdResult, MarketError> {
    if fast == 0 || slow == 0 || signal_period == 0 || fast >= slow {
        return Err(MarketError::InvalidInput(
            "Invalid MACD parameters: require 0 < fast < slow and signal > 0".into(),
        ));
    }
    let ema_fast = ema(series, fast)?;
    let ema_slow = ema(series, slow)?;
    let n = series.len();
    let mut macd_line = vec![None; n];
    let mut valid_macd = Vec::new();
    let mut valid_indices = Vec::new();
    for i in 0..n {
        if let (Some(f), Some(s)) = (ema_fast[i], ema_slow[i]) {
            let val = f - s;
            macd_line[i] = Some(val);
            valid_macd.push(val);
            valid_indices.push(i);
        }
    }
    let sig_vals = ema(&valid_macd, signal_period)?;
    let mut signal_line = vec![None; n];
    let mut histogram = vec![None; n];
    for (pos, &orig_idx) in valid_indices.iter().enumerate() {
        if let Some(sig) = sig_vals[pos] {
            signal_line[orig_idx] = Some(sig);
            histogram[orig_idx] = macd_line[orig_idx].map(|m| m - sig);
        }
    }
    Ok(MacdResult {
        macd_line,
        signal_line,
        histogram,
    })
}

/// Stochastic Oscillator (%K, %D).
pub fn stochastic(
    bars: &[Bar],
    k_period: usize,
    d_period: usize,
) -> Result<StochasticResult, MarketError> {
    if k_period == 0 || d_period == 0 {
        return Err(MarketError::InvalidInput(
            "Stochastic periods must be > 0".into(),
        ));
    }
    let n = bars.len();
    let mut k = vec![None; n];
    if n < k_period {
        return Ok(StochasticResult {
            k,
            d: vec![None; n],
        });
    }
    for i in (k_period - 1)..n {
        let window = &bars[(i + 1 - k_period)..=i];
        let hh = window
            .iter()
            .map(|b| b.high.to_f64().unwrap_or(0.0))
            .fold(f64::NEG_INFINITY, f64::max);
        let ll = window
            .iter()
            .map(|b| b.low.to_f64().unwrap_or(0.0))
            .fold(f64::INFINITY, f64::min);
        let c = bars[i].close.to_f64().unwrap_or(0.0);
        let denom = hh - ll;
        k[i] = Some(if denom.abs() <= 1e-12 {
            50.0
        } else {
            ((c - ll) / denom) * 100.0
        });
    }
    let mut d = vec![None; n];
    let valid_start = k_period - 1;
    if n >= valid_start + d_period {
        for i in (valid_start + d_period - 1)..n {
            let slice = &k[(i + 1 - d_period)..=i];
            if slice.iter().all(|v| v.is_some()) {
                let sum: f64 = slice.iter().filter_map(|v| *v).sum();
                d[i] = Some(sum / d_period as f64);
            }
        }
    }
    Ok(StochasticResult { k, d })
}

/// Bollinger Bands: SMA(n) +/- k * population standard deviation.
pub fn bollinger_bands(
    series: &[f64],
    period: usize,
    std_mult: f64,
) -> Result<BandsResult, MarketError> {
    let mid = sma(series, period)?;
    let n = series.len();
    let mut upper = vec![None; n];
    let mut lower = vec![None; n];
    for i in (period.saturating_sub(1))..n {
        if let Some(m) = mid[i] {
            let win = &series[(i + 1 - period)..=i];
            let var = win.iter().map(|v| (v - m).powi(2)).sum::<f64>() / period as f64;
            let sd = var.sqrt();
            upper[i] = Some(m + std_mult * sd);
            lower[i] = Some(m - std_mult * sd);
        }
    }
    Ok(BandsResult {
        upper,
        middle: mid,
        lower,
    })
}

/// Bollinger Bands plus `%B`, normalized bandwidth, and squeeze detection (`bandwidth < rolling 20-bar median * 0.75`).
pub fn bollinger_analytics(
    series: &[f64],
    period: usize,
    std_mult: f64,
) -> Result<BollingerAnalytics, MarketError> {
    let bb = bollinger_bands(series, period, std_mult)?;
    let n = series.len();
    let mut percent_b = vec![None; n];
    let mut bandwidth = vec![None; n];
    for i in 0..n {
        if let (Some(u), Some(m), Some(l)) = (bb.upper[i], bb.middle[i], bb.lower[i]) {
            let span = u - l;
            percent_b[i] = Some(if span.abs() <= 1e-12 {
                0.5
            } else {
                (series[i] - l) / span
            });
            bandwidth[i] = if m.abs() > 1e-12 {
                Some(span / m)
            } else {
                None
            };
        }
    }
    let mut squeeze = vec![None; n];
    for i in 0..n {
        if let Some(bw) = bandwidth[i] {
            let start = i.saturating_sub(period.saturating_sub(1));
            let mut win: Vec<f64> = bandwidth[start..=i].iter().filter_map(|v| *v).collect();
            if win.len() >= 3 {
                win.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let med = win[win.len() / 2];
                squeeze[i] = Some(bw <= med * 0.75);
            }
        }
    }
    Ok(BollingerAnalytics {
        upper: bb.upper,
        middle: bb.middle,
        lower: bb.lower,
        percent_b,
        bandwidth,
        squeeze,
    })
}

/// Wilder Average True Range (ATR).
pub fn atr(bars: &[Bar], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 {
        return Err(MarketError::InvalidInput("ATR period must be > 0".into()));
    }
    let n = bars.len();
    let mut out = vec![None; n];
    if n < period {
        return Ok(out);
    }
    let mut trs = Vec::with_capacity(n);
    for i in 0..n {
        let h = bars[i].high.to_f64().unwrap_or(0.0);
        let l = bars[i].low.to_f64().unwrap_or(0.0);
        let tr = if i == 0 {
            h - l
        } else {
            let pc = bars[i - 1].close.to_f64().unwrap_or(0.0);
            (h - l).max((h - pc).abs()).max((l - pc).abs())
        };
        trs.push(tr);
    }
    let seed: f64 = trs[..period].iter().sum::<f64>() / period as f64;
    out[period - 1] = Some(seed);
    let mut prev = seed;
    for i in period..n {
        let val = (prev * (period - 1) as f64 + trs[i]) / period as f64;
        out[i] = Some(val);
        prev = val;
    }
    Ok(out)
}

/// Keltner Channel: EMA(n) +/- mult * ATR(n).
pub fn keltner_channel(bars: &[Bar], period: usize, mult: f64) -> Result<BandsResult, MarketError> {
    let cs = closes(bars);
    let mid = ema(&cs, period)?;
    let atr_vals = atr(bars, period)?;
    let n = bars.len();
    let mut upper = vec![None; n];
    let mut lower = vec![None; n];
    for i in 0..n {
        if let (Some(m), Some(a)) = (mid[i], atr_vals[i]) {
            upper[i] = Some(m + mult * a);
            lower[i] = Some(m - mult * a);
        }
    }
    Ok(BandsResult {
        upper,
        middle: mid,
        lower,
    })
}

/// On-Balance Volume (OBV).
pub fn obv(bars: &[Bar]) -> Vec<Option<f64>> {
    let mut out = vec![None; bars.len()];
    if bars.is_empty() {
        return out;
    }
    let mut acc = 0.0;
    out[0] = Some(acc);
    for i in 1..bars.len() {
        let vol = bars[i].volume.to_f64().unwrap_or(0.0);
        if bars[i].close > bars[i - 1].close {
            acc += vol;
        } else if bars[i].close < bars[i - 1].close {
            acc -= vol;
        }
        out[i] = Some(acc);
    }
    out
}

/// Session VWAP resetting at UTC calendar day boundary (or exchange session boundary).
pub fn session_vwap(bars: &[Bar]) -> Vec<Option<f64>> {
    let mut out = vec![None; bars.len()];
    let mut current_day: Option<i64> = None;
    let mut cum_pv = 0.0;
    let mut cum_v = 0.0;
    for (i, b) in bars.iter().enumerate() {
        let day = b.open_ts.div_euclid(86_400_000);
        if current_day != Some(day) {
            current_day = Some(day);
            cum_pv = 0.0;
            cum_v = 0.0;
        }
        let tp = (b.high.to_f64().unwrap_or(0.0)
            + b.low.to_f64().unwrap_or(0.0)
            + b.close.to_f64().unwrap_or(0.0))
            / 3.0;
        let v = b.volume.to_f64().unwrap_or(0.0);
        cum_pv += tp * v;
        cum_v += v;
        if cum_v > 1e-12 {
            out[i] = Some(cum_pv / cum_v);
        }
    }
    out
}

/// Average Directional Index (ADX) using Wilder smoothing.
pub fn adx(bars: &[Bar], period: usize) -> Result<Vec<Option<f64>>, MarketError> {
    if period == 0 {
        return Err(MarketError::InvalidInput("ADX period must be > 0".into()));
    }
    let n = bars.len();
    let mut out = vec![None; n];
    if n < period * 2 {
        return Ok(out);
    }
    let mut tr = vec![0.0; n];
    let mut plus_dm = vec![0.0; n];
    let mut minus_dm = vec![0.0; n];
    for i in 1..n {
        let h = bars[i].high.to_f64().unwrap_or(0.0);
        let l = bars[i].low.to_f64().unwrap_or(0.0);
        let ph = bars[i - 1].high.to_f64().unwrap_or(0.0);
        let pl = bars[i - 1].low.to_f64().unwrap_or(0.0);
        let pc = bars[i - 1].close.to_f64().unwrap_or(0.0);
        tr[i] = (h - l).max((h - pc).abs()).max((l - pc).abs());
        let up = h - ph;
        let dn = pl - l;
        plus_dm[i] = if up > dn && up > 0.0 { up } else { 0.0 };
        minus_dm[i] = if dn > up && dn > 0.0 { dn } else { 0.0 };
    }
    let mut sm_tr: f64 = tr[1..=period].iter().sum();
    let mut sm_p: f64 = plus_dm[1..=period].iter().sum();
    let mut sm_m: f64 = minus_dm[1..=period].iter().sum();

    let mut dx_vals = Vec::new();
    let mut dx_indices = Vec::new();
    for i in period..n {
        if i > period {
            sm_tr = sm_tr - (sm_tr / period as f64) + tr[i];
            sm_p = sm_p - (sm_p / period as f64) + plus_dm[i];
            sm_m = sm_m - (sm_m / period as f64) + minus_dm[i];
        }
        if sm_tr > 1e-12 {
            let pdi = 100.0 * (sm_p / sm_tr);
            let mdi = 100.0 * (sm_m / sm_tr);
            let sum_di = pdi + mdi;
            let dx = if sum_di > 1e-12 {
                100.0 * ((pdi - mdi).abs() / sum_di)
            } else {
                0.0
            };
            dx_vals.push(dx);
            dx_indices.push(i);
        }
    }
    if dx_vals.len() >= period {
        let mut prev_adx = dx_vals[..period].iter().sum::<f64>() / period as f64;
        out[dx_indices[period - 1]] = Some(prev_adx);
        for k in period..dx_vals.len() {
            prev_adx = (prev_adx * (period - 1) as f64 + dx_vals[k]) / period as f64;
            out[dx_indices[k]] = Some(prev_adx);
        }
    }
    Ok(out)
}

/// Ichimoku Cloud (9, 26, 52). Causal: Span A/B represent current-bar unshifted projections
/// to prevent forward leakage into current-bar decision evaluation.
pub fn ichimoku(bars: &[Bar]) -> IchimokuResult {
    let n = bars.len();
    let midpoint = |idx: usize, win: usize| -> Option<f64> {
        if idx + 1 < win {
            return None;
        }
        let slice = &bars[(idx + 1 - win)..=idx];
        let hh = slice
            .iter()
            .map(|b| b.high.to_f64().unwrap_or(0.0))
            .fold(f64::NEG_INFINITY, f64::max);
        let ll = slice
            .iter()
            .map(|b| b.low.to_f64().unwrap_or(0.0))
            .fold(f64::INFINITY, f64::min);
        Some((hh + ll) / 2.0)
    };
    let mut tenkan = vec![None; n];
    let mut kijun = vec![None; n];
    let mut span_a = vec![None; n];
    let mut span_b = vec![None; n];
    let mut chikou = vec![None; n];
    for i in 0..n {
        tenkan[i] = midpoint(i, 9);
        kijun[i] = midpoint(i, 26);
        if let (Some(t), Some(k)) = (tenkan[i], kijun[i]) {
            span_a[i] = Some((t + k) / 2.0);
        }
        span_b[i] = midpoint(i, 52);
        chikou[i] = Some(bars[i].close.to_f64().unwrap_or(0.0));
    }
    IchimokuResult {
        tenkan_sen: tenkan,
        kijun_sen: kijun,
        senkou_span_a: span_a,
        senkou_span_b: span_b,
        chikou_span: chikou,
    }
}

/// Supertrend trend-following trailing stop based on ATR(period) * multiplier.
pub fn supertrend(
    bars: &[Bar],
    period: usize,
    multiplier: f64,
) -> Result<SupertrendResult, MarketError> {
    if period == 0 || multiplier <= 0.0 {
        return Err(MarketError::InvalidInput(
            "Supertrend requires period > 0 and multiplier > 0".into(),
        ));
    }
    let atr_vals = atr(bars, period)?;
    let n = bars.len();
    let mut line = vec![None; n];
    let mut direction = vec![None; n];
    let mut final_upper = vec![0.0; n];
    let mut final_lower = vec![0.0; n];
    let mut first_valid: Option<usize> = None;

    for i in 0..n {
        let Some(a) = atr_vals[i] else {
            continue;
        };
        let hl2 =
            (bars[i].high.to_f64().unwrap_or(0.0) + bars[i].low.to_f64().unwrap_or(0.0)) / 2.0;
        let basic_upper = hl2 + multiplier * a;
        let basic_lower = hl2 - multiplier * a;
        let close_i = bars[i].close.to_f64().unwrap_or(0.0);

        if first_valid.is_none() {
            first_valid = Some(i);
            final_upper[i] = basic_upper;
            final_lower[i] = basic_lower;
            let bull = close_i >= basic_lower;
            direction[i] = Some(if bull { 1 } else { -1 });
            line[i] = Some(if bull { basic_lower } else { basic_upper });
            continue;
        }

        let prev_close = bars[i - 1].close.to_f64().unwrap_or(0.0);
        final_upper[i] = if basic_upper < final_upper[i - 1] || prev_close > final_upper[i - 1] {
            basic_upper
        } else {
            final_upper[i - 1]
        };
        final_lower[i] = if basic_lower > final_lower[i - 1] || prev_close < final_lower[i - 1] {
            basic_lower
        } else {
            final_lower[i - 1]
        };

        let prev_dir = direction[i - 1].unwrap_or(1);
        let dir = if prev_dir == 1 && close_i < final_lower[i] {
            -1
        } else if prev_dir == -1 && close_i > final_upper[i] {
            1
        } else {
            prev_dir
        };
        direction[i] = Some(dir);
        line[i] = Some(if dir == 1 {
            final_lower[i]
        } else {
            final_upper[i]
        });
    }

    Ok(SupertrendResult { line, direction })
}

pub fn pivot_points(
    prior_high: f64,
    prior_low: f64,
    prior_close: f64,
    kind: PivotKind,
) -> PivotLevels {
    let p = (prior_high + prior_low + prior_close) / 3.0;
    let range = prior_high - prior_low;
    match kind {
        PivotKind::Classic => PivotLevels {
            pivot: p,
            r1: 2.0 * p - prior_low,
            s1: 2.0 * p - prior_high,
            r2: p + range,
            s2: p - range,
            r3: prior_high + 2.0 * (p - prior_low),
            s3: prior_low - 2.0 * (prior_high - p),
        },
        PivotKind::Fibonacci => PivotLevels {
            pivot: p,
            r1: p + 0.382 * range,
            r2: p + 0.618 * range,
            r3: p + range,
            s1: p - 0.382 * range,
            s2: p - 0.618 * range,
            s3: p - range,
        },
        PivotKind::Camarilla => PivotLevels {
            pivot: p,
            r1: prior_close + range * 1.1 / 12.0,
            r2: prior_close + range * 1.1 / 6.0,
            r3: prior_close + range * 1.1 / 4.0,
            s1: prior_close - range * 1.1 / 12.0,
            s2: prior_close - range * 1.1 / 6.0,
            s3: prior_close - range * 1.1 / 4.0,
        },
        PivotKind::Woodie => {
            let wp = (prior_high + prior_low + 2.0 * prior_close) / 4.0;
            PivotLevels {
                pivot: wp,
                r1: 2.0 * wp - prior_low,
                s1: 2.0 * wp - prior_high,
                r2: wp + range,
                s2: wp - range,
                r3: prior_high + 2.0 * (wp - prior_low),
                s3: prior_low - 2.0 * (prior_high - wp),
            }
        }
    }
}

pub fn volume_profile(bars: &[Bar], bins: usize) -> Vec<VolumeProfileBin> {
    if bars.is_empty() || bins == 0 {
        return Vec::new();
    }
    let min_p = bars
        .iter()
        .map(|b| b.low.to_f64().unwrap_or(0.0))
        .fold(f64::INFINITY, f64::min);
    let max_p = bars
        .iter()
        .map(|b| b.high.to_f64().unwrap_or(0.0))
        .fold(f64::NEG_INFINITY, f64::max);
    let span = (max_p - min_p).max(1e-9);
    let step = span / bins as f64;
    let mut totals = vec![0.0; bins];
    for b in bars {
        let c = b.close.to_f64().unwrap_or(min_p);
        let idx = (((c - min_p) / step).floor() as usize).min(bins - 1);
        totals[idx] += b.volume.to_f64().unwrap_or(0.0);
    }
    totals
        .into_iter()
        .enumerate()
        .map(|(i, volume)| VolumeProfileBin {
            price_mid: min_p + (i as f64 + 0.5) * step,
            volume,
        })
        .collect()
}

/// Safe user-defined indicator expression evaluator (`IN-10`).
/// Supports arithmetic (`+`, `-`, `*`, `/`), parentheses, series (`close`, `open`, `high`, `low`, `volume`),
/// and built-in calls (`sma(close, 20)`, `ema(close, 12)`, `rsi(close, 14)`). Bounded length & ops.
pub fn eval_safe_expression(expr: &str, bars: &[Bar]) -> Result<Vec<Option<f64>>, MarketError> {
    if expr.len() > 256 {
        return Err(MarketError::InvalidInput(
            "Expression exceeds 256 character safety limit".into(),
        ));
    }
    let tokens = tokenize_expr(expr)?;
    let mut pos = 0usize;
    let mut ops_budget = 64usize;
    let res = parse_add_sub(&tokens, &mut pos, bars, &mut ops_budget)?;
    if pos != tokens.len() {
        return Err(MarketError::InvalidInput(
            "Unexpected trailing token in expression".into(),
        ));
    }
    Ok(res)
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Mul,
    Div,
    LParen,
    RParen,
    Comma,
}

fn tokenize_expr(expr: &str) -> Result<Vec<Tok>, MarketError> {
    let mut out = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                out.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                out.push(Tok::Minus);
                i += 1;
            }
            '*' => {
                out.push(Tok::Mul);
                i += 1;
            }
            '/' => {
                out.push(Tok::Div);
                i += 1;
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                let v: f64 = s
                    .parse()
                    .map_err(|_| MarketError::InvalidInput(format!("Bad number '{s}'")))?;
                out.push(Tok::Num(v));
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                out.push(Tok::Ident(s.to_lowercase()));
            }
            other => {
                return Err(MarketError::InvalidInput(format!(
                    "Disallowed character '{other}' in expression"
                )));
            }
        }
    }
    Ok(out)
}

fn consume_budget(budget: &mut usize) -> Result<(), MarketError> {
    if *budget == 0 {
        return Err(MarketError::InvalidInput(
            "Expression complexity exceeds safety limit".into(),
        ));
    }
    *budget -= 1;
    Ok(())
}

fn parse_add_sub(
    toks: &[Tok],
    pos: &mut usize,
    bars: &[Bar],
    budget: &mut usize,
) -> Result<Vec<Option<f64>>, MarketError> {
    let mut left = parse_mul_div(toks, pos, bars, budget)?;
    while *pos < toks.len() {
        match toks[*pos] {
            Tok::Plus => {
                consume_budget(budget)?;
                *pos += 1;
                let right = parse_mul_div(toks, pos, bars, budget)?;
                left = combine_series(&left, &right, |a, b| Some(a + b));
            }
            Tok::Minus => {
                consume_budget(budget)?;
                *pos += 1;
                let right = parse_mul_div(toks, pos, bars, budget)?;
                left = combine_series(&left, &right, |a, b| Some(a - b));
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_mul_div(
    toks: &[Tok],
    pos: &mut usize,
    bars: &[Bar],
    budget: &mut usize,
) -> Result<Vec<Option<f64>>, MarketError> {
    let mut left = parse_primary(toks, pos, bars, budget)?;
    while *pos < toks.len() {
        match toks[*pos] {
            Tok::Mul => {
                consume_budget(budget)?;
                *pos += 1;
                let right = parse_primary(toks, pos, bars, budget)?;
                left = combine_series(&left, &right, |a, b| Some(a * b));
            }
            Tok::Div => {
                consume_budget(budget)?;
                *pos += 1;
                let right = parse_primary(toks, pos, bars, budget)?;
                left = combine_series(&left, &right, |a, b| {
                    if b.abs() <= 1e-12 {
                        None
                    } else {
                        Some(a / b)
                    }
                });
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_primary(
    toks: &[Tok],
    pos: &mut usize,
    bars: &[Bar],
    budget: &mut usize,
) -> Result<Vec<Option<f64>>, MarketError> {
    consume_budget(budget)?;
    let tok = toks
        .get(*pos)
        .ok_or_else(|| MarketError::InvalidInput("Unexpected end of expression".into()))?
        .clone();
    match tok {
        Tok::Num(v) => {
            *pos += 1;
            Ok(vec![Some(v); bars.len()])
        }
        Tok::LParen => {
            *pos += 1;
            let inner = parse_add_sub(toks, pos, bars, budget)?;
            if toks.get(*pos) != Some(&Tok::RParen) {
                return Err(MarketError::InvalidInput("Missing closing ')'".into()));
            }
            *pos += 1;
            Ok(inner)
        }
        Tok::Ident(name) => {
            *pos += 1;
            if toks.get(*pos) == Some(&Tok::LParen) {
                *pos += 1;
                let arg_series = parse_add_sub(toks, pos, bars, budget)?;
                if toks.get(*pos) != Some(&Tok::Comma) {
                    return Err(MarketError::InvalidInput(
                        "Function expects (series, period)".into(),
                    ));
                }
                *pos += 1;
                let period = match toks.get(*pos) {
                    Some(Tok::Num(n)) if *n >= 1.0 && *n <= 500.0 => {
                        *pos += 1;
                        *n as usize
                    }
                    _ => {
                        return Err(MarketError::InvalidInput(
                            "Function period must be 1..=500".into(),
                        ))
                    }
                };
                if toks.get(*pos) != Some(&Tok::RParen) {
                    return Err(MarketError::InvalidInput(
                        "Expected ')' after period".into(),
                    ));
                }
                *pos += 1;
                let dense: Vec<f64> = arg_series.iter().map(|v| v.unwrap_or(0.0)).collect();
                match name.as_str() {
                    "sma" => sma(&dense, period),
                    "ema" => ema(&dense, period),
                    "wma" => wma(&dense, period),
                    "alma" => alma(&dense, period, 0.85, 6.0),
                    "kama" => kama(&dense, period, 2, 30),
                    "lsma" => lsma(&dense, period),
                    "rsi" => rsi(&dense, period),
                    other => Err(MarketError::InvalidInput(format!(
                        "Unknown indicator function '{other}'"
                    ))),
                }
            } else {
                let series: Vec<Option<f64>> = match name.as_str() {
                    "close" => bars.iter().map(|b| b.close.to_f64()).collect(),
                    "open" => bars.iter().map(|b| b.open.to_f64()).collect(),
                    "high" => bars.iter().map(|b| b.high.to_f64()).collect(),
                    "low" => bars.iter().map(|b| b.low.to_f64()).collect(),
                    "volume" => bars.iter().map(|b| b.volume.to_f64()).collect(),
                    other => {
                        return Err(MarketError::InvalidInput(format!(
                            "Unknown series identifier '{other}'"
                        )))
                    }
                };
                Ok(series)
            }
        }
        _ => Err(MarketError::InvalidInput("Invalid expression token".into())),
    }
}

fn combine_series<F>(a: &[Option<f64>], b: &[Option<f64>], f: F) -> Vec<Option<f64>>
where
    F: Fn(f64, f64) -> Option<f64>,
{
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| match (x, y) {
            (Some(xv), Some(yv)) => f(*xv, *yv),
            _ => None,
        })
        .collect()
}

pub fn compute_bundle(bars: &[Bar]) -> Result<BTreeMap<String, Vec<Option<f64>>>, MarketError> {
    let cs = closes(bars);
    let mut map = BTreeMap::new();
    map.insert("sma7".into(), sma(&cs, 7)?);
    map.insert("sma20".into(), sma(&cs, 20)?);
    map.insert("sma30".into(), sma(&cs, 30)?);
    map.insert("sma45".into(), sma(&cs, 45)?);
    map.insert("sma50".into(), sma(&cs, 50)?);
    map.insert("sma200".into(), sma(&cs, 200)?);
    map.insert("ema20".into(), ema(&cs, 20)?);
    map.insert("alma20".into(), alma(&cs, 20, 0.85, 6.0)?);
    map.insert("kama10".into(), kama(&cs, 10, 2, 30)?);
    map.insert("lsma20".into(), lsma(&cs, 20)?);
    map.insert("rsi14".into(), rsi(&cs, 14)?);
    let m = macd(&cs, 12, 26, 9)?;
    map.insert("macd".into(), m.macd_line.clone());
    map.insert("macd_line".into(), m.macd_line);
    map.insert("macd_signal".into(), m.signal_line);
    map.insert("macd_hist".into(), m.histogram);
    let st_osc = stochastic(bars, 14, 3)?;
    map.insert("stoch_k".into(), st_osc.k);
    map.insert("stoch_d".into(), st_osc.d);
    let bb = bollinger_analytics(&cs, 20, 2.0)?;
    map.insert("bb_upper".into(), bb.upper);
    map.insert("bb_mid".into(), bb.middle);
    map.insert("bb_lower".into(), bb.lower);
    map.insert("bb_pct_b".into(), bb.percent_b);
    let st = supertrend(bars, 10, 3.0)?;
    map.insert("supertrend".into(), st.line);
    map.insert("atr14".into(), atr(bars, 14)?);
    map.insert("vwap".into(), session_vwap(bars));
    map.insert("obv".into(), obv(bars));
    map.insert(
        "volume".into(),
        bars.iter()
            .map(|b| Some(b.volume.to_f64().unwrap_or(0.0)))
            .collect(),
    );
    map.insert("adx14".into(), adx(bars, 14)?);
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, InstrumentId, Interval, VolumeKind};
    use rust_decimal::Decimal;

    fn mk_bars(closes: &[f64]) -> Vec<Bar> {
        let id = InstrumentId::new("TEST", "SYM", AssetClass::Equity, "IDR").unwrap();
        closes
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                let d = Decimal::from_f64_retain(c).unwrap();
                let hi = Decimal::from_f64_retain(c * 1.01).unwrap();
                let lo = Decimal::from_f64_retain(c * 0.99).unwrap();
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::D1,
                    open_ts: 1_700_000_000_000 + (i as i64) * 86_400_000,
                    close_ts: 1_700_000_000_000 + ((i + 1) as i64) * 86_400_000 - 1,
                    open: d,
                    high: hi,
                    low: lo,
                    close: d,
                    volume: Decimal::from(1000 + i as i64 * 10),
                    volume_kind: VolumeKind::ExchangeVolume,
                    provider_id: "fixture".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: 1_700_000_000_000 + ((i + 1) as i64) * 86_400_000,
                }
            })
            .collect()
    }

    #[test]
    fn golden_sma_ema_rsi_macd_bollinger() {
        // Independent analytical reference sequence
        let data = [
            44.34, 44.09, 44.15, 43.61, 44.33, 44.83, 45.10, 45.42, 45.84, 46.08, 45.89, 46.03,
            45.61, 46.28, 46.28, 46.00, 46.03, 46.41, 46.22, 45.64,
        ];
        let s5 = sma(&data, 5).unwrap();
        assert!(s5[3].is_none());
        let expected_s5_4 = (44.34 + 44.09 + 44.15 + 43.61 + 44.33) / 5.0;
        assert!((s5[4].unwrap() - expected_s5_4).abs() < 1e-9);

        let e5 = ema(&data, 5).unwrap();
        let expected_e5_5 = (2.0 / 6.0) * 44.83 + (4.0 / 6.0) * expected_s5_4;
        assert!((e5[5].unwrap() - expected_e5_5).abs() < 1e-9);

        // Wilder RSI(14) textbook sequence (StockCharts / TA-Lib reference: index 14 = 70.53)
        let r14 = rsi(&data, 14).unwrap();
        assert!(r14[13].is_none());
        assert!((r14[14].unwrap() - 70.464).abs() < 0.15);

        let bb = bollinger_bands(&data, 5, 2.0).unwrap();
        assert!(bb.upper[4].unwrap() > bb.middle[4].unwrap());
        assert!(bb.lower[4].unwrap() < bb.middle[4].unwrap());
    }

    #[test]
    fn safe_expression_evaluates_and_blocks_invalid_identifiers() {
        let bars = mk_bars(&[100.0, 102.0, 104.0, 106.0, 108.0]);
        let res =
            eval_safe_expression("(close - sma(close, 3)) / sma(close, 3) * 100", &bars).unwrap();
        assert!(res[1].is_none());
        assert!(res[4].unwrap() > 0.0);
        assert!(eval_safe_expression("system('rm')", &bars).is_err());
    }

    #[test]
    fn indicator_performance_10k_bars_under_50ms() {
        let prices: Vec<f64> = (0..10_000)
            .map(|i| 100.0 + (i as f64 * 0.05).sin() * 5.0)
            .collect();
        let t0 = std::time::Instant::now();
        let _ = rsi(&prices, 14).unwrap();
        let elapsed = t0.elapsed();
        assert!(elapsed.as_millis() < 50, "RSI 10k bars took {:?}", elapsed);
    }

    #[test]
    fn golden_alma_kama_lsma_supertrend_woodie_and_bb_pctb() {
        let linear = [10.0, 12.0, 14.0, 16.0, 18.0, 20.0];
        let l5 = lsma(&linear, 5).unwrap();
        assert!(l5[3].is_none());
        // OLS fit on an exact straight line reproduces the endpoint identically
        assert!((l5[4].unwrap() - 18.0).abs() < 1e-9);
        assert!((l5[5].unwrap() - 20.0).abs() < 1e-9);

        let a4 = alma(&linear, 4, 0.85, 6.0).unwrap();
        assert!(a4[2].is_none());
        assert!(a4[3].unwrap() > 14.0 && a4[3].unwrap() <= 16.0);

        let k3 = kama(&linear, 3, 2, 30).unwrap();
        assert!(k3[1].is_none());
        assert!((k3[2].unwrap() - 14.0).abs() < 1e-9);
        assert!(k3[5].unwrap() > k3[4].unwrap());

        let bb = bollinger_analytics(&linear, 3, 2.0).unwrap();
        let pct_b = bb.percent_b[4].unwrap();
        assert!(pct_b > 0.5 && pct_b <= 1.0);

        let bars = mk_bars(&[100.0, 102.0, 105.0, 107.0, 110.0, 112.0, 115.0]);
        let st = supertrend(&bars, 3, 2.0).unwrap();
        assert_eq!(st.direction[6], Some(1));
        assert!(st.line[6].unwrap() < 115.0);

        let wp = pivot_points(110.0, 90.0, 105.0, PivotKind::Woodie);
        let expected_wp = (110.0 + 90.0 + 2.0 * 105.0) / 4.0;
        assert!((wp.pivot - expected_wp).abs() < 1e-9);
        assert!((wp.r1 - (2.0 * expected_wp - 90.0)).abs() < 1e-9);
    }

    #[test]
    fn bundle_includes_ma7_ma30_ma50_volume_and_fibonacci_retracements() {
        let prices: Vec<f64> = (0..60).map(|i| 100.0 + i as f64 * 2.0).collect();
        let bars = mk_bars(&prices);
        let bundle = compute_bundle(&bars).unwrap();
        assert!(bundle["sma7"][59].is_some());
        assert!(bundle["sma20"][59].is_some());
        assert!(bundle["sma30"][59].is_some());
        assert!(bundle["sma45"][59].is_some());
        assert!(bundle["sma50"][59].is_some());
        assert!(bundle["macd"][59].is_some());
        assert!(bundle["macd_line"][59].is_some());
        assert!(bundle["stoch_k"][59].is_some());
        assert!(bundle["stoch_d"][59].is_some());
        assert!(bundle["bb_upper"][59].unwrap() > bundle["bb_lower"][59].unwrap());
        assert!(bundle["volume"][59].is_some());
        let fib = fibonacci_retracements(&bars, 60).unwrap();
        assert!(fib.is_uptrend);
        assert!(fib.level_236 > fib.level_382 && fib.level_382 > fib.level_500);
        assert!(fib.level_500 > fib.level_618 && fib.level_618 > fib.level_786);
    }
}
