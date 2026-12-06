# Market Plus v1.1.0 — Release Notes (Live Multi-Asset Market Intelligence)

## Highlights
Market Plus v1.1.0 extends the deterministic v1.0.0 core with strictly **Zero-Mock** live multi-asset market intelligence across **Windows x64** (`MarketPlus-v1.1.0-windows-x64-setup.exe`) and **Android arm64** (`MarketPlus-v1.1.0-android-arm64.apk`):
- **IDX Equities (`BBCA.JK`)**: Live Yahoo Finance daily OHLCV through `2026-12-04` (`476` bars, Close `6,100 IDR`) and FY2025/Q3-2026 financial statement fundamentals (`P/E 13.04x`, `ROE 20.44%`), generating IDX 25-IDR tick-aligned Entry, Stop-Loss, and Target 1/2 levels.
- **Crypto Market Flow (`LTCUSDT`, `BNBUSDT`)**: Real Binance Spot OHLCV, L2 depth imbalance, `500` executed `aggTrades` aggressor CVD, Volume Profile (`VAL`/`POC`/`VAH`), Gate.io Perpetual OI/OI Delta/Funding/LSR, Wyckoff structure, and explicit Accumulation & Distribution price zones.
- **Forex Intraday (`USD/JPY M5`)**: `1,416` live 5-minute FX bars through `2026-12-04T21:59:59Z` (`160.706`), `EMA9/20/50`, `RSI14`, `MACD`, `ATR14`, `ADX14`, JPY pip Entry/SL/TP1/TP2, and non-leaky chronological M5 replay (`48` trades, `35.4%` win rate, `-9.7` pips, PF `0.97`).

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v1.1.0-windows-x64-setup.exe` (`4,257,940` bytes / `4.06 MiB`) — Windows NSIS installer (unsigned; SHA-256 `3ae8a2e9fd86ad2c41ee5f2fbcc758edb241349d010677d99b021d1b40c4160f`).
- `MarketPlus-v1.1.0-android-arm64.apk` (`25,477,288` bytes, `versionCode 110`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `b6f90fb936d277fa15a8082f12d3ff69d1067e91d7b1100afd15cbd034d8f14c`; verified live on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` & `sbom.spdx.json` (`887` SPDX packages, SHA-256 `a7f679afa65d79ad1749302ade124de70d98028f2355046ea62effc9992bb85f`) — Release checksums and SPDX 2.3 Software Bill of Materials.

## Important Disclosures & Limitations
- **Simulated Trading Only**: All backtests and paper orders remain strictly `SIMULATED`. Zero real-money brokerage execution or custody exists.
- **Microstructure Non-Attribution**: Crypto CVD, depth imbalance, Volume Profile, and perpetual OI describe public market liquidity without attributing identity to specific market makers.
- **Signing & GitHub Publication**: Windows Authenticode commercial certificate is not configured on the build host (EXE is unsigned). Remote GitHub release publication awaits owner `gh auth refresh -h github.com` and remote repository setup.
