use market_plus_application::MarketPlusEngine;
use market_plus_backtest::{run_walk_forward_backtest, BacktestConfig};
use market_plus_domain::{AssetClass, Bar, InstrumentId, Interval, VolumeKind};
use market_plus_indicators::compute_bundle;
use market_plus_strategy::StrategySpec;
use rust_decimal::Decimal;
use std::time::Instant;

fn synthetic_bars(n: usize) -> Vec<Bar> {
    let iid = InstrumentId::new("BENCH", "SYNTH", AssetClass::Equity, "IDR").unwrap();
    (0..n)
        .map(|i| {
            let c = 5000.0 + (i as f64 * 0.03).sin() * 400.0 + (i as f64) * 0.5;
            Bar {
                instrument_id: iid.clone(),
                interval: Interval::D1,
                open_ts: 1_600_000_000_000 + (i as i64) * 86_400_000,
                close_ts: 1_600_000_000_000 + ((i + 1) as i64) * 86_400_000 - 1,
                open: Decimal::from_f64_retain(c - 5.0).unwrap(),
                high: Decimal::from_f64_retain(c + 15.0).unwrap(),
                low: Decimal::from_f64_retain(c - 15.0).unwrap(),
                close: Decimal::from_f64_retain(c).unwrap(),
                volume: Decimal::from(100_000),
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "benchmark_fixture".into(),
                revision: 1,
                is_final: true,
                received_ts: 1_600_000_000_000 + ((i + 1) as i64) * 86_400_000,
            }
        })
        .collect()
}

fn p50_p95(mut samples_us: Vec<u128>) -> (f64, f64) {
    samples_us.sort_unstable();
    let n = samples_us.len();
    let p50 = samples_us[n / 2] as f64 / 1000.0;
    let p95 = samples_us[(n * 95) / 100] as f64 / 1000.0;
    (p50, p95)
}

fn main() {
    let bars_10k = synthetic_bars(10_000);
    let mut ind_times = Vec::with_capacity(20);
    for _ in 0..20 {
        let t0 = Instant::now();
        let _ = compute_bundle(&bars_10k).unwrap();
        ind_times.push(t0.elapsed().as_micros());
    }
    let (ind_p50, ind_p95) = p50_p95(ind_times);
    println!("INDICATORS_10K_BUNDLE_MS p50={ind_p50:.3} p95={ind_p95:.3}");

    let engine = MarketPlusEngine::open_in_memory().unwrap();
    let iid = bars_10k[0].instrument_id.clone();
    engine
        .store
        .upsert_instrument(&market_plus_domain::Instrument {
            id: iid.clone(),
            name: "Benchmark Synthetic".into(),
            tick_size: Decimal::from(5),
            lot_size: Decimal::from(100),
            timezone: "UTC".into(),
            sector: None,
            active: true,
        })
        .unwrap();
    let t_ins = Instant::now();
    engine.store.upsert_bars(&bars_10k).unwrap();
    let ins_ms = t_ins.elapsed().as_secs_f64() * 1000.0;
    println!("SQLITE_10K_UPSERT_MS={ins_ms:.3}");

    let mut q_times = Vec::with_capacity(20);
    for _ in 0..20 {
        let t0 = Instant::now();
        let got = engine.get_bars(&iid, Interval::D1, None, 10_000).unwrap();
        assert_eq!(got.len(), 10_000);
        q_times.push(t0.elapsed().as_micros());
    }
    let (q_p50, q_p95) = p50_p95(q_times);
    println!("SQLITE_10K_QUERY_MS p50={q_p50:.3} p95={q_p95:.3}");

    let bars_5y = synthetic_bars(1260);
    let spec = StrategySpec::default();
    let cfg = BacktestConfig::default();
    let mut bt_times = Vec::with_capacity(10);
    for _ in 0..10 {
        let t0 = Instant::now();
        let _ = run_walk_forward_backtest(&spec, &bars_5y, &cfg).unwrap();
        bt_times.push(t0.elapsed().as_micros());
    }
    let (bt_p50, bt_p95) = p50_p95(bt_times);
    println!("BACKTEST_5Y_WALK_FORWARD_MS p50={bt_p50:.3} p95={bt_p95:.3}");
}
