# Market Plus — Phase 0 Baseline State Inventory (`main@3f777f2` / `v2.3.0`)

Captured at sprint start (`2026-12-06`) from clean `main` (`3f777f2`) after PR #6 and GitHub Release `v2.3.0`.
Primary Android target device: **Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, Android API 33)**.

## 1. Acceptance & Feature Classification

| ID | Scope | Baseline Status | Evidence / File Locations | Remaining Work (Sprint 12) |
|---|---|---|---|---|
| **T01 / NR-01** | Windows install, outside-repo launch & SQLite restart | **Completed** | `apps/desktop/src-tauri/src/lib.rs` (`async fn start_crypto_stream`), `crates/application/src/lib.rs` (`Handle::try_current()`), `dist/release/MarketPlus-v2.3.0-windows-x64-setup.exe` | Bump to `v2.4.0`, rebuild & re-verify outside `$env:TEMP` |
| **T02 / NR-02** | Signed Android APK lifecycle & S20 Ultra orientation/death | **Partial** | `MainActivity.kt` (`rememberSaveable` on tab/key/locale/dark), `MarketPlus-v2.3.0-android-arm64.apk` on `RRCN3008VYE` (`COLD 493ms`, `ADB_FATAL_COUNT=0`) | Auto-compact Chart landscape layout + portrait/landscape/process-death harness on `RRCN3008VYE` |
| **T03 / NR-03** | Original cross-platform icon | **Partial** | `design/figcraft/app-icon.figcraft`, `design/exports/app-icon.png`, Windows `.ico`, Android adaptive/round/monochrome | Add web `apps/desktop/ui/public/favicon.svg` (`desktop-ui.mjs` logged 1 console 404 for `/favicon.ico`) + S20 Ultra recents screenshot |
| **T04 / MD-01/03** | Provider catalog & monotonic symbol switching | **Completed** | `crates/market-data/src/lib.rs`, `crates/application/src/lib.rs`, `SymbolSearchSheet`, `activeReqSeqRef`, `symbolLoadJob` | Regression preserved |
| **T05 / MD-02** | Live Binance WebSocket kline stream, backoff, gap backfill | **Completed** | `crates/market-data/src/lib.rs` (`parse_stream_kline`, `stream_klines_to_channel`, `stream_klines_with_backoff`), `ChartWorkspace.tsx` (`Live stream`) | Regression preserved |
| **T06 / CH-01/02** | Interactive charting & multi-tool persistent drawings | **Partial** | Desktop `ChartWorkspace.tsx` (10 tools, `Hide`/`Lock`/Undo/Redo); Android `InteractiveChartCanvas.kt` + `MarketPlusMobileApp.kt` (`Lock`/`Unlock`/`Delete`/`Undo`/`Redo`, missing `Hide`/`Show` toggle & Saved Drawings sheet) | Add Android drawing `Hide`/`Show` toggle + Saved Drawings manager sheet (`RRCN3008VYE` persistence + no-bleed check) |
| **T07 / EQ-01..03** | IDX fundamentals, screener, broker flow CSV/licensed API | **Partial / BLOCKED** | Desktop `Screener` (`screenInstruments`), `crates/fundamentals`, `crates/flow`, `IdxAdapter` CSV import; commercial IDX Broker API `BLOCKED` (`ADR-007`) | Add `Markets` sort chips (`Default`, `% Move`, `Price`) on Android; commercial IDX API remains `BLOCKED` |
| **T08 / CR-01/02** | Crypto spot depth & trade-derived CVD | **Partial** | `crates/flow`, `crates/market-data` (`aggTrades`, `depth`, Gate fallback) | Add independent `live_crypto_cvd_and_depth_reconcile_against_raw_venue_payload` proof |
| **T09 / AN-01/02** | Technical indicators, causal patterns, research plan | **Completed** | `crates/indicators`, `crates/patterns`, `crates/strategy` | Regression preserved |
| **T10 / AI-01..03** | RSS news provenance, Rust ML baseline, offline AI | **Completed** | `StoredNewsSentiment`, FTS5 evidence, `ModelCard`, `OllamaClient` honest abstention | Regression preserved |
| **T11 / FX-01** | FX M5 & daily reference (`USDJPY`, `AUDJPY`, `EURUSD`) | **Partial / BLOCKED** | Yahoo M5 + Frankfurter ECB verified; paid FX Calendar & OANDA live spread `BLOCKED` on credentials | Commercial feeds remain `BLOCKED` |
| **T12 / UX-01/02** | Responsive desktop/mobile UI, large text, TalkBack, 48dp | **Partial** | `desktop-ui.mjs` (`1440px`/`1024px`), `android-large-text.py` (refused physical devices), Android star buttons missing `contentDescription`, some `36dp`/`40dp` chips | Fix `48dp` chips, TalkBack `contentDescription`/`heading()`, Desktop `1366x768` + `reduced-motion` + `0` act/chunk/console errors, run large-text on S20 Ultra |
| **T13 / OP** | Offline, invalid HTTP 401 key, rate limit recovery, SQLite preservation | **Partial** | Existing migration/journal tests | Add HTTP `401` + closed-port offline + rate-budget recovery integration tests + S20 Ultra offline/recovery test |
| **T14 / OP-01** | Signed release builds, SBOM, checksums, CI | **Completed (`v2.3.0`)** | GitHub Release `v2.3.0` (`4` assets, `984` SPDX packages); Windows Authenticode cert absent locally | Re-issue signed `v2.4.0` release after all Sprint 12 gates pass |

## 2. Untouched Baseline Test Results (`main@3f777f2`)

- **Desktop Vitest (`apps/desktop/ui`: `npm run test`)**: `1` file, `9/9` tests passed (`2.69s` test run, `7.09s` total), with React `An update to ... inside a test was not wrapped in act(...)` stderr warnings.
- **Desktop Playwright (`node tests/e2e/desktop-ui.mjs`)**: `PASSED` at `1440x900` & `1024x768` (`Console errors: 1` due to missing `/favicon.ico` 404).
- **Desktop Vite build**: `535.88 kB` single chunk warning (`> 500 kB`).
- **Android scripts**: `tests/e2e/android-large-text.py` blocked physical device serials (`if not args.serial.startswith("emulator-"): parser.error(...)`).

## 3. Preserved Behaviors Inventory (Must Not Break)

- Rust workspace compilation (`14` crates), `no-mock-guard.sh` enforcement, read-only API key rejection (`trade`/`withdraw`/`order`/`execute`), analysis-only architecture (zero brokerage execution UI/FFI).
- SQLite `v1->v4` schema, `recommendation_log` immutability triggers, cross-timeframe drawing anchors, and symbol-isolated UI state (`selectedKey` / `activeReqSeqRef` / `symbolLoadJob`).
- Tauri `async fn start_crypto_stream` + `Handle::try_current()` guard and `uniffi.toml` Android bindings (`arm64-v8a`, `x86_64`) matching release signing cert `e30a28bda8a6b1eea850b3287c5ba7be4f8f5a75e096c8b0f84e719379aca75d`.
