import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { AiAnalystsPanel } from './components/AiAnalystsPanel';
import { BacktestPanel } from './components/BacktestPanel';
import { BentoGrid } from './components/BentoGrid';
import { ChartWorkspace, PlanOverlay } from './components/ChartWorkspace';
import { CommandBar } from './components/CommandBar';
import { ComparePanel } from './components/ComparePanel';
import { ConceptHelpButton } from './components/ConceptHelpButton';
import { DisclaimerNote } from './components/DisclaimerNote';
import { ForecastCard } from './components/ForecastCard';
import { JournalPanel } from './components/JournalPanel';
import { ScreenerPanel } from './components/ScreenerPanel';
import { SettingsPanel } from './components/SettingsPanel';
import type { ParsedCommand } from './utils/commandParser';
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
  ForecastReport,
  ForecastWithEvaluation,
  ForexM5Report,
  FundamentalSnapshot,
  GroundedExplanation,
  IdxMarketStatus,
  Instrument,
  isTauriRuntime,
  JournalTrackRecord,
  LiveKlinePush,
  LiveQuote,
  ManualPosition,
  ModelCard,
  OllamaHealth,
  OrderBookBundle,
  ProviderStatus,
  RecommendationWithEval,
  ScreenerRow,
  Signal,
  StoredNewsSentiment,
  SupportResistanceCluster,
} from './ipc';

type NavTab =
  | 'markets'
  | 'terminal'
  | 'chart'
  | 'screener'
  | 'fundamentals'
  | 'flow'
  | 'cryptofx'
  | 'compare'
  | 'sentiment'
  | 'backtest'
  | 'journal'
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
    case 'terminal':
      return <svg {...common}><rect x="2" y="2.5" width="5" height="5" rx="1" /><rect x="9" y="2.5" width="5" height="5" rx="1" /><rect x="2" y="9" width="12" height="4.5" rx="1" /></svg>;
    case 'compare':
      return <svg {...common}><path d="M3 11l3.5-4 3 2.5L13 5M3 5l3.5 3.5L10 6l3 4" /></svg>;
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
    case 'journal':
      return <svg {...common}><rect x="2.5" y="4" width="11" height="8.5" rx="1.5" /><path d="M5 7.5h6M5 10h4" /></svg>;
    case 'ai':
      return <svg {...common}><path d="M3 4.5h10v6.5H7l-3 2v-2H3z" /></svg>;
    case 'settings':
      return <svg {...common}><circle cx="8" cy="8" r="2.2" /><path d="M8 2.5v1.3M8 12.2v1.3M2.5 8h1.3M12.2 8h1.3" /></svg>;
  }
}

export function App() {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [locale, setLocale] = useState<Locale>('en');
  const [tab, setTab] = useState<NavTab>('chart');
  const [compact, setCompact] = useState(false);
  const [search, setSearch] = useState('');
  const [assetFilter, setAssetFilter] = useState<'all' | 'equity' | 'crypto' | 'fx'>('all');
  const [searchOpen, setSearchOpen] = useState(false);
  const [searchResults, setSearchResults] = useState<Instrument[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchError, setSearchError] = useState(false);
  const [searchLimit, setSearchLimit] = useState(40);
  const [interval, setInterval] = useState('1d');
  const [rangeCode, setRangeCode] = useState('6M');
  const [rangeTrigger, setRangeTrigger] = useState(0);
  const rangeCodeRef = useRef(rangeCode);
  rangeCodeRef.current = rangeCode;
  const [showShortcuts, setShowShortcuts] = useState(false);
  const [inspectorOpen, setInspectorOpen] = useState(true);
  const [inspectorWidth, setInspectorWidth] = useState(320);
  const [inspectorTab, setInspectorTab] = useState<'technical' | 'fundamental' | 'flow' | 'ai'>('technical');
  const activeReqSeqRef = useRef(0);

  const [instruments, setInstruments] = useState<Instrument[]>([]);
  const [selectedKey, setSelectedKey] = useState<string>('BINANCE:BTCUSDT:crypto:USDT');
  const [liveQuote, setLiveQuote] = useState<LiveQuote | null>(null);
  const [bars, setBars] = useState<Bar[]>([]);
  const [indicators, setIndicators] = useState<Record<string, Array<number | null>>>({});
  const [patterns, setPatterns] = useState<DetectedPattern[]>([]);
  const [clusters, setClusters] = useState<SupportResistanceCluster[]>([]);
  const [screener, setScreener] = useState<{ interval: string; rows: ScreenerRow[] } | null>(null);
  const [screening, setScreening] = useState(false);
  const [screenMarket, setScreenMarket] = useState('all');
  const [screenSort, setScreenSort] = useState('gainers');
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
  const [newsSentiment, setNewsSentiment] = useState<StoredNewsSentiment[]>([]);
  const [newsBusy, setNewsBusy] = useState(false);
  const [backtest, setBacktest] = useState<BacktestReport | null>(null);
  const [mlCard, setMlCard] = useState<ModelCard | null>(null);
  const [mlBusy, setMlBusy] = useState(false);
  const [forecastHorizon, setForecastHorizon] = useState<7 | 20>(7);
  const [forecast, setForecast] = useState<ForecastReport | null>(null);
  const [forecastLedger, setForecastLedger] = useState<ForecastWithEvaluation[]>([]);
  const [forecastBusy, setForecastBusy] = useState(false);
  const [compareInitKeys, setCompareInitKeys] = useState<string[] | undefined>(undefined);
  const [journalTrack, setJournalTrack] = useState<JournalTrackRecord | null>(null);
  const [recommendations, setRecommendations] = useState<RecommendationWithEval[]>([]);
  const [manualPositions, setManualPositions] = useState<ManualPosition[]>([]);
  const [idxStatus, setIdxStatus] = useState<IdxMarketStatus | null>(null);
  const [watchlistKeys, setWatchlistKeys] = useState<string[]>([]);
  const [batchQuotes, setBatchQuotes] = useState<Record<string, LiveQuote>>({});
  const [labsOpen, setLabsOpen] = useState(false);
  const [labsBacktest, setLabsBacktest] = useState(true);
  const [labsSentiment, setLabsSentiment] = useState(true);
  const freshSessionKeysRef = useRef<Record<string, boolean>>({});
  const [cachedStaleMsg, setCachedStaleMsg] = useState<string | null>(null);
  const [streamState, setStreamState] = useState<'idle' | 'live_stream' | 'gap_recovered' | 'polled'>('idle');
  const [refreshMinutes, setRefreshMinutes] = useState<0 | 5 | 15>(() => {
    try {
      const saved = Number(localStorage.getItem('mp_refresh_min') ?? '0');
      return saved === 5 || saved === 15 ? saved : 0;
    } catch {
      return 0;
    }
  });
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
  const [manSide, setManSide] = useState<'long' | 'short'>('long');
  const [manEntry, setManEntry] = useState('6100');
  const [manQty, setManQty] = useState('100');
  const [manNotes, setManNotes] = useState('');
  const [closeExitPrices, setCloseExitPrices] = useState<Record<string, string>>({});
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
      const inInput =
        document.activeElement?.tagName === 'INPUT' ||
        document.activeElement?.tagName === 'TEXTAREA' ||
        document.activeElement?.tagName === 'SELECT';
      if (e.key === '?' && !inInput) {
        setShowShortcuts((v) => !v);
      } else if ((e.key === '/' && !inInput) || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k')) {
        e.preventDefault();
        setSearchOpen(true);
        document.getElementById('mp-symbol-search')?.focus();
      } else if (e.key === 'Escape' && searchOpen) {
        setSearchOpen(false);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [searchOpen]);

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
      const [insts, provs, diag, ol, track, recs, positions, wl, idxSt] = await Promise.all([
        api.listInstruments(),
        api.providerStatuses(),
        api.diagnosticsSnapshot(),
        api.ollamaHealth(),
        api.journalTrackRecord().catch(() => null),
        api.listRecommendations(undefined, 50).catch(() => []),
        api.listManualPositions().catch(() => []),
        api.listWatchlist().catch(() => []),
        api.idxMarketStatus().catch(() => null),
      ]);
      setInstruments(insts);
      setProviders(provs);
      setDiagnostics(diag);
      setOllamaHealth(ol);
      setJournalTrack(track);
      setRecommendations(recs);
      setManualPositions(positions);
      setWatchlistKeys(wl);
      setIdxStatus(idxSt);
      const keysToQuote = insts.slice(0, 24).map((i) => canonicalKey(i.id));
      if (keysToQuote.length > 0) {
        api
          .fetchBatchQuotes(keysToQuote)
          .then((quotes) => {
            setBatchQuotes((prev) => {
              const next = { ...prev };
              quotes.forEach((q) => {
                next[canonicalKey(q.instrument_id)] = q;
              });
              return next;
            });
          })
          .catch(() => {});
      }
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

  const loadSymbolData = useCallback(
    async (targetKey = selectedKey, targetIv = interval, targetInst = selectedInstrument) => {
      if (!isTauriRuntime()) return;
      const reqSeq = ++activeReqSeqRef.current;
      setLoading(true);
      setErrorMsg(null);
      setLiveQuote(null);
      try {
        let b = await api.getBars(targetKey, targetIv, 500);
        if (activeReqSeqRef.current !== reqSeq) return;
        const needBackfill = b.length === 0 || ((targetIv === '1w' || targetIv === '1M') && b.length < 60);
        if (needBackfill) {
          const fetchRange = targetIv === '1M' || targetIv === '1w' ? 'All' : rangeCodeRef.current;
          const fetched = await api
            .refreshBarsRange(targetKey, targetIv, fetchRange, 500)
            .catch((error) => {
              if (activeReqSeqRef.current === reqSeq && b.length === 0) setErrorMsg(String(error));
              return [];
            });
          if (activeReqSeqRef.current !== reqSeq) return;
          if (fetched.length > 0) {
            freshSessionKeysRef.current[`${targetKey}:${targetIv}`] = true;
            const canonicalBars = await api.getBars(targetKey, targetIv, 500).catch(() => fetched);
            if (activeReqSeqRef.current !== reqSeq) return;
            if (canonicalBars.length >= fetched.length) b = canonicalBars;
            else b = fetched;
          }
        }
        setBars(b);
        if (b.length > 0 && !freshSessionKeysRef.current[`${targetKey}:${targetIv}`]) {
          const lastTs = b[b.length - 1].close_ts;
          setCachedStaleMsg(`Cached (as of ${new Date(lastTs).toISOString()}) — Stale until refreshed`);
        } else {
          setCachedStaleMsg(null);
        }

        // Fetch live quote concurrently without blocking chart bars
        api
          .fetchLiveQuote(targetKey)
          .then((q) => {
            if (activeReqSeqRef.current === reqSeq) setLiveQuote(q);
          })
          .catch(() => {});

        if (b.length > 0) {
          const [ind, patRes, sig] = await Promise.all([
            api.calculateIndicators(targetKey, targetIv),
            api.detectPatterns(targetKey, targetIv),
            api.evaluateSignal(targetKey, targetIv).catch(() => null),
          ]);
          if (activeReqSeqRef.current !== reqSeq) return;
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

        const obOrFlowNews = api.listNewsSentiment(targetKey, 20).catch(() => []);
        if (targetInst.id.asset_class === 'equity' || targetInst.id.asset_class === 'index') {
          const [funds, fl, cachedNews] = await Promise.all([
            api.getFundamentals(targetKey, 123_275_000_000).catch(() => []),
            api.getBrokerFlow(targetKey).catch(() => null),
            obOrFlowNews,
          ]);
          if (activeReqSeqRef.current !== reqSeq) return;
          setFundamentals(funds);
          setBrokerFlow(fl);
          setOrderBook(null);
          setNewsSentiment(cachedNews);
        } else if (targetInst.id.asset_class === 'crypto') {
          const [ob, cachedNews] = await Promise.all([
            api.getOrderBook(targetKey).catch(() => null),
            obOrFlowNews,
          ]);
          if (activeReqSeqRef.current !== reqSeq) return;
          setOrderBook(ob);
          setFundamentals([]);
          setBrokerFlow(null);
          setNewsSentiment(cachedNews);
        } else {
          const cachedNews = await obOrFlowNews;
          if (activeReqSeqRef.current !== reqSeq) return;
          setFundamentals([]);
          setBrokerFlow(null);
          setOrderBook(null);
          setNewsSentiment(cachedNews);
        }
      } catch (err) {
        if (activeReqSeqRef.current === reqSeq) setErrorMsg(String(err));
      } finally {
        if (activeReqSeqRef.current === reqSeq) setLoading(false);
      }
    },
    [selectedKey, interval, selectedInstrument]
  );

  useEffect(() => {
    loadSymbolData();
  }, [loadSymbolData]);

  // Debounced live provider search for global symbol lookup
  useEffect(() => {
    const q = search.trim();
    setSearching(false);
    setSearchError(false);
    setSearchLimit(40);
    if (!searchOpen) {
      setSearchResults([]);
      return;
    }
    const localMatches = instruments.filter(
      (i) =>
        (assetFilter === 'all' || i.id.asset_class === assetFilter || (assetFilter === 'equity' && i.id.asset_class === 'index')) &&
        (!q || i.id.symbol.toLowerCase().includes(q.toLowerCase()) || i.name.toLowerCase().includes(q.toLowerCase()))
    );
    if (!isTauriRuntime()) {
      setSearchResults(localMatches);
      return;
    }
    let cancelled = false;
    setSearchResults([]);
    setSearching(true);
    const timer = window.setTimeout(async () => {
      try {
        const ac = assetFilter === 'all' ? undefined : assetFilter;
        const found = await api.searchInstruments(q, ac);
        if (!cancelled) setSearchResults(found);
      } catch {
        if (!cancelled) {
          setSearchResults(localMatches);
          setSearchError(true);
        }
      } finally {
        if (!cancelled) setSearching(false);
      }
    }, 220);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [search, searchOpen, assetFilter, instruments]);

  // Live Binance WebSocket kline stream + REST polling fallback for non-Binance or disconnected crypto
  useEffect(() => {
    if (!isTauriRuntime() || selectedInstrument.id.asset_class !== 'crypto') {
      setStreamState('idle');
      return;
    }
    const reqKey = selectedKey;
    const reqIv = interval;
    const useBinanceWs = selectedInstrument.id.venue === 'BINANCE';
    let disposed = false;
    let unlisten: (() => void) | null = null;
    let wsActive = false;
    setStreamState(useBinanceWs ? 'idle' : 'polled');

    if (useBinanceWs) {
      import('@tauri-apps/api/event')
        .then(async ({ listen }) => {
          if (disposed) return;
          unlisten = await listen<LiveKlinePush>('market:kline-update', (ev) => {
            if (disposed) return;
            const p = ev.payload;
            if (!p || p.instrument_key !== reqKey || p.interval !== reqIv) return;
            wsActive = true;
            setStreamState(p.stream_state === 'gap_recovered' ? 'gap_recovered' : 'live_stream');
            freshSessionKeysRef.current[`${reqKey}:${reqIv}`] = true;
            setCachedStaleMsg(null);
            setBars((prev) => {
              const idx = prev.findIndex((b) => b.open_ts === p.bar.open_ts);
              const next = idx >= 0 ? [...prev.slice(0, idx), p.bar, ...prev.slice(idx + 1)] : [...prev, p.bar];
              next.sort((a, b) => a.open_ts - b.open_ts);
              return next.slice(-500);
            });
            setLiveQuote((prev) => ({
              instrument_id: p.bar.instrument_id,
              price: Number(p.bar.close),
              change_pct: prev && canonicalKey(prev.instrument_id) === reqKey ? prev.change_pct : null,
              bid: prev?.bid ?? null,
              ask: prev?.ask ?? null,
              volume_24h: prev?.volume_24h ?? null,
              provider_id: p.bar.provider_id,
              market_state: p.stream_state === 'gap_recovered' ? 'Gap recovered' : 'Live stream',
              as_of_ts: p.event_ts,
              retrieved_ts: p.bar.received_ts,
            }));
          });
          if (!disposed) {
            await api.startCryptoStream(reqKey, reqIv);
          }
        })
        .catch(() => {
          if (!disposed) setStreamState('polled');
        });
    }

    const timer = window.setInterval(async () => {
      if (useBinanceWs && wsActive) return;
      try {
        const q = await api.fetchLiveQuote(reqKey);
        if (!disposed && canonicalKey(q.instrument_id) === reqKey) {
          setLiveQuote({ ...q, market_state: useBinanceWs ? 'Polled' : q.market_state });
          if (useBinanceWs) setStreamState('polled');
        }
      } catch {
        // ignore transient poll failures
      }
    }, 5000);

    return () => {
      disposed = true;
      window.clearInterval(timer);
      if (unlisten) {
        try {
          void Promise.resolve(unlisten()).catch(() => {});
        } catch {
          // ignore unmount listener cleanup error
        }
      }
      if (useBinanceWs) {
        void api.stopCryptoStream().catch(() => {});
      }
    };
  }, [selectedKey, interval, selectedInstrument.id.asset_class, selectedInstrument.id.venue]);

  const handleSelectInstrument = useCallback(async (inst: Instrument, openChart = true) => {
    const key = canonicalKey(inst.id);
    setSearchOpen(false);
    setEquityReport(null);
    setCryptoFlow(null);
    setForexM5(null);
    setBars([]);
    setIndicators({});
    setPatterns([]);
    setClusters([]);
    setSignal(null);
    setLiveQuote(null);
    setNewsSentiment([]);
    setMlCard(null);
    if (isTauriRuntime()) {
      try {
        await api.ensureInstrument(inst);
        setInstruments((prev) => (prev.some((x) => canonicalKey(x.id) === key) ? prev : [...prev, inst]));
      } catch {
        // already seeded or preview
      }
    }
    setSelectedKey(key);
    if (openChart) setTab('chart');
  }, []);

  const handleRefreshFeed = useCallback(async () => {
    const reqSeq = ++activeReqSeqRef.current;
    const targetKey = selectedKey;
    const targetIv = interval;
    setLoading(true);
    setErrorMsg(null);
    try {
      const fetchRange = rangeCode === 'All' || rangeCode === '1Y' ? rangeCode : '1Y';
      const fetched = await api.refreshBarsRange(targetKey, targetIv, fetchRange, 500);
      if (activeReqSeqRef.current !== reqSeq) return;
      setBars(fetched);
      freshSessionKeysRef.current[`${targetKey}:${targetIv}`] = true;
      setCachedStaleMsg(null);
      setStatusMsg(`Fetched ${fetched.length} authorized bars (${rangeCode}) for ${selectedInstrument.id.symbol}.`);
      api
        .fetchBatchQuotes(instruments.slice(0, 24).map((i) => canonicalKey(i.id)))
        .then((quotes) => {
          setBatchQuotes((prev) => {
            const next = { ...prev };
            quotes.forEach((q) => {
              next[canonicalKey(q.instrument_id)] = q;
            });
            return next;
          });
        })
        .catch(() => {});
      await loadSymbolData(targetKey, targetIv, selectedInstrument);
    } catch (err) {
      if (activeReqSeqRef.current === reqSeq) setErrorMsg(String(err));
    } finally {
      if (activeReqSeqRef.current === reqSeq) setLoading(false);
    }
  }, [selectedKey, interval, rangeCode, selectedInstrument, instruments, loadSymbolData]);

  const handleRangeChange = useCallback(
    async (nextRange: string) => {
      setRangeCode(nextRange);
      setRangeTrigger((n) => n + 1);
      if (!isTauriRuntime()) return;
      const reqSeq = ++activeReqSeqRef.current;
      const targetKey = selectedKey;
      const targetIv = interval;
      setLoading(true);
      setErrorMsg(null);
      try {
        // Fetch at least 1Y (or full range when requested) so indicators/patterns stay warm when zooming to 1M/5D/1D
        const fetchRange = nextRange === 'All' || nextRange === '1Y' ? nextRange : '1Y';
        await api.refreshBarsRange(targetKey, targetIv, fetchRange, 500).catch(() => []);
        if (activeReqSeqRef.current !== reqSeq) return;
        const canonicalBars = await api.getBars(targetKey, targetIv, 500);
        if (activeReqSeqRef.current !== reqSeq) return;
        setBars(canonicalBars);
        freshSessionKeysRef.current[`${targetKey}:${targetIv}`] = true;
        setCachedStaleMsg(null);
        if (canonicalBars.length > 0) {
          const [ind, patRes, sig] = await Promise.all([
            api.calculateIndicators(targetKey, targetIv),
            api.detectPatterns(targetKey, targetIv),
            api.evaluateSignal(targetKey, targetIv).catch(() => null),
          ]);
          if (activeReqSeqRef.current !== reqSeq) return;
          setIndicators(ind);
          setPatterns(patRes[0]);
          setClusters(patRes[1]);
          setSignal(sig);
        }
      } catch (err) {
        if (activeReqSeqRef.current === reqSeq) setErrorMsg(String(err));
      } finally {
        if (activeReqSeqRef.current === reqSeq) setLoading(false);
      }
    },
    [selectedKey, interval]
  );

  useEffect(() => {
    if (refreshMinutes === 0 || !isTauriRuntime()) return;
    const id = window.setInterval(() => {
      void handleRefreshFeed();
    }, refreshMinutes * 60_000);
    return () => window.clearInterval(id);
  }, [refreshMinutes, handleRefreshFeed]);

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

  const screenSnapshot = screener?.interval === interval ? screener.rows : null;
  const screenerRows = (screenSnapshot ?? []).filter(({ instrument_id: id }) =>
    screenMarket === 'all' || id.asset_class === screenMarket ||
    (screenMarket === 'equity' && id.asset_class === 'index')
  ).sort((a, b) => {
    if (screenSort === 'volume') return (b.relative_volume ?? -1) - (a.relative_volume ?? -1);
    if ((a.change_comparable === false) !== (b.change_comparable === false)) {
      return a.change_comparable === false ? 1 : -1;
    }
    if (screenSort === 'losers') return a.change_pct - b.change_pct;
    return b.change_pct - a.change_pct;
  });
  const handleRunScreener = async () => {
    setErrorMsg(null);
    setScreening(true);
    try {
      setScreener({ interval, rows: await api.screenInstruments(interval) });
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setScreening(false);
    }
  };

  const handleRunBacktest = async () => {
    setErrorMsg(null);
    try {
      const rep = await api.runBacktest(selectedKey, interval);
      setBacktest(rep);
      setStatusMsg(`Historical test completed (${rep.trades.length} historical entries).`);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleEvaluateMlBaseline = async () => {
    const reqKey = selectedKey;
    const reqIv = interval;
    setErrorMsg(null);
    setMlBusy(true);
    try {
      const card = await api.trainEvalMlBaseline(reqKey, reqIv);
      if (reqKey === selectedKey && reqIv === interval) {
        setMlCard(card);
        setStatusMsg(`Evaluated ${card.model_name} (${card.train_samples} train / ${card.test_samples} test, ${card.embargo_bars} purged).`);
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setMlBusy(false);
    }
  };

  const handleRefreshSentiment = async () => {
    const reqKey = selectedKey;
    setErrorMsg(null);
    setNewsBusy(true);
    try {
      const [newsRes, fngRes] = await Promise.allSettled([
        api.refreshNewsSentiment(reqKey),
        api.getFearAndGreed(),
      ]);
      if (newsRes.status === 'fulfilled' && reqKey === selectedKey) {
        setNewsSentiment(newsRes.value);
      }
      if (fngRes.status === 'fulfilled') {
        setFng(fngRes.value);
      }
      if (newsRes.status === 'rejected' && fngRes.status === 'rejected') {
        setErrorMsg(String(newsRes.reason));
      } else {
        const count = newsRes.status === 'fulfilled' ? newsRes.value.length : 0;
        setStatusMsg(`Loaded ${count} sourced headline(s) for ${selectedInstrument.id.symbol}.`);
      }
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setNewsBusy(false);
    }
  };

  const refreshJournalState = async () => {
    const [track, recs, positions] = await Promise.all([
      api.journalTrackRecord(),
      api.listRecommendations(undefined, 50),
      api.listManualPositions(),
    ]);
    setJournalTrack(track);
    setRecommendations(recs);
    setManualPositions(positions);
  };

  const handleEvaluateJournal = async () => {
    setErrorMsg(null);
    try {
      await api.evaluateJournal(120);
      await refreshJournalState();
      setStatusMsg('Recommendation Journal evaluated against recorded subsequent price history.');
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleAddManualPosition = async (e: React.FormEvent) => {
    e.preventDefault();
    setErrorMsg(null);
    try {
      const id = await api.addManualPosition(
        selectedKey,
        manSide,
        Number(manEntry),
        Number(manQty),
        manNotes
      );
      setManNotes('');
      await refreshJournalState();
      setStatusMsg(`Logged manual position note ${id} (no order routed).`);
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

  const handleRunForecast = async (horizonOverride?: 7 | 20) => {
    const h = horizonOverride ?? forecastHorizon;
    setForecastBusy(true);
    setErrorMsg(null);
    try {
      const rep = await api.runForecast(selectedKey, h, true);
      setForecast(rep);
      const ledger = await api.scoreMaturedForecasts(selectedKey);
      setForecastLedger(ledger);
      setStatusMsg(`${selectedInstrument.id.symbol} ${h}D forecast: ${rep.status_label}`);
    } catch (err) {
      setErrorMsg(String(err));
    } finally {
      setForecastBusy(false);
    }
  };

  const handleScoreForecastLedger = async () => {
    setErrorMsg(null);
    try {
      const ledger = await api.scoreMaturedForecasts(selectedKey);
      setForecastLedger(ledger);
    } catch (err) {
      setErrorMsg(String(err));
    }
  };

  const handleTerminalCommand = async (parsed: ParsedCommand, matched?: Instrument) => {
    if (matched) {
      await handleSelectInstrument(matched, parsed.mnemonic === 'GP' || parsed.mnemonic === 'DES');
    }
    switch (parsed.mnemonic) {
      case 'GP':
        setTab('chart');
        break;
      case 'DES':
        setTab('terminal');
        break;
      case 'N':
        setLabsOpen(true);
        setTab('sentiment');
        break;
      case 'FA':
        setTab('fundamentals');
        break;
      case 'BT':
        setLabsOpen(true);
        setTab('backtest');
        break;
      case 'FC': {
        const h: 7 | 20 = parsed.arg?.trim() === '20' ? 20 : 7;
        setForecastHorizon(h);
        setTab('terminal');
        break;
      }
      case 'CMP': {
        if (parsed.compareSymbols.length > 0) {
          const keys = parsed.compareSymbols
            .map((sym) => instruments.find((i) => i.id.symbol.toUpperCase() === sym))
            .filter((i): i is Instrument => Boolean(i))
            .map((i) => canonicalKey(i.id));
          if (keys.length > 0) setCompareInitKeys(keys);
        }
        setLabsOpen(true);
        setTab('compare');
        break;
      }
      case 'SCR':
        setTab('screener');
        break;
      case 'AI':
        setLabsOpen(true);
        setTab('ai');
        break;
    }
    setStatusMsg(`Executed command: ${parsed.raw}`);
  };

  const filteredInstruments = useMemo(() => {
    const q = search.trim().toLowerCase();
    return instruments.filter((i) => {
      const classMatch =
        assetFilter === 'all' ||
        i.id.asset_class === assetFilter ||
        (assetFilter === 'equity' && i.id.asset_class === 'index');
      const queryMatch =
        !q || i.id.symbol.toLowerCase().includes(q) || i.name.toLowerCase().includes(q);
      return classMatch && queryMatch;
    });
  }, [instruments, search, assetFilter]);

  const primaryNavItems: Array<{ id: NavTab; label: string }> = [
    { id: 'terminal', label: 'Terminal' },
    { id: 'chart', label: t.navChart },
    { id: 'markets', label: t.navMarkets },
    { id: 'screener', label: t.navScreener },
    { id: 'fundamentals', label: t.navFundamentals },
    { id: 'flow', label: t.navFlow },
    { id: 'cryptofx', label: t.navCryptoFx },
    { id: 'settings', label: t.navSettings },
  ];

  const labsNavItems: Array<{ id: NavTab; label: string }> = [
    { id: 'compare', label: 'Compare' },
    { id: 'journal', label: t.navJournal },
    ...(labsBacktest ? [{ id: 'backtest' as NavTab, label: t.navBacktest }] : []),
    ...(labsSentiment ? [{ id: 'sentiment' as NavTab, label: t.navSentiment }] : []),
    { id: 'ai', label: t.navAi },
  ];

  const lastBar = bars[bars.length - 1];

  const dataStateChip = useMemo(() => {
    if (!isTauriRuntime()) {
      return {
        label: 'Offline preview',
        dotColor: 'var(--mp-warning)',
        title: `${selectedInstrument.id.symbol} · ${selectedInstrument.timezone} — Preview mode; launch the desktop app for live feeds`,
      };
    }
    if (cachedStaleMsg) {
      return {
        label: 'Cached',
        dotColor: 'var(--mp-warning)',
        title: `${selectedInstrument.id.symbol} · ${selectedInstrument.timezone} — ${cachedStaleMsg}`,
      };
    }
    if (
      selectedInstrument.id.asset_class === 'equity' &&
      idxStatus?.session_state?.toLowerCase().includes('closed')
    ) {
      return {
        label: 'Market Closed',
        dotColor: 'var(--mp-accent)',
        title: `${selectedInstrument.id.symbol} · IDX ${idxStatus.wib_date} ${idxStatus.wib_time}`,
      };
    }
    if (liveQuote) {
      return {
        label: 'Live',
        dotColor: 'var(--mp-up)',
        title: `${selectedInstrument.id.symbol} · ${selectedInstrument.timezone} · Provider: ${liveQuote.provider_id}`,
      };
    }
    if (bars.length > 0) {
      return {
        label: 'Delayed',
        dotColor: 'var(--mp-accent)',
        title: `${selectedInstrument.id.symbol} · ${selectedInstrument.timezone} · Source: ${bars[bars.length - 1]?.provider_id ?? 'cached'}`,
      };
    }
    return {
      label: 'Ready',
      dotColor: 'var(--mp-accent)',
      title: `${selectedInstrument.id.symbol} · ${selectedInstrument.timezone} — Click Refresh Prices to load market data`,
    };
  }, [bars, cachedStaleMsg, idxStatus, liveQuote, selectedInstrument.id.asset_class, selectedInstrument.id.symbol, selectedInstrument.timezone]);

  const activePlan = useMemo<PlanOverlay | null>(() => {
    const activeSym = selectedInstrument.id.symbol.toUpperCase();
    if (forexM5 && (forexM5.instrument_key === selectedKey || activeSym === 'USDJPY' || activeSym === 'EURUSD')) {
      const watch =
        forexM5.setup.direction.includes('Neutral') || forexM5.setup.direction.includes('Hold');
      return {
        entryLow: forexM5.setup.entry_price,
        entryHigh: forexM5.setup.entry_price,
        stop: forexM5.setup.stop_loss,
        tp1: forexM5.setup.take_profit_1,
        tp2: forexM5.setup.take_profit_2,
        isWatchOnly: watch,
      };
    }
    if (cryptoFlow && cryptoFlow.symbol.toUpperCase() === activeSym) {
      return {
        entryLow: cryptoFlow.setup.entry_zone_low,
        entryHigh: cryptoFlow.setup.entry_zone_high,
        stop: cryptoFlow.setup.stop_loss,
        tp1: cryptoFlow.setup.take_profit_1,
        tp2: cryptoFlow.setup.take_profit_2,
        isWatchOnly: Boolean(cryptoFlow.setup.is_watch_only),
      };
    }
    if (equityReport && (equityReport.instrument_key === selectedKey || equityReport.symbol.toUpperCase() === activeSym)) {
      return {
        entryLow: equityReport.setup.entry_zone_low,
        entryHigh: equityReport.setup.entry_zone_high,
        stop: equityReport.setup.stop_loss,
        tp1: equityReport.setup.target_1,
        tp2: equityReport.setup.target_2,
        isWatchOnly: Boolean(equityReport.setup.is_watch_only),
      };
    }
    return null;
  }, [cryptoFlow, equityReport, forexM5, selectedInstrument.id.symbol, selectedKey]);

  const liveInspector = useMemo(() => {
    const activeSym = selectedInstrument.id.symbol.toUpperCase();
    if (forexM5 && (forexM5.instrument_key === selectedKey || activeSym === 'USDJPY' || activeSym === 'EURUSD')) {
      const dir = forexM5.setup.direction;
      const isWatchOnly = dir.includes('Neutral') || dir.includes('Hold');
      const badgeClass = dir === 'Long' ? 'mp-badge-up' : dir === 'Short' ? 'mp-badge-down' : 'mp-badge-amber';
      const spreadNote = forexM5.setup.observed_spread_pips !== null
        ? `${forexM5.setup.observed_spread_pips.toFixed(1)} pip observed spread`
        : 'Spread N/A on public M5';
      const digits = forexM5.setup.pair.includes('JPY') ? 3 : 5;
      return {
        badgeClass,
        isWatchOnly,
        label: `${forexM5.setup.pair} ${dir.toUpperCase()} (${(forexM5.setup.confidence * 100).toFixed(0)}%) · M5`,
        summary: `M5 close ${forexM5.setup.last_close.toFixed(digits)} across ${forexM5.bars_count} bars (${spreadNote}).`,
        entry: forexM5.setup.entry_price.toFixed(digits),
        invalidation: `${forexM5.setup.stop_loss.toFixed(digits)} (${forexM5.setup.stop_pips.toFixed(1)}p)`,
        targets: `${forexM5.setup.take_profit_1.toFixed(digits)} / ${forexM5.setup.take_profit_2.toFixed(digits)}`,
        drivers: forexM5.setup.reasoning.slice(0, 3),
        context: `M5 FX replay · ${forexM5.bars_count} bars`,
        warnings: isWatchOnly ? ['Neutral FX bias — wait for directional M5 confirmation before acting.'] : [],
      };
    }
    if (cryptoFlow && cryptoFlow.symbol.toUpperCase() === activeSym) {
      const dir = cryptoFlow.setup.direction;
      const isWatchOnly = Boolean(cryptoFlow.setup.is_watch_only) || dir.includes('Neutral');
      const badgeClass = dir.includes('Long') ? 'mp-badge-up' : dir.includes('Short') ? 'mp-badge-down' : 'mp-badge-amber';
      return {
        badgeClass,
        isWatchOnly,
        label: `${cryptoFlow.symbol} ${dir.toUpperCase()} (${(cryptoFlow.setup.confidence * 100).toFixed(0)}%) · Flow`,
        summary: `${cryptoFlow.wyckoff_phase} · Spot CVD ${cryptoFlow.cvd_bias} (${cryptoFlow.trade_count} trades).`,
        entry: `${cryptoFlow.setup.entry_zone_low.toFixed(2)} – ${cryptoFlow.setup.entry_zone_high.toFixed(2)}`,
        invalidation: `${cryptoFlow.setup.stop_loss.toFixed(2)} USDT`,
        targets: `${cryptoFlow.setup.take_profit_1.toFixed(2)} / ${cryptoFlow.setup.take_profit_2.toFixed(2)}`,
        drivers: cryptoFlow.setup.reasoning.slice(0, 3),
        context: `Wyckoff: ${cryptoFlow.wyckoff_phase} · CVD ${cryptoFlow.cvd_bias}`,
        warnings: cryptoFlow.setup.warnings ?? [],
      };
    }
    if (equityReport && (equityReport.instrument_key === selectedKey || equityReport.symbol.toUpperCase() === activeSym)) {
      const sig = equityReport.setup.signal;
      const isWatchOnly = Boolean(equityReport.setup.is_watch_only) || sig === 'Hold';
      const badgeClass = sig === 'Buy' ? 'mp-badge-up' : sig === 'Sell' ? 'mp-badge-down' : 'mp-badge-amber';
      return {
        badgeClass,
        isWatchOnly,
        label: `${equityReport.symbol} ${sig.toUpperCase()} (${(equityReport.setup.confidence * 100).toFixed(0)}%) · IDX`,
        summary: `Closes at ${equityReport.latest_close.toLocaleString()} IDR (${equityReport.as_of_date}). Fundamentals ${equityReport.rating.rating} (${equityReport.rating.composite_score.toFixed(0)}/100).`,
        entry: `${equityReport.setup.entry_zone_low.toLocaleString()} – ${equityReport.setup.entry_zone_high.toLocaleString()}`,
        invalidation: `${equityReport.setup.stop_loss.toLocaleString()} IDR`,
        targets: `${equityReport.setup.target_1.toLocaleString()} / ${equityReport.setup.target_2.toLocaleString()}`,
        drivers: equityReport.setup.reasoning.slice(0, 3),
        context: `60% Technical / 40% Fundamental (${equityReport.rating.rating})`,
        warnings: equityReport.setup.warnings ?? [],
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
        <span className="mp-brand">{t.appName}</span>
        <CommandBar instruments={instruments} onExecute={(p, m) => void handleTerminalCommand(p, m)} />
        <div style={{ position: 'relative', flexShrink: 0 }}>
          <input
            id="mp-symbol-search"
            aria-label="Search any symbol"
            className="mp-input"
            placeholder="Search symbol (/)"
            value={search}
            onFocus={() => setSearchOpen(true)}
            onChange={(e) => {
              setSearch(e.target.value);
              setSearchOpen(true);
            }}
            style={{ width: '175px' }}
          />
          {searchOpen && (
            <div className="mp-search-popover" role="listbox" aria-label="Symbol search results">
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '4px', padding: '2px 4px' }}>
                <div style={{ display: 'flex', gap: '4px' }}>
                  {(['all', 'equity', 'crypto', 'fx'] as const).map((af) => (
                    <button
                      key={af}
                      className={`mp-btn-ghost ${assetFilter === af ? 'mp-btn-primary' : ''}`}
                      onClick={() => setAssetFilter(af)}
                      style={{ minHeight: '24px', padding: '1px 8px', fontSize: '11px' }}
                    >
                      {af === 'all' ? 'All' : af === 'equity' ? 'IDX' : af.toUpperCase()}
                    </button>
                  ))}
                </div>
                <button
                  className="mp-btn-ghost"
                  style={{ minHeight: '24px', padding: '1px 6px', fontSize: '11px' }}
                  onClick={() => setSearchOpen(false)}
                >
                  Esc
                </button>
              </div>
              {searchError && (
                <div className="mp-muted" role="status" style={{ fontSize: '12px', padding: '8px' }}>
                  Provider search unavailable. Check your connection and try again.
                </div>
              )}
              {searching ? (
                <div className="mp-muted" style={{ fontSize: '12px', padding: '8px' }}>Searching providers...</div>
              ) : searchResults.length === 0 && !searchError ? (
                <div className="mp-muted" style={{ fontSize: '12px', padding: '8px' }}>
                  {search.trim() ? 'No symbols match this search.' : 'Search by symbol or name.'}
                </div>
              ) : (
                searchResults.slice(0, searchLimit).map((inst) => (
                  <button
                    key={canonicalKey(inst.id)}
                    className="mp-search-row"
                    onClick={() => void handleSelectInstrument(inst, true)}
                  >
                    <div>
                      <strong>{inst.id.symbol}</strong>{' '}
                      <span className="mp-muted" style={{ fontSize: '12px' }}>{inst.name}</span>
                    </div>
                    <span className="mp-badge mp-badge-blue" style={{ fontSize: '10px' }}>
                      {inst.id.venue} · {inst.id.asset_class.toUpperCase()}
                    </span>
                  </button>
                ))
              )}
              {searchResults.length > searchLimit && (
                <button className="mp-btn" onClick={() => setSearchLimit(limit => limit + 40)}>
                  Show more ({searchResults.length - searchLimit} remaining)
                </button>
              )}
            </div>
          )}
        </div>
        <select
          aria-label="Select Timeframe"
          className="mp-input"
          value={interval}
          onChange={(e) => setInterval(e.target.value)}
          style={{ width: 'auto', flexShrink: 0 }}
        >
          {['1m', '5m', '15m', '30m', '1h', '4h', '1d', '1w', '1M'].map((iv) => (
            <option key={iv} value={iv}>
              {iv}
            </option>
          ))}
        </select>
        <div className="mp-status-group" title={dataStateChip.title}>
          <span className="mp-status-dot" style={{ background: dataStateChip.dotColor }} aria-hidden="true" />
          <span>{selectedInstrument.id.symbol}</span>
          <span className="mp-muted">·</span>
          <span>{dataStateChip.label}</span>
          <span className="mp-muted">·</span>
          <span style={{ color: 'var(--mp-accent)' }}>{t.analysisBadge}</span>
        </div>
        <div className="mp-topbar-utils" role="group" aria-label="Workspace controls">
          <button
            className="mp-btn-ghost"
            onClick={() => setInspectorOpen((v) => !v)}
            aria-pressed={inspectorOpen}
          >
            {inspectorOpen ? 'Hide Inspector' : 'Inspector'}
          </button>
          <button
            className="mp-btn-ghost"
            title="Switch language (EN / ID)"
            onClick={() => setLocale((l) => (l === 'en' ? 'id' : 'en'))}
          >
            {locale.toUpperCase()}
          </button>
          <button
            className="mp-btn-ghost"
            title="Toggle Light / Dark theme"
            onClick={() => setTheme((th) => (th === 'light' ? 'dark' : 'light'))}
          >
            {theme === 'light' ? 'Dark' : 'Light'}
          </button>
          <button className="mp-btn-ghost" onClick={() => setShowShortcuts(true)}>
            {t.shortcuts}
          </button>
        </div>
      </header>

      <div
        className={`mp-body ${compact ? 'compact' : ''}`}
        style={
          !compact && inspectorOpen
            ? { gridTemplateColumns: `220px minmax(0, 1fr) 5px ${inspectorWidth}px` }
            : !compact && !inspectorOpen
            ? { gridTemplateColumns: '220px minmax(0, 1fr)' }
            : compact && inspectorOpen
            ? { gridTemplateColumns: `64px minmax(0, 1fr) 5px ${inspectorWidth}px` }
            : undefined
        }
      >
        <nav className="mp-leftnav" aria-label="Primary navigation">
          {primaryNavItems.map((item) => (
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
          <button
            className="mp-nav-btn"
            aria-expanded={labsOpen}
            title="More / Labs"
            onClick={() => setLabsOpen((v) => !v)}
            style={{ justifyContent: compact ? 'center' : 'space-between', opacity: 0.9 }}
          >
            <span style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
              <NavIcon id="backtest" />
              {!compact && <span>More / Labs</span>}
            </span>
            {!compact && <span style={{ fontSize: '10px' }}>{labsOpen ? '▾' : '▸'}</span>}
          </button>
          {labsOpen &&
            labsNavItems.map((item) => (
              <button
                key={item.id}
                className="mp-nav-btn"
                aria-current={tab === item.id ? 'page' : undefined}
                title={item.label}
                onClick={() => setTab(item.id)}
                style={{
                  justifyContent: compact ? 'center' : 'flex-start',
                  paddingLeft: compact ? undefined : '24px',
                  fontSize: '13px',
                }}
              >
                <NavIcon id={item.id} />
                {!compact && <span>{item.label}</span>}
              </button>
            ))}
          {!compact && (
            <>
              <hr style={{ width: '100%', border: 'none', borderTop: '1px solid var(--mp-border)', margin: '10px 0' }} />
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', padding: '0 8px' }}>
                <span style={{ fontSize: '12px', fontWeight: 600 }} className="mp-muted">
                  {watchlistKeys.length > 0
                    ? `${t.watchlist} (${watchlistKeys.length})`
                    : `Tracked (${filteredInstruments.length})`}
                </span>
                {isTauriRuntime() && (
                  <button
                    className="mp-btn-ghost"
                    style={{ fontSize: '11px', padding: '2px 6px' }}
                    onClick={async () => {
                      await api.upsertWatchlist(selectedKey, watchlistKeys.length);
                      setWatchlistKeys(await api.listWatchlist());
                      setStatusMsg(`Saved ${selectedInstrument.id.symbol} to watchlist.`);
                    }}
                  >
                    +Pin
                  </button>
                )}
              </div>
              <div style={{ display: 'flex', gap: '3px', padding: '0 6px 6px' }}>
                {(['all', 'equity', 'crypto', 'fx'] as const).map((af) => (
                  <button
                    key={af}
                    className={`mp-btn-ghost ${assetFilter === af ? 'mp-btn-primary' : ''}`}
                    onClick={() => setAssetFilter(af)}
                    style={{ minHeight: '24px', padding: '1px 6px', fontSize: '10px', flex: 1 }}
                  >
                    {af === 'all' ? 'All' : af === 'equity' ? 'IDX' : af === 'crypto' ? 'Crypto' : 'FX'}
                  </button>
                ))}
              </div>
              {filteredInstruments.length === 0 ? (
                <div className="mp-muted" style={{ fontSize: '12px', padding: '6px 8px' }}>
                  No saved symbols yet.
                </div>
              ) : (
                filteredInstruments.map((inst) => {
                  const k = canonicalKey(inst.id);
                  const pinned = watchlistKeys.includes(k);
                  const rowQ = (k === selectedKey && liveQuote) ? liveQuote : batchQuotes[k];
                  const pct = rowQ?.change_pct;
                  return (
                    <button
                      key={k}
                      className="mp-nav-btn"
                      aria-current={selectedKey === k ? 'page' : undefined}
                      onClick={() => void handleSelectInstrument(inst, tab === 'chart' || tab === 'markets')}
                      style={{ justifyContent: 'space-between', fontSize: '12px', gap: '4px' }}
                    >
                      <span style={{ fontWeight: 600 }}>{pinned ? `★ ${inst.id.symbol}` : inst.id.symbol}</span>
                      {rowQ ? (
                        <span style={{ display: 'flex', alignItems: 'center', gap: '4px', fontVariantNumeric: 'tabular-nums' }}>
                          <span>{rowQ.price.toLocaleString(undefined, { maximumFractionDigits: rowQ.price < 10 ? 4 : 2 })}</span>
                          {pct !== null && pct !== undefined && (
                            <span className={pct >= 0 ? 'mp-up' : 'mp-down'} style={{ fontSize: '10px' }}>
                              {pct >= 0 ? '▲' : '▼'}{Math.abs(pct).toFixed(1)}%
                            </span>
                          )}
                        </span>
                      ) : (
                        <span className="mp-muted" style={{ fontSize: '11px' }}>{inst.id.venue}</span>
                      )}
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

          {tab === 'terminal' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
              <BentoGrid
                layoutId="sprint2-default"
                tiles={[
                  {
                    id: 'forecast',
                    title: `Quantile Forecast (${selectedInstrument.id.symbol})`,
                    subtitle: `Projected ${forecastHorizon}-day price bounds (10th, 50th, and 90th percentile)`,
                    spanCols: 8,
                    accentToken: 'var(--mp-pastel-lavender)',
                    content: (
                      <ForecastCard
                        symbol={selectedInstrument.id.symbol}
                        horizonDays={forecastHorizon}
                        forecast={forecast}
                        ledger={forecastLedger}
                        busy={forecastBusy}
                        embedded
                        onHorizonChange={(h) => setForecastHorizon(h)}
                        onRunForecast={() => void handleRunForecast()}
                        onScoreLedger={() => void handleScoreForecastLedger()}
                      />
                    ),
                  },
                  {
                    id: 'stats',
                    title: 'Session Overview',
                    subtitle: `${selectedInstrument.name} · ${selectedInstrument.id.venue}`,
                    spanCols: 4,
                    accentToken: 'var(--mp-pastel-blue)',
                    content: (
                      <div style={{ fontSize: '13px', display: 'grid', gap: '8px', fontVariantNumeric: 'tabular-nums' }}>
                        <div><strong>Last Price:</strong> {lastBar ? `${Number(lastBar.close).toLocaleString()} ${selectedInstrument.id.quote_currency}` : 'Not loaded'}</div>
                        <div><strong>Price History:</strong> {bars.length > 0 ? `${bars.length} bars loaded` : 'Not loaded'}</div>
                        <div><strong>Feed Status:</strong> {dataStateChip.label}</div>
                        <details style={{ fontSize: '12px' }}>
                          <summary className="mp-muted" style={{ cursor: 'pointer' }}>{t.technicalDetails}</summary>
                          <div style={{ marginTop: '4px' }}><code>{selectedKey}</code></div>
                        </details>
                        <button type="button" className="mp-btn mp-btn-primary" onClick={() => setTab('chart')}>
                          Open Chart ({selectedInstrument.id.symbol})
                        </button>
                      </div>
                    ),
                  },
                  {
                    id: 'analysts',
                    title: `AI Research Consensus (${selectedInstrument.id.symbol})`,
                    subtitle: 'Synthesizes verified local price, news, and risk metrics without external data sharing',
                    spanCols: 12,
                    accentToken: 'var(--mp-pastel-mint)',
                    content: (
                      <AiAnalystsPanel
                        instrumentKey={selectedKey}
                        symbol={selectedInstrument.id.symbol}
                        ollamaHealth={ollamaHealth}
                        embedded
                      />
                    ),
                  },
                ]}
              />
              <DisclaimerNote context="forecast" compact />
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
                <div className="mp-kpi-card" style={{ borderLeftColor: 'var(--mp-accent)' }}>
                  <div className="mp-label">Research Assistant</div>
                  <div style={{ fontSize: '18px', fontWeight: 700, margin: '6px 0' }}>
                    {ollamaHealth?.model_ready ? ollamaHealth.configured_model : t.modelUnavailable}
                  </div>
                  <div className="mp-muted" style={{ fontSize: '13px' }}>
                    {ollamaHealth?.model_ready ? 'Local model connected' : 'Deterministic analysis stays active; AI narrative requires Ollama'}
                  </div>
                </div>
              </div>

              {(journalTrack || idxStatus) && (
                <div className="mp-card" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
                  <div style={{ fontSize: '13px' }}>
                    <strong>Recommendation Journal Track Record:</strong>{' '}
                    {journalTrack ? (
                      <>
                        {journalTrack.total_logged} logged · {journalTrack.wins}W / {journalTrack.losses}L ·{' '}
                        Hit Rate {journalTrack.hit_rate_pct !== null ? `${journalTrack.hit_rate_pct.toFixed(1)}%` : 'N/A'} ·{' '}
                        Expectancy {journalTrack.expectancy_r !== null ? `${journalTrack.expectancy_r.toFixed(2)}R` : 'N/A'}
                      </>
                    ) : (
                      'Ready to log setups'
                    )}
                    {idxStatus && (
                      <span className="mp-muted" style={{ marginLeft: '12px' }}>
                        IDX ({idxStatus.wib_date} {idxStatus.wib_time}): {idxStatus.session_state}
                      </span>
                    )}
                  </div>
                  <button className="mp-btn" onClick={() => setTab('journal')}>
                    Open {t.navJournal}
                  </button>
                </div>
              )}

              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '10px', gap: '8px', flexWrap: 'wrap' }}>
                  <strong>Watchlist &amp; Tracked Instruments ({filteredInstruments.length})</strong>
                  <button className="mp-btn" onClick={() => setSearchOpen(true)}>
                    + Add Symbol (Ctrl+K)
                  </button>
                </div>
                <table className="mp-table">
                  <thead>
                    <tr>
                      <th>Symbol</th>
                      <th>Class</th>
                      <th>Last Price</th>
                      <th>24h / Session</th>
                      <th>State</th>
                      <th>Action</th>
                    </tr>
                  </thead>
                  <tbody>
                    {filteredInstruments.slice(0, 12).map((inst) => {
                      const k = canonicalKey(inst.id);
                      const rowQ = (k === selectedKey && liveQuote) ? liveQuote : batchQuotes[k];
                      const pct = rowQ?.change_pct;
                      return (
                        <tr key={k}>
                          <td><strong>{inst.id.symbol}</strong> <span className="mp-muted" style={{ fontSize: '11px' }}>{inst.name}</span></td>
                          <td>{inst.id.venue} · {inst.id.asset_class.toUpperCase()}</td>
                          <td style={{ fontVariantNumeric: 'tabular-nums' }}>
                            {rowQ ? rowQ.price.toLocaleString(undefined, { maximumFractionDigits: rowQ.price < 10 ? 4 : 2 }) : '—'}
                          </td>
                          <td className={pct !== null && pct !== undefined ? (pct >= 0 ? 'mp-up' : 'mp-down') : 'mp-muted'}>
                            {pct !== null && pct !== undefined ? `${pct >= 0 ? '▲ +' : '▼ '}${pct.toFixed(2)}%` : '—'}
                          </td>
                          <td>
                            <span className={`mp-badge ${rowQ ? 'mp-badge-up' : 'mp-badge-blue'}`} style={{ fontSize: '10px' }}>
                              {rowQ?.market_state ?? 'READY'}
                            </span>
                          </td>
                          <td>
                            <button className="mp-btn" onClick={() => void handleSelectInstrument(inst, true)}>
                              Chart
                            </button>
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                </table>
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
                        <th>Action</th>
                      </tr>
                    </thead>
                    <tbody>
                      {providers.map((p) => (
                        <tr key={p.id}>
                          <td><strong>{p.name}</strong></td>
                          <td>{p.entitlement}</td>
                          <td>
                            <span className={`mp-badge ${p.healthy ? 'mp-badge-up' : p.configured ? 'mp-badge-amber' : 'mp-badge-down'}`}>
                              {p.healthy ? 'Connected' : p.configured ? 'Ready' : 'Import / Key Needed'}
                            </span>
                          </td>
                          <td>{p.delay_label}</td>
                          <td className="mp-muted">{p.last_error ?? (p.last_latency_ms ? `${p.last_latency_ms}ms` : 'Ready')}</td>
                          <td>
                            <button
                              className="mp-btn"
                              onClick={async () => {
                                try {
                                  const st = await api.testProviderConnection(p.id);
                                  setProviders(await api.providerStatuses());
                                  setStatusMsg(`${st.name}: ${st.healthy ? `OK (${st.last_latency_ms ?? 0}ms)` : st.last_error ?? 'Unavailable'}`);
                                } catch (err) {
                                  setErrorMsg(String(err));
                                }
                              }}
                            >
                              Test Connection
                            </button>
                          </td>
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
              rangeCode={rangeCode}
              rangeTrigger={rangeTrigger}
              bars={bars}
              quote={liveQuote}
              indicators={indicators}
              patterns={patterns}
              clusters={clusters}
              theme={theme}
              loading={loading}
              staleLabel={cachedStaleMsg ?? (streamState === 'gap_recovered' ? 'Stream gap backfilled via REST' : null)}
              planLines={activePlan}
              onIntervalChange={setInterval}
              onRangeChange={(r) => void handleRangeChange(r)}
              onRefresh={handleRefreshFeed}
              onStatusMessage={(m) => setStatusMsg(m)}
            />
          )}

          {tab === 'screener' && (
            <ScreenerPanel
              interval={interval}
              locale={locale}
              screening={screening}
              screenMarket={screenMarket}
              screenSort={screenSort}
              screenSnapshot={screenSnapshot}
              screenerRows={screenerRows}
              instruments={instruments}
              selectedInstrument={selectedInstrument}
              selectedKey={selectedKey}
              alertRulesTitle={t.alertRulesTitle}
              alertRules={alertRules}
              alertTriggers={alertTriggers}
              alertCond={alertCond}
              alertThreshold={alertThreshold}
              onRunScreener={() => void handleRunScreener()}
              onChangeMarket={setScreenMarket}
              onChangeSort={setScreenSort}
              onSelectInstrument={(inst) => void handleSelectInstrument(inst)}
              onChangeAlertCond={setAlertCond}
              onChangeAlertThreshold={setAlertThreshold}
              onSetAlertRules={setAlertRules}
              onSetAlertTriggers={setAlertTriggers}
              onStatusMsg={setStatusMsg}
              onErrorMsg={setErrorMsg}
            />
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
                    <div className="mp-muted" style={{ fontSize: '11px' }}>
                      Sources: {equityReport.price_source} · {equityReport.fundamentals_source} · Retrieved {new Date(equityReport.retrieved_ts).toISOString()} ·
                      {equityReport.idx_session_status ? ` IDX WIB ${equityReport.idx_session_status.wib_time} (${equityReport.idx_session_status.session_state})` : ''} ·
                      Corporate actions logged: {equityReport.corporate_actions_count ?? 0}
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
              <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                <strong>IDX Broker Summary &amp; Accumulation Proxy ({selectedInstrument.id.symbol})</strong>
                <ConceptHelpButton conceptKey="broker_summary" locale={locale} />
              </div>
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
                    <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                      <strong>Crypto Order Flow &amp; Liquidity Zones</strong>
                      <ConceptHelpButton conceptKey="cvd" locale={locale} />
                      <ConceptHelpButton conceptKey="market_maker" locale={locale} />
                    </div>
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
                      <span className="mp-badge mp-badge-blue">{cryptoFlow.spot_venue} · {cryptoFlow.spot_provider}</span>
                      <span className="mp-badge mp-badge-blue">{cryptoFlow.wyckoff_phase}</span>
                      <span className={cryptoFlow.setup.direction === 'Long' ? 'mp-badge mp-badge-up' : cryptoFlow.setup.direction === 'Short' ? 'mp-badge mp-badge-down' : 'mp-badge mp-badge-blue'}>
                        Setup: {cryptoFlow.setup.direction} ({cryptoFlow.setup.risk_reward_1}R / {cryptoFlow.setup.risk_reward_2}R)
                      </span>
                    </div>
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(180px, 1fr))', gap: '8px', fontSize: '13px' }}>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Spot Aggressor CVD ({cryptoFlow.trade_count} trades)</div>
                        <strong>{cryptoFlow.cvd_net !== null ? `${cryptoFlow.cvd_net.toFixed(2)} (${cryptoFlow.cvd_bias})` : 'Unavailable (no executed trades)'}</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Perpetual Futures ({cryptoFlow.derivatives_contract ?? 'N/A'})</div>
                        <strong>OI {cryptoFlow.open_interest?.toLocaleString() ?? 'N/A'} · Funding {cryptoFlow.funding_rate_pct !== null ? `${cryptoFlow.funding_rate_pct.toFixed(4)}%` : 'N/A'} · {cryptoFlow.derivatives_status}</strong>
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
                    <div className="mp-muted" style={{ fontSize: '11px' }}>
                      Retrieved {new Date(cryptoFlow.retrieved_ts).toISOString()} · {cryptoFlow.disclaimer}
                    </div>
                  </div>
                )}
              </div>

              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
                  <div>
                    <strong>Forex 5-Minute Setup &amp; Historical Replay (USD/JPY · EUR/USD)</strong>
                    <div className="mp-muted" style={{ fontSize: '12px' }}>
                      Intraday 5-minute EMA/RSI/MACD/ATR setup plus causal historical replay over live bars.
                    </div>
                  </div>
                  <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
                    {(['FX_REF:USDJPY:fx:JPY', 'FX_REF:EURUSD:fx:USD'] as const).map((fxKey) => (
                      <button
                        key={fxKey}
                        className={fxKey.includes('USDJPY') ? 'mp-btn mp-btn-primary' : 'mp-btn'}
                        disabled={liveBusy}
                        onClick={async () => {
                          setLiveBusy(true);
                          setErrorMsg(null);
                          try {
                            setForexM5(await api.analyzeForexM5Live(fxKey));
                          } catch (err) {
                            setErrorMsg(String(err));
                          } finally {
                            setLiveBusy(false);
                          }
                        }}
                      >
                        {liveBusy ? 'Loading M5…' : `Run ${fxKey.split(':')[1]} M5`}
                      </button>
                    ))}
                  </div>
                </div>
                {forexM5 && (() => {
                  const digits = forexM5.setup.pair.includes('JPY') ? 3 : 5;
                  const spreadLabel = forexM5.setup.observed_spread_pips !== null
                    ? `Observed spread ${forexM5.setup.observed_spread_pips.toFixed(1)} pips`
                    : 'Spread N/A on public M5';
                  return (
                  <div style={{ marginTop: '14px', paddingTop: '12px', borderTop: '1px solid var(--mp-border)', display: 'flex', flexDirection: 'column', gap: '10px' }}>
                    <div style={{ display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
                      <strong>{forexM5.setup.pair} ({forexM5.setup.timeframe}) · Close {forexM5.setup.last_close.toFixed(digits)}</strong>
                      <span className={forexM5.setup.direction === 'Long' ? 'mp-badge mp-badge-up' : forexM5.setup.direction === 'Short' ? 'mp-badge mp-badge-down' : 'mp-badge mp-badge-blue'}>
                        {forexM5.setup.direction} (Conf {(forexM5.setup.confidence * 100).toFixed(0)}%)
                      </span>
                      <span className="mp-muted" style={{ fontSize: '12px' }}>{forexM5.bars_count} M5 bars · {spreadLabel} · Volume: {forexM5.setup.volume_kind}</span>
                    </div>
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(170px, 1fr))', gap: '8px', fontSize: '13px' }}>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Entry / Stop-Loss</div>
                        <strong>{forexM5.setup.entry_price.toFixed(digits)} / <span className="mp-down">{forexM5.setup.stop_loss.toFixed(digits)}</span> ({forexM5.setup.stop_pips}p)</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">TP1 / TP2</div>
                        <strong className="mp-up">{forexM5.setup.take_profit_1.toFixed(digits)} (+{forexM5.setup.tp1_pips}p) / {forexM5.setup.take_profit_2.toFixed(digits)} (+{forexM5.setup.tp2_pips}p)</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">Indicators</div>
                        <strong>EMA9 {forexM5.setup.ema9?.toFixed(digits) ?? '—'} · RSI {forexM5.setup.rsi14?.toFixed(1) ?? '—'} · ADX {forexM5.setup.adx14?.toFixed(1) ?? '—'}</strong>
                      </div>
                      <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                        <div className="mp-muted">5-Minute Historical Replay</div>
                        <strong>{forexM5.setup.replay.total_trades} trades · {forexM5.setup.replay.win_rate_pct}% win · {forexM5.setup.replay.net_pips} pips (PF {forexM5.setup.replay.profit_factor})</strong>
                      </div>
                    </div>
                    <div className="mp-muted" style={{ fontSize: '11px' }}>
                      Source: {forexM5.source} · Retrieved {new Date(forexM5.retrieved_ts).toISOString()} · Replay spread assumption: {forexM5.setup.historical_test_spread_assumption_pips} pips
                    </div>
                  </div>
                  );
                })()}
              </div>

              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                    <strong>Crypto Order-Book Depth &amp; Imbalance ({selectedInstrument.id.symbol})</strong>
                    <ConceptHelpButton conceptKey="l2_depth" locale={locale} />
                    <ConceptHelpButton conceptKey="imbalance" locale={locale} />
                  </div>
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
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
                  <div>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                      <strong>Sourced News &amp; Market Sentiment ({selectedInstrument.id.symbol})</strong>
                      <ConceptHelpButton conceptKey="sentiment" locale={locale} />
                    </div>
                    <div className="mp-muted" style={{ fontSize: '12px' }}>
                      Public RSS headlines tagged with publication timestamps &amp; source attribution · Abstains when empty.
                    </div>
                  </div>
                  <button
                    className="mp-btn mp-btn-primary"
                    onClick={() => void handleRefreshSentiment()}
                    disabled={newsBusy}
                  >
                    {newsBusy ? 'Fetching…' : 'Refresh News & Sentiment'}
                  </button>
                </div>

                {newsSentiment.length === 0 ? (
                  <div className="mp-empty" style={{ marginTop: '12px' }}>
                    No matching public RSS headlines stored for {selectedInstrument.id.symbol} yet — abstaining from news sentiment.
                  </div>
                ) : (
                  <table className="mp-table" style={{ marginTop: '12px' }}>
                    <thead>
                      <tr>
                        <th>Published (UTC)</th>
                        <th>Source</th>
                        <th>Headline</th>
                        <th>Score</th>
                        <th>Uncertainty</th>
                        <th>Keywords</th>
                      </tr>
                    </thead>
                    <tbody>
                      {newsSentiment.map(({ document: doc, sentiment: sent }) => (
                        <tr key={doc.id}>
                          <td style={{ whiteSpace: 'nowrap', fontSize: '12px' }}>
                            {new Date(doc.published_ts).toISOString().slice(0, 16).replace('T', ' ')}
                          </td>
                          <td><strong>{doc.source_name}</strong></td>
                          <td>
                            {doc.source_url ? (
                              <a href={doc.source_url} target="_blank" rel="noreferrer">{doc.title}</a>
                            ) : (
                              doc.title
                            )}
                          </td>
                          <td className={sent ? (sent.score > 0 ? 'mp-up' : sent.score < 0 ? 'mp-down' : 'mp-muted') : 'mp-muted'}>
                            {sent ? `${sent.score >= 0 ? '+' : ''}${sent.score.toFixed(2)}` : '—'}
                          </td>
                          <td>{sent ? sent.uncertainty.toFixed(2) : '—'}</td>
                          <td className="mp-muted" style={{ fontSize: '12px' }}>
                            {sent?.evidence_spans.length ? sent.evidence_spans.join(', ') : 'neutral'}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>

              {fng.length > 0 && (
                <div className="mp-card">
                  <strong>Crypto Fear &amp; Greed Index (Alternative.me)</strong>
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
                </div>
              )}
            </div>
          )}

          {tab === 'backtest' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <BacktestPanel
                selectedInstrument={selectedInstrument}
                interval={interval}
                locale={locale}
                navBacktestLabel={t.navBacktest}
                runBacktestLabel={t.runBacktest}
                backtestEmptyHint={t.backtestEmptyHint}
                backtest={backtest}
                mlCard={mlCard}
                mlBusy={mlBusy}
                onRunBacktest={() => void handleRunBacktest()}
                onEvaluateMlBaseline={() => void handleEvaluateMlBaseline()}
              />
              <ForecastCard
                symbol={selectedInstrument.id.symbol}
                horizonDays={forecastHorizon}
                forecast={forecast}
                ledger={forecastLedger}
                busy={forecastBusy}
                onHorizonChange={(h) => setForecastHorizon(h)}
                onRunForecast={() => void handleRunForecast()}
                onScoreLedger={() => void handleScoreForecastLedger()}
              />
            </div>
          )}

          {tab === 'compare' && (
            <ComparePanel instruments={instruments} initialKeys={compareInitKeys} />
          )}

          {tab === 'journal' && (
            <JournalPanel
              locale={locale}
              journalBanner={t.journalBanner}
              evaluateJournalLabel={t.evaluateJournal}
              journalTrack={journalTrack}
              recommendations={recommendations}
              manualPositions={manualPositions}
              manSide={manSide}
              manEntry={manEntry}
              manQty={manQty}
              manNotes={manNotes}
              closeExitPrices={closeExitPrices}
              onEvaluateJournal={() => void handleEvaluateJournal()}
              onAddManualPosition={(e) => void handleAddManualPosition(e)}
              onChangeManSide={setManSide}
              onChangeManEntry={setManEntry}
              onChangeManQty={setManQty}
              onChangeManNotes={setManNotes}
              onChangeCloseExitPrice={(id, val) => setCloseExitPrices((prev) => ({ ...prev, [id]: val }))}
              onRefreshJournalState={refreshJournalState}
            />
          )}

          {tab === 'ai' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <AiAnalystsPanel
                instrumentKey={selectedKey}
                symbol={selectedInstrument.id.symbol}
                ollamaHealth={ollamaHealth}
              />
              <div className="mp-card" style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
                <strong>Grounded Single-Signal Explorer (Advisory Only)</strong>
                <p className="mp-muted" style={{ fontSize: '12px' }}>
                  {ollamaHealth?.model_ready
                    ? `Connected to local assistant (${ollamaHealth.configured_model})`
                    : 'AI model unavailable: local Ollama runtime is not connected. Deterministic rules, indicators, and ratios remain active; generated prose is withheld until a local model is configured.'}
                </p>
                <div style={{ display: 'flex', gap: '8px' }}>
                  <input className="mp-input" style={{ flex: 1 }} value={aiQuery} onChange={(e) => setAiQuery(e.target.value)} aria-label="Ask about ratios, flow, or signals" />
                  <button className="mp-btn mp-btn-primary" onClick={handleExplainAi} disabled={loading}>
                    {t.explainAction}
                  </button>
                </div>
                {explanation && (
                  <div style={{ marginTop: '6px', padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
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
                <DisclaimerNote context="ai" compact />
              </div>
            </div>
          )}

          {tab === 'settings' && (
            <SettingsPanel
              vaultKeyName={vaultKeyName}
              vaultKeyVal={vaultKeyVal}
              refreshMinutes={refreshMinutes}
              bundlePass={bundlePass}
              exportedBundleJson={exportedBundleJson}
              diagnostics={diagnostics}
              labsBacktest={labsBacktest}
              labsSentiment={labsSentiment}
              onChangeVaultKeyName={setVaultKeyName}
              onChangeVaultKeyVal={setVaultKeyVal}
              onChangeRefreshMinutes={setRefreshMinutes}
              onChangeBundlePass={setBundlePass}
              onSetExportedBundleJson={setExportedBundleJson}
              onSetProviders={setProviders}
              onSetLabsBacktest={setLabsBacktest}
              onSetLabsSentiment={setLabsSentiment}
              onStatusMsg={setStatusMsg}
              onErrorMsg={setErrorMsg}
            />
          )}
        </main>

        {inspectorOpen && (
          <>
            <div
              className="mp-resizer"
              role="separator"
              aria-orientation="vertical"
              aria-label="Resize Research Inspector"
              onPointerDown={(e) => {
                const startX = e.clientX;
                const startW = inspectorWidth;
                const onMove = (ev: PointerEvent) => {
                  const delta = startX - ev.clientX;
                  setInspectorWidth(Math.max(260, Math.min(540, startW + delta)));
                };
                const onUp = () => {
                  window.removeEventListener('pointermove', onMove);
                  window.removeEventListener('pointerup', onUp);
                };
                window.addEventListener('pointermove', onMove);
                window.addEventListener('pointerup', onUp);
              }}
            />
            <aside className="mp-inspector" aria-label={t.inspectorTitle}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '6px' }}>
                <strong>{t.inspectorTitle}</strong>
                <span className="mp-badge mp-badge-blue" style={{ fontSize: '11px' }}>
                  {selectedInstrument.id.symbol}
                </span>
              </div>

              <div role="tablist" aria-label="Inspector sections" style={{ display: 'flex', gap: '4px' }}>
                {(['technical', 'fundamental', 'flow', 'ai'] as const).map((it) => (
                  <button
                    key={it}
                    role="tab"
                    aria-selected={inspectorTab === it}
                    className={`mp-btn-ghost ${inspectorTab === it ? 'mp-btn-primary' : ''}`}
                    onClick={() => setInspectorTab(it)}
                    style={{ minHeight: '28px', padding: '2px 8px', fontSize: '11px', flex: 1, textTransform: 'capitalize' }}
                  >
                    {it === 'ai' ? 'AI' : it}
                  </button>
                ))}
              </div>

              {inspectorTab === 'technical' && (
                <>
                  {liveInspector ? (
                    <>
                      <div>
                        <div className="mp-label" style={{ marginBottom: '4px' }}>1. Verdict</div>
                        <span className={`mp-badge ${liveInspector.badgeClass}`}>{liveInspector.label}</span>
                        <div style={{ fontSize: '13px', marginTop: '6px' }}>{liveInspector.summary}</div>
                      </div>
                      <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px', display: 'grid', gap: '6px' }}>
                        <div className="mp-label">2. {liveInspector.isWatchOnly ? 'Watch Levels (Wait for Confirmation)' : 'Plan'}</div>
                        <div><strong>{liveInspector.isWatchOnly ? 'Watch Zone:' : 'Entry Zone:'}</strong> {liveInspector.entry}</div>
                        <div className="mp-down"><strong>Invalidation / SL:</strong> {liveInspector.invalidation}</div>
                        <div className="mp-up"><strong>Targets:</strong> {liveInspector.targets}</div>
                      </div>
                      <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px' }}>
                        <div className="mp-label">3. Why</div>
                        {liveInspector.drivers.map((d, idx) => (
                          <div key={idx}>• {d}</div>
                        ))}
                      </div>
                      {bars.length > 0 && (
                        <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px' }}>
                          <div className="mp-label">4. Evidence</div>
                          <div><strong>RSI(14):</strong> {indicators.rsi14?.[bars.length - 1]?.toFixed(1) ?? '—'} · <strong>MACD:</strong> {(indicators.macd_line?.[bars.length - 1] ?? indicators.macd?.[bars.length - 1])?.toFixed(3) ?? '—'}</div>
                          <div><strong>SMA 20/30/45:</strong> {indicators.sma20?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma30?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma45?.[bars.length - 1]?.toFixed(2) ?? '—'}</div>
                          <div><strong>S/R Levels:</strong> {clusters.slice(0, 2).map((c) => `${c.kind} ${c.level.toFixed(2)}`).join(' · ') || '—'}</div>
                        </div>
                      )}
                      <div className="mp-muted" style={{ fontSize: '12px' }}>
                        <strong>5. Context:</strong> {liveInspector.context}
                      </div>
                      {(liveInspector.warnings.length > 0 || cachedStaleMsg) && (
                        <div style={{ padding: '8px 10px', borderRadius: '6px', background: 'var(--mp-surface-alt)', borderLeft: '3px solid var(--mp-warning)', fontSize: '12px', display: 'grid', gap: '4px' }}>
                          <div className="mp-label">6. Warnings</div>
                          {liveInspector.warnings.map((w, idx) => (
                            <div key={idx}>{w}</div>
                          ))}
                          {cachedStaleMsg && <div>{cachedStaleMsg}</div>}
                        </div>
                      )}
                    </>
                  ) : signal ? (
                    <>
                      <div>
                        <div className="mp-label" style={{ marginBottom: '4px' }}>1. Market Bias</div>
                        <span
                          className={`mp-badge ${
                            signal.direction === 'buy'
                              ? 'mp-badge-up'
                              : signal.direction === 'sell'
                              ? 'mp-badge-down'
                              : 'mp-badge-amber'
                          }`}
                        >
                          {signal.direction === 'buy'
                            ? '▲ Bullish'
                            : signal.direction === 'sell'
                            ? '▼ Bearish'
                            : '◆ Neutral'}{' '}
                          ({signal.score >= 0 ? '+' : ''}
                          {signal.score}/100)
                        </span>
                      </div>
                      <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px', display: 'grid', gap: '4px' }}>
                        <div className="mp-label">2. {signal.direction === 'hold' || signal.direction === 'abstain' ? 'Key Levels to Watch' : 'Setup Summary'}</div>
                        <div>{signal.reason}</div>
                        {signal.invalidation_price && (
                          <div className="mp-down">
                            Invalidation Level:{' '}
                            {Number.isFinite(Number(signal.invalidation_price))
                              ? Number(signal.invalidation_price).toLocaleString(undefined, { maximumFractionDigits: 4 })
                              : signal.invalidation_price}
                          </div>
                        )}
                      </div>
                      <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px' }}>
                        <div className="mp-label">3. Supporting Evidence</div>
                        {signal.evidence.map((ev) => (
                          <div key={ev.evidence_id}>• {ev.explanation}</div>
                        ))}
                        <details style={{ marginTop: '4px', fontSize: '11px' }}>
                          <summary className="mp-muted" style={{ cursor: 'pointer' }}>{t.technicalDetails}</summary>
                          <div style={{ marginTop: '4px', display: 'grid', gap: '2px' }}>
                            <div>Rule: <code>{signal.strategy_version}</code></div>
                            {signal.evidence.map((ev) => (
                              <div key={ev.evidence_id}><code>{ev.evidence_id}</code></div>
                            ))}
                          </div>
                        </details>
                      </div>
                      {bars.length > 0 && (
                        <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px', fontVariantNumeric: 'tabular-nums' }}>
                          <div><strong>RSI(14):</strong> {indicators.rsi14?.[bars.length - 1]?.toFixed(1) ?? '—'} · <strong>MACD:</strong> {(indicators.macd_line?.[bars.length - 1] ?? indicators.macd?.[bars.length - 1])?.toFixed(3) ?? '—'}</div>
                          <div><strong>SMA 20/30/45:</strong> {indicators.sma20?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma30?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma45?.[bars.length - 1]?.toFixed(2) ?? '—'}</div>
                          <div><strong>S/R Levels:</strong> {clusters.slice(0, 2).map((c) => `${c.kind} ${c.level.toFixed(2)}`).join(' · ') || '—'}</div>
                        </div>
                      )}
                      {cachedStaleMsg && (
                        <div style={{ padding: '8px 10px', borderRadius: '6px', background: 'var(--mp-surface-alt)', borderLeft: '3px solid var(--mp-warning)', fontSize: '12px' }}>
                          <strong>Warnings:</strong> {cachedStaleMsg}
                        </div>
                      )}
                    </>
                  ) : (
                    <>
                      <div className="mp-muted" style={{ fontSize: '13px' }}>
                        Load price history or run live research to inspect signal direction, invalidation level, and key drivers.
                      </div>
                      {bars.length > 0 && (
                        <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px', fontVariantNumeric: 'tabular-nums' }}>
                          <div><strong>RSI(14):</strong> {indicators.rsi14?.[bars.length - 1]?.toFixed(1) ?? '—'}</div>
                          <div><strong>MACD:</strong> {(indicators.macd_line?.[bars.length - 1] ?? indicators.macd?.[bars.length - 1])?.toFixed(3) ?? '—'}</div>
                          <div><strong>SMA 20/30/45:</strong> {indicators.sma20?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma30?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma45?.[bars.length - 1]?.toFixed(2) ?? '—'}</div>
                          <div><strong>S/R Levels:</strong> {clusters.slice(0, 2).map((c) => `${c.kind} ${c.level.toFixed(2)}`).join(' · ') || '—'}</div>
                        </div>
                      )}
                    </>
                  )}
                  <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', fontSize: '11px' }}>
                    <span className="mp-muted">Glossary:</span>
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: '2px' }}>RSI <ConceptHelpButton conceptKey="rsi" locale={locale} /></span>
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: '2px' }}>MACD <ConceptHelpButton conceptKey="macd" locale={locale} /></span>
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: '2px' }}>VWAP <ConceptHelpButton conceptKey="vwap" locale={locale} /></span>
                  </div>
                </>
              )}

              {inspectorTab === 'fundamental' && (
                <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px', display: 'grid', gap: '6px' }}>
                  {fundamentals.length > 0 ? (
                    <>
                      <div><strong>Rating:</strong> {fundamentals[0].rating.rating} ({fundamentals[0].rating.composite_score.toFixed(0)}/100)</div>
                      <div><strong>P/E:</strong> {fundamentals[0].ratios.pe_ratio?.toFixed(2) ?? 'N/A'}x · <strong>P/B:</strong> {fundamentals[0].ratios.pb_ratio?.toFixed(2) ?? 'N/A'}x</div>
                      <div><strong>ROE:</strong> {fundamentals[0].ratios.roe_pct?.toFixed(1) ?? 'N/A'}% · <strong>Margin:</strong> {fundamentals[0].ratios.net_margin_pct?.toFixed(1) ?? 'N/A'}%</div>
                      <button className="mp-btn" onClick={() => setTab('fundamentals')}>Open Full Fundamentals</button>
                    </>
                  ) : (
                    <span className="mp-muted">
                      {selectedInstrument.id.asset_class === 'equity'
                        ? 'No cached fundamental filing yet. Open Fundamentals or refresh.'
                        : `Fundamental statements are available for IDX equities (${selectedInstrument.id.asset_class.toUpperCase()} active).`}
                    </span>
                  )}
                </div>
              )}

              {inspectorTab === 'flow' && (
                <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px', display: 'grid', gap: '6px' }}>
                  {orderBook?.metrics ? (
                    <>
                      <div><strong>Spread:</strong> {orderBook.metrics.spread_bps.toFixed(2)} bps</div>
                      <div><strong>Bid / Ask Imbalance:</strong> {(orderBook.metrics.imbalance * 100).toFixed(1)}%</div>
                      <div><strong>Best Bid / Ask:</strong> {orderBook.metrics.best_bid} / {orderBook.metrics.best_ask}</div>
                      <button className="mp-btn" onClick={() => setTab('cryptofx')}>Open Crypto & FX Flow</button>
                    </>
                  ) : brokerFlow ? (
                    <>
                      <div><strong>Phase:</strong> {brokerFlow.phase_label} (Score {brokerFlow.bandarmology_score.toFixed(1)})</div>
                      <div><strong>Foreign Net:</strong> {brokerFlow.foreign_net_value.toLocaleString()}</div>
                      <div className="mp-muted" style={{ fontSize: '11px' }}>{brokerFlow.disclaimer}</div>
                    </>
                  ) : (
                    <span className="mp-muted">
                      {selectedInstrument.id.asset_class === 'equity'
                        ? 'IDX broker summary requires authorized CSV or licensed provider.'
                        : 'Select Refresh Prices or open Crypto & FX to load order book / flow.'}
                    </span>
                  )}
                </div>
              )}

              {inspectorTab === 'ai' && (
                <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px', display: 'grid', gap: '6px' }}>
                  {explanation ? (
                    <>
                      <div><strong>Thesis ({explanation.as_of}):</strong></div>
                      <div>{explanation.thesis}</div>
                      {explanation.abstain && (
                        <span className="mp-badge mp-badge-amber">ABSTAIN — insufficient local evidence</span>
                      )}
                    </>
                  ) : (
                    <span className="mp-muted">Run Explain Signal to generate an evidence-grounded summary.</span>
                  )}
                </div>
              )}

              <button className="mp-btn" onClick={handleExplainAi} disabled={loading}>
                {t.explainAction}
              </button>
              <button className="mp-btn" onClick={handleExportMdReport}>
                {t.exportReport}
              </button>
            </aside>
          </>
        )}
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
          <div className="mp-card" style={{ width: '380px' }}>
            <strong>Keyboard Shortcuts</strong>
            <ul style={{ fontSize: '13px', paddingLeft: '18px' }}>
              <li><code>Ctrl+K</code> or <code>/</code> — Global symbol search</li>
              <li><code>T</code> / <code>H</code> / <code>F</code> / <code>R</code> — Trendline / Horizontal / Fib / Rect</li>
              <li><code>Ctrl+Z</code> / <code>Ctrl+Y</code> — Undo / Redo drawing</li>
              <li><code>Delete</code> / <code>Esc</code> — Delete drawing / cancel tool</li>
              <li><code>?</code> — Toggle shortcuts modal</li>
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
