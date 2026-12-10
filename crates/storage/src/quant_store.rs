//! Sprint 2 persistence extensions: append-only forecast ledger, backtest run/trial history,
//! workspace layouts, and CSV/NDJSON columnar bar export.

use crate::SqliteResearchStore;
use market_plus_domain::{Bar, MarketError};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastLedgerEntry {
    pub id: String,
    pub instrument_key: String,
    pub horizon_days: usize,
    pub model_name: String,
    pub promoted: bool,
    pub status_label: String,
    pub as_of_ts: i64,
    pub maturity_ts: i64,
    pub spot_price: f64,
    pub q10_ret: f64,
    pub q50_ret: f64,
    pub q90_ret: f64,
    pub q10_price: f64,
    pub q50_price: f64,
    pub q90_price: f64,
    pub pinball_loss_oos: f64,
    pub coverage_80_oos: f64,
    pub created_at_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastEvaluationRecord {
    pub forecast_id: String,
    pub realized_price: f64,
    pub realized_log_ret: f64,
    pub in_80_band: bool,
    pub pinball_q10: f64,
    pub pinball_q50: f64,
    pub pinball_q90: f64,
    pub scored_at_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastWithEvaluation {
    pub forecast: ForecastLedgerEntry,
    pub evaluation: Option<ForecastEvaluationRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredBacktestRun {
    pub run_id: String,
    pub instrument_key: String,
    pub strategy_id: String,
    pub config_hash: String,
    pub data_hash: String,
    pub engine_version: String,
    pub report_json: String,
    pub created_at_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredBacktestTrial {
    pub sweep_id: String,
    pub instrument_key: String,
    pub strategy_id: String,
    pub trial_count: usize,
    pub best_sharpe: f64,
    pub deflated_sharpe: f64,
    pub warning: String,
    pub created_at_ts: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceLayoutRecord {
    pub layout_id: String,
    pub name: String,
    pub tiles_json: String,
    pub updated_at_ts: i64,
}

impl SqliteResearchStore {
    pub fn append_forecast_ledger(&self, entry: &ForecastLedgerEntry) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO forecast_ledger
             (id, instrument_key, horizon_days, model_name, promoted, status_label, as_of_ts, maturity_ts,
              spot_price, q10_ret, q50_ret, q90_ret, q10_price, q50_price, q90_price,
              pinball_loss_oos, coverage_80_oos, created_at_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                entry.id,
                entry.instrument_key,
                entry.horizon_days as i64,
                entry.model_name,
                i32::from(entry.promoted),
                entry.status_label,
                entry.as_of_ts,
                entry.maturity_ts,
                entry.spot_price,
                entry.q10_ret,
                entry.q50_ret,
                entry.q90_ret,
                entry.q10_price,
                entry.q50_price,
                entry.q90_price,
                entry.pinball_loss_oos,
                entry.coverage_80_oos,
                entry.created_at_ts,
            ],
        )
        .map_err(|e| MarketError::Internal(format!("append forecast failed: {e}")))?;
        Ok(())
    }

    pub fn list_forecast_ledger(
        &self,
        instrument_key: Option<&str>,
        limit: usize,
    ) -> Result<Vec<ForecastWithEvaluation>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let sql = if instrument_key.is_some() {
            "SELECT l.id, l.instrument_key, l.horizon_days, l.model_name, l.promoted, l.status_label,
                    l.as_of_ts, l.maturity_ts, l.spot_price, l.q10_ret, l.q50_ret, l.q90_ret,
                    l.q10_price, l.q50_price, l.q90_price, l.pinball_loss_oos, l.coverage_80_oos, l.created_at_ts,
                    e.realized_price, e.realized_log_ret, e.in_80_band, e.pinball_q10, e.pinball_q50, e.pinball_q90, e.scored_at_ts
             FROM forecast_ledger l
             LEFT JOIN forecast_evaluations e ON e.forecast_id = l.id
             WHERE l.instrument_key = ?1
             ORDER BY l.created_at_ts DESC
             LIMIT ?2"
        } else {
            "SELECT l.id, l.instrument_key, l.horizon_days, l.model_name, l.promoted, l.status_label,
                    l.as_of_ts, l.maturity_ts, l.spot_price, l.q10_ret, l.q50_ret, l.q90_ret,
                    l.q10_price, l.q50_price, l.q90_price, l.pinball_loss_oos, l.coverage_80_oos, l.created_at_ts,
                    e.realized_price, e.realized_log_ret, e.in_80_band, e.pinball_q10, e.pinball_q50, e.pinball_q90, e.scored_at_ts
             FROM forecast_ledger l
             LEFT JOIN forecast_evaluations e ON e.forecast_id = l.id
             ORDER BY l.created_at_ts DESC
             LIMIT ?1"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|e| MarketError::Internal(e.to_string()))?;

        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<ForecastWithEvaluation> {
            let forecast = ForecastLedgerEntry {
                id: r.get(0)?,
                instrument_key: r.get(1)?,
                horizon_days: r.get::<_, i64>(2)? as usize,
                model_name: r.get(3)?,
                promoted: r.get::<_, i32>(4)? != 0,
                status_label: r.get(5)?,
                as_of_ts: r.get(6)?,
                maturity_ts: r.get(7)?,
                spot_price: r.get(8)?,
                q10_ret: r.get(9)?,
                q50_ret: r.get(10)?,
                q90_ret: r.get(11)?,
                q10_price: r.get(12)?,
                q50_price: r.get(13)?,
                q90_price: r.get(14)?,
                pinball_loss_oos: r.get(15)?,
                coverage_80_oos: r.get(16)?,
                created_at_ts: r.get(17)?,
            };
            let scored_at: Option<i64> = r.get(24)?;
            let evaluation = scored_at.map(|ts| ForecastEvaluationRecord {
                forecast_id: forecast.id.clone(),
                realized_price: r.get(18).unwrap_or(0.0),
                realized_log_ret: r.get(19).unwrap_or(0.0),
                in_80_band: r.get::<_, Option<i32>>(20).unwrap_or(Some(0)).unwrap_or(0) != 0,
                pinball_q10: r.get(21).unwrap_or(0.0),
                pinball_q50: r.get(22).unwrap_or(0.0),
                pinball_q90: r.get(23).unwrap_or(0.0),
                scored_at_ts: ts,
            });
            Ok(ForecastWithEvaluation {
                forecast,
                evaluation,
            })
        };

        let mut out = Vec::new();
        if let Some(key) = instrument_key {
            let rows = stmt
                .query_map(params![key, limit.max(1) as i64], map_row)
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            for item in rows {
                out.push(item.map_err(|e| MarketError::Internal(e.to_string()))?);
            }
        } else {
            let rows = stmt
                .query_map(params![limit.max(1) as i64], map_row)
                .map_err(|e| MarketError::Internal(e.to_string()))?;
            for item in rows {
                out.push(item.map_err(|e| MarketError::Internal(e.to_string()))?);
            }
        }
        Ok(out)
    }

    pub fn record_forecast_evaluation(
        &self,
        eval: &ForecastEvaluationRecord,
    ) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT OR IGNORE INTO forecast_evaluations
             (forecast_id, realized_price, realized_log_ret, in_80_band, pinball_q10, pinball_q50, pinball_q90, scored_at_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                eval.forecast_id,
                eval.realized_price,
                eval.realized_log_ret,
                i32::from(eval.in_80_band),
                eval.pinball_q10,
                eval.pinball_q50,
                eval.pinball_q90,
                eval.scored_at_ts,
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn save_backtest_run(&self, run: &StoredBacktestRun) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT OR REPLACE INTO backtest_runs
             (run_id, instrument_key, strategy_id, config_hash, data_hash, engine_version, report_json, created_at_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                run.run_id,
                run.instrument_key,
                run.strategy_id,
                run.config_hash,
                run.data_hash,
                run.engine_version,
                run.report_json,
                run.created_at_ts,
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn get_backtest_run_by_hashes(
        &self,
        config_hash: &str,
        data_hash: &str,
        engine_version: &str,
    ) -> Result<Option<StoredBacktestRun>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.query_row(
            "SELECT run_id, instrument_key, strategy_id, config_hash, data_hash, engine_version, report_json, created_at_ts
             FROM backtest_runs
             WHERE config_hash = ?1 AND data_hash = ?2 AND engine_version = ?3
             LIMIT 1",
            params![config_hash, data_hash, engine_version],
            |r| {
                Ok(StoredBacktestRun {
                    run_id: r.get(0)?,
                    instrument_key: r.get(1)?,
                    strategy_id: r.get(2)?,
                    config_hash: r.get(3)?,
                    data_hash: r.get(4)?,
                    engine_version: r.get(5)?,
                    report_json: r.get(6)?,
                    created_at_ts: r.get(7)?,
                })
            },
        )
        .optional()
        .map_err(|e| MarketError::Internal(e.to_string()))
    }

    pub fn record_backtest_trial(&self, trial: &StoredBacktestTrial) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT OR REPLACE INTO backtest_trials
             (sweep_id, instrument_key, strategy_id, trial_count, best_sharpe, deflated_sharpe, warning, created_at_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                trial.sweep_id,
                trial.instrument_key,
                trial.strategy_id,
                trial.trial_count as i64,
                trial.best_sharpe,
                trial.deflated_sharpe,
                trial.warning,
                trial.created_at_ts,
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn save_workspace_layout(&self, layout: &WorkspaceLayoutRecord) -> Result<(), MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "INSERT INTO workspace_layouts (layout_id, name, tiles_json, updated_at_ts)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(layout_id) DO UPDATE SET
               name = excluded.name,
               tiles_json = excluded.tiles_json,
               updated_at_ts = excluded.updated_at_ts",
            params![
                layout.layout_id,
                layout.name,
                layout.tiles_json,
                layout.updated_at_ts
            ],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn list_workspace_layouts(&self) -> Result<Vec<WorkspaceLayoutRecord>, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        let mut stmt = conn
            .prepare(
                "SELECT layout_id, name, tiles_json, updated_at_ts
                 FROM workspace_layouts
                 ORDER BY updated_at_ts DESC",
            )
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(WorkspaceLayoutRecord {
                    layout_id: r.get(0)?,
                    name: r.get(1)?,
                    tiles_json: r.get(2)?,
                    updated_at_ts: r.get(3)?,
                })
            })
            .map_err(|e| MarketError::Internal(e.to_string()))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| MarketError::Internal(e.to_string()))?);
        }
        Ok(out)
    }

    #[cfg(test)]
    pub(crate) fn attempt_forecast_mutation_for_test(
        &self,
        id: &str,
    ) -> Result<usize, MarketError> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| MarketError::Internal("lock poisoned".into()))?;
        conn.execute(
            "UPDATE forecast_ledger SET status_label = 'mutated' WHERE id = ?1",
            params![id],
        )
        .map_err(|e| MarketError::Internal(e.to_string()))
    }
}

/// Exports normalized bars to RFC-4180 CSV with strict provenance columns for Python sidecar inspection.
pub fn export_bars_csv(bars: &[Bar], out_path: impl AsRef<Path>) -> Result<usize, MarketError> {
    if let Some(parent) = out_path.as_ref().parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| MarketError::Internal(format!("mkdir export failed: {e}")))?;
        }
    }
    let mut f = std::fs::File::create(out_path.as_ref())
        .map_err(|e| MarketError::Internal(format!("create CSV export failed: {e}")))?;
    writeln!(
        f,
        "instrument_key,interval,open_ts,close_ts,open,high,low,close,volume,volume_kind,provider_id,is_final,received_ts"
    )
    .map_err(|e| MarketError::Internal(e.to_string()))?;
    for b in bars {
        let kind = serde_json::to_string(&b.volume_kind).unwrap_or_else(|_| "\"unknown\"".into());
        writeln!(
            f,
            "{},{},{},{},{},{},{},{},{},{},{},{},{}",
            b.instrument_id.canonical_key(),
            b.interval.as_str(),
            b.open_ts,
            b.close_ts,
            b.open,
            b.high,
            b.low,
            b.close,
            b.volume,
            kind.trim_matches('"'),
            b.provider_id,
            b.is_final,
            b.received_ts
        )
        .map_err(|e| MarketError::Internal(e.to_string()))?;
    }
    Ok(bars.len())
}
