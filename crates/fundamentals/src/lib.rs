//! Sector-aware fundamental analysis, accounting reconciliation, banking metrics,
//! DCF sensitivity grid, and transparent peer percentile rating (R06, R19, FD-01..FD-03).

use market_plus_domain::{Filing, FinancialFact, MarketError};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalRatios {
    pub filing_id: String,
    pub period_end: String,
    pub published_ts: i64,
    pub currency: String,
    pub pe_ratio: Option<f64>,
    pub pe_note: Option<String>,
    pub pb_ratio: Option<f64>,
    pub ev_ebitda: Option<f64>,
    pub roe_pct: Option<f64>,
    pub roa_pct: Option<f64>,
    pub net_margin_pct: Option<f64>,
    pub debt_to_equity: Option<f64>,
    pub current_ratio: Option<f64>,
    pub fcf: Option<f64>,
    pub nim_pct: Option<f64>,
    pub npl_pct: Option<f64>,
    pub car_pct: Option<f64>,
    pub cost_to_income_pct: Option<f64>,
    pub balance_sheet_reconciled: bool,
    pub accounting_discrepancy: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalRating {
    pub rating: String,
    pub composite_score: f64,
    pub drivers: Vec<String>,
    pub rating_changed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcfInputs {
    pub base_fcf: f64,
    pub growth_rate: f64,
    pub discount_rate: f64,
    pub terminal_growth: f64,
    pub projection_years: u32,
    pub net_debt: f64,
    pub shares_outstanding: f64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcfSensitivityCell {
    pub discount_rate: f64,
    pub terminal_growth: f64,
    pub intrinsic_per_share: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcfValuation {
    pub enterprise_value: f64,
    pub equity_value: f64,
    pub intrinsic_per_share: f64,
    pub currency: String,
    pub sensitivity_grid: Vec<DcfSensitivityCell>,
}

fn fact_val(map: &HashMap<&str, f64>, key: &str) -> Option<f64> {
    map.get(key).copied()
}

pub fn compute_ratios(
    filing: &Filing,
    facts: &[FinancialFact],
    share_price: Option<f64>,
    shares_outstanding: Option<f64>,
) -> FundamentalRatios {
    let mut map: HashMap<&str, f64> = HashMap::new();
    for f in facts {
        if let Some(v) = f.value.and_then(|d| d.to_f64()) {
            map.insert(f.concept.as_str(), v * f.scale as f64);
        }
    }

    let revenue = fact_val(&map, "revenue");
    let net_income = fact_val(&map, "net_income");
    let total_assets = fact_val(&map, "total_assets");
    let total_liabilities = fact_val(&map, "total_liabilities");
    let total_equity = fact_val(&map, "total_equity");
    let current_assets = fact_val(&map, "current_assets");
    let current_liabilities = fact_val(&map, "current_liabilities");
    let ebitda = fact_val(&map, "ebitda");
    let cash = fact_val(&map, "cash_and_equivalents");
    let total_debt = fact_val(&map, "total_debt").or(total_liabilities);
    let ocf = fact_val(&map, "operating_cash_flow");
    let capex = fact_val(&map, "capex").unwrap_or(0.0);

    let (balance_sheet_reconciled, accounting_discrepancy) =
        match (total_assets, total_liabilities, total_equity) {
            (Some(a), Some(l), Some(e)) => {
                let diff = (a - (l + e)).abs();
                let tol = a.abs().max(1.0) * 0.005;
                (diff <= tol, Some(diff))
            }
            _ => (false, None),
        };

    let eps = match (net_income, shares_outstanding) {
        (Some(ni), Some(sh)) if sh > 0.0 => Some(ni / sh),
        _ => fact_val(&map, "eps"),
    };

    let (pe_ratio, pe_note) = match (share_price, eps) {
        (Some(px), Some(e)) if e > 0.0 => (Some(px / e), None),
        (Some(_), Some(e)) if e <= 0.0 => {
            (None, Some("Not meaningful (negative or zero EPS)".into()))
        }
        _ => (None, None),
    };

    let pb_ratio = match (share_price, shares_outstanding, total_equity) {
        (Some(px), Some(sh), Some(eq)) if eq > 0.0 && sh > 0.0 => Some((px * sh) / eq),
        _ => None,
    };

    let ev_ebitda = match (share_price, shares_outstanding, ebitda) {
        (Some(px), Some(sh), Some(eb)) if eb > 0.0 && sh > 0.0 => {
            let mcap = px * sh;
            let ev = mcap + total_debt.unwrap_or(0.0) - cash.unwrap_or(0.0);
            Some(ev / eb)
        }
        _ => None,
    };

    let roe_pct = match (net_income, total_equity) {
        (Some(ni), Some(eq)) if eq > 0.0 => Some((ni / eq) * 100.0),
        _ => None,
    };
    let roa_pct = match (net_income, total_assets) {
        (Some(ni), Some(a)) if a > 0.0 => Some((ni / a) * 100.0),
        _ => None,
    };
    let net_margin_pct = match (net_income, revenue) {
        (Some(ni), Some(rev)) if rev > 0.0 => Some((ni / rev) * 100.0),
        _ => None,
    };
    let debt_to_equity = match (total_debt, total_equity) {
        (Some(d), Some(eq)) if eq > 0.0 => Some(d / eq),
        _ => None,
    };
    let current_ratio = match (current_assets, current_liabilities) {
        (Some(ca), Some(cl)) if cl > 0.0 => Some(ca / cl),
        _ => None,
    };
    let fcf = ocf.map(|o| o - capex.abs());

    FundamentalRatios {
        filing_id: filing.id.clone(),
        period_end: filing.period_end.clone(),
        published_ts: filing.published_ts,
        currency: filing.currency.clone(),
        pe_ratio,
        pe_note,
        pb_ratio,
        ev_ebitda,
        roe_pct,
        roa_pct,
        net_margin_pct,
        debt_to_equity,
        current_ratio,
        fcf,
        nim_pct: fact_val(&map, "nim_pct"),
        npl_pct: fact_val(&map, "npl_pct"),
        car_pct: fact_val(&map, "car_pct"),
        cost_to_income_pct: fact_val(&map, "cost_to_income_pct"),
        balance_sheet_reconciled,
        accounting_discrepancy,
    }
}

pub fn rate_fundamentals(
    ratios: &FundamentalRatios,
    prior_rating: Option<&str>,
) -> FundamentalRating {
    let mut score: f64 = 50.0;
    let mut drivers = Vec::new();
    if let Some(roe) = ratios.roe_pct {
        if roe >= 15.0 {
            score += 18.0;
            drivers.push(format!("Strong ROE ({roe:.1}%)"));
        } else if roe < 8.0 {
            score -= 12.0;
            drivers.push(format!("Weak ROE ({roe:.1}%)"));
        }
    }
    if let Some(pe) = ratios.pe_ratio {
        if pe <= 18.0 {
            score += 12.0;
            drivers.push(format!("Reasonable PE ({pe:.1}x)"));
        } else if pe > 35.0 {
            score -= 10.0;
            drivers.push(format!("Elevated PE ({pe:.1}x)"));
        }
    }
    if let Some(nim) = ratios.nim_pct {
        if nim >= 4.5 {
            score += 10.0;
            drivers.push(format!("Healthy Bank NIM ({nim:.2}%)"));
        }
    }
    if let Some(npl) = ratios.npl_pct {
        if npl <= 2.5 {
            score += 8.0;
            drivers.push(format!("Controlled NPL ({npl:.2}%)"));
        } else if npl > 4.0 {
            score -= 15.0;
            drivers.push(format!("Elevated NPL ({npl:.2}%)"));
        }
    }
    if let Some(de) = ratios.debt_to_equity {
        if de > 2.5 && ratios.nim_pct.is_none() {
            score -= 10.0;
            drivers.push(format!("High leverage D/E ({de:.2}x)"));
        }
    }
    let rating = if score >= 68.0 {
        "Buy"
    } else if score >= 45.0 {
        "Hold"
    } else {
        "Sell"
    };
    let changed = prior_rating.map(|p| p != rating).unwrap_or(false);
    FundamentalRating {
        rating: rating.into(),
        composite_score: score.clamp(0.0, 100.0),
        drivers: drivers.into_iter().take(3).collect(),
        rating_changed: changed,
    }
}

pub fn compute_dcf(inputs: &DcfInputs) -> Result<DcfValuation, MarketError> {
    if inputs.shares_outstanding <= 0.0 {
        return Err(MarketError::InvalidInput(
            "shares_outstanding must be > 0".into(),
        ));
    }
    if inputs.discount_rate <= inputs.terminal_growth {
        return Err(MarketError::InvalidInput(
            "discount_rate must be strictly greater than terminal_growth".into(),
        ));
    }
    let calc = |wacc: f64, tg: f64| -> Option<(f64, f64, f64)> {
        if wacc <= tg {
            return None;
        }
        let mut pv = 0.0;
        let mut cf = inputs.base_fcf;
        for yr in 1..=inputs.projection_years.max(1) {
            cf *= 1.0 + inputs.growth_rate;
            pv += cf / (1.0 + wacc).powi(yr as i32);
        }
        let tv = (cf * (1.0 + tg)) / (wacc - tg);
        let pv_tv = tv / (1.0 + wacc).powi(inputs.projection_years.max(1) as i32);
        let ev = pv + pv_tv;
        let eq = ev - inputs.net_debt;
        Some((ev, eq, eq / inputs.shares_outstanding))
    };

    let (ev, eq, per_share) = calc(inputs.discount_rate, inputs.terminal_growth)
        .ok_or_else(|| MarketError::InvalidInput("Invalid DCF rates".into()))?;
    let mut grid = Vec::new();
    for dw in [-0.02, -0.01, 0.0, 0.01, 0.02] {
        for dt in [-0.01, 0.0, 0.01] {
            let w = (inputs.discount_rate + dw).max(0.03);
            let t = (inputs.terminal_growth + dt).max(0.0);
            grid.push(DcfSensitivityCell {
                discount_rate: w,
                terminal_growth: t,
                intrinsic_per_share: calc(w, t).map(|x| x.2),
            });
        }
    }
    Ok(DcfValuation {
        enterprise_value: ev,
        equity_value: eq,
        intrinsic_per_share: per_share,
        currency: inputs.currency.clone(),
        sensitivity_grid: grid,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use market_plus_domain::{AssetClass, InstrumentId};
    use rust_decimal::Decimal;

    #[test]
    fn negative_earnings_flags_pe_not_meaningful_and_missing_banking_stays_none() {
        let iid = InstrumentId::new("IDX", "TEST", AssetClass::Equity, "IDR").unwrap();
        let filing = Filing {
            id: "fil-1".into(),
            instrument_id: iid,
            period_end: "2026-09-30".into(),
            published_ts: 1_790_000_000_000,
            received_ts: 1_790_000_010_000,
            revision: 1,
            currency: "IDR".into(),
            source_url: "https://www.idx.co.id".into(),
            content_hash: "abc".into(),
        };
        let facts = vec![
            FinancialFact {
                filing_id: "fil-1".into(),
                concept: "net_income".into(),
                dimension: "default".into(),
                period_start: "2026-01-01".into(),
                period_end: "2026-09-30".into(),
                value: Some(Decimal::from(-100)),
                unit: "IDR".into(),
                scale: 1,
                page: Some(1),
                confidence: 1.0,
            },
            FinancialFact {
                filing_id: "fil-1".into(),
                concept: "total_assets".into(),
                dimension: "default".into(),
                period_start: "2026-09-30".into(),
                period_end: "2026-09-30".into(),
                value: Some(Decimal::from(1000)),
                unit: "IDR".into(),
                scale: 1,
                page: Some(2),
                confidence: 1.0,
            },
            FinancialFact {
                filing_id: "fil-1".into(),
                concept: "total_liabilities".into(),
                dimension: "default".into(),
                period_start: "2026-09-30".into(),
                period_end: "2026-09-30".into(),
                value: Some(Decimal::from(400)),
                unit: "IDR".into(),
                scale: 1,
                page: Some(2),
                confidence: 1.0,
            },
            FinancialFact {
                filing_id: "fil-1".into(),
                concept: "total_equity".into(),
                dimension: "default".into(),
                period_start: "2026-09-30".into(),
                period_end: "2026-09-30".into(),
                value: Some(Decimal::from(600)),
                unit: "IDR".into(),
                scale: 1,
                page: Some(2),
                confidence: 1.0,
            },
        ];
        let r = compute_ratios(&filing, &facts, Some(1000.0), Some(100.0));
        assert!(r.pe_ratio.is_none());
        assert!(r.pe_note.is_some());
        assert!(r.balance_sheet_reconciled);
        assert!(r.nim_pct.is_none()); // Missing banking metric stays None, never 0
    }
}
