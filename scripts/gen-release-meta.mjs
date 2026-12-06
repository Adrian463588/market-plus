import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const cargo = fs.readFileSync(path.join(root, 'Cargo.lock'), 'utf8');
const pkgs = [];
const spdxId = (source, coordinate) => `SPDXRef-${source}-${coordinate.replace(/[^a-zA-Z0-9.-]/g, '-')}`;
const re = /name = "([^"]+)"\r?\nversion = "([^"]+)"/g;
let m;
while ((m = re.exec(cargo)) !== null) {
  pkgs.push({
    name: m[1],
    SPDXID: spdxId('cargo', `${m[1]}-${m[2]}`),
    versionInfo: m[2],
    filesAnalyzed: false,
    downloadLocation: 'NOASSERTION',
  });
}

const npmLock = JSON.parse(fs.readFileSync(path.join(root, 'apps/desktop/ui/package-lock.json'), 'utf8'));
const outputDir = process.argv[2] ?? path.join(root, 'dist/release');
for (const [p, meta] of Object.entries(npmLock.packages || {})) {
  if (!p) continue;
  const name = p.replace(/^node_modules\//, '');
  if (meta.version) {
    pkgs.push({
      name,
      SPDXID: spdxId('npm', `${name}-${meta.version}`),
      versionInfo: meta.version,
      filesAnalyzed: false,
      licenseDeclared: meta.license || 'NOASSERTION',
      downloadLocation: 'NOASSERTION',
    });
  }
}

const androidReportPath = process.argv[3];
if (androidReportPath) {
  const report = fs.readFileSync(androidReportPath, 'utf8');
  if (!report.includes('releaseRuntimeClasspath') || !report.includes('BUILD SUCCESSFUL')) {
    throw new Error('Expected a successful Gradle releaseRuntimeClasspath dependency report');
  }
  const androidPackages = new Map();
  for (const line of report.split(/\r?\n/)) {
    if (/\(c\)|FAILED/.test(line)) continue;
    const match = line.match(/(?:\+---|\\---) ([^:\s]+):([^:\s]+)(?::([^\s]+))?(?: -> ([^\s]+))?/);
    if (!match) continue;
    const [, group, artifact, requested, selected] = match;
    const coordinate = selected?.includes(':')
      ? selected
      : `${group}:${artifact}:${selected ?? requested ?? ''}`;
    const [resolvedGroup, resolvedArtifact, version] = coordinate.split(':');
    if (!version) continue;
    const name = `${resolvedGroup}:${resolvedArtifact}`;
    androidPackages.set(coordinate, {
      name,
      SPDXID: spdxId('gradle', coordinate),
      versionInfo: version,
      filesAnalyzed: false,
      downloadLocation: 'NOASSERTION',
    });
  }
  if (!androidPackages.size) throw new Error('No Android runtime dependencies found in the report');
  pkgs.push(...androidPackages.values());
}

const sbom = {
  spdxVersion: 'SPDX-2.3',
  dataLicense: 'CC0-1.0',
  SPDXID: 'SPDXRef-DOCUMENT',
  name: `MarketPlus-v${npmLock.version}`,
  documentNamespace: `https://adriansyahabidin.vercel.app/spdx/market-plus-${npmLock.version}`,
  creationInfo: { created: new Date().toISOString(), creators: ['Person: Adrian Syah Abidin'] },
  packages: pkgs,
};
fs.mkdirSync(outputDir, { recursive: true });
fs.writeFileSync(path.join(outputDir, 'sbom.spdx.json'), JSON.stringify(sbom, null, 2));
console.log('Generated SBOM with packages:', pkgs.length);
