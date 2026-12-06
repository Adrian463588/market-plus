use market_plus_application::MarketPlusEngine;
use market_plus_domain::{AssetClass, InstrumentId, Interval};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = MarketPlusEngine::open_in_memory()?;

    println!("=== ACCEPTANCE TEST A: IDX BBCA (Live OHLCV + Fundamentals + MA7/30/50 + MACD + BB + Fib + Patterns) ===");
    let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR")?;
    let eq = engine.analyze_equity_live(&bbca).await?;
    println!("{}", serde_json::to_string_pretty(&eq)?);

    println!("\n=== ACCEPTANCE TEST B1: CRYPTO LTCUSDT (Binance Spot/AggTrades/L2 + Gate.io Perp + Patterns) ===");
    let ltc = InstrumentId::new("BINANCE", "LTCUSDT", AssetClass::Crypto, "USDT")?;
    let ltc_flow = engine.analyze_crypto_microstructure_live(&ltc).await?;
    let (ltc_pats, _) = engine.detect_patterns(&ltc, Interval::H4, 150)?;
    let ltc_fib = engine.fibonacci_levels(&ltc, Interval::H4, 120)?;
    let ltc_ind = engine.calculate_indicators(&ltc, Interval::H4, 150)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "microstructure": ltc_flow,
            "ma7_latest": ltc_ind.get("sma7").and_then(|v| v.last().copied().flatten()),
            "ma30_latest": ltc_ind.get("sma30").and_then(|v| v.last().copied().flatten()),
            "ma50_latest": ltc_ind.get("sma50").and_then(|v| v.last().copied().flatten()),
            "fibonacci_120": ltc_fib,
            "non_candle_patterns": ltc_pats.iter().filter(|p| p.category != "candlestick").cloned().collect::<Vec<_>>(),
        }))?
    );

    println!("\n=== ACCEPTANCE TEST B2: CRYPTO BNBUSDT (Binance Spot/AggTrades/L2 + Gate.io Perp + Patterns) ===");
    let bnb = InstrumentId::new("BINANCE", "BNBUSDT", AssetClass::Crypto, "USDT")?;
    let bnb_flow = engine.analyze_crypto_microstructure_live(&bnb).await?;
    let (bnb_pats, _) = engine.detect_patterns(&bnb, Interval::H4, 150)?;
    let bnb_fib = engine.fibonacci_levels(&bnb, Interval::H4, 120)?;
    let bnb_ind = engine.calculate_indicators(&bnb, Interval::H4, 150)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "microstructure": bnb_flow,
            "ma7_latest": bnb_ind.get("sma7").and_then(|v| v.last().copied().flatten()),
            "ma30_latest": bnb_ind.get("sma30").and_then(|v| v.last().copied().flatten()),
            "ma50_latest": bnb_ind.get("sma50").and_then(|v| v.last().copied().flatten()),
            "fibonacci_120": bnb_fib,
            "non_candle_patterns": bnb_pats.iter().filter(|p| p.category != "candlestick").cloned().collect::<Vec<_>>(),
        }))?
    );

    println!("\n=== ACCEPTANCE TEST C: FOREX USD/JPY M5 + CAUSAL REPLAY + PATTERNS ===");
    let usdjpy = InstrumentId::new("FX_REF", "USDJPY", AssetClass::Fx, "JPY")?;
    let fx = engine.analyze_forex_m5_live(&usdjpy).await?;
    let (fx_pats, _) = engine.detect_patterns(&usdjpy, Interval::M5, 500)?;
    let fx_fib = engine.fibonacci_levels(&usdjpy, Interval::M5, 120)?;
    let wolfe_signals: Vec<_> = fx_pats
        .iter()
        .filter(|p| p.signal_marker.is_some())
        .cloned()
        .collect();
    let structural_pats: Vec<_> = fx_pats
        .iter()
        .filter(|p| p.category != "candlestick")
        .rev()
        .take(12)
        .cloned()
        .collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "m5_setup": fx,
            "fibonacci_120": fx_fib,
            "wolfe_wave_signals": wolfe_signals,
            "recent_structural_patterns": structural_pats,
        }))?
    );

    Ok(())
}
