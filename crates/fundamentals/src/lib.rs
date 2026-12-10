//! Sector-aware fundamental analysis, accounting reconciliation, banking metrics,
//! DCF sensitivity grid, and transparent peer percentile rating (R06, R19, FD-01..FD-03).

use market_plus_domain::{Filing, FinancialFact, MarketError};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const FORMULA_VERSION: &str = "2.7.0";

const CORE_FUNDAMENTAL_CONCEPTS: &[&str] = &[
    "revenue",
    "net_income",
    "total_assets",
    "total_liabilities",
    "total_equity",
    "operating_cash_flow",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalRatios {
    pub filing_id: String,
    pub period_end: String,
    pub published_ts: i64,
    #[serde(default)]
    pub available_ts: i64,
    #[serde(default)]
    pub formula_version: String,
    pub currency: String,
    #[serde(default)]
    pub coverage_pct: f64,
    #[serde(default)]
    pub missing_concepts: Vec<String>,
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
    pub cash_flow_quality: Option<f64>,
    pub nim_pct: Option<f64>,
    pub npl_pct: Option<f64>,
    pub car_pct: Option<f64>,
    pub ldr_pct: Option<f64>,
    pub casa_pct: Option<f64>,
    pub cost_to_income_pct: Option<f64>,
    pub balance_sheet_reconciled: bool,
    pub accounting_discrepancy: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerSnapshot {
    pub symbol: String,
    pub sector: String,
    pub ratios: FundamentalRatios,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerRankedResult {
    pub symbol: String,
    pub sector: String,
    pub peer_score: f64,
    pub rating: String,
    pub top_drivers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompsSummary {
    pub sector: String,
    pub peer_count: usize,
    pub median_pe: Option<f64>,
    pub median_pb: Option<f64>,
    pub median_roe_pct: Option<f64>,
    pub median_ev_ebitda: Option<f64>,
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
    let cash_flow_quality = match (ocf, net_income) {
        (Some(o), Some(ni)) if ni.abs() > 1e-9 => Some(o / ni),
        _ => None,
    };

    let missing_concepts: Vec<String> = CORE_FUNDAMENTAL_CONCEPTS
        .iter()
        .filter(|&&c| fact_val(&map, c).is_none())
        .map(|&c| c.to_string())
        .collect();
    let coverage_pct = ((CORE_FUNDAMENTAL_CONCEPTS.len() - missing_concepts.len()) as f64
        / CORE_FUNDAMENTAL_CONCEPTS.len() as f64)
        * 100.0;

    FundamentalRatios {
        filing_id: filing.id.clone(),
        period_end: filing.period_end.clone(),
        published_ts: filing.published_ts,
        available_ts: filing.published_ts,
        formula_version: FORMULA_VERSION.into(),
        currency: filing.currency.clone(),
        coverage_pct,
        missing_concepts,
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
        cash_flow_quality,
        nim_pct: fact_val(&map, "nim_pct"),
        npl_pct: fact_val(&map, "npl_pct"),
        car_pct: fact_val(&map, "car_pct"),
        ldr_pct: fact_val(&map, "ldr_pct"),
        casa_pct: fact_val(&map, "casa_pct"),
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

fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let pos = q.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        sorted[lo] + (pos - lo as f64) * (sorted[hi] - sorted[lo])
    }
}

fn median_opt(vals: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let mut clean: Vec<f64> = vals.flatten().filter(|v| v.is_finite()).collect();
    if clean.is_empty() {
        return None;
    }
    clean.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(quantile(&clean, 0.5))
}

/// Winsorizes peer factor values at the 5th and 95th percentiles, computes percentile ranks,
/// and returns a 0..100 composite peer score (`Buy` >= 65, `Sell` <= 35, else `Hold`) with top 3 drivers.
pub fn winsorize_and_rank_peers(peers: &[PeerSnapshot]) -> Vec<PeerRankedResult> {
    if peers.is_empty() {
        return Vec::new();
    }
    let percentile_map = |extract: &dyn Fn(&FundamentalRatios) -> Option<f64>,
                          higher_is_better: bool|
     -> HashMap<usize, f64> {
        let mut items: Vec<(usize, f64)> = peers
            .iter()
            .enumerate()
            .filter_map(|(i, p)| extract(&p.ratios).filter(|v| v.is_finite()).map(|v| (i, v)))
            .collect();
        if items.is_empty() {
            return HashMap::new();
        }
        let mut sorted_vals: Vec<f64> = items.iter().map(|(_, v)| *v).collect();
        sorted_vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p05 = quantile(&sorted_vals, 0.05);
        let p95 = quantile(&sorted_vals, 0.95);
        for (_, v) in &mut items {
            *v = v.clamp(p05, p95);
        }
        let min_v = items.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
        let max_v = items
            .iter()
            .map(|(_, v)| *v)
            .fold(f64::NEG_INFINITY, f64::max);
        let span = max_v - min_v;
        items
            .into_iter()
            .map(|(i, v)| {
                let norm = if span <= 1e-12 {
                    50.0
                } else {
                    let raw = ((v - min_v) / span) * 100.0;
                    if higher_is_better {
                        raw
                    } else {
                        100.0 - raw
                    }
                };
                (i, norm)
            })
            .collect()
    };

    let roe_pct = percentile_map(&|r| r.roe_pct, true);
    let margin_pct = percentile_map(&|r| r.net_margin_pct, true);
    let pe_pct = percentile_map(&|r| r.pe_ratio, false);
    let pb_pct = percentile_map(&|r| r.pb_ratio, false);
    let nim_pct = percentile_map(&|r| r.nim_pct, true);
    let npl_pct = percentile_map(&|r| r.npl_pct, false);

    peers
        .iter()
        .enumerate()
        .map(|(idx, peer)| {
            let mut factor_scores: Vec<(&'static str, f64, f64)> = Vec::new();
            if let Some(s) = roe_pct.get(&idx) {
                factor_scores.push(("ROE percentile", *s, 0.25));
            }
            if let Some(s) = margin_pct.get(&idx) {
                factor_scores.push(("Net Margin percentile", *s, 0.20));
            }
            if let Some(s) = pe_pct.get(&idx) {
                factor_scores.push(("P/E valuation percentile", *s, 0.20));
            }
            if let Some(s) = pb_pct.get(&idx) {
                factor_scores.push(("P/B valuation percentile", *s, 0.15));
            }
            if let Some(s) = nim_pct.get(&idx) {
                factor_scores.push(("NIM percentile", *s, 0.10));
            }
            if let Some(s) = npl_pct.get(&idx) {
                factor_scores.push(("Asset quality (NPL) percentile", *s, 0.10));
            }
            let total_w: f64 = factor_scores.iter().map(|(_, _, w)| *w).sum();
            let peer_score = if total_w > 1e-9 {
                factor_scores.iter().map(|(_, s, w)| s * w).sum::<f64>() / total_w
            } else {
                50.0
            };
            factor_scores.sort_by(|a, b| {
                (b.1 - 50.0)
                    .abs()
                    .partial_cmp(&(a.1 - 50.0).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let top_drivers = factor_scores
                .into_iter()
                .take(3)
                .map(|(label, score, _)| format!("{label}: {score:.0}/100"))
                .collect();
            let rating = if peer_score >= 65.0 {
                "Buy"
            } else if peer_score <= 35.0 {
                "Sell"
            } else {
                "Hold"
            };
            PeerRankedResult {
                symbol: peer.symbol.clone(),
                sector: peer.sector.clone(),
                peer_score,
                rating: rating.into(),
                top_drivers,
            }
        })
        .collect()
}

/// Computes sector comparable companies (Comps) median multiples.
pub fn compute_comps_summary(sector: &str, peers: &[PeerSnapshot]) -> CompsSummary {
    CompsSummary {
        sector: sector.into(),
        peer_count: peers.len(),
        median_pe: median_opt(peers.iter().map(|p| p.ratios.pe_ratio)),
        median_pb: median_opt(peers.iter().map(|p| p.ratios.pb_ratio)),
        median_roe_pct: median_opt(peers.iter().map(|p| p.ratios.roe_pct)),
        median_ev_ebitda: median_opt(peers.iter().map(|p| p.ratios.ev_ebitda)),
    }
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
        assert_eq!(r.formula_version, FORMULA_VERSION);
        assert_eq!(r.available_ts, filing.published_ts);
        assert!(r.coverage_pct < 100.0);
        assert!(r.missing_concepts.contains(&"revenue".to_string()));
        assert!(r
            .missing_concepts
            .contains(&"operating_cash_flow".to_string()));
        assert!(r.pe_ratio.is_none());
        assert!(r.pe_note.is_some());
        assert!(r.balance_sheet_reconciled);
        assert!(r.nim_pct.is_none()); // Missing banking metric stays None, never 0
        assert!(r.ldr_pct.is_none());
        assert!(r.casa_pct.is_none());
    }

    #[test]
    fn peer_winsorization_ranking_and_comps_summary() {
        let mk_peer = |sym: &str, pe: f64, pb: f64, roe: f64, margin: f64| PeerSnapshot {
            symbol: sym.into(),
            sector: "Banking".into(),
            ratios: FundamentalRatios {
                filing_id: format!("f-{sym}"),
                period_end: "2026-09-30".into(),
                published_ts: 1000,
                available_ts: 1000,
                formula_version: FORMULA_VERSION.into(),
                currency: "IDR".into(),
                coverage_pct: 100.0,
                missing_concepts: Vec::new(),
                pe_ratio: Some(pe),
                pe_note: None,
                pb_ratio: Some(pb),
                ev_ebitda: Some(pe * 0.8),
                roe_pct: Some(roe),
                roa_pct: Some(3.0),
                net_margin_pct: Some(margin),
                debt_to_equity: None,
                current_ratio: None,
                fcf: None,
                cash_flow_quality: Some(1.1),
                nim_pct: Some(5.2),
                npl_pct: Some(1.8),
                car_pct: Some(25.0),
                ldr_pct: Some(72.0),
                casa_pct: Some(78.0),
                cost_to_income_pct: Some(34.0),
                balance_sheet_reconciled: true,
                accounting_discrepancy: Some(0.0),
            },
        };
        let peers = vec![
            mk_peer("BBCA", 18.0, 3.8, 22.0, 48.0),
            mk_peer("BBRI", 11.0, 2.1, 18.5, 36.0),
            mk_peer("WEAK", 34.0, 5.0, 6.0, 11.0),
        ];
        let ranked = winsorize_and_rank_peers(&peers);
        assert_eq!(ranked.len(), 3);
        assert!(ranked[0].peer_score > ranked[2].peer_score);
        assert_eq!(ranked[2].rating, "Sell");
        let comps = compute_comps_summary("Banking", &peers);
        assert_eq!(comps.peer_count, 3);
        assert!((comps.median_pe.unwrap() - 18.0).abs() < 1e-9);
    }
}
