import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const cargo = fs.readFileSync(path.join(root, 'Cargo.lock'), 'utf8');
const pkgs = [];
const re = /name = "([^"]+)"\r?\nversion = "([^"]+)"/g;
let m;
while ((m = re.exec(cargo)) !== null) {
  pkgs.push({
    name: m[1],
    SPDXID: `SPDXRef-cargo-${m[1].replace(/[^a-zA-Z0-9.-]/g, '-')}-${m[2]}`,
    versionInfo: m[2],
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
      SPDXID: `SPDXRef-npm-${name.replace(/[^a-zA-Z0-9.-]/g, '-')}-${meta.version}`,
      versionInfo: meta.version,
      licenseDeclared: meta.license || 'NOASSERTION',
      downloadLocation: 'NOASSERTION',
    });
  }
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
