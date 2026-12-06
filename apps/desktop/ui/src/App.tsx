import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { ChartWorkspace } from './components/ChartWorkspace';
import { Locale, STRINGS } from './i18n';
import {
  AlertRule,
  AlertTriggerEvent,
  api,
  BacktestReport,
  Bar,
  BrokerFlowSummary,
  canonicalKey,
  CryptoMicrostructureAnalysis,
  DcfValuation,
  DetectedPattern,
  DiagnosticsSnapshot,
  EquityResearchReport,
  FearGreedPoint,
  ForexM5Report,
  FundamentalSnapshot,
  GroundedExplanation,
  Instrument,
  isTauriRuntime,
  OllamaHealth,
  OrderBookBundle,
  PaperPortfolioSnapshot,
  ProviderStatus,
  ScreenerRow,
  Signal,
  SupportResistanceCluster,
} from './ipc';

type NavTab =
  | 'markets'
  | 'chart'
  | 'screener'
  | 'fundamentals'
  | 'flow'
  | 'cryptofx'
  | 'sentiment'
  | 'backtest'
  | 'paper'
  | 'ai'
  | 'settings';

function NavIcon({ id }: { id: NavTab }) {
  const common = {
    width: 16,
    height: 16,
    viewBox: '0 0 16 16',
    fill: 'none',
    stroke: 'currentColor',
    strokeWidth: 1.5,
    strokeLinecap: 'round' as const,
    strokeLinejoin: 'round' as const,
    'aria-hidden': true as const,
  };
  switch (id) {
    case 'markets':
      return <svg {...common}><rect x="2" y="3" width="12" height="10" rx="1.5" /><path d="M5 9.5L7.5 7l2 1.8L12 5.5" /></svg>;
    case 'chart':
      return <svg {...common}><path d="M4 3v10M4 6h2v4H4zM10 2v12M10 5h2v5h-2z" /></svg>;
    case 'screener':
      return <svg {...common}><path d="M2 4h12M4 8h8M6 12h4" /></svg>;
    case 'fundamentals':
      return <svg {...common}><path d="M3 13V6M8 13V3M13 13V8" /></svg>;
    case 'flow':
      return <svg {...common}><path d="M2.5 5.5h8.5L9 3.5M13.5 10.5H5l2 2" /></svg>;
    case 'cryptofx':
      return <svg {...common}><circle cx="6.5" cy="8" r="4" /><circle cx="10.5" cy="8" r="3.5" /></svg>;
    case 'sentiment':
      return <svg {...common}><circle cx="8" cy="8" r="5.5" /><path d="M6 9.5c.6.8 1.3 1.1 2 1.1s1.4-.3 2-1.1" /></svg>;
    case 'backtest':
      return <svg {...common}><path d="M3 8a5 5 0 1 1 1.5 3.6M3 4v4h4" /></svg>;
    case 'paper':
      return <svg {...common}><rect x="2.5" y="4" width="11" height="8.5" rx="1.5" /><path d="M2.5 7h11" /></svg>;
    case 'ai':
      return <svg {...common}><path d="M3 4.5h10v6.5H7l-3 2v-2H3z" /></svg>;
    case 'settings':
      return <svg {...common}><circle cx="8" cy="8" r="2.2" /><path d="M8 2.5v1.3M8 12.2v1.3M2.5 8h1.3M12.2 8h1.3" /></svg>;
  }
}

export function App() {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [locale, setLocale] = useState<Locale>('en');
  const [tab, setTab] = useState<NavTab>('markets');
  const [compact, setCompact] = useState(false);
  const [search, setSearch] = useState('');
  const [interval, setInterval] = useState('1d');
  const [showShortcuts, setShowShortcuts] = useState(false);

  const [instruments, setInstruments] = useState<Instrument[]>([]);
  const [selectedKey, setSelectedKey] = useState<string>('BINANCE:BTCUSDT:crypto:USDT');
  const [bars, setBars] = useState<Bar[]>([]);
  const [indicators, setIndicators] = useState<Record<string, Array<number | null>>>({});
  const [patterns, setPatterns] = useState<DetectedPattern[]>([]);
  const [clusters, setClusters] = useState<SupportResistanceCluster[]>([]);
  const [screenerRows, setScreenerRows] = useState<ScreenerRow[]>([]);
  const [signal, setSignal] = useState<Signal | null>(null);
  const [explanation, setExplanation] = useState<GroundedExplanation | null>(null);
  const [ollamaHealth, setOllamaHealth] = useState<OllamaHealth | null>(null);
  const [providers, setProviders] = useState<ProviderStatus[]>([]);
  const [diagnostics, setDiagnostics] = useState<DiagnosticsSnapshot | null>(null);
  const [fundamentals, setFundamentals] = useState<FundamentalSnapshot[]>([]);
  const [dcf, setDcf] = useState<DcfValuation | null>(null);
  const [brokerFlow, setBrokerFlow] = useState<BrokerFlowSummary | null>(null);
  const [orderBook, setOrderBook] = useState<OrderBookBundle | null>(null);
  const [fng, setFng] = useState<FearGreedPoint[]>([]);
  const [backtest, setBacktest] = useState<BacktestReport | null>(null);
  const [portfolio, setPortfolio] = useState<PaperPortfolioSnapshot | null>(null);
  const [equityReport, setEquityReport] = useState<EquityResearchReport | null>(null);
  const [cryptoFlow, setCryptoFlow] = useState<CryptoMicrostructureAnalysis | null>(null);
  const [forexM5, setForexM5] = useState<ForexM5Report | null>(null);
  const [liveBusy, setLiveBusy] = useState(false);

  const [loading, setLoading] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  // Inputs
  const [importKind, setImportKind] = useState('ohlcv_csv');
  const [importPath, setImportPath] = useState('');
  const [vaultKeyName, setVaultKeyName] = useState('idx_licensed_api_key');
  const [vaultKeyVal, setVaultKeyVal] = useState('');
  const [orderSide, setOrderSide] = useState<'buy' | 'sell'>('buy');
  const [orderQty, setOrderQty] = useState('100');
  const [orderPrice, setOrderPrice] = useState('10000');
  const [aiQuery, setAiQuery] = useState('trend margin accumulation');
  const [bundlePass, setBundlePass] = useState('');
  const [exportedBundleJson, setExportedBundleJson] = useState('');
  const [dcfBaseFcf, setDcfBaseFcf] = useState('50000000000000');
  const [dcfGrowth, setDcfGrowth] = useState('0.08');
  const [dcfWacc, setDcfWacc] = useState('0.105');
  const [alertRules, setAlertRules] = useState<AlertRule[]>([]);
  const [alertTriggers, setAlertTriggers] = useState<AlertTriggerEvent[]>([]);
  const [alertCond, setAlertCond] = useState('price_above');
  const [alertThreshold, setAlertThreshold] = useState('10000');

  const t = STRINGS[locale];

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === '?' && document.activeElement?.tagName !== 'INPUT') {
        setShowShortcuts((v) => !v);
      } else if (e.key === '/' && document.activeElement?.tagName !== 'INPUT') {
        e.preventDefault();
        document.getElementById('mp-symbol-search')?.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const selectedInstrument = useMemo(() => {
    return (
      instruments.find((i) => canonicalKey(i.id) === selectedKey) ?? {
        id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto' as const, quote_currency: 'USDT' },
        name: 'Bitcoin / Tether USD',
        tick_size: '0.01',
        lot_size: '0.00001',
        timezone: 'UTC',
        sector: 'Layer-1 Crypto',
        active: true,
      }
    );
  }, [instruments, selectedKey]);

  const loadWorkspace = useCallback(async () => {
    if (!isTauriRuntime()) {
      return;
    }
    try {
      setErrorMsg(null);
      const [insts, provs, diag, ol, port] = await Promise.all([
        api.listInstruments(),
        api.providerStatuses(),
        api.diagnosticsSnapshot(),
        api.ollamaHealth(),
        api.paperPortfolio(),
      ]);
      setInstruments(insts);
      setProviders(provs);
      setDiagnostics(diag);
      setOllamaHealth(ol);
      setPortfolio(port);
    } catch (err) {
      setErrorMsg(String(err));
    }
  }, []);

  useEffect(() => {
    loadWorkspace();
  }, [loadWorkspace]);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setStatusMsg(t.browserPreviewNotice);
    }
  }, [t.browserPreviewNotice]);

  const loadSymbolData = useCallback(async () => {
    if (!isTauriRuntime()) return;
    setLoading(true);
    setErrorMsg(null);
    try {
      const b = await api.getBars(selectedKey, interval, 500);
      setBars(b);
      if (b.length > 0) {
        const [ind, patRes, sig] = await Promise.all([
          api.calculateIndicators(selectedKey, interval),
          api.detectPatterns(selectedKey, interval),
          api.evaluateSignal(selectedKey, interval).catch(() => null),
        ]);
        setIndicators(ind);
        setPatterns(patRes[0]);
        setClusters(patRes[1]);
        setSignal(sig);
      } else {
        setIndicators({});
        setPatterns([]);
        setClusters([]);
        setSignal(null);
      }
      if (selectedInstrument.id.asset_class === 'equity') {
        const [funds, fl] = await Promise.all([
          api.getFundamentals(selectedKey, 123_275_000_000).catch(() => []),
          api.getBrokerFlow(selectedKey).catch(() => null),
        ]);
        setFundamentals(funds);
        setBrokerFlow(fl);
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setLoading(false);
    }
  }, [selectedKey, interval, selectedInstrument.id.asset_class]);

  useEffect(() => {
    loadSymbolData();
  }, [loadSymbolData]);

  const handleRefreshFeed = async () => {
    setLoading(true);
    setErrorMsg(null);
    try {
      const fetched = await api.refreshBars(selectedKey, interval, 200);
      setBars(fetched);
      setStatusMsg(`Fetched ${fetched.length} authorized bars for ${selectedInstrument.id.symbol}.`);
      await loadSymbolData();
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleImportFile = async () => {
    if (!importPath.trim()) {
      setErrorMsg('Enter full local path to an authorized .csv or .json file.');
      return;
    }
    try {
      const msg = await api.importAuthorizedFile(importKind, selectedKey, importPath.trim());
      setStatusMsg(msg);
      await loadSymbolData();
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleRunScreener = async () => {
    try {
      setScreenerRows(await api.screenInstruments(interval));
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleRunBacktest = async () => {
    setErrorMsg(null);
    try {
      const rep = await api.runBacktest(selectedKey, interval);
      setBacktest(rep);
      setStatusMsg(`Walk-forward backtest completed (${rep.trades.length} simulated trades).`);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleSubmitPaperOrder = async (e: React.FormEvent) => {
    e.preventDefault();
    setErrorMsg(null);
    try {
      const ord = await api.paperSubmit(
        `web-${Date.now()}`,
        selectedKey,
        orderSide,
        orderQty,
        orderPrice
      );
      setStatusMsg(
        ord.status === 'rejected'
          ? `Simulated order rejected: ${ord.rejection_reason}`
          : `Simulated order ${ord.id} filled.`
      );
      setPortfolio(await api.paperPortfolio());
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleExplainAi = async () => {
    setLoading(true);
    setErrorMsg(null);
    try {
      const exp = await api.explainGrounded(selectedKey, interval, aiQuery, locale);
      setExplanation(exp);
      setStatusMsg(exp.abstain ? 'Not enough supporting evidence to generate a full note yet.' : 'Signal explanation updated.');
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setLoading(false);
    }
  };

  const handleExportMdReport = async () => {
    if (!signal || !explanation) {
      setErrorMsg('Load price history and run Explain Signal before exporting a report.');
      return;
    }
    try {
      const md = await api.exportAnalystReport('md', signal, explanation, signal.inputs_hash);
      const blob = new Blob([md], { type: 'text/markdown' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `${selectedInstrument.id.symbol}-report.md`;
      a.click();
      setStatusMsg('Exported analyst report.');
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const filteredInstruments = useMemo(() => {
    const q = search.trim().toLowerCase();
    if (!q) return instruments;
    return instruments.filter(
      (i) => i.id.symbol.toLowerCase().includes(q) || i.name.toLowerCase().includes(q)
    );
  }, [instruments, search]);

  const navItems: Array<{ id: NavTab; label: string }> = [
    { id: 'markets', label: t.navMarkets },
    { id: 'chart', label: t.navChart },
    { id: 'screener', label: t.navScreener },
    { id: 'fundamentals', label: t.navFundamentals },
    { id: 'flow', label: t.navFlow },
    { id: 'cryptofx', label: t.navCryptoFx },
    { id: 'sentiment', label: t.navSentiment },
    { id: 'backtest', label: t.navBacktest },
    { id: 'paper', label: t.navPaper },
    { id: 'ai', label: t.navAi },
    { id: 'settings', label: t.navSettings },
  ];

  const lastBar = bars[bars.length - 1];

  const liveInspector = useMemo(() => {
    const activeSym = selectedInstrument.id.symbol.toUpperCase();
    if (forexM5 && (forexM5.instrument_key === selectedKey || activeSym === 'USDJPY')) {
      const dir = forexM5.setup.direction;
      const badgeClass = dir === 'Long' ? 'mp-badge-up' : dir === 'Short' ? 'mp-badge-down' : 'mp-badge-amber';
      return {
        badgeClass,
        label: `${forexM5.setup.pair} ${dir.toUpperCase()} (${(forexM5.setup.confidence * 100).toFixed(0)}%) · M5`,
        summary: `M5 close ${forexM5.setup.last_close.toFixed(3)} across ${forexM5.bars_count} bars with ${forexM5.setup.estimated_spread_pips.toFixed(1)} pip spread.`,
        entry: forexM5.setup.entry_price.toFixed(3),
        invalidation: `${forexM5.setup.stop_loss.toFixed(3)} (${forexM5.setup.stop_pips.toFixed(1)}p)`,
        targets: `${forexM5.setup.take_profit_1.toFixed(3)} / ${forexM5.setup.take_profit_2.toFixed(3)}`,
        drivers: forexM5.setup.reasoning.slice(0, 3),
      };
    }
    if (cryptoFlow && cryptoFlow.symbol.toUpperCase() === activeSym) {
      const dir = cryptoFlow.setup.direction;
      const badgeClass = dir.includes('Long') ? 'mp-badge-up' : dir.includes('Short') ? 'mp-badge-down' : 'mp-badge-amber';
      return {
        badgeClass,
        label: `${cryptoFlow.symbol} ${dir.toUpperCase()} (${(cryptoFlow.setup.confidence * 100).toFixed(0)}%) · Flow`,
        summary: `${cryptoFlow.wyckoff_phase} · Spot CVD ${cryptoFlow.cvd_bias} (${cryptoFlow.trade_count} trades).`,
        entry: `${cryptoFlow.setup.entry_zone_low.toFixed(2)} – ${cryptoFlow.setup.entry_zone_high.toFixed(2)}`,
        invalidation: `${cryptoFlow.setup.stop_loss.toFixed(2)} USDT`,
        targets: `${cryptoFlow.setup.take_profit_1.toFixed(2)} / ${cryptoFlow.setup.take_profit_2.toFixed(2)}`,
        drivers: cryptoFlow.setup.reasoning.slice(0, 3),
      };
    }
    if (equityReport && (equityReport.instrument_key === selectedKey || equityReport.symbol.toUpperCase() === activeSym)) {
      const sig = equityReport.setup.signal;
      const badgeClass = sig === 'Buy' ? 'mp-badge-up' : sig === 'Sell' ? 'mp-badge-down' : 'mp-badge-amber';
      return {
        badgeClass,
        label: `${equityReport.symbol} ${sig.toUpperCase()} (${(equityReport.setup.confidence * 100).toFixed(0)}%) · IDX`,
        summary: `Closes at ${equityReport.latest_close.toLocaleString()} IDR (${equityReport.as_of_date}). Fundamentals rated ${equityReport.rating.rating} (${equityReport.rating.composite_score.toFixed(0)}/100).`,
        entry: `${equityReport.setup.entry_zone_low.toLocaleString()} – ${equityReport.setup.entry_zone_high.toLocaleString()}`,
        invalidation: `${equityReport.setup.stop_loss.toLocaleString()} IDR`,
        targets: `${equityReport.setup.target_1.toLocaleString()} / ${equityReport.setup.target_2.toLocaleString()}`,
        drivers: equityReport.setup.reasoning.slice(0, 3),
      };
    }
    return null;
  }, [cryptoFlow, equityReport, forexM5, selectedInstrument.id.symbol, selectedKey]);

  return (
    <div className="mp-shell">
      <header className="mp-topbar">
        <button className="mp-btn-ghost" onClick={() => setCompact((v) => !v)} aria-label="Toggle compact sidebar">
          ☰
        </button>
        <strong>{t.appName}</strong>
        <input
          id="mp-symbol-search"
          aria-label="Search symbol"
          className="mp-input"
          placeholder="Search symbol (/)"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ width: '210px' }}
        />
        <select
          aria-label="Select Timeframe"
          className="mp-input"
          value={interval}
          onChange={(e) => setInterval(e.target.value)}
        >
          {['1m', '5m', '15m', '1h', '4h', '1d', '1w', '1M'].map((iv) => (
            <option key={iv} value={iv}>
              {iv}
            </option>
          ))}
        </select>
        <span className="mp-badge mp-badge-blue">
          {selectedInstrument.id.symbol} · {selectedInstrument.timezone}
        </span>
        <span className="mp-badge mp-badge-sim" style={{ marginLeft: 'auto' }}>
          {t.paperBadge}
        </span>
        <button className="mp-btn-ghost" onClick={() => setLocale((l) => (l === 'en' ? 'id' : 'en'))}>
          {locale.toUpperCase()}
        </button>
        <button className="mp-btn-ghost" onClick={() => setTheme((th) => (th === 'light' ? 'dark' : 'light'))}>
          {theme === 'light' ? 'Dark' : 'Light'}
        </button>
        <button className="mp-btn-ghost" onClick={() => setShowShortcuts(true)}>
          {t.shortcuts}
        </button>
      </header>

      <div className={`mp-body ${compact ? 'compact' : ''}`}>
        <nav className="mp-leftnav" aria-label="Primary navigation">
          {navItems.map((item) => (
            <button
              key={item.id}
              className="mp-nav-btn"
              aria-current={tab === item.id ? 'page' : undefined}
              title={item.label}
              onClick={() => setTab(item.id)}
              style={{ justifyContent: compact ? 'center' : 'flex-start' }}
            >
              <NavIcon id={item.id} />
              {!compact && <span>{item.label}</span>}
            </button>
          ))}
          {!compact && (
            <>
              <hr style={{ width: '100%', border: 'none', borderTop: '1px solid var(--mp-border)', margin: '10px 0' }} />
              <div style={{ fontSize: '12px', fontWeight: 600, padding: '0 8px' }} className="mp-muted">
                {t.watchlist}
              </div>
              {filteredInstruments.length === 0 ? (
                <div className="mp-muted" style={{ fontSize: '12px', padding: '6px 8px' }}>
                  No saved symbols yet.
                </div>
              ) : (
                filteredInstruments.map((inst) => {
                  const k = canonicalKey(inst.id);
                  return (
                    <button
                      key={k}
                      className="mp-nav-btn"
                      aria-current={selectedKey === k ? 'page' : undefined}
                      onClick={() => setSelectedKey(k)}
                      style={{ justifyContent: 'space-between', fontSize: '13px' }}
                    >
                      <span>{inst.id.symbol}</span>
                      <span className="mp-muted" style={{ fontSize: '11px' }}>{inst.id.venue}</span>
                    </button>
                  );
                })
              )}
            </>
          )}
        </nav>

        <main className="mp-main">
          {errorMsg && (
            <div role="alert" aria-live="polite" className="mp-error-banner">
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                <div>
                  <strong className="mp-down">Unable to complete request</strong>
                  <div style={{ fontSize: '13px', marginTop: '2px' }}>
                    {errorMsg.includes('network') || errorMsg.includes('http')
                      ? 'Check your connection and retry.'
                      : 'Open the desktop app or verify your inputs, then retry.'}
                  </div>
                </div>
                <div style={{ display: 'flex', gap: '8px' }}>
                  <button className="mp-btn" onClick={() => { setErrorMsg(null); void handleRefreshFeed(); }}>
                    {t.retry}
                  </button>
                  <button className="mp-btn-ghost" onClick={() => setErrorMsg(null)}>
                    Dismiss
                  </button>
                </div>
              </div>
              <details style={{ fontSize: '12px' }}>
                <summary className="mp-muted" style={{ cursor: 'pointer' }}>{t.technicalDetails}</summary>
                <code style={{ display: 'block', marginTop: '4px', whiteSpace: 'pre-wrap' }}>{errorMsg}</code>
              </details>
            </div>
          )}
          {(loading || liveBusy) && (
            <div role="status" aria-live="polite" className="mp-card" style={{ display: 'grid', gap: '8px' }}>
              <span className="mp-muted" style={{ fontSize: '12px' }}>{t.loadingLive}</span>
              <div className="mp-skeleton" style={{ width: '55%' }} />
              <div className="mp-skeleton" style={{ width: '85%' }} />
            </div>
          )}
          {statusMsg && (
            <div role="status" className="mp-card" style={{ background: 'var(--mp-pastel-blue)', padding: '10px 14px' }}>
              {statusMsg}
            </div>
          )}

          {tab === 'markets' && (
            <>
              <div className="mp-kpi-strip">
                <div className="mp-kpi-card" style={{ borderLeftColor: 'var(--mp-accent)' }}>
                  <div className="mp-label">Active Symbol</div>
                  <div style={{ fontSize: '22px', fontWeight: 700, margin: '4px 0' }}>
                    {selectedInstrument.id.symbol}
                  </div>
                  <div className="mp-muted" style={{ fontSize: '13px' }}>
                    {lastBar ? `Latest close ${lastBar.close}` : 'Ready for price refresh or CSV import'}
                  </div>
                </div>
                <div
                  className="mp-kpi-card"
                  style={{
                    borderLeftColor: providers.filter((p) => p.healthy).length > 0 ? 'var(--mp-up)' : 'var(--mp-warning)',
                  }}
                >
                  <div className="mp-label">Data Sources</div>
                  <div style={{ fontSize: '22px', fontWeight: 700, margin: '4px 0' }}>
                    {providers.length > 0
                      ? `${providers.filter((p) => p.healthy).length} / ${providers.length} Active`
                      : 'Desktop App Required'}
                  </div>
                  <div className="mp-muted" style={{ fontSize: '13px' }}>
                    Public Crypto & FX · IDX CSV or key
                  </div>
                </div>
                <div className="mp-kpi-card" style={{ borderLeftColor: 'var(--mp-sim-text)' }}>
                  <div className="mp-label">Research Assistant</div>
                  <div style={{ fontSize: '18px', fontWeight: 700, margin: '6px 0' }}>
                    {ollamaHealth?.model_ready ? ollamaHealth.configured_model : 'Offline Summary Mode'}
                  </div>
                  <div className="mp-muted" style={{ fontSize: '13px' }}>
                    {ollamaHealth?.model_ready ? 'Local model connected' : 'Summarizes verified indicators and price levels locally'}
                  </div>
                </div>
              </div>

              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '12px', gap: '8px', flexWrap: 'wrap' }}>
                  <strong>Data Sources & Market Connections</strong>
                  <div style={{ display: 'flex', gap: '8px' }}>
                    <button className="mp-btn mp-btn-primary" onClick={handleRefreshFeed} disabled={loading}>
                      {t.fetchLive}
                    </button>
                    <button className="mp-btn" onClick={() => setTab('chart')}>
                      Open Chart
                    </button>
                  </div>
                </div>
                {providers.length === 0 ? (
                  <div className="mp-empty">
                    No market sources connected in standalone browser preview. Launch the Market Plus desktop app to inspect live Crypto, FX, and IDX feed status.
                  </div>
                ) : (
                  <table className="mp-table">
                    <thead>
                      <tr>
                        <th>Source</th>
                        <th>Access</th>
                        <th>Status</th>
                        <th>Cadence</th>
                        <th>Details</th>
                      </tr>
                    </thead>
                    <tbody>
                      {providers.map((p) => (
                        <tr key={p.id}>
                          <td><strong>{p.name}</strong></td>
                          <td>{p.entitlement}</td>
                          <td>
                            <span className={`mp-badge ${p.configured ? 'mp-badge-up' : 'mp-badge-amber'}`}>
                              {p.configured ? 'Ready' : 'Import / Key Needed'}
                            </span>
                          </td>
                          <td>{p.delay_label}</td>
                          <td className="mp-muted">{p.last_error ?? 'Connected'}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>

              <div className="mp-card">
                <strong>Import IDX Data (CSV or JSON)</strong>
                <div style={{ display: 'flex', gap: '10px', marginTop: '10px', flexWrap: 'wrap', alignItems: 'flex-end' }}>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-import-kind">Dataset Type</label>
                    <select id="mp-import-kind" className="mp-input" value={importKind} onChange={(e) => setImportKind(e.target.value)}>
                      <option value="ohlcv_csv">IDX Daily Prices (.csv)</option>
                      <option value="broker_csv">IDX Broker Flow (.csv)</option>
                      <option value="filing_json">Financial Filing (.json)</option>
                      <option value="constituents_csv">Index Constituents (.csv)</option>
                    </select>
                  </div>
                  <div className="mp-field" style={{ flex: 1, minWidth: '240px' }}>
                    <label className="mp-label" htmlFor="mp-import-path">File Path</label>
                    <input
                      id="mp-import-path"
                      className="mp-input"
                      placeholder="Select or paste local CSV / JSON file path"
                      value={importPath}
                      onChange={(e) => setImportPath(e.target.value)}
                    />
                  </div>
                  <button className="mp-btn" onClick={handleImportFile}>
                    {t.importCsv}
                  </button>
                </div>
              </div>
            </>
          )}

          {tab === 'chart' && (
            <ChartWorkspace
              instrument={selectedInstrument}
              interval={interval}
              bars={bars}
              indicators={indicators}
              patterns={patterns}
              clusters={clusters}
              theme={theme}
              loading={loading}
              onRefresh={handleRefreshFeed}
              onStatusMessage={(m) => setStatusMsg(m)}
            />
          )}

          {tab === 'screener' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '12px' }}>
                  <strong>Multi-Timeframe Screener & Causal Signals ({interval})</strong>
                  <button className="mp-btn mp-btn-primary" onClick={handleRunScreener}>Run Screener</button>
                </div>
                {screenerRows.length === 0 ? (
                  <p className="mp-muted">Run screener after fetching/importing bars for one or more instruments.</p>
                ) : (
                  <table className="mp-table">
                    <thead>
                      <tr>
                        <th>Symbol</th>
                        <th>Last Close</th>
                        <th>Change %</th>
                        <th>RSI(14)</th>
                        <th>SMA20</th>
                        <th>MA Alignment</th>
                        <th>Latest Pattern</th>
                      </tr>
                    </thead>
                    <tbody>
                      {screenerRows.map((r) => (
                        <tr key={canonicalKey(r.instrument_id)}>
                          <td><strong>{r.instrument_id.symbol}</strong></td>
                          <td>{r.last_close.toFixed(2)}</td>
                          <td className={r.change_pct >= 0 ? 'mp-up' : 'mp-down'}>
                            {r.change_pct >= 0 ? '+' : ''}{r.change_pct.toFixed(2)}%
                          </td>
                          <td>{r.rsi14?.toFixed(1) ?? '—'}</td>
                          <td>{r.sma20?.toFixed(2) ?? '—'}</td>
                          <td>{r.bullish_alignment ? 'Bullish' : 'Neutral'}</td>
                          <td>{r.latest_pattern ?? '—'}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>

              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '10px', flexWrap: 'wrap', gap: '8px' }}>
                  <strong>{t.alertRulesTitle} ({selectedInstrument.id.symbol})</strong>
                  <div style={{ display: 'flex', gap: '8px' }}>
                    <button
                      className="mp-btn"
                      onClick={async () => {
                        try {
                          setAlertRules(await api.listAlertRules(selectedKey));
                        } catch (err) {
                          setErrorMsg(String(err));
                        }
                      }}
                    >
                      Load Rules
                    </button>
                    <button
                      className="mp-btn mp-btn-primary"
                      onClick={async () => {
                        try {
                          const evs = await api.evaluateAlerts(selectedKey, interval);
                          setAlertTriggers(evs);
                          setAlertRules(await api.listAlertRules(selectedKey));
                          setStatusMsg(`Evaluated alerts: ${evs.length} triggered.`);
                        } catch (err) {
                          setErrorMsg(String(err));
                        }
                      }}
                    >
                      Evaluate Alerts
                    </button>
                  </div>
                </div>
                <div style={{ display: 'flex', gap: '10px', flexWrap: 'wrap', marginBottom: '12px', alignItems: 'flex-end' }}>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-alert-cond">Condition</label>
                    <select id="mp-alert-cond" className="mp-input" value={alertCond} onChange={(e) => setAlertCond(e.target.value)}>
                      <option value="price_above">Price &gt;= Target</option>
                      <option value="price_below">Price &lt;= Target</option>
                      <option value="rsi_above">RSI(14) &gt;= Target</option>
                      <option value="rsi_below">RSI(14) &lt;= Target</option>
                      <option value="signal_flip">Signal Score |S| &gt;= Target</option>
                    </select>
                  </div>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-alert-thr">Target Value</label>
                    <input
                      id="mp-alert-thr"
                      className="mp-input"
                      value={alertThreshold}
                      onChange={(e) => setAlertThreshold(e.target.value)}
                      placeholder="10000"
                    />
                  </div>
                  <button
                    className="mp-btn mp-btn-primary"
                    onClick={async () => {
                      try {
                        const created = await api.createAlertRule(selectedKey, alertCond, Number(alertThreshold));
                        setAlertRules((prev) => [created, ...prev]);
                        setStatusMsg(`Added alert rule for ${selectedInstrument.id.symbol}.`);
                      } catch (err) {
                        setErrorMsg(String(err));
                      }
                    }}
                  >
                    Add Alert
                  </button>
                </div>
                {alertRules.length === 0 ? (
                  <p className="mp-muted">No alert rules defined for {selectedInstrument.id.symbol} yet.</p>
                ) : (
                  <table className="mp-table">
                    <thead>
                      <tr><th>Rule ID</th><th>Condition</th><th>Threshold</th><th>Last Triggered</th><th>Action</th></tr>
                    </thead>
                    <tbody>
                      {alertRules.map((r) => (
                        <tr key={r.id}>
                          <td><code>{r.id}</code></td>
                          <td>{r.condition_type}</td>
                          <td>{r.threshold}</td>
                          <td>{r.last_triggered_ts ? new Date(r.last_triggered_ts).toISOString() : 'Never'}</td>
                          <td>
                            <button
                              className="mp-btn"
                              onClick={async () => {
                                try {
                                  await api.deleteAlertRule(r.id);
                                  setAlertRules((prev) => prev.filter((x) => x.id !== r.id));
                                } catch (err) {
                                  setErrorMsg(String(err));
                                }
                              }}
                            >
                              Remove
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
                {alertTriggers.length > 0 && (
                  <div style={{ marginTop: '10px', display: 'flex', flexDirection: 'column', gap: '4px' }}>
                    {alertTriggers.map((ev) => (
                      <div key={ev.rule_id} className="mp-badge mp-badge-amber">
                        Triggered: {ev.message}
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </div>
          )}

          {tab === 'fundamentals' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
                  <div>
                    <strong>Live Equity Research ({selectedInstrument.id.asset_class === 'equity' ? selectedInstrument.id.symbol : 'BBCA'})</strong>
                    <div className="mp-muted" style={{ fontSize: '12px' }}>
                      Combines latest daily market close, published financial statements, and technical trade levels.
                    </div>
                  </div>
                  <button
                    className="mp-btn mp-btn-primary"
                    disabled={liveBusy}
                    onClick={async () => {
                      const targetKey = selectedInstrument.id.asset_class === 'equity'
                        ? selectedKey
                        : 'IDX:BBCA:equity:IDR';
                      setLiveBusy(true);
                      setErrorMsg(null);
                      try {
                        setEquityReport(await api.analyzeEquityLive(targetKey));
                      } catch (err) {
                        setErrorMsg(String(err));
                      } finally {
                        setLiveBusy(false);
                      }
                    }}
                  >
                    {liveBusy ? 'Loading…' : 'Load Live Research'}
                  </button>
                </div>
                {equityReport && (
                  <div style={{ marginTop: '14px', paddingTop: '12px', borderTop: '1px solid var(--mp-border)', display: 'flex', flexDirection: 'column', gap: '10px' }}>
                    <div style={{ display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
                      <strong>{equityReport.symbol} · Close {equityReport.latest_close.toLocaleString()} IDR</strong>
                      <span className="mp-muted" style={{ fontSize: '12px' }}>As of {equityReport.as_of_date} ({equityReport.bars_count} daily bars)</span>
                      <span className={equityReport.setup.signal === 'Buy' ? 'mp-badge mp-badge-up' : equityReport.setup.signal === 'Sell' ? 'mp-badge mp-badge-down' : 'mp-badge mp-badge-blue'}>
                        {equityReport.setup.signal} (Conf {(equityReport.setup.confidence * 100).toFixed(0)}%)
                      </span>
                      <span className="mp-badge mp-badge-blue">
                        Fundamental {equityReport.rating.rating} ({equityReport.rating.composite_score.toFixed(0)}/100)
                      </span>
                    </div>
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: '8px', fontSize: '13px' }}>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Entry Zone</div>
                        <strong>{equityReport.setup.entry_zone_low} – {equityReport.setup.entry_zone_high}</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Target 1 / Target 2</div>
                        <strong className="mp-up">{equityReport.setup.target_1} / {equityReport.setup.target_2}</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Stop-Loss &amp; R:R</div>
                        <strong className="mp-down">{equityReport.setup.stop_loss}</strong> · {equityReport.setup.risk_reward_1}R / {equityReport.setup.risk_reward_2}R
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Valuation &amp; ROE ({equityReport.fundamentals_period_end})</div>
                        <strong>P/E {equityReport.ratios.pe_ratio?.toFixed(2) ?? 'N/A'}x · P/B {equityReport.ratios.pb_ratio?.toFixed(2) ?? 'N/A'}x · ROE {equityReport.ratios.roe_pct?.toFixed(1) ?? 'N/A'}%</strong>
                      </div>
                    </div>
                    <div className="mp-muted" style={{ fontSize: '12px' }}>
                      SMA20 {equityReport.setup.technical.sma20 ?? 'N/A'} · SMA50 {equityReport.setup.technical.sma50 ?? 'N/A'} · SMA200 {equityReport.setup.technical.sma200 ?? 'N/A'} · EMA20 {equityReport.setup.technical.ema20 ?? 'N/A'} · RSI14 {equityReport.setup.technical.rsi14 ?? 'N/A'} · ADX14 {equityReport.setup.technical.adx14 ?? 'N/A'} · Net Margin {equityReport.ratios.net_margin_pct?.toFixed(1) ?? 'N/A'}%
                    </div>
                  </div>
                )}
              </div>

              <div className="mp-card">
                <strong>Company Statements & Sector-Aware Ratios ({selectedInstrument.id.symbol})</strong>
                {fundamentals.length === 0 ? (
                  <p className="mp-muted">No filings imported yet. Use Markets → Import IDX Filing Bundle (.json).</p>
                ) : (
                  fundamentals.map((f) => (
                    <div key={f.ratios.filing_id} style={{ marginTop: '12px', paddingTop: '12px', borderTop: '1px solid var(--mp-border)' }}>
                      <div style={{ display: 'flex', gap: '8px', alignItems: 'center' }}>
                        <strong>Period {f.ratios.period_end}</strong>
                        <span className="mp-badge mp-badge-up">{f.rating.rating} ({f.rating.composite_score.toFixed(0)}/100)</span>
                        <span className="mp-badge mp-badge-blue">
                          {f.ratios.balance_sheet_reconciled ? 'Balance Sheet Reconciled' : 'Check Reconciliation'}
                        </span>
                      </div>
                      <p style={{ fontSize: '13px', marginTop: '8px' }}>
                        PE: {f.ratios.pe_ratio?.toFixed(2) ?? f.ratios.pe_note ?? 'N/A'} ·
                        PBV: {f.ratios.pb_ratio?.toFixed(2) ?? 'N/A'} ·
                        ROE: {f.ratios.roe_pct?.toFixed(1) ?? 'N/A'}% ·
                        NIM: {f.ratios.nim_pct?.toFixed(2) ?? 'N/A'}% ·
                        NPL: {f.ratios.npl_pct?.toFixed(2) ?? 'N/A'}% ·
                        CAR: {f.ratios.car_pct?.toFixed(2) ?? 'N/A'}% ·
                        LDR: {f.ratios.ldr_pct?.toFixed(1) ?? 'N/A'}% ·
                        CASA: {f.ratios.casa_pct?.toFixed(1) ?? 'N/A'}% ·
                        OCF/NI: {f.ratios.cash_flow_quality?.toFixed(2) ?? 'N/A'}
                      </p>
                      <div className="mp-muted" style={{ fontSize: '12px' }}>
                        Drivers: {f.rating.drivers.join(' · ')} | Source: {f.source_url}
                      </div>
                    </div>
                  ))
                )}
              </div>

              <div className="mp-card">
                <strong>DCF Sensitivity Grid (User Assumptions)</strong>
                <div style={{ display: 'flex', gap: '10px', marginTop: '10px', flexWrap: 'wrap', alignItems: 'flex-end' }}>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-dcf-fcf">Base Cash Flow</label>
                    <input id="mp-dcf-fcf" className="mp-input" value={dcfBaseFcf} onChange={(e) => setDcfBaseFcf(e.target.value)} />
                  </div>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-dcf-growth">Growth Rate</label>
                    <input id="mp-dcf-growth" className="mp-input" value={dcfGrowth} onChange={(e) => setDcfGrowth(e.target.value)} />
                  </div>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-dcf-wacc">Discount Rate (WACC)</label>
                    <input id="mp-dcf-wacc" className="mp-input" value={dcfWacc} onChange={(e) => setDcfWacc(e.target.value)} />
                  </div>
                  <button
                    className="mp-btn mp-btn-primary"
                    onClick={async () => {
                      try {
                        const res = await api.computeDcf({
                          base_fcf: Number(dcfBaseFcf),
                          growth_rate: Number(dcfGrowth),
                          discount_rate: Number(dcfWacc),
                          terminal_growth: 0.03,
                          projection_years: 5,
                          net_debt: 0,
                          shares_outstanding: 123_275_000_000,
                          currency: 'IDR',
                        });
                        setDcf(res);
                      } catch (err) {
                        setErrorMsg(String(err));
                      }
                    }}
                  >
                    Compute DCF
                  </button>
                </div>
                {dcf && (
                  <div style={{ marginTop: '12px' }}>
                    <strong>Intrinsic Value / Share: {dcf.intrinsic_per_share.toFixed(0)} {dcf.currency}</strong>
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: '6px', marginTop: '8px' }}>
                      {dcf.sensitivity_grid.map((c, idx) => (
                        <div key={idx} style={{ padding: '6px', background: 'var(--mp-surface-alt)', borderRadius: '6px', fontSize: '12px' }}>
                          WACC {(c.discount_rate * 100).toFixed(1)}% / g {(c.terminal_growth * 100).toFixed(1)}%: <strong>{c.intrinsic_per_share?.toFixed(0) ?? 'N/A'}</strong>
                        </div>
                      ))}
                    </div>
                  </div>
                )}
              </div>
            </div>
          )}

          {tab === 'flow' && (
            <div className="mp-card">
              <strong>IDX Broker Summary & Accumulation Proxy ({selectedInstrument.id.symbol})</strong>
              {!brokerFlow || brokerFlow.window_sessions === 0 ? (
                <p className="mp-muted">No authorized IDX broker summary rows imported yet.</p>
              ) : (
                <div style={{ marginTop: '12px' }}>
                  <div className="mp-badge mp-badge-amber" style={{ marginBottom: '10px', whiteSpace: 'normal' }}>
                    {brokerFlow.disclaimer}
                  </div>
                  <p>
                    <strong>Phase:</strong> {brokerFlow.phase_label} (Score {brokerFlow.bandarmology_score.toFixed(1)} · Skew3 {brokerFlow.skew_top3.toFixed(3)} · Skew5 {brokerFlow.skew_top5.toFixed(3)}) ·
                    <strong> HHI:</strong> {brokerFlow.hhi_concentration.toFixed(3)} ·
                    <strong> Foreign Net:</strong> {brokerFlow.foreign_net_value.toLocaleString()}
                  </p>
                  <table className="mp-table">
                    <thead>
                      <tr><th>Broker</th><th>Type</th><th>Buy Value</th><th>Sell Value</th><th>Net Value</th></tr>
                    </thead>
                    <tbody>
                      {[...brokerFlow.top_buyers, ...brokerFlow.top_sellers].map((b) => (
                        <tr key={b.broker_code}>
                          <td><strong>{b.broker_code}</strong></td>
                          <td>{b.investor_type}</td>
                          <td>{b.buy_value.toLocaleString()}</td>
                          <td>{b.sell_value.toLocaleString()}</td>
                          <td className={b.net_value >= 0 ? 'mp-up' : 'mp-down'}>{b.net_value.toLocaleString()}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          )}

          {tab === 'cryptofx' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
                  <div>
                    <strong>Crypto Order Flow &amp; Liquidity Zones</strong>
                    <div className="mp-muted" style={{ fontSize: '12px' }}>
                      Spot volume delta, order-book depth, perpetual open interest, and accumulation/distribution price shelves.
                    </div>
                  </div>
                  <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
                    {(['BINANCE:LTCUSDT:crypto:USDT', 'BINANCE:BNBUSDT:crypto:USDT'] as const).map((k) => {
                      const sym = k.split(':')[1];
                      return (
                        <button
                          key={k}
                          className="mp-btn mp-btn-primary"
                          disabled={liveBusy}
                          onClick={async () => {
                            setLiveBusy(true);
                            setErrorMsg(null);
                            try {
                              setCryptoFlow(await api.analyzeCryptoMicrostructureLive(k));
                            } catch (err) {
                              setErrorMsg(String(err));
                            } finally {
                              setLiveBusy(false);
                            }
                          }}
                        >
                          {liveBusy ? 'Analyzing…' : `Analyze ${sym}`}
                        </button>
                      );
                    })}
                    {selectedInstrument.id.asset_class === 'crypto' &&
                      selectedInstrument.id.symbol !== 'LTCUSDT' &&
                      selectedInstrument.id.symbol !== 'BNBUSDT' && (
                        <button
                          className="mp-btn"
                          disabled={liveBusy}
                          onClick={async () => {
                            setLiveBusy(true);
                            setErrorMsg(null);
                            try {
                              setCryptoFlow(await api.analyzeCryptoMicrostructureLive(selectedKey));
                            } catch (err) {
                              setErrorMsg(String(err));
                            } finally {
                              setLiveBusy(false);
                            }
                          }}
                        >
                          Analyze {selectedInstrument.id.symbol}
                        </button>
                      )}
                  </div>
                </div>
                {cryptoFlow && (
                  <div style={{ marginTop: '14px', paddingTop: '12px', borderTop: '1px solid var(--mp-border)', display: 'flex', flexDirection: 'column', gap: '10px' }}>
                    <div style={{ display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
                      <strong>{cryptoFlow.symbol} · Spot {cryptoFlow.spot_price} USDT</strong>
                      <span className="mp-badge mp-badge-blue">{cryptoFlow.wyckoff_phase}</span>
                      <span className={cryptoFlow.setup.direction === 'Long' ? 'mp-badge mp-badge-up' : cryptoFlow.setup.direction === 'Short' ? 'mp-badge mp-badge-down' : 'mp-badge mp-badge-blue'}>
                        Setup: {cryptoFlow.setup.direction} ({cryptoFlow.setup.risk_reward_1}R / {cryptoFlow.setup.risk_reward_2}R)
                      </span>
                    </div>
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: '8px', fontSize: '13px' }}>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Spot Aggressor CVD ({cryptoFlow.trade_count} trades)</div>
                        <strong>{cryptoFlow.cvd_net.toFixed(2)} ({cryptoFlow.cvd_bias})</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Perpetual Futures ({cryptoFlow.derivatives_contract ?? 'N/A'})</div>
                        <strong>OI {cryptoFlow.open_interest?.toLocaleString() ?? 'N/A'} (Δ {cryptoFlow.oi_delta_pct?.toFixed(2) ?? '0'}%) · Funding {cryptoFlow.funding_rate_pct?.toFixed(4) ?? '0'}%</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Accumulation Zone</div>
                        <strong className="mp-up">{cryptoFlow.accumulation_zone.low} – {cryptoFlow.accumulation_zone.high} ({cryptoFlow.accumulation_zone.volume_share_pct}% vol)</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Distribution Zone</div>
                        <strong className="mp-down">{cryptoFlow.distribution_zone.low} – {cryptoFlow.distribution_zone.high} ({cryptoFlow.distribution_zone.volume_share_pct}% vol)</strong>
                      </div>
                    </div>
                    <div style={{ fontSize: '13px' }}>
                      VAL <strong>{cryptoFlow.val_price}</strong> · POC <strong>{cryptoFlow.poc_price}</strong> · VAH <strong>{cryptoFlow.vah_price}</strong> ·
                      Entry <strong>{cryptoFlow.setup.entry_zone_low}–{cryptoFlow.setup.entry_zone_high}</strong> ·
                      SL <strong className="mp-down">{cryptoFlow.setup.stop_loss}</strong> ·
                      TP1/TP2 <strong className="mp-up">{cryptoFlow.setup.take_profit_1} / {cryptoFlow.setup.take_profit_2}</strong>
                    </div>
                    <div className="mp-muted" style={{ fontSize: '11px' }}>{cryptoFlow.disclaimer}</div>
                  </div>
                )}
              </div>

              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
                  <div>
                    <strong>Forex 5-Minute Setup &amp; Historical Replay (USD/JPY)</strong>
                    <div className="mp-muted" style={{ fontSize: '12px' }}>
                      Intraday 5-minute EMA/RSI/MACD/ATR setup plus causal historical replay over live bars.
                    </div>
                  </div>
                  <button
                    className="mp-btn mp-btn-primary"
                    disabled={liveBusy}
                    onClick={async () => {
                      setLiveBusy(true);
                      setErrorMsg(null);
                      try {
                        setForexM5(await api.analyzeForexM5Live('FX_REF:USDJPY:fx:JPY'));
                      } catch (err) {
                        setErrorMsg(String(err));
                      } finally {
                        setLiveBusy(false);
                      }
                    }}
                  >
                    {liveBusy ? 'Loading M5…' : 'Run Live M5 Setup'}
                  </button>
                </div>
                {forexM5 && (
                  <div style={{ marginTop: '14px', paddingTop: '12px', borderTop: '1px solid var(--mp-border)', display: 'flex', flexDirection: 'column', gap: '10px' }}>
                    <div style={{ display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
                      <strong>{forexM5.setup.pair} ({forexM5.setup.timeframe}) · Close {forexM5.setup.last_close.toFixed(3)}</strong>
                      <span className={forexM5.setup.direction === 'Long' ? 'mp-badge mp-badge-up' : forexM5.setup.direction === 'Short' ? 'mp-badge mp-badge-down' : 'mp-badge mp-badge-blue'}>
                        {forexM5.setup.direction} (Conf {(forexM5.setup.confidence * 100).toFixed(0)}%)
                      </span>
                      <span className="mp-muted" style={{ fontSize: '12px' }}>{forexM5.bars_count} M5 bars · Spread {forexM5.setup.estimated_spread_pips} pips</span>
                    </div>
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: '8px', fontSize: '13px' }}>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Entry / Stop-Loss</div>
                        <strong>{forexM5.setup.entry_price.toFixed(3)} / <span className="mp-down">{forexM5.setup.stop_loss.toFixed(3)}</span> ({forexM5.setup.stop_pips}p)</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">TP1 / TP2</div>
                        <strong className="mp-up">{forexM5.setup.take_profit_1.toFixed(3)} (+{forexM5.setup.tp1_pips}p) / {forexM5.setup.take_profit_2.toFixed(3)} (+{forexM5.setup.tp2_pips}p)</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Indicators</div>
                        <strong>EMA9 {forexM5.setup.ema9?.toFixed(3) ?? '—'} · RSI {forexM5.setup.rsi14?.toFixed(1) ?? '—'} · ADX {forexM5.setup.adx14?.toFixed(1) ?? '—'}</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">5-Minute Historical Replay</div>
                        <strong>{forexM5.setup.replay.total_trades} trades · {forexM5.setup.replay.win_rate_pct}% win · {forexM5.setup.replay.net_pips} pips (PF {forexM5.setup.replay.profit_factor})</strong>
                      </div>
                    </div>
                  </div>
                )}
              </div>

              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <strong>Crypto Order-Book Depth & Imbalance ({selectedInstrument.id.symbol})</strong>
                  <button
                    className="mp-btn mp-btn-primary"
                    onClick={async () => {
                      try {
                        setOrderBook(await api.getOrderBook(selectedKey));
                      } catch (err) {
                        setErrorMsg(String(err));
                      }
                    }}
                  >
                    Fetch Live Depth
                  </button>
                </div>
                {orderBook?.metrics && (
                  <p style={{ marginTop: '10px' }}>
                    Best Bid: <strong>{orderBook.metrics.best_bid}</strong> · Best Ask: <strong>{orderBook.metrics.best_ask}</strong> ·
                    Spread: <strong>{orderBook.metrics.spread_bps.toFixed(2)} bps</strong> ·
                    Imbalance: <strong>{orderBook.metrics.imbalance.toFixed(3)}</strong>
                  </p>
                )}
                {orderBook && (
                  <table className="mp-table" style={{ marginTop: '8px' }}>
                    <thead><tr><th>Bid Price</th><th>Bid Qty</th><th>Ask Price</th><th>Ask Qty</th></tr></thead>
                    <tbody>
                      {orderBook.snapshot.bids.slice(0, 10).map((b, idx) => (
                        <tr key={idx}>
                          <td className="mp-up">{b.price}</td>
                          <td>{b.quantity}</td>
                          <td className="mp-down">{orderBook.snapshot.asks[idx]?.price ?? '—'}</td>
                          <td>{orderBook.snapshot.asks[idx]?.quantity ?? '—'}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>
            </div>
          )}

          {tab === 'sentiment' && (
            <div className="mp-card">
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <strong>Market Sentiment & Fear/Greed Index</strong>
                <button
                  className="mp-btn mp-btn-primary"
                  onClick={async () => {
                    try {
                      setFng(await api.getFearAndGreed());
                    } catch (err) {
                      setErrorMsg(String(err));
                    }
                  }}
                >
                  Fetch Fear & Greed
                </button>
              </div>
              {fng.length > 0 && (
                <table className="mp-table" style={{ marginTop: '12px' }}>
                  <thead><tr><th>Timestamp</th><th>Value (0–100)</th><th>Classification</th></tr></thead>
                  <tbody>
                    {fng.map((pt) => (
                      <tr key={pt.timestamp_sec}>
                        <td>{new Date(pt.timestamp_sec * 1000).toISOString().slice(0, 10)}</td>
                        <td><strong>{pt.value}</strong></td>
                        <td>{pt.classification}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
            </div>
          )}

          {tab === 'backtest' && (
            <div className="mp-card">
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
                <strong>Walk-Forward {t.navBacktest} ({selectedInstrument.id.symbol} · {interval})</strong>
                <button className="mp-btn mp-btn-primary" onClick={handleRunBacktest}>
                  {t.runBacktest}
                </button>
              </div>
              {!backtest && (
                <>
                  <div className="mp-empty" style={{ marginTop: '12px' }}>
                    {t.backtestEmptyHint}
                  </div>
                  <div
                    style={{
                      display: 'grid',
                      gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))',
                      gap: '12px',
                      marginTop: '14px',
                    }}
                  >
                    <div style={{ padding: '14px', borderRadius: '10px', background: 'var(--mp-pastel-blue)', border: '1px solid var(--mp-border)' }}>
                      <div className="mp-label">Strategy Rules</div>
                      <strong style={{ display: 'block', margin: '4px 0' }}>MA Alignment + RSI Filter</strong>
                      <div className="mp-muted" style={{ fontSize: '12px' }}>
                        Enters only on the next bar open after signal confirmation with causal indicators and zero lookahead bias.
                      </div>
                    </div>
                    <div style={{ padding: '14px', borderRadius: '10px', background: 'var(--mp-pastel-mint)', border: '1px solid var(--mp-border)' }}>
                      <div className="mp-label">Cost & Lot Guardrails</div>
                      <strong style={{ display: 'block', margin: '4px 0' }}>Realistic Execution Model</strong>
                      <div className="mp-muted" style={{ fontSize: '12px' }}>
                        Applies chronological 70/30 train-test evaluation, venue commissions, market impact slippage, and IDX 100-share lots.
                      </div>
                    </div>
                    <div style={{ padding: '14px', borderRadius: '10px', background: 'var(--mp-pastel-lavender)', border: '1px solid var(--mp-border)' }}>
                      <div className="mp-label">Quick Start</div>
                      <strong style={{ display: 'block', margin: '4px 0' }}>Three-Step Run</strong>
                      <div className="mp-muted" style={{ fontSize: '12px' }}>
                        1. Refresh live prices on Markets or Chart · 2. Click Run Backtest above · 3. Inspect CAGR, Sharpe, Max DD, and trades.
                      </div>
                    </div>
                  </div>
                </>
              )}
              {backtest && (
                <div style={{ marginTop: '12px' }}>
                  <p className="mp-muted" style={{ fontSize: '12px' }}>{backtest.assumptions}</p>
                  <table className="mp-table">
                    <thead>
                      <tr><th>Split</th><th>Return %</th><th>CAGR %</th><th>Sharpe</th><th>Sortino</th><th>Max DD %</th><th>Win Rate</th><th>Trades</th><th>Benchmark</th></tr>
                    </thead>
                    <tbody>
                      {[
                        { label: 'In-Sample', m: backtest.in_sample },
                        { label: 'Out-of-Sample', m: backtest.out_of_sample },
                      ].map((row) => (
                        <tr key={row.label}>
                          <td><strong>{row.label}</strong></td>
                          <td>{row.m.total_return_pct.toFixed(2)}%</td>
                          <td>{row.m.cagr_pct.toFixed(2)}%</td>
                          <td>{row.m.sharpe.toFixed(2)}</td>
                          <td>{row.m.sortino.toFixed(2)}</td>
                          <td className="mp-down">{row.m.max_drawdown_pct.toFixed(2)}%</td>
                          <td>{row.m.win_rate_pct.toFixed(1)}%</td>
                          <td>{row.m.trade_count}</td>
                          <td>{row.m.benchmark_buy_hold_pct.toFixed(2)}%</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          )}

          {tab === 'paper' && (
            <div className="mp-card">
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '12px', gap: '8px', flexWrap: 'wrap' }}>
                <span className="mp-badge mp-badge-sim">{t.simulatedBanner}</span>
                <button
                  className="mp-btn mp-btn-danger"
                  onClick={async () => {
                    const next = !(portfolio?.kill_switch_active ?? false);
                    await api.paperKillSwitch(next);
                    setPortfolio(await api.paperPortfolio());
                  }}
                >
                  {portfolio?.kill_switch_active ? 'Trading Paused (Resume)' : t.killSwitch}
                </button>
              </div>
              {portfolio ? (
                <p style={{ marginBottom: '12px' }}>
                  <strong>Cash:</strong> {portfolio.cash} {portfolio.currency} ·
                  <strong> Equity:</strong> {portfolio.equity} {portfolio.currency} ·
                  <strong> Realized PnL:</strong> {portfolio.realized_pnl}
                </p>
              ) : (
                <div className="mp-empty" style={{ marginBottom: '12px' }}>
                  Paper account starts at 100,000,000 IDR practice balance with automatic position limits. No real orders are ever placed.
                </div>
              )}
              <form onSubmit={handleSubmitPaperOrder} style={{ display: 'flex', gap: '10px', flexWrap: 'wrap', alignItems: 'flex-end' }}>
                <div className="mp-field">
                  <label className="mp-label" htmlFor="mp-order-side">Order Side</label>
                  <select id="mp-order-side" className="mp-input" value={orderSide} onChange={(e) => setOrderSide(e.target.value as 'buy' | 'sell')}>
                    <option value="buy">Buy (Simulated)</option>
                    <option value="sell">Sell (Simulated)</option>
                  </select>
                </div>
                <div className="mp-field">
                  <label className="mp-label" htmlFor="mp-order-qty">Quantity (Shares / Units)</label>
                  <input id="mp-order-qty" className="mp-input" value={orderQty} onChange={(e) => setOrderQty(e.target.value)} />
                </div>
                <div className="mp-field">
                  <label className="mp-label" htmlFor="mp-order-px">Reference Price</label>
                  <input id="mp-order-px" className="mp-input" value={orderPrice} onChange={(e) => setOrderPrice(e.target.value)} />
                </div>
                <button type="submit" className="mp-btn mp-btn-primary">Place Paper Order</button>
              </form>
            </div>
          )}

          {tab === 'ai' && (
            <div className="mp-card">
              <strong>Research Assistant (Advisory Only)</strong>
              <p className="mp-muted" style={{ fontSize: '12px' }}>
                {ollamaHealth?.model_ready ? `Connected to local assistant (${ollamaHealth.configured_model})` : 'Offline summary mode: explanations are generated directly from verified numeric factors and reports.'}
              </p>
              <div style={{ display: 'flex', gap: '8px', marginTop: '10px' }}>
                <input className="mp-input" style={{ flex: 1 }} value={aiQuery} onChange={(e) => setAiQuery(e.target.value)} aria-label="Ask about ratios, flow, or signals" />
                <button className="mp-btn mp-btn-primary" onClick={handleExplainAi} disabled={loading}>
                  {t.explainAction}
                </button>
              </div>
              {explanation && (
                <div style={{ marginTop: '14px', padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                  {explanation.abstain && (
                    <div className="mp-badge mp-badge-amber" style={{ marginBottom: '8px' }}>Insufficient Evidence — Summary Withheld</div>
                  )}
                  <p>{explanation.thesis}</p>
                  <div style={{ fontSize: '12px' }}>
                    <strong>Sources:</strong> {explanation.evidence_ids.join(', ') || 'None'}
                  </div>
                  <div style={{ fontSize: '12px', marginTop: '4px' }}>
                    <strong>Risks:</strong> {explanation.risks.join('; ')}
                  </div>
                </div>
              )}
            </div>
          )}

          {tab === 'settings' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card">
                <strong>API Keys (Stored in Windows Credential Manager)</strong>
                <div style={{ display: 'flex', gap: '8px', marginTop: '10px', flexWrap: 'wrap' }}>
                  <select className="mp-input" value={vaultKeyName} onChange={(e) => setVaultKeyName(e.target.value)} aria-label="Select API key type">
                    <option value="idx_licensed_api_key">IDX Market Data Key</option>
                    <option value="oanda_v20_api_key">OANDA FX Key</option>
                    <option value="coingecko_api_key">CoinGecko API Key</option>
                  </select>
                  <input
                    type="password"
                    className="mp-input"
                    placeholder="Paste API key"
                    value={vaultKeyVal}
                    onChange={(e) => setVaultKeyVal(e.target.value)}
                  />
                  <button
                    className="mp-btn mp-btn-primary"
                    onClick={async () => {
                      await api.setProviderCredential(vaultKeyName, vaultKeyVal);
                      setVaultKeyVal('');
                      setProviders(await api.providerStatuses());
                      setStatusMsg('Saved API key securely to Windows Credential Manager.');
                    }}
                  >
                    Save Key
                  </button>
                </div>
              </div>

              <div className="mp-card">
                <strong>Encrypted Backup</strong>
                <p className="mp-muted" style={{ fontSize: '12px', marginTop: '4px' }}>
                  Protected with a passphrase so you can transfer watchlists and chart notes across devices. API keys are never included.
                </p>
                <div style={{ display: 'flex', gap: '8px', marginTop: '10px' }}>
                  <input
                    type="password"
                    className="mp-input"
                    placeholder="Passphrase (min 8 characters)"
                    value={bundlePass}
                    onChange={(e) => setBundlePass(e.target.value)}
                  />
                  <button
                    className="mp-btn"
                    onClick={async () => {
                      const env = await api.exportEncryptedBundle(bundlePass);
                      setExportedBundleJson(JSON.stringify(env, null, 2));
                    }}
                  >
                    Export Encrypted Backup
                  </button>
                </div>
                {exportedBundleJson && (
                  <textarea readOnly rows={5} className="mp-input" style={{ width: '100%', marginTop: '8px' }} value={exportedBundleJson} />
                )}
              </div>

              {diagnostics && (
                <div className="mp-card">
                  <strong>Workspace Info</strong>
                  <p className="mp-muted" style={{ marginTop: '6px' }}>
                    Tracked symbols: {diagnostics.instrument_count} · Assistant model: {diagnostics.ollama_model}
                  </p>
                </div>
              )}
            </div>
          )}
        </main>

        <aside className="mp-inspector" aria-label={t.inspectorTitle}>
          <strong>{t.inspectorTitle}</strong>
          {liveInspector ? (
            <>
              <span className={`mp-badge ${liveInspector.badgeClass}`}>{liveInspector.label}</span>
              <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px', display: 'grid', gap: '6px' }}>
                <div>{liveInspector.summary}</div>
                <div><strong>Entry Zone:</strong> {liveInspector.entry}</div>
                <div className="mp-down"><strong>Stop-Loss:</strong> {liveInspector.invalidation}</div>
                <div className="mp-up"><strong>Targets:</strong> {liveInspector.targets}</div>
                {liveInspector.drivers.map((d, idx) => (
                  <div key={idx} className="mp-muted" style={{ fontSize: '12px' }}>
                    • {d}
                  </div>
                ))}
              </div>
            </>
          ) : signal ? (
            <>
              <span
                className={`mp-badge ${
                  signal.direction === 'buy'
                    ? 'mp-badge-up'
                    : signal.direction === 'sell'
                    ? 'mp-badge-down'
                    : 'mp-badge-amber'
                }`}
              >
                {signal.direction.toUpperCase()} ({signal.score >= 0 ? '+' : ''}{signal.score}) · {signal.strategy_version}
              </span>
              <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px' }}>
                <div><strong>Summary:</strong> {signal.reason}</div>
                {signal.invalidation_price && (
                  <div className="mp-down" style={{ marginTop: '4px' }}>
                    Invalidation: {signal.invalidation_price}
                  </div>
                )}
                {signal.evidence.map((ev) => (
                  <div key={ev.evidence_id} style={{ marginTop: '6px', fontSize: '12px' }}>
                    <code>{ev.evidence_id}</code>: {ev.explanation}
                  </div>
                ))}
              </div>
            </>
          ) : (
            <div className="mp-muted" style={{ fontSize: '13px' }}>
              Load price history or run live research to inspect signal direction, invalidation level, and key drivers.
            </div>
          )}

          <button className="mp-btn" onClick={handleExplainAi} disabled={loading}>
            {t.explainAction}
          </button>
          <button className="mp-btn" onClick={handleExportMdReport}>
            {t.exportReport}
          </button>
        </aside>
      </div>

      {showShortcuts && (
        <div
          role="dialog"
          aria-modal="true"
          aria-label="Keyboard Shortcuts"
          style={{
            position: 'fixed',
            inset: 0,
            background: 'rgba(17,24,39,0.45)',
            display: 'grid',
            placeItems: 'center',
            zIndex: 50,
          }}
        >
          <div className="mp-card" style={{ width: '360px' }}>
            <strong>Keyboard Shortcuts</strong>
            <ul style={{ fontSize: '13px', paddingLeft: '18px' }}>
              <li><code>/</code> — Focus symbol search</li>
              <li><code>?</code> — Toggle shortcuts modal</li>
              <li><code>Tab</code> — Navigate controls with visible focus ring</li>
            </ul>
            <button className="mp-btn mp-btn-primary" onClick={() => setShowShortcuts(false)}>
              Close
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
