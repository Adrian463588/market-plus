//! Quantitative ML feature pipeline with chronological purge/embargo split,
//! L2-regularized logistic regression baseline, reliability calibration (Brier score),
//! PSI drift metric, and Model Card generation (R12).

use market_plus_domain::{sha256_hex, Bar, MarketError};
use market_plus_indicators::{closes, ema, rsi, sma};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalibrationBin {
    pub bin_lower: f64,
    pub bin_upper: f64,
    pub count: usize,
    pub mean_pred: f64,
    pub empirical_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelCard {
    pub model_name: String,
    pub version: String,
    pub license: String,
    pub features: Vec<String>,
    pub target_definition: String,
    pub train_samples: usize,
    pub embargo_bars: usize,
    pub test_samples: usize,
    pub model_brier_score: f64,
    pub naive_baseline_brier_score: f64,
    pub model_accuracy: f64,
    pub naive_baseline_accuracy: f64,
    pub psi_drift: f64,
    pub calibration_bins: Vec<CalibrationBin>,
    pub dataset_sha256: String,
    pub weights: Vec<f64>,
    pub bias: f64,
    #[serde(default)]
    pub prediction_horizon_bars: Option<usize>,
    #[serde(default)]
    pub model_log_loss: Option<f64>,
    #[serde(default)]
    pub naive_baseline_log_loss: Option<f64>,
    #[serde(default)]
    pub model_balanced_accuracy: Option<f64>,
    #[serde(default)]
    pub naive_baseline_balanced_accuracy: Option<f64>,
}

fn sigmoid(z: f64) -> f64 {
    1.0 / (1.0 + (-z.clamp(-30.0, 30.0)).exp())
}

/// Builds strictly causal feature matrix `(X, y)` predicting positive 1-bar forward return.
pub fn build_causal_features(bars: &[Bar]) -> Result<(Vec<[f64; 4]>, Vec<f64>), MarketError> {
    if bars.len() < 40 {
        return Err(MarketError::InvalidInput(
            "ML pipeline requires at least 40 bars".into(),
        ));
    }
    if bars.windows(2).any(|pair| {
        pair[0].instrument_id != pair[1].instrument_id
            || pair[0].interval != pair[1].interval
            || pair[0].provider_id != pair[1].provider_id
            || pair[0].close_ts >= pair[1].close_ts
    }) || bars.iter().any(|bar| !bar.is_final)
    {
        return Err(MarketError::InvalidInput(
            "ML requires chronological closed bars from one provider, instrument and interval"
                .into(),
        ));
    }
    let cs = closes(bars);
    let s20 = sma(&cs, 20)?;
    let e20 = ema(&cs, 20)?;
    let r14 = rsi(&cs, 14)?;

    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for i in 20..(bars.len() - 1) {
        let c = cs[i];
        let c_prev = cs[i - 1].max(1e-9);
        let ret1 = ((c - c_prev) / c_prev) * 100.0;
        let dist_sma = s20[i]
            .map(|m| ((c - m) / m.max(1e-9)) * 100.0)
            .unwrap_or(0.0);
        let dist_ema = e20[i]
            .map(|m| ((c - m) / m.max(1e-9)) * 100.0)
            .unwrap_or(0.0);
        let rsi_norm = (r14[i].unwrap_or(50.0) - 50.0) / 50.0;
        let target = if cs[i + 1] > c { 1.0 } else { 0.0 };
        xs.push([
            ret1.clamp(-10.0, 10.0),
            dist_sma.clamp(-10.0, 10.0),
            dist_ema.clamp(-10.0, 10.0),
            rsi_norm,
        ]);
        ys.push(target);
    }
    Ok((xs, ys))
}

/// Trains deterministic L2-regularized logistic regression on chronological train split,
/// skips `embargo_bars` to prevent label overlap leakage, and evaluates against naive baseline.
pub fn train_and_evaluate_baseline(
    bars: &[Bar],
    train_ratio: f64,
    embargo_bars: usize,
) -> Result<ModelCard, MarketError> {
    let (xs, ys) = build_causal_features(bars)?;
    let n = xs.len();
    let train_end = ((n as f64) * train_ratio.clamp(0.5, 0.85)) as usize;
    let embargo_bars = embargo_bars.max(1);
    let test_start = train_end.saturating_add(embargo_bars);
    if test_start > n - 5 {
        return Err(MarketError::InvalidInput(
            "Insufficient bars after train+embargo split for OOS evaluation".into(),
        ));
    }

    let x_train = &xs[..train_end];
    let y_train = &ys[..train_end];
    let x_test = &xs[test_start..];
    let y_test = &ys[test_start..];

    let train_count = x_train.len() as f64;
    let train_mean: [f64; 4] =
        std::array::from_fn(|j| x_train.iter().map(|x| x[j]).sum::<f64>() / train_count);
    let train_scale: [f64; 4] = std::array::from_fn(|j| {
        let std_dev = (x_train
            .iter()
            .map(|x| (x[j] - train_mean[j]).powi(2))
            .sum::<f64>()
            / train_count)
            .sqrt();
        if std_dev > 1e-9 {
            std_dev
        } else {
            1.0
        }
    });
    let normalized_train: Vec<[f64; 4]> = x_train
        .iter()
        .map(|x| std::array::from_fn(|j| (x[j] - train_mean[j]) / train_scale[j]))
        .collect();
    let mut w = [0.0f64; 4];
    let mut b = 0.0f64;
    let lr = 0.05;
    let l2 = 0.01;
    for _epoch in 0..250 {
        let mut gw = [0.0f64; 4];
        let mut gb = 0.0f64;
        for (xi, &yi) in normalized_train.iter().zip(y_train.iter()) {
            let z = b + w.iter().zip(xi.iter()).map(|(wj, xj)| wj * xj).sum::<f64>();
            let err = sigmoid(z) - yi;
            gb += err;
            for j in 0..4 {
                gw[j] += err * xi[j];
            }
        }
        b -= lr * (gb / train_count);
        for j in 0..4 {
            w[j] -= lr * ((gw[j] / train_count) + l2 * w[j]);
        }
    }
    // Report coefficients in the original feature units used by existing callers.
    for j in 0..4 {
        w[j] /= train_scale[j];
        b -= w[j] * train_mean[j];
    }

    let train_pos_rate = y_train.iter().sum::<f64>() / y_train.len() as f64;
    let naive_pred = train_pos_rate.clamp(0.01, 0.99);
    let naive_cls = if naive_pred >= 0.5 { 1.0 } else { 0.0 };

    let mut model_brier = 0.0;
    let mut naive_brier = 0.0;
    let mut model_correct = 0usize;
    let mut naive_correct = 0usize;
    let mut class_count = [0usize; 2];
    let mut model_class_correct = [0usize; 2];
    let mut model_log_loss = 0.0;
    let mut naive_log_loss = 0.0;
    let mut preds = Vec::with_capacity(x_test.len());

    for (xi, &yi) in x_test.iter().zip(y_test.iter()) {
        let z = b + w.iter().zip(xi.iter()).map(|(wj, xj)| wj * xj).sum::<f64>();
        let p = sigmoid(z);
        preds.push((p, yi));
        model_brier += (p - yi).powi(2);
        naive_brier += (naive_pred - yi).powi(2);
        model_log_loss -= if yi == 1.0 { p.ln() } else { (-p).ln_1p() };
        naive_log_loss -= if yi == 1.0 {
            naive_pred.ln()
        } else {
            (-naive_pred).ln_1p()
        };
        let class = usize::from(yi == 1.0);
        class_count[class] += 1;
        if (if p >= 0.5 { 1.0 } else { 0.0 } - yi).abs() < 0.5 {
            model_correct += 1;
            model_class_correct[class] += 1;
        }
        if (naive_cls - yi).abs() < 0.5 {
            naive_correct += 1;
        }
    }
    let tn = x_test.len() as f64;
    model_brier /= tn;
    naive_brier /= tn;

    // 5-bin calibration table
    let mut bins = Vec::new();
    for k in 0..5 {
        let lo = k as f64 * 0.2;
        let hi = (k + 1) as f64 * 0.2;
        let in_bin: Vec<(f64, f64)> = preds
            .iter()
            .copied()
            .filter(|&(p, _)| p >= lo && (p < hi || (k == 4 && p <= 1.0)))
            .collect();
        if !in_bin.is_empty() {
            let cnt = in_bin.len() as f64;
            bins.push(CalibrationBin {
                bin_lower: lo,
                bin_upper: hi,
                count: in_bin.len(),
                mean_pred: in_bin.iter().map(|x| x.0).sum::<f64>() / cnt,
                empirical_rate: in_bin.iter().map(|x| x.1).sum::<f64>() / cnt,
            });
        }
    }

    // Simple PSI drift on feature[1] (dist_sma)
    let psi_drift = compute_psi(
        &x_train.iter().map(|x| x[1]).collect::<Vec<_>>(),
        &x_test.iter().map(|x| x[1]).collect::<Vec<_>>(),
    );

    let dataset_sha256 = sha256_hex(
        format!(
            "{}:{}:{}",
            bars[0].instrument_id.canonical_key(),
            bars.len(),
            bars.last().unwrap().close_ts
        )
        .as_bytes(),
    );

    Ok(ModelCard {
        model_name: "L2-Logistic-NextBar-Direction".into(),
        version: "1.1.0".into(),
        license: "Clean-room Rust implementation (Market Plus)".into(),
        features: vec![
            "ret_1bar_pct".into(),
            "dist_sma20_pct".into(),
            "dist_ema20_pct".into(),
            "rsi14_centered".into(),
        ],
        target_definition:
            "1 if close[t+1] > close[t] else 0 (experimental feature only, not trade authority)"
                .into(),
        train_samples: x_train.len(),
        embargo_bars,
        test_samples: x_test.len(),
        model_brier_score: model_brier,
        naive_baseline_brier_score: naive_brier,
        model_accuracy: model_correct as f64 / tn,
        naive_baseline_accuracy: naive_correct as f64 / tn,
        psi_drift,
        calibration_bins: bins,
        dataset_sha256,
        weights: w.to_vec(),
        bias: b,
        prediction_horizon_bars: Some(1),
        model_log_loss: Some(model_log_loss / tn),
        naive_baseline_log_loss: Some(naive_log_loss / tn),
        model_balanced_accuracy: (class_count[0] > 0 && class_count[1] > 0).then(|| {
            (model_class_correct[0] as f64 / class_count[0] as f64
                + model_class_correct[1] as f64 / class_count[1] as f64)
                / 2.0
        }),
        naive_baseline_balanced_accuracy: (class_count[0] > 0 && class_count[1] > 0).then_some(0.5),
    })
}

fn compute_psi(expected: &[f64], actual: &[f64]) -> f64 {
    let edges = [-5.0, -1.5, 0.0, 1.5, 5.0];
    let bucket = |vals: &[f64]| -> [f64; 5] {
        let mut counts = [0.0f64; 5];
        for &v in vals {
            let idx = if v < edges[1] {
                0
            } else if v < edges[2] {
                1
            } else if v < edges[3] {
                2
            } else if v < edges[4] {
                3
            } else {
                4
            };
            counts[idx] += 1.0;
        }
        let tot = vals.len().max(1) as f64;
        for c in &mut counts {
            *c = (*c / tot).max(0.001);
        }
        counts
    };
    let e = bucket(expected);
    let a = bucket(actual);
    e.iter()
        .zip(a.iter())
        .map(|(&ep, &ap)| (ap - ep) * (ap / ep).ln())
        .sum::<f64>()
        .abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, InstrumentId, Interval, VolumeKind};
    use rust_decimal::Decimal;

    #[test]
    fn ml_baseline_produces_calibrated_model_card() {
        let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let bars: Vec<Bar> = (0..120)
            .map(|i| {
                let c = 40_000.0 + (i as f64 * 0.25).sin() * 1200.0 + i as f64 * 20.0;
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::H1,
                    open_ts: 1_700_000_000_000 + i as i64 * 3_600_000,
                    close_ts: 1_700_000_000_000 + (i as i64 + 1) * 3_600_000 - 1,
                    open: Decimal::from_f64_retain(c - 10.0).unwrap(),
                    high: Decimal::from_f64_retain(c + 30.0).unwrap(),
                    low: Decimal::from_f64_retain(c - 30.0).unwrap(),
                    close: Decimal::from_f64_retain(c).unwrap(),
                    volume: Decimal::from(500),
                    volume_kind: VolumeKind::ExchangeVolume,
                    provider_id: "fixture".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: 1_700_000_000_000 + (i as i64 + 1) * 3_600_000,
                }
            })
            .collect();
        let card = train_and_evaluate_baseline(&bars, 0.7, 3).unwrap();
        assert_eq!(card.embargo_bars, 3);
        assert!(card.model_brier_score.is_finite());
        assert!(!card.calibration_bins.is_empty());
        let report = serde_json::to_value(&card).unwrap();
        assert!(report["model_log_loss"].as_f64().unwrap() > 0.0);
        assert!(report["naive_baseline_log_loss"].as_f64().unwrap() > 0.0);
        assert_eq!(
            report["naive_baseline_balanced_accuracy"].as_f64(),
            Some(0.5)
        );
        assert_eq!(report["prediction_horizon_bars"].as_u64(), Some(1));
    }

    #[test]
    fn ml_rejects_non_chronological_input_and_enforces_a_one_bar_purge() {
        let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let mut bars: Vec<Bar> = (0..100)
            .map(|i| {
                let price = Decimal::from(100 + i);
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::H1,
                    open_ts: i64::from(i) * 3_600_000,
                    close_ts: i64::from(i + 1) * 3_600_000 - 1,
                    open: price,
                    high: price,
                    low: price,
                    close: price,
                    volume: Decimal::ONE,
                    volume_kind: VolumeKind::ExchangeVolume,
                    provider_id: "fixture".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: i64::from(i + 1) * 3_600_000,
                }
            })
            .collect();
        let card = train_and_evaluate_baseline(&bars, 0.7, 0).unwrap();
        assert_eq!(card.embargo_bars, 1);
        assert_eq!(
            serde_json::to_value(&card).unwrap()["model_balanced_accuracy"],
            serde_json::Value::Null
        );
        bars.swap(42, 43);
        assert!(train_and_evaluate_baseline(&bars, 0.7, 3).is_err());
        bars.swap(42, 43);
        bars[42].provider_id = "other_feed".into();
        assert!(train_and_evaluate_baseline(&bars, 0.7, 3).is_err());
    }
}
