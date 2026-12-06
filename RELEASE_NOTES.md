# Market Plus v1.2.1 — Public Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v1.2.1` builds on `v1.2.0` with UI/UX polish, synchronized live state across both platforms, resilient public API retries, and clearer financial copy:
- **HTTP Retry Resilience & Clearer Signal Copy (`crates/market-data`, `crates/strategy`)**: Automatic 350ms single retry on transient transport/`408`/`429`/`5xx` failures for `BinanceProvider`, `YahooPublicProvider`, and `GateDerivativesProvider`, plus human-readable `evaluate_signal` factor descriptions.
- **Windows Desktop UI/UX & Live Sync (`apps/desktop/ui`)**: Accurate `--mp-warning` accent on `Data Sources` when disconnected, natural copy across KPIs and `Backtest Lab`, balanced 3-card pre-run `Backtest Lab` Bento summary, and live `Signal Inspector` synchronization for IDX Equity, Crypto Flow, and Forex M5.
- **Android Compose Metric Grids & Synced Signal Summary (`apps/mobile`)**: Scannable 2/3-column `MetricTile` cards with compact numbers (`485.40M`, `13.61M`, `6,100 IDR`), `Signal Summary` synchronized to `onRunLiveAnalysis` (no stale symbol carry-over), and clean offline/network error copy without raw request URLs.

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v1.2.1-windows-x64-setup.exe` (`4,275,722` bytes / `4.08 MiB`) — Windows NSIS installer (unsigned; SHA-256 `2b2007c7a8be74edbfcd6334b62d0a304f03a728248dccb6d272e856505a439d`).
- `MarketPlus-v1.2.1-android-arm64.apk` (`25,608,360` bytes, `versionCode 121`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `e8d71958d07f6ba8277fb577e72d9211c3ab95c42b9fb61bac5fb20d983722ae`; live verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages, SHA-256 `c9b9cbf524e80c3bd51348e5730f83726cb27c4edc33bbcd6a386b5a7430b083`) — Release checksums and SPDX 2.3 Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders remain strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Microstructure Non-Attribution**: Crypto CVD, depth imbalance, Volume Profile, and perpetual OI describe public market liquidity without attributing identity to specific market makers.
- **Code Signing**: Windows Authenticode commercial certificate is not configured on the build host (NSIS installer is unsigned; Android APK is v2-signed).
