import fs from 'node:fs';
import path from 'node:path';

const TOKENS_PATH = path.join(process.cwd(), 'apps/desktop/ui/src/styles/tokens.css');
const css = fs.readFileSync(TOKENS_PATH, 'utf8').replace(/\r\n/g, '\n');

function extractThemeVars(blockHeader) {
  const idx = css.indexOf(blockHeader);
  if (idx === -1) throw new Error(`Missing CSS block ${blockHeader}`);
  const start = css.indexOf('{', idx);
  const end = css.indexOf('}', start);
  const body = css.slice(start + 1, end);
  const vars = {};
  for (const match of body.matchAll(/(--mp-[a-z0-9-]+)\s*:\s*(#[0-9a-fA-F]{6})\s*;/g)) {
    vars[match[1]] = match[2];
  }
  return vars;
}

function linearize(c) {
  const s = c / 255;
  return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function luminance(hex) {
  const n = parseInt(hex.slice(1), 16);
  const r = (n >> 16) & 255;
  const g = (n >> 8) & 255;
  const b = n & 255;
  return 0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b);
}

function contrastRatio(fg, bg) {
  const l1 = luminance(fg);
  const l2 = luminance(bg);
  const [hi, lo] = l1 >= l2 ? [l1, l2] : [l2, l1];
  return (hi + 0.05) / (lo + 0.05);
}

const checks = [
  ['--mp-ink', '--mp-bg', 4.5],
  ['--mp-ink', '--mp-surface', 4.5],
  ['--mp-ink', '--mp-surface-alt', 4.5],
  ['--mp-muted', '--mp-surface', 4.5],
  ['--mp-up', '--mp-surface', 4.5],
  ['--mp-down', '--mp-surface', 4.5],
  ['--mp-warning', '--mp-surface', 4.5],
  ['--mp-accent', '--mp-surface', 4.5],
  ['--mp-on-accent', '--mp-accent', 4.5],
  ['--mp-sim-text', '--mp-sim-bg', 4.5],
];

const light = extractThemeVars(":root,\n[data-theme='light']");
const dark = extractThemeVars("[data-theme='dark']");

let failed = false;
for (const [label, vars] of [
  ['light', light],
  ['dark', dark],
]) {
  for (const [fgKey, bgKey, minRatio] of checks) {
    const fg = vars[fgKey];
    const bg = vars[bgKey];
    if (!fg || !bg) {
      console.error(`Missing token for contrast check in ${label}: ${fgKey} / ${bgKey}`);
      failed = true;
      continue;
    }
    const ratio = contrastRatio(fg, bg);
    if (ratio < minRatio) {
      console.error(`WCAG FAIL [${label}] ${fgKey} (${fg}) on ${bgKey} (${bg}) = ${ratio.toFixed(2)}:1 < ${minRatio}:1`);
      failed = true;
    }
  }
}

if (failed) process.exit(1);
console.log('WCAG 2.2 AA token contrast check: PASS (light & dark themes >= 4.5:1)');
