use market_plus_application::MarketPlusEngine;
use market_plus_domain::{AssetClass, InstrumentId};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = MarketPlusEngine::open_in_memory()?;

    println!("=== ACCEPTANCE TEST A: IDX BBCA (Yahoo Public Chart + Fundamentals Timeseries) ===");
    let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR")?;
    let eq = engine.analyze_equity_live(&bbca).await?;
    println!("{}", serde_json::to_string_pretty(&eq)?);

    println!(
        "\n=== ACCEPTANCE TEST B1: CRYPTO LTCUSDT (Binance Spot/AggTrades/L2 + Gate.io Perp) ==="
    );
    let ltc = InstrumentId::new("BINANCE", "LTCUSDT", AssetClass::Crypto, "USDT")?;
    let ltc_flow = engine.analyze_crypto_microstructure_live(&ltc).await?;
    println!("{}", serde_json::to_string_pretty(&ltc_flow)?);

    println!(
        "\n=== ACCEPTANCE TEST B2: CRYPTO BNBUSDT (Binance Spot/AggTrades/L2 + Gate.io Perp) ==="
    );
    let bnb = InstrumentId::new("BINANCE", "BNBUSDT", AssetClass::Crypto, "USDT")?;
    let bnb_flow = engine.analyze_crypto_microstructure_live(&bnb).await?;
    println!("{}", serde_json::to_string_pretty(&bnb_flow)?);

    println!("\n=== ACCEPTANCE TEST C: FOREX USD/JPY M5 + CAUSAL REPLAY ===");
    let usdjpy = InstrumentId::new("FX_REF", "USDJPY", AssetClass::Fx, "JPY")?;
    let fx = engine.analyze_forex_m5_live(&usdjpy).await?;
    println!("{}", serde_json::to_string_pretty(&fx)?);

    Ok(())
}
