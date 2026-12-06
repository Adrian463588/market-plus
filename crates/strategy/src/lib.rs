//! Versioned Strategy DSL, deterministic closed-bar rule engine,
//! and composite multi-factor signal engine with factor breakdown and abstention (R09, SG-01..SG-03, SG-08).

use market_plus_domain::{sha256_hex, Bar, MarketError, Signal, SignalDirection, SignalEvidence};
use market_plus_indicators::{closes, ema, rsi, sma};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactorWeights {
    pub technical: f64,
    pub fundamental: f64,
    pub flow: f64,
    pub sentiment: f64,
}

impl Default for FactorWeights {
    fn default() -> Self {
        Self {
            technical: 0.40,
            fundamental: 0.30,
            flow: 0.20,
            sentiment: 0.10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategySpec {
    pub id: String,
    pub version: String,
    pub name: String,
    pub horizon: String,
    pub fast_ma: usize,
    pub mid_ma: usize,
    pub slow_ma: usize,
    pub rsi_period: usize,
    pub rsi_overbought: f64,
    pub rsi_oversold: f64,
    pub buy_threshold: i32,
    pub sell_threshold: i32,
    pub weights: FactorWeights,
    pub require_fresh_bars: bool,
}

impl Default for StrategySpec {
    fn default() -> Self {
        Self {
            id: "ma_alignment_v1".into(),
            version: "1.2.0".into(),
            name: "Bullish MA20/30/45 Alignment + RSI Filter".into(),
            horizon: "swing_5d".into(),
            fast_ma: 20,
            mid_ma: 30,
            slow_ma: 45,
            rsi_period: 14,
            rsi_overbought: 75.0,
            rsi_oversold: 30.0,
            buy_threshold: 35,
            sell_threshold: -35,
            weights: FactorWeights::default(),
            require_fresh_bars: true,
        }
    }
}

impl StrategySpec {
    pub fn validate(&self) -> Result<(), MarketError> {
        if self.fast_ma == 0 || self.fast_ma >= self.mid_ma || self.mid_ma >= self.slow_ma {
            return Err(MarketError::InvalidInput(
                "Strategy MAs must satisfy 0 < fast_ma < mid_ma < slow_ma".into(),
            ));
        }
        let sum = self.weights.technical
            + self.weights.fundamental
            + self.weights.flow
            + self.weights.sentiment;
        if (sum - 1.0).abs() > 0.01 {
            return Err(MarketError::InvalidInput(format!(
                "Factor weights must sum to 1.0 (got {sum:.3})"
            )));
        }
        Ok(())
    }

    pub fn canonical_hash(&self) -> String {
        let json = serde_json::to_vec(self).unwrap_or_default();
        sha256_hex(&json)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OptionalContextScores {
    /// Score in -100..=+100
    pub fundamental_score: Option<f64>,
    pub flow_score: Option<f64>,
    pub sentiment_score: Option<f64>,
}

/// Evaluates deterministic closed-bar rules at the latest bar in `bars`.
/// Identical inputs on Windows and Android produce identical scores and hashes.
pub fn evaluate_signal(
    spec: &StrategySpec,
    bars: &[Bar],
    ctx: &OptionalContextScores,
    is_stale: bool,
) -> Result<Signal, MarketError> {
    spec.validate()?;
    if bars.is_empty() {
        return Err(MarketError::InvalidInput(
            "No bars available for signal".into(),
        ));
    }
    let last = bars.last().unwrap();
    let cs = closes(bars);
    let min_bars = spec.slow_ma.max(spec.rsi_period + 1);
    let inputs_payload = serde_json::json!({
        "spec_hash": spec.canonical_hash(),
        "instrument": last.instrument_id.canonical_key(),
        "close_ts": last.close_ts,
        "close": last.close.to_string(),
        "len": bars.len(),
        "ctx": ctx,
    });
    let inputs_hash = sha256_hex(inputs_payload.to_string().as_bytes());

    if (spec.require_fresh_bars && is_stale) || bars.len() < min_bars {
        let reason = if is_stale {
            "Abstaining: underlying market feed is stale".into()
        } else {
            format!(
                "Abstaining: need at least {min_bars} closed bars (have {})",
                bars.len()
            )
        };
        return Ok(Signal {
            id: format!("sig-{}", &inputs_hash[..16]),
            instrument_id: last.instrument_id.clone(),
            strategy_version: format!("{}@{}", spec.id, spec.version),
            as_of: last.close_ts,
            horizon: spec.horizon.clone(),
            direction: SignalDirection::Abstain,
            score: 0,
            confidence_type: "rule_abstain".into(),
            confidence_value: 0.0,
            invalidation_price: None,
            freshness: if is_stale {
                "stale".into()
            } else {
                "insufficient_history".into()
            },
            reason,
            inputs_hash,
            evidence: Vec::new(),
        });
    }

    let ma_fast = sma(&cs, spec.fast_ma)?;
    let ma_mid = sma(&cs, spec.mid_ma)?;
    let ma_slow = sma(&cs, spec.slow_ma)?;
    let ema_fast = ema(&cs, spec.fast_ma)?;
    let rsi_vals = rsi(&cs, spec.rsi_period)?;

    let idx = bars.len() - 1;
    let c = cs[idx];
    let f = ma_fast[idx].unwrap_or(c);
    let m = ma_mid[idx].unwrap_or(c);
    let s = ma_slow[idx].unwrap_or(c);
    let s_prev = ma_slow[idx - 1].unwrap_or(s);
    let e = ema_fast[idx].unwrap_or(c);
    let r = rsi_vals[idx].unwrap_or(50.0);

    let mut tech_score = 0.0f64;
    let mut tech_notes = Vec::new();
    if c > f && f > m && m > s && s > s_prev {
        tech_score += 75.0;
        tech_notes.push("Bullish MA alignment (close > fast > mid > rising slow)".to_string());
    } else if c < f && f < m && m < s && s < s_prev {
        tech_score -= 75.0;
        tech_notes.push("Bearish MA alignment (close < fast < mid < falling slow)".to_string());
    } else if c > e {
        tech_score += 20.0;
        tech_notes.push("Price above fast EMA".to_string());
    } else {
        tech_score -= 20.0;
        tech_notes.push("Price below fast EMA".to_string());
    }

    if r < spec.rsi_oversold {
        tech_score += 25.0;
        tech_notes.push(format!("RSI({r:.1}) oversold"));
    } else if r > spec.rsi_overbought {
        tech_score -= 25.0;
        tech_notes.push(format!("RSI({r:.1}) overbought"));
    } else if r >= 50.0 {
        tech_score += 10.0;
        tech_notes.push(format!("RSI({r:.1}) constructive"));
    } else {
        tech_score -= 10.0;
        tech_notes.push(format!("RSI({r:.1}) soft"));
    }
    tech_score = tech_score.clamp(-100.0, 100.0);

    // Combine available factor weights; re-normalize over present factors, track missing weight
    let mut weighted_sum = tech_score * spec.weights.technical;
    let mut active_weight = spec.weights.technical;
    let mut evidence = vec![SignalEvidence {
        evidence_id: format!("EV-TECH-{}", &inputs_hash[..8]),
        source: "deterministic_technical".into(),
        available_ts: last.close_ts,
        contribution: tech_score * spec.weights.technical,
        explanation: tech_notes.join("; "),
    }];

    if let Some(fs) = ctx.fundamental_score {
        let clamped = fs.clamp(-100.0, 100.0);
        let contrib = clamped * spec.weights.fundamental;
        weighted_sum += contrib;
        active_weight += spec.weights.fundamental;
        evidence.push(SignalEvidence {
            evidence_id: format!("EV-FUND-{}", &inputs_hash[..8]),
            source: "deterministic_fundamental".into(),
            available_ts: last.close_ts,
            contribution: contrib,
            explanation: format!("Fundamental score {clamped:.1}"),
        });
    }
    if let Some(fl) = ctx.flow_score {
        let clamped = fl.clamp(-100.0, 100.0);
        let contrib = clamped * spec.weights.flow;
        weighted_sum += contrib;
        active_weight += spec.weights.flow;
        evidence.push(SignalEvidence {
            evidence_id: format!("EV-FLOW-{}", &inputs_hash[..8]),
            source: "market_flow_proxy".into(),
            available_ts: last.close_ts,
            contribution: contrib,
            explanation: format!("Flow proxy score {clamped:.1}"),
        });
    }
    if let Some(sn) = ctx.sentiment_score {
        let clamped = sn.clamp(-100.0, 100.0);
        let contrib = clamped * spec.weights.sentiment;
        weighted_sum += contrib;
        active_weight += spec.weights.sentiment;
        evidence.push(SignalEvidence {
            evidence_id: format!("EV-SENT-{}", &inputs_hash[..8]),
            source: "sentiment_feed".into(),
            available_ts: last.close_ts,
            contribution: contrib,
            explanation: format!("Sentiment score {clamped:.1}"),
        });
    }

    let final_score = if active_weight > 0.0 {
        (weighted_sum / active_weight).round() as i32
    } else {
        0
    }
    .clamp(-100, 100);

    let direction = if final_score >= spec.buy_threshold {
        SignalDirection::Buy
    } else if final_score <= spec.sell_threshold {
        SignalDirection::Sell
    } else {
        SignalDirection::Hold
    };

    let inv_price = match direction {
        SignalDirection::Buy => {
            Decimal::from_f64_retain((m * 0.98).max(0.01)).map(|d| d.round_dp(4))
        }
        SignalDirection::Sell => Decimal::from_f64_retain(m * 1.02).map(|d| d.round_dp(4)),
        _ => None,
    };

    Ok(Signal {
        id: format!("sig-{}", &inputs_hash[..16]),
        instrument_id: last.instrument_id.clone(),
        strategy_version: format!("{}@{}", spec.id, spec.version),
        as_of: last.close_ts,
        horizon: spec.horizon.clone(),
        direction,
        score: final_score,
        confidence_type: "uncalibrated_rule_score".into(),
        confidence_value: (final_score.abs() as f64) / 100.0,
        invalidation_price: inv_price,
        freshness: "fresh".into(),
        reason: format!(
            "{} -> score {final_score} (active weight {:.0}%)",
            spec.name,
            active_weight * 100.0
        ),
        inputs_hash,
        evidence,
    })
}

/// Evaluates causal bar-by-bar direction series for backtesting (`None` during warm-up).
pub fn evaluate_series_causal(
    spec: &StrategySpec,
    bars: &[Bar],
) -> Result<Vec<Option<SignalDirection>>, MarketError> {
    spec.validate()?;
    let mut out = vec![None; bars.len()];
    let min_bars = spec.slow_ma.max(spec.rsi_period + 1);
    for i in (min_bars - 1)..bars.len() {
        let sig = evaluate_signal(spec, &bars[..=i], &OptionalContextScores::default(), false)?;
        out[i] = Some(sig.direction);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, InstrumentId, Interval, VolumeKind};

    fn trend_bars(n: usize) -> Vec<Bar> {
        let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        (0..n)
            .map(|i| {
                let c = 9000.0 + i as f64 * 25.0;
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::D1,
                    open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                    close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                    open: Decimal::from_f64_retain(c - 10.0).unwrap(),
                    high: Decimal::from_f64_retain(c + 15.0).unwrap(),
                    low: Decimal::from_f64_retain(c - 15.0).unwrap(),
                    close: Decimal::from_f64_retain(c).unwrap(),
                    volume: Decimal::from(50_000),
                    volume_kind: VolumeKind::ExchangeVolume,
                    provider_id: "fixture".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
                }
            })
            .collect()
    }

    #[test]
    fn deterministic_signal_and_stale_abstain() {
        let spec = StrategySpec::default();
        let bars = trend_bars(60);
        let s1 = evaluate_signal(&spec, &bars, &OptionalContextScores::default(), false).unwrap();
        let s2 = evaluate_signal(&spec, &bars, &OptionalContextScores::default(), false).unwrap();
        assert_eq!(s1.score, s2.score);
        assert_eq!(s1.inputs_hash, s2.inputs_hash);
        assert_eq!(s1.direction, SignalDirection::Buy);

        let stale = evaluate_signal(&spec, &bars, &OptionalContextScores::default(), true).unwrap();
        assert_eq!(stale.direction, SignalDirection::Abstain);
    }
}
