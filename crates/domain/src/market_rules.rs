//! Data-driven market microstructure rules registry (IDX, Crypto, FX).
//! Used identically across data normalization, risk checks, and backtesting.

use crate::{AssetClass, InstrumentId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarketRuleProfile {
    pub profile_id: String,
    pub lot_size: f64,
    pub settlement_days: usize,
    pub buy_fee_bps: f64,
    pub sell_fee_bps: f64,
    pub half_spread_bps: f64,
    pub annual_trading_days: f64,
    pub has_ara_arb: bool,
    pub min_price: f64,
}

/// Returns the authoritative rule profile for an instrument based on asset class and venue.
pub fn rules_for_instrument(id: &InstrumentId) -> MarketRuleProfile {
    match id.asset_class {
        AssetClass::Equity if id.venue.eq_ignore_ascii_case("IDX") => MarketRuleProfile {
            profile_id: "idx_equity".into(),
            lot_size: 100.0,
            settlement_days: 2, // IDX T+2 cash settlement
            buy_fee_bps: 15.0,
            sell_fee_bps: 25.0, // includes 0.1% final sell tax
            half_spread_bps: 5.0,
            annual_trading_days: 245.0,
            has_ara_arb: true,
            min_price: 50.0,
        },
        AssetClass::Equity | AssetClass::Index => MarketRuleProfile {
            profile_id: "equity_general".into(),
            lot_size: 1.0,
            settlement_days: 2,
            buy_fee_bps: 10.0,
            sell_fee_bps: 10.0,
            half_spread_bps: 4.0,
            annual_trading_days: 252.0,
            has_ara_arb: false,
            min_price: 0.0,
        },
        AssetClass::Crypto => MarketRuleProfile {
            profile_id: "crypto_spot".into(),
            lot_size: 0.0001,
            settlement_days: 0,
            buy_fee_bps: 10.0,
            sell_fee_bps: 10.0,
            half_spread_bps: 3.0,
            annual_trading_days: 365.0,
            has_ara_arb: false,
            min_price: 0.0,
        },
        AssetClass::Fx => MarketRuleProfile {
            profile_id: "fx_spot".into(),
            lot_size: 1.0,
            settlement_days: 0,
            buy_fee_bps: 0.0,
            sell_fee_bps: 0.0,
            half_spread_bps: 2.0,
            annual_trading_days: 260.0,
            has_ara_arb: false,
            min_price: 0.0,
        },
    }
}

/// Returns the market tick size for a given instrument and price level.
pub fn tick_size_for_price(id: &InstrumentId, price: f64) -> f64 {
    match id.asset_class {
        AssetClass::Equity if id.venue.eq_ignore_ascii_case("IDX") => {
            if price < 200.0 {
                1.0
            } else if price < 500.0 {
                2.0
            } else if price < 2_000.0 {
                5.0
            } else if price < 5_000.0 {
                10.0
            } else {
                25.0
            }
        }
        AssetClass::Fx => {
            if id.quote_currency.eq_ignore_ascii_case("JPY") || id.symbol.contains("JPY") {
                0.001
            } else {
                0.00001
            }
        }
        AssetClass::Crypto => {
            if price >= 1_000.0 {
                0.01
            } else if price >= 10.0 {
                0.001
            } else if price >= 0.1 {
                0.0001
            } else {
                0.000001
            }
        }
        AssetClass::Equity | AssetClass::Index => 0.01,
    }
}

/// Rounds `price` to the nearest valid market tick, respecting venue price floors.
pub fn round_to_tick(id: &InstrumentId, price: f64) -> f64 {
    if !price.is_finite() || price <= 0.0 {
        return 0.0;
    }
    let rules = rules_for_instrument(id);
    let tick = tick_size_for_price(id, price);
    let rounded = (price / tick).round() * tick;
    let factor = (1.0 / tick).round().max(1.0);
    let normalized = (rounded * factor).round() / factor;
    normalized.max(rules.min_price)
}

/// Floors `qty` to the nearest valid board-lot multiple for the instrument.
pub fn round_to_lot(id: &InstrumentId, qty: f64) -> f64 {
    if !qty.is_finite() || qty <= 0.0 {
        return 0.0;
    }
    let rules = rules_for_instrument(id);
    if rules.lot_size >= 1.0 {
        ((qty / rules.lot_size).floor() * rules.lot_size).max(0.0)
    } else {
        let steps = (qty / rules.lot_size).floor();
        (steps * rules.lot_size).max(0.0)
    }
}

/// Computes BEI daily Auto Rejection Atas (ARA) and Auto Rejection Bawah (ARB) price bounds.
/// Uses BEI asymmetric/tiered schedule: +35% (<Rp200), +25% (Rp200..Rp5,000), +20% (>Rp5,000); ARB 15% with Rp50 floor.
pub fn ara_arb_bounds(id: &InstrumentId, prev_close: f64) -> (f64, f64) {
    let ara_pct = if prev_close < 200.0 {
        0.35
    } else if prev_close <= 5_000.0 {
        0.25
    } else {
        0.20
    };
    let arb_pct = 0.15;
    let upper = round_to_tick(id, prev_close * (1.0 + ara_pct));
    let lower = round_to_tick(id, (prev_close * (1.0 - arb_pct)).max(50.0));
    (lower, upper)
}

/// Returns true when an IDX bar is limit-locked so fills in that direction cannot execute.
pub fn is_ara_arb_locked(
    id: &InstrumentId,
    prev_close: f64,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
    is_buy: bool,
) -> bool {
    let rules = rules_for_instrument(id);
    if !rules.has_ara_arb || prev_close <= 0.0 {
        return false;
    }
    let (arb, ara) = ara_arb_bounds(id, prev_close);
    let eps = tick_size_for_price(id, prev_close) * 0.5;
    let locked_flat = (high - low).abs() <= eps && (open - close).abs() <= eps;
    if is_buy {
        locked_flat && (open - ara).abs() <= eps
    } else {
        locked_flat && (open - arb).abs() <= eps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bbca() -> InstrumentId {
        InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap()
    }

    fn btc() -> InstrumentId {
        InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap()
    }

    #[test]
    fn idx_lot_and_tick_normalization_matches_bei_rules() {
        let id = bbca();
        assert_eq!(round_to_lot(&id, 250.0), 200.0);
        assert_eq!(round_to_lot(&id, 99.0), 0.0);
        assert_eq!(round_to_tick(&id, 9134.0), 9125.0);
        assert_eq!(round_to_tick(&id, 30.0), 50.0);
        let rules = rules_for_instrument(&id);
        assert_eq!(rules.settlement_days, 2);
        assert_eq!(rules.annual_trading_days, 245.0);
    }

    #[test]
    fn ara_arb_lock_blocks_limit_locked_fills() {
        let id = bbca();
        let (arb, ara) = ara_arb_bounds(&id, 10_000.0);
        assert_eq!(ara, 12_000.0);
        assert_eq!(arb, 8_500.0);
        assert!(is_ara_arb_locked(
            &id, 10_000.0, 12_000.0, 12_000.0, 12_000.0, 12_000.0, true
        ));
        assert!(!is_ara_arb_locked(
            &id, 10_000.0, 12_000.0, 12_000.0, 12_000.0, 12_000.0, false
        ));
        assert!(!is_ara_arb_locked(
            &btc(),
            10_000.0,
            12_000.0,
            12_000.0,
            12_000.0,
            12_000.0,
            true
        ));
    }
}
