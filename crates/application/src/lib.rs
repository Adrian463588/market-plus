//! Application facade coordinating storage, authorized market providers,
//! event bus, indicators, patterns, fundamentals, flow, strategy, backtest,
//! simulated paper trading, ML calibration, and grounded local AI.

use market_plus_backtest::{run_walk_forward_backtest, BacktestConfig, BacktestReport};
use market_plus_domain::{
    AssetClass, Bar, Drawing, GroundedExplanation, Instrument, InstrumentId, Interval,
    MarketDataProvider, MarketError, OrderBookSnapshot, OrderSide, PaperOrder, ProviderStatus,
    SecretStore, Signal,
};
use market_plus_flow::{
    analyze_broker_flow, compute_flow_event_study, compute_order_book_metrics, BrokerFlowSummary,
    EventStudyReport, OrderBookMetrics,
};
use market_plus_fundamentals::{
    compute_comps_summary, compute_dcf, compute_ratios, rate_fundamentals,
    winsorize_and_rank_peers, CompsSummary, DcfInputs, DcfValuation, FundamentalRating,
    FundamentalRatios, PeerRankedResult, PeerSnapshot,
};
use market_plus_indicators::{closes, compute_bundle, eval_safe_expression, rsi};
use market_plus_market_data::{
    BinanceProvider, CancellationRegistry, EventBus, FearGreedPoint, FxProvider, IdxAdapter,
    InMemorySecretStore, NewsSentimentFeed,
};
use market_plus_ml::{train_and_evaluate_baseline, ModelCard};
use market_plus_patterns::{
    cluster_support_resistance, detect_causal_patterns, evaluate_screener, DetectedPattern,
    ScreenerRow, SupportResistanceCluster,
};
use market_plus_retrieval::{export_analyst_report, OllamaClient, OllamaHealth};
use market_plus_risk::{PaperBrokerEngine, PaperPortfolioSnapshot};
use market_plus_storage::{AlertRule, EncryptedExportEnvelope, SqliteResearchStore};
use market_plus_strategy::{evaluate_signal, OptionalContextScores, StrategySpec};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalSnapshot {
    pub ratios: FundamentalRatios,
    pub rating: FundamentalRating,
    pub source_url: String,
    pub content_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBookBundle {
    pub snapshot: OrderBookSnapshot,
    pub metrics: Option<OrderBookMetrics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsSnapshot {
    pub migration_version: i64,
    pub instrument_count: usize,
    pub bus_deduped_events: u64,
    pub providers: Vec<ProviderStatus>,
    pub ollama_endpoint: String,
    pub ollama_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertTriggerEvent {
    pub rule_id: String,
    pub instrument_key: String,
    pub condition_type: String,
    pub threshold: f64,
    pub observed_value: f64,
    pub message: String,
    pub triggered_ts: i64,
}

#[derive(Clone)]
pub struct MarketPlusEngine {
    pub store: SqliteResearchStore,
    pub bus: EventBus,
    pub cancellations: CancellationRegistry,
    pub secrets: Arc<dyn SecretStore>,
    pub binance: Arc<BinanceProvider>,
    pub fx: Arc<FxProvider>,
    pub idx: Arc<IdxAdapter>,
    pub news: Arc<NewsSentimentFeed>,
    pub ollama: Arc<OllamaClient>,
    pub paper_broker: Arc<Mutex<PaperBrokerEngine>>,
}

impl MarketPlusEngine {
    pub fn open_with_secrets(
        db_path: Option<&Path>,
        secrets: Arc<dyn SecretStore>,
    ) -> Result<Self, MarketError> {
        let store = match db_path {
            Some(p) => SqliteResearchStore::open_file(p)?,
            None => SqliteResearchStore::open_in_memory()?,
        };
        let binance = Arc::new(BinanceProvider::default());
        let fx = Arc::new(FxProvider::new(secrets.clone()));
        let idx = Arc::new(IdxAdapter::new(secrets.clone()));
        let news = Arc::new(NewsSentimentFeed::default());
        let ollama = Arc::new(OllamaClient::default());
        let paper_broker = Arc::new(Mutex::new(PaperBrokerEngine::new(
            "default",
            "IDR",
            Decimal::from(100_000_000),
        )));
        let engine = Self {
            store,
            bus: EventBus::new(1024),
            cancellations: CancellationRegistry::default(),
            secrets,
            binance,
            fx,
            idx,
            news,
            ollama,
            paper_broker,
        };
        engine.seed_known_instruments()?;
        Ok(engine)
    }

    pub fn open_in_memory() -> Result<Self, MarketError> {
        Self::open_with_secrets(None, Arc::new(InMemorySecretStore::default()))
    }

    fn seed_known_instruments(&self) -> Result<(), MarketError> {
        let defaults = [
            Instrument {
                id: InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT")?,
                name: "Bitcoin / Tether USD".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::new(1, 5),
                timezone: "UTC".into(),
                sector: Some("Layer-1 Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "ETHUSDT", AssetClass::Crypto, "USDT")?,
                name: "Ethereum / Tether USD".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::new(1, 4),
                timezone: "UTC".into(),
                sector: Some("Smart Contract Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("FX_REF", "USDIDR", AssetClass::Fx, "IDR")?,
                name: "US Dollar / Indonesian Rupiah (ECB Reference)".into(),
                tick_size: Decimal::ONE,
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("FX Reference".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR")?,
                name: "Bank Central Asia Tbk".into(),
                tick_size: Decimal::from(25),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("IDX", "BBRI", AssetClass::Equity, "IDR")?,
                name: "Bank Rakyat Indonesia (Persero) Tbk".into(),
                tick_size: Decimal::from(10),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("IDX", "BMRI", AssetClass::Equity, "IDR")?,
                name: "Bank Mandiri (Persero) Tbk".into(),
                tick_size: Decimal::from(25),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            },
        ];
        for inst in defaults {
            self.store.upsert_instrument(&inst)?;
        }
        Ok(())
    }

    pub fn list_instruments(
        &self,
        asset_class: Option<AssetClass>,
    ) -> Result<Vec<Instrument>, MarketError> {
        self.store.list_instruments(asset_class)
    }

    pub fn upsert_watchlist(
        &self,
        watchlist_id: &str,
        instrument_id: &InstrumentId,
        sort_order: i32,
    ) -> Result<(), MarketError> {
        self.store
            .upsert_watchlist_item(watchlist_id, instrument_id, sort_order)
    }

    pub fn list_watchlist(&self, watchlist_id: &str) -> Result<Vec<InstrumentId>, MarketError> {
        self.store.list_watchlist(watchlist_id)
    }

    pub fn get_bars(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        as_of_ts: Option<i64>,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        self.store
            .query_bars(instrument_id, interval, as_of_ts, limit)
    }

    pub async fn refresh_bars(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        let bars = match instrument_id.asset_class {
            AssetClass::Crypto => {
                self.binance
                    .fetch_history(instrument_id, interval, limit)
                    .await?
            }
            AssetClass::Fx => {
                self.fx
                    .fetch_history(instrument_id, interval, limit)
                    .await?
            }
            AssetClass::Equity | AssetClass::Index => {
                self.idx.fetch_licensed_history(instrument_id).await?
            }
        };
        self.store.upsert_bars(&bars)?;
        Ok(bars)
    }

    pub fn import_idx_ohlcv_csv(
        &self,
        instrument_id: &InstrumentId,
        csv_path: &Path,
    ) -> Result<usize, MarketError> {
        let content = IdxAdapter::read_authorized_file(csv_path)?;
        let bars = IdxAdapter::parse_ohlcv_csv(
            instrument_id,
            &content,
            chrono::Utc::now().timestamp_millis(),
        )?;
        self.store.upsert_bars(&bars)
    }

    pub fn import_idx_broker_csv(
        &self,
        instrument_id: &InstrumentId,
        csv_path: &Path,
    ) -> Result<usize, MarketError> {
        let content = IdxAdapter::read_authorized_file(csv_path)?;
        let rows = IdxAdapter::parse_broker_flow_csv(
            instrument_id,
            &content,
            chrono::Utc::now().timestamp_millis(),
        )?;
        self.store.upsert_broker_flows(&rows)
    }

    pub fn import_idx_filing_json(
        &self,
        instrument_id: &InstrumentId,
        json_path: &Path,
    ) -> Result<String, MarketError> {
        let content = IdxAdapter::read_authorized_file(json_path)?;
        let now = chrono::Utc::now().timestamp_millis();
        let (filing, facts) = IdxAdapter::parse_filing_bundle_json(instrument_id, &content, now)?;
        let fid = filing.id.clone();
        self.store.upsert_filing_and_facts(&filing, &facts)?;
        let summary = facts
            .iter()
            .filter_map(|f| f.value.map(|v| format!("{}={}", f.concept, v)))
            .collect::<Vec<_>>()
            .join(", ");
        self.store.index_evidence(
            &fid,
            "idx_filing",
            filing.published_ts,
            &instrument_id.canonical_key(),
            &format!("Filing {} ({})", instrument_id.symbol, filing.period_end),
            &summary,
        )?;
        Ok(fid)
    }

    pub fn import_idx_constituents_csv(
        &self,
        index_id: &str,
        csv_path: &Path,
    ) -> Result<usize, MarketError> {
        let content = IdxAdapter::read_authorized_file(csv_path)?;
        let rows = IdxAdapter::parse_constituents_csv(
            index_id,
            &content,
            chrono::Utc::now().timestamp_millis(),
        )?;
        let count = rows.len();
        for m in rows {
            self.store.upsert_index_membership(&m)?;
        }
        Ok(count)
    }

    pub fn calculate_indicators(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<BTreeMap<String, Vec<Option<f64>>>, MarketError> {
        let bars = self.get_bars(instrument_id, interval, None, limit)?;
        compute_bundle(&bars)
    }

    pub fn eval_custom_indicator(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        expr: &str,
        limit: usize,
    ) -> Result<Vec<Option<f64>>, MarketError> {
        let bars = self.get_bars(instrument_id, interval, None, limit)?;
        eval_safe_expression(expr, &bars)
    }

    pub fn detect_patterns(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        limit: usize,
    ) -> Result<(Vec<DetectedPattern>, Vec<SupportResistanceCluster>), MarketError> {
        let bars = self.get_bars(instrument_id, interval, None, limit)?;
        Ok((
            detect_causal_patterns(&bars),
            cluster_support_resistance(&bars, 3, 3, 0.015),
        ))
    }

    pub fn screen_instruments(&self, interval: Interval) -> Result<Vec<ScreenerRow>, MarketError> {
        let insts = self.list_instruments(None)?;
        let mut rows = Vec::new();
        for inst in insts {
            let bars = self.get_bars(&inst.id, interval, None, 250)?;
            if let Some(r) = evaluate_screener(&inst.id, &bars) {
                rows.push(r);
            }
        }
        Ok(rows)
    }

    pub fn get_fundamentals(
        &self,
        instrument_id: &InstrumentId,
        as_of_ts: Option<i64>,
        shares_outstanding: Option<f64>,
    ) -> Result<Vec<FundamentalSnapshot>, MarketError> {
        let as_of = as_of_ts.unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
        let filings = self.store.query_filings_as_of(instrument_id, as_of)?;
        let latest_px = self
            .get_bars(instrument_id, Interval::D1, Some(as_of), 1)?
            .last()
            .and_then(|b| b.close.to_f64());
        let mut snaps = Vec::new();
        let mut prev_rating: Option<String> = None;
        for (fl, facts) in filings.into_iter().rev() {
            let ratios = compute_ratios(&fl, &facts, latest_px, shares_outstanding);
            let rating = rate_fundamentals(&ratios, prev_rating.as_deref());
            prev_rating = Some(rating.rating.clone());
            snaps.push(FundamentalSnapshot {
                ratios,
                rating,
                source_url: fl.source_url,
                content_hash: fl.content_hash,
            });
        }
        snaps.reverse();
        Ok(snaps)
    }

    pub fn compute_dcf(&self, inputs: &DcfInputs) -> Result<DcfValuation, MarketError> {
        compute_dcf(inputs)
    }

    pub fn get_broker_flow(
        &self,
        instrument_id: &InstrumentId,
        as_of_ts: Option<i64>,
        top_n: usize,
    ) -> Result<BrokerFlowSummary, MarketError> {
        let as_of = as_of_ts.unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
        let rows = self.store.query_broker_flows_as_of(instrument_id, as_of)?;
        let bars = self.get_bars(instrument_id, Interval::D1, Some(as_of), 10)?;
        let chg_pct = if bars.len() >= 2 {
            let c0 = bars
                .first()
                .unwrap()
                .close
                .to_f64()
                .unwrap_or(1.0)
                .max(1e-9);
            let c1 = bars.last().unwrap().close.to_f64().unwrap_or(c0);
            ((c1 - c0) / c0) * 100.0
        } else {
            0.0
        };
        Ok(analyze_broker_flow(&rows, None, chg_pct, top_n))
    }

    pub async fn get_order_book(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<OrderBookBundle, MarketError> {
        let snap = self.binance.fetch_order_book(instrument_id, 20).await?;
        let metrics = compute_order_book_metrics(&snap);
        Ok(OrderBookBundle {
            snapshot: snap,
            metrics,
        })
    }

    pub async fn get_fear_and_greed(
        &self,
        limit: usize,
    ) -> Result<Vec<FearGreedPoint>, MarketError> {
        self.news.fetch_fear_and_greed(limit).await
    }

    pub fn evaluate_signal(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        spec: &StrategySpec,
        as_of_ts: Option<i64>,
        stale_threshold_ms: i64,
    ) -> Result<Signal, MarketError> {
        let bars = self.get_bars(instrument_id, interval, as_of_ts, 300)?;
        let now = as_of_ts.unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
        let is_stale = bars
            .last()
            .map(|b| (now - b.received_ts) > stale_threshold_ms)
            .unwrap_or(true);
        let sig = evaluate_signal(spec, &bars, &OptionalContextScores::default(), is_stale)?;
        self.store.save_signal(&sig)?;
        Ok(sig)
    }

    pub fn run_backtest(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        spec: &StrategySpec,
        cfg: &BacktestConfig,
    ) -> Result<BacktestReport, MarketError> {
        let bars = self.get_bars(instrument_id, interval, None, 2000)?;
        run_walk_forward_backtest(spec, &bars, cfg)
    }

    pub fn paper_submit(
        &self,
        idempotency_key: &str,
        instrument_id: &InstrumentId,
        side: OrderSide,
        qty: Decimal,
        next_eligible_price: Decimal,
        feed_is_stale: bool,
    ) -> Result<PaperOrder, MarketError> {
        let mut broker = self
            .paper_broker
            .lock()
            .map_err(|_| MarketError::Internal("paper broker lock poisoned".into()))?;
        let marks = HashMap::new();
        let (order, fill, entries) = broker.submit_simulated_order(
            idempotency_key,
            instrument_id,
            side,
            qty,
            next_eligible_price,
            feed_is_stale,
            &marks,
        )?;
        self.store
            .save_paper_execution(&order, fill.as_ref(), &entries)?;
        Ok(order)
    }

    pub fn paper_portfolio(&self) -> Result<PaperPortfolioSnapshot, MarketError> {
        let broker = self
            .paper_broker
            .lock()
            .map_err(|_| MarketError::Internal("paper broker lock poisoned".into()))?;
        Ok(broker.portfolio_snapshot(&HashMap::new()))
    }

    pub fn paper_kill_switch(&self, active: bool) -> Result<bool, MarketError> {
        let mut broker = self
            .paper_broker
            .lock()
            .map_err(|_| MarketError::Internal("paper broker lock poisoned".into()))?;
        if active {
            broker.activate_kill_switch();
        } else {
            broker.reset_kill_switch();
        }
        Ok(broker.policy.kill_switch_active)
    }

    pub fn train_eval_ml_baseline(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
    ) -> Result<ModelCard, MarketError> {
        let bars = self.get_bars(instrument_id, interval, None, 1000)?;
        train_and_evaluate_baseline(&bars, 0.70, 5)
    }

    pub async fn ollama_health(&self) -> OllamaHealth {
        self.ollama.health_check().await
    }

    pub async fn explain_grounded(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        query: &str,
        language: &str,
    ) -> Result<GroundedExplanation, MarketError> {
        let spec = StrategySpec::default();
        let bars = self.get_bars(instrument_id, interval, None, 300)?;
        if bars.is_empty() {
            return Ok(GroundedExplanation {
                as_of: chrono::Utc::now().to_rfc3339(),
                thesis: "Abstaining: no historical bars cached for this instrument.".into(),
                evidence_ids: Vec::new(),
                risks: vec!["Fetch or import authorized market history first.".into()],
                conflicting_evidence: Vec::new(),
                missing_data: vec!["bars".into()],
                abstain: true,
            });
        }
        let sig = evaluate_signal(&spec, &bars, &OptionalContextScores::default(), false)?;
        let now = chrono::Utc::now().timestamp_millis();
        let mut evidence =
            self.store
                .search_evidence(query, Some(&instrument_id.canonical_key()), now, 5)?;
        for ev in &sig.evidence {
            evidence.push(market_plus_domain::EvidenceItem {
                evidence_id: ev.evidence_id.clone(),
                source: ev.source.clone(),
                available_ts: ev.available_ts,
                snippet: ev.explanation.clone(),
                numeric_facts: BTreeMap::new(),
            });
        }
        let as_of = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
        self.ollama
            .explain_grounded(&as_of, &sig, &evidence, language)
            .await
    }

    pub fn export_analyst_report(
        &self,
        format: &str,
        signal: &Signal,
        explanation: &GroundedExplanation,
        dataset_hash: &str,
    ) -> Result<String, MarketError> {
        export_analyst_report(format, signal, explanation, dataset_hash)
    }

    pub fn save_drawing(&self, drawing: &Drawing) -> Result<(), MarketError> {
        self.store.save_drawing(drawing)
    }

    pub fn list_drawings(
        &self,
        instrument_id: &InstrumentId,
        interval: Option<Interval>,
    ) -> Result<Vec<Drawing>, MarketError> {
        self.store.list_drawings(instrument_id, interval)
    }

    pub fn delete_drawing(&self, drawing_id: &str) -> Result<bool, MarketError> {
        self.store.delete_drawing(drawing_id)
    }

    pub fn provider_statuses(&self) -> Vec<ProviderStatus> {
        vec![self.binance.status(), self.fx.status(), self.idx.status()]
    }

    pub fn set_provider_credential(&self, key_name: &str, value: &str) -> Result<(), MarketError> {
        let allowed = [
            "idx_licensed_api_key",
            "oanda_v20_api_key",
            "coingecko_api_key",
        ];
        if !allowed.contains(&key_name) {
            return Err(MarketError::InvalidInput(format!(
                "Unsupported credential key '{key_name}'"
            )));
        }
        self.secrets.set_secret(key_name, value)
    }

    pub fn export_encrypted_bundle(
        &self,
        passphrase: &str,
    ) -> Result<EncryptedExportEnvelope, MarketError> {
        self.store.export_encrypted_bundle(passphrase)
    }

    pub fn import_encrypted_bundle(
        &self,
        envelope: &EncryptedExportEnvelope,
        passphrase: &str,
    ) -> Result<usize, MarketError> {
        self.store.import_encrypted_bundle(envelope, passphrase)
    }

    pub fn diagnostics_snapshot(&self) -> Result<DiagnosticsSnapshot, MarketError> {
        Ok(DiagnosticsSnapshot {
            migration_version: self.store.migration_version()?,
            instrument_count: self.list_instruments(None)?.len(),
            bus_deduped_events: self.bus.deduped_count(),
            providers: self.provider_statuses(),
            ollama_endpoint: "http://127.0.0.1:11434".into(),
            ollama_model: self.ollama.model_tag().to_string(),
        })
    }

    pub fn rank_fundamental_peers(&self, peers: &[PeerSnapshot]) -> Vec<PeerRankedResult> {
        winsorize_and_rank_peers(peers)
    }

    pub fn comps_summary(&self, sector: &str, peers: &[PeerSnapshot]) -> CompsSummary {
        compute_comps_summary(sector, peers)
    }

    pub fn broker_flow_event_study(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        signal_indices: &[usize],
    ) -> Result<EventStudyReport, MarketError> {
        let bars = self.get_bars(instrument_id, interval, None, 1000)?;
        Ok(compute_flow_event_study(&bars, signal_indices))
    }

    pub fn create_alert_rule(
        &self,
        instrument_id: &InstrumentId,
        condition_type: &str,
        threshold: f64,
    ) -> Result<AlertRule, MarketError> {
        let allowed = [
            "price_above",
            "price_below",
            "rsi_above",
            "rsi_below",
            "signal_flip",
        ];
        if !allowed.contains(&condition_type) {
            return Err(MarketError::InvalidInput(format!(
                "Unsupported alert condition_type '{condition_type}'"
            )));
        }
        let now = chrono::Utc::now().timestamp_millis();
        let nano = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(now as u128);
        let digest = market_plus_domain::sha256_hex(
            format!(
                "{}:{condition_type}:{threshold}:{nano}",
                instrument_id.canonical_key()
            )
            .as_bytes(),
        );
        let rule = AlertRule {
            id: format!("al-{}", &digest[..12]),
            instrument_id: instrument_id.clone(),
            condition_type: condition_type.into(),
            threshold,
            active: true,
            last_triggered_ts: None,
            created_ts: now,
        };
        self.store.upsert_alert_rule(&rule)?;
        Ok(rule)
    }

    pub fn list_alert_rules(
        &self,
        instrument_id: Option<&InstrumentId>,
    ) -> Result<Vec<AlertRule>, MarketError> {
        self.store.list_alert_rules(instrument_id)
    }

    pub fn delete_alert_rule(&self, rule_id: &str) -> Result<bool, MarketError> {
        self.store.delete_alert_rule(rule_id)
    }

    pub fn evaluate_alerts(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
    ) -> Result<Vec<AlertTriggerEvent>, MarketError> {
        let rules = self.store.list_alert_rules(Some(instrument_id))?;
        if rules.is_empty() {
            return Ok(Vec::new());
        }
        let bars = self.get_bars(instrument_id, interval, None, 300)?;
        let Some(last_bar) = bars.last() else {
            return Ok(Vec::new());
        };
        let last_close = last_bar.close.to_f64().unwrap_or(0.0);
        let cs = closes(&bars);
        let rsi_vals = rsi(&cs, 14).unwrap_or_default();
        let latest_rsi = rsi_vals.iter().rev().flatten().copied().next();
        let sig = evaluate_signal(
            &StrategySpec::default(),
            &bars,
            &OptionalContextScores::default(),
            false,
        )?;

        let now = chrono::Utc::now().timestamp_millis();
        let mut events = Vec::new();
        for rule in rules {
            if !rule.active {
                continue;
            }
            let (matched, observed, msg) = match rule.condition_type.as_str() {
                "price_above" if last_close >= rule.threshold => (
                    true,
                    last_close,
                    format!(
                        "{} close {:.2} >= {:.2}",
                        instrument_id.symbol, last_close, rule.threshold
                    ),
                ),
                "price_below" if last_close <= rule.threshold => (
                    true,
                    last_close,
                    format!(
                        "{} close {:.2} <= {:.2}",
                        instrument_id.symbol, last_close, rule.threshold
                    ),
                ),
                "rsi_above" if latest_rsi.map(|r| r >= rule.threshold).unwrap_or(false) => {
                    let r = latest_rsi.unwrap_or(0.0);
                    (
                        true,
                        r,
                        format!(
                            "{} RSI(14) {:.2} >= {:.2}",
                            instrument_id.symbol, r, rule.threshold
                        ),
                    )
                }
                "rsi_below" if latest_rsi.map(|r| r <= rule.threshold).unwrap_or(false) => {
                    let r = latest_rsi.unwrap_or(0.0);
                    (
                        true,
                        r,
                        format!(
                            "{} RSI(14) {:.2} <= {:.2}",
                            instrument_id.symbol, r, rule.threshold
                        ),
                    )
                }
                "signal_flip" if (sig.score as f64).abs() >= rule.threshold => (
                    true,
                    sig.score as f64,
                    format!(
                        "{} composite signal {:?} score {}",
                        instrument_id.symbol, sig.direction, sig.score
                    ),
                ),
                _ => (false, last_close, String::new()),
            };
            if matched {
                self.store.mark_alert_triggered(&rule.id, now)?;
                events.push(AlertTriggerEvent {
                    rule_id: rule.id,
                    instrument_key: instrument_id.canonical_key(),
                    condition_type: rule.condition_type,
                    threshold: rule.threshold,
                    observed_value: observed,
                    message: msg,
                    triggered_ts: now,
                });
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_seeds_metadata_and_diagnostics() {
        let engine = MarketPlusEngine::open_in_memory().unwrap();
        let diag = engine.diagnostics_snapshot().unwrap();
        assert_eq!(diag.migration_version, 3);
        assert!(diag.instrument_count >= 6);
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        assert!(engine
            .get_bars(&bbca, Interval::D1, None, 100)
            .unwrap()
            .is_empty());
    }
}
