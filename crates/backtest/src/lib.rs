//! Event-driven, strictly causal walk-forward backtester (R10, SG-04..SG-06).
//! Signals computed on closed bar `t` execute at next eligible bar `t+1` open price.
//! Enforces commissions, slippage, IDX lot/tick rules, IS/OOS separation, and block-bootstrap CI.

use market_plus_domain::{sha256_hex, AssetClass, Bar, MarketError, OrderSide, SignalDirection};
use market_plus_risk::normalize_idx_tick;
use market_plus_strategy::{evaluate_series_causal, StrategySpec};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

pub mod quant;
pub use quant::{
    run_cost_sensitivity, run_parameter_sweep, run_quant_backtest, CostBreakdown,
    CostSensitivityPoint, ExperimentManifest, QuantBacktestConfig, QuantBacktestReport,
    QuantMetrics, SweepReport, SweepTrialPoint,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestConfig {
    pub initial_capital: f64,
    pub fee_bps: f64,
    pub slippage_bps: f64,
    pub in_sample_ratio: f64,
    pub embargo_bars: usize,
    pub position_fraction: f64,
    pub seed: u64,
    pub risk_free_annual: f64,
}

impl Default for BacktestConfig {
    fn default() -> Self {
        Self {
            initial_capital: 100_000_000.0,
            fee_bps: 15.0,
            slippage_bps: 10.0,
            in_sample_ratio: 0.70,
            embargo_bars: 5,
            position_fraction: 0.90,
            seed: 42,
            risk_free_annual: 0.04,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestTrade {
    pub side: OrderSide,
    pub bar_index: usize,
    pub timestamp: i64,
    pub qty: f64,
    pub price: f64,
    pub fees: f64,
    pub pnl: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestMetrics {
    pub total_return_pct: f64,
    pub cagr_pct: f64,
    pub annual_vol_pct: f64,
    pub sharpe: f64,
    pub sortino: f64,
    pub max_drawdown_pct: f64,
    pub win_rate_pct: f64,
    pub profit_factor: f64,
    pub expectancy: f64,
    pub exposure_pct: f64,
    pub turnover: f64,
    pub trade_count: usize,
    pub benchmark_buy_hold_pct: f64,
    pub sharpe_ci95_low: f64,
    pub sharpe_ci95_high: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityPoint {
    pub ts: i64,
    pub equity: f64,
    pub drawdown_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestReport {
    pub simulated: bool,
    pub strategy_id: String,
    pub strategy_version: String,
    pub dataset_hash: String,
    pub seed: u64,
    pub in_sample: BacktestMetrics,
    pub out_of_sample: BacktestMetrics,
    pub equity_curve: Vec<EquityPoint>,
    pub trades: Vec<BacktestTrade>,
    pub assumptions: String,
    pub markdown_report: String,
}

pub fn run_walk_forward_backtest(
    spec: &StrategySpec,
    bars: &[Bar],
    cfg: &BacktestConfig,
) -> Result<BacktestReport, MarketError> {
    spec.validate()?;
    if bars.len() < 80 {
        return Err(MarketError::InvalidInput(
            "Walk-forward backtest requires at least 80 bars".into(),
        ));
    }
    let signals = evaluate_series_causal(spec, bars)?;
    let split_idx = ((bars.len() as f64) * cfg.in_sample_ratio.clamp(0.4, 0.85)) as usize;
    let oos_start = (split_idx + cfg.embargo_bars).min(bars.len() - 10);

    let (is_metrics, is_curve, is_trades) =
        simulate_slice(&bars[..split_idx], &signals[..split_idx], cfg);
    let (oos_metrics, oos_curve, oos_trades) =
        simulate_slice(&bars[oos_start..], &signals[oos_start..], cfg);

    let mut all_curve = is_curve;
    all_curve.extend(oos_curve);
    let mut all_trades = is_trades;
    all_trades.extend(oos_trades);

    let dataset_hash = sha256_hex(
        format!(
            "{}:{}:{}:{}",
            bars[0].instrument_id.canonical_key(),
            bars[0].open_ts,
            bars.last().unwrap().close_ts,
            bars.len()
        )
        .as_bytes(),
    );

    let assumptions = format!(
        "SIMULATED ONLY. Causal next-bar-open fills; fee={}bps; slippage={}bps; embargo={} bars; seed={}",
        cfg.fee_bps, cfg.slippage_bps, cfg.embargo_bars, cfg.seed
    );

    let markdown_report = format!(
        "# Market Plus Backtest Report (SIMULATED)\n\n- Strategy: `{}@{}`\n- Instrument: `{}`\n- Dataset SHA-256: `{}`\n- Assumptions: {}\n\n| Split | Return % | CAGR % | Sharpe | Sortino | Max DD % | Win Rate % | Trades | Benchmark % |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|\n| In-Sample | {:.2}% | {:.2}% | {:.2} | {:.2} | {:.2}% | {:.1}% | {} | {:.2}% |\n| Out-of-Sample | {:.2}% | {:.2}% | {:.2} | {:.2} | {:.2}% | {:.1}% | {} | {:.2}% |\n",
        spec.id,
        spec.version,
        bars[0].instrument_id.canonical_key(),
        dataset_hash,
        assumptions,
        is_metrics.total_return_pct,
        is_metrics.cagr_pct,
        is_metrics.sharpe,
        is_metrics.sortino,
        is_metrics.max_drawdown_pct,
        is_metrics.win_rate_pct,
        is_metrics.trade_count,
        is_metrics.benchmark_buy_hold_pct,
        oos_metrics.total_return_pct,
        oos_metrics.cagr_pct,
        oos_metrics.sharpe,
        oos_metrics.sortino,
        oos_metrics.max_drawdown_pct,
        oos_metrics.win_rate_pct,
        oos_metrics.trade_count,
        oos_metrics.benchmark_buy_hold_pct,
    );

    Ok(BacktestReport {
        simulated: true,
        strategy_id: spec.id.clone(),
        strategy_version: spec.version.clone(),
        dataset_hash,
        seed: cfg.seed,
        in_sample: is_metrics,
        out_of_sample: oos_metrics,
        equity_curve: all_curve,
        trades: all_trades,
        assumptions,
        markdown_report,
    })
}

fn simulate_slice(
    bars: &[Bar],
    signals: &[Option<SignalDirection>],
    cfg: &BacktestConfig,
) -> (BacktestMetrics, Vec<EquityPoint>, Vec<BacktestTrade>) {
    let mut cash = cfg.initial_capital;
    let mut pos_qty = 0.0f64;
    let mut entry_cost = 0.0f64;
    let mut trades = Vec::new();
    let mut curve = Vec::with_capacity(bars.len());
    let mut peak = cfg.initial_capital;
    let mut max_dd = 0.0f64;
    let mut exposed_bars = 0usize;
    let mut traded_notional = 0.0f64;
    let mut daily_rets = Vec::new();
    let mut prev_eq = cfg.initial_capital;

    for i in 0..bars.len() {
        // Execute pending signal from bar `i - 1` at bar `i` open price (zero lookahead)
        if i > 0 {
            if let Some(sig) = signals[i - 1] {
                let raw_open = bars[i].open.to_f64().unwrap_or(0.0);
                let is_idx = bars[i].instrument_id.venue == "IDX"
                    && bars[i].instrument_id.asset_class == AssetClass::Equity;
                match sig {
                    SignalDirection::Buy if pos_qty == 0.0 && raw_open > 0.0 => {
                        let px_slip = raw_open * (1.0 + cfg.slippage_bps / 10_000.0);
                        let exec_px = if is_idx {
                            normalize_idx_tick(
                                Decimal::from_f64_retain(px_slip).unwrap_or(bars[i].open),
                            )
                            .to_f64()
                            .unwrap_or(px_slip)
                        } else {
                            px_slip
                        };
                        let budget = cash * cfg.position_fraction;
                        let mut qty = budget / (exec_px * (1.0 + cfg.fee_bps / 10_000.0));
                        if is_idx {
                            qty = ((qty / 100.0).floor() * 100.0).max(0.0);
                        }
                        if qty > 0.0 {
                            let notional = qty * exec_px;
                            let fees = notional * (cfg.fee_bps / 10_000.0);
                            cash -= notional + fees;
                            pos_qty = qty;
                            entry_cost = notional + fees;
                            traded_notional += notional;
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
                    SignalDirection::Sell if pos_qty > 0.0 && raw_open > 0.0 => {
                        let px_slip = raw_open * (1.0 - cfg.slippage_bps / 10_000.0);
                        let exec_px = if is_idx {
                            normalize_idx_tick(
                                Decimal::from_f64_retain(px_slip).unwrap_or(bars[i].open),
                            )
                            .to_f64()
                            .unwrap_or(px_slip)
                        } else {
                            px_slip
                        };
                        let notional = pos_qty * exec_px;
                        let fees = notional * (cfg.fee_bps / 10_000.0);
                        let pnl = (notional - fees) - entry_cost;
                        cash += notional - fees;
                        traded_notional += notional;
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
                    _ => {}
                }
            }
        }

        if pos_qty > 0.0 {
            exposed_bars += 1;
        }
        let close_px = bars[i].close.to_f64().unwrap_or(0.0);
        let eq = cash + pos_qty * close_px;
        if eq > peak {
            peak = eq;
        }
        let dd = if peak > 0.0 {
            ((eq - peak) / peak) * 100.0
        } else {
            0.0
        };
        if dd < max_dd {
            max_dd = dd;
        }
        if prev_eq > 0.0 {
            daily_rets.push((eq - prev_eq) / prev_eq);
        }
        prev_eq = eq;
        curve.push(EquityPoint {
            ts: bars[i].close_ts,
            equity: eq,
            drawdown_pct: dd,
        });
    }

    let final_eq = curve
        .last()
        .map(|p| p.equity)
        .unwrap_or(cfg.initial_capital);
    let total_ret = ((final_eq - cfg.initial_capital) / cfg.initial_capital) * 100.0;
    let years = (bars.len() as f64 / 252.0).max(0.05);
    let cagr = ((final_eq / cfg.initial_capital)
        .max(0.001)
        .powf(1.0 / years)
        - 1.0)
        * 100.0;

    let n = daily_rets.len().max(1) as f64;
    let mean = daily_rets.iter().sum::<f64>() / n;
    let var = daily_rets.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / n;
    let sd = var.sqrt();
    let annual_vol = sd * 252.0f64.sqrt() * 100.0;
    let rf_daily = cfg.risk_free_annual / 252.0;
    let sharpe = if sd > 1e-12 {
        ((mean - rf_daily) / sd) * 252.0f64.sqrt()
    } else {
        0.0
    };
    let down_var = daily_rets
        .iter()
        .map(|&r| {
            if r < rf_daily {
                (r - rf_daily).powi(2)
            } else {
                0.0
            }
        })
        .sum::<f64>()
        / n;
    let down_sd = down_var.sqrt();
    let sortino = if down_sd > 1e-12 {
        ((mean - rf_daily) / down_sd) * 252.0f64.sqrt()
    } else {
        0.0
    };

    let closed_pnls: Vec<f64> = trades.iter().filter_map(|t| t.pnl).collect();
    let wins: Vec<f64> = closed_pnls.iter().copied().filter(|&p| p > 0.0).collect();
    let losses: Vec<f64> = closed_pnls.iter().copied().filter(|&p| p <= 0.0).collect();
    let win_rate = if closed_pnls.is_empty() {
        0.0
    } else {
        (wins.len() as f64 / closed_pnls.len() as f64) * 100.0
    };
    let gross_win: f64 = wins.iter().sum();
    let gross_loss: f64 = losses.iter().map(|l| l.abs()).sum();
    let profit_factor = if gross_loss > 1e-9 {
        gross_win / gross_loss
    } else if gross_win > 0.0 {
        99.0
    } else {
        0.0
    };
    let expectancy = if closed_pnls.is_empty() {
        0.0
    } else {
        closed_pnls.iter().sum::<f64>() / closed_pnls.len() as f64
    };

    let first_c = bars[0].close.to_f64().unwrap_or(1.0).max(1e-9);
    let last_c = bars.last().unwrap().close.to_f64().unwrap_or(first_c);
    let bh_pct = ((last_c - first_c) / first_c) * 100.0;

    let (ci_lo, ci_hi) = deterministic_bootstrap_sharpe(&daily_rets, cfg.seed, rf_daily);

    (
        BacktestMetrics {
            total_return_pct: total_ret,
            cagr_pct: cagr,
            annual_vol_pct: annual_vol,
            sharpe,
            sortino,
            max_drawdown_pct: max_dd,
            win_rate_pct: win_rate,
            profit_factor,
            expectancy,
            exposure_pct: (exposed_bars as f64 / bars.len().max(1) as f64) * 100.0,
            turnover: traded_notional / cfg.initial_capital,
            trade_count: trades.len(),
            benchmark_buy_hold_pct: bh_pct,
            sharpe_ci95_low: ci_lo,
            sharpe_ci95_high: ci_hi,
        },
        curve,
        trades,
    )
}

fn deterministic_bootstrap_sharpe(rets: &[f64], seed: u64, rf_daily: f64) -> (f64, f64) {
    if rets.len() < 10 {
        return (0.0, 0.0);
    }
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut next_u64 = || -> u64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut samples = Vec::with_capacity(100);
    let block = 5usize.min(rets.len());
    for _ in 0..100 {
        let mut boot = Vec::with_capacity(rets.len());
        while boot.len() < rets.len() {
            let start = (next_u64() as usize) % (rets.len() - block + 1);
            boot.extend_from_slice(&rets[start..start + block]);
        }
        boot.truncate(rets.len());
        let m = boot.iter().sum::<f64>() / boot.len() as f64;
        let v = boot.iter().map(|r| (r - m).powi(2)).sum::<f64>() / boot.len() as f64;
        let sd = v.sqrt();
        let sh = if sd > 1e-12 {
            ((m - rf_daily) / sd) * 252.0f64.sqrt()
        } else {
            0.0
        };
        samples.push(sh);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    (samples[2], samples[97])
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{InstrumentId, Interval, VolumeKind};

    fn synthetic_cycle(n: usize) -> Vec<Bar> {
        let id = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        (0..n)
            .map(|i| {
                let c = 9000.0 + (i as f64 * 0.12).sin() * 600.0 + i as f64 * 12.0;
                Bar {
                    instrument_id: id.clone(),
                    interval: Interval::D1,
                    open_ts: 1_700_000_000_000 + i as i64 * 86_400_000,
                    close_ts: 1_700_000_000_000 + (i as i64 + 1) * 86_400_000 - 1,
                    open: Decimal::from_f64_retain(c - 10.0).unwrap(),
                    high: Decimal::from_f64_retain(c + 25.0).unwrap(),
                    low: Decimal::from_f64_retain(c - 25.0).unwrap(),
                    close: Decimal::from_f64_retain(c).unwrap(),
                    volume: Decimal::from(200_000),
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
    fn walk_forward_backtest_is_byte_deterministic() {
        let spec = StrategySpec::default();
        let bars = synthetic_cycle(180);
        let cfg = BacktestConfig::default();
        let r1 = run_walk_forward_backtest(&spec, &bars, &cfg).unwrap();
        let r2 = run_walk_forward_backtest(&spec, &bars, &cfg).unwrap();
        assert_eq!(
            serde_json::to_string(&r1).unwrap(),
            serde_json::to_string(&r2).unwrap()
        );
        assert!(r1.simulated);
        assert!(r1.markdown_report.contains("SIMULATED"));
    }
}
