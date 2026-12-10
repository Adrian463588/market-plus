use market_plus_backtest::{
    run_cost_sensitivity, run_parameter_sweep, run_quant_backtest, QuantBacktestConfig,
};
use market_plus_domain::{AssetClass, Bar, InstrumentId, Interval, VolumeKind};
use market_plus_strategy::builtin_strategy;
use proptest::prelude::*;
use rust_decimal::Decimal;
use serde::Deserialize;

#[derive(Deserialize)]
struct ParitySeries {
    final_equity: f64,
    equity_curve: Vec<f64>,
}

#[derive(Deserialize)]
struct ParityBar {
    open_ts: i64,
    close_ts: i64,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    volume: f64,
}

#[derive(Deserialize)]
struct ParityConfig {
    initial_capital: f64,
    fee_bps: f64,
    slippage_bps: f64,
}

#[derive(Deserialize)]
struct ParityFixture {
    config: ParityConfig,
    bars: Vec<ParityBar>,
    sma_cross_5_20: ParitySeries,
    buy_and_hold: ParitySeries,
}

fn fixture_bars(raw: &[ParityBar], id: &InstrumentId) -> Vec<Bar> {
    raw.iter()
        .map(|b| Bar {
            instrument_id: id.clone(),
            interval: Interval::D1,
            open_ts: b.open_ts,
            close_ts: b.close_ts,
            open: Decimal::from_f64_retain(b.open).unwrap(),
            high: Decimal::from_f64_retain(b.high).unwrap(),
            low: Decimal::from_f64_retain(b.low).unwrap(),
            close: Decimal::from_f64_retain(b.close).unwrap(),
            volume: Decimal::from_f64_retain(b.volume).unwrap(),
            volume_kind: VolumeKind::ExchangeVolume,
            provider_id: "parity_fixture".into(),
            revision: 1,
            is_final: true,
            received_ts: b.close_ts + 1,
        })
        .collect()
}

#[test]
fn parity_with_python_reference_within_tenth_percent() {
    let raw = include_str!("fixtures/vectorbt_parity.json");
    let parsed: ParityFixture = serde_json::from_str(raw).unwrap();
    // Use equity_general (non-IDX 1-share lot & integer floor) so integer share qty aligns cleanly
    let id = InstrumentId::new("GLOBAL", "PARITY", AssetClass::Equity, "USD").unwrap();
    let bars = fixture_bars(&parsed.bars, &id);
    let cfg = QuantBacktestConfig {
        initial_capital: parsed.config.initial_capital,
        position_fraction: 0.95,
        override_fee_bps: Some(parsed.config.fee_bps),
        override_slippage_bps: Some(parsed.config.slippage_bps),
        enforce_market_rules: false,
        enforce_t_plus_2: false,
        enforce_ara_arb: false,
        reject_zero_volume: true,
        risk_free_annual: 0.0,
        seed: 42,
        spread_bps: 0.0,
    };

    let mut sma = builtin_strategy("sma-cross").unwrap();
    sma.fast_period = 5;
    sma.slow_period = 20;
    let sma_rep = run_quant_backtest(&sma, &bars, None, &cfg).unwrap();
    let rel_diff_sma =
        ((sma_rep.equity_curve.last().unwrap().equity - parsed.sma_cross_5_20.final_equity).abs()
            / parsed.sma_cross_5_20.final_equity)
            * 100.0;
    assert!(
        rel_diff_sma <= 0.1,
        "SMA cross equity parity diff too high: {rel_diff_sma:.6}%"
    );
    assert_eq!(
        sma_rep.equity_curve.len(),
        parsed.sma_cross_5_20.equity_curve.len()
    );

    let bh = builtin_strategy("buy-and-hold").unwrap();
    let bh_rep = run_quant_backtest(&bh, &bars, None, &cfg).unwrap();
    let rel_diff_bh =
        ((bh_rep.equity_curve.last().unwrap().equity - parsed.buy_and_hold.final_equity).abs()
            / parsed.buy_and_hold.final_equity)
            * 100.0;
    assert!(
        rel_diff_bh <= 0.1,
        "Buy-and-hold equity parity diff too high: {rel_diff_bh:.6}%"
    );
}

#[test]
fn lookahead_canary_and_reproducibility_hash() {
    let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
    let mut bars: Vec<Bar> = (0..120)
        .map(|i| {
            let p = 9_000.0 + (i as f64 * 0.2).sin() * 400.0;
            let d = Decimal::from_f64_retain(p).unwrap();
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
                provider_id: "yahoo_public".into(),
                revision: 1,
                is_final: true,
                received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
            }
        })
        .collect();

    let spec = builtin_strategy("sma-cross").unwrap();
    let cfg = QuantBacktestConfig::default();
    let r1 = run_quant_backtest(&spec, &bars, None, &cfg).unwrap();
    let r2 = run_quant_backtest(&spec, &bars, None, &cfg).unwrap();
    assert_eq!(r1.config_hash, r2.config_hash);
    assert_eq!(r1.data_hash, r2.data_hash);

    // Mutate bars after index 70 -> equity curve up to index 70 must stay byte-identical
    for b in bars.iter_mut().skip(71) {
        b.open = Decimal::from(15_000);
        b.high = Decimal::from(15_000);
        b.low = Decimal::from(15_000);
        b.close = Decimal::from(15_000);
    }
    let r3 = run_quant_backtest(&spec, &bars, None, &cfg).unwrap();
    assert_ne!(r1.data_hash, r3.data_hash);
    for i in 0..=70 {
        assert!((r1.equity_curve[i].equity - r3.equity_curve[i].equity).abs() < 1e-9);
    }
}

#[test]
fn idx_ara_arb_zero_volume_and_sweep_deflated_sharpe() {
    let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
    let mut bars: Vec<Bar> = (0..90)
        .map(|i| {
            let p = 10_000.0 + (i as f64 * 0.25).sin() * 800.0;
            let d = Decimal::from_f64_retain((p / 25.0).round() * 25.0).unwrap();
            Bar {
                instrument_id: id.clone(),
                interval: Interval::D1,
                open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                open: d,
                high: d + Decimal::from(25),
                low: d - Decimal::from(25),
                close: d,
                volume: Decimal::from(100_000),
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "yahoo_public".into(),
                revision: 1,
                is_final: true,
                received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
            }
        })
        .collect();
    // Inject zero-volume bar at index 1 (would fail buy-and-hold fill at bar 1 open)
    bars[1].volume = Decimal::ZERO;
    let bh = builtin_strategy("buy-and-hold").unwrap();
    let cfg = QuantBacktestConfig::default();
    let rep = run_quant_backtest(&bh, &bars, None, &cfg).unwrap();
    assert!(rep.metrics.rejected_fills >= 1);
    assert_eq!(rep.trades.len(), 0);

    // Parameter sweep warns on Deflated Sharpe when trials > 1
    bars[1].volume = Decimal::from(100_000);
    let sweep = run_parameter_sweep(&bars, &[5, 10], &[20, 30], &cfg).unwrap();
    assert_eq!(sweep.trial_count, 4);
    assert!(sweep.deflated_sharpe <= sweep.best_sharpe);
    assert!(sweep.deflated_sharpe_warning.contains("Deflated Sharpe"));
}

#[test]
fn experiment_manifest_ledger_conservation_and_cost_sensitivity() {
    let id = InstrumentId::new("IDX", "BMRI", AssetClass::Equity, "IDR").unwrap();
    let bars: Vec<Bar> = (0..100)
        .map(|i| {
            let p = 6_000.0 + (i as f64 * 0.28).sin() * 500.0 + i as f64 * 12.0;
            let d = Decimal::from_f64_retain((p / 25.0).round() * 25.0).unwrap();
            Bar {
                instrument_id: id.clone(),
                interval: Interval::D1,
                open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                open: d,
                high: d + Decimal::from(25),
                low: d - Decimal::from(25),
                close: d,
                volume: Decimal::from(200_000),
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "yahoo_public".into(),
                revision: 1,
                is_final: true,
                received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
            }
        })
        .collect();
    let mut spec = builtin_strategy("sma-cross").unwrap();
    spec.fast_period = 5;
    spec.slow_period = 15;
    let cfg = QuantBacktestConfig {
        spread_bps: 10.0,
        ..Default::default()
    };

    let r1 = run_quant_backtest(&spec, &bars, None, &cfg).unwrap();
    let r2 = run_quant_backtest(&spec, &bars, None, &cfg).unwrap();
    let m1 = r1.manifest.as_ref().unwrap();
    let m2 = r2.manifest.as_ref().unwrap();
    assert_eq!(m1.manifest_id, m2.manifest_id);
    assert_eq!(m1.calendar_id, "IDX_BEI_WIB_2026_V1");
    assert_eq!(r1.trades.len(), r2.trades.len());

    let cb = r1.cost_breakdown.as_ref().unwrap();
    assert!(cb.ledger_reconciled, "ledger diff {}", cb.ledger_diff);
    assert!(cb.total_fees > 0.0);
    assert!(cb.total_spread_cost >= 0.0);

    let sens = run_cost_sensitivity(&spec, &bars, None, &cfg).unwrap();
    assert_eq!(sens.len(), 3);
    assert!(sens[2].net_pnl <= sens[0].net_pnl + 1e-6);

    // Reject unknown strategy kind
    assert!(builtin_strategy("unknown-magic-strategy").is_err());
}

proptest! {
    #[test]
    fn higher_fees_never_increase_final_equity(extra_fee in 5.0f64..60.0f64) {
        let id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let bars: Vec<Bar> = (0..80)
            .map(|i| {
                let c = 40_000.0 + (i as f64 * 0.25).sin() * 2_000.0 + i as f64 * 40.0;
                let d = Decimal::from_f64_retain(c).unwrap();
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::D1,
                    open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                    close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                    open: d,
                    high: d,
                    low: d,
                    close: d,
                    volume: Decimal::from(100),
                    volume_kind: VolumeKind::ExchangeVolume,
                    provider_id: "binance".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
                }
            })
            .collect();
        let mut spec = builtin_strategy("sma-cross").unwrap();
        spec.fast_period = 5;
        spec.slow_period = 15;
        let low_cfg = QuantBacktestConfig {
            override_fee_bps: Some(0.0),
            override_slippage_bps: Some(0.0),
            ..Default::default()
        };
        let high_cfg = QuantBacktestConfig {
            override_fee_bps: Some(extra_fee),
            override_slippage_bps: Some(0.0),
            ..Default::default()
        };
        let r_low = run_quant_backtest(&spec, &bars, None, &low_cfg).unwrap();
        let r_high = run_quant_backtest(&spec, &bars, None, &high_cfg).unwrap();
        prop_assert!(r_high.equity_curve.last().unwrap().equity <= r_low.equity_curve.last().unwrap().equity + 1e-6);
    }
}
