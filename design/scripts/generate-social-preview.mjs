import fs from 'node:fs';
import path from 'node:path';

const rootDir = path.resolve(import.meta.dirname, '..');
const tokens = JSON.parse(fs.readFileSync(path.join(rootDir, 'tokens', 'tokens.json'), 'utf8'));
const L = tokens.themes.light;

function textNode(text, x, y, size, color, weight = 500, width = undefined, name = undefined) {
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

function rectNode(name, x, y, width, height, fill, stroke = null, radius = 12) {
  const props = { fill, cornerRadius: radius };
  if (stroke) {
    props.stroke = stroke;
    props.strokeWeight = 1;
  }
  return { type: 'rectangle', name, x, y, width, height, props };
}

function badge(name, x, y, label, bg, fg, width, height = 32) {
  return {
    type: 'frame',
    name,
    x,
    y,
    width,
    height,
    props: { fill: bg, cornerRadius: 10 },
    children: [textNode(label, 12, 7, 13, fg, 600, width - 24, `${name} Label`)]
  };
}

const candles = [
  [0, 180, 224, 192, 24, false],
  [36, 162, 212, 174, 24, true],
  [72, 168, 218, 180, 22, true],
  [108, 140, 190, 152, 24, false],
  [144, 148, 196, 158, 24, true],
  [180, 120, 174, 132, 26, true],
  [216, 134, 182, 146, 22, false],
  [252, 102, 158, 116, 28, true],
  [288, 114, 166, 128, 24, true],
  [324, 86, 140, 98, 26, true],
  [360, 92, 144, 106, 22, false],
  [396, 68, 124, 80, 28, true]
];

const candleShapes = [];
candles.forEach(([dx, wickTop, wickBot, bodyTop, bodyH, isUp], idx) => {
  const col = isUp ? L.up : L.down;
  candleShapes.push(rectNode(`SP Wick ${idx}`, dx + 6, wickTop, 3, wickBot - wickTop, col, null, 2));
  candleShapes.push(rectNode(`SP Body ${idx}`, dx, bodyTop, 15, bodyH, col, null, 3));
});

const script = [
  { command: 'page.rename', params: { name: 'GitHub Social Preview' } },
  {
    command: 'node.create',
    params: {
      type: 'frame',
      name: 'Market Plus Social Preview (1280x640)',
      x: 0,
      y: 0,
      width: 1280,
      height: 640,
      props: { fill: L.background, clip: true },
      children: [
        // Subtle pastel geometry accents anchored in safe zones
        {
          type: 'ellipse',
          name: 'Accent Blue Circle',
          x: 920,
          y: -140,
          width: 480,
          height: 480,
          props: { fill: L.pastelBlue }
        },
        {
          type: 'ellipse',
          name: 'Accent Mint Circle',
          x: 960,
          y: 380,
          width: 400,
          height: 400,
          props: { fill: L.pastelMint }
        },
        // Left Brand & Title block (padded 72px inside safe margin)
        {
          type: 'frame',
          name: 'Brand Mark',
          x: 72,
          y: 72,
          width: 48,
          height: 48,
          props: { fill: L.accent, cornerRadius: 12 },
          children: [
            textNode('M+', 9, 11, 20, L.onAccent, 700, 32, 'Monogram')
          ]
        },
        textNode('MARKET PLUS · v1.0.0', 134, 84, 18, L.ink, 700, 340, 'Brand Wordmark'),
        textNode('Local-first multi-asset', 72, 156, 52, L.ink, 700, 620, 'Headline Line 1'),
        textNode('market research.', 72, 218, 52, L.ink, 700, 620, 'Headline Line 2'),
        textNode(
          'Deterministic Rust analytics, IDX Bandarmology, crypto microstructure, walk-forward backtesting, and local Gemma AI.',
          72,
          302,
          20,
          L.muted,
          500,
          590,
          'Subtitle Copy'
        ),
        badge('Badge Simulated', 72, 398, 'SIMULATED PAPER TRADING ONLY', L.pastelLavender, L.simulatedBannerText, 248, 34),
        badge('Badge Stack', 332, 398, 'RUST · TAURI 2 · KMP UNIFFI', L.pastelBlue, L.accent, 232, 34),
        textNode('WINDOWS x64 · ANDROID ARM64 · MIT / CLEAN-ROOM', 72, 532, 15, L.ink, 700, 560, 'Platform Footer'),

        // Right Bento Preview Card
        {
          type: 'frame',
          name: 'Bento Preview Card',
          x: 716,
          y: 88,
          width: 492,
          height: 464,
          props: { fill: L.surface, stroke: L.border, strokeWeight: 1, cornerRadius: 18, clip: true },
          children: [
            textNode('IDX · CRYPTO · FX WORKSTATION', 24, 24, 13, L.muted, 700, 260),
            badge('Signal Card Pill', 330, 20, 'BUY +64 (SIM)', L.pastelMint, L.up, 138, 28),
            rectNode('Grid Line 1', 24, 110, 444, 1, L.border, null, 0),
            rectNode('Grid Line 2', 24, 170, 444, 1, L.border, null, 0),
            rectNode('Grid Line 3', 24, 230, 444, 1, L.border, null, 0),
            rectNode('Grid Line 4', 24, 290, 444, 1, L.border, null, 0),
            {
              type: 'frame',
              name: 'Candlestick Canvas',
              x: 42,
              y: 66,
              width: 420,
              height: 246,
              props: { fill: 'transparent', clip: false },
              children: candleShapes
            },
            // Bottom mini Bento tiles inside card
            {
              type: 'frame',
              name: 'Tile Flow',
              x: 24,
              y: 332,
              width: 214,
              height: 82,
              props: { fill: L.surfaceAlt, stroke: L.border, strokeWeight: 1, cornerRadius: 10 },
              children: [
                textNode('Broker Skew (3-Top)', 12, 12, 12, L.muted, 600, 180),
                textNode('+68.4 · Accumulation Proxy', 12, 36, 14, L.up, 700, 190)
              ]
            },
            {
              type: 'frame',
              name: 'Tile Risk',
              x: 254,
              y: 332,
              width: 214,
              height: 82,
              props: { fill: L.surfaceAlt, stroke: L.border, strokeWeight: 1, cornerRadius: 10 },
              children: [
                textNode('Deterministic Backtest', 12, 12, 12, L.muted, 600, 180),
                textNode('OOS + Walk-Forward Seeded', 12, 36, 14, L.accent, 700, 190)
              ]
            },
            textNode('Illustrative chart · Not investment advice · Adrian Syah Abidin', 24, 428, 12, L.muted, 500, 444)
          ]
        }
      ]
    }
  },
  { command: 'design.audit', params: { preset: 'accessibility' } }
];

const outJson = path.join(rootDir, 'scripts', 'social-preview.json');
fs.writeFileSync(outJson, JSON.stringify(script, null, 2));
console.log('Wrote', outJson);
