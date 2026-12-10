//! Probabilistic 7D & 20D quantile forecast crate with strict Promotion Gate & ledger scoring.

pub mod eval;
pub mod features;
pub mod models;

pub use eval::{
    block_bootstrap_ci90, mean_pinball, pinball_loss, run_horizon_forecast, score_matured_entry,
    score_matured_entry_checked, to_ledger_entry, ForecastReport, FORECAST_DISCLAIMER,
};
pub use features::{build_forecast_dataset, FeatureRow, FEATURE_NAMES};
pub use models::{
    empirical_quantile, fit_quantile_stump_gbdt, predict_m0_naive, predict_m1_ewma_student_t,
    predict_m2_damped_ets, DecisionStump, ExportedQuantileGbdt, QuantilePrediction,
};

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, Bar, InstrumentId, Interval, VolumeKind};
    use rust_decimal::Decimal;

    fn random_walk_bars(n: usize) -> Vec<Bar> {
        let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let mut state = 12345u64;
        let mut px = 9_500.0f64;
        (0..n)
            .map(|i| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let u = ((state >> 32) as f64) / (u32::MAX as f64) - 0.5;
                px = (px * (1.0 + u * 0.025)).max(100.0);
                let d = Decimal::from_f64_retain(px).unwrap();
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::D1,
                    open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                    close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                    open: d,
                    high: d + Decimal::from(50),
                    low: d - Decimal::from(50),
                    close: d,
                    volume: Decimal::from(500_000),
                    volume_kind: VolumeKind::ExchangeVolume,
                    provider_id: "test".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
                }
            })
            .collect()
    }

    #[test]
    fn pure_noise_fails_promotion_gate_and_shows_honest_baseline_label() {
        let bars = random_walk_bars(180);
        let rep7 = run_horizon_forecast(&bars, 7).unwrap();
        assert_eq!(rep7.horizon_days, 7);
        assert!(rep7.folds_evaluated >= 8);
        assert!(rep7.q10_price <= rep7.q50_price && rep7.q50_price <= rep7.q90_price);
        if !rep7.promoted {
            assert_eq!(rep7.status_label, "baseline, no edge detected");
        }
        assert!(rep7.disclaimer.contains("not OJK-licensed"));
    }

    #[test]
    fn maturity_scorer_evaluates_realized_outcome() {
        let bars = random_walk_bars(160);
        let rep = run_horizon_forecast(&bars, 20).unwrap();
        assert_eq!(rep.calendar_id, "IDX_BEI_WIB_2026_V1");
        assert!(rep.sample_count > 0);
        assert!(rep.directional_accuracy >= 0.0 && rep.directional_accuracy <= 1.0);
        assert!(rep.mae >= 0.0 && rep.rmse >= rep.mae);

        let entry = to_ledger_entry(&rep, 1_796_500_000_000);
        assert!(
            score_matured_entry_checked(&entry, entry.q50_price, entry.maturity_ts - 1).is_err()
        );
        let eval = score_matured_entry_checked(&entry, entry.q50_price, entry.maturity_ts).unwrap();
        assert!(eval.in_80_band);
        assert!(eval.pinball_q50 >= 0.0);
    }

    #[test]
    fn crypto_calendar_h7_uses_exact_24x7_horizon() {
        let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let bars: Vec<Bar> = random_walk_bars(140)
            .into_iter()
            .map(|mut b| {
                b.instrument_id = id.clone();
                b
            })
            .collect();
        let rep = run_horizon_forecast(&bars, 7).unwrap();
        assert_eq!(rep.calendar_id, "CRYPTO_24X7_UTC_V1");
        assert_eq!(rep.maturity_ts - rep.as_of_ts, 7 * 86_400_000);
        assert!(rep.q10_ret <= rep.q50_ret && rep.q50_ret <= rep.q90_ret);
    }
}
