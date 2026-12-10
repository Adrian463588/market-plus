//! Windows Tauri 2 IPC adapter delegating strictly to `MarketPlusEngine`.

use market_plus_application::{
    AlertTriggerEvent, AnalystConsensusReport, CompareReport, DataQualityReport,
    DiagnosticsSnapshot, EquityResearchReport, ForecastReport, ForecastWithEvaluation,
    ForexM5Report, FundamentalSnapshot, LiveKlinePush, MarketPlusEngine, OrderBookBundle,
    QuantBacktestConfig, QuantBacktestReport, StoredNewsSentiment, SweepReport,
    WorkspaceLayoutRecord,
};
use market_plus_backtest::{BacktestConfig, BacktestReport};
use market_plus_domain::{
    idx_calendar::IdxMarketStatus, AssetClass, Bar, Drawing, EvidenceItem, GroundedExplanation,
    Instrument, InstrumentId, Interval, LiveQuote, MarketError, ProviderStatus, Signal,
};
use market_plus_flow::{BrokerFlowSummary, CryptoMicrostructureAnalysis};
use market_plus_fundamentals::{DcfInputs, DcfValuation};
use market_plus_indicators::FibonacciLevels;
use market_plus_market_data::{FearGreedPoint, OsSecretStore};
use market_plus_ml::ModelCard;
use market_plus_patterns::{DetectedPattern, ScreenerRow, SupportResistanceCluster};
use market_plus_retrieval::OllamaHealth;
use market_plus_storage::{
    AlertRule, EncryptedExportEnvelope, JournalTrackRecord, ManualPosition, RecommendationWithEval,
};
use market_plus_strategy::StrategySpec;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager, State};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Serialize)]
struct IpcError {
    code: String,
    message: String,
}

impl From<MarketError> for IpcError {
    fn from(e: MarketError) -> Self {
        let code = match &e {
            MarketError::Unauthorized(_) => "unauthorized",
            MarketError::Entitlement(_) => "entitlement",
            MarketError::RateLimited(_) => "rate_limited",
            MarketError::Stale(_) => "stale",
            MarketError::Gap(_) => "gap",
            MarketError::InvalidInput(_) => "invalid_input",
            MarketError::Offline(_) => "offline",
            MarketError::Internal(_) => "internal",
        };
        Self {
            code: code.into(),
            message: e.to_string(),
        }
    }
}

type CmdResult<T> = Result<T, IpcError>;

fn parse_interval(s: &str) -> Result<Interval, MarketError> {
    match s {
        "1m" => Ok(Interval::M1),
        "5m" => Ok(Interval::M5),
        "15m" => Ok(Interval::M15),
        "30m" => Ok(Interval::M30),
        "1h" => Ok(Interval::H1),
        "4h" => Ok(Interval::H4),
        "1d" => Ok(Interval::D1),
        "1w" => Ok(Interval::W1),
        "1M" => Ok(Interval::Mo1),
        other => Err(MarketError::InvalidInput(format!(
            "Unsupported interval '{other}'"
        ))),
    }
}

#[tauri::command]
fn list_instruments(
    engine: State<'_, MarketPlusEngine>,
    asset_class: Option<String>,
) -> CmdResult<Vec<Instrument>> {
    let ac = match asset_class.as_deref() {
        Some("equity") => Some(AssetClass::Equity),
        Some("crypto") => Some(AssetClass::Crypto),
        Some("fx") => Some(AssetClass::Fx),
        Some("index") => Some(AssetClass::Index),
        _ => None,
    };
    engine.list_instruments(ac).map_err(Into::into)
}

#[tauri::command]
fn get_bars(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    as_of_ts: Option<i64>,
    limit: Option<usize>,
) -> CmdResult<Vec<Bar>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .get_bars(&iid, iv, as_of_ts, limit.unwrap_or(500))
        .map_err(Into::into)
}

#[tauri::command]
async fn refresh_bars(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    limit: Option<usize>,
) -> CmdResult<Vec<Bar>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .refresh_bars(&iid, iv, limit.unwrap_or(200))
        .await
        .map_err(Into::into)
}

#[tauri::command]
async fn search_instruments(
    engine: State<'_, MarketPlusEngine>,
    query: String,
    asset_class: Option<String>,
) -> CmdResult<Vec<Instrument>> {
    let ac = match asset_class.as_deref() {
        Some("equity") => Some(AssetClass::Equity),
        Some("crypto") => Some(AssetClass::Crypto),
        Some("fx") => Some(AssetClass::Fx),
        Some("index") => Some(AssetClass::Index),
        _ => None,
    };
    engine
        .search_instruments(&query, ac)
        .await
        .map_err(Into::into)
}

#[tauri::command]
fn ensure_instrument(
    engine: State<'_, MarketPlusEngine>,
    instrument: Instrument,
) -> CmdResult<Instrument> {
    engine.ensure_instrument(&instrument).map_err(Into::into)
}

#[tauri::command]
async fn refresh_bars_range(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    range_code: Option<String>,
    limit: Option<usize>,
) -> CmdResult<Vec<Bar>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .refresh_bars_range(&iid, iv, range_code.as_deref(), limit.unwrap_or(200))
        .await
        .map_err(Into::into)
}

#[tauri::command]
async fn fetch_live_quote(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
) -> CmdResult<LiveQuote> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine.fetch_live_quote(&iid).await.map_err(Into::into)
}

#[tauri::command]
async fn fetch_batch_quotes(
    engine: State<'_, MarketPlusEngine>,
    instrument_keys: Vec<String>,
) -> CmdResult<Vec<LiveQuote>> {
    let ids: Vec<InstrumentId> = instrument_keys
        .iter()
        .filter_map(|k| InstrumentId::parse_canonical(k).ok())
        .collect();
    Ok(engine.fetch_batch_quotes(&ids).await)
}

#[tauri::command]
fn calculate_indicators(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    limit: Option<usize>,
) -> CmdResult<BTreeMap<String, Vec<Option<f64>>>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .calculate_indicators(&iid, iv, limit.unwrap_or(500))
        .map_err(Into::into)
}

#[tauri::command]
fn eval_custom_indicator(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    expr: String,
) -> CmdResult<Vec<Option<f64>>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .eval_custom_indicator(&iid, iv, &expr, 500)
        .map_err(Into::into)
}

#[tauri::command]
fn detect_patterns(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
) -> CmdResult<(Vec<DetectedPattern>, Vec<SupportResistanceCluster>)> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine.detect_patterns(&iid, iv, 500).map_err(Into::into)
}

#[tauri::command]
fn fibonacci_levels(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    lookback: Option<usize>,
) -> CmdResult<Option<FibonacciLevels>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .fibonacci_levels(&iid, iv, lookback.unwrap_or(120))
        .map_err(Into::into)
}

#[tauri::command]
fn screen_instruments(
    engine: State<'_, MarketPlusEngine>,
    interval: String,
) -> CmdResult<Vec<ScreenerRow>> {
    let iv = parse_interval(&interval)?;
    engine.screen_instruments(iv).map_err(Into::into)
}

#[tauri::command]
fn save_drawing(engine: State<'_, MarketPlusEngine>, drawing: Drawing) -> CmdResult<()> {
    engine.save_drawing(&drawing).map_err(Into::into)
}

#[tauri::command]
fn list_drawings(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: Option<String>,
) -> CmdResult<Vec<Drawing>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = match interval.as_deref() {
        Some(s) => Some(parse_interval(s)?),
        None => None,
    };
    engine.list_drawings(&iid, iv).map_err(Into::into)
}

#[tauri::command]
fn delete_drawing(engine: State<'_, MarketPlusEngine>, drawing_id: String) -> CmdResult<bool> {
    engine.delete_drawing(&drawing_id).map_err(Into::into)
}

#[tauri::command]
fn import_authorized_file(
    engine: State<'_, MarketPlusEngine>,
    kind: String,
    instrument_key: String,
    file_path: String,
) -> CmdResult<String> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let path = PathBuf::from(file_path);
    match kind.as_str() {
        "ohlcv_csv" => {
            let n = engine.import_idx_ohlcv_csv(&iid, &path)?;
            Ok(format!("Imported {n} bars"))
        }
        "broker_csv" => {
            let n = engine.import_idx_broker_csv(&iid, &path)?;
            Ok(format!("Imported {n} broker flow rows"))
        }
        "filing_json" => {
            let fid = engine.import_idx_filing_json(&iid, &path)?;
            Ok(format!("Imported filing {fid}"))
        }
        "constituents_csv" => {
            let n = engine.import_idx_constituents_csv(&instrument_key, &path)?;
            Ok(format!("Imported {n} constituent memberships"))
        }
        other => Err(MarketError::InvalidInput(format!("Unknown import kind '{other}'")).into()),
    }
}

#[tauri::command]
fn get_fundamentals(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    shares_outstanding: Option<f64>,
) -> CmdResult<Vec<FundamentalSnapshot>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .get_fundamentals(&iid, None, shares_outstanding)
        .map_err(Into::into)
}

#[tauri::command]
fn compute_dcf(engine: State<'_, MarketPlusEngine>, inputs: DcfInputs) -> CmdResult<DcfValuation> {
    engine.compute_dcf(&inputs).map_err(Into::into)
}

#[tauri::command]
fn get_broker_flow(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    top_n: Option<usize>,
) -> CmdResult<BrokerFlowSummary> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .get_broker_flow(&iid, None, top_n.unwrap_or(10))
        .map_err(Into::into)
}

#[tauri::command]
async fn get_order_book(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
) -> CmdResult<OrderBookBundle> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine.get_order_book(&iid).await.map_err(Into::into)
}

#[tauri::command]
async fn get_fear_and_greed(
    engine: State<'_, MarketPlusEngine>,
    limit: Option<usize>,
) -> CmdResult<Vec<FearGreedPoint>> {
    engine
        .get_fear_and_greed(limit.unwrap_or(7))
        .await
        .map_err(Into::into)
}

#[tauri::command]
fn evaluate_signal(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    spec: Option<StrategySpec>,
) -> CmdResult<Signal> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    let st = spec.unwrap_or_default();
    // 7-day staleness threshold for historical daily research, configurable
    engine
        .evaluate_signal(&iid, iv, &st, None, 7 * 86_400_000)
        .map_err(Into::into)
}

#[tauri::command]
fn run_backtest(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    spec: Option<StrategySpec>,
    config: Option<BacktestConfig>,
) -> CmdResult<BacktestReport> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .run_backtest(
            &iid,
            iv,
            &spec.unwrap_or_default(),
            &config.unwrap_or_default(),
        )
        .map_err(Into::into)
}

#[tauri::command]
fn list_recommendations(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: Option<String>,
    limit: Option<usize>,
) -> CmdResult<Vec<RecommendationWithEval>> {
    let iid = match instrument_key {
        Some(k) if !k.is_empty() => Some(InstrumentId::parse_canonical(&k)?),
        _ => None,
    };
    engine
        .list_recommendations(iid.as_ref(), limit.unwrap_or(100))
        .map_err(Into::into)
}

#[tauri::command]
fn evaluate_journal(
    engine: State<'_, MarketPlusEngine>,
    max_bars: Option<usize>,
) -> CmdResult<JournalTrackRecord> {
    engine
        .evaluate_journal(max_bars.unwrap_or(20))
        .map_err(Into::into)
}

#[tauri::command]
fn journal_track_record(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: Option<String>,
) -> CmdResult<JournalTrackRecord> {
    let iid = match instrument_key {
        Some(k) if !k.is_empty() => Some(InstrumentId::parse_canonical(&k)?),
        _ => None,
    };
    engine
        .journal_track_record(iid.as_ref())
        .map_err(Into::into)
}

#[tauri::command]
fn add_manual_position(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    side: String,
    entry_price: f64,
    qty: f64,
    notes: String,
) -> CmdResult<String> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let now = now_ms();
    let id = format!(
        "pos-{}",
        &market_plus_domain::sha256_hex(format!("{instrument_key}:{side}:{now}").as_bytes())[..12]
    );
    engine.add_manual_position(&ManualPosition {
        id: id.clone(),
        instrument_id: iid,
        side,
        entry_price,
        qty,
        entry_ts: now,
        exit_price: None,
        exit_ts: None,
        notes,
        status: "open".into(),
    })?;
    Ok(id)
}

#[tauri::command]
fn close_manual_position(
    engine: State<'_, MarketPlusEngine>,
    position_id: String,
    exit_price: f64,
) -> CmdResult<bool> {
    let now = now_ms();
    engine
        .close_manual_position(&position_id, exit_price, now)
        .map_err(Into::into)
}

#[tauri::command]
fn list_manual_positions(engine: State<'_, MarketPlusEngine>) -> CmdResult<Vec<ManualPosition>> {
    engine.list_manual_positions().map_err(Into::into)
}

#[tauri::command]
async fn test_provider_connection(
    engine: State<'_, MarketPlusEngine>,
    provider_id: String,
) -> CmdResult<ProviderStatus> {
    engine
        .test_provider_connection(&provider_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
fn list_watchlist(engine: State<'_, MarketPlusEngine>) -> CmdResult<Vec<String>> {
    let list = engine.list_watchlist("default")?;
    Ok(list.into_iter().map(|i| i.canonical_key()).collect())
}

#[tauri::command]
fn upsert_watchlist(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    sort_order: i32,
) -> CmdResult<()> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .upsert_watchlist("default", &iid, sort_order)
        .map_err(Into::into)
}

#[tauri::command]
fn prune_retention(engine: State<'_, MarketPlusEngine>, retain_days: i64) -> CmdResult<usize> {
    engine.prune_retention(retain_days).map_err(Into::into)
}

#[tauri::command]
fn idx_market_status(engine: State<'_, MarketPlusEngine>) -> CmdResult<IdxMarketStatus> {
    Ok(engine.idx_market_status())
}

#[tauri::command]
fn train_eval_ml_baseline(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
) -> CmdResult<ModelCard> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine.train_eval_ml_baseline(&iid, iv).map_err(Into::into)
}

#[tauri::command]
async fn ollama_health(engine: State<'_, MarketPlusEngine>) -> CmdResult<OllamaHealth> {
    Ok(engine.ollama_health().await)
}

#[tauri::command]
async fn explain_grounded(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
    query: String,
    language: String,
) -> CmdResult<GroundedExplanation> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .explain_grounded(&iid, iv, &query, &language)
        .await
        .map_err(Into::into)
}

#[tauri::command]
fn export_analyst_report(
    engine: State<'_, MarketPlusEngine>,
    format: String,
    signal: Signal,
    explanation: GroundedExplanation,
    dataset_hash: String,
) -> CmdResult<String> {
    engine
        .export_analyst_report(&format, &signal, &explanation, &dataset_hash)
        .map_err(Into::into)
}

#[tauri::command]
fn provider_statuses(engine: State<'_, MarketPlusEngine>) -> CmdResult<Vec<ProviderStatus>> {
    Ok(engine.provider_statuses())
}

#[tauri::command]
fn set_provider_credential(
    engine: State<'_, MarketPlusEngine>,
    key_name: String,
    value: String,
) -> CmdResult<()> {
    engine
        .set_provider_credential(&key_name, &value)
        .map_err(Into::into)
}

#[tauri::command]
fn export_encrypted_bundle(
    engine: State<'_, MarketPlusEngine>,
    passphrase: String,
) -> CmdResult<EncryptedExportEnvelope> {
    engine
        .export_encrypted_bundle(&passphrase)
        .map_err(Into::into)
}

#[tauri::command]
fn import_encrypted_bundle(
    engine: State<'_, MarketPlusEngine>,
    envelope: EncryptedExportEnvelope,
    passphrase: String,
) -> CmdResult<usize> {
    engine
        .import_encrypted_bundle(&envelope, &passphrase)
        .map_err(Into::into)
}

#[tauri::command]
fn diagnostics_snapshot(engine: State<'_, MarketPlusEngine>) -> CmdResult<DiagnosticsSnapshot> {
    engine.diagnostics_snapshot().map_err(Into::into)
}

#[tauri::command]
fn create_alert_rule(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    condition_type: String,
    threshold: f64,
) -> CmdResult<AlertRule> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .create_alert_rule(&iid, &condition_type, threshold)
        .map_err(Into::into)
}

#[tauri::command]
fn list_alert_rules(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: Option<String>,
) -> CmdResult<Vec<AlertRule>> {
    let iid = match instrument_key {
        Some(k) if !k.is_empty() => Some(InstrumentId::parse_canonical(&k)?),
        _ => None,
    };
    engine.list_alert_rules(iid.as_ref()).map_err(Into::into)
}

#[tauri::command]
fn delete_alert_rule(engine: State<'_, MarketPlusEngine>, rule_id: String) -> CmdResult<bool> {
    engine.delete_alert_rule(&rule_id).map_err(Into::into)
}

#[tauri::command]
fn evaluate_alerts(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
) -> CmdResult<Vec<AlertTriggerEvent>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine.evaluate_alerts(&iid, iv).map_err(Into::into)
}

#[tauri::command]
async fn analyze_equity_live(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
) -> CmdResult<EquityResearchReport> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine.analyze_equity_live(&iid).await.map_err(Into::into)
}

#[tauri::command]
async fn analyze_crypto_microstructure_live(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
) -> CmdResult<CryptoMicrostructureAnalysis> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .analyze_crypto_microstructure_live(&iid)
        .await
        .map_err(Into::into)
}

#[tauri::command]
async fn analyze_forex_m5_live(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
) -> CmdResult<ForexM5Report> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine.analyze_forex_m5_live(&iid).await.map_err(Into::into)
}

#[tauri::command]
async fn start_crypto_stream(
    app: tauri::AppHandle,
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
) -> CmdResult<String> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    let emitter = app.clone();
    engine
        .start_crypto_stream(
            &iid,
            iv,
            Arc::new(move |payload: LiveKlinePush| {
                let _ = emitter.emit("market:kline-update", payload);
            }),
        )
        .map_err(Into::into)
}

#[tauri::command]
fn stop_crypto_stream(engine: State<'_, MarketPlusEngine>) -> CmdResult<bool> {
    Ok(engine.stop_crypto_stream(None))
}

#[tauri::command]
async fn refresh_news_sentiment(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
) -> CmdResult<Vec<StoredNewsSentiment>> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .refresh_news_sentiment(&iid)
        .await
        .map_err(Into::into)
}

#[tauri::command]
fn list_news_sentiment(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: Option<String>,
    limit: Option<usize>,
) -> CmdResult<Vec<StoredNewsSentiment>> {
    let iid = match instrument_key {
        Some(k) if !k.trim().is_empty() => Some(InstrumentId::parse_canonical(&k)?),
        _ => None,
    };
    engine
        .list_news_sentiment(iid.as_ref(), limit.unwrap_or(20))
        .map_err(Into::into)
}

#[tauri::command]
fn evaluate_data_quality(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    interval: String,
) -> CmdResult<DataQualityReport> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let iv = parse_interval(&interval)?;
    engine
        .evaluate_instrument_quality(&iid, iv)
        .map_err(Into::into)
}

#[tauri::command]
fn run_quant_backtest(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    strategy_id_or_toml: String,
    initial_capital: Option<f64>,
    enforce_market_rules: Option<bool>,
) -> CmdResult<QuantBacktestReport> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let mut cfg = QuantBacktestConfig::default();
    if let Some(cap) = initial_capital {
        cfg.initial_capital = cap.max(1000.0);
    }
    if let Some(enforce) = enforce_market_rules {
        cfg.enforce_market_rules = enforce;
    }
    engine
        .run_quant_backtest_preset(&iid, &strategy_id_or_toml, &cfg)
        .map_err(Into::into)
}

#[tauri::command]
fn run_quant_sweep(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    fast_grid: Vec<usize>,
    slow_grid: Vec<usize>,
) -> CmdResult<SweepReport> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    let cfg = QuantBacktestConfig::default();
    engine
        .run_quant_sweep(&iid, &fast_grid, &slow_grid, &cfg)
        .map_err(Into::into)
}

#[tauri::command]
fn run_forecast(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    horizon_days: usize,
    persist: Option<bool>,
) -> CmdResult<ForecastReport> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .run_horizon_forecast_for_instrument(&iid, horizon_days, persist.unwrap_or(true))
        .map_err(Into::into)
}

#[tauri::command]
fn score_matured_forecasts(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: Option<String>,
) -> CmdResult<Vec<ForecastWithEvaluation>> {
    let iid = match instrument_key {
        Some(k) if !k.trim().is_empty() => Some(InstrumentId::parse_canonical(&k)?),
        _ => None,
    };
    engine
        .score_matured_forecasts(iid.as_ref())
        .map_err(Into::into)
}

#[tauri::command]
async fn run_ai_analysts(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    model_tag: Option<String>,
) -> CmdResult<AnalystConsensusReport> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .run_multi_role_ai_analysts(&iid, model_tag.as_deref())
        .await
        .map_err(Into::into)
}

#[tauri::command]
fn save_workspace_layout(
    engine: State<'_, MarketPlusEngine>,
    layout: WorkspaceLayoutRecord,
) -> CmdResult<()> {
    engine.save_workspace_layout(&layout).map_err(Into::into)
}

#[tauri::command]
fn list_workspace_layouts(
    engine: State<'_, MarketPlusEngine>,
) -> CmdResult<Vec<WorkspaceLayoutRecord>> {
    engine.list_workspace_layouts().map_err(Into::into)
}

#[tauri::command]
fn compare_instruments(
    engine: State<'_, MarketPlusEngine>,
    instrument_keys: Vec<String>,
) -> CmdResult<CompareReport> {
    let mut ids = Vec::new();
    for k in instrument_keys {
        ids.push(InstrumentId::parse_canonical(&k)?);
    }
    engine.compare_instruments(&ids).map_err(Into::into)
}

#[tauri::command]
fn search_research_corpus(
    engine: State<'_, MarketPlusEngine>,
    query: String,
    instrument_key: Option<String>,
    limit: Option<usize>,
) -> CmdResult<Vec<EvidenceItem>> {
    let iid = match instrument_key {
        Some(k) if !k.trim().is_empty() => Some(InstrumentId::parse_canonical(&k)?),
        _ => None,
    };
    engine
        .search_research_corpus(&query, iid.as_ref(), limit.unwrap_or(10))
        .map_err(Into::into)
}

#[tauri::command]
fn export_research_memo_markdown(
    engine: State<'_, MarketPlusEngine>,
    instrument_key: String,
    consensus: Option<AnalystConsensusReport>,
) -> CmdResult<String> {
    let iid = InstrumentId::parse_canonical(&instrument_key)?;
    engine
        .export_research_memo_markdown(&iid, consensus.as_ref())
        .map_err(Into::into)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let db_path = data_dir.join("market_plus.sqlite");
            let engine = MarketPlusEngine::open_with_secrets(
                Some(&db_path),
                Arc::new(OsSecretStore::default()),
            )
            .expect("Failed to initialize MarketPlusEngine");
            app.manage(engine);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_instruments,
            search_instruments,
            ensure_instrument,
            get_bars,
            refresh_bars,
            refresh_bars_range,
            fetch_live_quote,
            fetch_batch_quotes,
            calculate_indicators,
            eval_custom_indicator,
            detect_patterns,
            fibonacci_levels,
            screen_instruments,
            save_drawing,
            list_drawings,
            delete_drawing,
            import_authorized_file,
            get_fundamentals,
            compute_dcf,
            get_broker_flow,
            get_order_book,
            get_fear_and_greed,
            evaluate_signal,
            run_backtest,
            list_recommendations,
            evaluate_journal,
            journal_track_record,
            add_manual_position,
            close_manual_position,
            list_manual_positions,
            test_provider_connection,
            list_watchlist,
            upsert_watchlist,
            prune_retention,
            idx_market_status,
            train_eval_ml_baseline,
            ollama_health,
            explain_grounded,
            export_analyst_report,
            provider_statuses,
            set_provider_credential,
            export_encrypted_bundle,
            import_encrypted_bundle,
            diagnostics_snapshot,
            create_alert_rule,
            list_alert_rules,
            delete_alert_rule,
            evaluate_alerts,
            analyze_equity_live,
            analyze_crypto_microstructure_live,
            analyze_forex_m5_live,
            start_crypto_stream,
            stop_crypto_stream,
            refresh_news_sentiment,
            list_news_sentiment,
            evaluate_data_quality,
            run_quant_backtest,
            run_quant_sweep,
            run_forecast,
            score_matured_forecasts,
            run_ai_analysts,
            save_workspace_layout,
            list_workspace_layouts,
            compare_instruments,
            search_research_corpus,
            export_research_memo_markdown,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Market Plus desktop application");
}
