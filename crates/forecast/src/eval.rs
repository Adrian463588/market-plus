//! Expanding walk-forward evaluator, Promotion Gate (block bootstrap CI + 80% coverage),
//! and matured forecast ledger scoring.

use crate::features::build_forecast_dataset;
use crate::models::{
    fit_quantile_stump_gbdt, predict_m0_naive, predict_m1_ewma_student_t, predict_m2_damped_ets,
    QuantilePrediction,
};
use market_plus_domain::idx_calendar::add_market_sessions;
use market_plus_domain::{sha256_hex, Bar, MarketError};
use market_plus_storage::{ForecastEvaluationRecord, ForecastLedgerEntry};
use serde::{Deserialize, Serialize};

pub const FORECAST_DISCLAIMER: &str = "Research forecast only (probabilistic log-return quantiles). Past performance does not indicate future returns and is not OJK-licensed financial advice.";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastReport {
    pub instrument_key: String,
    pub horizon_days: usize,
    pub as_of_ts: i64,
    pub maturity_ts: i64,
    pub spot_price: f64,
    pub q10_ret: f64,
    pub q50_ret: f64,
    pub q90_ret: f64,
    pub q10_price: f64,
    pub q50_price: f64,
    pub q90_price: f64,
    pub model_name: String,
    pub promoted: bool,
    pub status_label: String,
    pub folds_evaluated: usize,
    pub pinball_loss_oos: f64,
    pub baseline_m0_pinball: f64,
    pub baseline_m1_pinball: f64,
    pub mase: f64,
    pub coverage_80_oos: f64,
    pub ci90_improvement_low: f64,
    pub ci90_improvement_high: f64,
    pub pit_bins: [usize; 4], // [<q10, q10..q50, q50..q90, >q90]
    pub disclaimer: String,
    #[serde(default)]
    pub calendar_id: String,
    #[serde(default)]
    pub mae: f64,
    #[serde(default)]
    pub rmse: f64,
    #[serde(default)]
    pub directional_accuracy: f64,
    #[serde(default)]
    pub sample_count: usize,
    #[serde(default)]
    pub regime_label: String,
}

pub fn pinball_loss(y: f64, q_hat: f64, tau: f64) -> f64 {
    if y >= q_hat {
        tau * (y - q_hat)
    } else {
        (tau - 1.0) * (y - q_hat)
    }
}

pub fn mean_pinball(y: f64, pred: QuantilePrediction) -> f64 {
    (pinball_loss(y, pred.q10, 0.10)
        + pinball_loss(y, pred.q50, 0.50)
        + pinball_loss(y, pred.q90, 0.90))
        / 3.0
}

/// Evaluates M0/M1/M2/M3 with expanding walk-forward (`>= 8` folds, embargo `>= h`),
/// applies strict Promotion Gate (90% block-bootstrap CI > 0 vs BOTH M0 and M1 + coverage in [0.70, 0.90]),
/// and serves M1 baseline labelled `"baseline, no edge detected"` whenever unpromoted.
pub fn run_horizon_forecast(
    bars: &[Bar],
    horizon_days: usize,
) -> Result<ForecastReport, MarketError> {
    if horizon_days != 7 && horizon_days != 20 {
        return Err(MarketError::InvalidInput(
            "Sprint 2 forecasts support horizons 7 or 20 bars only".into(),
        ));
    }
    let rows = build_forecast_dataset(bars, horizon_days)?;
    let labeled: Vec<_> = rows
        .iter()
        .filter_map(|r| r.target_log_ret.map(|y| (r, y)))
        .collect();
    if labeled.len() < 32 {
        return Err(MarketError::InvalidInput(format!(
            "Need at least {} completed bars for {}d walk-forward validation (got {}).",
            40 + horizon_days + 24,
            horizon_days,
            bars.len()
        )));
    }

    let min_train = (labeled.len() / 2).max(16);
    if labeled.len() <= min_train + horizon_days {
        return Err(MarketError::InvalidInput(format!(
            "Insufficient completed bars after {horizon_days}-session embargo (labeled={}, need > {}).",
            labeled.len(),
            min_train + horizon_days
        )));
    }
    let avail_after_embargo = labeled.len() - min_train - horizon_days;
    let step = (avail_after_embargo / 8).max(1);

    let mut m0_losses = Vec::new();
    let mut m1_losses = Vec::new();
    let mut m2_losses = Vec::new();
    let mut m3_losses = Vec::new();
    let mut m1_covered = 0usize;
    let mut m2_covered = 0usize;
    let mut m3_covered = 0usize;
    let mut m0_abs_err = Vec::new();
    let mut m1_abs_err = Vec::new();
    let mut m2_abs_err = Vec::new();
    let mut m3_abs_err = Vec::new();
    let mut m1_sq_err = Vec::new();
    let mut m2_sq_err = Vec::new();
    let mut m3_sq_err = Vec::new();
    let mut m1_dir_hits = 0usize;
    let mut m2_dir_hits = 0usize;
    let mut m3_dir_hits = 0usize;
    let mut m1_pit = [0usize; 4];
    let mut m3_pit = [0usize; 4];
    let mut folds = 0usize;

    let mut split = min_train;
    while split < labeled.len() && folds < 16 {
        // Strict non-overlapping embargo gap >= horizon_days after train split
        let test_start = split + horizon_days;
        if test_start >= labeled.len() {
            break;
        }
        let train_slice = &labeled[..split];
        let train_feats: Vec<[f64; 10]> = train_slice.iter().map(|(r, _)| r.features).collect();
        let train_y: Vec<f64> = train_slice.iter().map(|(_, y)| *y).collect();
        let m3_model = fit_quantile_stump_gbdt(&train_feats, &train_y, horizon_days, 8, 0.25);

        let eval_end = (test_start + step).min(labeled.len());
        let mut l0 = 0.0;
        let mut l1 = 0.0;
        let mut l2 = 0.0;
        let mut l3 = 0.0;
        let mut cnt = 0.0;
        for &(row, y) in &labeled[test_start..eval_end] {
            let p0 = predict_m0_naive(&train_y);
            let p1 = predict_m1_ewma_student_t(row.features[6], horizon_days);
            let p2 = predict_m2_damped_ets(row.features[3], row.features[6], horizon_days);
            let p3 = m3_model.predict(&row.features);
            l0 += mean_pinball(y, p0);
            l1 += mean_pinball(y, p1);
            l2 += mean_pinball(y, p2);
            l3 += mean_pinball(y, p3);
            m0_abs_err.push((y - p0.q50).abs());
            m1_abs_err.push((y - p1.q50).abs());
            m2_abs_err.push((y - p2.q50).abs());
            m3_abs_err.push((y - p3.q50).abs());
            m1_sq_err.push((y - p1.q50).powi(2));
            m2_sq_err.push((y - p2.q50).powi(2));
            m3_sq_err.push((y - p3.q50).powi(2));
            if (y >= 0.0) == (p1.q50 >= 0.0) {
                m1_dir_hits += 1;
            }
            if (y >= 0.0) == (p2.q50 >= 0.0) {
                m2_dir_hits += 1;
            }
            if (y >= 0.0) == (p3.q50 >= 0.0) {
                m3_dir_hits += 1;
            }
            if y >= p1.q10 && y <= p1.q90 {
                m1_covered += 1;
            }
            if y >= p2.q10 && y <= p2.q90 {
                m2_covered += 1;
            }
            if y >= p3.q10 && y <= p3.q90 {
                m3_covered += 1;
            }
            bin_pit(y, p1, &mut m1_pit);
            bin_pit(y, p3, &mut m3_pit);
            cnt += 1.0;
        }
        if cnt > 0.0 {
            m0_losses.push(l0 / cnt);
            m1_losses.push(l1 / cnt);
            m2_losses.push(l2 / cnt);
            m3_losses.push(l3 / cnt);
            folds += 1;
        }
        split += step;
    }

    let fold_n = m0_losses.len().max(1) as f64;
    let avg_m0 = m0_losses.iter().sum::<f64>() / fold_n;
    let avg_m1 = m1_losses.iter().sum::<f64>() / fold_n;
    let avg_m2 = m2_losses.iter().sum::<f64>() / fold_n;
    let avg_m3 = m3_losses.iter().sum::<f64>() / fold_n;

    let sample_count = m1_abs_err.len();
    let total_eval = sample_count.max(1) as f64;
    let cov_m1 = m1_covered as f64 / total_eval;
    let cov_m2 = m2_covered as f64 / total_eval;
    let cov_m3 = m3_covered as f64 / total_eval;

    // Pick best candidate among M2 / M3 and run Promotion Gate vs BOTH M0 and M1
    let use_m3 = avg_m3 <= avg_m2;
    let cand_losses = if use_m3 { &m3_losses } else { &m2_losses };
    let cand_name = if use_m3 {
        "M3-Quantile-GBDT"
    } else {
        "M2-Damped-ETS"
    };
    let cand_cov = if use_m3 { cov_m3 } else { cov_m2 };
    let cand_pinball = if use_m3 { avg_m3 } else { avg_m2 };

    let diff_vs_m0: Vec<f64> = m0_losses
        .iter()
        .zip(cand_losses.iter())
        .map(|(b, c)| b - c)
        .collect();
    let diff_vs_m1: Vec<f64> = m1_losses
        .iter()
        .zip(cand_losses.iter())
        .map(|(b, c)| b - c)
        .collect();
    let (ci0_lo, ci0_hi) = block_bootstrap_ci90(&diff_vs_m0, 42);
    let (ci1_lo, ci1_hi) = block_bootstrap_ci90(&diff_vs_m1, 84);
    let ci_lo = ci0_lo.min(ci1_lo);
    let ci_hi = ci0_hi.min(ci1_hi);

    let promoted = folds >= 8 && ci0_lo > 0.0 && ci1_lo > 0.0 && (0.70..=0.90).contains(&cand_cov);

    let last_row = rows.last().unwrap();
    let latest_pred = if promoted {
        if use_m3 {
            let feats: Vec<[f64; 10]> = labeled.iter().map(|(r, _)| r.features).collect();
            let ys: Vec<f64> = labeled.iter().map(|(_, y)| *y).collect();
            fit_quantile_stump_gbdt(&feats, &ys, horizon_days, 8, 0.25).predict(&last_row.features)
        } else {
            predict_m2_damped_ets(last_row.features[3], last_row.features[6], horizon_days)
        }
    } else {
        predict_m1_ewma_student_t(last_row.features[6], horizon_days)
    }
    .monotonic();

    let spot = last_row.spot_price;
    let m0_mae = (m0_abs_err.iter().sum::<f64>() / total_eval).max(1e-9);
    let (active_abs, active_sq, active_dir) = if promoted {
        if use_m3 {
            (&m3_abs_err, &m3_sq_err, m3_dir_hits)
        } else {
            (&m2_abs_err, &m2_sq_err, m2_dir_hits)
        }
    } else {
        (&m1_abs_err, &m1_sq_err, m1_dir_hits)
    };
    let mae = active_abs.iter().sum::<f64>() / total_eval;
    let rmse = (active_sq.iter().sum::<f64>() / total_eval).sqrt();
    let directional_accuracy = active_dir as f64 / total_eval;
    let ewma_vol = last_row.features[6];
    let regime_label = if ewma_vol < 0.01 {
        "low_vol"
    } else if ewma_vol > 0.025 {
        "high_vol"
    } else {
        "normal_vol"
    };

    let as_of_ts = bars.last().unwrap().close_ts;
    let (maturity_ts, calendar_id) = add_market_sessions(
        bars[0].instrument_id.asset_class,
        &bars[0].instrument_id.venue,
        as_of_ts,
        horizon_days,
    );

    Ok(ForecastReport {
        instrument_key: bars[0].instrument_id.canonical_key(),
        horizon_days,
        as_of_ts,
        maturity_ts,
        spot_price: spot,
        q10_ret: latest_pred.q10,
        q50_ret: latest_pred.q50,
        q90_ret: latest_pred.q90,
        q10_price: spot * latest_pred.q10.exp(),
        q50_price: spot * latest_pred.q50.exp(),
        q90_price: spot * latest_pred.q90.exp(),
        model_name: if promoted {
            cand_name.into()
        } else {
            "M1-EWMA-StudentT".into()
        },
        promoted,
        status_label: if promoted {
            format!("promoted ({cand_name})")
        } else {
            "baseline, no edge detected".into()
        },
        folds_evaluated: folds,
        pinball_loss_oos: if promoted { cand_pinball } else { avg_m1 },
        baseline_m0_pinball: avg_m0,
        baseline_m1_pinball: avg_m1,
        mase: mae / m0_mae,
        coverage_80_oos: if promoted { cand_cov } else { cov_m1 },
        ci90_improvement_low: ci_lo,
        ci90_improvement_high: ci_hi,
        pit_bins: if promoted { m3_pit } else { m1_pit },
        disclaimer: FORECAST_DISCLAIMER.into(),
        calendar_id: calendar_id.into(),
        mae,
        rmse,
        directional_accuracy,
        sample_count,
        regime_label: regime_label.into(),
    })
}

fn bin_pit(y: f64, pred: QuantilePrediction, bins: &mut [usize; 4]) {
    if y < pred.q10 {
        bins[0] += 1;
    } else if y < pred.q50 {
        bins[1] += 1;
    } else if y <= pred.q90 {
        bins[2] += 1;
    } else {
        bins[3] += 1;
    }
}

pub fn block_bootstrap_ci90(diffs: &[f64], seed: u64) -> (f64, f64) {
    if diffs.is_empty() {
        return (0.0, 0.0);
    }
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut next_u64 = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let n = diffs.len();
    let block = 2usize.min(n);
    let mut means = Vec::with_capacity(200);
    for _ in 0..200 {
        let mut s = 0.0;
        let mut cnt = 0usize;
        while cnt < n {
            let start = (next_u64() as usize) % (n - block + 1);
            for &v in &diffs[start..start + block] {
                s += v;
                cnt += 1;
                if cnt == n {
                    break;
                }
            }
        }
        means.push(s / n as f64);
    }
    means.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (means[10], means[189])
}

pub fn to_ledger_entry(rep: &ForecastReport, created_at_ts: i64) -> ForecastLedgerEntry {
    let id = sha256_hex(
        format!(
            "{}:{}:{}:{}",
            rep.instrument_key, rep.horizon_days, rep.as_of_ts, created_at_ts
        )
        .as_bytes(),
    );
    ForecastLedgerEntry {
        id,
        instrument_key: rep.instrument_key.clone(),
        horizon_days: rep.horizon_days,
        model_name: rep.model_name.clone(),
        promoted: rep.promoted,
        status_label: rep.status_label.clone(),
        as_of_ts: rep.as_of_ts,
        maturity_ts: rep.maturity_ts,
        spot_price: rep.spot_price,
        q10_ret: rep.q10_ret,
        q50_ret: rep.q50_ret,
        q90_ret: rep.q90_ret,
        q10_price: rep.q10_price,
        q50_price: rep.q50_price,
        q90_price: rep.q90_price,
        pinball_loss_oos: rep.pinball_loss_oos,
        coverage_80_oos: rep.coverage_80_oos,
        created_at_ts,
    }
}

pub fn score_matured_entry(
    entry: &ForecastLedgerEntry,
    realized_price: f64,
    scored_at_ts: i64,
) -> ForecastEvaluationRecord {
    let realized_log_ret = (realized_price.max(1e-9) / entry.spot_price.max(1e-9)).ln();
    ForecastEvaluationRecord {
        forecast_id: entry.id.clone(),
        realized_price,
        realized_log_ret,
        in_80_band: realized_log_ret >= entry.q10_ret && realized_log_ret <= entry.q90_ret,
        pinball_q10: pinball_loss(realized_log_ret, entry.q10_ret, 0.10),
        pinball_q50: pinball_loss(realized_log_ret, entry.q50_ret, 0.50),
        pinball_q90: pinball_loss(realized_log_ret, entry.q90_ret, 0.90),
        scored_at_ts,
    }
}

/// Evaluates a forecast ledger entry only once `scored_at_ts >= entry.maturity_ts`.
pub fn score_matured_entry_checked(
    entry: &ForecastLedgerEntry,
    realized_price: f64,
    scored_at_ts: i64,
) -> Result<ForecastEvaluationRecord, MarketError> {
    if scored_at_ts < entry.maturity_ts {
        return Err(MarketError::InvalidInput(format!(
            "Forecast {} has not matured yet (scored_at={} < maturity={})",
            entry.id, scored_at_ts, entry.maturity_ts
        )));
    }
    if !realized_price.is_finite() || realized_price <= 0.0 {
        return Err(MarketError::InvalidInput(
            "Realized price must be finite and positive".into(),
        ));
    }
    Ok(score_matured_entry(entry, realized_price, scored_at_ts))
}
