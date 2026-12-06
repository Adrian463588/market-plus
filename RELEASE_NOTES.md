# Market Plus v2.1.0-rc.1 — Pre-Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v2.1.0-rc.1` overhauls both Windows Desktop and Android into chart-first daily-driver financial research terminals backed by live multi-asset symbol search, real quotes, and all 10 interactive TradingView drawing tools:
- **Dynamic Global Instrument Search & Live Quotes**:
  - Search IDX equities/indices (`BBCA`, `BMRI`, `BBRI`, `BBNI`, `TLKM`, `IHSG` = `^JKSE`), any Binance Spot pair (`/api/v3/exchangeInfo` catalog with Gate.io Spot fallback), and Yahoo/dynamic FX pairs (`AUDJPY`, `USDJPY`, `EURUSD`, `GBPUSD`, `AUDUSD`, `USDIDR`).
  - Independent timeframe (`1m`, `5m`, `15m`, `30m`, `1h`, `4h`, `1d`, `1w`, `1M`) and historical range (`1D`, `5D`, `1M`, `3M`, `6M`, `1Y`, `All`) controls with Yahoo intraday range clamping.
  - Authoritative symbol selection with monotonic sequence guards and immediate state clearing prevents stale cross-symbol flashes during rapid switches.
- **Desktop Chart-First Terminal & 10 Drawing Tools (`ChartWorkspace.tsx` + `ChartDrawingOverlay.tsx`)**:
  - Left Watchlist + `Ctrl+K`/`/` Global Search popover, full center Lightweight Charts v5 canvas (Candles, OHLC `BarSeries`, Heikin-Ashi, Line, Volume, MA/Bollinger/Fib/Wolfe overlays, RSI/MACD panes, Fullscreen, Fit), and collapsible/resizable Research Inspector (`Technical | Fundamental | Flow | AI`).
  - Interactive SVG overlay supporting all 10 tools (`Trendline`, `H-Line`, `V-Line`, `Ray`, `Parallel Channel`, `Rectangle`, `Fib Retracement`, `Brush`, `Note`, `Price Measure`) with draggable handles, magnet snap, lock/hide/delete/color editing, `Ctrl+Z`/`Ctrl+Y` undo/redo, and isolated SQLite `{ts, price}` persistence.
- **Android Touch-First Chart Workspace & Drawing Mode (`InteractiveChartCanvas.kt`)**:
  - Visible right Price Axis with dashed latest-price line & pill, bottom Time Axis, pinch/zoom/pan, tap OHLC crosshair HUD, scrollable `1m..1M` & `1D..All` bars, Draw Bottom Sheet for all 10 touch tools with explicit `Done` mode, and SQLite restart persistence verified on physical `RRCN3008VYE` (`ADB_FATAL_COUNT=0`).

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v2.1.0-rc.1-windows-x64-setup.exe` (`4,392,458` bytes / `4.19 MiB`) — Windows NSIS installer (unsigned; SHA-256 `9f045bc4b431bbd7a884fdb066d01d4e39cd1fba3590c33f893ddd349ec55d8f`).
- `MarketPlus-v2.1.0-rc.1-android-arm64.apk` (`27,331,951` bytes / `26.07 MiB`, `versionCode 210`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `160e103624767237a8d42b899d24f47922a83bf6eb3bdbb2963b18028592abea`; verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` (`302` bytes) & `sbom.spdx.json` (`160,649` bytes, `887` SPDX packages, SHA-256 `6b6aef4704e5a89e09100a096c9c733f9dca19ebfa9625e32c040c4f8b148949`).

## Honest Known Limitations & Status Disclosures (`v2.1.0-rc.1`)
- **Analysis Only**: Zero real-money or paper brokerage execution exists in the application.
- **BLOCKED Feeds Without Paid License**: Live IDX Broker Summary API ([ADR-007](docs/adr/ADR-007-idx-broker-summary-source.md); authorized CSV import supported) and commercial Forex Economic Calendar remain **BLOCKED** pending user-supplied licensed keys.
- **Windows Signing**: Windows Authenticode commercial certificate is absent on the build host (NSIS installer is unsigned; Android APK is v2-signed).
