//! Versioned Strategy DSL, deterministic closed-bar rule engine,
//! and composite multi-factor signal engine with factor breakdown and abstention (R09, SG-01..SG-03, SG-08).

use market_plus_domain::{
    sha256_hex, AssetClass, Bar, InstrumentId, MarketError, Signal, SignalDirection, SignalEvidence,
};
use market_plus_indicators::{adx, atr, bollinger_bands, closes, ema, macd, rsi, sma};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

pub mod declarative;
pub use declarative::{
    builtin_strategy, evaluate_declarative_causal, DeclarativeStrategy, StrategyPresetKind,
};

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
            version: "2.0.0".into(),
            name: "MA20/30/45 Alignment + RSI Filter".into(),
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

/// Tick/precision rounding keyed by asset class & instrument quote currency.
pub fn round_for_instrument(price: f64, id: &InstrumentId) -> f64 {
    match id.asset_class {
        AssetClass::Equity | AssetClass::Index => round_equity_price(price, id.venue == "IDX"),
        AssetClass::Fx => {
            let digits = if id.symbol.contains("JPY") || id.quote_currency == "JPY" {
                1_000.0
            } else {
                100_000.0
            };
            (price * digits).round() / digits
        }
        AssetClass::Crypto => {
            let factor = if price >= 1000.0 {
                100.0
            } else if price >= 10.0 {
                1_000.0
            } else if price >= 0.1 {
                10_000.0
            } else {
                1_000_000.0
            };
            (price * factor).round() / factor
        }
    }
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
            let r = round_for_instrument((m * 0.98).max(0.01), &last.instrument_id);
            Decimal::from_f64_retain(r).map(|d| d.round_dp(4).normalize())
        }
        SignalDirection::Sell => {
            let r = round_for_instrument(m * 1.02, &last.instrument_id);
            Decimal::from_f64_retain(r).map(|d| d.round_dp(4).normalize())
        }
        _ => None,
    };

    let stance = match direction {
        SignalDirection::Buy => "lean bullish",
        SignalDirection::Sell => "lean bearish",
        _ => "remain neutral",
    };
    let strength = match final_score.abs() {
        s if s >= 70 => "Strong",
        s if s >= 40 => "Moderate",
        _ => "Weak",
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
            "Score {final_score:+}/100 ({strength}) · Indicators {stance} across {:.0}% active weight.",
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityTechnicalSnapshot {
    pub last_close: f64,
    pub sma20: Option<f64>,
    pub sma30: Option<f64>,
    pub sma45: Option<f64>,
    pub sma50: Option<f64>,
    pub sma200: Option<f64>,
    pub ema20: Option<f64>,
    pub rsi14: Option<f64>,
    pub macd_line: Option<f64>,
    pub macd_signal: Option<f64>,
    pub macd_hist: Option<f64>,
    pub atr14: Option<f64>,
    pub adx14: Option<f64>,
    pub support_levels: Vec<f64>,
    pub resistance_levels: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityTradeSetup {
    pub signal: String,
    pub confidence: f64,
    pub entry_zone_low: f64,
    pub entry_zone_high: f64,
    pub stop_loss: f64,
    pub target_1: f64,
    pub target_2: f64,
    pub risk_reward_1: f64,
    pub risk_reward_2: f64,
    pub technical: EquityTechnicalSnapshot,
    pub reasoning: Vec<String>,
    #[serde(default)]
    pub is_watch_only: bool,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// IDX equity tick-size schedule.
pub fn round_equity_price(price: f64, is_idx: bool) -> f64 {
    if !is_idx {
        return (price * 100.0).round() / 100.0;
    }
    let tick = if price < 200.0 {
        1.0
    } else if price < 500.0 {
        2.0
    } else if price < 2_000.0 {
        5.0
    } else if price < 5_000.0 {
        10.0
    } else {
        25.0
    };
    ((price / tick).round() * tick).max(tick)
}

fn last_opt(v: &[Option<f64>]) -> Option<f64> {
    v.last().and_then(|x| *x)
}

/// Computes multi-horizon equity technical indicators, S/R levels, and a tick-aligned trade setup
/// combining trend/momentum with a normalized fundamental score (-1.0 .. +1.0).
pub fn compute_equity_trade_setup(
    bars: &[Bar],
    fundamental_score: f64,
    is_idx: bool,
) -> Result<EquityTradeSetup, MarketError> {
    if bars.len() < 30 {
        return Err(MarketError::InvalidInput(
            "At least 30 daily bars required for equity trade setup".into(),
        ));
    }
    let c = closes(bars);
    let last_close = *c.last().unwrap_or(&0.0);
    let sma20_v = sma(&c, 20)?;
    let sma30_v = sma(&c, 30)?;
    let sma45_v = sma(&c, 45)?;
    let sma50_v = sma(&c, 50)?;
    let sma200_v = sma(&c, 200)?;
    let ema20_v = ema(&c, 20)?;
    let rsi14_v = rsi(&c, 14)?;
    let macd_v = macd(&c, 12, 26, 9)?;
    let atr14_v = atr(bars, 14)?;
    let adx14_v = adx(bars, 14)?;

    let sma20 = last_opt(&sma20_v).map(|x| (x * 100.0).round() / 100.0);
    let sma30 = last_opt(&sma30_v).map(|x| (x * 100.0).round() / 100.0);
    let sma45 = last_opt(&sma45_v).map(|x| (x * 100.0).round() / 100.0);
    let sma50 = last_opt(&sma50_v).map(|x| (x * 100.0).round() / 100.0);
    let sma200 = last_opt(&sma200_v).map(|x| (x * 100.0).round() / 100.0);
    let ema20 = last_opt(&ema20_v).map(|x| (x * 100.0).round() / 100.0);
    let rsi14 = last_opt(&rsi14_v).map(|x| (x * 100.0).round() / 100.0);
    let macd_line = last_opt(&macd_v.macd_line).map(|x| (x * 100.0).round() / 100.0);
    let macd_signal = last_opt(&macd_v.signal_line).map(|x| (x * 100.0).round() / 100.0);
    let macd_hist = last_opt(&macd_v.histogram).map(|x| (x * 100.0).round() / 100.0);
    let atr14 = last_opt(&atr14_v).map(|x| (x * 100.0).round() / 100.0);
    let adx14 = last_opt(&adx14_v).map(|x| (x * 100.0).round() / 100.0);

    let atr_eff = atr14.unwrap_or(last_close * 0.02).max(last_close * 0.005);

    let low20 = bars[bars.len().saturating_sub(20)..]
        .iter()
        .filter_map(|b| b.low.to_f64())
        .fold(f64::INFINITY, f64::min);
    let low60 = bars[bars.len().saturating_sub(60)..]
        .iter()
        .filter_map(|b| b.low.to_f64())
        .fold(f64::INFINITY, f64::min);
    let high20 = bars[bars.len().saturating_sub(20)..]
        .iter()
        .filter_map(|b| b.high.to_f64())
        .fold(f64::NEG_INFINITY, f64::max);
    let high60 = bars[bars.len().saturating_sub(60)..]
        .iter()
        .filter_map(|b| b.high.to_f64())
        .fold(f64::NEG_INFINITY, f64::max);

    let mut support_levels: Vec<f64> = vec![low20, low60]
        .into_iter()
        .chain(sma50.filter(|&v| v < last_close))
        .chain(sma200.filter(|&v| v < last_close))
        .filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| round_equity_price(v, is_idx))
        .collect();
    support_levels.sort_by(|a, b| b.total_cmp(a));
    support_levels.dedup();
    support_levels.truncate(3);

    let mut resistance_levels: Vec<f64> = vec![high20, high60]
        .into_iter()
        .chain(sma50.filter(|&v| v > last_close))
        .chain(sma200.filter(|&v| v > last_close))
        .filter(|v| v.is_finite() && *v > 0.0)
        .map(|v| round_equity_price(v, is_idx))
        .collect();
    resistance_levels.sort_by(|a, b| a.total_cmp(b));
    resistance_levels.dedup();
    resistance_levels.truncate(3);

    let mut tech_score = 0.0;
    let mut reasoning = Vec::new();
    if let Some(e20) = ema20 {
        if last_close > e20 {
            tech_score += 0.20;
            reasoning.push(format!(
                "Price {last_close:.0} above EMA20 ({e20:.0}), short-term momentum constructive."
            ));
        } else {
            tech_score -= 0.20;
            reasoning.push(format!(
                "Price {last_close:.0} below EMA20 ({e20:.0}), short-term trend cautious."
            ));
        }
    }
    if let (Some(s50), Some(s200)) = (sma50, sma200) {
        if last_close < s200 && s50 < s200 {
            tech_score -= 0.20;
            reasoning.push(format!(
                "Primary downtrend filter: price below SMA50 ({s50:.0}) and SMA200 ({s200:.0})."
            ));
        } else if last_close > s200 && s50 > s200 {
            tech_score += 0.25;
            reasoning.push(format!(
                "Primary uptrend: price above SMA50 ({s50:.0}) and SMA200 ({s200:.0})."
            ));
        }
    }
    if let Some(mh) = macd_hist {
        if mh > 0.0 {
            tech_score += 0.15;
            reasoning.push(format!("MACD histogram turning positive ({mh:+.2})."));
        } else {
            tech_score -= 0.15;
            reasoning.push(format!("MACD histogram remains negative ({mh:+.2})."));
        }
    }
    if let Some(r) = rsi14 {
        if r < 38.0 {
            tech_score += 0.15;
            reasoning.push(format!(
                "RSI14 ({r:.1}) recovering from oversold territory."
            ));
        } else if r > 70.0 {
            tech_score -= 0.20;
            reasoning.push(format!("RSI14 ({r:.1}) elevated/overbought."));
        } else {
            reasoning.push(format!("RSI14 neutral at {r:.1}."));
        }
    }

    let composite = tech_score * 0.60 + fundamental_score.clamp(-1.0, 1.0) * 0.40;
    let mut signal = if composite >= 0.15 {
        "Buy"
    } else if composite <= -0.18 {
        "Sell"
    } else {
        "Hold"
    }
    .to_string();
    reasoning.push(format!(
        "Combined rule: 60% Technical ({tech_score:+.2}) + 40% Fundamental ({:+.2}) = {composite:+.2}.",
        fundamental_score.clamp(-1.0, 1.0)
    ));
    let confidence = (composite.abs() * 1.45).clamp(0.30, 0.90);

    let near_support = support_levels
        .first()
        .copied()
        .unwrap_or(last_close - 1.5 * atr_eff);
    let near_res = resistance_levels
        .first()
        .copied()
        .unwrap_or(last_close + 2.0 * atr_eff);

    let (entry_low, entry_high, stop_loss, target_1, target_2) = if signal == "Sell" {
        let e_low = round_equity_price(last_close, is_idx);
        let e_high = round_equity_price((last_close + 0.5 * atr_eff).max(e_low), is_idx);
        let sl = round_equity_price(e_high + 1.5 * atr_eff, is_idx);
        let t1 = round_equity_price(near_support.min(e_low - 1.5 * atr_eff), is_idx);
        let t2 = round_equity_price(low60.min(t1 - 1.5 * atr_eff), is_idx);
        (e_low, e_high, sl, t1, t2)
    } else {
        let e_low = round_equity_price((last_close - 0.8 * atr_eff).max(near_support), is_idx);
        let e_high = round_equity_price(last_close.max(e_low), is_idx);
        let sl = round_equity_price(
            (e_low - 1.3 * atr_eff).min(near_support - 0.7 * atr_eff),
            is_idx,
        );
        let t1 = round_equity_price(near_res.max(e_high + 1.6 * atr_eff), is_idx);
        let t2 = round_equity_price(sma200.unwrap_or(high60).max(t1 + 1.8 * atr_eff), is_idx);
        (e_low, e_high, sl, t1, t2)
    };

    let entry_mid = (entry_low + entry_high) / 2.0;
    let risk = (entry_mid - stop_loss).abs().max(atr_eff * 0.5);
    let rr1 = (((target_1 - entry_mid).abs() / risk) * 100.0).round() / 100.0;
    let rr2 = (((target_2 - entry_mid).abs() / risk) * 100.0).round() / 100.0;

    let mut warnings = Vec::new();
    let mut is_watch_only = signal == "Hold";
    if !is_watch_only && rr1 < 1.0 {
        warnings.push(format!(
            "Reward below risk (TP1 {rr1:.2}R < 1.00R) — downgraded to Hold / Watch levels."
        ));
        signal = "Hold".into();
        is_watch_only = true;
    }

    Ok(EquityTradeSetup {
        signal,
        confidence: (confidence * 100.0).round() / 100.0,
        entry_zone_low: entry_low,
        entry_zone_high: entry_high,
        stop_loss,
        target_1,
        target_2,
        risk_reward_1: rr1,
        risk_reward_2: rr2,
        technical: EquityTechnicalSnapshot {
            last_close: round_equity_price(last_close, is_idx),
            sma20,
            sma30,
            sma45,
            sma50,
            sma200,
            ema20,
            rsi14,
            macd_line,
            macd_signal,
            macd_hist,
            atr14,
            adx14,
            support_levels,
            resistance_levels,
        },
        reasoning,
        is_watch_only,
        warnings,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct M5ReplaySummary {
    pub candles_evaluated: usize,
    pub total_trades: usize,
    pub wins: usize,
    pub losses: usize,
    pub win_rate_pct: f64,
    pub net_pips: f64,
    pub profit_factor: f64,
    pub max_drawdown_pips: f64,
    pub methodology_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForexM5Setup {
    pub pair: String,
    pub timeframe: String,
    pub pip_size: f64,
    pub volume_kind: String,
    pub last_close: f64,
    pub direction: String,
    pub confidence: f64,
    pub entry_price: f64,
    pub stop_loss: f64,
    pub take_profit_1: f64,
    pub take_profit_2: f64,
    pub stop_pips: f64,
    pub tp1_pips: f64,
    pub tp2_pips: f64,
    pub risk_reward_1: f64,
    pub risk_reward_2: f64,
    pub observed_spread_pips: Option<f64>,
    pub historical_test_spread_assumption_pips: f64,
    pub ema9: Option<f64>,
    pub ema20: Option<f64>,
    pub ema50: Option<f64>,
    pub rsi14: Option<f64>,
    pub macd_line: Option<f64>,
    pub macd_signal: Option<f64>,
    pub macd_hist: Option<f64>,
    pub atr14_pips: Option<f64>,
    pub adx14: Option<f64>,
    pub bb_upper: Option<f64>,
    pub bb_middle: Option<f64>,
    pub bb_lower: Option<f64>,
    pub reasoning: Vec<String>,
    pub replay: M5ReplaySummary,
}

fn round_fx(price: f64, is_jpy: bool) -> f64 {
    let scale = if is_jpy { 1_000.0 } else { 100_000.0 };
    (price * scale).round() / scale
}

/// Computes live M5 intraday FX setup (EMA9/20/50, RSI14, MACD, ATR14, Bollinger, ADX14)
/// plus a non-leaky chronological bar-by-bar M5 replay over historical bars in the window.
pub fn compute_forex_m5_setup(
    pair: &str,
    bars: &[Bar],
    spread_pips: f64,
) -> Result<ForexM5Setup, MarketError> {
    if bars.len() < 55 {
        return Err(MarketError::InvalidInput(
            "At least 55 M5 bars required for EMA50 + causal M5 replay".into(),
        ));
    }
    let is_jpy = pair.to_uppercase().contains("JPY");
    let pip_size = if is_jpy { 0.01 } else { 0.0001 };

    let c = closes(bars);
    let last_close = *c.last().unwrap_or(&0.0);
    let ema9_v = ema(&c, 9)?;
    let ema20_v = ema(&c, 20)?;
    let ema50_v = ema(&c, 50)?;
    let rsi14_v = rsi(&c, 14)?;
    let macd_v = macd(&c, 12, 26, 9)?;
    let atr14_v = atr(bars, 14)?;
    let bb_v = bollinger_bands(&c, 20, 2.0)?;
    let adx14_v = adx(bars, 14)?;

    let ema9 = last_opt(&ema9_v).map(|x| round_fx(x, is_jpy));
    let ema20 = last_opt(&ema20_v).map(|x| round_fx(x, is_jpy));
    let ema50 = last_opt(&ema50_v).map(|x| round_fx(x, is_jpy));
    let rsi14 = last_opt(&rsi14_v).map(|x| (x * 100.0).round() / 100.0);
    let macd_line = last_opt(&macd_v.macd_line).map(|x| (x * 10_000.0).round() / 10_000.0);
    let macd_signal = last_opt(&macd_v.signal_line).map(|x| (x * 10_000.0).round() / 10_000.0);
    let macd_hist = last_opt(&macd_v.histogram).map(|x| (x * 10_000.0).round() / 10_000.0);
    let atr14_raw = last_opt(&atr14_v).unwrap_or(8.0 * pip_size);
    let atr14_pips = Some(((atr14_raw / pip_size) * 100.0).round() / 100.0);
    let adx14 = last_opt(&adx14_v).map(|x| (x * 100.0).round() / 100.0);
    let bb_upper = last_opt(&bb_v.upper).map(|x| round_fx(x, is_jpy));
    let bb_middle = last_opt(&bb_v.middle).map(|x| round_fx(x, is_jpy));
    let bb_lower = last_opt(&bb_v.lower).map(|x| round_fx(x, is_jpy));

    let mut score: f64 = 0.0;
    let mut reasoning = Vec::new();
    if let (Some(e9), Some(e20), Some(e50)) = (ema9, ema20, ema50) {
        if e9 > e20 && e20 > e50 && last_close >= e20 {
            score += 0.38;
            reasoning.push(format!(
                "Bullish EMA stack (EMA9 {e9:.3} > EMA20 {e20:.3} > EMA50 {e50:.3})."
            ));
        } else if e9 < e20 && e20 < e50 && last_close <= e20 {
            score -= 0.38;
            reasoning.push(format!(
                "Bearish EMA stack (EMA9 {e9:.3} < EMA20 {e20:.3} < EMA50 {e50:.3})."
            ));
        } else {
            reasoning.push(format!(
                "Mixed/converging M5 EMAs (EMA9 {e9:.3}, EMA20 {e20:.3}, EMA50 {e50:.3})."
            ));
        }
    }
    if let Some(mh) = macd_hist {
        if mh > 0.0 {
            score += 0.18;
            reasoning.push(format!("MACD M5 histogram positive ({mh:+.4})."));
        } else if mh < 0.0 {
            score -= 0.18;
            reasoning.push(format!("MACD M5 histogram negative ({mh:+.4})."));
        }
    }
    if let Some(r) = rsi14 {
        if r > 52.0 && r < 72.0 {
            score += 0.14;
            reasoning.push(format!(
                "RSI14 ({r:.1}) confirms bullish intraday momentum without extreme exhaustion."
            ));
        } else if r < 48.0 && r > 28.0 {
            score -= 0.14;
            reasoning.push(format!(
                "RSI14 ({r:.1}) confirms bearish intraday momentum."
            ));
        } else {
            reasoning.push(format!("RSI14 ({r:.1}) in range/exhaustion zone."));
        }
    }
    if let Some(a) = adx14 {
        if a < 18.0 {
            score *= 0.65;
            reasoning.push(format!(
                "ADX14 ({a:.1}) < 18 signals low-trend choppy M5 session."
            ));
        } else {
            reasoning.push(format!(
                "ADX14 ({a:.1}) confirms active intraday directional trend."
            ));
        }
    }

    let direction = if score >= 0.32 {
        "Long"
    } else if score <= -0.32 {
        "Short"
    } else {
        "No Trade"
    }
    .to_string();
    let confidence = (score.abs() * 1.35).clamp(0.25, 0.90);

    let sl_dist = (1.6 * atr14_raw).max(8.0 * pip_size);
    let tp1_dist = sl_dist * 1.5;
    let tp2_dist = sl_dist * 2.4;
    let entry_price = round_fx(last_close, is_jpy);

    let (stop_loss, tp1, tp2) = if direction == "Short" {
        (
            round_fx(entry_price + sl_dist, is_jpy),
            round_fx(entry_price - tp1_dist, is_jpy),
            round_fx(entry_price - tp2_dist, is_jpy),
        )
    } else {
        (
            round_fx(entry_price - sl_dist, is_jpy),
            round_fx(entry_price + tp1_dist, is_jpy),
            round_fx(entry_price + tp2_dist, is_jpy),
        )
    };
    let stop_pips = ((sl_dist / pip_size) * 10.0).round() / 10.0;
    let tp1_pips = ((tp1_dist / pip_size) * 10.0).round() / 10.0;
    let tp2_pips = ((tp2_dist / pip_size) * 10.0).round() / 10.0;

    // Non-leaky causal historical M5 replay across fetched window (bar i close -> bar i+1 open)
    let mut wins = 0usize;
    let mut losses = 0usize;
    let mut gross_win_pips = 0.0;
    let mut gross_loss_pips = 0.0;
    let mut eq_pips = 0.0;
    let mut peak_pips = 0.0;
    let mut max_dd_pips = 0.0;
    let mut active: Option<(i8, f64, f64, f64)> = None; // (dir, entry_price, sl, tp)

    for i in 52..(bars.len() - 1) {
        if let Some((dir, entry_px, pos_sl, pos_tp)) = active {
            let hi = bars[i].high.to_f64().unwrap_or(0.0);
            let lo = bars[i].low.to_f64().unwrap_or(0.0);
            let mut closed_pips: Option<f64> = None;
            if dir > 0 {
                if lo <= pos_sl {
                    closed_pips = Some(-((entry_px - pos_sl).abs() / pip_size));
                } else if hi >= pos_tp {
                    closed_pips = Some((pos_tp - entry_px).abs() / pip_size);
                }
            } else if hi >= pos_sl {
                closed_pips = Some(-((pos_sl - entry_px).abs() / pip_size));
            } else if lo <= pos_tp {
                closed_pips = Some((entry_px - pos_tp).abs() / pip_size);
            }
            if let Some(raw_pips) = closed_pips {
                let net = raw_pips - spread_pips;
                eq_pips += net;
                if net >= 0.0 {
                    wins += 1;
                    gross_win_pips += net;
                } else {
                    losses += 1;
                    gross_loss_pips += net.abs();
                }
                if eq_pips > peak_pips {
                    peak_pips = eq_pips;
                }
                let dd = peak_pips - eq_pips;
                if dd > max_dd_pips {
                    max_dd_pips = dd;
                }
                active = None;
            }
            continue;
        }

        if let (Some(e9), Some(e20), Some(e50), Some(r), Some(a)) =
            (ema9_v[i], ema20_v[i], ema50_v[i], rsi14_v[i], atr14_v[i])
        {
            let next_open = bars[i + 1].open.to_f64().unwrap_or(c[i]);
            let risk = (1.6 * a).max(8.0 * pip_size);
            if e9 > e20 && e20 > e50 && r > 52.0 && r < 72.0 {
                active = Some((1, next_open, next_open - risk, next_open + 2.0 * risk));
            } else if e9 < e20 && e20 < e50 && r < 48.0 && r > 28.0 {
                active = Some((-1, next_open, next_open + risk, next_open - 2.0 * risk));
            }
        }
    }

    let total_trades = wins + losses;
    let win_rate_pct = if total_trades > 0 {
        ((wins as f64 / total_trades as f64) * 1000.0).round() / 10.0
    } else {
        0.0
    };
    let profit_factor = if gross_loss_pips > 0.0 {
        ((gross_win_pips / gross_loss_pips) * 100.0).round() / 100.0
    } else if gross_win_pips > 0.0 {
        99.0
    } else {
        0.0
    };

    let vol_kind_str = bars
        .last()
        .map(|b| match b.volume_kind {
            market_plus_domain::VolumeKind::ExchangeVolume => "exchange_volume",
            market_plus_domain::VolumeKind::TickVolume => "tick_volume",
            market_plus_domain::VolumeKind::Unavailable => "unavailable",
        })
        .unwrap_or("unavailable")
        .to_string();

    Ok(ForexM5Setup {
        pair: pair.to_string(),
        timeframe: "M5".into(),
        pip_size,
        volume_kind: vol_kind_str,
        last_close: round_fx(last_close, is_jpy),
        direction,
        confidence: (confidence * 100.0).round() / 100.0,
        entry_price,
        stop_loss,
        take_profit_1: tp1,
        take_profit_2: tp2,
        stop_pips,
        tp1_pips,
        tp2_pips,
        risk_reward_1: 1.5,
        risk_reward_2: 2.4,
        observed_spread_pips: None,
        historical_test_spread_assumption_pips: spread_pips,
        ema9,
        ema20,
        ema50,
        rsi14,
        macd_line,
        macd_signal,
        macd_hist,
        atr14_pips,
        adx14,
        bb_upper,
        bb_middle,
        bb_lower,
        reasoning,
        replay: M5ReplaySummary {
            candles_evaluated: bars.len(),
            total_trades,
            wins,
            losses,
            win_rate_pct,
            net_pips: (eq_pips * 10.0).round() / 10.0,
            profit_factor,
            max_drawdown_pips: (max_dd_pips * 10.0).round() / 10.0,
            methodology_note: format!(
                "Non-leaky chronological M5 replay across {} bars: signals evaluated on closed bar t, filled at bar t+1 open, deducting {spread_pips:.1}-pip spread.",
                bars.len()
            ),
        },
    })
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

    #[test]
    fn equity_setup_and_forex_m5_replay_work() {
        // Monotonic linear chase has low TP1 reward vs 20-bar low risk -> downgraded to Hold / Watch.
        let chase_bars = trend_bars(210);
        let eq_chase = compute_equity_trade_setup(&chase_bars, 0.35, true).unwrap();
        assert_eq!(eq_chase.signal, "Hold");
        assert!(eq_chase.is_watch_only);
        assert!(!eq_chase.warnings.is_empty());

        // Uptrend with healthy pullback near support & room to prior 20d high -> Buy with >= 1.0R.
        let mut pb_bars = trend_bars(192);
        let id_eq = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        for k in 0..18 {
            let i = 192 + k;
            let c = if k < 12 {
                7880.0 - k as f64 * 25.0
            } else {
                7605.0 + (k - 12) as f64 * 15.0
            };
            pb_bars.push(Bar {
                instrument_id: id_eq.clone(),
                interval: Interval::D1,
                open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                open: Decimal::from_f64_retain(c - 5.0).unwrap(),
                high: Decimal::from_f64_retain(c + 12.0).unwrap(),
                low: Decimal::from_f64_retain(c - 12.0).unwrap(),
                close: Decimal::from_f64_retain(c).unwrap(),
                volume: Decimal::from(50_000),
                volume_kind: VolumeKind::ExchangeVolume,
                provider_id: "fixture".into(),
                revision: 1,
                is_final: true,
                received_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000,
            });
        }
        let eq = compute_equity_trade_setup(&pb_bars, 0.45, true).unwrap();
        assert_eq!(eq.signal, "Buy");
        assert!(!eq.is_watch_only);
        assert!(eq.risk_reward_1 >= 1.0);
        assert!(eq.technical.sma200.is_some());
        assert!(eq.target_1 > eq.entry_zone_high);
        assert!(eq.stop_loss < eq.entry_zone_low);
        assert_eq!(eq.entry_zone_low % 25.0, 0.0);

        let id = InstrumentId::new("FX_REF", "USDJPY", AssetClass::Fx, "JPY").unwrap();
        let fx_bars: Vec<Bar> = (0..120)
            .map(|i| {
                let c = 159.50 + i as f64 * 0.015;
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::M5,
                    open_ts: 1_764_800_000_000 + i as i64 * 300_000,
                    close_ts: 1_764_800_000_000 + (i as i64 + 1) * 300_000 - 1,
                    open: Decimal::from_f64_retain(c - 0.01).unwrap(),
                    high: Decimal::from_f64_retain(c + 0.025).unwrap(),
                    low: Decimal::from_f64_retain(c - 0.02).unwrap(),
                    close: Decimal::from_f64_retain(c).unwrap(),
                    volume: Decimal::from(0),
                    volume_kind: VolumeKind::Unavailable,
                    provider_id: "yahoo_public".into(),
                    revision: 0,
                    is_final: true,
                    received_ts: 1_764_800_000_000 + (i as i64 + 1) * 300_000,
                }
            })
            .collect();
        let fx = compute_forex_m5_setup("USD/JPY", &fx_bars, 1.5).unwrap();
        assert_eq!(fx.direction, "Long");
        assert!(fx.ema9.unwrap() > fx.ema20.unwrap());
        assert!(fx.replay.candles_evaluated == 120);
        assert!(fx.stop_pips >= 8.0);
        assert_eq!(fx.pip_size, 0.01);
        assert!(fx.observed_spread_pips.is_none());
        assert_eq!(fx.volume_kind, "unavailable");

        let eurusd_id = InstrumentId::new("FX_REF", "EURUSD", AssetClass::Fx, "USD").unwrap();
        let eur_bars: Vec<Bar> = (0..60)
            .map(|i| {
                let c = 1.05000 + i as f64 * 0.00012;
                Bar {
                    instrument_id: eurusd_id.clone(),
                    interval: Interval::M5,
                    open_ts: 1_764_800_000_000 + i as i64 * 300_000,
                    close_ts: 1_764_800_000_000 + (i as i64 + 1) * 300_000 - 1,
                    open: Decimal::from_f64_retain(c - 0.00005).unwrap(),
                    high: Decimal::from_f64_retain(c + 0.00010).unwrap(),
                    low: Decimal::from_f64_retain(c - 0.00008).unwrap(),
                    close: Decimal::from_f64_retain(c).unwrap(),
                    volume: Decimal::from(0),
                    volume_kind: VolumeKind::Unavailable,
                    provider_id: "yahoo_public".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: 1_764_800_000_000 + (i as i64 + 1) * 300_000,
                }
            })
            .collect();
        let eur_fx = compute_forex_m5_setup("EUR/USD", &eur_bars, 1.5).unwrap();
        assert_eq!(eur_fx.pip_size, 0.0001);

        // Tick-size precision (A-03): BTC invalidation rounded to <= 2 decimals, not 4 decimals
        let btc_id = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let btc_rounded = round_for_instrument(63353.1772, &btc_id);
        assert_eq!(btc_rounded, 63353.18);
        assert_eq!(round_for_instrument(105.7974, &id), 105.797);
    }
}
