import { act, fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import '@testing-library/jest-dom/vitest';
import type { Bar, DetectedPattern, Instrument } from '../ipc';

const mockState = vi.hoisted(() => ({
  createChartCalls: 0,
  fitContentCalls: 0,
  scrollToRealTimeCalls: 0,
  setVisibleRangeCalls: 0,
  seriesSetDataCalls: [] as Array<{ len: number }>,
  seriesUpdateCalls: [] as Array<Record<string, unknown>>,
  markersCalls: [] as Array<Array<{ text?: string }>>,
  logicalRangeListeners: [] as Array<(lr: { from: number; to: number } | null) => void>,
}));

vi.mock('lightweight-charts', () => {
  const makeSeries = () => ({
    setData: vi.fn((d: unknown[]) => {
      mockState.seriesSetDataCalls.push({ len: d.length });
    }),
    update: vi.fn((bar: Record<string, unknown>) => {
      mockState.seriesUpdateCalls.push(bar);
    }),
    priceScale: vi.fn(() => ({ applyOptions: vi.fn() })),
    createPriceLine: vi.fn(() => ({})),
    removePriceLine: vi.fn(),
    priceToCoordinate: vi.fn(() => 100),
    coordinateToPrice: vi.fn(() => 50000),
  });

  const makeTimeScale = () => ({
    fitContent: vi.fn(() => {
      mockState.fitContentCalls += 1;
    }),
    scrollToRealTime: vi.fn(() => {
      mockState.scrollToRealTimeCalls += 1;
    }),
    setVisibleRange: vi.fn(() => {
      mockState.setVisibleRangeCalls += 1;
    }),
    setVisibleLogicalRange: vi.fn(),
    subscribeVisibleLogicalRangeChange: vi.fn((cb: (lr: { from: number; to: number } | null) => void) => {
      mockState.logicalRangeListeners.push(cb);
    }),
    unsubscribeVisibleLogicalRangeChange: vi.fn((cb: (lr: { from: number; to: number } | null) => void) => {
      mockState.logicalRangeListeners = mockState.logicalRangeListeners.filter((x) => x !== cb);
    }),
    subscribeVisibleTimeRangeChange: vi.fn(),
    unsubscribeVisibleTimeRangeChange: vi.fn(),
    timeToCoordinate: vi.fn(() => 200),
    coordinateToTime: vi.fn(() => 1700000000),
  });

  return {
    createChart: vi.fn(() => {
      mockState.createChartCalls += 1;
      const ts = makeTimeScale();
      return {
        addSeries: vi.fn(() => makeSeries()),
        removeSeries: vi.fn(),
        subscribeCrosshairMove: vi.fn(),
        unsubscribeCrosshairMove: vi.fn(),
        applyOptions: vi.fn(),
        timeScale: () => ts,
        takeScreenshot: vi.fn(() => ({ toDataURL: () => 'data:image/png;base64,' })),
        remove: vi.fn(),
      };
    }),
    createSeriesMarkers: vi.fn((_series: unknown, markers: Array<{ text?: string }>) => {
      mockState.markersCalls.push(markers);
      return { setMarkers: vi.fn(), detach: vi.fn() };
    }),
    CandlestickSeries: 'Candlestick',
    BarSeries: 'Bar',
    LineSeries: 'Line',
    HistogramSeries: 'Histogram',
    PriceScaleMode: { Normal: 0, Logarithmic: 1 },
    LineStyle: { Dashed: 2 },
  };
});

import { ChartWorkspace } from './ChartWorkspace';

const BTC: Instrument = {
  id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
  name: 'Bitcoin / Tether USD',
  tick_size: '0.01',
  lot_size: '0.00001',
  timezone: 'UTC',
  sector: 'Crypto',
  active: true,
};

function makeBars(count: number, stepMs = 86_400_000): Bar[] {
  const start = 1_700_000_000_000;
  return Array.from({ length: count }, (_, i) => ({
    instrument_id: BTC.id,
    interval: '1d',
    open_ts: start + i * stepMs,
    close_ts: start + (i + 1) * stepMs - 1,
    open: String(45000 + i * 20),
    high: String(45200 + i * 20),
    low: String(44800 + i * 20),
    close: String(45100 + i * 20),
    volume: String(1000 + i * 5),
    volume_kind: 'exchange_volume',
    provider_id: 'binance_public',
    revision: 1,
    is_final: true,
    received_ts: start + (i + 1) * stepMs,
  }));
}

function makeIndicators(len: number): Record<string, Array<number | null>> {
  return {
    sma20: Array.from({ length: len }, (_, i) => (i >= 19 ? 45000 + i * 18 : null)),
    sma30: Array.from({ length: len }, (_, i) => (i >= 29 ? 44900 + i * 18 : null)),
    sma45: Array.from({ length: len }, (_, i) => (i >= 44 ? 44800 + i * 17 : null)),
    rsi14: Array.from({ length: len }, () => 52.5),
  };
}

const SAMPLE_PATTERNS: DetectedPattern[] = [
  {
    name: 'Wolfe Wave Bullish',
    category: 'wolfe_wave',
    bias: 'bullish',
    detected_at_index: 58,
    confirmed_ts: 1700000000 + 58 * 86400,
    tolerance_pct: 1.5,
    rule_explanation: 'Causal 5-wave channel reversal at W5 touch',
    causal: true,
    marker_index: 58,
    signal_marker: 'BUY',
    invalidation_price: 44000,
    channel_points: [
      [10, 44200],
      [22, 46100],
      [35, 44500],
      [48, 46400],
      [58, 44900],
    ],
  },
];

describe('ChartWorkspace critical interaction fixes', () => {
  beforeEach(() => {
    mockState.createChartCalls = 0;
    mockState.fitContentCalls = 0;
    mockState.scrollToRealTimeCalls = 0;
    mockState.setVisibleRangeCalls = 0;
    mockState.seriesSetDataCalls = [];
    mockState.seriesUpdateCalls = [];
    mockState.markersCalls = [];
    mockState.logicalRangeListeners = [];
    vi.stubGlobal(
      'ResizeObserver',
      class {
        observe() {}
        disconnect() {}
      }
    );
  });

  it('Bug #1: tail-aligns indicators and keeps BUY/SELL markers attached across length mismatches & timeframe switches', () => {
    // 100 bars while backend indicators/patterns were computed over 120 bars -> must shift by +20 and still attach BUY W5
    const bars100 = makeBars(100);
    const ind120 = makeIndicators(120);
    const patternsOn120: DetectedPattern[] = [{ ...SAMPLE_PATTERNS[0], marker_index: 75, detected_at_index: 75 }];

    const { rerender } = render(
      <ChartWorkspace
        instrument={BTC}
        interval="1d"
        rangeCode="6M"
        rangeTrigger={0}
        bars={bars100}
        quote={null}
        indicators={ind120}
        patterns={patternsOn120}
        clusters={[]}
        theme="light"
        loading={false}
        onIntervalChange={vi.fn()}
        onRangeChange={vi.fn()}
        onRefresh={vi.fn()}
        onStatusMessage={vi.fn()}
      />
    );

    expect(mockState.markersCalls.some((m) => m.some((x) => x.text === 'BUY W5'))).toBe(true);
    expect(mockState.seriesSetDataCalls.some((s) => s.len > 40)).toBe(true);

    // Switch timeframe to 1M and range trigger increments -> markers and indicators re-attach for 1M
    mockState.markersCalls = [];
    const barsMonthly = makeBars(72, 30 * 86_400_000);
    rerender(
      <ChartWorkspace
        instrument={BTC}
        interval="1M"
        rangeCode="1M"
        rangeTrigger={1}
        bars={barsMonthly}
        quote={null}
        indicators={makeIndicators(72)}
        patterns={SAMPLE_PATTERNS}
        clusters={[]}
        theme="light"
        loading={false}
        onIntervalChange={vi.fn()}
        onRangeChange={vi.fn()}
        onRefresh={vi.fn()}
        onStatusMessage={vi.fn()}
      />
    );

    expect(mockState.markersCalls.some((m) => m.some((x) => x.text === 'BUY W5'))).toBe(true);
  });

  it('Bug #2: streams live candle ticks via update() without recreating chart or snapping historical viewport back', () => {
    const initialBars = makeBars(120);
    const ind = makeIndicators(120);
    const { rerender } = render(
      <ChartWorkspace
        instrument={BTC}
        interval="1d"
        rangeCode="6M"
        rangeTrigger={0}
        bars={initialBars}
        quote={null}
        indicators={ind}
        patterns={SAMPLE_PATTERNS}
        clusters={[]}
        theme="light"
        loading={false}
        onIntervalChange={vi.fn()}
        onRangeChange={vi.fn()}
        onRefresh={vi.fn()}
        onStatusMessage={vi.fn()}
      />
    );

    expect(mockState.createChartCalls).toBe(1);
    const initialFits = mockState.fitContentCalls;

    // Simulate user panning far back into historical candles (e.g., bars 10..60 out of 120)
    act(() => {
      mockState.logicalRangeListeners.forEach((cb) => cb({ from: 10, to: 60 }));
    });
    expect(screen.getByRole('button', { name: /Jump to Latest/i })).toBeInTheDocument();

    // Stream 3 live updates to latest bar + 1 new bar
    for (let step = 1; step <= 3; step++) {
      const updated = [...initialBars];
      updated[updated.length - 1] = {
        ...updated[updated.length - 1],
        close: String(47500 + step * 50),
      };
      rerender(
        <ChartWorkspace
          instrument={BTC}
          interval="1d"
          rangeCode="6M"
          rangeTrigger={0}
          bars={updated}
          quote={null}
          indicators={ind}
          patterns={SAMPLE_PATTERNS}
          clusters={[]}
          theme="light"
          loading={false}
          onIntervalChange={vi.fn()}
          onRangeChange={vi.fn()}
          onRefresh={vi.fn()}
          onStatusMessage={vi.fn()}
        />
      );
    }

    // Must NOT recreate chart or call fitContent() while user is viewing history
    expect(mockState.createChartCalls).toBe(1);
    expect(mockState.fitContentCalls).toBe(initialFits);
    expect(mockState.seriesUpdateCalls.length).toBeGreaterThanOrEqual(6);
    expect(screen.getByRole('button', { name: /Jump to Latest/i })).toBeInTheDocument();

    // Clicking Jump to Latest scrolls explicitly to real-time
    fireEvent.click(screen.getByRole('button', { name: /Jump to Latest/i }));
    expect(mockState.scrollToRealTimeCalls).toBe(1);
  });
});
