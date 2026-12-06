# Market Plus v2.2.0 — General Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v2.2.0` aligns Windows Desktop and Android around harness-v2 analytical consistency, unified moving averages, cross-timeframe drawing persistence, live batch quotes, and global symbol navigation:
- **Analysis Consistency & Strategy Defaults (`crates/indicators`, `crates/patterns`, `crates/strategy`, `crates/flow`, `crates/application`)**:
  - Unified default chart & strategy alignment on **MA20 / MA30 / MA45** alongside `Stoch(14,3)` (`stoch_k`, `stoch_d`) and `macd_line`.
  - Enforced forward-only causal pattern-family mutual exclusion within 15-bar rolling windows (`detect_causal_patterns` preserves zero-repaint prefix invariance).
  - Added instrument-aware tick rounding (`round_for_instrument`) + normalized invalidation levels (`round_dp(4).normalize()`), explicit `Score ±X/100 (Weak|Moderate|Strong)`, automatic `TP1 < 1.0R` downgrade to `Hold / Watch Levels` (`is_watch_only: true` + `warnings`), Wyckoff vs Spot CVD divergence notes, and bounded-concurrency `fetch_batch_quotes`.
- **Desktop Workstation (`apps/desktop/ui`)**:
  - Default `MA20 / MA30 / MA45` overlays, optional `Stoch(14,3)` pane, `T/H/F/R` single-key drawing shortcuts (`Trendline`, `H-Line`, `Fib`, `Rect`), `Show Plan` dashed entry/stop/target lines, cross-timeframe drawing loading (`listDrawings(instrumentKey)`), live batch row quotes in Watchlist & Markets, single compact `DataStateChip`, collapsible `More / Labs` nav with Settings feature flags (`labs.backtest`, `labs.sentiment`, `labs.paperTrading: OFF`), and `ANALYSIS-SPEC §6` right Inspector ordering.
- **Android Touch-First App (`apps/mobile`)**:
  - Deleted the hardcoded 7-chip Research symbol picker (`D-02`) in favor of a global `SymbolSearchSheet` launched from the tappable TopBar symbol switcher (`<SYMBOL> ▾ · Switch`), single compact `DataStateChip`, adaptive-decimal live batch quotes on `Markets` rows, cross-timeframe `listDrawingsJson(key, null)` + `Plan` chart overlay, `MA20 / MA30 / MA45` defaults, and `ANALYSIS-SPEC §6` Research cards.

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v2.2.0-windows-x64-setup.exe` (`4,415,941` bytes / `4.21 MiB`) — Windows NSIS installer (unsigned; SHA-256 `c2a909cf02f76255b9fab4a217e8ffab3284e523c4c30d79c40a5f14968c31b3`).
- `MarketPlus-v2.2.0-android-arm64.apk` (`27,561,327` bytes / `26.28 MiB`, `versionCode 220`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `c8ff314c8aaf73c846eebc3160a951a61b7ea60effee50d6588892abd511e938`; verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` (`295` bytes) & `sbom.spdx.json` (`160,639` bytes, `887` SPDX packages, SHA-256 `c443d0d347cc393df5a18788b0b869ae369fe5e46fea711dc4a909eaac533c77`).

## Honest Known Limitations & Status Disclosures (`v2.2.0`)
- **Analysis Only**: Zero real-money or paper brokerage order execution (`labs.paperTrading` stays permanently OFF).
- **BLOCKED Paid Feeds**: Live IDX Broker Summary API ([ADR-007](docs/adr/ADR-007-idx-broker-summary-source.md); authorized CSV/JSON import supported) and commercial Forex Economic Calendar remain **BLOCKED** pending user-supplied licensed keys.
- **Windows Signing**: Windows Authenticode commercial certificate is absent on the build host (NSIS installer is unsigned; Android APK is v2-signed).
