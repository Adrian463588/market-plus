# Market Plus v1.2.2 — Public Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v1.2.2` completes pattern-engine parity, governance documentation, and full DevSecOps release hardening:
- **Pattern Engine (`crates/patterns`)**: Added `Symmetrical Triangle`, deterministic `pattern_id`, `confidence`, Harmonic Potential Reversal Zone bounds (`prz_low` / `prz_high`), and 5-pivot `channel_points` for Harmonics and Wolfe Waves (`1-3-5` and `2-4`).
- **Desktop & Android Wolfe Wave Channels**: Rendered `1-3-5` and `2-4` converging channel lines alongside the Point-5 green BUY / red SELL triangles on both Windows Desktop (`ChartWorkspace.tsx`) and Android Compose (`TouchCandlestickCanvas`), verified live on `RRCN3008VYE`.
- **Governance & Provenance Docs**: Added `docs/DATA_SOURCES.md`, `docs/EVIDENCE.md`, expanded `docs/SKILLS_LOCK.md`, mirrored pastel banner assets into `assets/branding/market-plus-banner.{svg,png}`, and verified zero fixture leakage (`FIXTURE_BOUNDARY_VIOLATIONS=0`) and zero leaked secrets.

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v1.2.2-windows-x64-setup.exe` (`4,277,763` bytes / `4.08 MiB`) — Windows NSIS installer (unsigned; SHA-256 `fd11acd608ff2f93c97393b8c43fffa2298dee90bdaab9845b19c9daa6e9f3ac`).
- `MarketPlus-v1.2.2-android-arm64.apk` (`25,624,744` bytes, `versionCode 122`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `82c456a6916741c7c4a78c66d162f98e23f2717de92269d7a79186bb25079c63`; live verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages, SHA-256 `d998d6f76cc23586f9adf0f1b0aa2b8c713ad017ad92568f4b9a10ff8dbc9001`) — Release checksums and SPDX 2.3 Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders remain strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Microstructure Non-Attribution**: Crypto CVD, depth imbalance, Volume Profile, and perpetual OI describe public market liquidity without attributing identity to specific market makers.
- **Code Signing**: Windows Authenticode commercial certificate is not configured on the build host (NSIS installer is unsigned; Android APK is v2-signed).
