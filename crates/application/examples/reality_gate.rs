use market_plus_application::MarketPlusEngine;
use market_plus_domain::{sha256_hex, AssetClass, InstrumentId, Interval};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("LIVE_REALITY_GATE").as_deref() != Ok("1") {
        println!("Skipping live network reality gate (set LIVE_REALITY_GATE=1 to run).");
        return Ok(());
    }

    let engine = MarketPlusEngine::open_in_memory()?;
    let out_path = Path::new("docs/reality/evidence/reality_gate_summary.json");
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut provider_checks = Vec::new();
    for pid in [
        "binance_public",
        "gate_spot",
        "gate_futures_usdt",
        "yahoo_public",
        "fx_reference",
        "alternative_fng",
    ] {
        let status = engine.test_provider_connection(pid).await?;
        provider_checks.push(status);
    }

    let equities = ["BBCA", "TLKM"];
    let mut equity_results = Vec::new();
    for sym in equities {
        let iid = InstrumentId::new("IDX", sym, AssetClass::Equity, "IDR")?;
        let report = engine.analyze_equity_live(&iid).await?;
        let bars = engine.get_bars(&iid, Interval::D1, None, 150)?;
        let indicators = engine.calculate_indicators(&iid, Interval::D1, 150)?;
        let raw_json = serde_json::to_string(&report)?;
        equity_results.push(json!({
            "symbol": sym,
            "sha256": sha256_hex(raw_json.as_bytes()),
            "report": report,
            "bars_tail": bars.iter().rev().take(60).cloned().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>(),
            "indicators_tail": {
                "sma7": indicators.get("sma7").and_then(|v| v.last().copied().flatten()),
                "sma20": indicators.get("sma20").and_then(|v| v.last().copied().flatten()),
                "sma30": indicators.get("sma30").and_then(|v| v.last().copied().flatten()),
                "sma50": indicators.get("sma50").and_then(|v| v.last().copied().flatten()),
                "rsi14": indicators.get("rsi14").and_then(|v| v.last().copied().flatten()),
                "macd_line": indicators.get("macd_line").and_then(|v| v.last().copied().flatten()),
                "macd_signal": indicators.get("macd_signal").and_then(|v| v.last().copied().flatten()),
                "bb_upper": indicators.get("bb_upper").and_then(|v| v.last().copied().flatten()),
                "bb_lower": indicators.get("bb_lower").and_then(|v| v.last().copied().flatten()),
            },
            "bars_for_check": bars,
        }));
    }

    let cryptos = ["LTCUSDT", "BNBUSDT", "ETHUSDT"];
    let mut crypto_results = Vec::new();
    for sym in cryptos {
        let iid = InstrumentId::new("BINANCE", sym, AssetClass::Crypto, "USDT")?;
        let flow = engine.analyze_crypto_microstructure_live(&iid).await?;
        let bars = engine.get_bars(&iid, Interval::H4, None, 150)?;
        let indicators = engine.calculate_indicators(&iid, Interval::H4, 150)?;
        let raw_json = serde_json::to_string(&flow)?;
        crypto_results.push(json!({
            "symbol": sym,
            "sha256": sha256_hex(raw_json.as_bytes()),
            "analysis": flow,
            "indicators_tail": {
                "sma7": indicators.get("sma7").and_then(|v| v.last().copied().flatten()),
                "sma30": indicators.get("sma30").and_then(|v| v.last().copied().flatten()),
                "sma50": indicators.get("sma50").and_then(|v| v.last().copied().flatten()),
                "rsi14": indicators.get("rsi14").and_then(|v| v.last().copied().flatten()),
            },
            "bars_for_check": bars,
        }));
    }

    let fx_pairs = [("USDJPY", "JPY"), ("EURUSD", "USD")];
    let mut fx_results = Vec::new();
    for (sym, quote) in fx_pairs {
        let iid = InstrumentId::new("FX_REF", sym, AssetClass::Fx, quote)?;
        let fx = engine.analyze_forex_m5_live(&iid).await?;
        let bars = engine.get_bars(&iid, Interval::M5, None, 150)?;
        let raw_json = serde_json::to_string(&fx)?;
        fx_results.push(json!({
            "symbol": sym,
            "sha256": sha256_hex(raw_json.as_bytes()),
            "report": fx,
            "bars_for_check": bars,
        }));
    }

    let journal_track = engine.evaluate_journal(120)?;
    let recommendations = engine.list_recommendations(None, 20)?;

    let summary: Value = json!({
        "generated_at_ms": chrono::Utc::now().timestamp_millis(),
        "idx_market_status": engine.idx_market_status(),
        "provider_checks": provider_checks,
        "equities": equity_results,
        "crypto": crypto_results,
        "forex": fx_results,
        "journal_track": journal_track,
        "recommendations_count": recommendations.len(),
    });
    fs::write(out_path, serde_json::to_string_pretty(&summary)?)?;
    println!(
        "Reality Gate complete: {} equities, {} crypto, {} FX, {} logged recommendations -> {}",
        equity_results.len(),
        crypto_results.len(),
        fx_results.len(),
        recommendations.len(),
        out_path.display()
    );
    Ok(())
}
