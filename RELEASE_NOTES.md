# Market Plus v1.2.0 — Public Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v1.2.0` adds full zero-repainting chart patterns (**Head & Shoulders / Inverse H&S**, **Flags / Pennants / Ascending & Descending Triangles**, **Gartley / Butterfly / Bat / Crab Harmonics**, **Elliott Wave Impulse**, and **Wolfe Wave Point-5 BUY/SELL triangles**), **MA7 / MA30 / MA50 / MACD / Bollinger / Volume / Fibonacci retracement** overlays across Windows Desktop and Android Compose, alongside verified live multi-asset feeds (`BBCA.JK`, `LTCUSDT`, `BNBUSDT`, `USDJPY=X` M5).

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v1.2.0-windows-x64-setup.exe` (`4,267,633` bytes / `4.07 MiB`) — Windows NSIS installer (unsigned; SHA-256 `4ec2611048340bdef284fcfb91b3e0a024079cca180f35d369f83e61abe2c6be`).
- `MarketPlus-v1.2.0-android-arm64.apk` (`25,559,208` bytes, `versionCode 120`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `3824abcc8d2588668e91706ea32ad8322f794607e27417fae701ce482316f718`; live verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages, SHA-256 `799c8f245e84f1721879a71e52b4f6b435f61a107fa51dac8799f33201dbcd58`) — Release checksums and SPDX 2.3 Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders remain strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Microstructure Non-Attribution**: Crypto CVD, depth imbalance, Volume Profile, and perpetual OI describe public market liquidity without attributing identity to specific market makers.
- **Code Signing**: Windows Authenticode commercial certificate is not configured on the build host (NSIS installer is unsigned; Android APK is v2-signed).
