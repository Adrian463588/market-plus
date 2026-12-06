# Market Plus v1.0.0 — Release Notes (Local Verified Release Candidate)

## Highlights
Market Plus v1.0.0 is a local-first multi-asset market intelligence, quantitative research, walk-forward backtesting, and simulated paper-trading workstation for **Windows x64** (Rust + Tauri 2) and **Android arm64** (Kotlin Multiplatform + Jetpack Compose + UniFFI).

## Included Release Candidate Artifacts
- `MarketPlus-v1.0.0-windows-x64-setup.exe` (`4,191,004` bytes) — Windows NSIS installer (unsigned; SHA-256 `3a3ade069333970cad23fdec58da5589943c5b249d7051a4c09fab1050e5ec48`).
- `MarketPlus-v1.0.0-android-arm64.apk` (`25,116,840` bytes, `versionCode 101`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `fe6cc35ecfbc5347686b86cc8bccf0f96f76c39ee91b15a4c1ab5c763b2886d5`; upgrade-tested on `RRCN3008VYE`).
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages) — Release checksums and SPDX 2.3 Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders are strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Authorized Data & Regional Availability**: Public Crypto (Binance Vision) and Reference FX (Frankfurter) feeds are operational; paid IDX Broker Summary / OANDA v20 live APIs require user-owned credentials in OS Credential Manager / Android Keystore (or authorized IDX CSV/JSON import).
- **Signing & GitHub Publication**: Windows Authenticode commercial certificate is not configured on the build host (EXE is unsigned). Remote GitHub release publication awaits user `gh auth refresh -h github.com` and visibility/license approval.
