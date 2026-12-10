//! Declarative strategy definitions (TOML/JSON + 4 built-in presets) with strictly causal bar evaluation.

use market_plus_domain::{sha256_hex, Bar, MarketError, SignalDirection};
use market_plus_indicators::{closes, rsi, sma};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StrategyPresetKind {
    SmaCross,
    RsiMeanReversion,
    DonchianBreakout,
    BuyAndHold,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeclarativeStrategy {
    pub id: String,
    pub version: String,
    pub name: String,
    pub kind: StrategyPresetKind,
    pub fast_period: usize,
    pub slow_period: usize,
    pub rsi_period: usize,
    pub rsi_oversold: f64,
    pub rsi_overbought: f64,
    pub donchian_entry: usize,
    pub donchian_exit: usize,
}

impl DeclarativeStrategy {
    pub fn canonical_hash(&self) -> String {
        sha256_hex(&serde_json::to_vec(self).unwrap_or_default())
    }

    pub fn validate(&self) -> Result<(), MarketError> {
        match self.kind {
            StrategyPresetKind::SmaCross => {
                if self.fast_period == 0 || self.fast_period >= self.slow_period {
                    return Err(MarketError::InvalidInput(
                        "SMA cross requires 0 < fast_period < slow_period".into(),
                    ));
                }
            }
            StrategyPresetKind::RsiMeanReversion => {
                if self.rsi_period < 2 || self.rsi_oversold >= self.rsi_overbought {
                    return Err(MarketError::InvalidInput(
                        "RSI mean reversion requires rsi_period >= 2 and oversold < overbought"
                            .into(),
                    ));
                }
            }
            StrategyPresetKind::DonchianBreakout => {
                if self.donchian_entry < 2 || self.donchian_exit < 2 {
                    return Err(MarketError::InvalidInput(
                        "Donchian breakout requires entry/exit lookbacks >= 2".into(),
                    ));
                }
            }
            StrategyPresetKind::BuyAndHold => {}
        }
        Ok(())
    }

    /// Parses either JSON or simple TOML key=value configuration into a validated strategy.
    pub fn parse_toml_or_json(raw: &str) -> Result<Self, MarketError> {
        let trimmed = raw.trim();
        if trimmed.starts_with('{') {
            let parsed: Self = serde_json::from_str(trimmed)
                .map_err(|e| MarketError::InvalidInput(format!("Strategy JSON error: {e}")))?;
            parsed.validate()?;
            return Ok(parsed);
        }

        let mut base = builtin_strategy("sma-cross")?;
        for line in trimmed.lines() {
            let clean = line.split('#').next().unwrap_or("").trim();
            if clean.is_empty() || clean.starts_with('[') {
                continue;
            }
            let Some((k, v)) = clean.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim().trim_matches('"').trim_matches('\'');
            match key {
                "id" => base.id = val.into(),
                "version" => base.version = val.into(),
                "name" => base.name = val.into(),
                "kind" => {
                    base.kind = match val {
                        "sma-cross" | "sma_cross" => StrategyPresetKind::SmaCross,
                        "rsi-mean-reversion" | "rsi_mean_reversion" => {
                            StrategyPresetKind::RsiMeanReversion
                        }
                        "donchian-breakout" | "donchian_breakout" => {
                            StrategyPresetKind::DonchianBreakout
                        }
                        "buy-and-hold" | "buy_and_hold" => StrategyPresetKind::BuyAndHold,
                        other => {
                            return Err(MarketError::InvalidInput(format!(
                                "Unknown strategy kind '{other}'"
                            )))
                        }
                    }
                }
                "fast_period" => {
                    base.fast_period = val
                        .parse()
                        .map_err(|_| MarketError::InvalidInput("Invalid fast_period".into()))?;
                }
                "slow_period" => {
                    base.slow_period = val
                        .parse()
                        .map_err(|_| MarketError::InvalidInput("Invalid slow_period".into()))?;
                }
                "rsi_period" => {
                    base.rsi_period = val
                        .parse()
                        .map_err(|_| MarketError::InvalidInput("Invalid rsi_period".into()))?;
                }
                "rsi_oversold" => {
                    base.rsi_oversold = val
                        .parse()
                        .map_err(|_| MarketError::InvalidInput("Invalid rsi_oversold".into()))?;
                }
                "rsi_overbought" => {
                    base.rsi_overbought = val
                        .parse()
                        .map_err(|_| MarketError::InvalidInput("Invalid rsi_overbought".into()))?;
                }
                "donchian_entry" => {
                    base.donchian_entry = val
                        .parse()
                        .map_err(|_| MarketError::InvalidInput("Invalid donchian_entry".into()))?;
                }
                "donchian_exit" => {
                    base.donchian_exit = val
                        .parse()
                        .map_err(|_| MarketError::InvalidInput("Invalid donchian_exit".into()))?;
                }
                _ => {}
            }
        }
        base.validate()?;
        Ok(base)
    }
}

pub fn builtin_strategy(id: &str) -> Result<DeclarativeStrategy, MarketError> {
    match id.trim().to_ascii_lowercase().as_str() {
        "sma-cross" | "sma_cross" => Ok(DeclarativeStrategy {
            id: "sma-cross".into(),
            version: "2.6.0".into(),
            name: "SMA Crossover (20 / 50)".into(),
            kind: StrategyPresetKind::SmaCross,
            fast_period: 20,
            slow_period: 50,
            rsi_period: 14,
            rsi_oversold: 30.0,
            rsi_overbought: 70.0,
            donchian_entry: 20,
            donchian_exit: 10,
        }),
        "rsi-mean-reversion" | "rsi_mean_reversion" => Ok(DeclarativeStrategy {
            id: "rsi-mean-reversion".into(),
            version: "2.6.0".into(),
            name: "RSI Mean Reversion (14, 30/70)".into(),
            kind: StrategyPresetKind::RsiMeanReversion,
            fast_period: 20,
            slow_period: 50,
            rsi_period: 14,
            rsi_oversold: 30.0,
            rsi_overbought: 70.0,
            donchian_entry: 20,
            donchian_exit: 10,
        }),
        "donchian-breakout" | "donchian_breakout" => Ok(DeclarativeStrategy {
            id: "donchian-breakout".into(),
            version: "2.6.0".into(),
            name: "Donchian Channel Breakout (20 / 10)".into(),
            kind: StrategyPresetKind::DonchianBreakout,
            fast_period: 20,
            slow_period: 50,
            rsi_period: 14,
            rsi_oversold: 30.0,
            rsi_overbought: 70.0,
            donchian_entry: 20,
            donchian_exit: 10,
        }),
        "buy-and-hold" | "buy_and_hold" => Ok(DeclarativeStrategy {
            id: "buy-and-hold".into(),
            version: "2.6.0".into(),
            name: "Buy and Hold Benchmark".into(),
            kind: StrategyPresetKind::BuyAndHold,
            fast_period: 5,
            slow_period: 20,
            rsi_period: 14,
            rsi_oversold: 30.0,
            rsi_overbought: 70.0,
            donchian_entry: 20,
            donchian_exit: 10,
        }),
        other => Err(MarketError::InvalidInput(format!(
            "Unknown built-in strategy '{other}'"
        ))),
    }
}

/// Evaluates a declarative strategy strictly causally using only bars `[0..=t]` at index `t`.
pub fn evaluate_declarative_causal(
    spec: &DeclarativeStrategy,
    bars: &[Bar],
) -> Result<Vec<Option<SignalDirection>>, MarketError> {
    spec.validate()?;
    if bars.is_empty() {
        return Ok(Vec::new());
    }
    let cs = closes(bars);
    let mut signals = vec![None; bars.len()];

    match spec.kind {
        StrategyPresetKind::SmaCross => {
            let fast = sma(&cs, spec.fast_period)?;
            let slow = sma(&cs, spec.slow_period)?;
            for i in 0..bars.len() {
                if let (Some(f), Some(s)) = (fast[i], slow[i]) {
                    if f > s {
                        signals[i] = Some(SignalDirection::Buy);
                    } else if f < s {
                        signals[i] = Some(SignalDirection::Sell);
                    }
                }
            }
        }
        StrategyPresetKind::RsiMeanReversion => {
            let r = rsi(&cs, spec.rsi_period)?;
            for i in 0..bars.len() {
                if let Some(val) = r[i] {
                    if val <= spec.rsi_oversold {
                        signals[i] = Some(SignalDirection::Buy);
                    } else if val >= spec.rsi_overbought {
                        signals[i] = Some(SignalDirection::Sell);
                    }
                }
            }
        }
        StrategyPresetKind::DonchianBreakout => {
            for i in 0..bars.len() {
                if i >= spec.donchian_entry {
                    let prior_high = cs[(i - spec.donchian_entry)..i]
                        .iter()
                        .copied()
                        .fold(f64::NEG_INFINITY, f64::max);
                    let prior_low = cs[(i - spec.donchian_exit.min(i))..i]
                        .iter()
                        .copied()
                        .fold(f64::INFINITY, f64::min);
                    if cs[i] > prior_high {
                        signals[i] = Some(SignalDirection::Buy);
                    } else if cs[i] < prior_low {
                        signals[i] = Some(SignalDirection::Sell);
                    }
                }
            }
        }
        StrategyPresetKind::BuyAndHold => {
            signals[0] = Some(SignalDirection::Buy);
        }
    }

    Ok(signals)
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, InstrumentId, Interval, VolumeKind};
    use rust_decimal::Decimal;

    fn mk_bars(closes_vals: &[f64]) -> Vec<Bar> {
        let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        closes_vals
            .iter()
            .enumerate()
            .map(|(i, &c)| {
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
                    volume: Decimal::from(100_000),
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
    fn parses_toml_strategy_and_keeps_signals_strictly_causal() {
        let toml = r#"
            [strategy]
            id = "custom-sma"
            kind = "sma-cross"
            fast_period = 5
            slow_period = 20
        "#;
        let parsed = DeclarativeStrategy::parse_toml_or_json(toml).unwrap();
        assert_eq!(parsed.fast_period, 5);
        assert_eq!(parsed.slow_period, 20);

        let mut prices: Vec<f64> = (0..60).map(|i| 5000.0 + (i as f64) * 5.0).collect();
        let bars_a = mk_bars(&prices);
        // Corrupt future tail after bar 35
        for item in prices.iter_mut().skip(36) {
            *item = 1_000.0;
        }
        let bars_b = mk_bars(&prices);
        let sig_a = evaluate_declarative_causal(&parsed, &bars_a).unwrap();
        let sig_b = evaluate_declarative_causal(&parsed, &bars_b).unwrap();
        assert_eq!(sig_a[..=35], sig_b[..=35]);
    }
}
