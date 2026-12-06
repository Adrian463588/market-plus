import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { ChartWorkspace, PlanOverlay } from './components/ChartWorkspace';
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
  | 'chart'
  | 'screener'
  | 'fundamentals'
  | 'flow'
  | 'cryptofx'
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
        if (b.length === 0) {
          // Auto-fetch live history for newly discovered or uncached symbols
          b = await api
            .refreshBarsRange(targetKey, targetIv, rangeCode, 250)
            .catch((error) => {
              if (activeReqSeqRef.current === reqSeq) setErrorMsg(String(error));
              return [];
            });
          if (activeReqSeqRef.current !== reqSeq) return;
          if (b.length > 0) {
            freshSessionKeysRef.current[`${targetKey}:${targetIv}`] = true;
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
    [selectedKey, interval, selectedInstrument, rangeCode]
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
      const fetched = await api.refreshBarsRange(targetKey, targetIv, rangeCode, 300);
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
      if (!isTauriRuntime()) return;
      const reqSeq = ++activeReqSeqRef.current;
      const targetKey = selectedKey;
      const targetIv = interval;
      setLoading(true);
      setErrorMsg(null);
      try {
        const fetched = await api.refreshBarsRange(targetKey, targetIv, nextRange, 500);
        if (activeReqSeqRef.current !== reqSeq) return;
        setBars(fetched);
        freshSessionKeysRef.current[`${targetKey}:${targetIv}`] = true;
        setCachedStaleMsg(null);
        if (fetched.length > 0) {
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
    { id: 'chart', label: t.navChart },
    { id: 'markets', label: t.navMarkets },
    { id: 'screener', label: t.navScreener },
    { id: 'fundamentals', label: t.navFundamentals },
    { id: 'flow', label: t.navFlow },
    { id: 'cryptofx', label: t.navCryptoFx },
    { id: 'settings', label: t.navSettings },
  ];

  const labsNavItems: Array<{ id: NavTab; label: string }> = [
    { id: 'journal', label: t.navJournal },
    ...(labsBacktest ? [{ id: 'backtest' as NavTab, label: t.navBacktest }] : []),
    ...(labsSentiment ? [{ id: 'sentiment' as NavTab, label: t.navSentiment }] : []),
    { id: 'ai', label: t.navAi },
  ];

  const lastBar = bars[bars.length - 1];

  const dataStateChip = useMemo(() => {
    if (!isTauriRuntime()) {
      return { label: 'OFFLINE', badgeClass: 'mp-badge-amber', title: 'Preview mode — launch desktop app for live feeds' };
    }
    if (cachedStaleMsg) {
      return { label: 'CACHED', badgeClass: 'mp-badge-amber', title: cachedStaleMsg };
    }
    if (
      selectedInstrument.id.asset_class === 'equity' &&
      idxStatus?.session_state?.toLowerCase().includes('closed')
    ) {
      return {
        label: 'CLOSED',
        badgeClass: 'mp-badge-blue',
        title: `IDX ${idxStatus.wib_date} ${idxStatus.wib_time}`,
      };
    }
    if (liveQuote) {
      return { label: 'LIVE', badgeClass: 'mp-badge-up', title: `Live feed (${liveQuote.provider_id})` };
    }
    if (bars.length > 0) {
      return { label: 'DELAYED', badgeClass: 'mp-badge-blue', title: `Authorized feed (${bars[bars.length - 1]?.provider_id ?? 'cached'})` };
    }
    return { label: 'READY', badgeClass: 'mp-badge-blue', title: 'Click Refresh Prices to load authorized bars' };
  }, [bars, cachedStaleMsg, idxStatus, liveQuote, selectedInstrument.id.asset_class]);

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
        <strong>{t.appName}</strong>
        <div style={{ position: 'relative' }}>
          <input
            id="mp-symbol-search"
            aria-label="Search any symbol"
            className="mp-input"
            placeholder="Search symbol (Ctrl+K or /)"
            value={search}
            onFocus={() => setSearchOpen(true)}
            onChange={(e) => {
              setSearch(e.target.value);
              setSearchOpen(true);
            }}
            style={{ width: '250px' }}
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
        >
          {['1m', '5m', '15m', '30m', '1h', '4h', '1d', '1w', '1M'].map((iv) => (
            <option key={iv} value={iv}>
              {iv}
            </option>
          ))}
        </select>
        <span className="mp-badge mp-badge-blue">
          {selectedInstrument.id.symbol} · {selectedInstrument.timezone}
        </span>
        <span className={`mp-badge ${dataStateChip.badgeClass}`} title={dataStateChip.title}>
          {dataStateChip.label}
        </span>
        <span className="mp-badge mp-badge-blue" style={{ marginLeft: 'auto' }}>
          {t.analysisBadge}
        </span>
        <button
          className="mp-btn-ghost"
          onClick={() => setInspectorOpen((v) => !v)}
          aria-pressed={inspectorOpen}
        >
          {inspectorOpen ? 'Hide Inspector' : 'Inspector'}
        </button>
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
                  {t.watchlist} ({watchlistKeys.length})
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
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card" aria-busy={screening}>
                <div className="mp-screen-controls">
                  <strong>Market Screener ({interval})</strong>
                  <button className="mp-btn mp-btn-primary" onClick={handleRunScreener} disabled={screening}>
                    {screening ? 'Screening…' : 'Run Screener'}
                  </button>
                </div>
                <div className="mp-screen-controls">
                  <label>
                    <span id="screener-market-label">Market</span>
                    <select aria-labelledby="screener-market-label" className="mp-input" value={screenMarket} onChange={event => setScreenMarket(event.target.value)}>
                      <option value="all">All markets</option>
                      <option value="equity">IDX</option>
                      <option value="crypto">Crypto</option>
                      <option value="fx">Forex</option>
                    </select>
                  </label>
                  <label>
                    <span id="screener-sort-label">Sort by</span>
                    <select aria-labelledby="screener-sort-label" className="mp-input" value={screenSort} onChange={event => setScreenSort(event.target.value)}>
                      <option value="gainers">Top gainers</option>
                      <option value="losers">Top losers</option>
                      <option value="volume">Relative volume</option>
                    </select>
                  </label>
                </div>
                {screenerRows.length === 0 ? (
                  <p className="mp-muted" role="status">
                    {screenSnapshot?.length
                      ? 'No cached instruments match this market.'
                      : 'Load chart history for this timeframe, then run the screener.'}
                  </p>
                ) : (
                  <div className="mp-screen-table" role="region" tabIndex={0} aria-label="Screener results">
                  <table className="mp-table">
                    <thead>
                      <tr>
                        <th>Symbol</th>
                        <th>Last Close</th>
                        <th>Change %</th>
                        <th title="Latest closed bar vs. the preceding 20 from the same provider">Relative volume</th>
                        <th>RSI(14)</th>
                        <th>SMA20</th>
                        <th>MA Alignment</th>
                        <th>Latest Pattern</th>
                        <th>Source</th>
                      </tr>
                    </thead>
                    <tbody>
                      {screenerRows.map((r) => {
                        const instrument = instruments.find(i => canonicalKey(i.id) === canonicalKey(r.instrument_id));
                        return (
                        <tr key={canonicalKey(r.instrument_id)}>
                          <td>{instrument
                            ? <button className="mp-btn-ghost" onClick={() => void handleSelectInstrument(instrument)}>{r.instrument_id.symbol}</button>
                            : <strong>{r.instrument_id.symbol}</strong>}</td>
                          <td>{r.last_close.toFixed(2)}</td>
                          <td className={r.change_comparable === false ? 'mp-muted' : r.change_pct >= 0 ? 'mp-up' : 'mp-down'}>
                            {r.change_comparable === false ? '—' : `${r.change_pct >= 0 ? '+' : ''}${r.change_pct.toFixed(2)}%`}
                          </td>
                          <td>{r.relative_volume == null ? '—' : `${r.relative_volume.toFixed(2)}×`}</td>
                          <td>{r.rsi14?.toFixed(1) ?? '—'}</td>
                          <td>{r.sma20?.toFixed(2) ?? '—'}</td>
                          <td>{r.bullish_alignment ? 'Bullish' : 'Neutral'}</td>
                          <td>{r.latest_pattern ?? '—'}</td>
                          <td>
                            {r.provider_id ?? '—'}
                            {r.as_of_ts != null && <div className="mp-muted">{new Date(r.as_of_ts).toLocaleString()}</div>}
                          </td>
                        </tr>
                        );
                      })}
                    </tbody>
                  </table>
                  </div>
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
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
                  <div>
                    <strong>Sourced News &amp; Market Sentiment ({selectedInstrument.id.symbol})</strong>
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
              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
                  <strong>Walk-Forward {t.navBacktest} ({selectedInstrument.id.symbol} · {interval})</strong>
                  <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
                    <button className="mp-btn" onClick={() => void handleEvaluateMlBaseline()} disabled={mlBusy}>
                      {mlBusy ? 'Evaluating…' : 'Evaluate Rust ML Baseline'}
                    </button>
                    <button className="mp-btn mp-btn-primary" onClick={handleRunBacktest}>
                      {t.runBacktest}
                    </button>
                  </div>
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
                        1. Refresh live prices on Markets or Chart · 2. Click {t.runBacktest} above · 3. Inspect CAGR, Sharpe, Max DD, and historical entries.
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

              {mlCard && (
                <div className="mp-card">
                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '8px' }}>
                    <strong>{mlCard.model_name} (v{mlCard.version})</strong>
                    <span className="mp-badge mp-badge-blue">
                      Train {mlCard.train_samples} · Purged {mlCard.embargo_bars} · Test {mlCard.test_samples}
                    </span>
                  </div>
                  <p className="mp-muted" style={{ fontSize: '12px', marginTop: '6px' }}>
                    {mlCard.model_brier_score >= mlCard.naive_baseline_brier_score
                      ? 'Naive baseline outperformed or tied this model on out-of-sample Brier score — production signals remain deterministic.'
                      : 'Advisory research calibration only; deterministic risk and strategy rules remain authoritative.'}
                  </p>
                  <table className="mp-table" style={{ marginTop: '8px' }}>
                    <thead>
                      <tr>
                        <th>Metric</th>
                        <th>Model</th>
                        <th>Naive Baseline</th>
                        <th>PSI Drift</th>
                      </tr>
                    </thead>
                    <tbody>
                      <tr>
                        <td><strong>Brier Score</strong></td>
                        <td>{mlCard.model_brier_score.toFixed(6)}</td>
                        <td>{mlCard.naive_baseline_brier_score.toFixed(6)}</td>
                        <td rowSpan={3}>{mlCard.psi_drift.toFixed(4)}</td>
                      </tr>
                      <tr>
                        <td><strong>Log Loss</strong></td>
                        <td>{mlCard.model_log_loss?.toFixed(6) ?? '—'}</td>
                        <td>{mlCard.naive_baseline_log_loss?.toFixed(6) ?? '—'}</td>
                      </tr>
                      <tr>
                        <td><strong>Balanced Accuracy</strong></td>
                        <td>{mlCard.model_balanced_accuracy?.toFixed(4) ?? mlCard.model_accuracy.toFixed(4)}</td>
                        <td>{mlCard.naive_baseline_balanced_accuracy?.toFixed(4) ?? mlCard.naive_baseline_accuracy.toFixed(4)}</td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          )}

          {tab === 'journal' && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
              <div className="mp-card">
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '12px', gap: '8px', flexWrap: 'wrap' }}>
                  <span className="mp-badge mp-badge-blue">{t.journalBanner}</span>
                  <button className="mp-btn mp-btn-primary" onClick={handleEvaluateJournal}>
                    {t.evaluateJournal}
                  </button>
                </div>
                {journalTrack ? (
                  <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(140px, 1fr))', gap: '8px', fontSize: '13px' }}>
                    <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                      <div className="mp-muted">Logged / Open</div>
                      <strong>{journalTrack.total_logged} / {journalTrack.open_count}</strong>
                    </div>
                    <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                      <div className="mp-muted">Wins / Losses</div>
                      <strong><span className="mp-up">{journalTrack.wins}W</span> / <span className="mp-down">{journalTrack.losses}L</span></strong>
                    </div>
                    <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                      <div className="mp-muted">Hit Rate</div>
                      <strong>{journalTrack.hit_rate_pct !== null ? `${journalTrack.hit_rate_pct.toFixed(1)}%` : 'N/A'}</strong>
                    </div>
                    <div style={{ padding: '8px', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
                      <div className="mp-muted">Expectancy</div>
                      <strong>{journalTrack.expectancy_r !== null ? `${journalTrack.expectancy_r.toFixed(2)}R` : 'N/A'}</strong>
                    </div>
                  </div>
                ) : (
                  <div className="mp-empty">Run live research on any symbol to log recommendations automatically.</div>
                )}
              </div>

              <div className="mp-card">
                <strong>Immutable Recommendation Log</strong>
                {recommendations.length === 0 ? (
                  <p className="mp-muted" style={{ marginTop: '8px' }}>No recommendations recorded yet.</p>
                ) : (
                  <table className="mp-table" style={{ marginTop: '8px' }}>
                    <thead>
                      <tr><th>Issued</th><th>Symbol</th><th>Dir</th><th>Entry Zone</th><th>SL / TP1</th><th>Outcome</th></tr>
                    </thead>
                    <tbody>
                      {recommendations.map((item) => (
                        <tr key={item.entry.id}>
                          <td className="mp-muted">{new Date(item.entry.issued_as_of_ts).toISOString().slice(0, 16)}</td>
                          <td><strong>{item.entry.instrument_id.symbol}</strong> ({item.entry.provider_id})</td>
                          <td>{item.entry.direction}</td>
                          <td>{item.entry.entry_low}–{item.entry.entry_high}</td>
                          <td>{item.entry.stop_loss} / {item.entry.tp1}</td>
                          <td>
                            {item.eval
                              ? `${item.eval.status}${item.eval.realized_r !== null ? ` (${item.eval.realized_r.toFixed(2)}R)` : ''}${item.eval.same_candle_ambiguous ? ' [same-bar conservative SL]' : ''}`
                              : 'open'}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>

              <div className="mp-card">
                <strong>Manual Position Notes (Analysis Tracking Only — No Execution)</strong>
                <form onSubmit={handleAddManualPosition} style={{ display: 'flex', gap: '10px', flexWrap: 'wrap', alignItems: 'flex-end', marginTop: '10px' }}>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-man-side">Side</label>
                    <select id="mp-man-side" className="mp-input" value={manSide} onChange={(e) => setManSide(e.target.value as 'long' | 'short')}>
                      <option value="long">Long</option>
                      <option value="short">Short</option>
                    </select>
                  </div>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-man-entry">Entry Price</label>
                    <input id="mp-man-entry" className="mp-input" value={manEntry} onChange={(e) => setManEntry(e.target.value)} />
                  </div>
                  <div className="mp-field">
                    <label className="mp-label" htmlFor="mp-man-qty">Units / Lots</label>
                    <input id="mp-man-qty" className="mp-input" value={manQty} onChange={(e) => setManQty(e.target.value)} />
                  </div>
                  <div className="mp-field" style={{ flex: 1, minWidth: '180px' }}>
                    <label className="mp-label" htmlFor="mp-man-notes">Note</label>
                    <input id="mp-man-notes" className="mp-input" value={manNotes} onChange={(e) => setManNotes(e.target.value)} placeholder="Setup rationale" />
                  </div>
                  <button type="submit" className="mp-btn">Log Manual Position</button>
                </form>
                {manualPositions.length > 0 && (
                  <table className="mp-table" style={{ marginTop: '12px' }}>
                    <thead>
                      <tr><th>Symbol</th><th>Side</th><th>Entry</th><th>Qty</th><th>Status</th><th>Close</th></tr>
                    </thead>
                    <tbody>
                      {manualPositions.map((p) => (
                        <tr key={p.id}>
                          <td><strong>{p.instrument_id.symbol}</strong></td>
                          <td>{p.side}</td>
                          <td>{p.entry_price}</td>
                          <td>{p.qty}</td>
                          <td>{p.status}{p.exit_price !== null ? ` @ ${p.exit_price}` : ''}</td>
                          <td>
                            {p.status === 'open' && (
                              <div style={{ display: 'flex', gap: '6px' }}>
                                <input
                                  aria-label={`Exit price for ${p.id}`}
                                  className="mp-input"
                                  style={{ width: '90px' }}
                                  value={closeExitPrices[p.id] ?? ''}
                                  placeholder="Exit px"
                                  onChange={(e) => setCloseExitPrices((prev) => ({ ...prev, [p.id]: e.target.value }))}
                                />
                                <button
                                  type="button"
                                  className="mp-btn"
                                  onClick={async () => {
                                    const px = Number(closeExitPrices[p.id] ?? p.entry_price);
                                    await api.closeManualPosition(p.id, px);
                                    await refreshJournalState();
                                  }}
                                >
                                  Close
                                </button>
                              </div>
                            )}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                )}
              </div>
            </div>
          )}

          {tab === 'ai' && (
            <div className="mp-card">
              <strong>Research Assistant (Advisory Only)</strong>
              <p className="mp-muted" style={{ fontSize: '12px' }}>
                {ollamaHealth?.model_ready
                  ? `Connected to local assistant (${ollamaHealth.configured_model})`
                  : 'AI model unavailable: local Ollama runtime is not connected. Deterministic rules, indicators, and ratios remain active; generated prose is withheld until a local model is configured.'}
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
                <strong>Read-Only API Keys (Stored in Windows Credential Manager)</strong>
                <p className="mp-muted" style={{ fontSize: '12px', marginTop: '4px' }}>
                  Market Plus is analysis-only and rejects any API key containing trade, withdraw, or order execution permissions.
                </p>
                <div style={{ display: 'flex', gap: '8px', marginTop: '10px', flexWrap: 'wrap' }}>
                  <select className="mp-input" value={vaultKeyName} onChange={(e) => setVaultKeyName(e.target.value)} aria-label="Select API key type">
                    <option value="idx_licensed_api_key">IDX Market Data Key (Read-Only)</option>
                    <option value="twelvedata_api_key">Twelve Data FX Key (Read-Only)</option>
                    <option value="oanda_v20_api_key">OANDA Practice Read-Only Key</option>
                    <option value="coingecko_api_key">CoinGecko API Key (Read-Only)</option>
                  </select>
                  <input
                    type="password"
                    className="mp-input"
                    placeholder="Paste read-only API key"
                    value={vaultKeyVal}
                    onChange={(e) => setVaultKeyVal(e.target.value)}
                  />
                  <button
                    className="mp-btn mp-btn-primary"
                    onClick={async () => {
                      try {
                        await api.setProviderCredential(vaultKeyName, vaultKeyVal);
                        setVaultKeyVal('');
                        setProviders(await api.providerStatuses());
                        setStatusMsg('Saved read-only API key securely to Windows Credential Manager.');
                      } catch (err) {
                        setErrorMsg(String(err));
                      }
                    }}
                  >
                    Save Key
                  </button>
                </div>
              </div>

              <div className="mp-card">
                <strong>Auto-Refresh &amp; Data Retention</strong>
                <div style={{ display: 'flex', gap: '10px', marginTop: '10px', alignItems: 'center', flexWrap: 'wrap' }}>
                  <label className="mp-label" htmlFor="mp-refresh-sched">Auto-Refresh Interval</label>
                  <select
                    id="mp-refresh-sched"
                    className="mp-input"
                    value={String(refreshMinutes)}
                    onChange={(e) => {
                      const next = Number(e.target.value);
                      const clean = next === 5 || next === 15 ? next : 0;
                      setRefreshMinutes(clean);
                      try { localStorage.setItem('mp_refresh_min', String(clean)); } catch { /* ignore */ }
                    }}
                  >
                    <option value="0">Off (Manual Refresh Only)</option>
                    <option value="5">Every 5 Minutes</option>
                    <option value="15">Every 15 Minutes</option>
                  </select>
                  <button
                    className="mp-btn"
                    onClick={async () => {
                      try {
                        const deleted = await api.pruneRetention(365);
                        setStatusMsg(`Pruned ${deleted} old non-journal cached rows older than 365 days.`);
                      } catch (err) {
                        setErrorMsg(String(err));
                      }
                    }}
                  >
                    Prune Cache (&gt;365d)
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

              <div className="mp-card">
                <strong>Labs &amp; Feature Flags</strong>
                <div style={{ display: 'grid', gap: '8px', marginTop: '10px', fontSize: '13px' }}>
                  <label style={{ display: 'flex', alignItems: 'center', gap: '8px', cursor: 'pointer' }}>
                    <input type="checkbox" checked={labsBacktest} onChange={(e) => setLabsBacktest(e.target.checked)} />
                    <span><code>labs.backtest</code> — Show Historical Walk-Forward Test in More / Labs</span>
                  </label>
                  <label style={{ display: 'flex', alignItems: 'center', gap: '8px', cursor: 'pointer' }}>
                    <input type="checkbox" checked={labsSentiment} onChange={(e) => setLabsSentiment(e.target.checked)} />
                    <span><code>labs.sentiment</code> — Show Market Sentiment &amp; Fear/Greed in More / Labs</span>
                  </label>
                  <label style={{ display: 'flex', alignItems: 'center', gap: '8px', opacity: 0.65 }}>
                    <input type="checkbox" checked={false} disabled />
                    <span><code>labs.paperTrading</code> — OFF (Analysis Only; order execution disabled)</span>
                  </label>
                </div>
              </div>
            </div>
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
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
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
                        <div className="mp-label" style={{ marginBottom: '4px' }}>1. Verdict</div>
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
                      </div>
                      <div style={{ padding: '12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '13px', display: 'grid', gap: '4px' }}>
                        <div className="mp-label">2. {signal.direction === 'hold' || signal.direction === 'abstain' ? 'Watch Levels' : 'Plan'}</div>
                        <div><strong>Summary:</strong> {signal.reason}</div>
                        {signal.invalidation_price && (
                          <div className="mp-down">
                            Invalidation:{' '}
                            {Number.isFinite(Number(signal.invalidation_price))
                              ? Number(signal.invalidation_price).toLocaleString(undefined, { maximumFractionDigits: 4 })
                              : signal.invalidation_price}
                          </div>
                        )}
                      </div>
                      <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px' }}>
                        <div className="mp-label">3. Evidence &amp; Drivers</div>
                        {signal.evidence.map((ev) => (
                          <div key={ev.evidence_id}>
                            <code>{ev.evidence_id}</code>: {ev.explanation}
                          </div>
                        ))}
                      </div>
                      {bars.length > 0 && (
                        <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px' }}>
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
                        <div style={{ padding: '10px 12px', background: 'var(--mp-surface-alt)', borderRadius: '8px', fontSize: '12px', display: 'grid', gap: '4px' }}>
                          <div><strong>RSI(14):</strong> {indicators.rsi14?.[bars.length - 1]?.toFixed(1) ?? '—'}</div>
                          <div><strong>MACD:</strong> {(indicators.macd_line?.[bars.length - 1] ?? indicators.macd?.[bars.length - 1])?.toFixed(3) ?? '—'}</div>
                          <div><strong>SMA 20/30/45:</strong> {indicators.sma20?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma30?.[bars.length - 1]?.toFixed(2) ?? '—'} / {indicators.sma45?.[bars.length - 1]?.toFixed(2) ?? '—'}</div>
                          <div><strong>S/R Levels:</strong> {clusters.slice(0, 2).map((c) => `${c.kind} ${c.level.toFixed(2)}`).join(' · ') || '—'}</div>
                        </div>
                      )}
                    </>
                  )}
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
