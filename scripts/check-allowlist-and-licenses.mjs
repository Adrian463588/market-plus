import fs from 'node:fs';
import path from 'node:path';
import { execSync } from 'node:child_process';

const ROOT = process.cwd();
const ALLOWED_HOSTS = new Set([
  'query1.finance.yahoo.com',
  'query2.finance.yahoo.com',
  'fc.yahoo.com',
  'feeds.finance.yahoo.com',
  'finance.yahoo.com',
  'api.binance.com',
  'data-api.binance.vision',
  'stream.binance.com',
  'data-stream.binance.vision',
  'developers.binance.com',
  'api.gateio.ws',
  'www.gate.io',
  'indodax.com',
  'www.ecb.europa.eu',
  'api.frankfurter.app',
  'www.frankfurter.app',
  'api.twelvedata.com',
  'twelvedata.com',
  'web.ksei.co.id',
  'data.idx.co.id',
  'api.gold-api.com',
  'api.alternative.me',
  'alternative.me',
  'cointelegraph.com',
  'www.w3.org',
  'schemas.android.com',
  '127.0.0.1',
  'localhost',
]);

const RUNTIME_DIRS = [
  'crates',
  'apps/desktop/src-tauri/src',
  'apps/desktop/ui/src',
  'apps/mobile/shared/src/commonMain',
  'apps/mobile/androidApp/src/main',
];

const IGNORE_DIRS = new Set(['node_modules', 'target', 'build', 'tests', 'test', '.git', 'dist']);

function walk(dir, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (IGNORE_DIRS.has(entry.name)) continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, out);
    else if (/\.(rs|ts|tsx|kt|xml)$/i.test(entry.name) && !/\.test\.(ts|tsx|kt)$/i.test(entry.name)) {
      out.push(full);
    }
  }
  return out;
}

const urlRe = /https?:\/\/([a-zA-Z0-9.-]+)/g;
const violations = [];
for (const rel of RUNTIME_DIRS) {
  for (const file of walk(path.join(ROOT, rel))) {
    const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/);
    let inCfgTest = false;
    lines.forEach((line, idx) => {
      if (line.includes('#[cfg(test)]')) inCfgTest = true;
      if (inCfgTest) return;
      const trimmed = line.trim();
      if (trimmed.startsWith('//') || trimmed.startsWith('///') || trimmed.startsWith('*')) return;
      let m;
      while ((m = urlRe.exec(line)) !== null) {
        const host = m[1].toLowerCase();
        if (!ALLOWED_HOSTS.has(host) && !host.includes('example.com')) {
          violations.push(`${path.relative(ROOT, file)}:${idx + 1} -> ${host}`);
        }
      }
    });
  }
}

if (violations.length > 0) {
  console.error('Allowlist check FAILED:\n' + violations.join('\n'));
  process.exit(1);
}
console.log(`allowlist check: PASS (0 violations across ${RUNTIME_DIRS.length} runtime roots)`);

// Check Cargo metadata licenses against deny.toml allowlist if cargo is available
try {
  const metaJson = execSync('cargo metadata --format-version 1', {
    cwd: ROOT,
    maxBuffer: 32 * 1024 * 1024,
    stdio: ['ignore', 'pipe', 'pipe'],
  }).toString('utf8');
  const meta = JSON.parse(metaJson);
  const PERMISSIVE = /^(MIT|Apache-2\.0(?:\s+WITH\s+LLVM-exception)?|BSD-2-Clause|BSD-3-Clause|CDLA-Permissive-2\.0|ISC|MPL-2\.0|Zlib|Unicode-3\.0|Unicode-DFS-2016|BSL-1\.0|CC0-1\.0|Unlicense|0BSD|OpenSSL)$/i;
  const blocked = [];
  for (const pkg of meta.packages) {
    if (!pkg.source) continue;
    const raw = String(pkg.license || '').trim();
    if (!raw) continue;
    // Split SPDX OR alternatives; pass if at least one alternative consists solely of permissive terms
    const orBranches = raw.split(/\s+OR\s+|\s*\/\s*/i).map((b) => b.replace(/[()]/g, '').trim());
    const ok = orBranches.some((branch) =>
      branch.split(/\s+AND\s+/i).every((term) => PERMISSIVE.test(term.trim()))
    );
    if (!ok) {
      blocked.push(`${pkg.name}@${pkg.version}: ${pkg.license}`);
    }
  }
  if (blocked.length > 0) {
    console.error('License gate FAILED (copyleft crate detected):\n' + blocked.join('\n'));
    process.exit(1);
  }
  console.log(`license check: PASS (${meta.packages.length} workspace + transitive crates checked, 0 copyleft)`);
} catch (err) {
  console.error('Failed to run cargo metadata:', err.message);
  process.exit(1);
}
