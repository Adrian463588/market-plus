import { chromium } from '../../apps/desktop/ui/node_modules/playwright-core/index.mjs';
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

const uiDir = path.resolve(import.meta.dirname, '../../apps/desktop/ui');
const outDir = process.env.MARKETPLUS_E2E_SCREENSHOTS
  ? path.resolve(process.env.MARKETPLUS_E2E_SCREENSHOTS)
  : path.resolve(import.meta.dirname, '../../docs/screenshots/desktop');
fs.mkdirSync(outDir, { recursive: true });

const viteBin = path.join(uiDir, 'node_modules/vite/bin/vite.js');
const server = spawn(process.execPath, [viteBin, 'preview', '--port', '4173', '--strictPort'], {
  cwd: uiDir,
  stdio: 'pipe',
});

async function waitForServer(url, timeoutMs = 15000) {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    try {
      const r = await fetch(url);
      if (r.ok) return;
    } catch {
      // retry
    }
    await new Promise((r) => setTimeout(r, 300));
  }
  throw new Error('Preview server failed to start');
}

try {
  await waitForServer('http://localhost:4173');
  const executablePath = process.env.PW_CHROME_EXE || 'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe';
  const browser = await chromium.launch({ headless: true, executablePath });
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  const consoleErrors = [];
  const pageErrors = [];
  page.on('console', (msg) => {
    if (msg.type() === 'error') consoleErrors.push(msg.text());
  });
  page.on('pageerror', (err) => pageErrors.push(err.message));

  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('http://localhost:4173', { waitUntil: 'networkidle' });
  await page.getByText('Market Plus', { exact: true }).waitFor();
  await page.getByText('Analysis Only', { exact: true }).waitFor();
  await page.getByRole('button', { name: '30m' }).waitFor();
  await page.getByRole('button', { name: 'Parallel Channel' }).waitFor();
  await page.getByRole('button', { name: 'Toggle Drawings List' }).waitFor();
  await page.screenshot({ path: path.join(outDir, 'desktop-chart-terminal.png') });

  // Verify Terminal (BentoGrid + ForecastCard + CommandBar)
  const cmdBar = page.getByRole('combobox', { name: 'Terminal Command Bar (Ctrl+K)' });
  await cmdBar.fill('BBCA.JK FC 20');
  await cmdBar.press('Enter');
  await page.getByText(/Projected 20-day price bounds|Quantile Forecast/i).first().waitFor();
  await page.getByRole('note').first().waitFor();
  await page.screenshot({ path: path.join(outDir, 'desktop-terminal-bento.png') });

  // Switch back to Chart & Screener & Markets overview tabs
  await page.getByRole('button', { name: 'Screener' }).click();
  await page.getByRole('button', { name: 'Run Screener' }).waitFor();
  await page.getByRole('button', { name: 'Markets' }).click();
  await page.getByText(/Data Sources & Market Connections/i).waitFor();
  await page.screenshot({ path: path.join(outDir, 'desktop-markets.png') });

  // Keyboard shortcuts modal test
  await page.keyboard.press('Shift+?');
  await page.getByRole('dialog', { name: 'Keyboard Shortcuts' }).waitFor();
  await page.getByRole('button', { name: 'Close' }).click();

  // Test responsive compact toggle and collapsible More / Labs tabs
  await page.getByRole('button', { name: /More \/ Labs/i }).click();
  await page.getByRole('button', { name: 'Historical Test' }).click();
  await page.getByText(/Walk-Forward Historical Test/i).waitFor();
  await page.screenshot({ path: path.join(outDir, 'desktop-backtest.png') });

  await page.getByRole('button', { name: 'Journal' }).click();
  await page.getByText(/Recommendation Journal/i).waitFor();
  await page.screenshot({ path: path.join(outDir, 'desktop-journal.png') });

  // Verify dark theme toggle
  await page.getByRole('button', { name: 'Dark' }).click();
  const themeAttr = await page.evaluate(() => document.documentElement.getAttribute('data-theme'));
  if (themeAttr !== 'dark') throw new Error(`Expected dark theme, got ${themeAttr}`);
  await page.getByRole('button', { name: 'Markets' }).click();
  await page.screenshot({ path: path.join(outDir, 'desktop-markets-dark.png') });

  // Verify zero horizontal overflow and single-line top-bar buttons across 1440px, 1280px, and 1024px
  for (const vp of [
    { width: 1440, height: 900 },
    { width: 1280, height: 800 },
    { width: 1024, height: 768 },
  ]) {
    await page.setViewportSize(vp);
    const hasOverflow = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    if (hasOverflow) throw new Error(`Horizontal overflow detected at ${vp.width}x${vp.height}`);
    const topbarWrap = await page.evaluate(() => {
      const btns = Array.from(document.querySelectorAll('.mp-topbar-utils > button, .mp-brand'));
      return btns.some((el) => el.getBoundingClientRect().height > 40);
    });
    if (topbarWrap) throw new Error(`Wrapped top-bar control detected at ${vp.width}x${vp.height}`);
  }

  // Live Chart Interactive Verification (Bug #1 timeframe/range persistence + Bug #2 15s historical pan stability)
  const chartPage = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  const chartErrors = [];
  chartPage.on('console', (msg) => {
    if (msg.type() === 'error') chartErrors.push(msg.text());
  });
  chartPage.on('pageerror', (err) => chartErrors.push(err.message));

  await chartPage.addInitScript(() => {
    const startMs = 1704067200000; // 2024-01-01
    const mkBars = (count, stepMs) => Array.from({ length: count }, (_, i) => ({
      instrument_id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
      interval: stepMs > 86400000 ? '1M' : '1d',
      open_ts: startMs + i * stepMs,
      close_ts: startMs + (i + 1) * stepMs - 1,
      open: String(42000 + Math.sin(i * 0.15) * 4000 + i * 120),
      high: String(42500 + Math.sin(i * 0.15) * 4000 + i * 120),
      low: String(41500 + Math.sin(i * 0.15) * 4000 + i * 120),
      close: String(42100 + Math.sin(i * 0.15) * 4000 + i * 120),
      volume: String(2500 + i * 10),
      volume_kind: 'exchange_volume',
      provider_id: 'binance_public',
      revision: 1,
      is_final: true,
      received_ts: startMs + (i + 1) * stepMs,
    }));
    const dailyBars = mkBars(220, 86400000);
    const weeklyBars = mkBars(120, 7 * 86400000);
    const monthlyBars = mkBars(80, 30 * 86400000);
    const mkInd = (n) => ({
      sma20: Array.from({ length: n }, (_, i) => (i >= 19 ? 43000 + i * 100 : null)),
      sma30: Array.from({ length: n }, (_, i) => (i >= 29 ? 42800 + i * 100 : null)),
      sma45: Array.from({ length: n }, (_, i) => (i >= 44 ? 42500 + i * 100 : null)),
      rsi14: Array.from({ length: n }, (_, i) => 45 + (i % 20)),
      bb_upper: Array.from({ length: n }, (_, i) => (i >= 19 ? 46000 + i * 100 : null)),
      bb_lower: Array.from({ length: n }, (_, i) => (i >= 19 ? 40000 + i * 100 : null)),
    });
    const mkPat = (idx) => ([
      [{
        name: 'Wolfe Wave Bullish',
        category: 'wolfe_wave',
        bias: 'bullish',
        detected_at_index: idx,
        marker_index: idx,
        signal_marker: 'BUY',
        invalidation_price: 41000,
        channel_points: [[idx - 40, 41000], [idx - 30, 45000], [idx - 20, 42000], [idx - 10, 46000], [idx, 42500]],
      }],
      [{ kind: 'support', level: 42500, touches: 4 }],
    ]);
    let streamCb = null;
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    window.__TAURI_INTERNALS__ = {
      transformCallback: (cb) => {
        streamCb = cb;
        return 1;
      },
      invoke: async (cmd, args = {}) => {
        if (cmd === 'plugin:event|listen') return 1;
        if (cmd === 'list_instruments') {
          return [{
            id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
            name: 'Bitcoin / Tether USD',
            tick_size: '0.01',
            lot_size: '0.00001',
            timezone: 'UTC',
            sector: 'Layer-1 Crypto',
            active: true,
          }];
        }
        if (cmd === 'get_bars' || cmd === 'refresh_bars_range') {
          const iv = args.interval || '1d';
          return iv === '1M' ? monthlyBars : iv === '1w' ? weeklyBars : dailyBars;
        }
        if (cmd === 'calculate_indicators') {
          const iv = args.interval || '1d';
          return mkInd(iv === '1M' ? monthlyBars.length : iv === '1w' ? weeklyBars.length : dailyBars.length);
        }
        if (cmd === 'detect_patterns') {
          const iv = args.interval || '1d';
          const n = iv === '1M' ? monthlyBars.length : iv === '1w' ? weeklyBars.length : dailyBars.length;
          return mkPat(n - 8);
        }
        if (cmd === 'evaluate_signal') {
          return {
            id: 'sig-1',
            instrument_id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
            direction: 'buy',
            score: 62,
            strategy_version: 'ma_alignment_v1@2.0.0',
            reason: 'Moving averages aligned bullish above medium-term support.',
            invalidation_price: '44200',
            evidence: [{ evidence_id: 'EV-1', explanation: 'Close above 20-day moving average with healthy RSI.' }],
            inputs_hash: 'abc123',
            created_ts: Date.now(),
          };
        }
        if (cmd === 'fetch_live_quote') {
          return {
            instrument_id: { venue: 'BINANCE', symbol: 'BTCUSDT', asset_class: 'crypto', quote_currency: 'USDT' },
            price: 68420,
            change_pct: 2.15,
            bid: 68419,
            ask: 68421,
            volume_24h: 125000,
            provider_id: 'binance_public',
            market_state: 'Live stream',
            as_of_ts: Date.now(),
            retrieved_ts: Date.now(),
          };
        }
        if (cmd === 'start_crypto_stream') {
          if (!window.__mpTickInterval) {
            let bump = 0;
            window.__mpTickInterval = setInterval(() => {
              if (!streamCb) return;
              bump += 1;
              const last = dailyBars[dailyBars.length - 1];
              streamCb({
                payload: {
                  instrument_key: 'BINANCE:BTCUSDT:crypto:USDT',
                  interval: '1d',
                  stream_state: 'live_stream',
                  event_ts: Date.now(),
                  bar: { ...last, close: String(Number(last.close) + bump * 15), received_ts: Date.now() },
                },
              });
            }, 1000);
          }
          return 'crypto-kline-stream';
        }
        if (cmd === 'ollama_health') return { reachable: false, endpoint: 'http://127.0.0.1:11434', configured_model: 'gemma4:e2b', available_models: [], model_ready: false, guidance: 'Offline' };
        if (cmd === 'provider_statuses' || cmd === 'list_drawings' || cmd === 'list_recommendations' || cmd === 'list_manual_positions' || cmd === 'list_watchlist' || cmd === 'list_news_sentiment' || cmd === 'search_instruments' || cmd === 'fetch_batch_quotes') return [];
        return null;
      },
    };
  });

  await chartPage.goto('http://localhost:4173', { waitUntil: 'networkidle' });
  await chartPage.getByText('Tracked (1)').waitFor();
  await chartPage.locator('canvas').first().waitFor();
  await chartPage.screenshot({ path: path.join(outDir, 'desktop-chart-1280-polished.png') });

  // Switch 1d -> 1w -> 1M & 1M range -> confirm indicators/RSI stay attached
  await chartPage.getByRole('button', { name: '1w', exact: true }).click();
  await chartPage.waitForTimeout(400);
  await chartPage.getByRole('button', { name: '1M', exact: true }).first().click();
  await chartPage.waitForTimeout(400);
  const canvasCount1M = await chartPage.locator('canvas').count();
  if (canvasCount1M < 2) throw new Error(`Expected candlestick + RSI sub-pane canvases on 1M, got ${canvasCount1M}`);

  // Return to 1d, drag pan back into 2024 historical candles, wait 15s while live ticks run every 1s, assert no snap-back
  await chartPage.getByRole('button', { name: '1d', exact: true }).click();
  await chartPage.waitForTimeout(500);
  const mainCanvas = chartPage.locator('canvas').first();
  const box = await mainCanvas.boundingBox();
  if (!box) throw new Error('Missing chart canvas bounding box');
  for (let drag = 0; drag < 4; drag++) {
    await chartPage.mouse.move(box.x + box.width * 0.35, box.y + box.height * 0.5);
    await chartPage.mouse.down();
    await chartPage.mouse.move(box.x + box.width * 0.85, box.y + box.height * 0.5, { steps: 10 });
    await chartPage.mouse.up();
    await chartPage.waitForTimeout(150);
  }
  await chartPage.getByRole('button', { name: /Jump to Latest/i }).waitFor({ timeout: 4000 });
  const beforeWaitText = await chartPage.locator('.mp-card').nth(2).innerText();
  await chartPage.waitForTimeout(15500);
  // Still viewing history after 15.5s of 1s live ticks!
  const jumpBtnVisibleAfterWait = await chartPage.getByRole('button', { name: /Jump to Latest/i }).isVisible();
  if (!jumpBtnVisibleAfterWait) {
    throw new Error('Bug #2 regression: viewport snapped back to latest bar during 15s wait!');
  }
  if (beforeWaitText.length === 0) throw new Error('Chart card unexpectedly empty');
  await chartPage.getByRole('button', { name: /Jump to Latest/i }).click();
  await chartPage.waitForTimeout(300);
  const jumpHiddenAfterReset = await chartPage.getByRole('button', { name: /Jump to Latest/i }).isVisible();
  if (jumpHiddenAfterReset) {
    throw new Error('Expected Jump to Latest button to hide after clicking reset');
  }
  if (chartErrors.length > 0) {
    throw new Error(`Chart verification console errors: ${JSON.stringify(chartErrors)}`);
  }
  await chartPage.close();

  if (consoleErrors.length > 0 || pageErrors.length > 0) {
    throw new Error(`Console/page errors detected: console=${JSON.stringify(consoleErrors)} page=${JSON.stringify(pageErrors)}`);
  }
  console.log('Playwright UI + Accessibility + Responsive checks PASSED. Console errors: 0');
  await browser.close();
} finally {
  server.kill();
}
