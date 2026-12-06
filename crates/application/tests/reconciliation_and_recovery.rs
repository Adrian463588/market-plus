use market_plus_application::MarketPlusEngine;
use market_plus_domain::{
    AssetClass, Bar, Drawing, DrawingAnchor, Instrument, InstrumentId, Interval,
    MarketDataProvider, MarketError, OrderBookSnapshot, SecretStore, VolumeKind,
};
use market_plus_flow::{analyze_crypto_microstructure, TradePrint};
use market_plus_market_data::{
    AggTrade, InMemorySecretStore, ProviderRateBudget, TwelveDataFxProvider,
};
use market_plus_storage::RecommendationEntry;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[test]
fn readonly_key_validation_and_rate_budget_recovery() {
    let engine = MarketPlusEngine::open_in_memory().unwrap();
    assert!(matches!(
        engine.set_provider_credential("oanda_v20_api_key", "perm=trade"),
        Err(MarketError::Unauthorized(_))
    ));
    assert!(matches!(
        engine.set_provider_credential("idx_licensed_api_key", "allow_withdraw"),
        Err(MarketError::Unauthorized(_))
    ));
    engine
        .set_provider_credential("twelvedata_api_key", "td_readonly_safe_123")
        .unwrap();

    let budget = ProviderRateBudget::new(2);
    let t0 = 1_700_000_000_000i64;
    assert!(budget.try_acquire_at("twelvedata_fx", t0).is_ok());
    assert!(budget.try_acquire_at("twelvedata_fx", t0 + 100).is_ok());
    assert!(matches!(
        budget.try_acquire_at("twelvedata_fx", t0 + 200),
        Err(MarketError::RateLimited(_))
    ));
    // Sliding 60-second window recovers cleanly once expired.
    assert!(budget.try_acquire_at("twelvedata_fx", t0 + 61_000).is_ok());
}

#[tokio::test]
async fn invalid_provider_key_http_401_and_offline_preserve_cached_sqlite_state() {
    let engine = MarketPlusEngine::open_in_memory().unwrap();
    let eurusd = InstrumentId::new("FX_REF", "EURUSD", AssetClass::Fx, "USD").unwrap();
    engine
        .store
        .upsert_instrument(&Instrument {
            id: eurusd.clone(),
            name: "Euro / US Dollar".into(),
            tick_size: Decimal::new(1, 5),
            lot_size: Decimal::from(1000),
            timezone: "UTC".into(),
            sector: Some("Major FX".into()),
            active: true,
        })
        .unwrap();
    let base_ts = 1_700_000_000_000i64;
    let bars: Vec<Bar> = (0..10)
        .map(|i| {
            let open_ts = base_ts + i * 300_000;
            let px = Decimal::new(10800 + i * 5, 4);
            Bar {
                instrument_id: eurusd.clone(),
                interval: Interval::M5,
                open_ts,
                close_ts: open_ts + 299_999,
                open: px,
                high: px + Decimal::new(4, 4),
                low: px - Decimal::new(4, 4),
                close: px + Decimal::new(2, 4),
                volume: Decimal::ZERO,
                volume_kind: VolumeKind::Unavailable,
                provider_id: "fx_reference".into(),
                revision: 1,
                is_final: true,
                received_ts: open_ts + 300_000,
            }
        })
        .collect();
    engine.store.upsert_bars(&bars).unwrap();

    let drawing = Drawing {
        id: "dr-preserve-1".into(),
        instrument_id: eurusd.clone(),
        interval: Interval::M5,
        workspace_id: "default".into(),
        drawing_type: "hline".into(),
        anchors: vec![DrawingAnchor {
            ts: base_ts,
            price: Decimal::new(10820, 4),
        }],
        style_json: serde_json::json!({"color": "#3455A4"}),
        note: Some("Preserved across HTTP 401".into()),
        locked: false,
        hidden: false,
        z_order: 1,
        revision: 1,
        updated_ts: base_ts + 100,
    };
    engine.store.save_drawing(&drawing).unwrap();

    engine
        .store
        .log_recommendation(&RecommendationEntry {
            id: "rec-preserve-1".into(),
            signal_id: "sig-preserve-1".into(),
            instrument_id: eurusd.clone(),
            interval: Interval::M5,
            provider_id: "fx_reference".into(),
            venue: "FX".into(),
            rule_version: "ma_alignment_v1@2.0.0".into(),
            direction: "buy".into(),
            score: 55,
            entry_low: 1.0800,
            entry_high: 1.0810,
            stop_loss: 1.0770,
            tp1: 1.0840,
            tp2: 1.0870,
            horizon: "6_bars".into(),
            issued_as_of_ts: base_ts + 300_000,
            retrieved_ts: base_ts + 300_001,
            freshness_state: "LIVE".into(),
            rationale: "Recovery preservation test".into(),
        })
        .unwrap();

    // Ephemeral loopback server returning HTTP 401 Unauthorized (simulates expired/invalid API key).
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let srv = tokio::spawn(async move {
        if let Ok(Ok((mut sock, _))) =
            tokio::time::timeout(std::time::Duration::from_secs(5), listener.accept()).await
        {
            let mut buf = [0u8; 512];
            let _ = sock.read(&mut buf).await;
            let body = r#"{"code":401,"message":"Invalid API key"}"#;
            let resp = format!(
                "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = sock.write_all(resp.as_bytes()).await;
            let _ = sock.shutdown().await;
        }
    });

    let secrets = Arc::new(InMemorySecretStore::default());
    secrets
        .set_secret("twelvedata_api_key", "td_readonly_expired_key")
        .unwrap();
    let td_401 = TwelveDataFxProvider::with_base_url(secrets.clone(), format!("http://{addr}"));
    let err_401 = td_401
        .fetch_history(&eurusd, Interval::M5, 10)
        .await
        .unwrap_err();
    srv.abort();
    assert!(matches!(err_401, MarketError::Internal(ref m) if m.contains("401")));
    assert!(!td_401.status().healthy);

    // Closed ephemeral port simulates network outage / offline failure.
    let closed_listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let closed_port = closed_listener.local_addr().unwrap().port();
    drop(closed_listener);
    let td_offline =
        TwelveDataFxProvider::with_base_url(secrets, format!("http://127.0.0.1:{closed_port}"));
    let err_offline = td_offline
        .fetch_history(&eurusd, Interval::M5, 10)
        .await
        .unwrap_err();
    assert!(matches!(err_offline, MarketError::Offline(_)));
    assert!(!td_offline.status().healthy);

    // Previously stored SQLite bars, drawings, and recommendation journal remain intact.
    assert_eq!(
        engine
            .get_bars(&eurusd, Interval::M5, None, 20)
            .unwrap()
            .len(),
        10
    );
    let saved_drawings = engine.store.list_drawings(&eurusd, None).unwrap();
    assert_eq!(saved_drawings.len(), 1);
    assert_eq!(saved_drawings[0].id, "dr-preserve-1");
    let recs = engine
        .store
        .list_recommendations(Some(&eurusd), 10)
        .unwrap();
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].entry.id, "rec-preserve-1");
}

#[tokio::test]
#[ignore = "requires live Binance Vision / Gate.io Spot connection"]
async fn live_crypto_cvd_and_depth_reconcile_against_raw_venue_payload() {
    let engine = MarketPlusEngine::open_in_memory().unwrap();
    let btc = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();

    let (bars, order_book, raw_trades, venue_label): (
        Vec<Bar>,
        OrderBookSnapshot,
        Vec<AggTrade>,
        &str,
    ) = match engine.binance.fetch_history(&btc, Interval::H4, 80).await {
        Ok(b) => {
            let ob = engine.binance.fetch_order_book(&btc, 50).await;
            let tr = engine.binance.fetch_agg_trades(&btc, 300).await;
            match (ob, tr) {
                (Ok(book), Ok(trades)) => (b, book, trades, "binance_public"),
                _ => {
                    let gb = engine
                        .gate_spot
                        .fetch_history(&btc, Interval::H4, 80)
                        .await
                        .unwrap();
                    let gob = engine.gate_spot.fetch_order_book(&btc, 50).await.unwrap();
                    let gtr = engine.gate_spot.fetch_agg_trades(&btc, 300).await.unwrap();
                    (gb, gob, gtr, "gate_spot")
                }
            }
        }
        Err(_) => {
            let gb = engine
                .gate_spot
                .fetch_history(&btc, Interval::H4, 80)
                .await
                .unwrap();
            let gob = engine.gate_spot.fetch_order_book(&btc, 50).await.unwrap();
            let gtr = engine.gate_spot.fetch_agg_trades(&btc, 300).await.unwrap();
            (gb, gob, gtr, "gate_spot")
        }
    };

    assert!(!bars.is_empty());
    assert!(!order_book.bids.is_empty() && !order_book.asks.is_empty());
    assert!(!raw_trades.is_empty());

    let persisted_rows = engine
        .store
        .save_orderbook_snapshot("t08-reconcile", &order_book)
        .unwrap();
    assert!(persisted_rows > 0);
    assert!(engine.store.count_orderbook_events(&btc).unwrap() >= persisted_rows);

    let mut ref_buy = 0.0f64;
    let mut ref_sell = 0.0f64;
    for t in &raw_trades {
        if t.is_buyer_maker {
            ref_sell += t.qty;
        } else {
            ref_buy += t.qty;
        }
    }
    let ref_cvd = ((ref_buy - ref_sell) * 1000.0).round() / 1000.0;
    let ref_bid_depth_raw: f64 = order_book
        .bids
        .iter()
        .map(|lvl| lvl.quantity.to_f64().unwrap_or(0.0))
        .sum();
    let ref_ask_depth_raw: f64 = order_book
        .asks
        .iter()
        .map(|lvl| lvl.quantity.to_f64().unwrap_or(0.0))
        .sum();
    let ref_bid_depth = (ref_bid_depth_raw * 1000.0).round() / 1000.0;
    let ref_ask_depth = (ref_ask_depth_raw * 1000.0).round() / 1000.0;
    let ref_imbalance = (((ref_bid_depth_raw - ref_ask_depth_raw)
        / (ref_bid_depth_raw + ref_ask_depth_raw))
        * 10_000.0)
        .round()
        / 10_000.0;

    let prints: Vec<TradePrint> = raw_trades
        .iter()
        .map(|t| TradePrint {
            price: t.price,
            qty: t.qty,
            is_buyer_maker: t.is_buyer_maker,
        })
        .collect();
    let as_of = chrono::Utc::now().to_rfc3339();
    let analysis =
        analyze_crypto_microstructure("BTCUSDT", &as_of, &bars, &order_book, &prints, None)
            .unwrap();

    assert_eq!(analysis.trade_count, raw_trades.len());
    let computed_cvd = analysis
        .cvd_net
        .expect("cvd_net present for non-empty trades");
    assert!(
        (computed_cvd - ref_cvd).abs() < 1e-6,
        "CVD mismatch: computed={computed_cvd} ref={ref_cvd}"
    );
    assert!(
        (analysis.bid_depth_total - ref_bid_depth).abs() < 1e-9,
        "Bid depth mismatch"
    );
    assert!(
        (analysis.ask_depth_total - ref_ask_depth).abs() < 1e-9,
        "Ask depth mismatch"
    );
    assert!(
        (analysis.orderbook_imbalance - ref_imbalance).abs() < 1e-9,
        "Orderbook imbalance mismatch: computed={} ref={ref_imbalance}",
        analysis.orderbook_imbalance
    );

    let evidence_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("dist")
        .join("sprint-12")
        .join("evidence");
    std::fs::create_dir_all(&evidence_dir).unwrap();
    let report = serde_json::json!({
        "symbol": "BTCUSDT",
        "venue": venue_label,
        "as_of": as_of,
        "orderbook_sequence": order_book.sequence,
        "persisted_depth_rows": persisted_rows,
        "trade_count": raw_trades.len(),
        "ref_buy_aggressor_vol": ref_buy,
        "ref_sell_aggressor_vol": ref_sell,
        "ref_cvd_net": ref_cvd,
        "computed_cvd_net": computed_cvd,
        "ref_bid_depth": ref_bid_depth,
        "ref_ask_depth": ref_ask_depth,
        "ref_imbalance": ref_imbalance,
        "computed_imbalance": analysis.orderbook_imbalance,
        "cvd_abs_diff": (computed_cvd - ref_cvd).abs(),
        "imbalance_abs_diff": (analysis.orderbook_imbalance - ref_imbalance).abs(),
    });
    std::fs::write(
        evidence_dir.join("t08_crypto_flow_reconciliation.json"),
        serde_json::to_string_pretty(&report).unwrap(),
    )
    .unwrap();
    println!("T08 reconciliation written: {report}");
}
