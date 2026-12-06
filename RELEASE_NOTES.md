# Market Plus v1.0.0 — Release Notes (Local Verified Release Candidate)

## Highlights
Market Plus v1.0.0 is a local-first multi-asset market intelligence, quantitative research, walk-forward backtesting, and simulated paper-trading workstation for **Windows x64** (Rust + Tauri 2) and **Android arm64** (Kotlin Multiplatform + Jetpack Compose + UniFFI).

## Included Release Candidate Artifacts
- `MarketPlus-v1.0.0-windows-x64-setup.exe` — Windows NSIS installer (unsigned; SHA-256 verified in `SHA256SUMS.txt`).
- `MarketPlus-v1.0.0-android-arm64.apk` — Android arm64-v8a release APK (signed locally with v2 APK signature scheme, verified on physical Android hardware).
- `SHA256SUMS.txt` & `sbom.spdx.json` — Release checksums and SPDX Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders are strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Authorized Data & Regional Availability**: Public Crypto (Binance Vision) and Reference FX (Frankfurter) feeds are operational; paid IDX Broker Summary / OANDA v20 live APIs require user-owned credentials in OS Credential Manager / Android Keystore (or authorized IDX CSV/JSON import).
- **Signing & GitHub Publication**: Windows Authenticode commercial certificate is not configured on the build host (EXE is unsigned). Remote GitHub release publication awaits user `gh auth refresh -h github.com` and visibility/license approval.
