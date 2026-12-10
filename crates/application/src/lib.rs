//! Application facade coordinating storage, authorized market providers,
//! event bus, indicators, patterns, fundamentals, flow, strategy, backtest,
//! simulated paper trading, ML calibration, and grounded local AI.

pub mod quant_ops;
pub use market_plus_backtest::{
    QuantBacktestConfig, QuantBacktestReport, QuantMetrics, SweepReport, SweepTrialPoint,
};
pub use market_plus_forecast::ForecastReport;
pub use market_plus_market_data::DataQualityReport;
pub use market_plus_retrieval::analysts::{
    AnalystConsensusReport, FactBundle, FactItem, RoleBrief,
};
pub use market_plus_storage::{ForecastWithEvaluation, WorkspaceLayoutRecord};
pub use quant_ops::{CompareInstrumentSummary, CompareReport, CompareSeriesPoint};

use market_plus_backtest::{run_walk_forward_backtest, BacktestConfig, BacktestReport};
use market_plus_domain::{
    idx_calendar::{idx_session_status, IdxMarketStatus},
    AssetClass, Bar, Drawing, GroundedExplanation, Instrument, InstrumentId, Interval, LiveQuote,
    MarketDataProvider, MarketError, OrderBookSnapshot, OrderSide, PaperOrder, ProviderEntitlement,
    ProviderStatus, SecretStore, Signal,
};
use market_plus_flow::{
    analyze_broker_flow, analyze_crypto_microstructure, compute_flow_event_study,
    compute_order_book_metrics, BrokerFlowSummary, CryptoMicrostructureAnalysis, DerivInput,
    EventStudyReport, OrderBookMetrics, TradePrint,
};
use market_plus_fundamentals::{
    compute_comps_summary, compute_dcf, compute_ratios, rate_fundamentals,
    winsorize_and_rank_peers, CompsSummary, DcfInputs, DcfValuation, FundamentalRating,
    FundamentalRatios, PeerRankedResult, PeerSnapshot,
};
use market_plus_indicators::{
    closes, compute_bundle, eval_safe_expression, fibonacci_retracements, rsi, FibonacciLevels,
};
use market_plus_market_data::{
    validate_readonly_provider_key, BinanceProvider, CancellationRegistry, EventBus,
    FearGreedPoint, FxProvider, GateDerivativesProvider, GateSpotProvider, IdxAdapter,
    InMemorySecretStore, IndodaxProvider, KlineStreamMessage, NewsSentimentFeed, StreamKlineUpdate,
    TwelveDataFxProvider, YahooPublicProvider,
};
use market_plus_ml::{train_and_evaluate_baseline, ModelCard};
use market_plus_patterns::{
    cluster_support_resistance, detect_causal_patterns, evaluate_screener, DetectedPattern,
    ScreenerRow, SupportResistanceCluster,
};
use market_plus_retrieval::{
    export_analyst_report, score_document_sentiment, OllamaClient, OllamaHealth,
};
use market_plus_risk::{PaperBrokerEngine, PaperPortfolioSnapshot};
pub use market_plus_storage::StoredNewsSentiment;
use market_plus_storage::{
    AlertRule, EncryptedExportEnvelope, JournalTrackRecord, ManualPosition, RecommendationEntry,
    RecommendationWithEval, SqliteResearchStore,
};
use market_plus_strategy::{
    compute_equity_trade_setup, compute_forex_m5_setup, evaluate_signal, EquityTradeSetup,
    ForexM5Setup, OptionalContextScores, StrategySpec,
};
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EquityResearchReport {
    pub symbol: String,
    pub instrument_key: String,
    pub as_of_date: String,
    pub retrieved_ts: i64,
    pub bars_count: usize,
    pub latest_open: f64,
    pub latest_high: f64,
    pub latest_low: f64,
    pub latest_close: f64,
    pub latest_volume: f64,
    pub price_source: String,
    pub idx_session_status: Option<IdxMarketStatus>,
    pub corporate_actions_count: usize,
    pub fundamentals_period_end: String,
    pub fundamentals_source: String,
    pub shares_outstanding: Option<f64>,
    pub market_cap_idr: Option<f64>,
    pub ratios: FundamentalRatios,
    pub rating: FundamentalRating,
    pub quarterly_revenue: Option<f64>,
    pub quarterly_net_income: Option<f64>,
    pub setup: EquityTradeSetup,
    pub ma7: Option<f64>,
    pub bb_upper: Option<f64>,
    pub bb_mid: Option<f64>,
    pub bb_lower: Option<f64>,
    pub fibonacci: Option<FibonacciLevels>,
    pub patterns_summary: Vec<DetectedPattern>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForexM5Report {
    pub instrument_key: String,
    pub as_of: String,
    pub retrieved_ts: i64,
    pub bars_count: usize,
    pub source: String,
    pub setup: ForexM5Setup,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveKlinePush {
    pub instrument_key: String,
    pub interval: String,
    pub stream_state: String,
    pub event_ts: i64,
    pub bar: Bar,
}

#[derive(Clone)]
pub struct MarketPlusEngine {
    pub store: SqliteResearchStore,
    pub bus: EventBus,
    pub cancellations: CancellationRegistry,
    pub secrets: Arc<dyn SecretStore>,
    pub binance: Arc<BinanceProvider>,
    pub gate_spot: Arc<GateSpotProvider>,
    pub indodax: Arc<IndodaxProvider>,
    pub fx: Arc<FxProvider>,
    pub twelvedata: Arc<TwelveDataFxProvider>,
    pub idx: Arc<IdxAdapter>,
    pub yahoo: Arc<YahooPublicProvider>,
    pub gate: Arc<GateDerivativesProvider>,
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
        let gate_spot = Arc::new(GateSpotProvider::default());
        let fx = Arc::new(FxProvider::new(secrets.clone()));
        let twelvedata = Arc::new(TwelveDataFxProvider::new(secrets.clone()));
        let idx = Arc::new(IdxAdapter::new(secrets.clone()));
        let yahoo = Arc::new(YahooPublicProvider::default());
        let gate = Arc::new(GateDerivativesProvider::default());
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
            gate_spot,
            indodax: Arc::new(IndodaxProvider::default()),
            fx,
            twelvedata,
            idx,
            yahoo,
            gate,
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
                id: InstrumentId::new("BINANCE", "LTCUSDT", AssetClass::Crypto, "USDT")?,
                name: "Litecoin / Tether USD".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::new(1, 3),
                timezone: "UTC".into(),
                sector: Some("Layer-1 Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "BNBUSDT", AssetClass::Crypto, "USDT")?,
                name: "BNB / Tether USD".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::new(1, 3),
                timezone: "UTC".into(),
                sector: Some("Exchange Token".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "XRPUSDT", AssetClass::Crypto, "USDT")?,
                name: "Ripple (XRP) / Tether USD".into(),
                tick_size: Decimal::new(1, 4),
                lot_size: Decimal::ONE,
                timezone: "UTC".into(),
                sector: Some("Payments Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "SOLUSDT", AssetClass::Crypto, "USDT")?,
                name: "Solana / Tether USD".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::new(1, 3),
                timezone: "UTC".into(),
                sector: Some("Layer-1 Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "TRXUSDT", AssetClass::Crypto, "USDT")?,
                name: "TRON / Tether USD".into(),
                tick_size: Decimal::new(1, 5),
                lot_size: Decimal::ONE,
                timezone: "UTC".into(),
                sector: Some("Layer-1 Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("BINANCE", "DOGEUSDT", AssetClass::Crypto, "USDT")?,
                name: "Dogecoin / Tether USD".into(),
                tick_size: Decimal::new(1, 5),
                lot_size: Decimal::ONE,
                timezone: "UTC".into(),
                sector: Some("Meme / Payments Crypto".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("FX_REF", "AUDJPY", AssetClass::Fx, "JPY")?,
                name: "Australian Dollar / Japanese Yen".into(),
                tick_size: Decimal::new(1, 3),
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("Major FX Cross".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("FX_REF", "GBPUSD", AssetClass::Fx, "USD")?,
                name: "British Pound / US Dollar".into(),
                tick_size: Decimal::new(1, 4),
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("Major FX".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("FX_REF", "AUDUSD", AssetClass::Fx, "USD")?,
                name: "Australian Dollar / US Dollar".into(),
                tick_size: Decimal::new(1, 4),
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("Major FX".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("FX_REF", "USDJPY", AssetClass::Fx, "JPY")?,
                name: "US Dollar / Japanese Yen".into(),
                tick_size: Decimal::new(1, 3),
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("Major FX".into()),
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
                id: InstrumentId::new("FX_REF", "EURUSD", AssetClass::Fx, "USD")?,
                name: "Euro / US Dollar".into(),
                tick_size: Decimal::new(1, 4),
                lot_size: Decimal::from(1000),
                timezone: "UTC".into(),
                sector: Some("Major FX".into()),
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
                id: InstrumentId::new("IDX", "TLKM", AssetClass::Equity, "IDR")?,
                name: "Telkom Indonesia (Persero) Tbk".into(),
                tick_size: Decimal::from(10),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Telecommunications".into()),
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
            Instrument {
                id: InstrumentId::new("IDX", "BBNI", AssetClass::Equity, "IDR")?,
                name: "Bank Negara Indonesia (Persero) Tbk".into(),
                tick_size: Decimal::from(10),
                lot_size: Decimal::from(100),
                timezone: "Asia/Jakarta".into(),
                sector: Some("Banking".into()),
                active: true,
            },
            Instrument {
                id: InstrumentId::new("IDX", "IHSG", AssetClass::Index, "IDR")?,
                name: "IDX Composite Index (^JKSE)".into(),
                tick_size: Decimal::new(1, 2),
                lot_size: Decimal::ONE,
                timezone: "Asia/Jakarta".into(),
                sector: Some("Benchmark Index".into()),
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

    pub fn ensure_instrument(&self, inst: &Instrument) -> Result<Instrument, MarketError> {
        self.store.upsert_instrument(inst)?;
        Ok(inst.clone())
    }

    pub async fn search_instruments(
        &self,
        query: &str,
        asset_class: Option<AssetClass>,
    ) -> Result<Vec<Instrument>, MarketError> {
        let raw_q = query.trim();
        let norm_q = canonical_search_symbol(raw_q);
        let lower_q = raw_q.to_lowercase();
        let matches = |inst: &Instrument| -> bool {
            if lower_q.is_empty() {
                return true;
            }
            (!norm_q.is_empty() && canonical_search_symbol(&inst.id.symbol).contains(&norm_q))
                || inst.id.symbol.to_lowercase().contains(&lower_q)
                || inst.name.to_lowercase().contains(&lower_q)
                || inst.id.venue.to_lowercase().contains(&lower_q)
                || inst
                    .sector
                    .as_deref()
                    .map(|s| s.to_lowercase().contains(&lower_q))
                    .unwrap_or(false)
        };

        let mut local = self.store.list_instruments(asset_class)?;
        if asset_class == Some(AssetClass::Equity) {
            local.extend(self.store.list_instruments(Some(AssetClass::Index))?);
        }
        let mut results: Vec<Instrument> = local.into_iter().filter(matches).collect();
        let mut seen: std::collections::HashSet<String> =
            results.iter().map(|i| i.id.canonical_key()).collect();

        if matches!(asset_class, None | Some(AssetClass::Fx))
            && (norm_q == "XAUUSD"
                || norm_q == "GOLD"
                || (raw_q.is_empty() && asset_class == Some(AssetClass::Fx)))
        {
            let id = InstrumentId::new("FX_REF", "XAUUSD", AssetClass::Fx, "USD")?;
            if seen.insert(id.canonical_key()) {
                results.push(Instrument {
                    id,
                    name: "Gold spot (USD per troy ounce)".into(),
                    tick_size: Decimal::new(1, 2),
                    lot_size: Decimal::ONE,
                    timezone: "UTC".into(),
                    sector: Some("Precious metals".into()),
                    active: true,
                });
            }
        }

        if raw_q.is_empty() {
            let public = match asset_class {
                Some(AssetClass::Equity) => self.idx.public_share_catalog().await?,
                Some(AssetClass::Crypto) => {
                    let (binance, indodax) = tokio::join!(
                        self.binance.fetch_spot_catalog(),
                        self.indodax.fetch_catalog()
                    );
                    match (binance, indodax) {
                        (Ok(mut primary), Ok(regional)) => {
                            primary.extend(regional);
                            primary
                        }
                        (Ok(catalog), _) | (_, Ok(catalog)) => catalog,
                        (Err(error), _) => return Err(error),
                    }
                }
                _ => Vec::new(),
            };
            results.extend(
                public
                    .into_iter()
                    .filter(|inst| seen.insert(inst.id.canonical_key())),
            );
            return Ok(results);
        }
        if !raw_q.is_empty() {
            let (crypto, regional, yahoo) = tokio::join!(
                async {
                    if matches!(asset_class, None | Some(AssetClass::Crypto)) {
                        self.binance.fetch_spot_catalog().await
                    } else {
                        Ok(Vec::new())
                    }
                },
                async {
                    if matches!(asset_class, None | Some(AssetClass::Crypto)) {
                        self.indodax.fetch_catalog().await
                    } else {
                        Ok(Vec::new())
                    }
                },
                async {
                    if asset_class == Some(AssetClass::Crypto) {
                        return Ok(Vec::new());
                    }
                    let is_currency_query =
                        asset_class == Some(AssetClass::Fx) || raw_q.contains('/');
                    let search_term = if is_currency_query
                        && norm_q.len() == 6
                        && norm_q.bytes().all(|byte| byte.is_ascii_alphabetic())
                    {
                        format!("{norm_q}=X")
                    } else {
                        raw_q.to_string()
                    };
                    if matches!(asset_class, None | Some(AssetClass::Equity)) {
                        if let Some(exact) = idx_search_term(raw_q) {
                            if let Ok(found) = self.yahoo.search_symbols(&exact).await {
                                if !found.is_empty() {
                                    return Ok(found);
                                }
                            }
                        }
                    }
                    self.yahoo.search_symbols(&search_term).await
                }
            );
            let mut provider_failure = None;
            let mut named_coins = std::collections::HashSet::new();
            match regional {
                Ok(catalog) => {
                    for inst in catalog.into_iter().filter(matches) {
                        if let Some(base) = inst.id.symbol.strip_suffix(&inst.id.quote_currency) {
                            named_coins.insert(base.to_owned());
                        }
                        if seen.insert(inst.id.canonical_key()) {
                            results.push(inst);
                        }
                    }
                }
                Err(error) => provider_failure = Some(error),
            }
            match crypto {
                Ok(catalog) => {
                    for inst in catalog.into_iter().filter(|inst| {
                        matches(inst)
                            || inst
                                .id
                                .symbol
                                .strip_suffix(&inst.id.quote_currency)
                                .is_some_and(|base| named_coins.contains(base))
                    }) {
                        if seen.insert(inst.id.canonical_key()) {
                            results.push(inst);
                        }
                    }
                }
                Err(error) => provider_failure = Some(error),
            }
            match yahoo {
                Ok(catalog) => {
                    for inst in catalog {
                        let class = inst.id.asset_class;
                        let in_scope = asset_class.is_none()
                            || asset_class == Some(class)
                            || (asset_class == Some(AssetClass::Equity)
                                && class == AssetClass::Index);
                        if in_scope && seen.insert(inst.id.canonical_key()) {
                            results.push(inst);
                        }
                    }
                }
                Err(error) => provider_failure = Some(error),
            }
            if matches!(asset_class, None | Some(AssetClass::Equity)) {
                let mut catalog = self.idx.cached_share_catalog();
                if catalog.is_none()
                    && (asset_class == Some(AssetClass::Equity)
                        || (results.is_empty() && idx_search_term(raw_q).is_some()))
                    && !results
                        .iter()
                        .any(|inst| inst.id.asset_class == AssetClass::Equity)
                {
                    match self.idx.public_share_catalog().await {
                        Ok(list) => catalog = Some(list),
                        Err(error) => provider_failure = Some(error),
                    }
                }
                if let Some(catalog) = catalog {
                    results.extend(
                        catalog
                            .into_iter()
                            .filter(matches)
                            .filter(|inst| seen.insert(inst.id.canonical_key())),
                    );
                }
            }
            if results.is_empty() {
                if let Some(error) = provider_failure {
                    return Err(error);
                }
            }
            results.sort_by_key(|inst| {
                let symbol = canonical_search_symbol(&inst.id.symbol);
                (symbol != norm_q, !symbol.starts_with(&norm_q))
            });
        }
        results.truncate(40);
        Ok(results)
    }

    pub async fn fetch_live_quote(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<LiveQuote, MarketError> {
        match instrument_id.asset_class {
            AssetClass::Crypto if instrument_id.venue == "INDODAX" => {
                self.indodax.fetch_quote(instrument_id).await
            }
            AssetClass::Fx if instrument_id.symbol == "XAUUSD" => {
                self.fx.fetch_gold_spot(instrument_id).await
            }
            AssetClass::Crypto => match self.binance.fetch_ticker_24hr(instrument_id).await {
                Ok(q) => Ok(q),
                Err(_) => self.gate_spot.fetch_ticker(instrument_id).await,
            },
            AssetClass::Equity | AssetClass::Index | AssetClass::Fx => {
                let y_sym = YahooPublicProvider::yahoo_symbol_for(instrument_id);
                self.yahoo.fetch_quote(instrument_id, &y_sym).await
            }
        }
    }

    pub async fn fetch_batch_quotes(&self, ids: &[InstrumentId]) -> Vec<LiveQuote> {
        let mut quotes = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(4) {
            let f0 = async {
                match chunk.first() {
                    Some(id) => self.fetch_live_quote(id).await.ok(),
                    None => None,
                }
            };
            let f1 = async {
                match chunk.get(1) {
                    Some(id) => self.fetch_live_quote(id).await.ok(),
                    None => None,
                }
            };
            let f2 = async {
                match chunk.get(2) {
                    Some(id) => self.fetch_live_quote(id).await.ok(),
                    None => None,
                }
            };
            let f3 = async {
                match chunk.get(3) {
                    Some(id) => self.fetch_live_quote(id).await.ok(),
                    None => None,
                }
            };
            let (q0, q1, q2, q3) = tokio::join!(f0, f1, f2, f3);
            for q in [q0, q1, q2, q3].into_iter().flatten() {
                quotes.push(q);
            }
        }
        quotes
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
        self.refresh_bars_range(instrument_id, interval, None, limit)
            .await
    }

    pub async fn refresh_bars_range(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        range_code: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Bar>, MarketError> {
        let requested_range = match range_code {
            Some("1D") => "1d",
            Some("5D") => "5d",
            Some("1M") => "1mo",
            Some("3M") => "3mo",
            Some("6M") => "6mo",
            Some("1Y") => "1y",
            Some("All") => "max",
            _ => match interval {
                Interval::Mo1 => "10y",
                Interval::W1 => "5y",
                Interval::D1 => "2y",
                Interval::H4 | Interval::H1 | Interval::M30 | Interval::M15 => "1mo",
                Interval::M5 | Interval::M1 => "5d",
            },
        };
        // Yahoo Finance strictly caps lookback windows on intraday granularities (1m <= 7d, 5m-30m <= 60d, 1h-4h <= 730d).
        let yahoo_range = match interval {
            Interval::M1 => match requested_range {
                "1d" => "1d",
                _ => "5d",
            },
            Interval::M5 | Interval::M15 | Interval::M30 => match requested_range {
                "1d" => "1d",
                "5d" => "5d",
                _ => "1mo",
            },
            Interval::H1 | Interval::H4 => match requested_range {
                "1d" | "5d" | "1mo" | "3mo" | "6mo" => requested_range,
                _ => "6mo",
            },
            _ => requested_range,
        };
        let bars = match instrument_id.asset_class {
            AssetClass::Crypto if instrument_id.venue == "INDODAX" => {
                self.indodax
                    .fetch_history(instrument_id, interval, limit)
                    .await?
            }
            AssetClass::Fx if instrument_id.symbol == "XAUUSD" => {
                self.twelvedata
                    .fetch_history(instrument_id, interval, limit)
                    .await?
            }
            AssetClass::Crypto => match self
                .binance
                .fetch_history(instrument_id, interval, limit)
                .await
            {
                Ok(v) => v,
                Err(_) => {
                    self.gate_spot
                        .fetch_history(instrument_id, interval, limit)
                        .await?
                }
            },
            AssetClass::Fx => {
                if let Ok(td_bars) = self
                    .twelvedata
                    .fetch_history(instrument_id, interval, limit)
                    .await
                {
                    td_bars
                } else {
                    let y_sym = YahooPublicProvider::yahoo_symbol_for(instrument_id);
                    match self
                        .yahoo
                        .fetch_chart(instrument_id, &y_sym, interval, yahoo_range)
                        .await
                    {
                        Ok(v) => v,
                        Err(e) if interval == Interval::D1 => self
                            .fx
                            .fetch_history(instrument_id, interval, limit)
                            .await
                            .map_err(|_| e)?,
                        Err(e) => return Err(e),
                    }
                }
            }
            AssetClass::Equity | AssetClass::Index => {
                if self.idx.has_licensed_key() && instrument_id.asset_class == AssetClass::Equity {
                    self.idx.fetch_licensed_history(instrument_id).await?
                } else {
                    let y_sym = YahooPublicProvider::yahoo_symbol_for(instrument_id);
                    self.yahoo
                        .fetch_chart(instrument_id, &y_sym, interval, yahoo_range)
                        .await?
                }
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

    pub fn fibonacci_levels(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        lookback: usize,
    ) -> Result<Option<FibonacciLevels>, MarketError> {
        let bars = self.get_bars(instrument_id, interval, None, lookback.max(1))?;
        Ok(fibonacci_retracements(&bars, lookback))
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
        if instrument_id.venue == "INDODAX" {
            return Err(MarketError::Entitlement(
                "Depth analysis on this screen is available for Binance and Gate.io spot".into(),
            ));
        }
        let snap = match self.binance.fetch_order_book(instrument_id, 20).await {
            Ok(s) => s,
            Err(_) => self.gate_spot.fetch_order_book(instrument_id, 20).await?,
        };
        let _ = self.store.save_orderbook_snapshot("live-book", &snap);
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
        if let Some(last) = bars.last() {
            let dir_str = format!("{:?}", sig.direction);
            let close_px = last.close.to_f64().unwrap_or(0.0);
            let inv_px = sig
                .invalidation_price
                .and_then(|d| d.to_f64())
                .unwrap_or(close_px);
            let rec = RecommendationEntry {
                id: format!("rec-{}", sig.id),
                signal_id: sig.id.clone(),
                instrument_id: instrument_id.clone(),
                interval,
                provider_id: last.provider_id.clone(),
                venue: instrument_id.venue.clone(),
                rule_version: sig.strategy_version.clone(),
                direction: dir_str,
                score: sig.score,
                entry_low: close_px,
                entry_high: close_px,
                stop_loss: inv_px,
                tp1: if sig.score > 0 {
                    close_px + (close_px - inv_px).abs() * 1.5
                } else {
                    close_px - (inv_px - close_px).abs() * 1.5
                },
                tp2: if sig.score > 0 {
                    close_px + (close_px - inv_px).abs() * 2.5
                } else {
                    close_px - (inv_px - close_px).abs() * 2.5
                },
                horizon: sig.horizon.clone(),
                issued_as_of_ts: last.open_ts,
                retrieved_ts: chrono::Utc::now().timestamp_millis(),
                freshness_state: sig.freshness.clone(),
                rationale: sig.reason.clone(),
            };
            let _ = self.store.log_recommendation(&rec);
        }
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
        let mut bars = self.get_bars(instrument_id, interval, None, 1000)?;
        bars.retain(|bar| bar.is_final);
        let start = bars.last().map_or(0, |last| {
            bars.iter()
                .rposition(|bar| bar.provider_id != last.provider_id)
                .map_or(0, |index| index + 1)
        });
        train_and_evaluate_baseline(&bars[start..], 0.70, 5)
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
        vec![
            self.binance.status(),
            self.gate_spot.status(),
            self.gate.status(),
            self.yahoo.status(),
            self.fx.status(),
            self.twelvedata.status(),
            self.idx.status(),
        ]
    }

    pub fn set_provider_credential(&self, key_name: &str, value: &str) -> Result<(), MarketError> {
        let allowed = [
            "idx_licensed_api_key",
            "oanda_v20_api_key",
            "twelvedata_api_key",
            "coingecko_api_key",
        ];
        if !allowed.contains(&key_name) {
            return Err(MarketError::InvalidInput(format!(
                "Unsupported credential key '{key_name}'"
            )));
        }
        validate_readonly_provider_key(key_name, value)?;
        self.secrets.set_secret(key_name, value)
    }

    pub async fn test_provider_connection(
        &self,
        provider_id: &str,
    ) -> Result<ProviderStatus, MarketError> {
        match provider_id {
            "binance_public" => {
                let btc = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT")?;
                let _ = self.binance.fetch_history(&btc, Interval::H1, 2).await;
                Ok(self.binance.status())
            }
            "gate_spot" => {
                let btc = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT")?;
                let _ = self.gate_spot.fetch_history(&btc, Interval::H1, 2).await;
                Ok(self.gate_spot.status())
            }
            "gate_futures_usdt" => {
                let _ = self.gate.fetch_derivatives_snapshot("BTC_USDT", 2).await;
                Ok(self.gate.status())
            }
            "yahoo_public" => {
                let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR")?;
                let _ = self
                    .yahoo
                    .fetch_chart(&bbca, "BBCA.JK", Interval::D1, "5d")
                    .await;
                Ok(self.yahoo.status())
            }
            "fx_reference" => {
                let usdidr = InstrumentId::new("FX_REF", "USDIDR", AssetClass::Fx, "IDR")?;
                let _ = self.fx.fetch_history(&usdidr, Interval::D1, 5).await;
                Ok(self.fx.status())
            }
            "alternative_fng" => {
                let t0 = std::time::Instant::now();
                match self.news.fetch_fear_and_greed(1).await {
                    Ok(_) => Ok(ProviderStatus {
                        id: "alternative_fng".into(),
                        name: "Alternative.me Fear & Greed".into(),
                        entitlement: ProviderEntitlement::PublicFree,
                        configured: true,
                        healthy: true,
                        delay_label: "Daily Sentiment Index".into(),
                        terms_url: "https://alternative.me/crypto/fear-and-greed-index/".into(),
                        last_sync_ts: Some(chrono::Utc::now().timestamp_millis()),
                        last_latency_ms: Some(t0.elapsed().as_millis() as u64),
                        last_error: None,
                    }),
                    Err(e) => Ok(ProviderStatus {
                        id: "alternative_fng".into(),
                        name: "Alternative.me Fear & Greed".into(),
                        entitlement: ProviderEntitlement::PublicFree,
                        configured: true,
                        healthy: false,
                        delay_label: "Daily Sentiment Index".into(),
                        terms_url: "https://alternative.me/crypto/fear-and-greed-index/".into(),
                        last_sync_ts: Some(chrono::Utc::now().timestamp_millis()),
                        last_latency_ms: Some(t0.elapsed().as_millis() as u64),
                        last_error: Some(e.to_string()),
                    }),
                }
            }
            "idx_authorized" => Ok(self.idx.status()),
            "twelvedata_fx" => {
                let usdjpy = InstrumentId::new("FX_REF", "USDJPY", AssetClass::Fx, "JPY")?;
                let _ = self
                    .twelvedata
                    .fetch_history(&usdjpy, Interval::M5, 5)
                    .await;
                Ok(self.twelvedata.status())
            }
            other => Err(MarketError::InvalidInput(format!(
                "Unknown provider_id '{other}'"
            ))),
        }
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

    pub fn idx_market_status(&self) -> IdxMarketStatus {
        idx_session_status(chrono::Utc::now().timestamp_millis())
    }

    pub fn query_index_constituents(
        &self,
        index_id: &str,
        as_of_ts: Option<i64>,
    ) -> Result<Vec<InstrumentId>, MarketError> {
        let ts = as_of_ts.unwrap_or_else(|| chrono::Utc::now().timestamp_millis());
        self.store
            .query_index_constituents_as_of(&index_id.to_uppercase(), ts)
    }

    pub async fn analyze_equity_live(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<EquityResearchReport, MarketError> {
        let y_sym = YahooPublicProvider::yahoo_symbol_for(instrument_id);
        let (bars, actions) = self
            .yahoo
            .fetch_chart_with_events(instrument_id, &y_sym, Interval::D1, "2y")
            .await?;
        self.store.upsert_bars(&bars)?;
        for ca in &actions {
            let _ = self.store.insert_corporate_action(ca);
        }
        let stored_cas = self
            .store
            .query_corporate_actions(instrument_id)
            .map(|v| v.len())
            .unwrap_or(actions.len());
        let retrieved_ts = chrono::Utc::now().timestamp_millis();
        let idx_session = (instrument_id.venue == "IDX").then(|| idx_session_status(retrieved_ts));

        let (filing, facts, shares_outstanding) = self
            .yahoo
            .fetch_fundamentals_timeseries(instrument_id, &y_sym)
            .await?;
        self.store.upsert_filing_and_facts(&filing, &facts)?;

        let last = bars
            .last()
            .ok_or_else(|| MarketError::InvalidInput("No daily bars returned".into()))?;
        let latest_open = last.open.to_f64().unwrap_or(0.0);
        let latest_high = last.high.to_f64().unwrap_or(0.0);
        let latest_low = last.low.to_f64().unwrap_or(0.0);
        let latest_close = last.close.to_f64().unwrap_or(0.0);
        let latest_volume = last.volume.to_f64().unwrap_or(0.0);
        let as_of_date = chrono::DateTime::from_timestamp_millis(last.open_ts)
            .map(|dt| dt.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "unknown".into());

        let ratios = compute_ratios(&filing, &facts, Some(latest_close), shares_outstanding);
        let rating = rate_fundamentals(&ratios, None);
        let fund_score = ((rating.composite_score - 50.0) / 50.0).clamp(-1.0, 1.0);
        let setup = compute_equity_trade_setup(&bars, fund_score, instrument_id.venue == "IDX")?;

        let quarterly_revenue = facts
            .iter()
            .find(|f| f.concept == "quarterly_revenue")
            .and_then(|f| f.value.and_then(|d| d.to_f64()));
        let quarterly_net_income = facts
            .iter()
            .find(|f| f.concept == "quarterly_net_income")
            .and_then(|f| f.value.and_then(|d| d.to_f64()));
        let market_cap_idr = shares_outstanding.map(|s| s * latest_close);
        let bundle = compute_bundle(&bars)?;
        let last_of = |key: &str| {
            bundle
                .get(key)
                .and_then(|v| v.last().copied().flatten())
                .map(|x| (x * 100.0).round() / 100.0)
        };
        let ma7 = last_of("sma7");
        let bb_upper = last_of("bb_upper");
        let bb_mid = last_of("bb_mid");
        let bb_lower = last_of("bb_lower");
        let fibonacci = fibonacci_retracements(&bars, 120);
        let all_pats = detect_causal_patterns(&bars);
        let mut patterns_summary: Vec<DetectedPattern> = all_pats
            .into_iter()
            .filter(|p| p.category != "candlestick" || p.signal_marker.is_some())
            .collect();
        if patterns_summary.len() > 12 {
            let start = patterns_summary.len() - 12;
            patterns_summary = patterns_summary.split_off(start);
        }

        let rec_digest = market_plus_domain::sha256_hex(
            format!(
                "{}:1d:{}:{}:eq-live-v2",
                instrument_id.canonical_key(),
                last.open_ts,
                setup.signal
            )
            .as_bytes(),
        );
        let _ = self.store.log_recommendation(&RecommendationEntry {
            id: format!("rec-{}", &rec_digest[..16]),
            signal_id: format!("sig-eq-{}", &rec_digest[..12]),
            instrument_id: instrument_id.clone(),
            interval: Interval::D1,
            provider_id: last.provider_id.clone(),
            venue: instrument_id.venue.clone(),
            rule_version: "equity-setup@2.0.0".into(),
            direction: setup.signal.clone(),
            score: (setup.confidence * 100.0).round() as i32
                * if setup.signal.eq_ignore_ascii_case("Sell") {
                    -1
                } else {
                    1
                },
            entry_low: setup.entry_zone_low,
            entry_high: setup.entry_zone_high,
            stop_loss: setup.stop_loss,
            tp1: setup.target_1,
            tp2: setup.target_2,
            horizon: "swing_5d".into(),
            issued_as_of_ts: last.open_ts,
            retrieved_ts,
            freshness_state: if idx_session
                .as_ref()
                .map(|s| s.is_trading_day)
                .unwrap_or(false)
            {
                "delayed".into()
            } else {
                "eod_closed".into()
            },
            rationale: setup.reasoning.join(" "),
        });

        Ok(EquityResearchReport {
            symbol: instrument_id.symbol.clone(),
            instrument_key: instrument_id.canonical_key(),
            as_of_date,
            retrieved_ts,
            bars_count: bars.len(),
            latest_open,
            latest_high,
            latest_low,
            latest_close,
            latest_volume,
            price_source: format!("Yahoo Finance Public Chart ({y_sym})"),
            idx_session_status: idx_session,
            corporate_actions_count: stored_cas,
            fundamentals_period_end: filing.period_end,
            fundamentals_source: filing.source_url,
            shares_outstanding,
            market_cap_idr,
            ratios,
            rating,
            quarterly_revenue,
            quarterly_net_income,
            setup,
            ma7,
            bb_upper,
            bb_mid,
            bb_lower,
            fibonacci,
            patterns_summary,
        })
    }

    pub async fn analyze_crypto_microstructure_live(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<CryptoMicrostructureAnalysis, MarketError> {
        if instrument_id.venue == "INDODAX" {
            return Err(MarketError::Entitlement("Indodax spot quote and chart are available. Advanced flow requires Binance or Gate.io".into()));
        }
        let (bars, order_book, raw_trades, _spot_provider_id) = match self
            .binance
            .fetch_history(instrument_id, Interval::H4, 150)
            .await
        {
            Ok(b) => {
                let ob = self.binance.fetch_order_book(instrument_id, 50).await;
                let tr = self.binance.fetch_agg_trades(instrument_id, 500).await;
                match (ob, tr) {
                    (Ok(book), Ok(trades)) => (b, book, trades, "binance_public"),
                    _ => {
                        let gb = self
                            .gate_spot
                            .fetch_history(instrument_id, Interval::H4, 150)
                            .await?;
                        let gob = self.gate_spot.fetch_order_book(instrument_id, 50).await?;
                        let gtr = self.gate_spot.fetch_agg_trades(instrument_id, 500).await?;
                        (gb, gob, gtr, "gate_spot")
                    }
                }
            }
            Err(_) => {
                let gb = self
                    .gate_spot
                    .fetch_history(instrument_id, Interval::H4, 150)
                    .await?;
                let gob = self.gate_spot.fetch_order_book(instrument_id, 50).await?;
                let gtr = self.gate_spot.fetch_agg_trades(instrument_id, 500).await?;
                (gb, gob, gtr, "gate_spot")
            }
        };
        self.store.upsert_bars(&bars)?;
        let _ = self.store.save_orderbook_snapshot(
            &format!("live-{}", chrono::Utc::now().timestamp_millis()),
            &order_book,
        );

        let trades: Vec<TradePrint> = raw_trades
            .into_iter()
            .map(|t| TradePrint {
                price: t.price,
                qty: t.qty,
                is_buyer_maker: t.is_buyer_maker,
            })
            .collect();

        let base = instrument_id.symbol.trim_end_matches("USDT");
        let contract = format!("{base}_USDT");
        let (deriv, deriv_status_msg) =
            match self.gate.fetch_derivatives_snapshot(&contract, 24).await {
                Ok(d) => (
                    Some(DerivInput {
                        venue: "Gate.io Perpetual".into(),
                        contract: d.contract,
                        open_interest: d.latest_oi,
                        oi_delta_pct: d.oi_delta_pct,
                        funding_rate_pct: d.funding_rate_pct,
                        lsr_account: d.lsr_account,
                        lsr_taker: d.lsr_taker,
                        top_lsr_size: d.top_lsr_size,
                        mark_price: d.mark_price,
                        long_liq_usd: d.long_liq_usd,
                        short_liq_usd: d.short_liq_usd,
                    }),
                    "Live (Gate.io Futures)".to_string(),
                ),
                Err(err) => (None, format!("Unavailable ({err})")),
            };

        let as_of = chrono::Utc::now().to_rfc3339();
        let mut analysis = analyze_crypto_microstructure(
            &instrument_id.symbol,
            &as_of,
            &bars,
            &order_book,
            &trades,
            deriv.as_ref(),
        )
        .map_err(MarketError::InvalidInput)?;
        analysis.spot_provider = _spot_provider_id.into();
        analysis.spot_venue = if _spot_provider_id == "gate_spot" {
            "Gate.io Spot (fallback)".into()
        } else {
            "Binance Spot".into()
        };
        analysis.derivatives_status = deriv_status_msg;
        if let Some(last_bar) = bars.last() {
            let cr_digest = market_plus_domain::sha256_hex(
                format!(
                    "{}:4h:{}:{}:crypto-flow-v2",
                    instrument_id.canonical_key(),
                    last_bar.open_ts,
                    analysis.setup.direction
                )
                .as_bytes(),
            );
            let _ = self.store.log_recommendation(&RecommendationEntry {
                id: format!("rec-{}", &cr_digest[..16]),
                signal_id: format!("sig-cr-{}", &cr_digest[..12]),
                instrument_id: instrument_id.clone(),
                interval: Interval::H4,
                provider_id: analysis.spot_provider.clone(),
                venue: analysis.spot_venue.clone(),
                rule_version: "crypto-flow@2.0.0".into(),
                direction: analysis.setup.direction.clone(),
                score: (analysis.setup.confidence * 100.0).round() as i32
                    * if analysis.setup.direction.eq_ignore_ascii_case("Short") {
                        -1
                    } else {
                        1
                    },
                entry_low: analysis.setup.entry_zone_low,
                entry_high: analysis.setup.entry_zone_high,
                stop_loss: analysis.setup.stop_loss,
                tp1: analysis.setup.take_profit_1,
                tp2: analysis.setup.take_profit_2,
                horizon: "4h_swing".into(),
                issued_as_of_ts: last_bar.open_ts,
                retrieved_ts: analysis.retrieved_ts,
                freshness_state: "live".into(),
                rationale: analysis.setup.reasoning.join(" "),
            });
        }
        Ok(analysis)
    }

    pub async fn analyze_forex_m5_live(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<ForexM5Report, MarketError> {
        let y_sym = format!("{}=X", instrument_id.symbol);
        let (bars, source_label) = match self
            .twelvedata
            .fetch_history(instrument_id, Interval::M5, 300)
            .await
        {
            Ok(b) if !b.is_empty() => (b, format!("Twelve Data FX M5 ({})", instrument_id.symbol)),
            Err(error) if instrument_id.symbol == "XAUUSD" => return Err(error),
            Ok(_) if instrument_id.symbol == "XAUUSD" => {
                return Err(MarketError::Offline(
                    "No XAU/USD candles returned by Twelve Data".into(),
                ));
            }
            _ => {
                let yb = self
                    .yahoo
                    .fetch_chart(instrument_id, &y_sym, Interval::M5, "5d")
                    .await?;
                (yb, format!("Yahoo Finance Public Chart M5 ({y_sym})"))
            }
        };
        self.store.upsert_bars(&bars)?;

        let pair = if instrument_id.symbol.len() == 6 {
            format!(
                "{}/{}",
                &instrument_id.symbol[..3],
                &instrument_id.symbol[3..]
            )
        } else {
            instrument_id.symbol.clone()
        };
        let setup = compute_forex_m5_setup(&pair, &bars, 1.5)?;
        let as_of = bars
            .last()
            .and_then(|b| chrono::DateTime::from_timestamp_millis(b.close_ts))
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| chrono::Utc::now().to_rfc3339());

        let retrieved_ts = chrono::Utc::now().timestamp_millis();
        if let Some(last_bar) = bars.last() {
            let fx_digest = market_plus_domain::sha256_hex(
                format!(
                    "{}:5m:{}:{}:fx-m5-v2",
                    instrument_id.canonical_key(),
                    last_bar.open_ts,
                    setup.direction
                )
                .as_bytes(),
            );
            let _ = self.store.log_recommendation(&RecommendationEntry {
                id: format!("rec-{}", &fx_digest[..16]),
                signal_id: format!("sig-fx-{}", &fx_digest[..12]),
                instrument_id: instrument_id.clone(),
                interval: Interval::M5,
                provider_id: last_bar.provider_id.clone(),
                venue: "FX".into(),
                rule_version: "fx-m5@2.0.0".into(),
                direction: setup.direction.clone(),
                score: (setup.confidence * 100.0).round() as i32
                    * if setup.direction.eq_ignore_ascii_case("Short") {
                        -1
                    } else {
                        1
                    },
                entry_low: setup.entry_price,
                entry_high: setup.entry_price,
                stop_loss: setup.stop_loss,
                tp1: setup.take_profit_1,
                tp2: setup.take_profit_2,
                horizon: "intraday_m5".into(),
                issued_as_of_ts: last_bar.open_ts,
                retrieved_ts,
                freshness_state: if source_label.starts_with("Twelve") {
                    "live".into()
                } else {
                    "delayed".into()
                },
                rationale: setup.reasoning.join(" "),
            });
        }

        Ok(ForexM5Report {
            instrument_key: instrument_id.canonical_key(),
            as_of,
            retrieved_ts,
            bars_count: bars.len(),
            source: source_label,
            setup,
        })
    }

    pub fn list_recommendations(
        &self,
        instrument_id: Option<&InstrumentId>,
        limit: usize,
    ) -> Result<Vec<RecommendationWithEval>, MarketError> {
        self.store.list_recommendations(instrument_id, limit)
    }

    pub fn evaluate_journal(
        &self,
        max_bars_horizon: usize,
    ) -> Result<JournalTrackRecord, MarketError> {
        self.store.evaluate_recommendation_journal(max_bars_horizon)
    }

    pub fn journal_track_record(
        &self,
        instrument_id: Option<&InstrumentId>,
    ) -> Result<JournalTrackRecord, MarketError> {
        self.store.journal_track_record(instrument_id)
    }

    pub fn add_manual_position(&self, pos: &ManualPosition) -> Result<(), MarketError> {
        self.store.add_manual_position(pos)
    }

    pub fn close_manual_position(
        &self,
        position_id: &str,
        exit_price: f64,
        exit_ts: i64,
    ) -> Result<bool, MarketError> {
        self.store
            .close_manual_position(position_id, exit_price, exit_ts)
    }

    pub fn list_manual_positions(&self) -> Result<Vec<ManualPosition>, MarketError> {
        self.store.list_manual_positions()
    }

    pub fn prune_retention(&self, retain_days: i64) -> Result<usize, MarketError> {
        self.store.prune_retention(retain_days)
    }

    /// Starts live Binance WebSocket kline streaming for a Crypto/BINANCE symbol, cancelling any prior stream.
    pub fn start_crypto_stream(
        &self,
        instrument_id: &InstrumentId,
        interval: Interval,
        on_push: Arc<dyn Fn(LiveKlinePush) + Send + Sync>,
    ) -> Result<String, MarketError> {
        if instrument_id.asset_class != AssetClass::Crypto
            || !instrument_id.venue.eq_ignore_ascii_case("BINANCE")
        {
            return Err(MarketError::InvalidInput(
                "WebSocket kline stream is only supported for BINANCE crypto pairs".into(),
            ));
        }
        const JOB_ID: &str = "crypto-kline-stream";
        let handle = tokio::runtime::Handle::try_current().map_err(|_| {
            MarketError::Internal("Async Tokio runtime required for live WebSocket stream".into())
        })?;
        self.cancellations.cancel(JOB_ID);
        let cancel = self.cancellations.register(JOB_ID);
        let iid = instrument_id.clone();
        let canonical_key = iid.canonical_key();
        let interval_str = interval.as_str().to_string();
        let binance = self.binance.clone();
        let bus = self.bus.clone();
        let engine = self.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

        let stream_iid = iid.clone();
        let stream_cancel = cancel.clone();
        handle.spawn(async move {
            binance
                .stream_klines_to_channel(stream_iid, interval, bus, stream_cancel, Some(tx))
                .await;
        });

        handle.spawn(async move {
            while let Some(msg) = rx.recv().await {
                if cancel.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                match msg {
                    KlineStreamMessage::Tick(StreamKlineUpdate { event_ts, bar }) => {
                        if bar.is_final {
                            let _ = engine.store.upsert_bars(std::slice::from_ref(&bar));
                        }
                        on_push(LiveKlinePush {
                            instrument_key: canonical_key.clone(),
                            interval: interval_str.clone(),
                            stream_state: "live_stream".into(),
                            event_ts,
                            bar,
                        });
                    }
                    KlineStreamMessage::Gap { .. }
                    | KlineStreamMessage::Connected { reconnected: true } => {
                        if let Ok(bars) = engine.refresh_bars(&iid, interval, 120).await {
                            if let Some(last) = bars.last().cloned() {
                                on_push(LiveKlinePush {
                                    instrument_key: canonical_key.clone(),
                                    interval: interval_str.clone(),
                                    stream_state: "gap_recovered".into(),
                                    event_ts: last.received_ts,
                                    bar: last,
                                });
                            }
                        }
                    }
                    KlineStreamMessage::Connected { reconnected: false }
                    | KlineStreamMessage::Reconnecting { .. } => {}
                }
            }
        });
        Ok(JOB_ID.to_string())
    }

    /// Fetches permitted public RSS headlines for an instrument, scores sentiment, indexes FTS5 evidence, and stores them.
    pub async fn refresh_news_sentiment(
        &self,
        instrument_id: &InstrumentId,
    ) -> Result<Vec<StoredNewsSentiment>, MarketError> {
        let canonical = instrument_id.canonical_key();
        let sym = instrument_id.symbol.to_uppercase();
        let mut feeds: Vec<(&'static str, String, bool)> = Vec::new();
        match instrument_id.asset_class {
            AssetClass::Equity => {
                feeds.push((
                    "Yahoo Finance RSS",
                    format!("https://feeds.finance.yahoo.com/rss/2.0/headline?s={sym}.JK&region=US&lang=en-US"),
                    false,
                ));
            }
            AssetClass::Crypto => {
                let quote = instrument_id.quote_currency.to_uppercase();
                let base = sym.strip_suffix(&quote).unwrap_or(&sym);
                feeds.push((
                    "Yahoo Finance RSS",
                    format!("https://feeds.finance.yahoo.com/rss/2.0/headline?s={base}-USD&region=US&lang=en-US"),
                    false,
                ));
                feeds.push((
                    "CoinTelegraph RSS",
                    "https://cointelegraph.com/rss".into(),
                    true,
                ));
            }
            AssetClass::Fx => {
                feeds.push((
                    "Yahoo Finance RSS",
                    format!("https://feeds.finance.yahoo.com/rss/2.0/headline?s={sym}=X&region=US&lang=en-US"),
                    false,
                ));
            }
            AssetClass::Index => {
                let y_sym = if sym == "IHSG" || sym == "JKSE" {
                    "^JKSE".to_string()
                } else {
                    format!("^{sym}")
                };
                feeds.push((
                    "Yahoo Finance RSS",
                    format!("https://feeds.finance.yahoo.com/rss/2.0/headline?s={y_sym}&region=US&lang=en-US"),
                    false,
                ));
            }
        }

        let base_token = instrument_id
            .symbol
            .strip_suffix(&instrument_id.quote_currency)
            .unwrap_or(&instrument_id.symbol)
            .to_lowercase();
        let inst_name_token = self.store.list_instruments(None).ok().and_then(|list| {
            list.into_iter()
                .find(|i| i.id == *instrument_id)
                .and_then(|i| {
                    i.name
                        .split(['/', '(', ' '])
                        .next()
                        .map(|w| w.trim().to_lowercase())
                        .filter(|w| w.len() >= 3)
                })
        });

        let mut any_ok = false;
        let mut last_err: Option<MarketError> = None;
        for (source_name, url, require_match) in feeds {
            match self.news.fetch_rss_feed(source_name, &url, "en").await {
                Ok(items) => {
                    any_ok = true;
                    for mut doc in items {
                        if require_match {
                            let haystack =
                                format!("{} {}", doc.title, doc.summary_text).to_lowercase();
                            let has_word =
                                haystack.split(|c: char| !c.is_alphanumeric()).any(|w| {
                                    w == base_token
                                        || inst_name_token.as_ref().is_some_and(|n| w == n.as_str())
                                });
                            if !has_word {
                                continue;
                            }
                        }
                        if !doc.instrument_tags.contains(&canonical) {
                            doc.instrument_tags.push(canonical.clone());
                        }
                        let sent = score_document_sentiment(&doc);
                        self.store
                            .upsert_document_and_sentiment(&doc, Some(&sent))?;
                        self.store.index_evidence(
                            &doc.id,
                            &doc.source_name,
                            doc.published_ts,
                            &canonical,
                            &doc.title,
                            &doc.summary_text,
                        )?;
                    }
                }
                Err(err) => last_err = Some(err),
            }
        }
        let stored = self
            .store
            .list_documents_with_sentiment(Some(&canonical), 20)?;
        if !any_ok && stored.is_empty() {
            if let Some(err) = last_err {
                return Err(err);
            }
        }
        Ok(stored)
    }

    pub fn list_news_sentiment(
        &self,
        instrument_id: Option<&InstrumentId>,
        limit: usize,
    ) -> Result<Vec<StoredNewsSentiment>, MarketError> {
        let key = instrument_id.map(|i| i.canonical_key());
        self.store
            .list_documents_with_sentiment(key.as_deref(), limit)
    }

    /// Cancels any active Binance WebSocket kline stream.
    pub fn stop_crypto_stream(&self, job_id: Option<&str>) -> bool {
        let key = job_id.unwrap_or("crypto-kline-stream");
        let cancelled = self.cancellations.cancel(key);
        self.cancellations.remove(key);
        cancelled
    }
}

fn canonical_search_symbol(symbol: &str) -> String {
    let symbol = symbol.trim().to_uppercase();
    let symbol = symbol
        .strip_suffix(".JK")
        .or_else(|| symbol.strip_suffix("=X"))
        .unwrap_or(&symbol);
    match symbol.replace(['/', '-', '_', ' '], "").as_str() {
        "GOLDUSD" => "XAUUSD".into(),
        normalized => normalized.into(),
    }
}

fn idx_search_term(symbol: &str) -> Option<String> {
    let code = symbol.trim().to_ascii_uppercase();
    let code = code.strip_suffix(".JK").unwrap_or(&code);
    (code.len() == 4 && code.bytes().all(|byte| byte.is_ascii_uppercase()))
        .then(|| format!("{code}.JK"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instrument_search_prioritizes_exact_pairs_with_common_separators() {
        assert_eq!(canonical_search_symbol("  eur / usd  "), "EURUSD");
        assert_eq!(canonical_search_symbol("BBCA.JK"), "BBCA");
        assert_eq!(canonical_search_symbol("SOL-USDT"), "SOLUSDT");
        assert_eq!(canonical_search_symbol("GOLD/USD"), "XAUUSD");
        assert_eq!(idx_search_term("antm"), Some("ANTM.JK".into()));
        assert_eq!(idx_search_term("Antam Persero"), None);
    }

    #[test]
    fn engine_seeds_metadata_and_diagnostics() {
        let engine = MarketPlusEngine::open_in_memory().unwrap();
        let diag = engine.diagnostics_snapshot().unwrap();
        assert_eq!(diag.migration_version, 5);
        assert!(diag.instrument_count >= 6);
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        assert!(engine
            .get_bars(&bbca, Interval::D1, None, 100)
            .unwrap()
            .is_empty());
        let bad = engine.set_provider_credential("oanda_v20_api_key", "token_trade_withdraw");
        assert!(matches!(bad, Err(MarketError::Unauthorized(_))));
        assert!(engine
            .set_provider_credential("twelvedata_api_key", "td_readonly_123456")
            .is_ok());
    }

    #[test]
    fn start_crypto_stream_rejects_non_binance_and_no_runtime_without_panic() {
        let engine = MarketPlusEngine::open_in_memory().unwrap();
        let bbca = InstrumentId::new("IDX", "BBCA", AssetClass::Equity, "IDR").unwrap();
        let err = engine
            .start_crypto_stream(&bbca, Interval::M1, Arc::new(|_| {}))
            .unwrap_err();
        assert!(matches!(err, MarketError::InvalidInput(_)));
        let btc = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let runtime_err = engine
            .start_crypto_stream(&btc, Interval::M1, Arc::new(|_| {}))
            .unwrap_err();
        assert!(matches!(runtime_err, MarketError::Internal(_)));
        assert!(!engine.stop_crypto_stream(None));
    }

    #[tokio::test]
    async fn start_crypto_stream_starts_and_stops_inside_tokio_runtime() {
        let engine = MarketPlusEngine::open_in_memory().unwrap();
        let btc = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();
        let job_id = engine
            .start_crypto_stream(&btc, Interval::M1, Arc::new(|_| {}))
            .unwrap();
        assert_eq!(job_id, "crypto-kline-stream");
        assert!(engine.stop_crypto_stream(None));
    }

    #[tokio::test]
    async fn offline_ai_cites_stored_news_evidence_and_abstains_without_bars() {
        let engine = MarketPlusEngine::open_in_memory().unwrap();
        let btc = InstrumentId::new("BINANCE", "BTCUSDT", AssetClass::Crypto, "USDT").unwrap();

        let empty_exp = engine
            .explain_grounded(&btc, Interval::D1, "btc inflow", "en")
            .await
            .unwrap();
        assert!(empty_exp.abstain);

        let base_ts = 1_700_000_000_000i64;
        let bars: Vec<Bar> = (0..65)
            .map(|i| {
                let open_ts = base_ts + i * 86_400_000;
                let close_ts = open_ts + 86_399_999;
                let px = Decimal::from(30_000 + i * 50);
                Bar {
                    instrument_id: btc.clone(),
                    interval: Interval::D1,
                    open_ts,
                    close_ts,
                    open: px,
                    high: px + Decimal::from(100),
                    low: px - Decimal::from(50),
                    close: px + Decimal::from(25),
                    volume: Decimal::from(500),
                    volume_kind: market_plus_domain::VolumeKind::ExchangeVolume,
                    provider_id: "binance_public".into(),
                    revision: 1,
                    is_final: true,
                    received_ts: close_ts + 1,
                }
            })
            .collect();
        engine.store.upsert_bars(&bars).unwrap();

        let doc = market_plus_domain::NewsDocument {
            id: "news-btc-offline-1".into(),
            title: "Bitcoin spot volume inflow strengthens".into(),
            source_name: "CoinTelegraph RSS".into(),
            source_url: "https://cointelegraph.com/example".into(),
            published_ts: base_ts + 60 * 86_400_000,
            received_ts: base_ts + 60 * 86_400_000 + 10,
            content_hash: "offline-test-hash-1".into(),
            summary_text: "Institutional bitcoin inflow growth recorded.".into(),
            language: "en".into(),
            rights: "Authorized public RSS summary".into(),
            instrument_tags: vec![btc.canonical_key()],
        };
        let sent = score_document_sentiment(&doc);
        engine
            .store
            .upsert_document_and_sentiment(&doc, Some(&sent))
            .unwrap();
        engine
            .store
            .index_evidence(
                &doc.id,
                &doc.source_name,
                doc.published_ts,
                &btc.canonical_key(),
                &doc.title,
                &doc.summary_text,
            )
            .unwrap();

        let listed = engine.list_news_sentiment(Some(&btc), 10).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].document.id, "news-btc-offline-1");

        let now = chrono::Utc::now().timestamp_millis();
        let fts_hits = engine
            .store
            .search_evidence("bitcoin inflow", Some(&btc.canonical_key()), now, 5)
            .unwrap();
        assert!(fts_hits
            .iter()
            .any(|item| item.evidence_id == "news-btc-offline-1"));

        let sig = engine
            .evaluate_signal(
                &btc,
                Interval::D1,
                &StrategySpec::default(),
                None,
                7 * 86_400_000,
            )
            .unwrap();
        let fallback = market_plus_retrieval::deterministic_grounded_fallback(
            "2026-12-06T00:00:00Z",
            &sig,
            &fts_hits,
        );
        assert!(fallback
            .evidence_ids
            .iter()
            .any(|id| id == "news-btc-offline-1"));

        // Guaranteed offline client abstains honestly and keeps deterministic indicators authoritative
        let offline_client = OllamaClient::new("http://127.0.0.1:1", "gemma4:e2b");
        let exp = offline_client
            .explain_grounded("2026-12-06T00:00:00Z", &sig, &fts_hits, "en")
            .await
            .unwrap();
        assert!(exp.abstain);
        assert!(exp.missing_data.iter().any(|m| m == "local_ai_model"));
        assert!(exp.thesis.contains("unavailable"));
    }
}
