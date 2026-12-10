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
  await page.getByText(/Quantile Forecast Band/i).waitFor();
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

  // Verify zero horizontal overflow at 1440px, 1366px, and 1024px
  for (const vp of [
    { width: 1440, height: 900 },
    { width: 1366, height: 768 },
    { width: 1024, height: 768 },
  ]) {
    await page.setViewportSize(vp);
    const hasOverflow = await page.evaluate(() => document.documentElement.scrollWidth > window.innerWidth);
    if (hasOverflow) throw new Error(`Horizontal overflow detected at ${vp.width}x${vp.height}`);
  }

  if (consoleErrors.length > 0 || pageErrors.length > 0) {
    throw new Error(`Console/page errors detected: console=${JSON.stringify(consoleErrors)} page=${JSON.stringify(pageErrors)}`);
  }
  console.log('Playwright UI + Accessibility + Responsive checks PASSED. Console errors: 0');
  await browser.close();
} finally {
  server.kill();
}
