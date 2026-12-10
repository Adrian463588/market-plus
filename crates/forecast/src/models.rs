//! Probabilistic quantile models (M0 naive, M1 EWMA Student-t, M2 ETS/Theta, M3 GBDT JSON trees).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuantilePrediction {
    pub q10: f64,
    pub q50: f64,
    pub q90: f64,
}

impl QuantilePrediction {
    pub fn monotonic(self) -> Self {
        let mut arr = [self.q10, self.q50, self.q90];
        arr.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        Self {
            q10: arr[0],
            q50: arr[1],
            q90: arr[2],
        }
    }
}

/// Computes empirical quantile via linear interpolation.
pub fn empirical_quantile(sorted: &[f64], tau: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let idx = tau.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    let w = idx - lo as f64;
    sorted[lo] * (1.0 - w) + sorted[hi] * w
}

/// M0: Naive empirical quantile baseline of historical trailing h-step log returns.
pub fn predict_m0_naive(train_targets: &[f64]) -> QuantilePrediction {
    if train_targets.is_empty() {
        return QuantilePrediction {
            q10: -0.05,
            q50: 0.0,
            q90: 0.05,
        };
    }
    let mut s = train_targets.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    QuantilePrediction {
        q10: empirical_quantile(&s, 0.10),
        q50: empirical_quantile(&s, 0.50),
        q90: empirical_quantile(&s, 0.90),
    }
    .monotonic()
}

/// M1: Volatility-scaled zero-drift random walk using EWMA volatility and Student-t (df=5) band (t_0.90 = 1.476).
pub fn predict_m1_ewma_student_t(ewma_daily_vol: f64, horizon_days: usize) -> QuantilePrediction {
    let scale = ewma_daily_vol.clamp(0.002, 0.15) * (horizon_days as f64).sqrt();
    let t_80_half = 1.476 * scale;
    QuantilePrediction {
        q10: -t_80_half,
        q50: 0.0,
        q90: t_80_half,
    }
}

/// M2: Damped linear trend / Theta baseline paired with EWMA Student-t volatility bands.
pub fn predict_m2_damped_ets(
    ret_20d: f64,
    ewma_daily_vol: f64,
    horizon_days: usize,
) -> QuantilePrediction {
    let damped_drift = (ret_20d / 20.0).clamp(-0.008, 0.008) * (horizon_days as f64).sqrt() * 0.35;
    let base = predict_m1_ewma_student_t(ewma_daily_vol, horizon_days);
    QuantilePrediction {
        q10: damped_drift + base.q10,
        q50: damped_drift,
        q90: damped_drift + base.q90,
    }
    .monotonic()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionStump {
    pub feature_idx: usize,
    pub threshold: f64,
    pub left_val: f64,
    pub right_val: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedQuantileGbdt {
    pub horizon_days: usize,
    pub learning_rate: f64,
    pub base_q10: f64,
    pub base_q50: f64,
    pub base_q90: f64,
    pub trees_q10: Vec<DecisionStump>,
    pub trees_q50: Vec<DecisionStump>,
    pub trees_q90: Vec<DecisionStump>,
}

impl ExportedQuantileGbdt {
    pub fn predict(&self, features: &[f64; 10]) -> QuantilePrediction {
        let eval_trees = |base: f64, trees: &[DecisionStump]| -> f64 {
            let mut acc = base;
            for t in trees {
                let x = features.get(t.feature_idx).copied().unwrap_or(0.0);
                let delta = if x <= t.threshold {
                    t.left_val
                } else {
                    t.right_val
                };
                acc += self.learning_rate * delta;
            }
            acc
        };
        QuantilePrediction {
            q10: eval_trees(self.base_q10, &self.trees_q10),
            q50: eval_trees(self.base_q50, &self.trees_q50),
            q90: eval_trees(self.base_q90, &self.trees_q90),
        }
        .monotonic()
    }
}

/// Fits a fast, deterministic pure-Rust quantile stump ensemble (`M3`) on historical causal training rows.
pub fn fit_quantile_stump_gbdt(
    features: &[[f64; 10]],
    targets: &[f64],
    horizon_days: usize,
    n_trees: usize,
    learning_rate: f64,
) -> ExportedQuantileGbdt {
    let m0 = predict_m0_naive(targets);
    let fit_tau = |tau: f64, base: f64| -> Vec<DecisionStump> {
        let mut pred = vec![base; targets.len()];
        let mut trees = Vec::new();
        for _ in 0..n_trees {
            // Pinball gradient sign (subgradient): +1 where residual > 0 scaled by tau, else (tau - 1)
            let resid: Vec<f64> = targets
                .iter()
                .zip(pred.iter())
                .map(|(&y, &p)| if y >= p { tau } else { tau - 1.0 })
                .collect();
            let mut best: Option<(f64, DecisionStump)> = None;
            for f_idx in 0..10 {
                let mut col: Vec<f64> = features.iter().map(|r| r[f_idx]).collect();
                col.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let thr = empirical_quantile(&col, 0.5);
                let (mut l_sum, mut l_cnt, mut r_sum, mut r_cnt) = (0.0, 0usize, 0.0, 0usize);
                for (row_idx, feat) in features.iter().enumerate() {
                    if feat[f_idx] <= thr {
                        l_sum += resid[row_idx];
                        l_cnt += 1;
                    } else {
                        r_sum += resid[row_idx];
                        r_cnt += 1;
                    }
                }
                if l_cnt < 3 || r_cnt < 3 {
                    continue;
                }
                let l_mean = (l_sum / l_cnt as f64).clamp(-0.05, 0.05);
                let r_mean = (r_sum / r_cnt as f64).clamp(-0.05, 0.05);
                let score = (l_mean - r_mean).abs();
                if best.as_ref().map(|b| score > b.0).unwrap_or(true) {
                    best = Some((
                        score,
                        DecisionStump {
                            feature_idx: f_idx,
                            threshold: thr,
                            left_val: l_mean,
                            right_val: r_mean,
                        },
                    ));
                }
            }
            if let Some((_, stump)) = best {
                for (row_idx, feat) in features.iter().enumerate() {
                    let delta = if feat[stump.feature_idx] <= stump.threshold {
                        stump.left_val
                    } else {
                        stump.right_val
                    };
                    pred[row_idx] += learning_rate * delta;
                }
                trees.push(stump);
            } else {
                break;
            }
        }
        trees
    };

    ExportedQuantileGbdt {
        horizon_days,
        learning_rate,
        base_q10: m0.q10,
        base_q50: m0.q50,
        base_q90: m0.q90,
        trees_q10: fit_tau(0.10, m0.q10),
        trees_q50: fit_tau(0.50, m0.q50),
        trees_q90: fit_tau(0.90, m0.q90),
    }
}
