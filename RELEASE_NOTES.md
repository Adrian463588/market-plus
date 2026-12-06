# Market Plus v1.0.0 — Release Notes (Local Verified Release Candidate)

## Highlights
Market Plus v1.0.0 is a local-first multi-asset market intelligence, quantitative research, walk-forward backtesting, and simulated paper-trading workstation for **Windows x64** (Rust + Tauri 2) and **Android arm64** (Kotlin Multiplatform + Jetpack Compose + UniFFI).

## Included Release Candidate Artifacts
- `MarketPlus-v1.0.0-windows-x64-setup.exe` (`4,190,063` bytes) — Windows NSIS installer (unsigned; SHA-256 `ea3188ee0760529f1d3639e6589e0530a259eb2031115958e0c56beb0512524e`).
- `MarketPlus-v1.0.0-android-arm64.apk` (`25,133,224` bytes, `versionCode 102`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `a0f7ed23abdd5b535cd81dcef5646c2d7aa60c2bfae02d784a697cb1bc12bf6b`; visually verified on `RRCN3008VYE`).
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages, SHA-256 `d9e6fbf5c96365eb8a0c633ab44701b3a5ee5701a7e8ac2443bcf5b364e624fc`) — Release checksums and SPDX 2.3 Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders are strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Authorized Data & Regional Availability**: Public Crypto (Binance Vision) and Reference FX (Frankfurter) feeds are operational; paid IDX Broker Summary / OANDA v20 live APIs require user-owned credentials in OS Credential Manager / Android Keystore (or authorized IDX CSV/JSON import).
- **Signing & GitHub Publication**: Windows Authenticode commercial certificate is not configured on the build host (EXE is unsigned). Remote GitHub release publication awaits user `gh auth refresh -h github.com` and visibility/license approval.
