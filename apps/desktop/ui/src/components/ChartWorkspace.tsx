import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  BarSeries,
  CandlestickSeries,
  createChart,
  createSeriesMarkers,
  HistogramSeries,
  IChartApi,
  IPriceLine,
  ISeriesApi,
  ISeriesMarkersPluginApi,
  LineSeries,
  LineStyle,
  Logical,
  LogicalRange,
  PriceScaleMode,
  SeriesMarker,
  SeriesType,
  Time,
  UTCTimestamp,
} from 'lightweight-charts';
import {
  api,
  Bar,
  canonicalKey,
  DetectedPattern,
  Drawing,
  DrawingAnchor,
  FibonacciLevels,
  Instrument,
  LiveQuote,
  SupportResistanceCluster,
} from '../ipc';
import { ChartDrawingOverlay, DrawingTool } from './ChartDrawingOverlay';

export interface PlanOverlay {
  entryLow?: number;
  entryHigh?: number;
  stop?: number;
  tp1?: number;
  tp2?: number;
  isWatchOnly?: boolean;
}

export interface ChartWorkspaceProps {
  instrument: Instrument;
  interval: string;
  rangeCode: string;
  rangeTrigger?: number;
  bars: Bar[];
  quote: LiveQuote | null;
  indicators: Record<string, Array<number | null>>;
  patterns: DetectedPattern[];
  clusters: SupportResistanceCluster[];
  theme: 'light' | 'dark';
  loading: boolean;
  staleLabel?: string | null;
  planLines?: PlanOverlay | null;
  onIntervalChange: (iv: string) => void;
  onRangeChange: (range: string) => void;
  onRefresh: () => void;
  onStatusMessage: (msg: string) => void;
}

type ChartStyle = 'candlestick' | 'ohlc' | 'heikin_ashi' | 'line';

const TIMEFRAMES = ['1m', '5m', '15m', '30m', '1h', '4h', '1d', '1w', '1M'] as const;
const RANGES = ['1D', '5D', '1M', '3M', '6M', '1Y', 'All'] as const;

const TOOL_ITEMS: Array<{ id: DrawingTool; label: string; short: string }> = [
  { id: 'none', label: 'Cursor / Pan', short: '+' },
  { id: 'trendline', label: 'Trendline', short: '╱' },
  { id: 'hline', label: 'Horizontal Line', short: '—' },
  { id: 'vline', label: 'Vertical Line', short: '│' },
  { id: 'ray', label: 'Ray', short: '↗' },
  { id: 'channel', label: 'Parallel Channel', short: '∥' },
  { id: 'rect', label: 'Rectangle', short: '▭' },
  { id: 'fib', label: 'Fib Retracement', short: 'Fib' },
  { id: 'brush', label: 'Freehand Brush', short: '~' },
  { id: 'note', label: 'Text Note', short: 'T' },
  { id: 'measure', label: 'Price Measure', short: 'Δ' },
];

const DRAWING_COLORS = ['#38BDF8', '#3455A4', '#F59E0B', '#10B981', '#EF4444', '#A855F7'];

function toHeikinAshi(bars: Bar[]) {
  const out: Array<{ time: UTCTimestamp; open: number; high: number; low: number; close: number }> = [];
  let prevOpen = 0;
  let prevClose = 0;
  bars.forEach((b, i) => {
    const o = Number(b.open);
    const h = Number(b.high);
    const l = Number(b.low);
    const c = Number(b.close);
    const haClose = (o + h + l + c) / 4;
    const haOpen = i === 0 ? (o + c) / 2 : (prevOpen + prevClose) / 2;
    const haHigh = Math.max(h, haOpen, haClose);
    const haLow = Math.min(l, haOpen, haClose);
    prevOpen = haOpen;
    prevClose = haClose;
    out.push({
      time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
      open: haOpen,
      high: haHigh,
      low: haLow,
      close: haClose,
    });
  });
  return out;
}

const RANGE_SECONDS: Record<string, number> = {
  '1D': 86_400,
  '5D': 5 * 86_400,
  '1M': 30 * 86_400,
  '3M': 90 * 86_400,
  '6M': 180 * 86_400,
  '1Y': 365 * 86_400,
};

function alignSeriesPoints(
  visibleBars: Bar[],
  totalBarsLen: number,
  values: Array<number | null> | undefined
): Array<{ time: UTCTimestamp; value: number }> {
  if (!values || values.length === 0 || visibleBars.length === 0) return [];
  const shift = values.length - totalBarsLen;
  const pts: Array<{ time: UTCTimestamp; value: number }> = [];
  for (let i = 0; i < visibleBars.length; i++) {
    const val = values[i + shift];
    if (val !== null && val !== undefined && Number.isFinite(val)) {
      pts.push({
        time: Math.floor(visibleBars[i].open_ts / 1000) as UTCTimestamp,
        value: val,
      });
    }
  }
  return pts;
}

function applyRangeWindow(chart: IChartApi, visibleBars: Bar[], rangeCode: string) {
  const ts = chart.timeScale();
  if (rangeCode === 'All' || visibleBars.length < 2) {
    ts.fitContent();
    return;
  }
  const spanSec = RANGE_SECONDS[rangeCode];
  if (!spanSec) {
    ts.fitContent();
    return;
  }
  const firstSec = Math.floor(visibleBars[0].open_ts / 1000);
  const lastSec = Math.floor(visibleBars[visibleBars.length - 1].open_ts / 1000);
  const targetFrom = lastSec - spanSec;
  if (targetFrom <= firstSec) {
    ts.fitContent();
    return;
  }
  try {
    ts.setVisibleRange({
      from: targetFrom as Time,
      to: lastSec as Time,
    });
  } catch {
    ts.fitContent();
  }
}

export const ChartWorkspace: React.FC<ChartWorkspaceProps> = ({
  instrument,
  interval,
  rangeCode,
  rangeTrigger = 0,
  bars,
  quote,
  indicators,
  patterns,
  clusters,
  theme,
  loading,
  staleLabel,
  planLines,
  onIntervalChange,
  onRangeChange,
  onRefresh,
  onStatusMessage,
}) => {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const chartRef = useRef<IChartApi | null>(null);
  const [chartObj, setChartObj] = useState<IChartApi | null>(null);
  const [seriesObj, setSeriesObj] = useState<
    ISeriesApi<'Candlestick'> | ISeriesApi<'Bar'> | ISeriesApi<'Line'> | null
  >(null);

  const [style, setStyle] = useState<ChartStyle>('candlestick');
  const [logScale, setLogScale] = useState(false);
  const [fullscreen, setFullscreen] = useState(false);
  const [showIndicatorsMenu, setShowIndicatorsMenu] = useState(false);
  const [showDrawingsList, setShowDrawingsList] = useState(false);

  const [showSma7, setShowSma7] = useState(false);
  const [showSma20, setShowSma20] = useState(true);
  const [showSma30, setShowSma30] = useState(true);
  const [showSma45, setShowSma45] = useState(true);
  const [showSma50, setShowSma50] = useState(false);
  const [showBollinger, setShowBollinger] = useState(true);
  const [showFibonacci, setShowFibonacci] = useState(false);
  const [showWaveSignals, setShowWaveSignals] = useState(true);
  const [showRsiPane, setShowRsiPane] = useState(true);
  const [showMacdPane, setShowMacdPane] = useState(false);
  const [showStochPane, setShowStochPane] = useState(false);
  const [showPlanLines, setShowPlanLines] = useState(false);

  const [fibLevels, setFibLevels] = useState<FibonacciLevels | null>(null);
  const [showTable, setShowTable] = useState(false);

  const [tool, setTool] = useState<DrawingTool>('none');
  const [selectedDrawingId, setSelectedDrawingId] = useState<string | null>(null);
  const [magnetSnap, setMagnetSnap] = useState(true);
  const [drawings, setDrawings] = useState<Drawing[]>([]);
  const [undoStack, setUndoStack] = useState<Drawing[][]>([]);
  const [redoStack, setRedoStack] = useState<Drawing[][]>([]);

  const [replayCount, setReplayCount] = useState<number | null>(null);
  const [customExpr, setCustomExpr] = useState('close - sma(close, 20)');
  const [customSeries, setCustomSeries] = useState<Array<number | null> | null>(null);
  const [crosshairBar, setCrosshairBar] = useState<Bar | null>(null);
  const [isViewingHistory, setIsViewingHistory] = useState(false);

  const instrumentKey = canonicalKey(instrument.id);
  const reqKeyRef = useRef<string>('');
  const visibleBarsRef = useRef<Bar[]>([]);
  const mainSeriesRef = useRef<ISeriesApi<'Candlestick'> | ISeriesApi<'Bar'> | ISeriesApi<'Line'> | null>(null);
  const volSeriesRef = useRef<ISeriesApi<'Histogram'> | null>(null);
  const overlaySeriesRefs = useRef<Array<ISeriesApi<SeriesType>>>([]);
  const markerPluginRef = useRef<ISeriesMarkersPluginApi<Time> | null>(null);
  const priceLineRefs = useRef<IPriceLine[]>([]);
  const savedLogicalRangeRef = useRef<LogicalRange | null>(null);
  const programmaticRangeRef = useRef(false);
  const ignoreRangeUntilRef = useRef<number>(0);
  const lastCameraScopeRef = useRef<string>('');
  const lastRangeTriggerRef = useRef<number>(rangeTrigger);
  const lastMainMetaRef = useRef<{
    scope: string;
    style: ChartStyle;
    replayCount: number | null;
    firstTs: number;
    secondTs: number | null;
    count: number;
  } | null>(null);

  const visibleBars = useMemo(() => {
    if (replayCount !== null && replayCount > 0 && replayCount <= bars.length) {
      return bars.slice(0, replayCount);
    }
    return bars;
  }, [bars, replayCount]);
  visibleBarsRef.current = visibleBars;
  const hasBars = visibleBars.length > 0;

  useEffect(() => {
    setReplayCount(null);
    setCrosshairBar(null);
    setSelectedDrawingId(null);
    setUndoStack([]);
    setRedoStack([]);
  }, [instrumentKey, interval]);

  // Isolate drawings & auto-fibonacci strictly per active instrumentKey + interval
  useEffect(() => {
    const scope = `${instrumentKey}:all`;
    reqKeyRef.current = scope;
    api
      .listDrawings(instrumentKey)
      .then((list) => {
        if (reqKeyRef.current === scope) setDrawings(list);
      })
      .catch(() => {
        if (reqKeyRef.current === scope) setDrawings([]);
      });
    api
      .fibonacciLevels(instrumentKey, interval, 120)
      .then((fib) => {
        if (reqKeyRef.current === scope) setFibLevels(fib);
      })
      .catch(() => {
        if (reqKeyRef.current === scope) setFibLevels(null);
      });
  }, [instrumentKey, interval, bars.length]);

  const handleCommitNewDrawing = useCallback(
    async (
      drawingType: Exclude<DrawingTool, 'none'>,
      anchors: DrawingAnchor[],
      note?: string | null
    ) => {
      const nextDrawing: Drawing = {
        id: `dr-${Date.now()}-${Math.floor(Math.random() * 1000)}`,
        instrument_id: instrument.id,
        interval,
        workspace_id: 'main',
        drawing_type: drawingType,
        anchors,
        style_json: { color: '#38BDF8', width: 2 },
        note: note ?? null,
        locked: false,
        hidden: false,
        z_order: drawings.length + 1,
        revision: 1,
        updated_ts: Date.now(),
      };
      setUndoStack((prev) => [...prev, drawings]);
      setRedoStack([]);
      setDrawings((prev) => [...prev, nextDrawing]);
      setSelectedDrawingId(nextDrawing.id);
      try {
        await api.saveDrawing(nextDrawing);
        onStatusMessage(`Saved ${drawingType} on ${instrument.id.symbol}.`);
      } catch (err) {
        onStatusMessage(String(err));
      }
    },
    [drawings, instrument.id, interval, onStatusMessage]
  );

  const handleUpdateDrawing = useCallback(
    async (updated: Drawing, persist: boolean) => {
      setDrawings((prev) => prev.map((d) => (d.id === updated.id ? updated : d)));
      if (persist) {
        try {
          await api.saveDrawing(updated);
        } catch (err) {
          onStatusMessage(String(err));
        }
      }
    },
    [onStatusMessage]
  );

  const handleDeleteDrawing = useCallback(
    async (id: string) => {
      const target = drawings.find((d) => d.id === id);
      if (target?.locked) {
        onStatusMessage('Unlock drawing before deleting.');
        return;
      }
      setUndoStack((prev) => [...prev, drawings]);
      setRedoStack([]);
      setDrawings((prev) => prev.filter((d) => d.id !== id));
      if (selectedDrawingId === id) setSelectedDrawingId(null);
      try {
        await api.deleteDrawing(id);
      } catch {
        // ignore if preview
      }
    },
    [drawings, onStatusMessage, selectedDrawingId]
  );

  const syncDrawingListToDisk = useCallback(async (previous: Drawing[], target: Drawing[]) => {
    try {
      const prevIds = new Set(previous.map((d) => d.id));
      const nextIds = new Set(target.map((d) => d.id));
      for (const oldId of prevIds) {
        if (!nextIds.has(oldId)) await api.deleteDrawing(oldId);
      }
      for (const d of target) {
        await api.saveDrawing(d);
      }
    } catch {
      // ignore in preview
    }
  }, []);

  const handleUndo = useCallback(() => {
    const prev = undoStack[undoStack.length - 1];
    if (!prev) return;
    setUndoStack((s) => s.slice(0, -1));
    setRedoStack((r) => [...r, drawings]);
    setDrawings(prev);
    void syncDrawingListToDisk(drawings, prev);
  }, [drawings, syncDrawingListToDisk, undoStack]);

  const handleRedo = useCallback(() => {
    const next = redoStack[redoStack.length - 1];
    if (!next) return;
    setRedoStack((r) => r.slice(0, -1));
    setUndoStack((u) => [...u, drawings]);
    setDrawings(next);
    void syncDrawingListToDisk(drawings, next);
  }, [drawings, redoStack, syncDrawingListToDisk]);

  // Global keyboard shortcuts for chart annotations (T/H/F/R tools, Esc, Delete, Ctrl+Z, Ctrl+Y)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (document.activeElement as HTMLElement | null)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if (!e.ctrlKey && !e.metaKey && !e.altKey) {
        const lower = e.key.toLowerCase();
        if (lower === 't') {
          setTool((prev) => (prev === 'trendline' ? 'none' : 'trendline'));
          return;
        }
        if (lower === 'h') {
          setTool((prev) => (prev === 'hline' ? 'none' : 'hline'));
          return;
        }
        if (lower === 'f') {
          setTool((prev) => (prev === 'fib' ? 'none' : 'fib'));
          return;
        }
        if (lower === 'r') {
          setTool((prev) => (prev === 'rect' ? 'none' : 'rect'));
          return;
        }
      }
      if (e.key === 'Escape') {
        if (tool !== 'none') {
          setTool('none');
        } else if (fullscreen) {
          setFullscreen(false);
        } else {
          setSelectedDrawingId(null);
        }
      } else if ((e.key === 'Delete' || e.key === 'Backspace') && selectedDrawingId) {
        e.preventDefault();
        void handleDeleteDrawing(selectedDrawingId);
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z' && !e.shiftKey) {
        e.preventDefault();
        handleUndo();
      } else if (
        ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y') ||
        ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === 'z')
      ) {
        e.preventDefault();
        handleRedo();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [fullscreen, handleDeleteDrawing, handleRedo, handleUndo, selectedDrawingId, tool]);

  // 1. Chart instance lifecycle — created once per theme/scale/fullscreen/presence, never destroyed by ticks or indicator changes
  useEffect(() => {
    const el = containerRef.current;
    if (!el || !hasBars) {
      chartRef.current = null;
      setChartObj(null);
      setSeriesObj(null);
      mainSeriesRef.current = null;
      volSeriesRef.current = null;
      overlaySeriesRefs.current = [];
      markerPluginRef.current = null;
      priceLineRefs.current = [];
      lastMainMetaRef.current = null;
      return;
    }

    const isDark = theme === 'dark';
    const chartHeight = fullscreen ? Math.max(480, window.innerHeight - 200) : 480;
    const chart = createChart(el, {
      width: el.clientWidth || 760,
      height: chartHeight,
      layout: {
        background: { color: isDark ? '#151E2E' : '#FFFFFF' },
        textColor: isDark ? '#E7EDF7' : '#17243B',
      },
      grid: {
        vertLines: { color: isDark ? '#243147' : '#E7EDF6' },
        horzLines: { color: isDark ? '#243147' : '#E7EDF6' },
      },
      rightPriceScale: {
        visible: true,
        borderColor: isDark ? '#2E3C54' : '#DCE3EF',
        mode: logScale ? PriceScaleMode.Logarithmic : PriceScaleMode.Normal,
      },
      timeScale: {
        visible: true,
        borderColor: isDark ? '#2E3C54' : '#DCE3EF',
        timeVisible: true,
        secondsVisible: false,
      },
      crosshair: {
        mode: 1,
      },
    });
    chartRef.current = chart;
    setChartObj(chart);
    mainSeriesRef.current = null;
    volSeriesRef.current = null;
    overlaySeriesRefs.current = [];
    markerPluginRef.current = null;
    priceLineRefs.current = [];
    lastMainMetaRef.current = null;

    chart.subscribeCrosshairMove((param) => {
      if (!param.time) {
        setCrosshairBar(null);
        return;
      }
      const tsMs = Number(param.time) * 1000;
      const found = visibleBarsRef.current.find((b) => Math.abs(b.open_ts - tsMs) < 1000);
      if (found) setCrosshairBar(found);
    });

    const handleLogicalRangeChange = (lr: LogicalRange | null) => {
      if (programmaticRangeRef.current || Date.now() < ignoreRangeUntilRef.current || !lr) return;
      savedLogicalRangeRef.current = lr;
      const len = visibleBarsRef.current.length;
      setIsViewingHistory(len > 5 && lr.to < len - 2.5);
    };
    chart.timeScale().subscribeVisibleLogicalRangeChange(handleLogicalRangeChange);

    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const w = entry.contentRect.width;
        if (w > 100) {
          chart.applyOptions({ width: w });
        }
      }
    });
    ro.observe(el);

    return () => {
      ro.disconnect();
      chart.timeScale().unsubscribeVisibleLogicalRangeChange(handleLogicalRangeChange);
      try {
        markerPluginRef.current?.detach();
      } catch {
        // chart removal cleans plugins
      }
      chart.remove();
      chartRef.current = null;
      mainSeriesRef.current = null;
      volSeriesRef.current = null;
      overlaySeriesRefs.current = [];
      markerPluginRef.current = null;
      priceLineRefs.current = [];
      lastMainMetaRef.current = null;
      setChartObj(null);
      setSeriesObj(null);
    };
  }, [theme, logScale, fullscreen, hasBars]);

  // 2. Main price & volume series lifecycle — uses incremental update() on live ticks and preserves historical pan viewport
  useEffect(() => {
    const chart = chartObj;
    if (!chart || visibleBars.length === 0) return;

    const isDark = theme === 'dark';
    const upColor = isDark ? '#34C38F' : '#16734D';
    const downColor = isDark ? '#F06A78' : '#B13A48';
    const cameraScope = `${instrumentKey}:${interval}`;
    const prevMeta = lastMainMetaRef.current;

    const sameBase =
      prevMeta !== null &&
      prevMeta.scope === cameraScope &&
      prevMeta.style === style &&
      prevMeta.replayCount === replayCount &&
      mainSeriesRef.current !== null &&
      volSeriesRef.current !== null;

    const isTickUpdateSameWindow =
      sameBase &&
      visibleBars[0].open_ts === prevMeta.firstTs &&
      visibleBars.length >= prevMeta.count &&
      visibleBars.length <= prevMeta.count + 2;

    const isRingRoll =
      sameBase &&
      prevMeta.secondTs !== null &&
      visibleBars[0].open_ts === prevMeta.secondTs &&
      visibleBars.length === prevMeta.count;

    if ((isTickUpdateSameWindow || isRingRoll) && mainSeriesRef.current && volSeriesRef.current) {
      const ha = style === 'heikin_ashi' ? toHeikinAshi(visibleBars) : null;
      const startUpdate = Math.max(0, prevMeta.count - 1);
      for (let i = startUpdate; i < visibleBars.length; i++) {
        const b = visibleBars[i];
        const t = Math.floor(b.open_ts / 1000) as UTCTimestamp;
        if (style === 'line') {
          (mainSeriesRef.current as ISeriesApi<'Line'>).update({ time: t, value: Number(b.close) });
        } else if (style === 'heikin_ashi' && ha) {
          (mainSeriesRef.current as ISeriesApi<'Candlestick'>).update(ha[i]);
        } else {
          (mainSeriesRef.current as ISeriesApi<'Candlestick' | 'Bar'>).update({
            time: t,
            open: Number(b.open),
            high: Number(b.high),
            low: Number(b.low),
            close: Number(b.close),
          });
        }
        volSeriesRef.current.update({
          time: t,
          value: Number(b.volume),
          color: Number(b.close) >= Number(b.open) ? `${upColor}55` : `${downColor}55`,
        });
      }
      if (isRingRoll && savedLogicalRangeRef.current) {
        savedLogicalRangeRef.current = {
          from: ((savedLogicalRangeRef.current.from as number) - 1) as Logical,
          to: ((savedLogicalRangeRef.current.to as number) - 1) as Logical,
        };
      }
      lastMainMetaRef.current = {
        scope: cameraScope,
        style,
        replayCount,
        firstTs: visibleBars[0].open_ts,
        secondTs: visibleBars[1]?.open_ts ?? null,
        count: visibleBars.length,
      };
      if (lastRangeTriggerRef.current !== rangeTrigger) {
        lastRangeTriggerRef.current = rangeTrigger;
        programmaticRangeRef.current = true;
        savedLogicalRangeRef.current = null;
        setIsViewingHistory(false);
        applyRangeWindow(chart, visibleBars, rangeCode);
        programmaticRangeRef.current = false;
      }
      return;
    }

    // Remove previous main + volume + overlay plugins before recreating main series
    try {
      markerPluginRef.current?.detach();
    } catch {
      // ignore
    }
    markerPluginRef.current = null;
    for (const pl of priceLineRefs.current) {
      try {
        mainSeriesRef.current?.removePriceLine(pl);
      } catch {
        // ignore
      }
    }
    priceLineRefs.current = [];
    for (const s of overlaySeriesRefs.current) {
      try {
        chart.removeSeries(s);
      } catch {
        // ignore
      }
    }
    overlaySeriesRefs.current = [];
    if (mainSeriesRef.current) {
      try {
        chart.removeSeries(mainSeriesRef.current);
      } catch {
        // ignore
      }
      mainSeriesRef.current = null;
    }
    if (volSeriesRef.current) {
      try {
        chart.removeSeries(volSeriesRef.current);
      } catch {
        // ignore
      }
      volSeriesRef.current = null;
    }

    let mainSeries: ISeriesApi<'Candlestick'> | ISeriesApi<'Bar'> | ISeriesApi<'Line'>;
    if (style === 'line') {
      const s = chart.addSeries(LineSeries, {
        color: isDark ? '#6E95F5' : '#3455A4',
        lineWidth: 2,
        lastValueVisible: true,
        priceLineVisible: true,
      });
      s.setData(
        visibleBars.map((b) => ({
          time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
          value: Number(b.close),
        }))
      );
      mainSeries = s;
    } else if (style === 'ohlc') {
      const s = chart.addSeries(BarSeries, {
        upColor,
        downColor,
        lastValueVisible: true,
        priceLineVisible: true,
      });
      s.setData(
        visibleBars.map((b) => ({
          time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
          open: Number(b.open),
          high: Number(b.high),
          low: Number(b.low),
          close: Number(b.close),
        }))
      );
      mainSeries = s;
    } else {
      const s = chart.addSeries(CandlestickSeries, {
        upColor,
        downColor,
        borderUpColor: upColor,
        borderDownColor: downColor,
        wickUpColor: upColor,
        wickDownColor: downColor,
        lastValueVisible: true,
        priceLineVisible: true,
      });
      const data =
        style === 'heikin_ashi'
          ? toHeikinAshi(visibleBars)
          : visibleBars.map((b) => ({
              time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
              open: Number(b.open),
              high: Number(b.high),
              low: Number(b.low),
              close: Number(b.close),
            }));
      s.setData(data);
      mainSeries = s;
    }
    mainSeriesRef.current = mainSeries;
    setSeriesObj(mainSeries);

    const vol = chart.addSeries(HistogramSeries, {
      color: isDark ? '#3A4D6D' : '#CBD7EE',
      priceFormat: { type: 'volume' },
      priceScaleId: '',
    });
    vol.priceScale().applyOptions({ scaleMargins: { top: 0.84, bottom: 0 } });
    vol.setData(
      visibleBars.map((b) => ({
        time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
        value: Number(b.volume),
        color: Number(b.close) >= Number(b.open) ? `${upColor}55` : `${downColor}55`,
      }))
    );
    volSeriesRef.current = vol;

    lastMainMetaRef.current = {
      scope: cameraScope,
      style,
      replayCount,
      firstTs: visibleBars[0].open_ts,
      secondTs: visibleBars[1]?.open_ts ?? null,
      count: visibleBars.length,
    };

    const scopeChanged = lastCameraScopeRef.current !== cameraScope;
    const rangeClicked = lastRangeTriggerRef.current !== rangeTrigger;
    lastCameraScopeRef.current = cameraScope;
    lastRangeTriggerRef.current = rangeTrigger;

    programmaticRangeRef.current = true;
    if (scopeChanged || rangeClicked || !savedLogicalRangeRef.current) {
      savedLogicalRangeRef.current = null;
      setIsViewingHistory(false);
      applyRangeWindow(chart, visibleBars, rangeCode);
    } else {
      try {
        chart.timeScale().setVisibleLogicalRange(savedLogicalRangeRef.current);
      } catch {
        applyRangeWindow(chart, visibleBars, rangeCode);
      }
    }
    programmaticRangeRef.current = false;
  }, [chartObj, visibleBars, theme, style, instrumentKey, interval, replayCount, rangeCode, rangeTrigger]);

  // 3. Indicators, oscillator sub-panes, price lines & BUY/SELL markers — decoupled from camera resets & aligned from tail
  useEffect(() => {
    const chart = chartObj;
    const mainSeries = mainSeriesRef.current;
    if (!chart || !mainSeries || seriesObj !== mainSeries || visibleBars.length === 0) return;

    try {
      markerPluginRef.current?.detach();
    } catch {
      // ignore
    }
    markerPluginRef.current = null;
    for (const pl of priceLineRefs.current) {
      try {
        mainSeries.removePriceLine(pl);
      } catch {
        // ignore
      }
    }
    priceLineRefs.current = [];
    for (const s of overlaySeriesRefs.current) {
      try {
        chart.removeSeries(s);
      } catch {
        // ignore
      }
    }
    overlaySeriesRefs.current = [];

    const totalLen = bars.length;
    const addOverlay = (key: string, color: string) => {
      const pts = alignSeriesPoints(visibleBars, totalLen, indicators[key]);
      if (pts.length === 0) return;
      const line = chart.addSeries(LineSeries, { color, lineWidth: 1, priceLineVisible: false });
      line.setData(pts);
      overlaySeriesRefs.current.push(line);
    };

    if (showSma7) addOverlay('sma7', '#0D9488');
    if (showSma20) addOverlay('sma20', '#6366F1');
    if (showSma30) addOverlay('sma30', '#3455A4');
    if (showSma45) addOverlay('sma45', '#F59E0B');
    if (showSma50) addOverlay('sma50', '#D97706');
    if (showBollinger) {
      addOverlay('bb_upper', '#64748B');
      addOverlay('bb_lower', '#64748B');
    }

    if (showPlanLines && planLines) {
      const levels: Array<[string, number | undefined, string]> = [
        [planLines.isWatchOnly ? 'Watch Low' : 'Entry Low', planLines.entryLow, '#3B82F6'],
        [planLines.isWatchOnly ? 'Watch High' : 'Entry High', planLines.entryHigh, '#3B82F6'],
        ['Stop / Inval', planLines.stop, '#EF4444'],
        ['TP1', planLines.tp1, '#16A34A'],
        ['TP2', planLines.tp2, '#15803D'],
      ];
      levels.forEach(([title, price, color]) => {
        if (typeof price === 'number' && Number.isFinite(price)) {
          priceLineRefs.current.push(
            mainSeries.createPriceLine({
              price,
              color,
              lineWidth: 1,
              lineStyle: LineStyle.Dashed,
              axisLabelVisible: true,
              title,
            })
          );
        }
      });
    }

    if (showFibonacci && fibLevels) {
      const ratios: Array<[string, number, string]> = [
        ['Fib 23.6%', fibLevels.level_236, '#64748B'],
        ['Fib 38.2%', fibLevels.level_382, '#3B82F6'],
        ['Fib 50.0%', fibLevels.level_500, '#8B5CF6'],
        ['Fib 61.8%', fibLevels.level_618, '#D97706'],
        ['Fib 78.6%', fibLevels.level_786, '#94A3B8'],
      ];
      ratios.forEach(([title, price, color]) => {
        priceLineRefs.current.push(
          mainSeries.createPriceLine({
            price,
            color,
            lineWidth: 1,
            lineStyle: LineStyle.Dashed,
            axisLabelVisible: true,
            title,
          })
        );
      });
    }

    if (showWaveSignals) {
      const refLen = Math.max(
        bars.length,
        indicators.rsi14?.length ?? 0,
        indicators.sma20?.length ?? 0,
        indicators.macd_line?.length ?? 0,
        indicators.macd?.length ?? 0
      );
      const shift = refLen - bars.length;
      const wolfeMarkers: Array<SeriesMarker<Time>> = patterns
        .filter((p) => p.signal_marker === 'BUY' || p.signal_marker === 'SELL')
        .map((p): SeriesMarker<Time> | null => {
          const barIdx = (p.marker_index ?? p.detected_at_index) - shift;
          const b = visibleBars[barIdx];
          if (!b) return null;
          const isBuy = p.signal_marker === 'BUY';
          return {
            time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
            position: isBuy ? 'belowBar' : 'aboveBar',
            color: isBuy ? '#16A34A' : '#DC2626',
            shape: isBuy ? 'arrowUp' : 'arrowDown',
            text: isBuy ? 'BUY W5' : 'SELL W5',
          };
        })
        .filter((m): m is SeriesMarker<Time> => m !== null)
        .sort((a, b) => Number(a.time) - Number(b.time));
      if (wolfeMarkers.length > 0) {
        markerPluginRef.current = createSeriesMarkers(mainSeries, wolfeMarkers);
      }
      const wolfeWithChannels = [...patterns]
        .reverse()
        .find((p) => p.category === 'wolfe_wave' && (p.channel_points?.length ?? 0) === 5);
      if (wolfeWithChannels?.channel_points) {
        const pts = wolfeWithChannels.channel_points;
        const mapPt = ([barIdx, price]: [number, number]) => {
          const b = visibleBars[barIdx - shift];
          return b ? { time: Math.floor(b.open_ts / 1000) as UTCTimestamp, value: price } : null;
        };
        const line135 = [pts[0], pts[2], pts[4]]
          .map(mapPt)
          .filter((x): x is { time: UTCTimestamp; value: number } => x !== null);
        const line24 = [pts[1], pts[3]]
          .map(mapPt)
          .filter((x): x is { time: UTCTimestamp; value: number } => x !== null);
        const isBuy = wolfeWithChannels.signal_marker === 'BUY';
        if (line135.length >= 2) {
          const ch135 = chart.addSeries(LineSeries, {
            color: isBuy ? '#16A34A' : '#DC2626',
            lineWidth: 1,
            lineStyle: LineStyle.Dashed,
            priceLineVisible: false,
          });
          ch135.setData(line135);
          overlaySeriesRefs.current.push(ch135);
        }
        if (line24.length >= 2) {
          const ch24 = chart.addSeries(LineSeries, {
            color: '#64748B',
            lineWidth: 1,
            lineStyle: LineStyle.Dashed,
            priceLineVisible: false,
          });
          ch24.setData(line24);
          overlaySeriesRefs.current.push(ch24);
        }
      }
    }

    if (showRsiPane && indicators.rsi14) {
      const pts = alignSeriesPoints(visibleBars, totalLen, indicators.rsi14);
      if (pts.length > 0) {
        const rsiLine = chart.addSeries(
          LineSeries,
          { color: '#7C5AC2', lineWidth: 1, priceLineVisible: false },
          1
        );
        rsiLine.setData(pts);
        overlaySeriesRefs.current.push(rsiLine);
      }
    }

    const macdArr = indicators.macd_line ?? indicators.macd;
    if (showMacdPane && macdArr) {
      const pts = alignSeriesPoints(visibleBars, totalLen, macdArr);
      if (pts.length > 0) {
        const paneIdx = showRsiPane ? 2 : 1;
        const macdLine = chart.addSeries(
          LineSeries,
          { color: '#38BDF8', lineWidth: 1, priceLineVisible: false },
          paneIdx
        );
        macdLine.setData(pts);
        overlaySeriesRefs.current.push(macdLine);
      }
    }

    if (showStochPane && indicators.stoch_k) {
      const kPts = alignSeriesPoints(visibleBars, totalLen, indicators.stoch_k);
      const paneIdx = 1 + (showRsiPane ? 1 : 0) + (showMacdPane ? 1 : 0);
      if (kPts.length > 0) {
        const stochK = chart.addSeries(
          LineSeries,
          { color: '#38BDF8', lineWidth: 1, priceLineVisible: false },
          paneIdx
        );
        stochK.setData(kPts);
        overlaySeriesRefs.current.push(stochK);
      }
      if (indicators.stoch_d) {
        const dPts = alignSeriesPoints(visibleBars, totalLen, indicators.stoch_d);
        if (dPts.length > 0) {
          const stochD = chart.addSeries(
            LineSeries,
            { color: '#F59E0B', lineWidth: 1, priceLineVisible: false },
            paneIdx
          );
          stochD.setData(dPts);
          overlaySeriesRefs.current.push(stochD);
        }
      }
    }

    if (customSeries) {
      const pts = alignSeriesPoints(visibleBars, totalLen, customSeries);
      if (pts.length > 0) {
        const cLine = chart.addSeries(LineSeries, { color: '#D97706', lineWidth: 1, priceLineVisible: false }, 1);
        cLine.setData(pts);
        overlaySeriesRefs.current.push(cLine);
      }
    }
  }, [
    chartObj,
    seriesObj,
    visibleBars,
    bars.length,
    indicators,
    patterns,
    fibLevels,
    planLines,
    showSma7,
    showSma20,
    showSma30,
    showSma45,
    showSma50,
    showBollinger,
    showFibonacci,
    showWaveSignals,
    showRsiPane,
    showMacdPane,
    showStochPane,
    showPlanLines,
    customSeries,
  ]);

  const handleFitChart = () => {
    savedLogicalRangeRef.current = null;
    setIsViewingHistory(false);
    programmaticRangeRef.current = true;
    ignoreRangeUntilRef.current = Date.now() + 250;
    chartRef.current?.timeScale().fitContent();
    programmaticRangeRef.current = false;
  };

  const handleJumpToLatest = () => {
    savedLogicalRangeRef.current = null;
    setIsViewingHistory(false);
    programmaticRangeRef.current = true;
    ignoreRangeUntilRef.current = Date.now() + 500;
    const ts = chartRef.current?.timeScale();
    ts?.scrollToRealTime();
    if (ts && typeof ts.scrollToPosition === 'function') {
      ts.scrollToPosition(0, false);
    }
    programmaticRangeRef.current = false;
  };

  const handleExportPng = () => {
    if (!chartRef.current) return;
    const canvas = chartRef.current.takeScreenshot();
    const url = canvas.toDataURL('image/png');
    const a = document.createElement('a');
    a.href = url;
    a.download = `${instrument.id.symbol}-${interval}.png`;
    a.click();
    onStatusMessage(`Exported chart PNG (${instrument.id.symbol}-${interval}.png).`);
  };

  const handleEvalCustom = async () => {
    try {
      const vals = await api.evalCustomIndicator(instrumentKey, interval, customExpr);
      setCustomSeries(vals);
      onStatusMessage(`Evaluated custom expression: ${customExpr}`);
    } catch (err) {
      onStatusMessage(String(err));
    }
  };

  const lastBar = visibleBars[visibleBars.length - 1];
  const prevBar = visibleBars.length >= 2 ? visibleBars[visibleBars.length - 2] : undefined;
  const activeBar = crosshairBar ?? lastBar;
  const selectedDrawing = drawings.find((d) => d.id === selectedDrawingId) ?? null;

  const livePrice = quote?.price ?? (lastBar ? Number(lastBar.close) : null);
  const pctChange =
    quote?.change_pct ??
    (lastBar && prevBar && Number(prevBar.close) !== 0
      ? ((Number(lastBar.close) - Number(prevBar.close)) / Number(prevBar.close)) * 100
      : null);

  return (
    <div
      style={{
        display: 'flex',
        flexDirection: 'column',
        gap: '10px',
        position: fullscreen ? 'fixed' : 'relative',
        inset: fullscreen ? '0' : undefined,
        zIndex: fullscreen ? 45 : undefined,
        background: fullscreen ? 'var(--mp-bg)' : undefined,
        padding: fullscreen ? '12px' : undefined,
      }}
    >
      {/* Compact Quote Header + Provenance + Market State */}
      <div
        className="mp-card"
        style={{
          padding: '10px 14px',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: '12px',
          flexWrap: 'wrap',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
          <div>
            <div style={{ display: 'flex', alignItems: 'baseline', gap: '8px' }}>
              <strong style={{ fontSize: '18px' }}>{instrument.id.symbol}</strong>
              <span className="mp-muted" style={{ fontSize: '13px' }}>{instrument.name}</span>
            </div>
            <div className="mp-muted" style={{ fontSize: '11px' }}>
              {instrument.id.venue} · {instrument.id.quote_currency} · {quote?.provider_id ?? lastBar?.provider_id ?? 'Cached / Pending'}
              {quote && Number.isFinite(quote.as_of_ts) ? ` · Updated ${new Date(quote.as_of_ts).toISOString().slice(11, 19)} UTC` : ''}
            </div>
          </div>

          {livePrice !== null && (
            <div style={{ display: 'flex', alignItems: 'baseline', gap: '8px', fontVariantNumeric: 'tabular-nums' }}>
              <span style={{ fontSize: '20px', fontWeight: 700 }}>
                {livePrice >= 1000 ? livePrice.toLocaleString(undefined, { maximumFractionDigits: 2 }) : livePrice}
              </span>
              {pctChange !== null && (
                <span className={`mp-badge ${pctChange >= 0 ? 'mp-badge-up' : 'mp-badge-down'}`}>
                  {pctChange >= 0 ? '▲ +' : '▼ '}
                  {pctChange.toFixed(2)}%
                </span>
              )}
            </div>
          )}

          {quote && (
            <span
              className={`mp-badge ${
                quote.market_state === 'LIVE' || quote.market_state === 'Live stream'
                  ? 'mp-badge-up'
                  : quote.market_state === 'DELAYED' || quote.market_state === 'Polled'
                  ? 'mp-badge-amber'
                  : 'mp-badge-blue'
              }`}
            >
              {quote.market_state}
            </span>
          )}
          {staleLabel && <span className="mp-badge mp-badge-amber">{staleLabel}</span>}
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: '6px', flexWrap: 'wrap' }}>
          <button className="mp-btn mp-btn-primary" onClick={onRefresh} disabled={loading}>
            Refresh Prices
          </button>
          <button className="mp-btn" onClick={() => setFullscreen((f) => !f)}>
            {fullscreen ? 'Exit Fullscreen' : 'Fullscreen'}
          </button>
        </div>
      </div>

      {/* Timeframe, Style, Indicators & Utility Bar */}
      <div
        className="mp-card"
        style={{
          padding: '8px 12px',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: '8px',
          flexWrap: 'wrap',
        }}
      >
        <div role="group" aria-label="Timeframe bar" style={{ display: 'flex', gap: '4px', flexWrap: 'wrap' }}>
          {TIMEFRAMES.map((tf) => (
            <button
              key={tf}
              className={`mp-btn-ghost ${interval === tf ? 'mp-btn-primary' : ''}`}
              aria-pressed={interval === tf}
              onClick={() => onIntervalChange(tf)}
              style={{ minHeight: '30px', padding: '2px 8px', fontSize: '12px' }}
            >
              {tf}
            </button>
          ))}
        </div>

        <div style={{ display: 'flex', gap: '6px', alignItems: 'center', flexWrap: 'wrap' }}>
          <select
            aria-label="Chart Style"
            className="mp-input"
            value={style}
            onChange={(e) => setStyle(e.target.value as ChartStyle)}
            style={{ minHeight: '30px', padding: '2px 8px', fontSize: '12px' }}
          >
            <option value="candlestick">Candles</option>
            <option value="ohlc">OHLC Bars</option>
            <option value="heikin_ashi">Heikin-Ashi</option>
            <option value="line">Line</option>
          </select>

          {planLines && (
            <button
              className={`mp-btn ${showPlanLines ? 'mp-btn-primary' : ''}`}
              aria-pressed={showPlanLines}
              style={{ minHeight: '30px', padding: '2px 10px', fontSize: '12px' }}
              onClick={() => setShowPlanLines((v) => !v)}
            >
              Show Plan
            </button>
          )}

          <button
            className={`mp-btn ${showIndicatorsMenu ? 'mp-btn-primary' : ''}`}
            style={{ minHeight: '30px', padding: '2px 10px', fontSize: '12px' }}
            onClick={() => setShowIndicatorsMenu((v) => !v)}
          >
            Indicators
          </button>

          <button
            className={`mp-btn ${logScale ? 'mp-btn-primary' : ''}`}
            style={{ minHeight: '30px', padding: '2px 8px', fontSize: '12px' }}
            onClick={() => setLogScale((v) => !v)}
          >
            Log
          </button>

          <button
            className="mp-btn"
            style={{ minHeight: '30px', padding: '2px 8px', fontSize: '12px' }}
            onClick={handleFitChart}
            disabled={visibleBars.length === 0}
          >
            Fit
          </button>

          {isViewingHistory && (
            <button
              className="mp-btn mp-btn-primary"
              style={{ minHeight: '30px', padding: '2px 8px', fontSize: '12px', whiteSpace: 'nowrap' }}
              onClick={handleJumpToLatest}
            >
              Jump to Latest →
            </button>
          )}

          <button
            className="mp-btn"
            style={{ minHeight: '30px', padding: '2px 8px', fontSize: '12px' }}
            onClick={handleExportPng}
            disabled={visibleBars.length === 0}
          >
            PNG
          </button>

          <button
            className="mp-btn"
            style={{ minHeight: '30px', padding: '2px 8px', fontSize: '12px' }}
            onClick={() => setShowTable((v) => !v)}
          >
            {showTable ? 'Hide Table' : 'Table'}
          </button>
        </div>
      </div>

      {showIndicatorsMenu && (
        <div
          className="mp-card"
          style={{ padding: '8px 12px', display: 'flex', gap: '6px', flexWrap: 'wrap', alignItems: 'center' }}
        >
          {[
            ['MA20', showSma20, setShowSma20],
            ['MA30', showSma30, setShowSma30],
            ['MA45', showSma45, setShowSma45],
            ['MA7', showSma7, setShowSma7],
            ['MA50', showSma50, setShowSma50],
            ['Bollinger', showBollinger, setShowBollinger],
            ['Auto Fib', showFibonacci, setShowFibonacci],
            ['Wolfe W5', showWaveSignals, setShowWaveSignals],
            ['RSI(14)', showRsiPane, setShowRsiPane],
            ['MACD', showMacdPane, setShowMacdPane],
            ['Stoch(14,3)', showStochPane, setShowStochPane],
          ].map(([label, val, setter]) => (
            <button
              key={label as string}
              className={`mp-btn ${val ? 'mp-btn-primary' : ''}`}
              style={{ minHeight: '28px', padding: '2px 8px', fontSize: '12px' }}
              onClick={() => (setter as React.Dispatch<React.SetStateAction<boolean>>)((x) => !x)}
            >
              {label as string}
            </button>
          ))}
        </div>
      )}

      {/* Selected Drawing Properties Strip */}
      {selectedDrawing && (
        <div
          className="mp-card"
          style={{
            padding: '8px 12px',
            display: 'flex',
            alignItems: 'center',
            gap: '8px',
            flexWrap: 'wrap',
            background: 'var(--mp-surface-alt)',
          }}
        >
          <strong style={{ fontSize: '12px' }}>Selected: {selectedDrawing.drawing_type}</strong>
          <div style={{ display: 'flex', gap: '4px' }}>
            {DRAWING_COLORS.map((c) => (
              <button
                key={c}
                aria-label={`Color ${c}`}
                onClick={() =>
                  void handleUpdateDrawing(
                    {
                      ...selectedDrawing,
                      style_json: { ...selectedDrawing.style_json, color: c },
                      revision: selectedDrawing.revision + 1,
                      updated_ts: Date.now(),
                    },
                    true
                  )
                }
                style={{
                  width: '18px',
                  height: '18px',
                  borderRadius: '4px',
                  background: c,
                  border: selectedDrawing.style_json?.color === c ? '2px solid #FFF' : '1px solid var(--mp-border)',
                  cursor: 'pointer',
                }}
              />
            ))}
          </div>
          {selectedDrawing.drawing_type === 'note' && (
            <input
              aria-label="Drawing note text"
              className="mp-input"
              style={{ minHeight: '28px', fontSize: '12px', width: '160px' }}
              value={selectedDrawing.note ?? ''}
              onChange={(e) =>
                void handleUpdateDrawing(
                  { ...selectedDrawing, note: e.target.value, updated_ts: Date.now() },
                  true
                )
              }
            />
          )}
          <button
            className={`mp-btn ${selectedDrawing.locked ? 'mp-btn-primary' : ''}`}
            style={{ minHeight: '28px', padding: '2px 8px', fontSize: '12px' }}
            onClick={() =>
              void handleUpdateDrawing(
                { ...selectedDrawing, locked: !selectedDrawing.locked, updated_ts: Date.now() },
                true
              )
            }
          >
            {selectedDrawing.locked ? 'Unlock' : 'Lock'}
          </button>
          <button
            className="mp-btn"
            style={{ minHeight: '28px', padding: '2px 8px', fontSize: '12px' }}
            onClick={() =>
              void handleUpdateDrawing(
                { ...selectedDrawing, hidden: !selectedDrawing.hidden, updated_ts: Date.now() },
                true
              )
            }
          >
            {selectedDrawing.hidden ? 'Show' : 'Hide'}
          </button>
          <button
            className="mp-btn mp-btn-danger"
            style={{ minHeight: '28px', padding: '2px 8px', fontSize: '12px' }}
            onClick={() => void handleDeleteDrawing(selectedDrawing.id)}
          >
            Delete
          </button>
        </div>
      )}

      {/* Main Terminal Surface: Left Drawing Rail + Interactive Chart Canvas + Overlay */}
      <div className="mp-card" style={{ padding: '10px' }}>
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            marginBottom: '6px',
            flexWrap: 'wrap',
            gap: '8px',
          }}
        >
          <div style={{ fontSize: '12px', fontVariantNumeric: 'tabular-nums' }}>
            {activeBar ? (
              <span>
                O <strong>{activeBar.open}</strong> · H <strong>{activeBar.high}</strong> · L{' '}
                <strong>{activeBar.low}</strong> · C <strong>{activeBar.close}</strong> · V{' '}
                <span className="mp-muted">{activeBar.volume}</span>
                {activeBar.volume_kind === 'tick_volume' && (
                  <span className="mp-badge mp-badge-amber" style={{ marginLeft: '6px' }}>
                    TICK VOLUME ONLY
                  </span>
                )}
              </span>
            ) : (
              <span className="mp-muted">Hover or load bars to inspect OHLCV values</span>
            )}
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <span className="mp-muted" style={{ fontSize: '11px' }}>
              {tool !== 'none'
                ? `Drawing: ${tool} (Click or drag on chart · Esc cancel)`
                : `${drawings.filter((d) => !d.hidden).length} drawings`}
            </span>
            <label style={{ fontSize: '11px' }}>
              Replay:
              <input
                type="range"
                aria-label="Bar replay scrubber"
                min={Math.min(20, bars.length)}
                max={Math.max(20, bars.length)}
                value={replayCount ?? bars.length}
                disabled={bars.length < 20}
                onChange={(e) => setReplayCount(Number(e.target.value))}
                style={{ marginLeft: '6px', verticalAlign: 'middle', width: '90px' }}
              />
            </label>
          </div>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: '44px minmax(0, 1fr)', gap: '8px', alignItems: 'stretch' }}>
          {/* Left Vertical Drawing Tool Rail */}
          <aside
            aria-label="Drawing tools"
            style={{
              display: 'flex',
              flexDirection: 'column',
              gap: '4px',
              background: 'var(--mp-surface-alt)',
              borderRadius: '8px',
              padding: '4px',
              border: '1px solid var(--mp-border)',
            }}
          >
            {TOOL_ITEMS.map((tItem) => (
              <button
                key={tItem.id}
                title={tItem.label}
                aria-label={tItem.label}
                aria-pressed={tool === tItem.id}
                className={`mp-btn-ghost ${tool === tItem.id ? 'mp-btn-primary' : ''}`}
                onClick={() => setTool((cur) => (cur === tItem.id ? 'none' : tItem.id))}
                style={{ minHeight: '30px', padding: '2px 0', fontSize: '12px', textAlign: 'center', width: '100%' }}
              >
                {tItem.short}
              </button>
            ))}
            <hr className="mp-divider" style={{ margin: '2px 0' }} />
            <button
              title={`Magnet Snap (${magnetSnap ? 'ON' : 'OFF'})`}
              aria-label="Toggle Magnet Snap"
              aria-pressed={magnetSnap}
              className={`mp-btn-ghost ${magnetSnap ? 'mp-btn-primary' : ''}`}
              onClick={() => setMagnetSnap((v) => !v)}
              style={{ minHeight: '28px', padding: '2px 0', fontSize: '11px', width: '100%' }}
            >
              Mag
            </button>
            <button
              title="Undo drawing (Ctrl+Z)"
              aria-label="Undo drawing"
              className="mp-btn-ghost"
              disabled={undoStack.length === 0}
              onClick={handleUndo}
              style={{ minHeight: '28px', padding: '2px 0', fontSize: '11px', width: '100%' }}
            >
              ↶
            </button>
            <button
              title="Redo drawing (Ctrl+Y)"
              aria-label="Redo drawing"
              className="mp-btn-ghost"
              disabled={redoStack.length === 0}
              onClick={handleRedo}
              style={{ minHeight: '28px', padding: '2px 0', fontSize: '11px', width: '100%' }}
            >
              ↷
            </button>
            <button
              title="Manage Drawings"
              aria-label="Toggle Drawings List"
              className={`mp-btn-ghost ${showDrawingsList ? 'mp-btn-primary' : ''}`}
              onClick={() => setShowDrawingsList((v) => !v)}
              style={{ minHeight: '28px', padding: '2px 0', fontSize: '10px', width: '100%' }}
            >
              ({drawings.length})
            </button>
          </aside>

          {/* Chart Canvas + Interactive SVG Drawing Layer */}
          <div style={{ position: 'relative', minHeight: fullscreen ? '520px' : '480px', width: '100%' }}>
            {loading && visibleBars.length === 0 ? (
              <div
                role="status"
                style={{
                  height: '480px',
                  display: 'grid',
                  placeItems: 'center',
                  background: 'var(--mp-surface-alt)',
                  borderRadius: '8px',
                }}
              >
                Loading {instrument.id.symbol} history...
              </div>
            ) : visibleBars.length === 0 ? (
              <div
                style={{
                  height: '480px',
                  display: 'grid',
                  placeItems: 'center',
                  background: 'var(--mp-surface-alt)',
                  borderRadius: '8px',
                  textAlign: 'center',
                  padding: '24px',
                }}
              >
                <div>
                  {quote?.provider_id === 'gold_api'
                    ? <p>Gold spot quote available. Historical candles require a configured Twelve Data feed.</p>
                    : <p>No price bars cached for <strong>{instrument.id.symbol}</strong> ({interval}).</p>}
                  <button className="mp-btn mp-btn-primary" onClick={onRefresh}>
                    Fetch Live / Refresh
                  </button>
                </div>
              </div>
            ) : (
              <>
                <div ref={containerRef} style={{ width: '100%', height: fullscreen ? 'calc(100vh - 200px)' : '480px' }} />
                <ChartDrawingOverlay
                  chart={chartObj}
                  series={seriesObj}
                  bars={visibleBars}
                  drawings={drawings}
                  activeTool={tool}
                  selectedId={selectedDrawingId}
                  magnetSnap={magnetSnap}
                  onSelectDrawing={setSelectedDrawingId}
                  onToolDone={() => setTool('none')}
                  onCommitNewDrawing={handleCommitNewDrawing}
                  onUpdateDrawing={handleUpdateDrawing}
                />
              </>
            )}
          </div>
        </div>

        {/* Bottom Range Bar + Chart Footer */}
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            marginTop: '8px',
            flexWrap: 'wrap',
            gap: '8px',
          }}
        >
          <div role="group" aria-label="Historical range bar" style={{ display: 'flex', gap: '4px' }}>
            {RANGES.map((r) => (
              <button
                key={r}
                className={`mp-btn-ghost ${rangeCode === r ? 'mp-btn-primary' : ''}`}
                aria-pressed={rangeCode === r}
                onClick={() => onRangeChange(r)}
                style={{ minHeight: '28px', padding: '2px 8px', fontSize: '12px' }}
              >
                {r}
              </button>
            ))}
          </div>
          <span className="mp-muted" style={{ fontSize: '11px' }}>
            S/R: {clusters.slice(0, 3).map((c) => `${c.kind} ${c.level.toFixed(2)} (${c.touches}x)`).join(' · ') || 'No S/R clusters yet'}
          </span>
        </div>
      </div>

      {/* Persisted Drawings Manager (Collapsible) */}
      {showDrawingsList && drawings.length > 0 && (
        <div className="mp-card">
          <strong>Persisted Annotations for {instrument.id.symbol} ({drawings.length})</strong>
          <table className="mp-table" style={{ marginTop: '8px' }}>
            <thead>
              <tr>
                <th>Type</th>
                <th>Anchors</th>
                <th>Note</th>
                <th>State</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {drawings.map((d) => (
                <tr key={d.id}>
                  <td>{d.drawing_type}</td>
                  <td>{d.anchors.slice(0, 3).map((a) => a.price).join(' → ')}</td>
                  <td>{d.note ?? '—'}</td>
                  <td>
                    {d.locked ? 'Locked ' : ''}
                    {d.hidden ? 'Hidden' : 'Visible'}
                  </td>
                  <td style={{ display: 'flex', gap: '4px' }}>
                    <button
                      className="mp-btn"
                      style={{ minHeight: '28px', padding: '2px 8px' }}
                      onClick={() => setSelectedDrawingId(d.id)}
                    >
                      Edit
                    </button>
                    <button
                      className="mp-btn mp-btn-danger"
                      style={{ minHeight: '28px', padding: '2px 8px' }}
                      onClick={() => void handleDeleteDrawing(d.id)}
                    >
                      Delete
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {/* Compact Causal Patterns & Custom Expression */}
      {patterns.length > 0 && (
        <div className="mp-card" style={{ padding: '10px 14px' }}>
          <strong style={{ fontSize: '12px' }}>Causal Patterns (Zero Lookahead)</strong>
          <div style={{ display: 'flex', gap: '6px', flexWrap: 'wrap', marginTop: '6px' }}>
            {patterns.slice(-6).map((p, i) => (
              <span
                key={`${p.name}-${i}`}
                className={`mp-badge ${
                  p.bias === 'bullish' ? 'mp-badge-up' : p.bias === 'bearish' ? 'mp-badge-down' : 'mp-badge-blue'
                }`}
              >
                {p.name} ({p.bias}) · Inv {p.invalidation_price.toFixed(2)}
              </span>
            ))}
          </div>
        </div>
      )}

      <div className="mp-card" style={{ padding: '10px 14px', display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
        <label htmlFor="custom-ind-expr" style={{ fontWeight: 600, fontSize: '12px' }}>
          Custom Expr:
        </label>
        <input
          id="custom-ind-expr"
          className="mp-input"
          style={{ flex: 1, minWidth: '200px', minHeight: '30px', fontSize: '12px' }}
          value={customExpr}
          onChange={(e) => setCustomExpr(e.target.value)}
        />
        <button className="mp-btn" style={{ minHeight: '30px', padding: '2px 10px' }} onClick={handleEvalCustom}>
          Evaluate
        </button>
      </div>

      {showTable && visibleBars.length > 0 && (
        <div className="mp-card">
          <strong>OHLCV Data Table (Latest 25 Bars)</strong>
          <table className="mp-table" style={{ marginTop: '8px' }}>
            <thead>
              <tr>
                <th>Open Time (UTC)</th>
                <th>Open</th>
                <th>High</th>
                <th>Low</th>
                <th>Close</th>
                <th>Volume</th>
                <th>Kind</th>
              </tr>
            </thead>
            <tbody>
              {visibleBars
                .slice(-25)
                .reverse()
                .map((b) => (
                  <tr key={b.open_ts}>
                    <td>{new Date(b.open_ts).toISOString().slice(0, 16).replace('T', ' ')}</td>
                    <td>{b.open}</td>
                    <td>{b.high}</td>
                    <td>{b.low}</td>
                    <td>{b.close}</td>
                    <td>{b.volume}</td>
                    <td>{b.volume_kind}</td>
                  </tr>
                ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};
