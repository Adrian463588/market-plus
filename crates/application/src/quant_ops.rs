//! Application facade methods for Sprint 2 Quant Terminal:
//! 7D/20D quantile forecasts, append-only ledger & maturity scoring,
//! declarative quantitative backtests & sweeps, data-quality checks,
//! multi-instrument comparison, workspace layouts, and multi-role AI analysts.

use crate::MarketPlusEngine;
use market_plus_backtest::{
    run_parameter_sweep, run_quant_backtest, QuantBacktestConfig, QuantBacktestReport, SweepReport,
};
use market_plus_domain::{Bar, EvidenceItem, InstrumentId, Interval, MarketError};
use market_plus_forecast::{
    run_horizon_forecast, score_matured_entry_checked, to_ledger_entry, ForecastReport,
};
use market_plus_indicators::{compute_bundle, rsi};
use market_plus_market_data::{evaluate_bar_quality, DataQualityReport};
use market_plus_retrieval::analysts::{
    AnalystConsensusReport, FactBundle, FactItem, ALLOWED_READ_ONLY_TOOLS,
};
use market_plus_storage::{
    ForecastWithEvaluation, StoredBacktestRun, StoredBacktestTrial, WorkspaceLayoutRecord,
};
use market_plus_strategy::{builtin_strategy, DeclarativeStrategy};
use rust_decimal::prelude::ToPrimitive;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareSeriesPoint {
    pub ts: i64,
    pub return_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareInstrumentSummary {
    pub instrument_key: String,
    pub bar_count: usize,
    pub total_return_pct: f64,
    pub annualized_vol_pct: f64,
    pub series: Vec<CompareSeriesPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareReport {
    pub instruments: Vec<CompareInstrumentSummary>,
    pub correlations: Vec<(String, String, f64)>,
}

impl MarketPlusEngine {
    pub fn evaluate_instrument_quality(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
    ) -> Result<DataQualityReport, MarketError> {
        let bars = self.store.query_bars(instrument_id, interval, None, 500)?;
        let now_ms = chrono::Utc::now().timestamp_millis();
        Ok(evaluate_bar_quality(&bars, interval, now_ms))
    }

    pub fn run_quant_backtest_preset(
        &self,
        instrument_id: &InstrumentId,
        strategy_id_or_toml: &str,
        cfg: &QuantBacktestConfig,
    ) -> Result<QuantBacktestReport, MarketError> {
        self.run_quant_backtest_preset_with_limit(instrument_id, strategy_id_or_toml, cfg, 1000)
    }

    pub fn run_quant_backtest_preset_with_limit(
        &self,
        instrument_id: &InstrumentId,
        strategy_id_or_toml: &str,
        cfg: &QuantBacktestConfig,
        lookback_bars: usize,
    ) -> Result<QuantBacktestReport, MarketError> {
        let spec = if strategy_id_or_toml.trim().contains('=')
            || strategy_id_or_toml.trim().starts_with('{')
        {
            DeclarativeStrategy::parse_toml_or_json(strategy_id_or_toml)?
        } else {
            builtin_strategy(strategy_id_or_toml)?
        };
        let bars = self.store.query_bars(
            instrument_id,
            Interval::D1,
            None,
            lookback_bars.clamp(30, 5000),
        )?;
        let ihsg = InstrumentId::new("IDX", "IHSG", market_plus_domain::AssetClass::Index, "IDR")?;
        let bench = self
            .store
            .query_bars(&ihsg, Interval::D1, None, lookback_bars.clamp(30, 5000))
            .ok();
        let report = run_quant_backtest(&spec, &bars, bench.as_deref(), cfg)?;
        let now_ms = chrono::Utc::now().timestamp_millis();
        let run_record = StoredBacktestRun {
            run_id: format!(
                "{}:{}",
                &report.config_hash[..12.min(report.config_hash.len())],
                &report.data_hash[..12.min(report.data_hash.len())]
            ),
            instrument_key: report.instrument_key.clone(),
            strategy_id: report.strategy_id.clone(),
            config_hash: report.config_hash.clone(),
            data_hash: report.data_hash.clone(),
            engine_version: report.engine_version.clone(),
            report_json: serde_json::to_string(&report).unwrap_or_default(),
            created_at_ts: now_ms,
        };
        let _ = self.store.save_backtest_run(&run_record);
        Ok(report)
    }

    pub fn run_quant_sweep(
        &self,
        instrument_id: &InstrumentId,
        fast_grid: &[usize],
        slow_grid: &[usize],
        cfg: &QuantBacktestConfig,
    ) -> Result<SweepReport, MarketError> {
        let bars = self
            .store
            .query_bars(instrument_id, Interval::D1, None, 1000)?;
        let sweep = run_parameter_sweep(&bars, fast_grid, slow_grid, cfg)?;
        let trial = StoredBacktestTrial {
            sweep_id: sweep.sweep_id.clone(),
            instrument_key: sweep.instrument_key.clone(),
            strategy_id: sweep.strategy_id.clone(),
            trial_count: sweep.trial_count,
            best_sharpe: sweep.best_sharpe,
            deflated_sharpe: sweep.deflated_sharpe,
            warning: sweep.deflated_sharpe_warning.clone(),
            created_at_ts: chrono::Utc::now().timestamp_millis(),
        };
        let _ = self.store.record_backtest_trial(&trial);
        Ok(sweep)
    }

    pub fn run_horizon_forecast_for_instrument(
        &self,
        instrument_id: &InstrumentId,
        horizon_days: usize,
        persist_to_ledger: bool,
    ) -> Result<ForecastReport, MarketError> {
        let bars = self
            .store
            .query_bars(instrument_id, Interval::D1, None, 1000)?;
        let report = run_horizon_forecast(&bars, horizon_days)?;
        if persist_to_ledger {
            let now_ms = chrono::Utc::now().timestamp_millis();
            let entry = to_ledger_entry(&report, now_ms);
            let _ = self.store.append_forecast_ledger(&entry);
        }
        Ok(report)
    }

    pub fn score_matured_forecasts(
        &self,
        instrument_id: Option<&InstrumentId>,
    ) -> Result<Vec<ForecastWithEvaluation>, MarketError> {
        let key = instrument_id.map(|i| i.canonical_key());
        let rows = self.store.list_forecast_ledger(key.as_deref(), 50)?;
        let now_ms = chrono::Utc::now().timestamp_millis();
        for item in &rows {
            if item.evaluation.is_some() || now_ms < item.forecast.maturity_ts {
                continue;
            }
            if let Ok(iid) = InstrumentId::parse_canonical(&item.forecast.instrument_key) {
                if let Ok(bars) = self.store.query_bars(&iid, Interval::D1, None, 400) {
                    if let Some(matured_bar) = bars
                        .iter()
                        .find(|b| b.close_ts >= item.forecast.maturity_ts)
                    {
                        let realized = matured_bar.close.to_f64().unwrap_or(0.0);
                        if realized > 0.0 {
                            if let Ok(eval) =
                                score_matured_entry_checked(&item.forecast, realized, now_ms)
                            {
                                let _ = self.store.record_forecast_evaluation(&eval);
                            }
                        }
                    }
                }
            }
        }
        self.store.list_forecast_ledger(key.as_deref(), 50)
    }

    pub fn build_fact_bundle(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<FactBundle, MarketError> {
        let canonical = instrument_id.canonical_key();
        let bars = self
            .store
            .query_bars(instrument_id, Interval::D1, None, 400)?;
        let now_iso = chrono::Utc::now().to_rfc3339();
        let mut facts = Vec::new();

        if let Some(last) = bars.last() {
            let close = last.close.to_f64().unwrap_or(0.0);
            facts.push(FactItem {
                id: "F01".into(),
                category: "price".into(),
                label: "Last close price".into(),
                value_str: format!("{close:.2} {}", instrument_id.quote_currency),
                numeric_val: Some(close),
                source: last.provider_id.clone(),
                as_of_ts: last.close_ts,
            });
        }
        if bars.len() >= 22 {
            let cs: Vec<f64> = bars
                .iter()
                .map(|b| b.close.to_f64().unwrap_or(0.0))
                .collect();
            if let Ok(r) = rsi(&cs, 14) {
                if let Some(Some(val)) = r.last() {
                    facts.push(FactItem {
                        id: "F02".into(),
                        category: "technical".into(),
                        label: "RSI(14)".into(),
                        value_str: format!("{val:.2}"),
                        numeric_val: Some(*val),
                        source: "indicators".into(),
                        as_of_ts: bars.last().map(|b| b.close_ts).unwrap_or(0),
                    });
                }
            }
            if let Ok(bundle) = compute_bundle(&bars) {
                if let Some(sma20) = bundle
                    .get("sma_20")
                    .or_else(|| bundle.get("sma20"))
                    .and_then(|v| v.last().copied().flatten())
                {
                    facts.push(FactItem {
                        id: "F03".into(),
                        category: "technical".into(),
                        label: "SMA(20)".into(),
                        value_str: format!("{sma20:.2}"),
                        numeric_val: Some(sma20),
                        source: "indicators".into(),
                        as_of_ts: bars.last().map(|b| b.close_ts).unwrap_or(0),
                    });
                }
            }
        }
        if let Ok(fc) = self.run_horizon_forecast_for_instrument(instrument_id, 7, false) {
            facts.push(FactItem {
                id: "F04".into(),
                category: "forecast".into(),
                label: "7D Quantile Range (q10 / q50 / q90)".into(),
                value_str: format!(
                    "{:.2} / {:.2} / {:.2} ({})",
                    fc.q10_price, fc.q50_price, fc.q90_price, fc.status_label
                ),
                numeric_val: Some(fc.q50_price),
                source: fc.model_name.clone(),
                as_of_ts: fc.as_of_ts,
            });
            facts.push(FactItem {
                id: "F05".into(),
                category: "risk".into(),
                label: "80% Empirical Coverage & OOS Pinball".into(),
                value_str: format!(
                    "{:.1}% coverage, pinball {:.4}",
                    fc.coverage_80_oos * 100.0,
                    fc.pinball_loss_oos
                ),
                numeric_val: Some(fc.coverage_80_oos * 100.0),
                source: fc.model_name.clone(),
                as_of_ts: fc.as_of_ts,
            });
        }
        if let Ok(snaps) = self.get_fundamentals(instrument_id, None, None) {
            if let Some(pe) = snaps.last().and_then(|s| s.ratios.pe_ratio) {
                facts.push(FactItem {
                    id: "F06".into(),
                    category: "fundamental".into(),
                    label: "P/E Ratio".into(),
                    value_str: format!("{pe:.2}x"),
                    numeric_val: Some(pe),
                    source: "fundamentals".into(),
                    as_of_ts: chrono::Utc::now().timestamp_millis(),
                });
            }
        }

        let news = self
            .store
            .list_documents_with_sentiment(Some(&canonical), 6)
            .unwrap_or_default()
            .into_iter()
            .map(|item| format!("{} ({})", item.document.title, item.document.source_name))
            .collect();

        Ok(FactBundle {
            instrument_key: canonical,
            as_of_iso: now_iso,
            facts,
            sanitized_news: news,
        })
    }

    pub async fn run_multi_role_ai_analysts(
        &self,
        instrument_id: &InstrumentId,
        model_tag: Option<&str>,
    ) -> Result<AnalystConsensusReport, MarketError> {
        let bundle = self.build_fact_bundle(instrument_id)?;
        let client = match model_tag.map(str::trim).filter(|m| !m.is_empty()) {
            Some(m) => self.ollama.with_model(m),
            None => self.ollama.with_model(self.ollama.model_tag()),
        };
        let report = client.run_multi_role_analysts(&bundle).await;
        let audit_payload = serde_json::json!({
            "instrument_key": report.instrument_key,
            "model_used": report.model_used,
            "offline_fallback": report.offline_fallback,
            "cited_fact_ids": report.cited_fact_ids,
            "allowed_tools": ALLOWED_READ_ONLY_TOOLS,
        });
        let _ = self.store.record_audit(
            &report.instrument_key,
            "ai_analyst_consensus",
            &audit_payload.to_string(),
        );
        Ok(report)
    }

    pub fn search_research_corpus(
        &self,
        query: &str,
        instrument_id: Option<&InstrumentId>,
        limit: usize,
    ) -> Result<Vec<EvidenceItem>, MarketError> {
        let key = instrument_id.map(|i| i.canonical_key());
        let now_ms = chrono::Utc::now().timestamp_millis();
        self.store
            .search_evidence(query, key.as_deref(), now_ms, limit)
    }

    pub fn export_research_memo_markdown(
        &self,
        instrument_id: &InstrumentId,
        consensus: Option<&AnalystConsensusReport>,
    ) -> Result<String, MarketError> {
        let key = instrument_id.canonical_key();
        let bars = self
            .store
            .query_bars(instrument_id, Interval::D1, None, 200)?;
        let latest = bars.last();
        let ledger = self
            .store
            .list_forecast_ledger(Some(&key), 5)
            .unwrap_or_default();
        let now_iso = chrono::Utc::now().to_rfc3339();

        let mut md = String::new();
        md.push_str("---\n");
        md.push_str(&format!("instrument: \"{}\"\n", key));
        md.push_str(&format!("symbol: \"{}\"\n", instrument_id.symbol));
        md.push_str(&format!("venue: \"{}\"\n", instrument_id.venue));
        md.push_str(&format!("generated_at: \"{}\"\n", now_iso));
        md.push_str("tags: [market-plus, quant-research]\n");
        md.push_str("---\n\n");
        md.push_str(&format!(
            "# Research Memo — {} ({})\n\n",
            instrument_id.symbol, key
        ));

        if let Some(b) = latest {
            let close = b.close.to_f64().unwrap_or(0.0);
            md.push_str(&format!(
                "- **Last Close:** {:.2} {} (Provider: `{}` · Close TS: `{}`)\n",
                close, instrument_id.quote_currency, b.provider_id, b.close_ts
            ));
        } else {
            md.push_str("- **Last Close:** Unavailable (no cached D1 bars)\n");
        }

        if let Some(top_fc) = ledger.first() {
            let f = &top_fc.forecast;
            md.push_str(&format!(
                "- **Latest {}D Forecast (`{}`):** q10={:.2}, q50={:.2}, q90={:.2} · Status: {}\n",
                f.horizon_days, f.model_name, f.q10_price, f.q50_price, f.q90_price, f.status_label
            ));
        }

        if let Some(c) = consensus {
            md.push_str("\n## AI Consensus Synthesis\n\n");
            md.push_str(&format!(
                "- **Model:** `{}` (Offline fallback: `{}`)\n",
                c.model_used, c.offline_fallback
            ));
            md.push_str(&format!(
                "- **Citations:** {}\n\n",
                c.cited_fact_ids.join(", ")
            ));
            md.push_str(&format!("{}\n\n", c.synthesis));
            for role in &c.roles {
                md.push_str(&format!(
                    "### {} ({})\n{}\n- Fact IDs: {}\n\n",
                    role.role,
                    role.status,
                    role.summary,
                    role.cited_fact_ids.join(", ")
                ));
            }
        }

        md.push_str("\n---\n*Research analysis only. Not OJK-licensed financial advice or live order routing.*\n");
        Ok(md)
    }

    pub fn save_workspace_layout(&self, layout: &WorkspaceLayoutRecord) -> Result<(), MarketError> {
        self.store.save_workspace_layout(layout)
    }

    pub fn list_workspace_layouts(&self) -> Result<Vec<WorkspaceLayoutRecord>, MarketError> {
        self.store.list_workspace_layouts()
    }

    pub fn compare_instruments(
        &self,
        instrument_ids: &[InstrumentId],
    ) -> Result<CompareReport, MarketError> {
        if instrument_ids.is_empty() || instrument_ids.len() > 4 {
            return Err(MarketError::InvalidInput(
                "Compare accepts between 1 and 4 instruments".into(),
            ));
        }
        let mut summaries = Vec::new();
        let mut ret_maps: BTreeMap<String, BTreeMap<i64, f64>> = BTreeMap::new();

        for id in instrument_ids {
            let bars: Vec<Bar> = self.store.query_bars(id, Interval::D1, None, 200)?;
            if bars.len() < 2 {
                continue;
            }
            let base = bars[0].close.to_f64().unwrap_or(1.0).max(1e-9);
            let series: Vec<CompareSeriesPoint> = bars
                .iter()
                .map(|b| {
                    let c = b.close.to_f64().unwrap_or(base);
                    CompareSeriesPoint {
                        ts: b.close_ts,
                        return_pct: ((c / base) - 1.0) * 100.0,
                    }
                })
                .collect();
            let mut day_map = BTreeMap::new();
            let mut rets = Vec::new();
            for w in bars.windows(2) {
                let p0 = w[0].close.to_f64().unwrap_or(1.0).max(1e-9);
                let p1 = w[1].close.to_f64().unwrap_or(p0);
                let r = (p1 - p0) / p0;
                day_map.insert(w[1].open_ts / 86_400_000, r);
                rets.push(r);
            }
            let mean = rets.iter().sum::<f64>() / rets.len().max(1) as f64;
            let var =
                rets.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / rets.len().max(1) as f64;
            let ann_vol = var.sqrt() * 252.0f64.sqrt() * 100.0;
            let key = id.canonical_key();
            let total_ret = series.last().map(|s| s.return_pct).unwrap_or(0.0);
            ret_maps.insert(key.clone(), day_map);
            summaries.push(CompareInstrumentSummary {
                instrument_key: key,
                bar_count: bars.len(),
                total_return_pct: total_ret,
                annualized_vol_pct: ann_vol,
                series,
            });
        }

        let mut correlations = Vec::new();
        for i in 0..summaries.len() {
            for j in (i + 1)..summaries.len() {
                let ka = &summaries[i].instrument_key;
                let kb = &summaries[j].instrument_key;
                if let (Some(ma), Some(mb)) = (ret_maps.get(ka), ret_maps.get(kb)) {
                    let mut xs = Vec::new();
                    let mut ys = Vec::new();
                    for (day, va) in ma {
                        if let Some(vb) = mb.get(day) {
                            xs.push(*va);
                            ys.push(*vb);
                        }
                    }
                    if xs.len() >= 5 {
                        let mx = xs.iter().sum::<f64>() / xs.len() as f64;
                        let my = ys.iter().sum::<f64>() / ys.len() as f64;
                        let (mut cov, mut vx, mut vy) = (0.0, 0.0, 0.0);
                        for k in 0..xs.len() {
                            cov += (xs[k] - mx) * (ys[k] - my);
                            vx += (xs[k] - mx).powi(2);
                            vy += (ys[k] - my).powi(2);
                        }
                        let corr = if vx > 1e-12 && vy > 1e-12 {
                            cov / (vx.sqrt() * vy.sqrt())
                        } else {
                            0.0
                        };
                        correlations.push((ka.clone(), kb.clone(), corr));
                    }
                }
            }
        }

        Ok(CompareReport {
            instruments: summaries,
            correlations,
        })
    }
}
