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

export interface PaperPortfolioSnapshot {
  simulated: boolean;
  account_id: string;
  currency: string;
  cash: string;
  equity: string;
  realized_pnl: string;
  gross_exposure: string;
  kill_switch_active: boolean;
  positions: Array<{ instrument_id: InstrumentId; qty: string; avg_cost: string }>;
}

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
    throw new Error(`Tauri IPC unavailable in standalone browser preview for '${cmd}'. Launch Market Plus desktop app.`);
  }
  return invoke<T>(cmd, args);
}

export const api = {
  listInstruments: (assetClass?: string) => call<Instrument[]>('list_instruments', { assetClass }),
  getBars: (instrumentKey: string, interval: string, limit = 500) =>
    call<Bar[]>('get_bars', { instrumentKey, interval, limit }),
  refreshBars: (instrumentKey: string, interval: string, limit = 200) =>
    call<Bar[]>('refresh_bars', { instrumentKey, interval, limit }),
  calculateIndicators: (instrumentKey: string, interval: string) =>
    call<Record<string, Array<number | null>>>('calculate_indicators', { instrumentKey, interval }),
  evalCustomIndicator: (instrumentKey: string, interval: string, expr: string) =>
    call<Array<number | null>>('eval_custom_indicator', { instrumentKey, interval, expr }),
  detectPatterns: (instrumentKey: string, interval: string) =>
    call<[DetectedPattern[], SupportResistanceCluster[]]>('detect_patterns', { instrumentKey, interval }),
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
  evaluateSignal: (instrumentKey: string, interval: string) =>
    call<Signal>('evaluate_signal', { instrumentKey, interval }),
  runBacktest: (instrumentKey: string, interval: string) =>
    call<BacktestReport>('run_backtest', { instrumentKey, interval }),
  paperSubmit: (idempotencyKey: string, instrumentKey: string, side: string, qty: string, price: string) =>
    call<{ id: string; status: string; rejection_reason: string | null }>('paper_submit', {
      idempotencyKey,
      instrumentKey,
      side,
      qty,
      price,
    }),
  paperPortfolio: () => call<PaperPortfolioSnapshot>('paper_portfolio'),
  paperKillSwitch: (active: boolean) => call<boolean>('paper_kill_switch', { active }),
  ollamaHealth: () => call<OllamaHealth>('ollama_health'),
  explainGrounded: (instrumentKey: string, interval: string, query: string, language: string) =>
    call<GroundedExplanation>('explain_grounded', { instrumentKey, interval, query, language }),
  exportAnalystReport: (format: string, signal: Signal, explanation: GroundedExplanation, datasetHash: string) =>
    call<string>('export_analyst_report', { format, signal, explanation, datasetHash }),
  providerStatuses: () => call<ProviderStatus[]>('provider_statuses'),
  setProviderCredential: (keyName: string, value: string) =>
    call<void>('set_provider_credential', { keyName, value }),
  diagnosticsSnapshot: () => call<DiagnosticsSnapshot>('diagnostics_snapshot'),
  exportEncryptedBundle: (passphrase: string) => call<unknown>('export_encrypted_bundle', { passphrase }),
  createAlertRule: (instrumentKey: string, conditionType: string, threshold: number) =>
    call<AlertRule>('create_alert_rule', { instrumentKey, conditionType, threshold }),
  listAlertRules: (instrumentKey?: string) => call<AlertRule[]>('list_alert_rules', { instrumentKey }),
  deleteAlertRule: (ruleId: string) => call<boolean>('delete_alert_rule', { ruleId }),
  evaluateAlerts: (instrumentKey: string, interval: string) =>
    call<AlertTriggerEvent[]>('evaluate_alerts', { instrumentKey, interval }),
};
