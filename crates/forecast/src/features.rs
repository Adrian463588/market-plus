//! Strictly causal feature pipeline (`<= 30` lagged features) and forward log-return labels.

use market_plus_domain::{Bar, MarketError};
use market_plus_indicators::{atr, closes, rsi, sma};
use rust_decimal::prelude::ToPrimitive;

pub const FEATURE_NAMES: [&str; 10] = [
    "ret_1d",
    "ret_5d",
    "ret_10d",
    "ret_20d",
    "rv_5d",
    "rv_20d",
    "ewma_vol",
    "atr_rel",
    "rsi_14_norm",
    "dist_sma20",
];

#[derive(Debug, Clone)]
pub struct FeatureRow {
    pub bar_idx: usize,
    pub open_ts: i64,
    pub spot_price: f64,
    pub features: [f64; 10],
    pub target_log_ret: Option<f64>,
}

/// Computes strictly lagged features using bars `[0..=t]` only.
/// Labels (`target_log_ret`) are populated only when `t + horizon < bars.len()`.
pub fn build_forecast_dataset(
    bars: &[Bar],
    horizon: usize,
) -> Result<Vec<FeatureRow>, MarketError> {
    if horizon == 0 {
        return Err(MarketError::InvalidInput(
            "Forecast horizon must be >= 1".into(),
        ));
    }
    if bars.len() < 40 {
        return Err(MarketError::InvalidInput(
            "Forecast pipeline requires at least 40 closed bars".into(),
        ));
    }
    for pair in bars.windows(2) {
        if pair[0].open_ts >= pair[1].open_ts {
            return Err(MarketError::InvalidInput(
                "Forecast bars must be strictly chronological".into(),
            ));
        }
    }

    let cs = closes(bars);
    let r14 = rsi(&cs, 14)?;
    let s20 = sma(&cs, 20)?;
    let a14 = atr(bars, 14)?;

    // Log returns `r[i] = ln(c[i] / c[i-1])`
    let mut lr = vec![0.0f64; bars.len()];
    for i in 1..bars.len() {
        if cs[i] > 0.0 && cs[i - 1] > 0.0 {
            lr[i] = (cs[i] / cs[i - 1]).ln();
        }
    }

    let mut ewma_var = 0.0002f64;
    let lambda = 0.94f64;
    let mut rows = Vec::with_capacity(bars.len());

    for i in 0..bars.len() {
        if i > 0 {
            ewma_var = lambda * ewma_var + (1.0 - lambda) * lr[i] * lr[i];
        }
        if i < 20 {
            continue;
        }
        let c = cs[i].max(1e-9);
        let ret_1 = (c / cs[i - 1].max(1e-9)).ln();
        let ret_5 = (c / cs[i - 5].max(1e-9)).ln();
        let ret_10 = (c / cs[i - 10].max(1e-9)).ln();
        let ret_20 = (c / cs[i - 20].max(1e-9)).ln();
        let rv_5 = realized_vol(&lr[(i - 4)..=i]);
        let rv_20 = realized_vol(&lr[(i - 19)..=i]);
        let ewma_vol = ewma_var.sqrt();
        let atr_rel = a14[i].unwrap_or(0.0) / c;
        let rsi_norm = (r14[i].unwrap_or(50.0) - 50.0) / 50.0;
        let dist_sma20 = s20[i].map(|m| (c / m.max(1e-9)) - 1.0).unwrap_or(0.0);

        let target_log_ret = if i + horizon < bars.len() {
            let fut = bars[i + horizon].close.to_f64().unwrap_or(c).max(1e-9);
            Some((fut / c).ln())
        } else {
            None
        };

        rows.push(FeatureRow {
            bar_idx: i,
            open_ts: bars[i].open_ts,
            spot_price: c,
            features: [
                ret_1, ret_5, ret_10, ret_20, rv_5, rv_20, ewma_vol, atr_rel, rsi_norm, dist_sma20,
            ],
            target_log_ret,
        });
    }

    Ok(rows)
}

fn realized_vol(rets: &[f64]) -> f64 {
    if rets.is_empty() {
        return 0.0;
    }
    let m = rets.iter().sum::<f64>() / rets.len() as f64;
    let var = rets.iter().map(|r| (r - m).powi(2)).sum::<f64>() / rets.len() as f64;
    var.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, InstrumentId, Interval, VolumeKind};
    use rust_decimal::Decimal;

    #[test]
    fn feature_pipeline_has_zero_lookahead() {
        let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let mut bars: Vec<Bar> = (0..80)
            .map(|i| {
                let p = 9_000.0 + i as f64 * 15.0 + (i as f64 * 0.3).sin() * 120.0;
                let d = Decimal::from_f64_retain(p).unwrap();
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::D1,
                    open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                    close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                    open: d,
                    high: d + Decimal::from(40),
                    low: d - Decimal::from(40),
                    close: d,
                    volume: Decimal::from(100_000),
                    volume_kind: VolumeKind::ExchangeVolume,
                    provider_id: "test".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
                }
            })
            .collect();

        let ds_a = build_forecast_dataset(&bars, 7).unwrap();
        // Corrupt all bars after index 50
        for b in bars.iter_mut().skip(51) {
            b.close = Decimal::from(1_000);
            b.high = Decimal::from(1_000);
            b.low = Decimal::from(1_000);
            b.open = Decimal::from(1_000);
        }
        let ds_b = build_forecast_dataset(&bars, 7).unwrap();

        for (ra, rb) in ds_a.iter().zip(ds_b.iter()) {
            if ra.bar_idx <= 50 {
                assert_eq!(ra.features, rb.features);
            }
        }
    }
}
