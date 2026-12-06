import fs from 'node:fs';
import path from 'node:path';

const rootDir = path.resolve(import.meta.dirname, '..');
const tokens = JSON.parse(fs.readFileSync(path.join(rootDir, 'tokens', 'tokens.json'), 'utf8'));
const L = tokens.themes.light;
const D = tokens.themes.dark;

const outDir = path.join(rootDir, 'scripts');
fs.mkdirSync(outDir, { recursive: true });

function textNode(text, x, y, size = 14, color = L.ink, weight = 500, width = undefined, name = undefined) {
  const props = {
    fontFamily: 'Inter',
    fontSize: size,
    fontWeight: weight,
    fill: color,
    features: { tnum: true }
  };
  if (width !== undefined) {
    props.textAutoResize = 'height';
  }
  return {
    type: 'text',
    name: name ?? text.slice(0, 32),
    x,
    y,
    ...(width !== undefined ? { width } : {}),
    text,
    props
  };
}

function rectNode(name, x, y, width, height, fill, stroke = null, radius = 8) {
  const props = {
    fill,
    cornerRadius: radius
  };
  if (stroke) {
    props.stroke = stroke;
    props.strokeWeight = 1;
  }
  return { type: 'rectangle', name, x, y, width, height, props };
}

function cardFrame(name, x, y, width, height, theme, children, fillOverride = null, radius = 12) {
  return {
    type: 'frame',
    name,
    x,
    y,
    width,
    height,
    props: {
      fill: fillOverride ?? theme.surface,
      stroke: theme.border,
      strokeWeight: 1,
      cornerRadius: radius,
      clip: true
    },
    children
  };
}

function badge(name, x, y, label, bg, fg, width = 110, height = 24) {
  return {
    type: 'frame',
    name,
    x,
    y,
    width,
    height,
    props: { fill: bg, cornerRadius: 8 },
    children: [
      textNode(label, 10, 4, 12, fg, 600, width - 20, `${name} Label`)
    ]
  };
}

function candlestickVisual(x, y, w, h, theme) {
  const children = [
    rectNode('Chart Grid H1', 0, Math.round(h * 0.25), w, 1, theme.border, null, 0),
    rectNode('Chart Grid H2', 0, Math.round(h * 0.5), w, 1, theme.border, null, 0),
    rectNode('Chart Grid H3', 0, Math.round(h * 0.75), w, 1, theme.border, null, 0),
    // Trendline accent
    {
      type: 'line',
      name: 'Trendline Overlay',
      x: 36,
      y: Math.round(h * 0.68),
      width: Math.round(w * 0.72),
      props: { stroke: theme.accent, strokeWeight: 2, rotation: -14 }
    }
  ];
  const candles = [
    [0.08, 0.58, 0.72, 0.52, true],
    [0.14, 0.52, 0.64, 0.48, true],
    [0.20, 0.55, 0.60, 0.44, false],
    [0.26, 0.48, 0.54, 0.38, true],
    [0.32, 0.40, 0.49, 0.34, true],
    [0.38, 0.42, 0.47, 0.35, false],
    [0.44, 0.36, 0.44, 0.28, true],
    [0.50, 0.30, 0.38, 0.22, true],
    [0.56, 0.33, 0.39, 0.26, false],
    [0.62, 0.27, 0.34, 0.20, true],
    [0.68, 0.22, 0.29, 0.16, true],
    [0.74, 0.25, 0.31, 0.19, false],
    [0.80, 0.19, 0.27, 0.13, true],
    [0.86, 0.15, 0.23, 0.10, true]
  ];
  candles.forEach(([px, topFrac, lowFrac, bodyTopFrac, isUp], idx) => {
    const cx = Math.round(w * px);
    const col = isUp ? theme.up : theme.down;
    const wickTop = Math.round(h * bodyTopFrac) - 10;
    const wickH = Math.max(24, Math.round(h * (lowFrac - bodyTopFrac)) + 16);
    const bodyY = Math.round(h * topFrac) - 14;
    const bodyH = Math.max(14, Math.round(h * 0.10));
    children.push(rectNode(`Wick ${idx}`, cx + 5, wickTop, 2, wickH, col, null, 1));
    children.push(rectNode(`Candle ${idx}`, cx, bodyY, 12, bodyH, col, null, 2));
  });
  return {
    type: 'frame',
    name: 'Candlestick Canvas',
    x,
    y,
    width: w,
    height: h,
    props: { fill: theme.surfaceAlt, stroke: theme.border, strokeWeight: 1, cornerRadius: 8, clip: true },
    children
  };
}

function desktopShell(frameName, x, y, width, height, theme, activeNav, centerTitle, centerChildren, compact = false) {
  const navW = compact ? 64 : 208;
  const inspW = compact ? 0 : 320;
  const centerW = width - navW - inspW;
  const topH = 52;
  const bodyH = height - topH;
  const navItems = ['Markets', 'Chart', 'Screener', 'Fundamentals', 'IDX Flow', 'Crypto & FX', 'Sentiment', 'Backtest', 'Paper Trade', 'Local AI', 'Settings'];

  const navChildren = [
    textNode(compact ? 'MP' : 'Market Plus', 16, 14, 16, theme.ink, 700, navW - 32, 'App Brand')
  ];
  navItems.forEach((item, idx) => {
    const ny = 52 + idx * 36;
    const isActive = item === activeNav;
    if (isActive) {
      navChildren.push(rectNode(`Nav Active ${item}`, 8, ny, navW - 16, 32, theme.pastelBlue, null, 8));
    }
    if (!compact) {
      navChildren.push(textNode(item, 20, ny + 7, 14, isActive ? theme.accent : theme.muted, isActive ? 600 : 500, navW - 36));
    } else {
      navChildren.push(textNode(item.slice(0, 2).toUpperCase(), 20, ny + 7, 12, isActive ? theme.accent : theme.muted, 600, 28));
    }
  });
  if (!compact) {
    navChildren.push(rectNode('Watchlist Divider', 16, 468, navW - 32, 1, theme.border, null, 0));
    navChildren.push(textNode('Watchlist', 16, 482, 12, theme.muted, 600, 120));
    const wl = [
      ['BBCA.JK', '10,125', '+1.50%', true],
      ['BMRI.JK', '6,450', '-0.77%', false],
      ['BTCUSDT', '98,420', '+2.45%', true],
      ['USD/IDR', '15,840', '-0.18%', false]
    ];
    wl.forEach(([sym, px, chg, up], i) => {
      const wy = 510 + i * 44;
      navChildren.push(textNode(sym, 16, wy, 13, theme.ink, 600, 90));
      navChildren.push(textNode(px, 112, wy, 13, theme.ink, 500, 80));
      navChildren.push(textNode(chg, 16, wy + 18, 12, up ? theme.up : theme.down, 600, 160));
    });
  }

  const topBar = {
    type: 'frame',
    name: 'Top Bar',
    x: 0,
    y: 0,
    width,
    height: topH,
    props: { fill: theme.surface, stroke: theme.border, strokeWeight: 1, strokeSides: [0, 0, 1, 0] },
    children: [
      textNode('IDX · Crypto · FX', 16, 16, 14, theme.ink, 600, 160, 'Market Context'),
      rectNode('Search Input', 216, 10, 260, 32, theme.surfaceAlt, theme.border, 8),
      textNode('Search symbol (/) — BBCA, BTCUSDT', 228, 18, 12, theme.muted, 400, 236, 'Search Placeholder'),
      badge('TF Badge', 492, 14, '1D · WIB (UTC+7)', theme.pastelBlue, theme.accent, 140, 24),
      badge('Freshness Badge', 644, 14, 'CACHED · OK', theme.pastelMint, theme.up, 128, 24),
      badge('Paper Mode Badge', width - 250, 14, 'SIMULATED ONLY', theme.simulatedBannerBg, theme.simulatedBannerText, 128, 24),
      badge('Locale Theme', width - 110, 14, 'EN · Theme', theme.surfaceAlt, theme.ink, 94, 24)
    ]
  };

  const leftNav = {
    type: 'frame',
    name: 'Left Navigation & Watchlist',
    x: 0,
    y: topH,
    width: navW,
    height: bodyH,
    props: { fill: theme.surface, stroke: theme.border, strokeWeight: 1, strokeSides: [0, 1, 0, 0] },
    children: navChildren
  };

  const centerPanel = {
    type: 'frame',
    name: 'Center Workspace',
    x: navW,
    y: topH,
    width: centerW,
    height: bodyH,
    props: { fill: theme.background, clip: true },
    children: [
      textNode(centerTitle, 20, 16, 20, theme.ink, 700, centerW - 40, 'Workspace Title'),
      ...centerChildren(centerW, bodyH)
    ]
  };

  const children = [topBar, leftNav, centerPanel];
  if (!compact) {
    children.push({
      type: 'frame',
      name: 'Right Evidence Inspector',
      x: navW + centerW,
      y: topH,
      width: inspW,
      height: bodyH,
      props: { fill: theme.surface, stroke: theme.border, strokeWeight: 1, strokeSides: [0, 0, 0, 1] },
      children: [
        textNode('Evidence & Signal Inspector', 16, 16, 16, theme.ink, 700, 288),
        badge('Signal Pill', 16, 48, 'BUY +64 (Rule v1.2)', theme.pastelMint, theme.up, 168, 24),
        textNode('Factor Breakdown (Deterministic)', 16, 88, 12, theme.muted, 600, 288),
        cardFrame('Factor Card', 16, 112, 288, 152, theme, [
          textNode('Technical (40%)   +28', 12, 12, 13, theme.up, 600, 264),
          textNode('Fundamentals (30%) +22', 12, 40, 13, theme.up, 600, 264),
          textNode('Broker Flow (20%)  +14', 12, 68, 13, theme.up, 600, 264),
          textNode('Sentiment (10%)     0 (Neutral)', 12, 96, 13, theme.muted, 500, 264),
          textNode('Invalidation: Close < 9,850 IDR', 12, 124, 12, theme.down, 600, 264)
        ], theme.surfaceAlt, 8),
        textNode('Local AI Explanation (Advisory)', 16, 284, 12, theme.muted, 600, 288),
        cardFrame('AI Citation Card', 16, 308, 288, 232, theme, [
          badge('Model Tag', 12, 12, 'Ollama · gemma4:e2b', theme.pastelLavender, theme.simulatedBannerText, 168, 22),
          textNode('Trend aligns above SMA20/50 while net foreign inflow remains positive across 10 sessions. Margins stable YoY.', 12, 44, 13, theme.ink, 400, 264),
          textNode('Citations: [EV-BAR-092] [EV-FIL-2026Q3] [EV-FLW-10D]', 12, 136, 12, theme.accent, 600, 264),
          textNode('Advisory only — deterministic rules govern signals.', 12, 192, 12, theme.muted, 500, 264)
        ], theme.surfaceAlt, 8),
        rectNode('Export Report Btn', 16, 560, 288, 40, theme.accent, null, 8),
        textNode('Export Reproducible Report (MD)', 36, 571, 13, theme.onAccent, 600, 248)
      ]
    });
  }

  return {
    type: 'frame',
    name: frameName,
    x,
    y,
    width,
    height,
    props: { fill: theme.background, cornerRadius: 0, clip: true },
    children
  };
}

function androidFrame(frameName, x, y, width, height, theme, activeTab, title, bodyBuilder) {
  const topH = 56;
  const navH = 64;
  const bodyH = height - topH - navH;
  const tabs = ['Markets', 'Chart', 'Research', 'Portfolio', 'Settings'];

  return {
    type: 'frame',
    name: frameName,
    x,
    y,
    width,
    height,
    props: { fill: theme.background, cornerRadius: 20, stroke: theme.border, strokeWeight: 1, clip: true },
    children: [
      {
        type: 'frame',
        name: 'Mobile Top Bar',
        x: 0,
        y: 0,
        width,
        height: topH,
        props: { fill: theme.surface, stroke: theme.border, strokeWeight: 1, strokeSides: [0, 0, 1, 0] },
        children: [
          textNode(title, 16, 16, 18, theme.ink, 700, width - 140),
          badge('Sim Pill', width - 116, 16, 'SIMULATED', theme.simulatedBannerBg, theme.simulatedBannerText, 100, 24)
        ]
      },
      {
        type: 'frame',
        name: 'Mobile Body',
        x: 0,
        y: topH,
        width,
        height: bodyH,
        props: { fill: theme.background, clip: true },
        children: bodyBuilder(width, bodyH)
      },
      {
        type: 'frame',
        name: 'Bottom Navigation',
        x: 0,
        y: topH + bodyH,
        width,
        height: navH,
        props: { fill: theme.surface, stroke: theme.border, strokeWeight: 1, strokeSides: [1, 0, 0, 0] },
        children: tabs.flatMap((tab, idx) => {
          const itemW = Math.floor(width / 5);
          const ix = idx * itemW;
          const active = tab === activeTab;
          const items = [];
          if (active) {
            items.push(rectNode(`Tab Pill ${tab}`, ix + 6, 8, itemW - 12, 48, theme.pastelBlue, null, 12));
          }
          items.push(textNode(tab, ix + 8, 24, 12, active ? theme.accent : theme.muted, active ? 700 : 500, itemW - 16));
          return items;
        })
      }
    ]
  };
}

// 1. Desktop Wireframes
const wireframesScript = [
  {
    command: 'page.rename',
    params: { name: '01 - Information Architecture & Wireframes' }
  },
  {
    command: 'page.setBackground',
    params: { color: '#EDF1F7' }
  },
  {
    command: 'node.create',
    params: {
      type: 'frame',
      name: 'Wireframe / Desktop 1440 / Chart Workstation',
      x: 0,
      y: 0,
      width: 1440,
      height: 900,
      props: { fill: '#FFFFFF', stroke: '#94A3B8', strokeWeight: 2 },
      children: [
        rectNode('WF Topbar', 0, 0, 1440, 52, '#F1F5F9', '#CBD5E1', 0),
        textNode('Top Bar: Market Selector | Search (/) | Timeframe | Freshness | Theme | SIMULATED Badge', 20, 16, 14, '#1E293B', 600, 900),
        rectNode('WF LeftNav', 0, 52, 208, 848, '#F8FAFC', '#CBD5E1', 0),
        textNode('Left Nav (208px)\n- Markets\n- Chart\n- Screener\n- Fundamentals\n- IDX Flow\n- Crypto & FX\n- Sentiment\n- Backtest\n- Paper Trade\n- Local AI\n- Settings\n\nWatchlist Rows', 16, 72, 13, '#334155', 500, 176),
        rectNode('WF RightInspector', 1120, 52, 320, 848, '#F8FAFC', '#CBD5E1', 0),
        textNode('Right Inspector (320px)\n- Signal Score (-100..+100)\n- Factor Weights\n- Invalidation\n- Grounded AI Explanation\n- Evidence IDs\n- Export Action', 1136, 72, 13, '#334155', 500, 288),
        rectNode('WF ChartArea', 224, 68, 880, 580, '#F8FAFC', '#64748B', 8),
        textNode('Primary Chart Canvas (Flexible Width)\nDrawing Toolbar | Multi-Pane Candles + Volume + Oscillator | Replay', 248, 92, 16, '#1E293B', 600, 760),
        rectNode('WF BottomDrawer', 224, 664, 880, 220, '#F1F5F9', '#94A3B8', 8),
        textNode('Bottom Resizable Drawer: Accessible OHLCV Data Table | Drawings Object List | Diagnostics Log', 248, 688, 14, '#334155', 600, 820)
      ]
    }
  },
  {
    command: 'node.create',
    params: {
      type: 'frame',
      name: 'Wireframe / Desktop 1024 / Compact Mode',
      x: 1520,
      y: 0,
      width: 1024,
      height: 768,
      props: { fill: '#FFFFFF', stroke: '#94A3B8', strokeWeight: 2 },
      children: [
        rectNode('WF Compact Topbar', 0, 0, 1024, 52, '#F1F5F9', '#CBD5E1', 0),
        textNode('Compact Top Bar (1024px) — Toggle Inspector Drawer', 16, 16, 14, '#1E293B', 600, 600),
        rectNode('WF Compact Rail', 0, 52, 64, 716, '#F8FAFC', '#CBD5E1', 0),
        textNode('Icon\nRail\n64px', 12, 76, 12, '#334155', 600, 40),
        rectNode('WF Compact Chart', 80, 68, 928, 490, '#F8FAFC', '#64748B', 8),
        textNode('Expanded Chart Area (928px)', 104, 92, 16, '#1E293B', 600, 500),
        rectNode('WF Compact Drawer', 80, 574, 928, 178, '#F1F5F9', '#94A3B8', 8),
        textNode('Bottom Accessible OHLCV & Signal Summary', 104, 594, 14, '#334155', 600, 600)
      ]
    }
  },
  {
    command: 'node.create',
    params: {
      type: 'frame',
      name: 'Wireframe / Android 360dp / Mobile Shell',
      x: 2624,
      y: 0,
      width: 360,
      height: 800,
      props: { fill: '#FFFFFF', stroke: '#94A3B8', strokeWeight: 2, cornerRadius: 20 },
      children: [
        rectNode('WF Mob Top', 0, 0, 360, 56, '#F1F5F9', '#CBD5E1', 0),
        textNode('Symbol Header + SIMULATED', 16, 18, 14, '#1E293B', 600, 328),
        rectNode('WF Mob Chart', 12, 68, 336, 400, '#F8FAFC', '#64748B', 8),
        textNode('Full-Screen Touch Chart\nPinch Zoom · Long-Press Crosshair', 28, 88, 14, '#1E293B', 600, 290),
        rectNode('WF Mob Sheet', 12, 480, 336, 240, '#F1F5F9', '#94A3B8', 12),
        textNode('Bottom Sheet (48dp Controls)\nIndicators · Drawings · Evidence', 28, 500, 14, '#334155', 600, 290),
        rectNode('WF Mob Nav', 0, 736, 360, 64, '#F1F5F9', '#CBD5E1', 0),
        textNode('Markets | Chart | Research | Portfolio | Settings', 16, 760, 12, '#1E293B', 600, 328)
      ]
    }
  }
];

// 2. Desktop Hi-Fi
const desktopHifiScript = [
  {
    command: 'page.rename',
    params: { name: '01 - Desktop Light (1440 / 1024)' }
  },
  {
    command: 'page.setBackground',
    params: { color: '#E6EBF5' }
  },
  {
    command: 'node.create',
    params: desktopShell(
      'Desktop / 1440 / Markets Overview Bento (Light)',
      0, 0, 1440, 900, L, 'Markets',
      'Markets Overview — Authorized Multi-Asset Snapshot',
      (cw) => [
        cardFrame('Bento Card IDX', 20, 56, Math.floor((cw - 64) / 3), 124, L, [
          textNode('IDX LQ45 Benchmark', 16, 14, 12, L.muted, 600, 220),
          textNode('986.42', 16, 40, 24, L.ink, 700, 200),
          badge('IDX Delta', 16, 82, '+1.18% (CSV/Licensed)', L.pastelMint, L.up, 170, 24)
        ], L.pastelBlue, 12),
        cardFrame('Bento Card Crypto', 32 + Math.floor((cw - 64) / 3), 56, Math.floor((cw - 64) / 3), 124, L, [
          textNode('BTC / USDT (Binance Public)', 16, 14, 12, L.muted, 600, 230),
          textNode('98,420.50', 16, 40, 24, L.ink, 700, 200),
          badge('BTC Delta', 16, 82, '+2.45% · LIVE', L.pastelMint, L.up, 140, 24)
        ], L.pastelMint, 12),
        cardFrame('Bento Card FX', 44 + 2 * Math.floor((cw - 64) / 3), 56, Math.floor((cw - 64) / 3), 124, L, [
          textNode('USD / IDR (Reference FX)', 16, 14, 12, L.muted, 600, 220),
          textNode('15,840.00', 16, 40, 24, L.ink, 700, 200),
          badge('FX Delta', 16, 82, '-0.18% · TICK VOL', L.pastelLavender, L.simulatedBannerText, 160, 24)
        ], L.pastelLavender, 12),
        cardFrame('Movers & Screener Table', 20, 198, cw - 40, 380, L, [
          textNode('Top Active Instruments (As-Of Provenance Verified)', 16, 16, 15, L.ink, 700, 500),
          rectNode('Table Header', 16, 48, cw - 72, 32, L.surfaceAlt, L.border, 6),
          textNode('Symbol          Venue       Last Price      24h / Session    Signal         Freshness', 28, 56, 12, L.muted, 600, cw - 96),
          textNode('BBCA.JK         IDX         10,125 IDR      +1.50%  ▲        BUY (+64)      Authorized CSV', 28, 96, 13, L.ink, 500, cw - 96),
          textNode('BBRI.JK         IDX          4,820 IDR      +0.84%  ▲        HOLD (+18)     Authorized CSV', 28, 136, 13, L.ink, 500, cw - 96),
          textNode('BTCUSDT         BINANCE     98,420.50       +2.45%  ▲        BUY (+58)      Public Stream', 28, 176, 13, L.ink, 500, cw - 96),
          textNode('ETHUSDT         COINBASE     3,612.10       -0.62%  ▼        HOLD (-12)     Public REST', 28, 216, 13, L.ink, 500, cw - 96),
          textNode('USDIDR          FX_REF      15,840.00       -0.18%  ▼        ABSTAIN        Tick Vol Only', 28, 256, 13, L.ink, 500, cw - 96)
        ], L.surface, 12),
        cardFrame('Onboarding & Provider Status Strip', 20, 596, cw - 40, 228, L, [
          textNode('Provider Health & Authorized Data Status', 16, 16, 15, L.ink, 700, 420),
          badge('Binance OK', 16, 52, 'Binance Public: CONNECTED (82ms)', L.pastelMint, L.up, 250, 28),
          badge('Frankfurter OK', 280, 52, 'Frankfurter FX: CONNECTED', L.pastelMint, L.up, 210, 28),
          badge('IDX Gate', 504, 52, 'IDX Paid API: KEY MISSING -> CSV IMPORT READY', L.pastelAmber, L.warning, 340, 28),
          textNode('Missing credentials never trigger fake prices. Import authorized IDX CSVs or explore public Crypto/FX feeds immediately.', 16, 98, 13, L.muted, 400, cw - 72),
          rectNode('Import CTA', 16, 148, 210, 40, L.accent, null, 8),
          textNode('Import Authorized IDX CSV', 34, 159, 13, L.onAccent, 600, 180)
        ], L.surface, 12)
      ]
    )
  },
  {
    command: 'node.create',
    params: desktopShell(
      'Desktop / 1440 / Chart & Drawings (Light)',
      1520, 0, 1440, 900, L, 'Chart',
      'BBCA.JK · Bank Central Asia Tbk · 1D (WIB)',
      (cw) => [
        rectNode('Drawing Toolbar', 20, 52, cw - 40, 40, L.surface, L.border, 8),
        textNode('Candles  |  Log  |  Trendline   Ray   H-Line   Fib   Channel   Measure   Magnet: ON   Undo   Redo   Replay   Export PNG', 32, 63, 12, L.ink, 600, cw - 64),
        candlestickVisual(20, 104, cw - 40, 440, L),
        cardFrame('Oscillator & OHLCV Table Drawer', 20, 560, cw - 40, 268, L, [
          textNode('RSI(14): 61.4  |  MACD(12,26,9): +84.2  |  SMA20: 9,940  |  SMA50: 9,680  |  Accessible Data Table', 16, 14, 13, L.accent, 600, cw - 72),
          rectNode('OHLC Row Header', 16, 48, cw - 72, 28, L.surfaceAlt, L.border, 4),
          textNode('Timestamp (UTC+7)    Open       High       Low        Close      Volume         Pattern / Signal', 28, 54, 12, L.muted, 600, cw - 96),
          textNode('2026-12-05 16:00     9,975      10,150     9,950      10,125     48,210,000     Bull Flag Confirmed', 28, 90, 13, L.ink, 500, cw - 96),
          textNode('2026-12-04 16:00     9,850      10,000     9,825       9,975     39,104,000     Support Cluster 9,820', 28, 124, 13, L.ink, 500, cw - 96),
          textNode('2026-12-03 16:00     9,775       9,900     9,750       9,850     31,450,000     SMA20 Cross Above SMA50', 28, 158, 13, L.ink, 500, cw - 96)
        ], L.surface, 12)
      ]
    )
  },
  {
    command: 'node.create',
    params: desktopShell(
      'Desktop / 1440 / IDX Fundamentals & Broker Flow (Light)',
      3040, 0, 1440, 900, L, 'IDX Flow',
      'IDX Fundamentals, DCF & Broker Accumulation Proxy',
      (cw) => [
        cardFrame('Fundamental Summary Card', 20, 56, Math.floor((cw - 52) / 2), 210, L, [
          textNode('Banking Ratios (Q3 2026 Filing)', 16, 14, 15, L.ink, 700, 380),
          textNode('ROE: 21.4%   |   NIM: 5.7%   |   CAR: 27.8%   |   NPL: 1.9%', 16, 48, 13, L.ink, 600, 380),
          textNode('PE: 22.1x (82nd pct vs LQ45 Banks)   |   PBV: 4.5x', 16, 78, 13, L.muted, 500, 380),
          badge('Fund Rating', 16, 114, 'FUNDAMENTAL: BUY (3 Drivers)', L.pastelMint, L.up, 230, 26),
          textNode('Source: IDX Issuer Filing · Published 2026-10-28', 16, 158, 12, L.muted, 400, 380)
        ], L.surface, 12),
        cardFrame('Broker Flow Proxy Card', 32 + Math.floor((cw - 52) / 2), 56, Math.floor((cw - 52) / 2), 210, L, [
          textNode('IDX Broker Flow Proxy (10-Day Window)', 16, 14, 15, L.ink, 700, 380),
          badge('Phase Pill', 16, 48, 'PHASE: ACCUMULATION (+0.18)', L.pastelMint, L.up, 230, 26),
          textNode('Foreign Net: +412.5B IDR  |  HHI Concentration: 0.142', 16, 88, 13, L.ink, 600, 380),
          textNode('Dominant Buyers Avg Cost: 9,940 IDR (vs 10,125 spot)', 16, 118, 13, L.muted, 500, 380),
          textNode('Disclaimer: Broker codes aggregate clients; not beneficial-owner ID.', 16, 158, 12, L.warning, 600, 380)
        ], L.surface, 12),
        cardFrame('Broker Ranking Table', 20, 282, cw - 40, 544, L, [
          textNode('Top Net Buyers & Sellers (Authorized IDX Broker Summary)', 16, 16, 15, L.ink, 700, 500),
          rectNode('Broker Header', 16, 48, cw - 72, 30, L.surfaceAlt, L.border, 6),
          textNode('Broker   Type        Buy Value (B)    Sell Value (B)   Net Value (B)    Avg Buy Price', 28, 55, 12, L.muted, 600, cw - 96),
          textNode('ZP       Foreign     284.2            92.1             +192.1 ▲         9,960', 28, 92, 13, L.up, 600, cw - 96),
          textNode('AK       Foreign     210.5            78.0             +132.5 ▲         9,925', 28, 128, 13, L.up, 600, cw - 96),
          textNode('YP       Domestic    165.0           158.4              +6.6            9,980', 28, 164, 13, L.ink, 500, cw - 96),
          textNode('CC       Domestic     84.0           195.6            -111.6 ▼         9,910', 28, 200, 13, L.down, 600, cw - 96)
        ], L.surface, 12)
      ]
    )
  },
  {
    command: 'node.create',
    params: desktopShell(
      'Desktop / 1440 / Strategy Backtest & Paper Portfolio (Light)',
      4560, 0, 1440, 900, L, 'Backtest',
      'Walk-Forward Backtest Lab & Paper Portfolio (SIMULATED)',
      (cw) => [
        cardFrame('Simulated Banner', 20, 54, cw - 40, 44, L, [
          textNode('SIMULATED RESEARCH & PAPER TRADING ONLY — No real-money execution, custody, or live broker routing.', 16, 13, 13, L.simulatedBannerText, 700, cw - 72)
        ], L.simulatedBannerBg, 8),
        cardFrame('IS / OOS Metrics Strip', 20, 114, cw - 40, 110, L, [
          textNode('Out-of-Sample Walk-Forward (2023–2026) · Costs: 15 bps + Slippage + IDX Lot/Tick Rules', 16, 14, 13, L.muted, 600, cw - 72),
          textNode('CAGR: +14.8%   |   Sharpe: 1.42   |   Sortino: 2.05   |   Max Drawdown: -8.4%   |   Win Rate: 56.2%   |   Trades: 146', 16, 48, 15, L.ink, 700, cw - 72),
          textNode('Benchmark (Buy & Hold): +9.1% CAGR, -14.2% MaxDD', 16, 78, 12, L.accent, 600, cw - 72)
        ], L.surface, 12),
        cardFrame('Paper Ledger & Kill Switch', 20, 240, cw - 40, 586, L, [
          textNode('Paper Portfolio Ledger (SIMULATED)', 16, 16, 15, L.ink, 700, 400),
          badge('Kill Switch', cw - 240, 14, 'KILL SWITCH: ARMED', L.pastelRose, L.down, 180, 28),
          textNode('Cash: 84,250,000 IDR   |   Equity: 108,550,000 IDR   |   Gross Exposure: 22.4%   |   Daily PnL: +1.12%', 16, 54, 13, L.ink, 600, cw - 72),
          rectNode('Paper Table Header', 16, 92, cw - 72, 30, L.surfaceAlt, L.border, 6),
          textNode('Order ID       Symbol     Side   Qty (Lots)   Fill Price   Fees+Slip    Status', 28, 99, 12, L.muted, 600, cw - 96),
          textNode('SIM-2026-081   BBCA.JK    BUY    24           10,025       36,090       FILLED (Next Bar Open)', 28, 136, 13, L.up, 600, cw - 96),
          textNode('SIM-2026-082   BTCUSDT    BUY    0.05         96,800       4.84 USDT    FILLED (Next Bar Open)', 28, 172, 13, L.up, 600, cw - 96)
        ], L.surface, 12)
      ]
    )
  },
  {
    command: 'node.create',
    params: desktopShell(
      'Desktop / 1024 / Compact Chart (Light)',
      6080, 0, 1024, 768, L, 'Chart',
      'BTCUSDT · Binance Public · 1H (Compact 1024px)',
      (cw) => [
        rectNode('Compact Toolbar', 16, 52, cw - 32, 36, L.surface, L.border, 8),
        textNode('Candles | Indicators (3) | Drawings (2) | Inspector Drawer', 28, 62, 12, L.ink, 600, cw - 56),
        candlestickVisual(16, 100, cw - 32, 420, L),
        cardFrame('Compact Data Summary', 16, 534, cw - 32, 168, L, [
          textNode('Signal: BUY (+58) · Invalidation: 96,100 · Accessible OHLCV Table Available', 16, 16, 14, L.ink, 600, cw - 64),
          textNode('2026-12-06 05:00 UTC | O: 98,110 | H: 98,640 | L: 97,980 | C: 98,420 | V: 1,420.5 BTC', 16, 50, 13, L.muted, 500, cw - 64)
        ], L.surface, 12)
      ],
      true
    )
  },
  {
    command: 'page.add',
    params: { name: '02 - Desktop Dark & State Matrix' }
  },
  {
    command: 'page.setBackground',
    params: { color: '#0B101B' }
  },
  {
    command: 'node.create',
    params: desktopShell(
      'Desktop / 1440 / Chart Workspace (Dark)',
      0, 0, 1440, 900, D, 'Chart',
      'BTCUSDT · Binance Spot · 1H (Dark Mode)',
      (cw) => [
        rectNode('Dark Toolbar', 20, 52, cw - 40, 40, D.surface, D.border, 8),
        textNode('Candles | Log | Trendline  Ray  H-Line  Fib  Channel | Magnet: ON | Replay | Export PNG', 32, 63, 12, D.ink, 600, cw - 64),
        candlestickVisual(20, 104, cw - 40, 440, D),
        cardFrame('Dark Bottom Table', 20, 560, cw - 40, 268, D, [
          textNode('Order Book Imbalance: +0.24  |  CVD (24h): +1,840 BTC  |  Funding: +0.010%  |  Spread: 0.4 bps', 16, 14, 13, D.accent, 600, cw - 72),
          textNode('2026-12-06 05:00 UTC  O: 98,110.0  H: 98,640.0  L: 97,980.0  C: 98,420.5  V: 1,420.5', 16, 56, 13, D.ink, 500, cw - 72)
        ], D.surface, 12)
      ]
    )
  },
  {
    command: 'node.create',
    params: {
      type: 'frame',
      name: 'Desktop / Component & State Matrix',
      x: 1520,
      y: 0,
      width: 1200,
      height: 760,
      props: { fill: L.background, stroke: L.border, strokeWeight: 1, cornerRadius: 12 },
      children: [
        textNode('Mandatory UI State Matrix (Light Theme Reference)', 24, 24, 20, L.ink, 700, 700),
        cardFrame('State Loading', 24, 72, 360, 180, L, [
          textNode('LOADING SKELETON', 16, 14, 12, L.accent, 700, 200),
          rectNode('Skel 1', 16, 48, 328, 22, L.surfaceAlt, null, 6),
          rectNode('Skel 2', 16, 82, 240, 22, L.surfaceAlt, null, 6),
          rectNode('Skel 3', 16, 116, 290, 40, L.surfaceAlt, null, 8)
        ], L.surface, 12),
        cardFrame('State Empty', 408, 72, 360, 180, L, [
          textNode('EMPTY WITH ACTION', 16, 14, 12, L.muted, 700, 200),
          textNode('No IDX filings cached for this symbol yet.', 16, 52, 14, L.ink, 600, 328),
          rectNode('Empty CTA', 16, 108, 180, 40, L.accent, null, 8),
          textNode('Import Authorized CSV', 30, 119, 13, L.onAccent, 600, 150)
        ], L.surface, 12),
        cardFrame('State Stale', 792, 72, 360, 180, L, [
          badge('Stale Pill', 16, 14, 'CACHED / STALE (>15m)', L.pastelAmber, L.warning, 190, 24),
          textNode('Showing cached bars from 2026-12-06 04:40 UTC. Dependent live signals paused.', 16, 52, 13, L.ink, 500, 328),
          textNode('Action: Refresh Feed', 16, 124, 13, L.accent, 700, 200)
        ], L.surface, 12),
        cardFrame('State Offline', 24, 280, 360, 180, L, [
          badge('Offline Pill', 16, 14, 'OFFLINE CACHE MODE', L.pastelLavender, L.simulatedBannerText, 180, 24),
          textNode('Network unreachable. Reading SQLite WAL cache & FTS5 local evidence.', 16, 52, 13, L.ink, 500, 328)
        ], L.surface, 12),
        cardFrame('State Entitlement Denied', 408, 280, 360, 180, L, [
          badge('Entitle Pill', 16, 14, 'ENTITLEMENT REQUIRED', L.pastelRose, L.down, 190, 24),
          textNode('IDX Broker API requires an authorized provider key in Windows Credential Manager.', 16, 52, 13, L.ink, 500, 328),
          textNode('Configure Key or Import CSV', 16, 124, 13, L.accent, 700, 240)
        ], L.surface, 12),
        cardFrame('State Error Retry', 792, 280, 360, 180, L, [
          badge('Error Pill', 16, 14, 'RATE LIMITED (429)', L.pastelRose, L.down, 170, 24),
          textNode('Provider rate limit reached. Exponential backoff active (retry in 8s).', 16, 52, 13, L.ink, 500, 328),
          rectNode('Retry Btn', 16, 114, 120, 36, L.accent, null, 8),
          textNode('Retry Now', 42, 123, 13, L.onAccent, 600, 80)
        ], L.surface, 12)
      ]
    }
  }
];

// 3. Android Hi-Fi (360dp & 412dp Light + Dark)
const androidHifiScript = [
  {
    command: 'page.rename',
    params: { name: '01 - Android Material 3 (360dp / 412dp)' }
  },
  {
    command: 'page.setBackground',
    params: { color: '#E6EBF5' }
  },
  {
    command: 'node.create',
    params: androidFrame('Android / 360dp / Markets (Light)', 0, 0, 360, 800, L, 'Markets', 'Markets', (w) => [
      cardFrame('Mob Bento IDX', 16, 16, w - 32, 92, L, [
        textNode('IDX Watchlist (CSV)', 14, 12, 12, L.muted, 600, 180),
        textNode('BBCA.JK  10,125 IDR', 14, 34, 16, L.ink, 700, 200),
        badge('Mob Up', 14, 60, '+1.50% ▲ · BUY (+64)', L.pastelMint, L.up, 168, 22)
      ], L.pastelBlue, 12),
      cardFrame('Mob Bento Crypto', 16, 120, w - 32, 92, L, [
        textNode('Crypto (Binance Public)', 14, 12, 12, L.muted, 600, 180),
        textNode('BTCUSDT  $98,420.50', 14, 34, 16, L.ink, 700, 200),
        badge('Mob BTC', 14, 60, '+2.45% ▲ · LIVE', L.pastelMint, L.up, 140, 22)
      ], L.pastelMint, 12),
      cardFrame('Mob List', 16, 228, w - 32, 420, L, [
        textNode('Cached & Live Instruments', 14, 14, 15, L.ink, 700, 260),
        textNode('BMRI.JK    6,450 IDR    -0.77% ▼', 14, 52, 14, L.down, 600, w - 60),
        textNode('ETHUSDT    3,612.10     -0.62% ▼', 14, 96, 14, L.down, 600, w - 60),
        textNode('USD/IDR   15,840.00     -0.18% ▼', 14, 140, 14, L.muted, 600, w - 60)
      ], L.surface, 12)
    ])
  },
  {
    command: 'node.create',
    params: androidFrame('Android / 360dp / Fullscreen Chart + Sheet (Light)', 420, 0, 360, 800, L, 'Chart', 'BBCA.JK · 1D', (w) => [
      badge('Chart TF Pill', 16, 12, '1D · SMA20/50 · Touch Pan', L.pastelBlue, L.accent, 210, 26),
      candlestickVisual(16, 48, w - 32, 340, L),
      cardFrame('Chart Bottom Sheet', 12, 404, w - 24, 264, L, [
        rectNode('Sheet Handle', Math.floor((w - 24) / 2) - 20, 10, 40, 4, L.border, null, 2),
        textNode('Indicators & Drawings (48dp Targets)', 16, 24, 14, L.ink, 700, w - 56),
        rectNode('Btn Trendline', 16, 56, 146, 48, L.pastelBlue, L.border, 8),
        textNode('+ Trendline', 34, 72, 13, L.accent, 600, 110),
        rectNode('Btn Data Table', 174, 56, 146, 48, L.surfaceAlt, L.border, 8),
        textNode('OHLCV Table', 196, 72, 13, L.ink, 600, 110),
        textNode('Signal: BUY (+64) | Invalidation: 9,850', 16, 124, 13, L.up, 600, w - 56),
        textNode('Cached offline sync ready (UniFFI Rust Core)', 16, 156, 12, L.muted, 500, w - 56)
      ], L.surface, 16)
    ])
  },
  {
    command: 'node.create',
    params: androidFrame('Android / 412dp / Research & Local AI (Light)', 840, 0, 412, 915, L, 'Research', 'Research · BBCA.JK', (w) => [
      cardFrame('Factor Card Mobile', 16, 16, w - 32, 164, L, [
        textNode('Deterministic Signal Breakdown', 14, 14, 15, L.ink, 700, w - 60),
        badge('Score Pill', 14, 46, 'BUY +64 (Technical +28, Fund +22, Flow +14)', L.pastelMint, L.up, w - 60, 26),
        textNode('Broker Proxy: Accumulation (Foreign +412B IDR). Broker codes do not identify beneficial owners.', 14, 88, 13, L.muted, 500, w - 60)
      ], L.surface, 12),
      cardFrame('On-Device AI Card', 16, 196, w - 32, 240, L, [
        badge('LiteRT Pill', 14, 14, 'On-Device Runtime / Grounded Fallback', L.pastelLavender, L.simulatedBannerText, 270, 24),
        textNode('Evidence-Backed Summary:', 14, 50, 14, L.ink, 700, w - 60),
        textNode('Trend and net foreign accumulation align. Missing licensed live IDX tick key; using imported Q3 filing [EV-FIL-Q3].', 14, 78, 13, L.ink, 400, w - 60),
        textNode('RAM Check: 8 GB OK · Local Only', 14, 194, 12, L.muted, 600, w - 60)
      ], L.surface, 12),
      cardFrame('Export & Sync Card', 16, 452, w - 32, 110, L, [
        rectNode('Export Mob Btn', 14, 16, w - 60, 48, L.accent, null, 8),
        textNode('Export Encrypted Bundle (No Secrets)', 48, 31, 13, L.onAccent, 600, w - 120),
        textNode('AES-256-GCM · Excludes Android Keystore secrets', 14, 76, 12, L.muted, 500, w - 60)
      ], L.surface, 12)
    ])
  },
  {
    command: 'node.create',
    params: androidFrame('Android / 360dp / Paper Portfolio (Dark)', 1312, 0, 360, 800, D, 'Portfolio', 'Portfolio', (w) => [
      cardFrame('Sim Dark Banner', 16, 16, w - 32, 40, D, [
        textNode('SIMULATED PAPER PORTFOLIO ONLY', 14, 11, 12, D.simulatedBannerText, 700, w - 60)
      ], D.simulatedBannerBg, 8),
      cardFrame('Equity Dark Card', 16, 68, w - 32, 118, D, [
        textNode('Simulated Equity (IDR)', 14, 14, 12, D.muted, 600, 200),
        textNode('108,550,000', 14, 38, 22, D.ink, 700, 220),
        badge('Dark PnL', 14, 76, '+8.55% ▲ Since Start', D.pastelMint, D.up, 168, 24)
      ], D.surface, 12),
      cardFrame('Kill Switch Dark', 16, 200, w - 32, 140, D, [
        textNode('Positions: BBCA.JK (24 lots) · BTCUSDT (0.05)', 14, 16, 13, D.ink, 600, w - 60),
        rectNode('Kill Btn', 14, 66, w - 60, 48, D.pastelRose, D.down, 8),
        textNode('Activate Paper Kill Switch', 64, 81, 14, D.down, 700, w - 120)
      ], D.surface, 12)
    ])
  }
];

fs.writeFileSync(path.join(outDir, 'desktop-wireframes.json'), JSON.stringify(wireframesScript, null, 2));
fs.writeFileSync(path.join(outDir, 'desktop-hifi.json'), JSON.stringify(desktopHifiScript, null, 2));
fs.writeFileSync(path.join(outDir, 'android-hifi.json'), JSON.stringify(androidHifiScript, null, 2));
console.log('Generated FigCraft scripts in', outDir);
