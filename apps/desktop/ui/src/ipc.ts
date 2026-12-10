import { invoke } from '@tauri-apps/api/core';

export interface InstrumentId {
  venue: string;
  symbol: string;
  asset_class: 'equity' | 'crypto' | 'fx' | 'index';
  quote_currency: string;
}

export interface Instrument {
  id: InstrumentId;
  name: string;
  tick_size: string;
  lot_size: string;
  timezone: string;
  sector: string | null;
  active: boolean;
}

export interface Bar {
  instrument_id: InstrumentId;
  interval: string;
  open_ts: number;
  close_ts: number;
  open: string;
  high: string;
  low: string;
  close: string;
  volume: string;
  volume_kind: 'exchange_volume' | 'tick_volume' | 'unavailable';
  provider_id: string;
  revision: number;
  is_final: boolean;
  received_ts: number;
}

export interface LiveQuote {
  instrument_id: InstrumentId;
  price: number;
  change_pct: number | null;
  bid: number | null;
  ask: number | null;
  volume_24h: number | null;
  provider_id: string;
  market_state: string;
  as_of_ts: number;
  retrieved_ts: number;
}

export interface DrawingAnchor {
  ts: number;
  price: string;
}

export interface Drawing {
  id: string;
  instrument_id: InstrumentId;
  interval: string;
  workspace_id: string;
  drawing_type: string;
  anchors: DrawingAnchor[];
  style_json: Record<string, unknown>;
  note: string | null;
  locked: boolean;
  hidden: boolean;
  z_order: number;
  revision: number;
  updated_ts: number;
}

export interface ProviderStatus {
  id: string;
  name: string;
  entitlement: string;
  configured: boolean;
  healthy: boolean;
  delay_label: string;
  terms_url: string;
  last_sync_ts: number | null;
  last_latency_ms: number | null;
  last_error: string | null;
}

export interface SignalEvidence {
  evidence_id: string;
  source: string;
  available_ts: number;
  contribution: number;
  explanation: string;
}

export interface Signal {
  id: string;
  instrument_id: InstrumentId;
  strategy_version: string;
  as_of: number;
  horizon: string;
  direction: 'buy' | 'sell' | 'hold' | 'abstain';
  score: number;
  confidence_type: string;
  confidence_value: number;
  invalidation_price: string | null;
  freshness: string;
  reason: string;
  inputs_hash: string;
  evidence: SignalEvidence[];
}

export interface GroundedExplanation {
  as_of: string;
  thesis: string;
  evidence_ids: string[];
  risks: string[];
  conflicting_evidence: string[];
  missing_data: string[];
  abstain: boolean;
}

export interface DetectedPattern {
  name: string;
  bias: 'bullish' | 'bearish' | 'neutral';
  detected_at_index: number;
  confirmed_ts: number;
  invalidation_price: number;
  tolerance_pct: number;
  rule_explanation: string;
  causal: boolean;
  category?: string;
  pattern_id?: string;
  confidence?: number;
  marker_index?: number | null;
  signal_marker?: 'BUY' | 'SELL' | string | null;
  target_price?: number | null;
  prz_low?: number | null;
  prz_high?: number | null;
  channel_points?: Array<[number, number]>;
}

export interface FibonacciLevels {
  swing_high: number;
  swing_low: number;
  is_uptrend: boolean;
  level_0: number;
  level_236: number;
  level_382: number;
  level_500: number;
  level_618: number;
  level_786: number;
  level_1000: number;
}

export interface SupportResistanceCluster {
  level: number;
  touches: number;
  kind: string;
  confirmed_ts: number;
}

export interface ScreenerRow {
  instrument_id: InstrumentId;
  last_close: number;
  change_pct: number;
  rsi14: number | null;
  sma20: number | null;
  sma50: number | null;
  bullish_alignment: boolean;
  latest_pattern: string | null;
  provider_id?: string | null;
  as_of_ts?: number | null;
  relative_volume?: number | null;
  change_comparable?: boolean | null;
}

export interface BacktestMetrics {
  total_return_pct: number;
  cagr_pct: number;
  annual_vol_pct: number;
  sharpe: number;
  sortino: number;
  max_drawdown_pct: number;
  win_rate_pct: number;
  profit_factor: number;
  expectancy: number;
  exposure_pct: number;
  turnover: number;
  trade_count: number;
  benchmark_buy_hold_pct: number;
  sharpe_ci95_low: number;
  sharpe_ci95_high: number;
}

export interface BacktestReport {
  simulated: boolean;
  strategy_id: string;
  strategy_version: string;
  dataset_hash: string;
  seed: number;
  in_sample: BacktestMetrics;
  out_of_sample: BacktestMetrics;
  equity_curve: Array<{ ts: number; equity: number; drawdown_pct: number }>;
  trades: Array<{ side: string; bar_index: number; timestamp: number; qty: number; price: number; fees: number; pnl: number | null }>;
  assumptions: string;
  markdown_report: string;
}

export interface RecommendationEntry {
  id: string;
  signal_id: string;
  instrument_id: InstrumentId;
  interval: string;
  provider_id: string;
  venue: string;
  rule_version: string;
  direction: string;
  score: number;
  entry_low: number;
  entry_high: number;
  stop_loss: number;
  tp1: number;
  tp2: number;
  horizon: string;
  issued_as_of_ts: number;
  retrieved_ts: number;
  freshness_state: string;
  rationale: string;
}

export interface RecommendationEval {
  rec_id: string;
  status: 'open' | 'tp1_hit' | 'tp2_hit' | 'stop_hit' | 'expired' | 'no_trade' | string;
  same_candle_ambiguous: boolean;
  realized_r: number | null;
  evaluated_price: number | null;
  evaluated_bar_ts: number | null;
  evaluated_at_ts: number;
  rule_note: string;
}

export interface RecommendationWithEval {
  entry: RecommendationEntry;
  eval: RecommendationEval | null;
}

export interface JournalTrackRecord {
  total_logged: number;
  evaluated_count: number;
  open_count: number;
  wins: number;
  losses: number;
  expired_count: number;
  no_trade_count: number;
  hit_rate_pct: number | null;
  expectancy_r: number | null;
}

export interface ManualPosition {
  id: string;
  instrument_id: InstrumentId;
  side: string;
  entry_price: number;
  qty: number;
  entry_ts: number;
  exit_price: number | null;
  exit_ts: number | null;
  notes: string;
  status: string;
}

export interface IdxSessionStatus {
  wib_date: string;
  wib_time: string;
  timezone: string;
  is_trading_day: boolean;
  session_state: string;
  holiday_name: string | null;
}

export type IdxMarketStatus = IdxSessionStatus;

export interface OllamaHealth {
  reachable: boolean;
  endpoint: string;
  configured_model: string;
  available_models: string[];
  model_ready: boolean;
  guidance: string;
}

export interface BrokerFlowSummary {
  window_sessions: number;
  total_traded_value: number;
  foreign_net_value: number;
  domestic_net_value: number;
  top_buyers: Array<{ broker_code: string; investor_type: string; buy_value: number; sell_value: number; net_value: number; avg_buy_price: number | null }>;
  top_sellers: Array<{ broker_code: string; investor_type: string; buy_value: number; sell_value: number; net_value: number; avg_buy_price: number | null }>;
  hhi_concentration: number;
  accumulation_proxy: number;
  skew_top3: number;
  skew_top5: number;
  foreign_flow_norm: number;
  bandarmology_score: number;
  phase_label: string;
  disclaimer: string;
}

export interface FundamentalSnapshot {
  ratios: {
    filing_id: string;
    period_end: string;
    currency: string;
    pe_ratio: number | null;
    pe_note: string | null;
    pb_ratio: number | null;
    roe_pct: number | null;
    roa_pct: number | null;
    net_margin_pct: number | null;
    cash_flow_quality: number | null;
    nim_pct: number | null;
    npl_pct: number | null;
    car_pct: number | null;
    ldr_pct: number | null;
    casa_pct: number | null;
    balance_sheet_reconciled: boolean;
  };
  rating: {
    rating: string;
    composite_score: number;
    drivers: string[];
    rating_changed: boolean;
  };
  source_url: string;
  content_hash: string;
}

export interface AlertRule {
  id: string;
  instrument_id: InstrumentId;
  condition_type: string;
  threshold: number;
  active: boolean;
  last_triggered_ts: number | null;
  created_ts: number;
}

export interface AlertTriggerEvent {
  rule_id: string;
  instrument_key: string;
  condition_type: string;
  threshold: number;
  observed_value: number;
  message: string;
  triggered_ts: number;
}

export interface DcfValuation {
  enterprise_value: number;
  equity_value: number;
  intrinsic_per_share: number;
  currency: string;
  sensitivity_grid: Array<{ discount_rate: number; terminal_growth: number; intrinsic_per_share: number | null }>;
}

export interface OrderBookBundle {
  snapshot: {
    sequence: number;
    bids: Array<{ price: string; quantity: string }>;
    asks: Array<{ price: string; quantity: string }>;
  };
  metrics: {
    spread_bps: number;
    bid_depth_total: number;
    ask_depth_total: number;
    imbalance: number;
    best_bid: number;
    best_ask: number;
  } | null;
}

export interface FearGreedPoint {
  value: number;
  classification: string;
  timestamp_sec: number;
}

export interface NewsDocument {
  id: string;
  title: string;
  source_name: string;
  source_url: string;
  published_ts: number;
  received_ts: number;
  content_hash: string;
  summary_text: string;
  language: string;
  rights: string;
  instrument_tags: string[];
}

export interface SentimentRecord {
  document_id: string;
  model_version: string;
  score: number;
  uncertainty: number;
  language: string;
  evidence_spans: string[];
}

export interface StoredNewsSentiment {
  document: NewsDocument;
  sentiment: SentimentRecord | null;
}

export interface CalibrationBin {
  bin_lower: number;
  bin_upper: number;
  count: number;
  mean_pred: number;
  empirical_rate: number;
}

export interface ModelCard {
  model_name: string;
  version: string;
  license: string;
  features: string[];
  target_definition: string;
  train_samples: number;
  embargo_bars: number;
  test_samples: number;
  model_brier_score: number;
  naive_baseline_brier_score: number;
  model_accuracy: number;
  naive_baseline_accuracy: number;
  psi_drift: number;
  calibration_bins: CalibrationBin[];
  dataset_sha256: string;
  weights: number[];
  bias: number;
  prediction_horizon_bars?: number | null;
  model_log_loss?: number | null;
  naive_baseline_log_loss?: number | null;
  model_balanced_accuracy?: number | null;
  naive_baseline_balanced_accuracy?: number | null;
}

export interface DiagnosticsSnapshot {
  migration_version: number;
  instrument_count: number;
  bus_deduped_events: number;
  providers: ProviderStatus[];
  ollama_endpoint: string;
  ollama_model: string;
}

export function canonicalKey(id: InstrumentId): string {
  return `${id.venue}:${id.symbol}:${id.asset_class}:${id.quote_currency}`;
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    throw new Error('Open the Market Plus desktop app to run this action.');
  }
  return invoke<T>(cmd, args);
}

export const api = {
  listInstruments: (assetClass?: string) => call<Instrument[]>('list_instruments', { assetClass }),
  searchInstruments: (query: string, assetClass?: string) =>
    call<Instrument[]>('search_instruments', { query, assetClass }),
  ensureInstrument: (instrument: Instrument) =>
    call<Instrument>('ensure_instrument', { instrument }),
  getBars: (instrumentKey: string, interval: string, limit = 500) =>
    call<Bar[]>('get_bars', { instrumentKey, interval, limit }),
  refreshBars: (instrumentKey: string, interval: string, limit = 200) =>
    call<Bar[]>('refresh_bars', { instrumentKey, interval, limit }),
  refreshBarsRange: (instrumentKey: string, interval: string, rangeCode?: string, limit = 200) =>
    call<Bar[]>('refresh_bars_range', { instrumentKey, interval, rangeCode, limit }),
  fetchLiveQuote: (instrumentKey: string) =>
    call<LiveQuote>('fetch_live_quote', { instrumentKey }),
  fetchBatchQuotes: (instrumentKeys: string[]) =>
    call<LiveQuote[]>('fetch_batch_quotes', { instrumentKeys }),
  calculateIndicators: (instrumentKey: string, interval: string) =>
    call<Record<string, Array<number | null>>>('calculate_indicators', { instrumentKey, interval }),
  evalCustomIndicator: (instrumentKey: string, interval: string, expr: string) =>
    call<Array<number | null>>('eval_custom_indicator', { instrumentKey, interval, expr }),
  detectPatterns: (instrumentKey: string, interval: string) =>
    call<[DetectedPattern[], SupportResistanceCluster[]]>('detect_patterns', { instrumentKey, interval }),
  fibonacciLevels: (instrumentKey: string, interval: string, lookback = 120) =>
    call<FibonacciLevels | null>('fibonacci_levels', { instrumentKey, interval, lookback }),
  screenInstruments: (interval: string) => call<ScreenerRow[]>('screen_instruments', { interval }),
  saveDrawing: (drawing: Drawing) => call<void>('save_drawing', { drawing }),
  listDrawings: (instrumentKey: string, interval?: string) =>
    call<Drawing[]>('list_drawings', { instrumentKey, interval }),
  deleteDrawing: (drawingId: string) => call<boolean>('delete_drawing', { drawingId }),
  importAuthorizedFile: (kind: string, instrumentKey: string, filePath: string) =>
    call<string>('import_authorized_file', { kind, instrumentKey, filePath }),
  getFundamentals: (instrumentKey: string, sharesOutstanding?: number) =>
    call<FundamentalSnapshot[]>('get_fundamentals', { instrumentKey, sharesOutstanding }),
  computeDcf: (inputs: {
    base_fcf: number;
    growth_rate: number;
    discount_rate: number;
    terminal_growth: number;
    projection_years: number;
    net_debt: number;
    shares_outstanding: number;
    currency: string;
  }) => call<DcfValuation>('compute_dcf', { inputs }),
  getBrokerFlow: (instrumentKey: string) => call<BrokerFlowSummary>('get_broker_flow', { instrumentKey }),
  getOrderBook: (instrumentKey: string) => call<OrderBookBundle>('get_order_book', { instrumentKey }),
  getFearAndGreed: () => call<FearGreedPoint[]>('get_fear_and_greed', { limit: 7 }),
  refreshNewsSentiment: (instrumentKey: string) =>
    call<StoredNewsSentiment[]>('refresh_news_sentiment', { instrumentKey }),
  listNewsSentiment: (instrumentKey?: string, limit = 20) =>
    call<StoredNewsSentiment[]>('list_news_sentiment', { instrumentKey, limit }),
  trainEvalMlBaseline: (instrumentKey: string, interval: string) =>
    call<ModelCard>('train_eval_ml_baseline', { instrumentKey, interval }),
  evaluateSignal: (instrumentKey: string, interval: string) =>
    call<Signal>('evaluate_signal', { instrumentKey, interval }),
  runBacktest: (instrumentKey: string, interval: string) =>
    call<BacktestReport>('run_backtest', { instrumentKey, interval }),
  listRecommendations: (instrumentKey?: string, limit = 50) =>
    call<RecommendationWithEval[]>('list_recommendations', { instrumentKey, limit }),
  evaluateJournal: (maxBars = 120) =>
    call<JournalTrackRecord>('evaluate_journal', { maxBars }),
  journalTrackRecord: (instrumentKey?: string) =>
    call<JournalTrackRecord>('journal_track_record', { instrumentKey }),
  addManualPosition: (instrumentKey: string, side: string, entryPrice: number, qty: number, notes: string) =>
    call<string>('add_manual_position', { instrumentKey, side, entryPrice, qty, notes }),
  closeManualPosition: (positionId: string, exitPrice: number) =>
    call<boolean>('close_manual_position', { positionId, exitPrice }),
  listManualPositions: () => call<ManualPosition[]>('list_manual_positions'),
  ollamaHealth: () => call<OllamaHealth>('ollama_health'),
  explainGrounded: (instrumentKey: string, interval: string, query: string, language: string) =>
    call<GroundedExplanation>('explain_grounded', { instrumentKey, interval, query, language }),
  exportAnalystReport: (format: string, signal: Signal, explanation: GroundedExplanation, datasetHash: string) =>
    call<string>('export_analyst_report', { format, signal, explanation, datasetHash }),
  providerStatuses: () => call<ProviderStatus[]>('provider_statuses'),
  testProviderConnection: (providerId: string) =>
    call<ProviderStatus>('test_provider_connection', { providerId }),
  setProviderCredential: (keyName: string, value: string) =>
    call<void>('set_provider_credential', { keyName, value }),
  listWatchlist: () => call<string[]>('list_watchlist'),
  upsertWatchlist: (instrumentKey: string, sortOrder = 0) =>
    call<void>('upsert_watchlist', { instrumentKey, sortOrder }),
  pruneRetention: (retainDays = 365) => call<number>('prune_retention', { retainDays }),
  idxMarketStatus: () => call<IdxMarketStatus>('idx_market_status'),
  diagnosticsSnapshot: () => call<DiagnosticsSnapshot>('diagnostics_snapshot'),
  exportEncryptedBundle: (passphrase: string) => call<unknown>('export_encrypted_bundle', { passphrase }),
  createAlertRule: (instrumentKey: string, conditionType: string, threshold: number) =>
    call<AlertRule>('create_alert_rule', { instrumentKey, conditionType, threshold }),
  listAlertRules: (instrumentKey?: string) => call<AlertRule[]>('list_alert_rules', { instrumentKey }),
  deleteAlertRule: (ruleId: string) => call<boolean>('delete_alert_rule', { ruleId }),
  evaluateAlerts: (instrumentKey: string, interval: string) =>
    call<AlertTriggerEvent[]>('evaluate_alerts', { instrumentKey, interval }),
  analyzeEquityLive: (instrumentKey: string) =>
    call<EquityResearchReport>('analyze_equity_live', { instrumentKey }),
  analyzeCryptoMicrostructureLive: (instrumentKey: string) =>
    call<CryptoMicrostructureAnalysis>('analyze_crypto_microstructure_live', { instrumentKey }),
  analyzeForexM5Live: (instrumentKey: string) =>
    call<ForexM5Report>('analyze_forex_m5_live', { instrumentKey }),
  startCryptoStream: (instrumentKey: string, interval: string) =>
    call<string>('start_crypto_stream', { instrumentKey, interval }),
  stopCryptoStream: () => call<boolean>('stop_crypto_stream'),
  evaluateDataQuality: (instrumentKey: string, interval: string) =>
    call<DataQualityReport>('evaluate_data_quality', { instrumentKey, interval }),
  runQuantBacktest: (
    instrumentKey: string,
    strategyIdOrToml: string,
    initialCapital?: number,
    enforceMarketRules?: boolean,
  ) =>
    call<QuantBacktestReport>('run_quant_backtest', {
      instrumentKey,
      strategyIdOrToml,
      initialCapital,
      enforceMarketRules,
    }),
  runQuantSweep: (instrumentKey: string, fastGrid: number[], slowGrid: number[]) =>
    call<SweepReport>('run_quant_sweep', { instrumentKey, fastGrid, slowGrid }),
  runForecast: (instrumentKey: string, horizonDays: number, persist = true) =>
    call<ForecastReport>('run_forecast', { instrumentKey, horizonDays, persist }),
  scoreMaturedForecasts: (instrumentKey?: string) =>
    call<ForecastWithEvaluation[]>('score_matured_forecasts', { instrumentKey }),
  runAiAnalysts: (instrumentKey: string, modelTag?: string) =>
    call<AnalystConsensusReport>('run_ai_analysts', { instrumentKey, modelTag }),
  saveWorkspaceLayout: (layout: WorkspaceLayoutRecord) =>
    call<void>('save_workspace_layout', { layout }),
  listWorkspaceLayouts: () => call<WorkspaceLayoutRecord[]>('list_workspace_layouts'),
  compareInstruments: (instrumentKeys: string[]) =>
    call<CompareReport>('compare_instruments', { instrumentKeys }),
  searchResearchCorpus: (query: string, instrumentKey?: string, limit = 10) =>
    call<EvidenceItem[]>('search_research_corpus', { query, instrumentKey, limit }),
  exportResearchMemoMarkdown: (instrumentKey: string, consensus?: AnalystConsensusReport | null) =>
    call<string>('export_research_memo_markdown', { instrumentKey, consensus }),
};

export interface LiveKlinePush {
  instrument_key: string;
  interval: string;
  stream_state: 'live_stream' | 'gap_recovered' | string;
  event_ts: number;
  bar: Bar;
}

export interface EquityResearchReport {
  symbol: string;
  instrument_key: string;
  as_of_date: string;
  retrieved_ts: number;
  bars_count: number;
  latest_open: number;
  latest_high: number;
  latest_low: number;
  latest_close: number;
  latest_volume: number;
  price_source: string;
  fundamentals_period_end: string;
  fundamentals_source: string;
  idx_session_status?: IdxSessionStatus | null;
  corporate_actions_count?: number;
  shares_outstanding: number | null;
  market_cap_idr: number | null;
  ratios: FundamentalSnapshot['ratios'];
  rating: FundamentalSnapshot['rating'];
  quarterly_revenue: number | null;
  quarterly_net_income: number | null;
  setup: {
    signal: string;
    confidence: number;
    entry_zone_low: number;
    entry_zone_high: number;
    stop_loss: number;
    target_1: number;
    target_2: number;
    risk_reward_1: number;
    risk_reward_2: number;
    technical: {
      last_close: number;
      sma20: number | null;
      sma30: number | null;
      sma45: number | null;
      sma50: number | null;
      sma200: number | null;
      ema20: number | null;
      rsi14: number | null;
      macd_line: number | null;
      macd_signal: number | null;
      macd_hist: number | null;
      atr14: number | null;
      adx14: number | null;
      support_levels: number[];
      resistance_levels: number[];
    };
    reasoning: string[];
    is_watch_only?: boolean;
    warnings?: string[];
  };
}

export interface CryptoMicrostructureAnalysis {
  symbol: string;
  as_of: string;
  retrieved_ts: number;
  spot_provider: string;
  spot_venue: string;
  spot_price: number;
  mark_price: number | null;
  trade_count: number;
  buy_aggressor_volume: number;
  sell_aggressor_volume: number;
  cvd_net: number | null;
  cvd_notional_usdt: number | null;
  cvd_bias: string;
  best_bid: number;
  best_ask: number;
  spread_bps: number;
  bid_depth_total: number;
  ask_depth_total: number;
  orderbook_imbalance: number;
  bid_wall_price: number | null;
  ask_wall_price: number | null;
  poc_price: number;
  vah_price: number;
  val_price: number;
  derivatives_venue: string | null;
  derivatives_contract: string | null;
  derivatives_status: string;
  open_interest: number | null;
  oi_delta_pct: number | null;
  funding_rate_pct: number | null;
  lsr_account: number | null;
  lsr_taker: number | null;
  top_lsr_size: number | null;
  long_liq_usd: number | null;
  short_liq_usd: number | null;
  wyckoff_phase: string;
  market_maker_regime: string;
  accumulation_zone: {
    low: number;
    high: number;
    midpoint: number;
    volume_share_pct: number;
    rationale: string;
  };
  distribution_zone: {
    low: number;
    high: number;
    midpoint: number;
    volume_share_pct: number;
    rationale: string;
  };
  setup: {
    direction: string;
    confidence: number;
    entry_zone_low: number;
    entry_zone_high: number;
    stop_loss: number;
    take_profit_1: number;
    take_profit_2: number;
    risk_reward_1: number;
    risk_reward_2: number;
    reasoning: string[];
    is_watch_only?: boolean;
    warnings?: string[];
  };
  disclaimer: string;
}

export interface ForexM5Report {
  instrument_key: string;
  as_of: string;
  retrieved_ts: number;
  bars_count: number;
  source: string;
  setup: {
    pair: string;
    timeframe: string;
    last_close: number;
    direction: string;
    confidence: number;
    entry_price: number;
    stop_loss: number;
    take_profit_1: number;
    take_profit_2: number;
    stop_pips: number;
    tp1_pips: number;
    tp2_pips: number;
    risk_reward_1: number;
    risk_reward_2: number;
    pip_size: number;
    volume_kind: string;
    observed_spread_pips: number | null;
    historical_test_spread_assumption_pips: number;
    ema9: number | null;
    ema20: number | null;
    ema50: number | null;
    rsi14: number | null;
    macd_line: number | null;
    macd_signal: number | null;
    macd_hist: number | null;
    atr14_pips: number | null;
    adx14: number | null;
    bb_upper: number | null;
    bb_middle: number | null;
    bb_lower: number | null;
    reasoning: string[];
    replay: {
      candles_evaluated: number;
      total_trades: number;
      wins: number;
      losses: number;
      win_rate_pct: number;
      net_pips: number;
      profit_factor: number;
      max_drawdown_pips: number;
      methodology_note: string;
    };
  };
}

export interface DataQualityReport {
  instrument_key: string;
  interval: string;
  bar_count: number;
  missing_bars: number;
  max_zero_volume_streak: number;
  split_jump_timestamps: number[];
  stale: boolean;
  age_ms: number;
  passed: boolean;
  warnings: string[];
}

export interface QuantMetrics {
  total_return_pct: number;
  cagr_pct: number;
  annual_vol_pct: number;
  sharpe: number;
  sortino: number;
  calmar: number;
  max_drawdown_pct: number;
  max_drawdown_duration_bars: number;
  turnover: number;
  exposure_pct: number;
  win_rate_pct: number;
  profit_factor: number;
  benchmark_return_pct: number;
  alpha: number;
  beta: number;
  information_ratio: number;
  trade_count: number;
  rejected_fills: number;
  annual_trading_days: number;
}

export interface ExperimentManifest {
  manifest_id: string;
  strategy_id: string;
  strategy_version: string;
  config_hash: string;
  data_hash: string;
  calendar_id: string;
  engine_version: string;
  seed: number;
  fee_bps: number;
  slippage_bps: number;
  spread_bps: number;
  sample_bars: number;
  universe: string;
}

export interface CostBreakdown {
  gross_pnl: number;
  total_fees: number;
  total_slippage: number;
  total_spread_cost: number;
  net_pnl: number;
  expectancy: number;
  ledger_reconciled: boolean;
  ledger_diff: number;
}

export interface EvidenceItem {
  id: string;
  source: string;
  available_ts: number;
  title: string;
  excerpt: string;
  score: number;
}

export interface QuantBacktestReport {
  simulated: boolean;
  strategy_id: string;
  strategy_name: string;
  instrument_key: string;
  profile_id: string;
  config_hash: string;
  data_hash: string;
  engine_version: string;
  metrics: QuantMetrics;
  rejected_reasons: string[];
  disclaimer: string;
  manifest?: ExperimentManifest | null;
  cost_breakdown?: CostBreakdown | null;
}

export interface SweepTrialPoint {
  fast_period: number;
  slow_period: number;
  total_return_pct: number;
  sharpe: number;
  max_drawdown_pct: number;
  trade_count: number;
}

export interface SweepReport {
  sweep_id: string;
  instrument_key: string;
  strategy_id: string;
  trial_count: number;
  best_fast: number;
  best_slow: number;
  best_sharpe: number;
  deflated_sharpe: number;
  deflated_sharpe_warning: string;
  trials: SweepTrialPoint[];
}

export interface ForecastReport {
  instrument_key: string;
  horizon_days: number;
  as_of_ts: number;
  maturity_ts: number;
  spot_price: number;
  q10_ret: number;
  q50_ret: number;
  q90_ret: number;
  q10_price: number;
  q50_price: number;
  q90_price: number;
  model_name: string;
  promoted: boolean;
  status_label: string;
  folds_evaluated: number;
  pinball_loss_oos: number;
  baseline_m0_pinball: number;
  baseline_m1_pinball: number;
  mase: number;
  coverage_80_oos: number;
  ci90_improvement_low: number;
  ci90_improvement_high: number;
  pit_bins: number[];
  disclaimer: string;
  calendar_id?: string;
  mae?: number;
  rmse?: number;
  directional_accuracy?: number;
  sample_count?: number;
  regime_label?: string;
}

export interface ForecastLedgerEntry {
  id: string;
  instrument_key: string;
  horizon_days: number;
  model_name: string;
  promoted: boolean;
  status_label: string;
  as_of_ts: number;
  maturity_ts: number;
  spot_price: number;
  q10_ret: number;
  q50_ret: number;
  q90_ret: number;
  q10_price: number;
  q50_price: number;
  q90_price: number;
  pinball_loss_oos: number;
  coverage_80_oos: number;
  created_at_ts: number;
}

export interface ForecastEvaluationRecord {
  forecast_id: string;
  realized_price: number;
  realized_log_ret: number;
  in_80_band: boolean;
  pinball_q10: number;
  pinball_q50: number;
  pinball_q90: number;
  scored_at_ts: number;
}

export interface ForecastWithEvaluation {
  forecast: ForecastLedgerEntry;
  evaluation: ForecastEvaluationRecord | null;
}

export interface RoleBrief {
  role: string;
  summary: string;
  cited_fact_ids: string[];
  status: string;
  warnings: string[];
}

export interface AnalystConsensusReport {
  instrument_key: string;
  as_of_iso: string;
  model_used: string;
  offline_fallback: boolean;
  roles: RoleBrief[];
  synthesis: string;
  cited_fact_ids: string[];
  disclaimer: string;
}

export interface WorkspaceLayoutRecord {
  layout_id: string;
  name: string;
  tiles_json: string;
  updated_at_ts: number;
}

export interface CompareReport {
  instruments: Array<{
    instrument_key: string;
    bar_count: number;
    total_return_pct: number;
    annualized_vol_pct: number;
    series: Array<{ ts: number; return_pct: number }>;
  }>;
  correlations: Array<[string, string, number]>;
}
