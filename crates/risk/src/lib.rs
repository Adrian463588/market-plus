//! Simulated paper-trading risk gates, IDX tick/lot normalization,
//! double-entry paper ledger accounting, and SIMULATED kill switch (R09, R10, SG-07).
//! Zero real-money or live broker execution exists in this crate.

use market_plus_domain::{
    AssetClass, InstrumentId, LedgerEntry, MarketError, OrderSide, PaperFill, PaperOrder,
    PaperOrderStatus,
};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskPolicy {
    pub max_position_pct: f64,
    pub max_gross_exposure_pct: f64,
    pub max_daily_loss_pct: f64,
    pub max_orders_per_day: usize,
    pub fee_bps: f64,
    pub slippage_bps: f64,
    pub kill_switch_active: bool,
}

impl Default for RiskPolicy {
    fn default() -> Self {
        Self {
            max_position_pct: 0.25,
            max_gross_exposure_pct: 1.0,
            max_daily_loss_pct: 0.05,
            max_orders_per_day: 20,
            fee_bps: 15.0,
            slippage_bps: 10.0,
            kill_switch_active: false,
        }
    }
}

/// Rounds an IDX equity price to the official BEI tick-size ladder.
pub fn normalize_idx_tick(price: Decimal) -> Decimal {
    let p = price.to_f64().unwrap_or(0.0);
    let tick = if p < 200.0 {
        1.0
    } else if p < 500.0 {
        2.0
    } else if p < 2000.0 {
        5.0
    } else if p < 5000.0 {
        10.0
    } else {
        25.0
    };
    let rounded = (p / tick).round() * tick;
    Decimal::from_f64_retain(rounded.max(50.0)).unwrap_or(price)
}

/// Validates IDX 100-share lot multiple (1 lot = 100 shares) when asset_class is Equity on IDX.
pub fn validate_lot_rule(instrument_id: &InstrumentId, qty: Decimal) -> Result<(), MarketError> {
    if qty <= Decimal::ZERO {
        return Err(MarketError::InvalidInput("Order qty must be > 0".into()));
    }
    if instrument_id.venue == "IDX" && instrument_id.asset_class == AssetClass::Equity {
        let shares = qty.to_i64().unwrap_or(-1);
        if qty.fract() != Decimal::ZERO || shares % 100 != 0 {
            return Err(MarketError::InvalidInput(
                "IDX equities require integer multiples of 100 shares (1 lot)".into(),
            ));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperPosition {
    pub instrument_id: InstrumentId,
    pub qty: Decimal,
    pub avg_cost: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaperPortfolioSnapshot {
    pub simulated: bool,
    pub account_id: String,
    pub currency: String,
    pub cash: Decimal,
    pub equity: Decimal,
    pub realized_pnl: Decimal,
    pub gross_exposure: Decimal,
    pub kill_switch_active: bool,
    pub positions: Vec<PaperPosition>,
}

#[derive(Debug, Clone)]
pub struct PaperBrokerEngine {
    pub account_id: String,
    pub currency: String,
    pub initial_cash: Decimal,
    pub cash: Decimal,
    pub realized_pnl: Decimal,
    pub daily_pnl: Decimal,
    pub orders_today: usize,
    pub policy: RiskPolicy,
    pub positions: HashMap<InstrumentId, PaperPosition>,
}

impl PaperBrokerEngine {
    pub fn new(
        account_id: impl Into<String>,
        currency: impl Into<String>,
        initial_cash: Decimal,
    ) -> Self {
        Self {
            account_id: account_id.into(),
            currency: currency.into(),
            initial_cash,
            cash: initial_cash,
            realized_pnl: Decimal::ZERO,
            daily_pnl: Decimal::ZERO,
            orders_today: 0,
            policy: RiskPolicy::default(),
            positions: HashMap::new(),
        }
    }

    pub fn activate_kill_switch(&mut self) {
        self.policy.kill_switch_active = true;
    }

    pub fn reset_kill_switch(&mut self) {
        self.policy.kill_switch_active = false;
    }

    pub fn portfolio_snapshot(
        &self,
        marks: &HashMap<InstrumentId, Decimal>,
    ) -> PaperPortfolioSnapshot {
        let mut mv = Decimal::ZERO;
        let mut gross = Decimal::ZERO;
        let mut positions: Vec<PaperPosition> = self.positions.values().cloned().collect();
        positions.sort_by(|a, b| a.instrument_id.cmp(&b.instrument_id));
        for p in &positions {
            let mark = marks.get(&p.instrument_id).copied().unwrap_or(p.avg_cost);
            let val = p.qty * mark;
            mv += val;
            gross += val.abs();
        }
        PaperPortfolioSnapshot {
            simulated: true,
            account_id: self.account_id.clone(),
            currency: self.currency.clone(),
            cash: self.cash,
            equity: self.cash + mv,
            realized_pnl: self.realized_pnl,
            gross_exposure: gross,
            kill_switch_active: self.policy.kill_switch_active,
            positions,
        }
    }

    /// Submits a strictly simulated paper order against `next_eligible_price`.
    #[allow(clippy::too_many_arguments)]
    pub fn submit_simulated_order(
        &mut self,
        idempotency_key: &str,
        instrument_id: &InstrumentId,
        side: OrderSide,
        qty: Decimal,
        next_eligible_price: Decimal,
        feed_is_stale: bool,
        marks: &HashMap<InstrumentId, Decimal>,
    ) -> Result<(PaperOrder, Option<PaperFill>, Vec<LedgerEntry>), MarketError> {
        let now = chrono::Utc::now().timestamp_millis();
        let order_id = format!("sim-ord-{}", uuid::Uuid::new_v4());

        let reject = |reason: String| -> (PaperOrder, Option<PaperFill>, Vec<LedgerEntry>) {
            (
                PaperOrder {
                    id: order_id.clone(),
                    account_id: self.account_id.clone(),
                    idempotency_key: idempotency_key.to_string(),
                    instrument_id: instrument_id.clone(),
                    side,
                    qty,
                    limit_price: Some(next_eligible_price),
                    status: PaperOrderStatus::Rejected,
                    rejection_reason: Some(reason),
                    created_ts: now,
                    simulated: true,
                },
                None,
                Vec::new(),
            )
        };

        if self.policy.kill_switch_active {
            return Ok(reject("SIMULATED Kill Switch is active".into()));
        }
        if feed_is_stale {
            return Ok(reject("Feed is stale; simulated execution blocked".into()));
        }
        if let Err(e) = validate_lot_rule(instrument_id, qty) {
            return Ok(reject(e.to_string()));
        }
        if self.orders_today >= self.policy.max_orders_per_day {
            return Ok(reject("Daily simulated order limit reached".into()));
        }
        let snap = self.portfolio_snapshot(marks);
        let equity_f = snap.equity.to_f64().unwrap_or(0.0).max(1.0);
        if (-self.daily_pnl.to_f64().unwrap_or(0.0)) / equity_f > self.policy.max_daily_loss_pct {
            return Ok(reject("Daily simulated loss limit breached".into()));
        }

        let exec_px_raw = match side {
            OrderSide::Buy => {
                next_eligible_price
                    * Decimal::from_f64_retain(1.0 + self.policy.slippage_bps / 10_000.0)
                        .unwrap_or(Decimal::ONE)
            }
            OrderSide::Sell => {
                next_eligible_price
                    * Decimal::from_f64_retain(1.0 - self.policy.slippage_bps / 10_000.0)
                        .unwrap_or(Decimal::ONE)
            }
        };
        let fill_price =
            if instrument_id.venue == "IDX" && instrument_id.asset_class == AssetClass::Equity {
                normalize_idx_tick(exec_px_raw)
            } else {
                exec_px_raw.round_dp(6)
            };
        let notional = (qty * fill_price).round_dp(4);
        let fees = (notional
            * Decimal::from_f64_retain(self.policy.fee_bps / 10_000.0).unwrap_or(Decimal::ZERO))
        .round_dp(4);
        let slippage = ((fill_price - next_eligible_price).abs() * qty).round_dp(4);

        match side {
            OrderSide::Buy => {
                let total_cost = notional + fees;
                if total_cost > self.cash {
                    return Ok(reject("Insufficient simulated cash".into()));
                }
                let max_pos_val = Decimal::from_f64_retain(equity_f * self.policy.max_position_pct)
                    .unwrap_or(self.cash);
                let existing_val = self
                    .positions
                    .get(instrument_id)
                    .map(|p| p.qty * fill_price)
                    .unwrap_or(Decimal::ZERO);
                if existing_val + notional > max_pos_val {
                    return Ok(reject("Max single-position exposure cap exceeded".into()));
                }
                let max_gross_val =
                    Decimal::from_f64_retain(equity_f * self.policy.max_gross_exposure_pct)
                        .unwrap_or(self.cash);
                if snap.gross_exposure + notional > max_gross_val {
                    return Ok(reject("Max gross exposure cap exceeded".into()));
                }
                self.cash -= total_cost;
                let entry = self
                    .positions
                    .entry(instrument_id.clone())
                    .or_insert(PaperPosition {
                        instrument_id: instrument_id.clone(),
                        qty: Decimal::ZERO,
                        avg_cost: Decimal::ZERO,
                    });
                let new_qty = entry.qty + qty;
                entry.avg_cost = ((entry.qty * entry.avg_cost) + notional) / new_qty;
                entry.qty = new_qty;
            }
            OrderSide::Sell => {
                let Some(pos) = self.positions.get_mut(instrument_id) else {
                    return Ok(reject("No simulated position to sell".into()));
                };
                if pos.qty < qty {
                    return Ok(reject("Insufficient simulated position quantity".into()));
                }
                let pnl = (fill_price - pos.avg_cost) * qty - fees;
                self.realized_pnl += pnl;
                self.daily_pnl += pnl;
                self.cash += notional - fees;
                pos.qty -= qty;
                if pos.qty == Decimal::ZERO {
                    self.positions.remove(instrument_id);
                }
            }
        }
        self.orders_today += 1;

        let order = PaperOrder {
            id: order_id.clone(),
            account_id: self.account_id.clone(),
            idempotency_key: idempotency_key.to_string(),
            instrument_id: instrument_id.clone(),
            side,
            qty,
            limit_price: Some(next_eligible_price),
            status: PaperOrderStatus::Filled,
            rejection_reason: None,
            created_ts: now,
            simulated: true,
        };
        let fill = PaperFill {
            id: format!("sim-fill-{}", uuid::Uuid::new_v4()),
            order_id: Some(order_id.clone()),
            run_id: None,
            instrument_id: instrument_id.clone(),
            side,
            qty,
            price: fill_price,
            fees,
            slippage,
            timestamp: now,
            simulated: true,
        };

        // Balanced double-entry ledger records (cash delta + asset notional + fee)
        let tx_id = format!("tx-{}", uuid::Uuid::new_v4());
        let cash_delta = match side {
            OrderSide::Buy => -(notional + fees),
            OrderSide::Sell => notional - fees,
        };
        let asset_delta = match side {
            OrderSide::Buy => notional,
            OrderSide::Sell => -notional,
        };
        let entries = vec![
            LedgerEntry {
                id: format!("le-{}", uuid::Uuid::new_v4()),
                account_id: self.account_id.clone(),
                transaction_id: tx_id.clone(),
                currency: self.currency.clone(),
                amount: cash_delta,
                kind: "cash".into(),
                ts: now,
            },
            LedgerEntry {
                id: format!("le-{}", uuid::Uuid::new_v4()),
                account_id: self.account_id.clone(),
                transaction_id: tx_id.clone(),
                currency: instrument_id.symbol.clone(),
                amount: asset_delta,
                kind: "position_notional".into(),
                ts: now,
            },
            LedgerEntry {
                id: format!("le-{}", uuid::Uuid::new_v4()),
                account_id: self.account_id.clone(),
                transaction_id: tx_id,
                currency: self.currency.clone(),
                amount: fees,
                kind: "fee_expense".into(),
                ts: now,
            },
        ];
        // Double-entry invariant: cash_delta + asset_delta + fees == 0
        debug_assert_eq!(
            cash_delta + asset_delta + fees,
            Decimal::from_str("0").unwrap()
        );

        Ok((order, Some(fill), entries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idx_lot_tick_kill_switch_and_double_entry_balance() {
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let mut broker = PaperBrokerEngine::new("default", "IDR", Decimal::from(100_000_000));
        let marks = HashMap::new();

        // Non-100 lot rejected
        let (bad_lot, _, _) = broker
            .submit_simulated_order(
                "k1",
                &bbca,
                OrderSide::Buy,
                Decimal::from(50),
                Decimal::from(10000),
                false,
                &marks,
            )
            .unwrap();
        assert_eq!(bad_lot.status, PaperOrderStatus::Rejected);

        // Stale feed rejected
        let (stale, _, _) = broker
            .submit_simulated_order(
                "k2",
                &bbca,
                OrderSide::Buy,
                Decimal::from(100),
                Decimal::from(10000),
                true,
                &marks,
            )
            .unwrap();
        assert_eq!(stale.status, PaperOrderStatus::Rejected);

        // Valid 1000 shares (10 lots) fills and balances double-entry ledger
        let (ok_ord, fill, entries) = broker
            .submit_simulated_order(
                "k3",
                &bbca,
                OrderSide::Buy,
                Decimal::from(1000),
                Decimal::from(10000),
                false,
                &marks,
            )
            .unwrap();
        assert_eq!(ok_ord.status, PaperOrderStatus::Filled);
        assert!(fill.is_some());
        let sum: Decimal = entries.iter().map(|e| e.amount).sum();
        assert_eq!(sum, Decimal::ZERO);

        // Kill switch blocks orders
        broker.activate_kill_switch();
        let (killed, _, _) = broker
            .submit_simulated_order(
                "k4",
                &bbca,
                OrderSide::Buy,
                Decimal::from(100),
                Decimal::from(10000),
                false,
                &marks,
            )
            .unwrap();
        assert_eq!(killed.status, PaperOrderStatus::Rejected);
    }
}
