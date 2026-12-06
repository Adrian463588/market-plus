import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  CandlestickSeries,
  createChart,
  createSeriesMarkers,
  HistogramSeries,
  IChartApi,
  ISeriesApi,
  LineSeries,
  LineStyle,
  PriceScaleMode,
  SeriesMarker,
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
  SupportResistanceCluster,
} from '../ipc';

interface Props {
  instrument: Instrument;
  interval: string;
  bars: Bar[];
  indicators: Record<string, Array<number | null>>;
  patterns: DetectedPattern[];
  clusters: SupportResistanceCluster[];
  theme: 'light' | 'dark';
  loading: boolean;
  onRefresh: () => void;
  onStatusMessage: (msg: string) => void;
}

type ChartStyle = 'candlestick' | 'line' | 'heikin_ashi';
type DrawingTool = 'none' | 'trendline' | 'hline' | 'fib' | 'measure' | 'note';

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

export const ChartWorkspace: React.FC<Props> = ({
  instrument,
  interval,
  bars,
  indicators,
  patterns,
  clusters,
  theme,
  loading,
  onRefresh,
  onStatusMessage,
}) => {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const chartRef = useRef<IChartApi | null>(null);
  const mainSeriesRef = useRef<ISeriesApi<'Candlestick'> | ISeriesApi<'Line'> | null>(null);

  const [style, setStyle] = useState<ChartStyle>('candlestick');
  const [logScale, setLogScale] = useState(false);
  const [showSma7, setShowSma7] = useState(true);
  const [showSma30, setShowSma30] = useState(true);
  const [showSma20, setShowSma20] = useState(false);
  const [showSma50, setShowSma50] = useState(true);
  const [showBollinger, setShowBollinger] = useState(true);
  const [showFibonacci, setShowFibonacci] = useState(true);
  const [showWaveSignals, setShowWaveSignals] = useState(true);
  const [showRsiPane, setShowRsiPane] = useState(true);
  const [fibLevels, setFibLevels] = useState<FibonacciLevels | null>(null);
  const [showTable, setShowTable] = useState(false);
  const [tool, setTool] = useState<DrawingTool>('none');
  const [magnetSnap, setMagnetSnap] = useState(true);
  const [drawings, setDrawings] = useState<Drawing[]>([]);
  const [undoStack, setUndoStack] = useState<Drawing[][]>([]);
  const [redoStack, setRedoStack] = useState<Drawing[][]>([]);
  const [pendingAnchor, setPendingAnchor] = useState<DrawingAnchor | null>(null);
  const [replayCount, setReplayCount] = useState<number | null>(null);
  const [customExpr, setCustomExpr] = useState('close - sma(close, 20)');
  const [customSeries, setCustomSeries] = useState<Array<number | null> | null>(null);
  const [crosshairBar, setCrosshairBar] = useState<Bar | null>(null);

  const visibleBars = useMemo(() => {
    if (replayCount !== null && replayCount > 0 && replayCount <= bars.length) {
      return bars.slice(0, replayCount);
    }
    return bars;
  }, [bars, replayCount]);

  useEffect(() => {
    const key = canonicalKey(instrument.id);
    api
      .listDrawings(key, interval)
      .then(setDrawings)
      .catch(() => setDrawings([]));
    api
      .fibonacciLevels(key, interval, 120)
      .then(setFibLevels)
      .catch(() => setFibLevels(null));
  }, [instrument, interval, bars.length]);

  useEffect(() => {
    const el = containerRef.current;
    if (!el || visibleBars.length === 0) return;

    const isDark = theme === 'dark';
    const chart = createChart(el, {
      width: el.clientWidth || 720,
      height: 410,
      layout: {
        background: { color: isDark ? '#1B2535' : '#FFFFFF' },
        textColor: isDark ? '#E7EDF7' : '#17243B',
      },
      grid: {
        vertLines: { color: isDark ? '#2E3C54' : '#DCE3EF' },
        horzLines: { color: isDark ? '#2E3C54' : '#DCE3EF' },
      },
      rightPriceScale: {
        mode: logScale ? PriceScaleMode.Logarithmic : PriceScaleMode.Normal,
      },
      timeScale: {
        timeVisible: true,
        secondsVisible: false,
      },
    });
    chartRef.current = chart;

    const upColor = isDark ? '#34C38F' : '#16734D';
    const downColor = isDark ? '#F06A78' : '#B13A48';

    if (style === 'line') {
      const s = chart.addSeries(LineSeries, { color: isDark ? '#6E95F5' : '#3455A4', lineWidth: 2 });
      s.setData(
        visibleBars.map((b) => ({
          time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
          value: Number(b.close),
        }))
      );
      mainSeriesRef.current = s;
    } else {
      const s = chart.addSeries(CandlestickSeries, {
        upColor,
        downColor,
        borderUpColor: upColor,
        borderDownColor: downColor,
        wickUpColor: upColor,
        wickDownColor: downColor,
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
      mainSeriesRef.current = s;
    }

    // Volume histogram
    const vol = chart.addSeries(HistogramSeries, {
      color: isDark ? '#3A4D6D' : '#CBD7EE',
      priceFormat: { type: 'volume' },
      priceScaleId: '',
    });
    vol.priceScale().applyOptions({ scaleMargins: { top: 0.82, bottom: 0 } });
    vol.setData(
      visibleBars.map((b) => ({
        time: Math.floor(b.open_ts / 1000) as UTCTimestamp,
        value: Number(b.volume),
        color: Number(b.close) >= Number(b.open) ? `${upColor}55` : `${downColor}55`,
      }))
    );

    const addOverlay = (key: string, color: string) => {
      const arr = indicators[key];
      if (!arr || arr.length === 0) return;
      const line = chart.addSeries(LineSeries, { color, lineWidth: 1 });
      const pts = visibleBars
        .map((b, i) => {
          const val = arr[i];
          return val !== null && val !== undefined
            ? { time: Math.floor(b.open_ts / 1000) as UTCTimestamp, value: val }
            : null;
        })
        .filter((x): x is { time: UTCTimestamp; value: number } => x !== null);
      line.setData(pts);
    };

    if (showSma7) addOverlay('sma7', '#0D9488');
    if (showSma20) addOverlay('sma20', '#6366F1');
    if (showSma30) addOverlay('sma30', '#3455A4');
    if (showSma50) addOverlay('sma50', '#D97706');
    if (showBollinger) {
      addOverlay('bb_upper', '#64748B');
      addOverlay('bb_lower', '#64748B');
    }

    if (showFibonacci && fibLevels && mainSeriesRef.current) {
      const ratios: Array<[string, number, string]> = [
        ['Fib 23.6%', fibLevels.level_236, '#64748B'],
        ['Fib 38.2%', fibLevels.level_382, '#3B82F6'],
        ['Fib 50.0%', fibLevels.level_500, '#8B5CF6'],
        ['Fib 61.8%', fibLevels.level_618, '#D97706'],
        ['Fib 78.6%', fibLevels.level_786, '#94A3B8'],
      ];
      ratios.forEach(([title, price, color]) => {
        mainSeriesRef.current?.createPriceLine({
          price,
          color,
          lineWidth: 1,
          lineStyle: LineStyle.Dashed,
          axisLabelVisible: true,
          title,
        });
      });
    }

    let markerPlugin: ReturnType<typeof createSeriesMarkers<Time>> | null = null;
    if (showWaveSignals && mainSeriesRef.current) {
      const offset = bars.length - visibleBars.length;
      const wolfeMarkers: Array<SeriesMarker<Time>> = patterns
        .filter((p) => p.signal_marker === 'BUY' || p.signal_marker === 'SELL')
        .map((p): SeriesMarker<Time> | null => {
          const barIdx = (p.marker_index ?? p.detected_at_index) - offset;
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
        markerPlugin = createSeriesMarkers(mainSeriesRef.current, wolfeMarkers);
      }
      // Plot 1-3-5 and 2-4 converging channel lines for latest Wolfe Wave in visible window
      const wolfeWithChannels = [...patterns]
        .reverse()
        .find((p) => p.category === 'wolfe_wave' && (p.channel_points?.length ?? 0) === 5);
      if (wolfeWithChannels?.channel_points) {
        const pts = wolfeWithChannels.channel_points;
        const mapPt = ([barIdx, price]: [number, number]) => {
          const b = visibleBars[barIdx - offset];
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
          });
          ch135.setData(line135);
        }
        if (line24.length >= 2) {
          const ch24 = chart.addSeries(LineSeries, {
            color: '#64748B',
            lineWidth: 1,
            lineStyle: LineStyle.Dashed,
          });
          ch24.setData(line24);
        }
      }
    }

    if (showRsiPane && indicators.rsi14) {
      const rsiLine = chart.addSeries(
        LineSeries,
        { color: '#7C5AC2', lineWidth: 1 },
        1
      );
      const pts = visibleBars
        .map((b, i) => {
          const val = indicators.rsi14[i];
          return val !== null && val !== undefined
            ? { time: Math.floor(b.open_ts / 1000) as UTCTimestamp, value: val }
            : null;
        })
        .filter((x): x is { time: UTCTimestamp; value: number } => x !== null);
      rsiLine.setData(pts);
    }

    if (customSeries) {
      const cLine = chart.addSeries(LineSeries, { color: '#D97706', lineWidth: 1 }, 1);
      const pts = visibleBars
        .map((b, i) => {
          const val = customSeries[i];
          return val !== null && val !== undefined
            ? { time: Math.floor(b.open_ts / 1000) as UTCTimestamp, value: val }
            : null;
        })
        .filter((x): x is { time: UTCTimestamp; value: number } => x !== null);
      cLine.setData(pts);
    }

    // Persisted drawings rendered onto chart via price lines & line series
    drawings
      .filter((d) => !d.hidden)
      .forEach((d) => {
        if (d.drawing_type === 'hline' && d.anchors[0] && mainSeriesRef.current) {
          mainSeriesRef.current.createPriceLine({
            price: Number(d.anchors[0].price),
            color: '#3455A4',
            lineWidth: 1,
            axisLabelVisible: true,
            title: d.note ?? 'H-Line',
          });
        } else if (d.anchors.length >= 2) {
          const seg = chart.addSeries(LineSeries, {
            color: '#3455A4',
            lineWidth: 2,
          });
          const sorted = [...d.anchors].sort((a, b) => a.ts - b.ts);
          seg.setData(
            sorted.map((a) => ({
              time: Math.floor(a.ts / 1000) as UTCTimestamp,
              value: Number(a.price),
            }))
          );
        }
      });

    chart.subscribeCrosshairMove((param) => {
      if (!param.time) {
        setCrosshairBar(null);
        return;
      }
      const tsMs = Number(param.time) * 1000;
      const found = visibleBars.find((b) => Math.abs(b.open_ts - tsMs) < 1000);
      if (found) setCrosshairBar(found);
    });

    chart.subscribeClick((param) => {
      if (tool === 'none' || !param.time || !param.point || !mainSeriesRef.current) return;
      const tsMs = Number(param.time) * 1000;
      const rawPrice = mainSeriesRef.current.coordinateToPrice(param.point.y);
      if (rawPrice === null) return;
      let priceVal = Number(rawPrice);
      if (magnetSnap) {
        const bar = visibleBars.find((b) => Math.abs(b.open_ts - tsMs) < 1000);
        if (bar) {
          const candidates = [Number(bar.open), Number(bar.high), Number(bar.low), Number(bar.close)];
          priceVal = candidates.reduce((best, cur) =>
            Math.abs(cur - priceVal) < Math.abs(best - priceVal) ? cur : best
          );
        }
      }
      const anchor: DrawingAnchor = { ts: tsMs, price: priceVal.toFixed(4) };
      if (tool === 'hline' || tool === 'note') {
        const nextDrawing: Drawing = {
          id: `dr-${Date.now()}`,
          instrument_id: instrument.id,
          interval,
          workspace_id: 'main',
          drawing_type: tool,
          anchors: [anchor],
          style_json: { color: '#3455A4' },
          note: tool === 'note' ? 'Analyst note' : null,
          locked: false,
          hidden: false,
          z_order: drawings.length + 1,
          revision: 1,
          updated_ts: Date.now(),
        };
        persistDrawing(nextDrawing);
      } else if (!pendingAnchor) {
        setPendingAnchor(anchor);
        onStatusMessage(`First anchor set at ${anchor.price}; click second bar to complete ${tool}.`);
      } else {
        const nextDrawing: Drawing = {
          id: `dr-${Date.now()}`,
          instrument_id: instrument.id,
          interval,
          workspace_id: 'main',
          drawing_type: tool,
          anchors: [pendingAnchor, anchor],
          style_json: { color: '#3455A4' },
          note: null,
          locked: false,
          hidden: false,
          z_order: drawings.length + 1,
          revision: 1,
          updated_ts: Date.now(),
        };
        setPendingAnchor(null);
        persistDrawing(nextDrawing);
      }
    });

    const onResize = () => {
      if (containerRef.current) {
        chart.applyOptions({ width: containerRef.current.clientWidth });
      }
    };
    window.addEventListener('resize', onResize);
    chart.timeScale().fitContent();

    return () => {
      window.removeEventListener('resize', onResize);
      markerPlugin?.detach();
      chart.remove();
      chartRef.current = null;
      mainSeriesRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [visibleBars, theme, style, logScale, showSma7, showSma20, showSma30, showSma50, showBollinger, showFibonacci, showWaveSignals, showRsiPane, fibLevels, patterns, drawings, customSeries, tool, magnetSnap, pendingAnchor]);

  const persistDrawing = async (d: Drawing) => {
    setUndoStack((prev) => [...prev, drawings]);
    setRedoStack([]);
    const next = [...drawings, d];
    setDrawings(next);
    setTool('none');
    try {
      await api.saveDrawing(d);
      onStatusMessage(`Saved ${d.drawing_type} annotation.`);
    } catch (err) {
      onStatusMessage(String(err));
    }
  };

  const handleUndo = () => {
    const prev = undoStack[undoStack.length - 1];
    if (!prev) return;
    setUndoStack((s) => s.slice(0, -1));
    setRedoStack((r) => [...r, drawings]);
    setDrawings(prev);
  };

  const handleRedo = () => {
    const next = redoStack[redoStack.length - 1];
    if (!next) return;
    setRedoStack((r) => r.slice(0, -1));
    setUndoStack((u) => [...u, drawings]);
    setDrawings(next);
  };

  const handleDeleteDrawing = async (id: string) => {
    setUndoStack((prev) => [...prev, drawings]);
    setDrawings((prev) => prev.filter((d) => d.id !== id));
    try {
      await api.deleteDrawing(id);
    } catch {
      // ignore if browser preview
    }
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
      const vals = await api.evalCustomIndicator(canonicalKey(instrument.id), interval, customExpr);
      setCustomSeries(vals);
      onStatusMessage(`Evaluated custom expression: ${customExpr}`);
    } catch (err) {
      onStatusMessage(String(err));
    }
  };

  const lastBar = visibleBars[visibleBars.length - 1];

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
      <div className="mp-card" style={{ padding: '10px 14px', display: 'flex', flexWrap: 'wrap', gap: '8px', alignItems: 'center' }}>
        <select
          aria-label="Chart Style"
          className="mp-input"
          value={style}
          onChange={(e) => setStyle(e.target.value as ChartStyle)}
        >
          <option value="candlestick">Candlestick</option>
          <option value="heikin_ashi">Heikin-Ashi</option>
          <option value="line">Line</option>
        </select>

        <button className={`mp-btn ${logScale ? 'mp-btn-primary' : ''}`} onClick={() => setLogScale((v) => !v)}>
          Log Scale
        </button>
        <button className={`mp-btn ${showSma7 ? 'mp-btn-primary' : ''}`} onClick={() => setShowSma7((v) => !v)}>
          MA7
        </button>
        <button className={`mp-btn ${showSma20 ? 'mp-btn-primary' : ''}`} onClick={() => setShowSma20((v) => !v)}>
          MA20
        </button>
        <button className={`mp-btn ${showSma30 ? 'mp-btn-primary' : ''}`} onClick={() => setShowSma30((v) => !v)}>
          MA30
        </button>
        <button className={`mp-btn ${showSma50 ? 'mp-btn-primary' : ''}`} onClick={() => setShowSma50((v) => !v)}>
          MA50
        </button>
        <button className={`mp-btn ${showBollinger ? 'mp-btn-primary' : ''}`} onClick={() => setShowBollinger((v) => !v)}>
          Bollinger
        </button>
        <button className={`mp-btn ${showFibonacci ? 'mp-btn-primary' : ''}`} onClick={() => setShowFibonacci((v) => !v)}>
          Fibonacci
        </button>
        <button className={`mp-btn ${showWaveSignals ? 'mp-btn-primary' : ''}`} onClick={() => setShowWaveSignals((v) => !v)}>
          Wolfe Signals
        </button>
        <button className={`mp-btn ${showRsiPane ? 'mp-btn-primary' : ''}`} onClick={() => setShowRsiPane((v) => !v)}>
          RSI(14)
        </button>

        <span style={{ borderLeft: '1px solid var(--mp-border)', height: '24px' }} />

        {(['trendline', 'hline', 'fib', 'measure', 'note'] as DrawingTool[]).map((dt) => (
          <button
            key={dt}
            className={`mp-btn ${tool === dt ? 'mp-btn-primary' : ''}`}
            onClick={() => {
              setPendingAnchor(null);
              setTool(tool === dt ? 'none' : dt);
            }}
          >
            {dt}
          </button>
        ))}

        <button className={`mp-btn ${magnetSnap ? 'mp-btn-primary' : ''}`} onClick={() => setMagnetSnap((v) => !v)}>
          Magnet: {magnetSnap ? 'ON' : 'OFF'}
        </button>
        <button className="mp-btn" onClick={handleUndo} disabled={undoStack.length === 0}>
          Undo
        </button>
        <button className="mp-btn" onClick={handleRedo} disabled={redoStack.length === 0}>
          Redo
        </button>
        <button className="mp-btn" onClick={handleExportPng} disabled={visibleBars.length === 0}>
          Export PNG
        </button>
        <button className="mp-btn" onClick={() => setShowTable((v) => !v)}>
          {showTable ? 'Hide OHLCV Table' : 'Accessible Table'}
        </button>
      </div>

      <div className="mp-card" style={{ padding: '12px' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '8px', flexWrap: 'wrap', gap: '8px' }}>
          <div>
            <strong>{instrument.id.symbol}</strong> <span className="mp-muted">({instrument.id.venue} · {instrument.timezone})</span>
            {crosshairBar || lastBar ? (
              <span style={{ marginLeft: '12px', fontSize: '13px' }}>
                O {(crosshairBar ?? lastBar).open} · H {(crosshairBar ?? lastBar).high} · L {(crosshairBar ?? lastBar).low} · C <strong>{(crosshairBar ?? lastBar).close}</strong>
                {(crosshairBar ?? lastBar).volume_kind === 'tick_volume' && (
                  <span className="mp-badge mp-badge-amber" style={{ marginLeft: '8px' }}>TICK VOLUME ONLY</span>
                )}
              </span>
            ) : null}
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <label style={{ fontSize: '12px' }}>
              Replay:
              <input
                type="range"
                aria-label="Bar replay scrubber"
                min={Math.min(20, bars.length)}
                max={Math.max(20, bars.length)}
                value={replayCount ?? bars.length}
                disabled={bars.length < 20}
                onChange={(e) => setReplayCount(Number(e.target.value))}
                style={{ marginLeft: '6px', verticalAlign: 'middle' }}
              />
            </label>
            {replayCount !== null && (
              <button className="mp-btn" onClick={() => setReplayCount(null)}>
                Live End
              </button>
            )}
          </div>
        </div>

        {loading ? (
          <div role="status" style={{ height: '410px', display: 'grid', placeItems: 'center', background: 'var(--mp-surface-alt)', borderRadius: '8px' }}>
            Loading market history...
          </div>
        ) : visibleBars.length === 0 ? (
          <div style={{ height: '320px', display: 'grid', placeItems: 'center', background: 'var(--mp-surface-alt)', borderRadius: '8px', textAlign: 'center', padding: '24px' }}>
            <div>
              <p>No historical bars cached for <strong>{instrument.id.symbol}</strong>.</p>
              <button className="mp-btn mp-btn-primary" onClick={onRefresh}>
                Fetch Authorized Data / Refresh
              </button>
            </div>
          </div>
        ) : (
          <div ref={containerRef} style={{ width: '100%', height: '410px' }} />
        )}

        <div style={{ display: 'flex', justifyContent: 'space-between', marginTop: '8px', fontSize: '12px' }} className="mp-muted">
          <span>Chart powered by TradingView Lightweight Charts (Apache-2.0)</span>
          <span>
            Confirmed S/R Clusters: {clusters.slice(0, 3).map((c) => `${c.kind} ${c.level.toFixed(2)} (${c.touches}x)`).join(' · ') || 'None yet'}
          </span>
        </div>
      </div>

      <div className="mp-card" style={{ display: 'flex', gap: '8px', alignItems: 'center', flexWrap: 'wrap' }}>
        <label htmlFor="custom-ind-expr" style={{ fontWeight: 600 }}>Custom Expression (IN-10):</label>
        <input
          id="custom-ind-expr"
          className="mp-input"
          style={{ flex: 1, minWidth: '220px' }}
          value={customExpr}
          onChange={(e) => setCustomExpr(e.target.value)}
        />
        <button className="mp-btn" onClick={handleEvalCustom}>Evaluate</button>
      </div>

      {patterns.length > 0 && (
        <div className="mp-card">
          <strong>Causal Patterns Confirmed (Zero Lookahead)</strong>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap', marginTop: '8px' }}>
            {patterns.slice(-6).map((p, i) => (
              <span key={`${p.name}-${i}`} className={`mp-badge ${p.bias === 'bullish' ? 'mp-badge-up' : p.bias === 'bearish' ? 'mp-badge-down' : 'mp-badge-blue'}`}>
                {p.name} ({p.bias}) · Inv {p.invalidation_price.toFixed(2)}
              </span>
            ))}
          </div>
        </div>
      )}

      {drawings.length > 0 && (
        <div className="mp-card">
          <strong>Persisted Drawings ({drawings.length})</strong>
          <table className="mp-table" style={{ marginTop: '8px' }}>
            <thead>
              <tr>
                <th>Type</th>
                <th>Anchors</th>
                <th>Note</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {drawings.map((d) => (
                <tr key={d.id}>
                  <td>{d.drawing_type}</td>
                  <td>{d.anchors.map((a) => a.price).join(' → ')}</td>
                  <td>{d.note ?? '—'}</td>
                  <td>
                    <button className="mp-btn mp-btn-danger" onClick={() => handleDeleteDrawing(d.id)}>
                      Delete
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {showTable && visibleBars.length > 0 && (
        <div className="mp-card">
          <strong>Accessible OHLCV Data Table (Latest 25 Bars)</strong>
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
              {visibleBars.slice(-25).reverse().map((b) => (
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
