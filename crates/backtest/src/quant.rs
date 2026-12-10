//! Quantitative event-driven backtester with MarketRuleProfile enforcement,
//! T+2 settlement queue, ARA/ARB & zero-volume fill rejection, parameter sweeps,
//! and Deflated Sharpe Ratio warnings.

use crate::{BacktestTrade, EquityPoint};
use market_plus_domain::idx_calendar::add_market_sessions;
use market_plus_domain::market_rules::{
    is_ara_arb_locked, round_to_lot, round_to_tick, rules_for_instrument,
};
use market_plus_domain::{sha256_hex, AssetClass, Bar, MarketError, OrderSide, SignalDirection};
use market_plus_strategy::{evaluate_declarative_causal, DeclarativeStrategy};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const ENGINE_VERSION: &str = "2.6.0";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantBacktestConfig {
    pub initial_capital: f64,
    pub position_fraction: f64,
    pub override_fee_bps: Option<f64>,
    pub override_slippage_bps: Option<f64>,
    pub enforce_market_rules: bool,
    pub enforce_t_plus_2: bool,
    pub enforce_ara_arb: bool,
    pub reject_zero_volume: bool,
    pub risk_free_annual: f64,
    pub seed: u64,
    #[serde(default)]
    pub spread_bps: f64,
}

impl Default for QuantBacktestConfig {
    fn default() -> Self {
        Self {
            initial_capital: 100_000_000.0,
            position_fraction: 0.95,
            override_fee_bps: None,
            override_slippage_bps: None,
            enforce_market_rules: true,
            enforce_t_plus_2: true,
            enforce_ara_arb: true,
            reject_zero_volume: true,
            risk_free_annual: 0.04,
            seed: 42,
            spread_bps: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostBreakdown {
    pub gross_pnl: f64,
    pub total_fees: f64,
    pub total_slippage: f64,
    pub total_spread_cost: f64,
    pub net_pnl: f64,
    pub expectancy: f64,
    pub ledger_reconciled: bool,
    pub ledger_diff: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentManifest {
    pub manifest_id: String,
    pub strategy_id: String,
    pub strategy_version: String,
    pub config_hash: String,
    pub data_hash: String,
    pub calendar_id: String,
    pub engine_version: String,
    pub seed: u64,
    pub fee_bps: f64,
    pub slippage_bps: f64,
    pub spread_bps: f64,
    pub sample_bars: usize,
    pub universe: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostSensitivityPoint {
    pub multiplier: f64,
    pub fee_bps: f64,
    pub slippage_bps: f64,
    pub spread_bps: f64,
    pub net_pnl: f64,
    pub total_return_pct: f64,
    pub sharpe: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantMetrics {
    pub total_return_pct: f64,
    pub cagr_pct: f64,
    pub annual_vol_pct: f64,
    pub sharpe: f64,
    pub sortino: f64,
    pub calmar: f64,
    pub max_drawdown_pct: f64,
    pub max_drawdown_duration_bars: usize,
    pub turnover: f64,
    pub exposure_pct: f64,
    pub win_rate_pct: f64,
    pub profit_factor: f64,
    pub benchmark_return_pct: f64,
    pub alpha: f64,
    pub beta: f64,
    pub information_ratio: f64,
    pub trade_count: usize,
    pub rejected_fills: usize,
    pub annual_trading_days: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantBacktestReport {
    pub simulated: bool,
    pub strategy_id: String,
    pub strategy_name: String,
    pub instrument_key: String,
    pub profile_id: String,
    pub config_hash: String,
    pub data_hash: String,
    pub engine_version: String,
    pub metrics: QuantMetrics,
    pub equity_curve: Vec<EquityPoint>,
    pub trades: Vec<BacktestTrade>,
    pub rejected_reasons: Vec<String>,
    pub disclaimer: String,
    #[serde(default)]
    pub manifest: Option<ExperimentManifest>,
    #[serde(default)]
    pub cost_breakdown: Option<CostBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SweepTrialPoint {
    pub fast_period: usize,
    pub slow_period: usize,
    pub total_return_pct: f64,
    pub sharpe: f64,
    pub max_drawdown_pct: f64,
    pub trade_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SweepReport {
    pub sweep_id: String,
    pub instrument_key: String,
    pub strategy_id: String,
    pub trial_count: usize,
    pub best_fast: usize,
    pub best_slow: usize,
    pub best_sharpe: f64,
    pub deflated_sharpe: f64,
    pub deflated_sharpe_warning: String,
    pub trials: Vec<SweepTrialPoint>,
}

pub fn compute_data_hash(bars: &[Bar]) -> String {
    let mut payload = String::new();
    if let Some(first) = bars.first() {
        payload.push_str(&first.instrument_id.canonical_key());
    }
    for b in bars {
        payload.push_str(&format!(
            "|{}:{}:{}:{}:{}:{}",
            b.open_ts, b.open, b.high, b.low, b.close, b.volume
        ));
    }
    sha256_hex(payload.as_bytes())
}

pub fn run_quant_backtest(
    spec: &DeclarativeStrategy,
    bars: &[Bar],
    benchmark_bars: Option<&[Bar]>,
    cfg: &QuantBacktestConfig,
) -> Result<QuantBacktestReport, MarketError> {
    spec.validate()?;
    if bars.len() < 30 {
        return Err(MarketError::InvalidInput(
            "Quantitative backtest requires at least 30 closed bars".into(),
        ));
    }
    for pair in bars.windows(2) {
        if pair[0].open_ts >= pair[1].open_ts {
            return Err(MarketError::InvalidInput(
                "Backtest bars must be strictly chronological".into(),
            ));
        }
    }

    let id = &bars[0].instrument_id;
    let rules = rules_for_instrument(id);
    let signals = evaluate_declarative_causal(spec, bars)?;

    let mut cash = cfg.initial_capital;
    let mut pending_settlements: VecDeque<(usize, f64)> = VecDeque::new();
    let mut pos_qty = 0.0f64;
    let mut entry_cost = 0.0f64;
    let mut trades = Vec::new();
    let mut rejected_reasons = Vec::new();
    let mut curve = Vec::with_capacity(bars.len());
    let mut peak = cfg.initial_capital;
    let mut max_dd_pct = 0.0f64;
    let mut cur_dd_len = 0usize;
    let mut max_dd_len = 0usize;
    let mut exposed_bars = 0usize;
    let mut traded_notional = 0.0f64;
    let mut total_fees = 0.0f64;
    let mut total_slippage = 0.0f64;
    let mut total_spread_cost = 0.0f64;
    let mut daily_rets = Vec::new();
    let mut prev_eq = cfg.initial_capital;

    for i in 0..bars.len() {
        while let Some(&(settle_idx, amt)) = pending_settlements.front() {
            if i >= settle_idx {
                cash += amt;
                pending_settlements.pop_front();
            } else {
                break;
            }
        }

        if i > 0 {
            if let Some(sig) = signals[i - 1] {
                let raw_open = bars[i].open.to_f64().unwrap_or(0.0);
                let prev_close = bars[i - 1].close.to_f64().unwrap_or(raw_open);
                let high = bars[i].high.to_f64().unwrap_or(raw_open);
                let low = bars[i].low.to_f64().unwrap_or(raw_open);
                let close = bars[i].close.to_f64().unwrap_or(raw_open);
                let vol = bars[i].volume.to_f64().unwrap_or(0.0);

                let vol_ok =
                    !(cfg.reject_zero_volume && id.asset_class != AssetClass::Fx && vol <= 0.0);
                let want_buy = sig == SignalDirection::Buy && pos_qty == 0.0;
                let want_sell = sig == SignalDirection::Sell && pos_qty > 0.0;

                if (want_buy || want_sell) && !vol_ok {
                    rejected_reasons.push(format!(
                        "Bar {} ({}) zero volume: fill rejected",
                        i, bars[i].open_ts
                    ));
                } else if (want_buy || want_sell)
                    && cfg.enforce_ara_arb
                    && is_ara_arb_locked(id, prev_close, raw_open, high, low, close, want_buy)
                {
                    rejected_reasons.push(format!(
                        "Bar {} ({}) limit-locked (ARA/ARB): fill rejected",
                        i, bars[i].open_ts
                    ));
                } else if want_buy && raw_open > 0.0 {
                    let slip_bps = cfg.override_slippage_bps.unwrap_or(rules.half_spread_bps);
                    let half_spread_bps = cfg.spread_bps.max(0.0) * 0.5;
                    let total_impact_bps = slip_bps + half_spread_bps;
                    let fee_bps = cfg.override_fee_bps.unwrap_or(rules.buy_fee_bps);
                    let px_slip = raw_open * (1.0 + total_impact_bps / 10_000.0);
                    let exec_px = if cfg.enforce_market_rules {
                        round_to_tick(id, px_slip)
                    } else {
                        px_slip
                    };
                    let budget = cash * cfg.position_fraction;
                    let raw_qty = budget / (exec_px * (1.0 + fee_bps / 10_000.0));
                    let qty = if cfg.enforce_market_rules {
                        round_to_lot(id, raw_qty)
                    } else {
                        raw_qty.floor().max(0.0)
                    };
                    if qty > 0.0 {
                        let notional = qty * exec_px;
                        let fees = notional * (fee_bps / 10_000.0);
                        if cash >= notional + fees {
                            cash -= notional + fees;
                            pos_qty = qty;
                            entry_cost = notional + fees;
                            traded_notional += notional;
                            total_fees += fees;
                            let impact_cost = (qty * (exec_px - raw_open)).max(0.0);
                            if total_impact_bps > 0.0 {
                                total_slippage += impact_cost * (slip_bps / total_impact_bps);
                                total_spread_cost +=
                                    impact_cost * (half_spread_bps / total_impact_bps);
                            }
                            trades.push(BacktestTrade {
                                side: OrderSide::Buy,
                                bar_index: i,
                                timestamp: bars[i].open_ts,
                                qty,
                                price: exec_px,
                                fees,
                                pnl: None,
                            });
                        }
                    }
                } else if want_sell && raw_open > 0.0 {
                    let slip_bps = cfg.override_slippage_bps.unwrap_or(rules.half_spread_bps);
                    let half_spread_bps = cfg.spread_bps.max(0.0) * 0.5;
                    let total_impact_bps = slip_bps + half_spread_bps;
                    let fee_bps = cfg.override_fee_bps.unwrap_or(rules.sell_fee_bps);
                    let px_slip = raw_open * (1.0 - total_impact_bps / 10_000.0);
                    let exec_px = if cfg.enforce_market_rules {
                        round_to_tick(id, px_slip)
                    } else {
                        px_slip
                    };
                    let notional = pos_qty * exec_px;
                    let fees = notional * (fee_bps / 10_000.0);
                    let proceeds = notional - fees;
                    let pnl = proceeds - entry_cost;
                    let settle_days = if cfg.enforce_t_plus_2 && cfg.enforce_market_rules {
                        rules.settlement_days
                    } else {
                        0
                    };
                    if settle_days == 0 {
                        cash += proceeds;
                    } else {
                        pending_settlements.push_back((i + settle_days, proceeds));
                    }
                    traded_notional += notional;
                    total_fees += fees;
                    let impact_cost = (pos_qty * (raw_open - exec_px)).max(0.0);
                    if total_impact_bps > 0.0 {
                        total_slippage += impact_cost * (slip_bps / total_impact_bps);
                        total_spread_cost += impact_cost * (half_spread_bps / total_impact_bps);
                    }
                    trades.push(BacktestTrade {
                        side: OrderSide::Sell,
                        bar_index: i,
                        timestamp: bars[i].open_ts,
                        qty: pos_qty,
                        price: exec_px,
                        fees,
                        pnl: Some(pnl),
                    });
                    pos_qty = 0.0;
                    entry_cost = 0.0;
                }
            }
        }

        if pos_qty > 0.0 {
            exposed_bars += 1;
        }
        let unsettled: f64 = pending_settlements.iter().map(|&(_, a)| a).sum();
        let close_px = bars[i].close.to_f64().unwrap_or(0.0);
        let eq = cash + unsettled + pos_qty * close_px;
        if eq > peak {
            peak = eq;
            cur_dd_len = 0;
        } else {
            cur_dd_len += 1;
            max_dd_len = max_dd_len.max(cur_dd_len);
        }
        let dd_pct = if peak > 0.0 {
            ((eq - peak) / peak) * 100.0
        } else {
            0.0
        };
        if dd_pct < max_dd_pct {
            max_dd_pct = dd_pct;
        }
        if i > 0 && prev_eq > 0.0 {
            daily_rets.push((eq - prev_eq) / prev_eq);
        }
        prev_eq = eq;
        curve.push(EquityPoint {
            ts: bars[i].close_ts,
            equity: eq,
            drawdown_pct: dd_pct,
        });
    }

    let ann = rules.annual_trading_days.max(1.0);
    let final_eq = curve
        .last()
        .map(|p| p.equity)
        .unwrap_or(cfg.initial_capital);
    let total_return_pct = ((final_eq / cfg.initial_capital) - 1.0) * 100.0;
    let years = (bars.len() as f64 / ann).max(1.0 / ann);
    let cagr_pct = ((final_eq / cfg.initial_capital).max(1e-6).powf(1.0 / years) - 1.0) * 100.0;

    let n = daily_rets.len();
    let mean = if n > 0 {
        daily_rets.iter().sum::<f64>() / n as f64
    } else {
        0.0
    };
    let var = if n > 1 {
        daily_rets.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / (n - 1) as f64
    } else {
        0.0
    };
    let sd = var.sqrt();
    let annual_vol_pct = sd * ann.sqrt() * 100.0;
    let rf_bar = cfg.risk_free_annual / ann;
    let sharpe = if sd > 1e-12 {
        ((mean - rf_bar) / sd) * ann.sqrt()
    } else {
        0.0
    };
    let down_var = if n > 0 {
        daily_rets
            .iter()
            .map(|&r| {
                if r < rf_bar {
                    (r - rf_bar).powi(2)
                } else {
                    0.0
                }
            })
            .sum::<f64>()
            / n as f64
    } else {
        0.0
    };
    let down_sd = down_var.sqrt();
    let sortino = if down_sd > 1e-12 {
        ((mean - rf_bar) / down_sd) * ann.sqrt()
    } else {
        0.0
    };
    let calmar = if max_dd_pct.abs() > 1e-9 {
        cagr_pct / max_dd_pct.abs()
    } else {
        0.0
    };

    let closed_pnls: Vec<f64> = trades.iter().filter_map(|t| t.pnl).collect();
    let wins: Vec<f64> = closed_pnls.iter().copied().filter(|&p| p > 0.0).collect();
    let losses: Vec<f64> = closed_pnls.iter().copied().filter(|&p| p <= 0.0).collect();
    let win_rate_pct = if closed_pnls.is_empty() {
        0.0
    } else {
        (wins.len() as f64 / closed_pnls.len() as f64) * 100.0
    };
    let gross_win: f64 = wins.iter().sum();
    let gross_loss: f64 = losses.iter().map(|x| x.abs()).sum();
    let profit_factor = if gross_loss > 1e-9 {
        gross_win / gross_loss
    } else if gross_win > 0.0 {
        99.0
    } else {
        0.0
    };

    let bench_series = benchmark_bars.filter(|b| b.len() >= 2).unwrap_or(bars);
    let b_first = bench_series[0].close.to_f64().unwrap_or(1.0).max(1e-9);
    let b_last = bench_series
        .last()
        .unwrap()
        .close
        .to_f64()
        .unwrap_or(b_first);
    let benchmark_return_pct = ((b_last - b_first) / b_first) * 100.0;

    let bench_rets: Vec<f64> = bench_series
        .windows(2)
        .map(|w| {
            let p0 = w[0].close.to_f64().unwrap_or(1.0).max(1e-9);
            let p1 = w[1].close.to_f64().unwrap_or(p0);
            (p1 - p0) / p0
        })
        .collect();
    let (alpha, beta, information_ratio) = benchmark_stats(&daily_rets, &bench_rets, ann);

    let cfg_json = serde_json::json!({
        "strategy": spec,
        "config": cfg,
        "engine_version": ENGINE_VERSION,
    });
    let config_hash = sha256_hex(cfg_json.to_string().as_bytes());
    let data_hash = compute_data_hash(bars);
    let (_, calendar_id) = add_market_sessions(id.asset_class, &id.venue, 0, 1);

    let net_pnl = final_eq - cfg.initial_capital;
    let gross_pnl = net_pnl + total_fees + total_slippage + total_spread_cost;
    let expectancy = if closed_pnls.is_empty() {
        0.0
    } else {
        closed_pnls.iter().sum::<f64>() / closed_pnls.len() as f64
    };
    let final_close = bars
        .last()
        .and_then(|b| b.close.to_f64())
        .unwrap_or(0.0);
    let realized_net_pnl: f64 = closed_pnls.iter().sum();
    let open_unrealized_net = if pos_qty > 0.0 {
        pos_qty * final_close - entry_cost
    } else {
        0.0
    };
    let ledger_diff = (net_pnl - (realized_net_pnl + open_unrealized_net)).abs();
    let ledger_reconciled = ledger_diff <= 1e-2;
    let manifest_id = sha256_hex(format!("{config_hash}:{data_hash}:{}", cfg.seed).as_bytes());
    let used_fee_bps = cfg
        .override_fee_bps
        .unwrap_or((rules.buy_fee_bps + rules.sell_fee_bps) * 0.5);
    let used_slip_bps = cfg.override_slippage_bps.unwrap_or(rules.half_spread_bps);

    Ok(QuantBacktestReport {
        simulated: true,
        strategy_id: spec.id.clone(),
        strategy_name: spec.name.clone(),
        instrument_key: id.canonical_key(),
        profile_id: rules.profile_id,
        config_hash: config_hash.clone(),
        data_hash: data_hash.clone(),
        engine_version: ENGINE_VERSION.into(),
        metrics: QuantMetrics {
            total_return_pct,
            cagr_pct,
            annual_vol_pct,
            sharpe,
            sortino,
            calmar,
            max_drawdown_pct: max_dd_pct.abs(),
            max_drawdown_duration_bars: max_dd_len,
            turnover: traded_notional / cfg.initial_capital.max(1.0),
            exposure_pct: (exposed_bars as f64 / bars.len() as f64) * 100.0,
            win_rate_pct,
            profit_factor,
            benchmark_return_pct,
            alpha,
            beta,
            information_ratio,
            trade_count: trades.len(),
            rejected_fills: rejected_reasons.len(),
            annual_trading_days: ann,
        },
        equity_curve: curve,
        trades,
        rejected_reasons,
        disclaimer: "Historical backtest only (simulated). Past performance does not indicate future returns and is not OJK-licensed financial advice.".into(),
        manifest: Some(ExperimentManifest {
            manifest_id,
            strategy_id: spec.id.clone(),
            strategy_version: spec.version.clone(),
            config_hash,
            data_hash,
            calendar_id: calendar_id.into(),
            engine_version: ENGINE_VERSION.into(),
            seed: cfg.seed,
            fee_bps: used_fee_bps,
            slippage_bps: used_slip_bps,
            spread_bps: cfg.spread_bps.max(0.0),
            sample_bars: bars.len(),
            universe: id.canonical_key(),
        }),
        cost_breakdown: Some(CostBreakdown {
            gross_pnl,
            total_fees,
            total_slippage,
            total_spread_cost,
            net_pnl,
            expectancy,
            ledger_reconciled,
            ledger_diff,
        }),
    })
}

/// Evaluates cost sensitivity at `[0.5x, 1.0x, 2.0x]` fee, slippage, and spread multipliers.
pub fn run_cost_sensitivity(
    spec: &DeclarativeStrategy,
    bars: &[Bar],
    benchmark_bars: Option<&[Bar]>,
    cfg: &QuantBacktestConfig,
) -> Result<Vec<CostSensitivityPoint>, MarketError> {
    if bars.is_empty() {
        return Err(MarketError::InvalidInput("Empty bars".into()));
    }
    let rules = rules_for_instrument(&bars[0].instrument_id);
    let base_fee = cfg
        .override_fee_bps
        .unwrap_or((rules.buy_fee_bps + rules.sell_fee_bps) * 0.5);
    let base_slip = cfg.override_slippage_bps.unwrap_or(rules.half_spread_bps);
    let base_spread = cfg.spread_bps.max(0.0);

    let mut out = Vec::new();
    for mult in [0.5, 1.0, 2.0] {
        let mut sc = cfg.clone();
        sc.override_fee_bps = Some(base_fee * mult);
        sc.override_slippage_bps = Some(base_slip * mult);
        sc.spread_bps = base_spread * mult;
        let rep = run_quant_backtest(spec, bars, benchmark_bars, &sc)?;
        let net_pnl = rep
            .cost_breakdown
            .as_ref()
            .map(|c| c.net_pnl)
            .unwrap_or(0.0);
        out.push(CostSensitivityPoint {
            multiplier: mult,
            fee_bps: base_fee * mult,
            slippage_bps: base_slip * mult,
            spread_bps: base_spread * mult,
            net_pnl,
            total_return_pct: rep.metrics.total_return_pct,
            sharpe: rep.metrics.sharpe,
        });
    }
    Ok(out)
}

fn benchmark_stats(strat_rets: &[f64], bench_rets: &[f64], ann: f64) -> (f64, f64, f64) {
    let k = strat_rets.len().min(bench_rets.len());
    if k < 5 {
        return (0.0, 0.0, 0.0);
    }
    let s = &strat_rets[strat_rets.len() - k..];
    let b = &bench_rets[bench_rets.len() - k..];
    let ms = s.iter().sum::<f64>() / k as f64;
    let mb = b.iter().sum::<f64>() / k as f64;
    let mut cov = 0.0;
    let mut var_b = 0.0;
    let mut active = Vec::with_capacity(k);
    for i in 0..k {
        cov += (s[i] - ms) * (b[i] - mb);
        var_b += (b[i] - mb).powi(2);
        active.push(s[i] - b[i]);
    }
    let beta = if var_b > 1e-12 { cov / var_b } else { 0.0 };
    let alpha = ((ms - beta * mb) * ann) * 100.0;
    let mean_a = active.iter().sum::<f64>() / k as f64;
    let sd_a =
        (active.iter().map(|a| (a - mean_a).powi(2)).sum::<f64>() / (k - 1).max(1) as f64).sqrt();
    let ir = if sd_a > 1e-12 {
        (mean_a / sd_a) * ann.sqrt()
    } else {
        0.0
    };
    (alpha, beta, ir)
}

/// Runs a parameter sweep over SMA periods and applies a Bailey & López de Prado
/// multiple-testing Deflated Sharpe penalty when `trials > 1`.
pub fn run_parameter_sweep(
    bars: &[Bar],
    fast_grid: &[usize],
    slow_grid: &[usize],
    cfg: &QuantBacktestConfig,
) -> Result<SweepReport, MarketError> {
    if bars.len() < 60 {
        return Err(MarketError::InvalidInput(
            "Parameter sweep requires at least 60 bars".into(),
        ));
    }
    let mut base = market_plus_strategy::builtin_strategy("sma-cross")?;
    let mut trials = Vec::new();
    for &fast in fast_grid {
        for &slow in slow_grid {
            if fast == 0 || fast >= slow {
                continue;
            }
            base.fast_period = fast;
            base.slow_period = slow;
            if let Ok(rep) = run_quant_backtest(&base, bars, None, cfg) {
                trials.push(SweepTrialPoint {
                    fast_period: fast,
                    slow_period: slow,
                    total_return_pct: rep.metrics.total_return_pct,
                    sharpe: rep.metrics.sharpe,
                    max_drawdown_pct: rep.metrics.max_drawdown_pct,
                    trade_count: rep.metrics.trade_count,
                });
            }
        }
    }
    if trials.is_empty() {
        return Err(MarketError::InvalidInput(
            "No valid (fast < slow) combinations in parameter grid".into(),
        ));
    }
    let best = trials
        .iter()
        .max_by(|a, b| {
            a.sharpe
                .partial_cmp(&b.sharpe)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned()
        .unwrap();

    // Multiple-testing haircut: expected max Sharpe under N independent trials ~ sqrt(2 ln N) * std(Sharpe)
    let n = trials.len() as f64;
    let mean_sh = trials.iter().map(|t| t.sharpe).sum::<f64>() / n;
    let std_sh = if trials.len() > 1 {
        (trials
            .iter()
            .map(|t| (t.sharpe - mean_sh).powi(2))
            .sum::<f64>()
            / (n - 1.0))
            .sqrt()
    } else {
        0.5
    };
    let expected_max_noise = if trials.len() > 1 {
        (2.0 * n.ln()).sqrt() * std_sh.max(0.25) * 0.5
    } else {
        0.0
    };
    let deflated_sharpe = best.sharpe - expected_max_noise;
    let warning = if trials.len() > 1 {
        format!(
            "Searched {} parameter combinations: best raw Sharpe {:.2} is penalized to Deflated Sharpe {:.2} due to multiple-testing selection bias.",
            trials.len(),
            best.sharpe,
            deflated_sharpe
        )
    } else {
        "Single parameter configuration tested (no sweep penalty).".into()
    };

    let sweep_id = sha256_hex(
        format!(
            "{}:{}:{}",
            bars[0].instrument_id.canonical_key(),
            trials.len(),
            best.sharpe
        )
        .as_bytes(),
    );

    Ok(SweepReport {
        sweep_id,
        instrument_key: bars[0].instrument_id.canonical_key(),
        strategy_id: "sma-cross".into(),
        trial_count: trials.len(),
        best_fast: best.fast_period,
        best_slow: best.slow_period,
        best_sharpe: best.sharpe,
        deflated_sharpe,
        deflated_sharpe_warning: warning,
        trials,
    })
}
