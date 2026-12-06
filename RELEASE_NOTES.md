# Market Plus v2.4.0 — General Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v2.4.0` (`versionCode 240` on Android) hardens Android phone workflows directly against **Samsung Galaxy S20 Ultra (`RRCN3008VYE`)**, adds independent live crypto CVD/depth reconciliation & HTTP `401`/offline SQLite recovery tests, and resolves desktop build/test/console polish items:
- **Android Native UX & Accessibility (`apps/mobile`)**:
  - Added drawing `Hide` / `Show` toggles and a scrollable `Saved Drawings` manager (`skipPartiallyExpanded = true` + `FlowRow` for `Snap`/`Undo`/`Redo`).
  - Dedicated landscape `Chart` canvas (`effectiveFullscreen` + `200.dp` minimum height, hiding fullscreen banners), added `Markets` sort chips (`Default`, `% Move`, `Price` with nulls last) placed cleanly below `Refresh` / `+ Symbol` for `2.0x` large-text visibility, raised chips to `48.dp`, and added TalkBack `contentDescription` + `heading()` semantics.
  - Verified on physical Samsung Galaxy S20 Ultra (`RRCN3008VYE`): `291ms` cold start, `1.0x`/`1.3x`/`2.0x` large-text `PASS`, landscape chart `[116, 295, 2200, 890]`, `Hide`/`Show` + restart drawing persistence (`2 -> 3 -> 3`) with `0` bleed on `BBCA`, Wi-Fi offline/recovery `PASS`, Dark/Light toggle, Recents icon, and `ADB_FATAL_COUNT=0`.
- **Venue Reconciliation & Recovery (`crates/application`, `crates/market-data`)**:
  - Reconciled live `binance_public` `BTCUSDT` executed-trade CVD (`-1.425`) and L2 order-book imbalance (`-0.0469`) to `0.0` difference across `300` trades and `50` depth rows.
  - Verified `ProviderRateBudget` recovery, read-only key rejection, and full SQLite preservation across HTTP `401` and closed-port offline errors (with `.no_proxy()` on loopback URLs).
- **Desktop Polish (`apps/desktop/ui`)**:
  - Added `/favicon.svg`, Vite `manualChunks` (`0` chunk-size warnings), zero React `act(...)` warnings (`9/9`), and Playwright checks across `1440px`/`1366px`/`1024px` + `reduced-motion` (`Console errors: 0`).

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v2.4.0-windows-x64-setup.exe` (`4,695,622` bytes / `4.48 MiB`) — Windows NSIS installer (unsigned; SHA-256 `0f691a3442813a9ef9958385c0e3ea761aa91b74a970fecb9ceba36ae9599261`; verified installed outside repo with Start Menu icon & SQLite WAL persistence).
- `MarketPlus-v2.4.0-android-arm64.apk` (`36,386,130` bytes / `34.70 MiB`, `versionCode 240`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `25527104e2791ffe5a80a697da40f81c97646d23dfcdc843ee2ac1ba7bb9e309`; verified on Samsung Galaxy S20 Ultra `RRCN3008VYE`).
- `sbom.spdx.json` (`211,041` bytes, `984` SPDX packages including Cargo, npm, and Gradle release dependencies; SHA-256 `953da009399dac42563f6306e72d357d8f21ce7778d1f6b626c9ef074320729b`).
- `SHA256SUMS.txt` (`289` bytes; SHA-256 `d2b38e7e9aefab2e738ac53d6a47c290f7bada6b30421271f5439d3f722a60c2`).

## Honest Known Limitations & Status Disclosures (`v2.4.0`)
- **Analysis Only**: Zero real-money or paper brokerage order execution (`labs.paperTrading` stays permanently OFF).
- **BLOCKED Paid Feeds**: Live IDX Broker Summary API ([ADR-007](docs/adr/ADR-007-idx-broker-summary-source.md); authorized CSV/JSON import supported) and commercial Forex Economic Calendar remain **BLOCKED** pending user-supplied licensed keys. Yahoo RSS returns `0` headlines for unindexed `.JK` tickers (`BBCA.JK`) and abstains honestly.
- **Windows Signing**: Windows Authenticode commercial certificate is absent on the build host (`MarketPlus-v2.4.0-windows-x64-setup.exe` is unsigned; Android APK is v2-signed).
