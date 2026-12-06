import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { IChartApi, ISeriesApi, UTCTimestamp } from 'lightweight-charts';
import { Bar, Drawing, DrawingAnchor } from '../ipc';

export type DrawingTool =
  | 'none'
  | 'trendline'
  | 'hline'
  | 'vline'
  | 'ray'
  | 'channel'
  | 'rect'
  | 'fib'
  | 'brush'
  | 'note'
  | 'measure';

interface Props {
  chart: IChartApi | null;
  series: ISeriesApi<'Candlestick'> | ISeriesApi<'Bar'> | ISeriesApi<'Line'> | null;
  bars: Bar[];
  drawings: Drawing[];
  activeTool: DrawingTool;
  selectedId: string | null;
  magnetSnap: boolean;
  onSelectDrawing: (id: string | null) => void;
  onToolDone: () => void;
  onCommitNewDrawing: (type: Exclude<DrawingTool, 'none'>, anchors: DrawingAnchor[], note?: string | null) => void;
  onUpdateDrawing: (drawing: Drawing, persist: boolean) => void;
}

interface ScreenPt {
  x: number;
  y: number;
}

const FIB_RATIOS = [0, 0.236, 0.382, 0.5, 0.618, 0.786, 1];
const FIB_COLORS = ['#64748B', '#94A3B8', '#3B82F6', '#8B5CF6', '#D97706', '#0EA5E9', '#64748B'];

function formatPrice(val: number): string {
  const abs = Math.abs(val);
  if (abs >= 1000) return val.toFixed(2);
  if (abs >= 10) return val.toFixed(3);
  if (abs >= 0.1) return val.toFixed(4);
  return val.toFixed(6);
}

function formatDuration(msDelta: number): string {
  const mins = Math.round(Math.abs(msDelta) / 60_000);
  if (mins < 60) return `${mins}m`;
  const hrs = Math.round(mins / 60);
  if (hrs < 48) return `${hrs}h`;
  return `${Math.round(hrs / 24)}d`;
}

export const ChartDrawingOverlay: React.FC<Props> = ({
  chart,
  series,
  bars,
  drawings,
  activeTool,
  selectedId,
  magnetSnap,
  onSelectDrawing,
  onToolDone,
  onCommitNewDrawing,
  onUpdateDrawing,
}) => {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const [size, setSize] = useState<{ w: number; h: number }>({ w: 800, h: 480 });
  const [renderTick, setRenderTick] = useState(0);
  const [draftAnchors, setDraftAnchors] = useState<DrawingAnchor[]>([]);
  const [hoverAnchor, setHoverAnchor] = useState<DrawingAnchor | null>(null);
  const pressOriginRef = useRef<ScreenPt | null>(null);
  const draggingBrushRef = useRef<boolean>(false);
  const draggingHandleRef = useRef<{ drawingId: string; anchorIdx: number } | null>(null);

  const bump = useCallback(() => setRenderTick((n) => n + 1), []);

  useEffect(() => {
    setDraftAnchors([]);
    setHoverAnchor(null);
    pressOriginRef.current = null;
    draggingBrushRef.current = false;
  }, [activeTool, bars]);

  useEffect(() => {
    const el = svgRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const cr = entry.contentRect;
        if (cr.width > 0 && cr.height > 0) {
          setSize({ w: cr.width, h: cr.height });
        }
      }
      bump();
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, [bump]);

  useEffect(() => {
    if (!chart) return;
    const tsApi = chart.timeScale();
    const onRange = () => bump();
    tsApi.subscribeVisibleTimeRangeChange(onRange);
    tsApi.subscribeVisibleLogicalRangeChange(onRange);
    bump();
    return () => {
      try {
        tsApi.unsubscribeVisibleTimeRangeChange(onRange);
        tsApi.unsubscribeVisibleLogicalRangeChange(onRange);
      } catch {
        // chart may already be disposed
      }
    };
  }, [chart, series, bump]);

  const toScreen = useCallback(
    (anchor: DrawingAnchor): ScreenPt | null => {
      if (!chart || !series || bars.length === 0) return null;
      const tsApi = chart.timeScale();
      const targetSec = Math.floor(anchor.ts / 1000) as UTCTimestamp;
      let x = tsApi.timeToCoordinate(targetSec) as number | null;

      if (x === null) {
        // Interpolate/extrapolate across visible bar timestamps so lines remain anchored even off-bar
        const firstBar = bars[0];
        const lastBar = bars[bars.length - 1];
        const firstX = tsApi.timeToCoordinate(Math.floor(firstBar.open_ts / 1000) as UTCTimestamp) as number | null;
        const lastX = tsApi.timeToCoordinate(Math.floor(lastBar.open_ts / 1000) as UTCTimestamp) as number | null;
        if (firstX !== null && lastX !== null && lastBar.open_ts > firstBar.open_ts) {
          const ratio = (anchor.ts - firstBar.open_ts) / (lastBar.open_ts - firstBar.open_ts);
          x = firstX + ratio * (lastX - firstX);
        } else {
          // Binary find closest neighboring bar
          let closestIdx = 0;
          let minDiff = Infinity;
          for (let i = 0; i < bars.length; i += 1) {
            const d = Math.abs(bars[i].open_ts - anchor.ts);
            if (d < minDiff) {
              minDiff = d;
              closestIdx = i;
            }
          }
          x = tsApi.logicalToCoordinate(closestIdx as never) as number | null;
        }
      }

      const y = series.priceToCoordinate(Number(anchor.price)) as number | null;
      if (x === null || y === null || Number.isNaN(x) || Number.isNaN(y)) return null;
      return { x, y };
    },
    [chart, series, bars]
  );

  const toWorld = useCallback(
    (pt: ScreenPt): DrawingAnchor | null => {
      if (!chart || !series || bars.length === 0) return null;
      const tsApi = chart.timeScale();
      const rawTime = tsApi.coordinateToTime(pt.x);
      let tsMs: number;
      if (rawTime !== null && rawTime !== undefined) {
        tsMs = Number(rawTime) * 1000;
      } else {
        const logical = tsApi.coordinateToLogical(pt.x);
        if (logical !== null && bars.length >= 2) {
          const idx = Math.max(0, Math.min(bars.length - 1, Math.round(Number(logical))));
          const stepMs = bars[bars.length - 1].open_ts - bars[bars.length - 2].open_ts;
          const extra = (Number(logical) - idx) * stepMs;
          tsMs = Math.round(bars[idx].open_ts + extra);
        } else {
          tsMs = bars[bars.length - 1].open_ts;
        }
      }

      const rawPrice = series.coordinateToPrice(pt.y);
      if (rawPrice === null || Number.isNaN(Number(rawPrice))) return null;
      let priceVal = Number(rawPrice);

      if (magnetSnap) {
        let nearest = bars[0];
        let bestDist = Infinity;
        for (const b of bars) {
          const dist = Math.abs(b.open_ts - tsMs);
          if (dist < bestDist) {
            bestDist = dist;
            nearest = b;
          }
        }
        if (nearest) {
          const candidates = [
            Number(nearest.open),
            Number(nearest.high),
            Number(nearest.low),
            Number(nearest.close),
          ];
          priceVal = candidates.reduce((best, cur) =>
            Math.abs(cur - priceVal) < Math.abs(best - priceVal) ? cur : best
          );
          if (bestDist < 12 * 3600_000) {
            tsMs = nearest.open_ts;
          }
        }
      }

      return { ts: tsMs, price: formatPrice(priceVal) };
    },
    [chart, series, bars, magnetSnap]
  );

  const localPtFromEvent = (e: React.PointerEvent<SVGSVGElement>): ScreenPt => {
    const rect = e.currentTarget.getBoundingClientRect();
    return { x: e.clientX - rect.left, y: e.clientY - rect.top };
  };

  const commitIfComplete = (tool: Exclude<DrawingTool, 'none'>, anchors: DrawingAnchor[]) => {
    if (tool === 'hline' || tool === 'vline') {
      onCommitNewDrawing(tool, [anchors[0]]);
      onToolDone();
      return true;
    }
    if (tool === 'note') {
      onCommitNewDrawing('note', [anchors[0]], 'Key level');
      onToolDone();
      return true;
    }
    if (tool === 'channel') {
      if (anchors.length >= 3) {
        onCommitNewDrawing('channel', anchors.slice(0, 3));
        onToolDone();
        return true;
      }
      return false;
    }
    if (tool === 'brush') {
      onCommitNewDrawing('brush', anchors);
      onToolDone();
      return true;
    }
    if (anchors.length >= 2) {
      onCommitNewDrawing(tool, anchors.slice(0, 2));
      onToolDone();
      return true;
    }
    return false;
  };

  const handleSvgPointerDown = (e: React.PointerEvent<SVGSVGElement>) => {
    if (draggingHandleRef.current) return;
    if (activeTool === 'none') return;
    const pt = localPtFromEvent(e);
    const anchor = toWorld(pt);
    if (!anchor) return;
    e.preventDefault();
    e.stopPropagation();

    if (activeTool === 'hline' || activeTool === 'vline' || activeTool === 'note') {
      commitIfComplete(activeTool, [anchor]);
      return;
    }
    if (activeTool === 'brush') {
      draggingBrushRef.current = true;
      pressOriginRef.current = pt;
      setDraftAnchors([anchor]);
      e.currentTarget.setPointerCapture(e.pointerId);
      return;
    }

    pressOriginRef.current = pt;
    if (draftAnchors.length === 0) {
      setDraftAnchors([anchor]);
      setHoverAnchor(anchor);
    } else if (activeTool === 'channel' && draftAnchors.length === 1) {
      setDraftAnchors([draftAnchors[0], anchor]);
      setHoverAnchor(anchor);
    } else {
      const next = [...draftAnchors, anchor];
      setDraftAnchors([]);
      setHoverAnchor(null);
      commitIfComplete(activeTool, next);
    }
  };

  const handleSvgPointerMove = (e: React.PointerEvent<SVGSVGElement>) => {
    const pt = localPtFromEvent(e);

    if (draggingHandleRef.current) {
      const { drawingId, anchorIdx } = draggingHandleRef.current;
      const drawing = drawings.find((d) => d.id === drawingId);
      const anchor = toWorld(pt);
      if (drawing && !drawing.locked && anchor) {
        const nextAnchors = drawing.anchors.map((a, i) => (i === anchorIdx ? anchor : a));
        onUpdateDrawing({ ...drawing, anchors: nextAnchors, updated_ts: Date.now() }, false);
      }
      return;
    }

    if (activeTool === 'none') return;
    const anchor = toWorld(pt);
    if (!anchor) return;
    setHoverAnchor(anchor);

    if (activeTool === 'brush' && draggingBrushRef.current) {
      setDraftAnchors((prev) => {
        const last = prev[prev.length - 1];
        if (!last) return [anchor];
        const prevPt = toScreen(last);
        if (prevPt && Math.hypot(prevPt.x - pt.x, prevPt.y - pt.y) < 5) return prev;
        return [...prev, anchor];
      });
    }
  };

  const handleSvgPointerUp = (e: React.PointerEvent<SVGSVGElement>) => {
    if (draggingHandleRef.current) {
      const { drawingId } = draggingHandleRef.current;
      draggingHandleRef.current = null;
      const drawing = drawings.find((d) => d.id === drawingId);
      if (drawing) {
        onUpdateDrawing({ ...drawing, revision: drawing.revision + 1, updated_ts: Date.now() }, true);
      }
      return;
    }

    if (activeTool === 'brush' && draggingBrushRef.current) {
      draggingBrushRef.current = false;
      const finalAnchors = draftAnchors;
      setDraftAnchors([]);
      setHoverAnchor(null);
      if (finalAnchors.length >= 2) {
        commitIfComplete('brush', finalAnchors);
      }
      return;
    }

    if (activeTool !== 'none' && draftAnchors.length === 1 && pressOriginRef.current) {
      const pt = localPtFromEvent(e);
      const dragDist = Math.hypot(pt.x - pressOriginRef.current.x, pt.y - pressOriginRef.current.y);
      pressOriginRef.current = null;
      if (dragDist >= 10) {
        const anchor = toWorld(pt);
        if (anchor) {
          if (activeTool === 'channel') {
            setDraftAnchors([draftAnchors[0], anchor]);
          } else {
            const next = [draftAnchors[0], anchor];
            setDraftAnchors([]);
            setHoverAnchor(null);
            commitIfComplete(activeTool, next);
          }
        }
      }
    }
  };

  // Preview shape if actively drawing
  const previewDrawing: Drawing | null = useMemo(() => {
    if (activeTool === 'none' || draftAnchors.length === 0) return null;
    const anchors = hoverAnchor && activeTool !== 'brush'
      ? [...draftAnchors, hoverAnchor]
      : draftAnchors;
    return {
      id: '__draft__',
      instrument_id: { venue: '', symbol: '', asset_class: 'crypto', quote_currency: '' },
      interval: '',
      workspace_id: 'main',
      drawing_type: activeTool,
      anchors,
      style_json: { color: '#38BDF8', width: 2 },
      note: activeTool === 'note' ? 'Key level' : null,
      locked: false,
      hidden: false,
      z_order: 999,
      revision: 1,
      updated_ts: Date.now(),
    };
  }, [activeTool, draftAnchors, hoverAnchor]);

  // Keep reference to renderTick so TypeScript knows coordinate projections re-evaluate on pan/zoom
  void renderTick;

  const renderShape = (d: Drawing, isDraft = false) => {
    if (d.hidden) return null;
    const isSelected = d.id === selectedId;
    const color = (typeof d.style_json?.color === 'string' && d.style_json.color) || '#38BDF8';
    const width = (typeof d.style_json?.width === 'number' && d.style_json.width) || 2;
    const pts = d.anchors.map(toScreen);
    if (pts.some((p) => p === null)) return null;
    const screenPts = pts as ScreenPt[];
    if (screenPts.length === 0) return null;

    const selectProps = isDraft
      ? {}
      : {
          style: { pointerEvents: activeTool === 'none' ? ('auto' as const) : ('none' as const), cursor: 'pointer' },
          onClick: (e: React.MouseEvent) => {
            e.stopPropagation();
            onSelectDrawing(d.id);
          },
        };

    const hitStroke = {
      stroke: 'transparent',
      strokeWidth: 14,
      fill: 'none',
      ...selectProps,
    };

    const p0 = screenPts[0];
    const p1 = screenPts[1] ?? p0;
    const p2 = screenPts[2];

    const renderHandles = () =>
      isDraft || !isSelected
        ? null
        : d.anchors.map((_, idx) => {
            const sp = screenPts[idx];
            if (!sp) return null;
            return (
              <circle
                key={`${d.id}-h-${idx}`}
                cx={sp.x}
                cy={sp.y}
                r={6}
                fill={d.locked ? '#94A3B8' : '#FFFFFF'}
                stroke={color}
                strokeWidth={2}
                style={{
                  pointerEvents: activeTool === 'none' ? 'all' : 'none',
                  cursor: d.locked ? 'not-allowed' : 'grab',
                }}
                onPointerDown={(e) => {
                  if (d.locked || activeTool !== 'none') return;
                  e.preventDefault();
                  e.stopPropagation();
                  onSelectDrawing(d.id);
                  draggingHandleRef.current = { drawingId: d.id, anchorIdx: idx };
                  svgRef.current?.setPointerCapture(e.pointerId);
                }}
              />
            );
          });

    switch (d.drawing_type) {
      case 'hline': {
        return (
          <g key={d.id}>
            <line x1={0} y1={p0.y} x2={size.w} y2={p0.y} stroke={color} strokeWidth={width} strokeDasharray={isDraft ? '5 4' : undefined} />
            <line x1={0} y1={p0.y} x2={size.w} y2={p0.y} {...hitStroke} />
            <rect x={Math.max(4, size.w - 86)} y={p0.y - 10} width={76} height={20} rx={4} fill={color} />
            <text x={Math.max(42, size.w - 48)} y={p0.y + 4} fill="#FFFFFF" fontSize="11" fontWeight="600" textAnchor="middle">
              {d.anchors[0].price}
            </text>
            {renderHandles()}
          </g>
        );
      }

      case 'vline': {
        return (
          <g key={d.id}>
            <line x1={p0.x} y1={0} x2={p0.x} y2={size.h} stroke={color} strokeWidth={width} strokeDasharray={isDraft ? '5 4' : '4 3'} />
            <line x1={p0.x} y1={0} x2={p0.x} y2={size.h} {...hitStroke} />
            {renderHandles()}
          </g>
        );
      }

      case 'ray': {
        const dx = p1.x - p0.x;
        const dy = p1.y - p0.y;
        const len = Math.hypot(dx, dy) || 1;
        const scale = Math.max(size.w, size.h) * 2 / len;
        const ex = p0.x + dx * scale;
        const ey = p0.y + dy * scale;
        return (
          <g key={d.id}>
            <line x1={p0.x} y1={p0.y} x2={ex} y2={ey} stroke={color} strokeWidth={width} strokeDasharray={isDraft ? '5 4' : undefined} />
            <line x1={p0.x} y1={p0.y} x2={ex} y2={ey} {...hitStroke} />
            {renderHandles()}
          </g>
        );
      }

      case 'channel': {
        const offsetPx = p2 ? p2.y - p1.y : 36;
        const mid0 = p0.y + offsetPx / 2;
        const mid1 = p1.y + offsetPx / 2;
        const q0y = p0.y + offsetPx;
        const q1y = p1.y + offsetPx;
        const poly = `${p0.x},${p0.y} ${p1.x},${p1.y} ${p1.x},${q1y} ${p0.x},${q0y}`;
        return (
          <g key={d.id}>
            <polygon points={poly} fill={color} fillOpacity={0.12} {...selectProps} />
            <line x1={p0.x} y1={p0.y} x2={p1.x} y2={p1.y} stroke={color} strokeWidth={width} />
            <line x1={p0.x} y1={mid0} x2={p1.x} y2={mid1} stroke={color} strokeWidth={1} strokeDasharray="4 4" />
            <line x1={p0.x} y1={q0y} x2={p1.x} y2={q1y} stroke={color} strokeWidth={width} />
            <line x1={p0.x} y1={p0.y} x2={p1.x} y2={p1.y} {...hitStroke} />
            <line x1={p0.x} y1={q0y} x2={p1.x} y2={q1y} {...hitStroke} />
            {renderHandles()}
          </g>
        );
      }

      case 'rect': {
        const x = Math.min(p0.x, p1.x);
        const y = Math.min(p0.y, p1.y);
        const w = Math.max(2, Math.abs(p1.x - p0.x));
        const h = Math.max(2, Math.abs(p1.y - p0.y));
        return (
          <g key={d.id}>
            <rect
              x={x}
              y={y}
              width={w}
              height={h}
              fill={color}
              fillOpacity={0.14}
              stroke={color}
              strokeWidth={width}
              strokeDasharray={isDraft ? '5 4' : undefined}
              {...selectProps}
            />
            {renderHandles()}
          </g>
        );
      }

      case 'fib': {
        const leftX = Math.min(p0.x, p1.x);
        const rightX = Math.max(p0.x, p1.x, leftX + 120);
        const aPrice0 = Number(d.anchors[0].price);
        const aPrice1 = Number((d.anchors[1] ?? d.anchors[0]).price);
        return (
          <g key={d.id}>
            <line x1={p0.x} y1={p0.y} x2={p1.x} y2={p1.y} stroke={color} strokeWidth={1} strokeDasharray="3 3" />
            {FIB_RATIOS.map((r, idx) => {
              const y = p0.y + (p1.y - p0.y) * r;
              const priceAtLevel = aPrice0 + (aPrice1 - aPrice0) * r;
              const c = FIB_COLORS[idx] ?? color;
              return (
                <g key={`${d.id}-fib-${r}`}>
                  <line x1={leftX} y1={y} x2={rightX} y2={y} stroke={c} strokeWidth={isSelected ? 1.8 : 1.2} strokeDasharray="4 2" />
                  <line x1={leftX} y1={y} x2={rightX} y2={y} {...hitStroke} />
                  <text x={leftX + 4} y={y - 3} fill={c} fontSize="10" fontWeight="600">
                    {(r * 100).toFixed(1)}% ({formatPrice(priceAtLevel)})
                  </text>
                </g>
              );
            })}
            {renderHandles()}
          </g>
        );
      }

      case 'brush': {
        const pointsStr = screenPts.map((pt) => `${pt.x.toFixed(1)},${pt.y.toFixed(1)}`).join(' ');
        return (
          <g key={d.id}>
            <polyline points={pointsStr} fill="none" stroke={color} strokeWidth={width} strokeLinecap="round" strokeLinejoin="round" />
            <polyline points={pointsStr} {...hitStroke} />
            {renderHandles()}
          </g>
        );
      }

      case 'note': {
        const text = d.note || 'Analyst Note';
        const boxW = Math.max(88, Math.min(220, text.length * 7 + 20));
        return (
          <g key={d.id} {...selectProps}>
            <circle cx={p0.x} cy={p0.y} r={4} fill={color} />
            <rect
              x={p0.x + 8}
              y={p0.y - 14}
              width={boxW}
              height={24}
              rx={6}
              fill="#0F172A"
              fillOpacity={0.9}
              stroke={isSelected ? '#FFFFFF' : color}
              strokeWidth={1.2}
            />
            <text x={p0.x + 16} y={p0.y + 2} fill="#F8FAFC" fontSize="11" fontWeight="600">
              {text}
            </text>
            {renderHandles()}
          </g>
        );
      }

      case 'measure': {
        const x = Math.min(p0.x, p1.x);
        const y = Math.min(p0.y, p1.y);
        const w = Math.max(2, Math.abs(p1.x - p0.x));
        const h = Math.max(2, Math.abs(p1.y - p0.y));
        const price0 = Number(d.anchors[0].price);
        const price1 = Number((d.anchors[1] ?? d.anchors[0]).price);
        const diff = price1 - price0;
        const pct = price0 !== 0 ? (diff / price0) * 100 : 0;
        const up = diff >= 0;
        const fillC = up ? '#16A34A' : '#DC2626';
        const ts0 = d.anchors[0].ts;
        const ts1 = (d.anchors[1] ?? d.anchors[0]).ts;
        const barCount = bars.filter((b) => b.open_ts >= Math.min(ts0, ts1) && b.open_ts <= Math.max(ts0, ts1)).length;
        const label = `${up ? '+' : ''}${formatPrice(diff)} (${up ? '+' : ''}${pct.toFixed(2)}%) · ${barCount} bars · ${formatDuration(ts1 - ts0)}`;
        return (
          <g key={d.id} {...selectProps}>
            <rect x={x} y={y} width={w} height={h} fill={fillC} fillOpacity={0.16} stroke={fillC} strokeWidth={1.5} strokeDasharray="4 3" />
            <line x1={p0.x} y1={p0.y} x2={p1.x} y2={p1.y} stroke={fillC} strokeWidth={1.8} />
            <rect x={x} y={Math.max(4, y - 24)} width={Math.max(190, label.length * 6.4)} height={20} rx={4} fill={fillC} />
            <text x={x + 8} y={Math.max(18, y - 10)} fill="#FFFFFF" fontSize="11" fontWeight="600">
              {label}
            </text>
            {renderHandles()}
          </g>
        );
      }

      case 'trendline':
      default: {
        return (
          <g key={d.id}>
            <line x1={p0.x} y1={p0.y} x2={p1.x} y2={p1.y} stroke={color} strokeWidth={isSelected ? width + 1 : width} strokeDasharray={isDraft ? '5 4' : undefined} />
            <line x1={p0.x} y1={p0.y} x2={p1.x} y2={p1.y} {...hitStroke} />
            {renderHandles()}
          </g>
        );
      }
    }
  };

  return (
    <svg
      ref={svgRef}
      data-testid="chart-drawing-overlay"
      style={{
        position: 'absolute',
        inset: 0,
        width: '100%',
        height: '100%',
        zIndex: 4,
        pointerEvents: activeTool !== 'none' || draggingHandleRef.current ? 'auto' : 'none',
        cursor: activeTool !== 'none' ? 'crosshair' : 'default',
        userSelect: 'none',
      }}
      onPointerDown={handleSvgPointerDown}
      onPointerMove={handleSvgPointerMove}
      onPointerUp={handleSvgPointerUp}
      onClick={() => {
        if (activeTool === 'none') onSelectDrawing(null);
      }}
    >
      {drawings.map((d) => renderShape(d, false))}
      {previewDrawing ? renderShape(previewDrawing, true) : null}
    </svg>
  );
};
