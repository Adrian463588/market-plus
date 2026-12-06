# Market Plus — Phase 0 -> Phase 5 State Inventory (`v2.4.0` Verified)

Updated after Sprint 12 verification (`2026-12-06`).
Primary Android target device: **Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, Android API 33)**.

## 1. Acceptance & Feature Classification

| ID | Scope | Sprint 12 Status | Evidence / File Locations | Remaining Work / Honest Disclosure |
|---|---|---|---|---|
| **T01 / NR-01** | Windows install, outside-repo launch & SQLite restart | **Completed** | `MarketPlus-v2.4.0-windows-x64-setup.exe` (`4,695,622` B, `VERSION=2.4.0`), `$env:TEMP` dual launch (`EXITED=False`, `RESPONDING=True`), Start Menu `.lnk` icon verified, SQLite + WAL (`4,096` + `3,534,992` B) preserved | Unsigned (commercial Authenticode cert absent on host) |
| **T02 / NR-02** | Signed Android APK lifecycle & S20 Ultra orientation/death | **Completed** | `MarketPlus-v2.4.0-android-arm64.apk` (`36,386,130` B, `versionCode 240`), same-signature upgrade on `RRCN3008VYE` (`COLD 291ms`), auto-compact landscape chart (`[116, 295, 2200, 890]`), `force-stop` persistence & `ADB_FATAL_COUNT=0` | None |
| **T03 / NR-03** | Original cross-platform icon | **Completed** | `apps/desktop/ui/public/favicon.svg`, Windows Start Menu `.lnk`, S20 Ultra Recents screenshot (`android-s20u-recents.png`) | None |
| **T04 / MD-01/03** | Provider catalog & monotonic symbol switching | **Completed** | `crates/market-data`, `crates/application`, `SymbolSearchSheet` (`IDX` filter -> `BBCA` verified on `RRCN3008VYE`), `activeReqSeqRef`, `symbolLoadJob` | None |
| **T05 / MD-02** | Live Binance WebSocket kline stream, backoff, gap backfill | **Completed** | `live_binance_ws_receives_real_kline_tick` (`3.16s`), Desktop `Live stream` badge | None |
| **T06 / CH-01/02** | Interactive charting & multi-tool persistent drawings | **Completed** | `MarketPlusMobileApp.kt` (`Draw` sheet `skipPartiallyExpanded`, `Saved Drawings`, `Hide`/`Show`, `Lock`/`Unlock`, `Undo`/`Redo`, `Delete`), verified on `RRCN3008VYE` (`2 -> 3 -> 3` across restart, `0` bleed on `BBCA`) | None |
| **T07 / EQ-01..03** | IDX fundamentals, screener, broker flow CSV/licensed API | **Partial / BLOCKED** | Desktop `Screener`, Android `Markets` Sort (`Default`, `% Move`, `Price`), `IdxAdapter` CSV import | Commercial IDX Broker API `BLOCKED` (`ADR-007`) |
| **T08 / CR-01/02** | Crypto spot depth & trade-derived CVD reconciliation | **Completed** | `crates/application/tests/reconciliation_and_recovery.rs` (`cvd_abs_diff = 0.0`, `imbalance_abs_diff = 0.0`, `300` trades, `50` depth rows -> `dist/sprint-12/evidence/t08_crypto_flow_reconciliation.json`) | None |
| **T09 / AN-01/02** | Technical indicators, causal patterns, research plan | **Completed** | `crates/indicators`, `crates/patterns`, `crates/strategy` | None |
| **T10 / AI-01..03** | RSS news provenance, Rust ML baseline, offline AI | **Completed** | `StoredNewsSentiment`, FTS5 evidence, `ModelCard`, `OllamaClient` honest abstention | None |
| **T11 / FX-01** | FX M5 & daily reference (`USDJPY`, `AUDJPY`, `EURUSD`) | **Partial / BLOCKED** | Yahoo M5 + Frankfurter ECB verified | Commercial FX Economic Calendar & live spread feeds `BLOCKED` on credentials |
| **T12 / UX-01/02** | Responsive desktop/mobile UI, large text, TalkBack, 48dp | **Completed** | Desktop (`1440px`, `1366px`, `1024px`, `reduced-motion: reduce`, `Console errors: 0`), Vitest `9/9` (`0` `act` warnings), Vite (`0` chunk warnings), S20 Ultra `1.0x`/`1.3x`/`2.0x` large-text `PASS` + TalkBack `contentDescription`/`heading()` + `>= 48.dp` bounds + Dark/Light toggle | None |
| **T13 / OP** | Offline, invalid HTTP 401 key, rate limit recovery, SQLite preservation | **Completed** | `reconciliation_and_recovery.rs` (HTTP `401`, closed-port offline, `ProviderRateBudget` recovery) + S20 Ultra `RRCN3008VYE` Wi-Fi disable/refresh/enable recovery (`PASS`, `ADB_FATAL_COUNT=0`) | Extended >4h overnight continuous soak outside short sprint scope |
| **T14 / OP-01** | Signed release builds, SBOM, checksums, CI | **Completed (`v2.4.0`)** | GitHub Release `v2.4.0` (`4` assets, `984` SPDX packages, secret scan `0`, `no-mock-guard: PASS`) | Windows Authenticode cert absent locally |

## 2. Untouched Baseline Test Results (`main@3f777f2`)

- **Desktop Vitest (`apps/desktop/ui`: `npm run test`)**: `1` file, `9/9` tests passed (`2.69s` test run, `7.09s` total), with React `An update to ... inside a test was not wrapped in act(...)` stderr warnings.
- **Desktop Playwright (`node tests/e2e/desktop-ui.mjs`)**: `PASSED` at `1440x900` & `1024x768` (`Console errors: 1` due to missing `/favicon.ico` 404).
- **Desktop Vite build**: `535.88 kB` single chunk warning (`> 500 kB`).
- **Android scripts**: `tests/e2e/android-large-text.py` blocked physical device serials (`if not args.serial.startswith("emulator-"): parser.error(...)`).

## 3. Preserved Behaviors Inventory (Must Not Break)

- Rust workspace compilation (`14` crates), `no-mock-guard.sh` enforcement, read-only API key rejection (`trade`/`withdraw`/`order`/`execute`), analysis-only architecture (zero brokerage execution UI/FFI).
- SQLite `v1->v4` schema, `recommendation_log` immutability triggers, cross-timeframe drawing anchors, and symbol-isolated UI state (`selectedKey` / `activeReqSeqRef` / `symbolLoadJob`).
- Tauri `async fn start_crypto_stream` + `Handle::try_current()` guard and `uniffi.toml` Android bindings (`arm64-v8a`, `x86_64`) matching release signing cert `e30a28bda8a6b1eea850b3287c5ba7be4f8f5a75e096c8b0f84e719379aca75d`.
