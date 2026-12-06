# Market Plus v1.2.3 — Public Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v1.2.3` completes the Phase 0–6 Studio UI/UX Refinement Sprint while keeping all deterministic Rust financial calculations byte-identical:
- **Strict Symbol-Keyed Isolation & Typed Error Mapping**: Live Equity (`BBCA`), Crypto (`LTCUSDT`, `BNBUSDT`), and Forex (`USDJPY M5`) results, freshness timestamps, signals, and errors are strictly keyed per canonical `instrumentKey` so stale cards or notices never appear under another symbol. Network/HTTP failures render plain `UiError` banners with a 48dp `Retry` action and collapsible `Details`.
- **Verdict-First Hierarchy & Equal-Height Trade Plan Grids**: Android Research shows verdict + directional symbol (`▲`/`▼`/`◆`) + labeled `Fundamental`/`Technical` lenses + a 4-number Trade Plan (`Entry`, `SL`, `TP1`, `TP2` + tap-to-toggle jargon gloss) above collapsible supporting metrics, with loading skeletons, theme-aware Dark Mode colors, and `1.3x` font-scale layout stability.
- **Desktop Header Declutter & WCAG 2.2 AA Tokens**: Extended `tokens.css` with `--mp-border-strong` (`>=3:1` UI component contrast), 6-step `tnum` typography, `.mp-btn-ghost` utilities, single primary CTA per screen, and complete EN/ID glossary parity in `DESIGN.md`.
- **Linux Android CI Fix**: Restored `100755` executable mode on `apps/mobile/gradlew` and updated `.github/workflows/ci.yml`.

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v1.2.3-windows-x64-setup.exe` (`4,280,179` bytes / `4.08 MiB`) — Windows NSIS installer (unsigned; SHA-256 `abdcd3860345b4b4a24bc254117b36dc3d7943de25f7161c2378ce3dfc432037`).
- `MarketPlus-v1.2.3-android-arm64.apk` (`25,706,664` bytes, `versionCode 123`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `82bec1a2670d2928c640ba63baadedbed12c48d3fb6c1509b97498e072388f47`; live verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages, SHA-256 `b2f30e727a21257e7ef61cc20b307f6330b7100fadc675302bc1539e73974b62`) — Release checksums and SPDX 2.3 Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders remain strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Code Signing**: Windows Authenticode commercial certificate is not configured on the build host (NSIS installer is unsigned; Android APK is v2-signed).
