use market_plus_application::MarketPlusEngine;
use market_plus_domain::{sha256_hex, AssetClass, Drawing, DrawingAnchor, InstrumentId, Interval};
use rust_decimal::Decimal;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::str::FromStr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("LIVE_REALITY_GATE").as_deref() != Ok("1") {
        println!("Skipping live daily-driver acceptance (set LIVE_REALITY_GATE=1 to run).");
        return Ok(());
    }

    let tmp_dir = std::env::temp_dir().join(format!(
        "mp-dd-accept-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    ));
    fs::create_dir_all(&tmp_dir)?;
    let db_path = tmp_dir.join("daily_driver.sqlite");

    let mut symbol_reports: Vec<Value> = Vec::new();
    let mut failures: Vec<String> = Vec::new();

    {
        let engine = MarketPlusEngine::open_in_file_or_mem(&db_path)?;

        // 1. Dynamic global search checks (local + provider catalogs)
        let search_sol = engine
            .search_instruments("SOLUSDT", Some(AssetClass::Crypto))
            .await?;
        let search_bmri = engine
            .search_instruments("BMRI", Some(AssetClass::Equity))
            .await?;
        let search_audjpy = engine
            .search_instruments("AUDJPY", Some(AssetClass::Fx))
            .await?;

        println!(
            "Search coverage: SOLUSDT={}, BMRI={}, AUDJPY={}",
            search_sol.len(),
            search_bmri.len(),
            search_audjpy.len()
        );

        let idx_targets = [
            ("BBCA", AssetClass::Equity, Interval::D1, "6M"),
            ("BMRI", AssetClass::Equity, Interval::D1, "6M"),
            ("BBRI", AssetClass::Equity, Interval::D1, "6M"),
            ("BBNI", AssetClass::Equity, Interval::D1, "6M"),
            ("TLKM", AssetClass::Equity, Interval::D1, "6M"),
            ("IHSG", AssetClass::Index, Interval::D1, "6M"),
        ];

        for (sym, ac, iv, range_code) in idx_targets {
            let iid = InstrumentId::new("IDX", sym, ac, "IDR")?;
            let bars_res = engine
                .refresh_bars_range(&iid, iv, Some(range_code), 250)
                .await;
            let quote_res = engine.fetch_live_quote(&iid).await;
            match (bars_res, quote_res) {
                (Ok(bars), Ok(q)) if !bars.is_empty() && q.price > 0.0 => {
                    symbol_reports.push(json!({
                        "group": "IDX",
                        "symbol": sym,
                        "key": iid.canonical_key(),
                        "bars": bars.len(),
                        "last_close": bars.last().map(|b| b.close.to_string()),
                        "quote_price": q.price,
                        "provider": q.provider_id,
                        "market_state": q.market_state,
                        "as_of_ts": q.as_of_ts,
                    }));
                }
                (b, q) => {
                    let msg = format!(
                        "IDX {}: bars={:?}, quote={:?}",
                        sym,
                        b.as_ref().map(|v| v.len()),
                        q
                    );
                    failures.push(msg.clone());
                    symbol_reports.push(json!({"group": "IDX", "symbol": sym, "error": msg}));
                }
            }
        }

        let crypto_targets = [
            "XRPUSDT", "SOLUSDT", "TRXUSDT", "DOGEUSDT", "BTCUSDT", "ETHUSDT", "LTCUSDT", "BNBUSDT",
        ];
        for sym in crypto_targets {
            let iid = InstrumentId::new("BINANCE", sym, AssetClass::Crypto, "USDT")?;
            let iv = if sym == "SOLUSDT" {
                Interval::M30
            } else {
                Interval::H4
            };
            let bars_res = engine.refresh_bars_range(&iid, iv, Some("1M"), 200).await;
            let quote1 = engine.fetch_live_quote(&iid).await;
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            let quote2 = engine.fetch_live_quote(&iid).await;
            match (bars_res, quote1, quote2) {
                (Ok(bars), Ok(q1), Ok(q2))
                    if !bars.is_empty() && q1.price > 0.0 && q2.price > 0.0 =>
                {
                    symbol_reports.push(json!({
                        "group": "CRYPTO",
                        "symbol": sym,
                        "key": iid.canonical_key(),
                        "interval": iv.as_str(),
                        "bars": bars.len(),
                        "quote1_price": q1.price,
                        "quote2_price": q2.price,
                        "quote2_retrieved_ts": q2.retrieved_ts,
                        "provider": q2.provider_id,
                        "market_state": q2.market_state,
                    }));
                }
                (b, q1, q2) => {
                    let msg = format!(
                        "CRYPTO {}: bars={:?}, q1={:?}, q2={:?}",
                        sym,
                        b.as_ref().map(|v| v.len()),
                        q1,
                        q2
                    );
                    failures.push(msg.clone());
                    symbol_reports.push(json!({"group": "CRYPTO", "symbol": sym, "error": msg}));
                }
            }
        }

        let fx_targets = [
            ("AUDJPY", "JPY"),
            ("USDJPY", "JPY"),
            ("EURUSD", "USD"),
            ("GBPUSD", "USD"),
            ("AUDUSD", "USD"),
            ("USDIDR", "IDR"),
        ];
        for (sym, qc) in fx_targets {
            let iid = InstrumentId::new("FX_REF", sym, AssetClass::Fx, qc)?;
            let bars_res = engine
                .refresh_bars_range(&iid, Interval::M5, Some("5D"), 200)
                .await;
            let quote_res = engine.fetch_live_quote(&iid).await;
            match (bars_res, quote_res) {
                (Ok(bars), Ok(q)) if !bars.is_empty() && q.price > 0.0 => {
                    symbol_reports.push(json!({
                        "group": "FOREX",
                        "symbol": sym,
                        "key": iid.canonical_key(),
                        "bars": bars.len(),
                        "quote_price": q.price,
                        "provider": q.provider_id,
                        "market_state": q.market_state,
                    }));
                }
                (b, q) => {
                    let msg = format!(
                        "FX {}: bars={:?}, quote={:?}",
                        sym,
                        b.as_ref().map(|v| v.len()),
                        q
                    );
                    failures.push(msg.clone());
                    symbol_reports.push(json!({"group": "FOREX", "symbol": sym, "error": msg}));
                }
            }
        }

        // Persist drawings across multiple tools & verify symbol isolation
        let bmri_id = InstrumentId::new("IDX", "BMRI", AssetClass::Equity, "IDR")?;
        let sol_id = InstrumentId::new("BINANCE", "SOLUSDT", AssetClass::Crypto, "USDT")?;
        let d_bmri = Drawing {
            id: "dd-accept-bmri-channel".into(),
            instrument_id: bmri_id.clone(),
            interval: Interval::D1,
            workspace_id: "default".into(),
            drawing_type: "channel".into(),
            anchors: vec![
                DrawingAnchor {
                    ts: 1_790_000_000_000,
                    price: Decimal::from_str("6100").unwrap(),
                },
                DrawingAnchor {
                    ts: 1_791_000_000_000,
                    price: Decimal::from_str("6450").unwrap(),
                },
                DrawingAnchor {
                    ts: 1_791_000_000_000,
                    price: Decimal::from_str("6250").unwrap(),
                },
            ],
            style_json: json!({"color": "#38BDF8", "width": 2}),
            note: Some("BMRI support channel".into()),
            locked: false,
            hidden: false,
            z_order: 1,
            revision: 1,
            updated_ts: 1_796_550_000_000,
        };
        let d_sol = Drawing {
            id: "dd-accept-sol-fib".into(),
            instrument_id: sol_id.clone(),
            interval: Interval::M30,
            workspace_id: "default".into(),
            drawing_type: "fib".into(),
            anchors: vec![
                DrawingAnchor {
                    ts: 1_796_400_000_000,
                    price: Decimal::from_str("135.20").unwrap(),
                },
                DrawingAnchor {
                    ts: 1_796_500_000_000,
                    price: Decimal::from_str("149.80").unwrap(),
                },
            ],
            style_json: json!({"color": "#F59E0B", "width": 2}),
            note: None,
            locked: true,
            hidden: false,
            z_order: 1,
            revision: 1,
            updated_ts: 1_796_550_000_000,
        };
        engine.save_drawing(&d_bmri)?;
        engine.save_drawing(&d_sol)?;
    }

    // Reopen DB after restart and verify isolated persistence
    let reopened = MarketPlusEngine::open_in_file_or_mem(&db_path)?;
    let bmri_id = InstrumentId::new("IDX", "BMRI", AssetClass::Equity, "IDR")?;
    let sol_id = InstrumentId::new("BINANCE", "SOLUSDT", AssetClass::Crypto, "USDT")?;
    let xrp_id = InstrumentId::new("BINANCE", "XRPUSDT", AssetClass::Crypto, "USDT")?;
    let bmri_drawings = reopened.list_drawings(&bmri_id, Some(Interval::D1))?;
    let sol_drawings = reopened.list_drawings(&sol_id, Some(Interval::M30))?;
    let xrp_drawings = reopened.list_drawings(&xrp_id, None)?;
    assert_eq!(bmri_drawings.len(), 1);
    assert_eq!(bmri_drawings[0].drawing_type, "channel");
    assert_eq!(sol_drawings.len(), 1);
    assert_eq!(sol_drawings[0].drawing_type, "fib");
    assert!(
        xrp_drawings.is_empty(),
        "Drawings must never bleed across symbols"
    );

    let out_path = Path::new("docs/reality/evidence/daily_driver_acceptance.json");
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let summary = json!({
        "generated_at_ms": chrono::Utc::now().timestamp_millis(),
        "symbols_verified": symbol_reports.len(),
        "failures_count": failures.len(),
        "failures": failures,
        "drawing_persistence_isolated": true,
        "reports": symbol_reports,
    });
    let pretty = serde_json::to_string_pretty(&summary)?;
    let digest = sha256_hex(pretty.as_bytes());
    fs::write(out_path, &pretty)?;
    let _ = fs::remove_dir_all(&tmp_dir);

    println!(
        "Daily Driver Acceptance: {} symbols checked, {} failures, sha256={}",
        summary["symbols_verified"],
        failures.len(),
        digest
    );
    if !failures.is_empty() {
        return Err(format!(
            "Live acceptance had {} failures: {:?}",
            failures.len(),
            failures
        )
        .into());
    }
    Ok(())
}

trait OpenHelper {
    fn open_in_file_or_mem(
        path: &Path,
    ) -> Result<MarketPlusEngine, market_plus_domain::MarketError>;
}
impl OpenHelper for MarketPlusEngine {
    fn open_in_file_or_mem(
        path: &Path,
    ) -> Result<MarketPlusEngine, market_plus_domain::MarketError> {
        MarketPlusEngine::open_with_secrets(
            Some(path),
            std::sync::Arc::new(market_plus_market_data::OsSecretStore::default()),
        )
    }
}
