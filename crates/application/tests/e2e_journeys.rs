use market_plus_application::MarketPlusEngine;
use market_plus_backtest::BacktestConfig;
use market_plus_domain::{
    AssetClass, Instrument, InstrumentId, Interval, OrderSide, PaperOrderStatus, SignalDirection,
};
use market_plus_fundamentals::PeerSnapshot;
use market_plus_strategy::StrategySpec;
use rust_decimal::Decimal;
use std::path::PathBuf;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests")
        .join("fixtures")
}

#[tokio::test]
async fn e2e_idx_research_signal_event_study_and_grounded_report() {
    let engine = MarketPlusEngine::open_in_memory().unwrap();
    let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
    let dir = fixtures_dir();

    let bar_count = engine
        .import_idx_ohlcv_csv(&bbca, &dir.join("idx_bbca_ohlcv.csv"))
        .unwrap();
    assert_eq!(bar_count, 90);

    // Register TLKM before constituent import so FK is satisfied
    engine
        .store
        .upsert_instrument(&Instrument {
            id: InstrumentId::new("IDX", "TLKM", AssetClass::Equity, "IDR").unwrap(),
            name: "Telkom Indonesia (Persero) Tbk".into(),
            tick_size: Decimal::from(10),
            lot_size: Decimal::from(100),
            timezone: "Asia/Jakarta".into(),
            sector: Some("Telecom".into()),
            active: true,
        })
        .unwrap();

    let bf_count = engine
        .import_idx_broker_csv(&bbca, &dir.join("idx_bbca_broker.csv"))
        .unwrap();
    assert_eq!(bf_count, 5);

    let filing_id = engine
        .import_idx_filing_json(&bbca, &dir.join("idx_bbca_filing.json"))
        .unwrap();
    assert_eq!(filing_id, "fil-bbca-2026q3-synth");

    let constit_count = engine
        .import_idx_constituents_csv("LQ45", &dir.join("idx_lq45_constituents.csv"))
        .unwrap();
    assert_eq!(constit_count, 4);

    // Enriched indicators bundle
    let ind = engine
        .calculate_indicators(&bbca, Interval::D1, 100)
        .unwrap();
    assert!(ind.contains_key("alma20"));
    assert!(ind.contains_key("kama10"));
    assert!(ind.contains_key("lsma20"));
    assert!(ind.contains_key("supertrend"));
    assert!(ind.contains_key("bb_pct_b"));
    assert!(ind["alma20"].last().unwrap().is_some());

    // Bandarmology skew/score + 5/10/20d event study
    let flow = engine.get_broker_flow(&bbca, None, 5).unwrap();
    assert!(flow.bandarmology_score > 0.0);
    assert!(flow.skew_top3 > 0.0);
    let es = engine
        .broker_flow_event_study(&bbca, Interval::D1, &[10, 20, 30])
        .unwrap();
    assert_eq!(es.horizons.len(), 3);
    assert_eq!(es.horizons[0].sample_count, 3);

    // Fundamentals + banking ratios + peer ranking
    let funds = engine
        .get_fundamentals(&bbca, None, Some(123_275_000_000.0))
        .unwrap();
    assert_eq!(funds.len(), 1);
    assert!(funds[0].ratios.balance_sheet_reconciled);
    assert_eq!(funds[0].ratios.ldr_pct, Some(74.5));
    assert_eq!(funds[0].ratios.casa_pct, Some(81.2));
    assert!(funds[0].ratios.cash_flow_quality.unwrap() > 1.0);

    let ranked = engine.rank_fundamental_peers(&[PeerSnapshot {
        symbol: "BBCA".into(),
        sector: "Banking".into(),
        ratios: funds[0].ratios.clone(),
    }]);
    assert_eq!(ranked.len(), 1);

    // Deterministic signal + immutable DB trigger enforcement + grounded report
    let sig = engine
        .evaluate_signal(
            &bbca,
            Interval::D1,
            &StrategySpec::default(),
            None,
            365 * 86_400_000,
        )
        .unwrap();
    assert_eq!(sig.direction, SignalDirection::Buy);
    assert!(engine
        .store
        .attempt_signal_mutation_for_test(&sig.id)
        .is_err());

    let exp = engine
        .explain_grounded(&bbca, Interval::D1, "NIM CAR profit", "en")
        .await
        .unwrap();
    let md = engine
        .export_analyst_report("md", &sig, &exp, "sha256:fixture")
        .unwrap();
    assert!(md.contains(&sig.strategy_version));
    assert!(md.contains("IDX:BBCA:equity:IDR"));
    assert!(md.contains("Simulated Only"));
}

#[test]
fn e2e_alerts_backtest_reproducibility_and_paper_kill_switch() {
    let engine = MarketPlusEngine::open_in_memory().unwrap();
    let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
    engine
        .import_idx_ohlcv_csv(&bbca, &fixtures_dir().join("idx_bbca_ohlcv.csv"))
        .unwrap();

    // Alert CRUD + evaluation
    let r1 = engine
        .create_alert_rule(&bbca, "price_above", 10500.0)
        .unwrap();
    let r2 = engine.create_alert_rule(&bbca, "rsi_above", 50.0).unwrap();
    let triggers = engine.evaluate_alerts(&bbca, Interval::D1).unwrap();
    assert_eq!(triggers.len(), 2);
    assert!(engine.delete_alert_rule(&r1.id).unwrap());
    assert!(engine.delete_alert_rule(&r2.id).unwrap());

    // Seeded walk-forward backtest determinism
    let cfg = BacktestConfig {
        seed: 777,
        ..BacktestConfig::default()
    };
    let rep1 = engine
        .run_backtest(&bbca, Interval::D1, &StrategySpec::default(), &cfg)
        .unwrap();
    let rep2 = engine
        .run_backtest(&bbca, Interval::D1, &StrategySpec::default(), &cfg)
        .unwrap();
    assert!(rep1.simulated);
    assert_eq!(rep1.dataset_hash, rep2.dataset_hash);
    assert_eq!(rep1.trades.len(), rep2.trades.len());

    // Simulated paper execution + Kill Switch enforcement
    let ok_ord = engine
        .paper_submit(
            "e2e-k1",
            &bbca,
            OrderSide::Buy,
            Decimal::from(100),
            Decimal::from(10700),
            false,
        )
        .unwrap();
    assert!(ok_ord.simulated);
    assert_eq!(ok_ord.status, PaperOrderStatus::Filled);

    engine.paper_kill_switch(true).unwrap();
    let blocked = engine
        .paper_submit(
            "e2e-k2",
            &bbca,
            OrderSide::Buy,
            Decimal::from(100),
            Decimal::from(10700),
            false,
        )
        .unwrap();
    assert_eq!(blocked.status, PaperOrderStatus::Rejected);
    assert!(blocked
        .rejection_reason
        .unwrap_or_default()
        .contains("Kill Switch"));
}
