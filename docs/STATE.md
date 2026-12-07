# Market Plus — Phase 0 to Phase 5 state inventory (`v2.5.0` verified)

Updated after Sprint 13 verification (`2026-12-07`).
Primary Android target device: **Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, Android API 33)**.

## 1. Acceptance and feature classification

| ID | Scope | Sprint 13 (`v2.5.0`) status | Evidence / file locations | Remaining work / honest disclosure |
|---|---|---|---|---|
| **T01 / NR-01** | Windows install, outside-repo launch & SQLite restart | **Completed** | `MarketPlus-v2.5.0-windows-x64-setup.exe` (`4,706,784` B, `VERSION=2.5.0`), silent `/S` `INSTALL_EXIT=0`, `$env:LOCALAPPDATA\Programs\Market Plus\market-plus-desktop.exe` dual launch (`EXITED=False`, `RESPONDING=True`), Start Menu `.lnk` `ICON=,0`, `1456x939` `PrintWindow` (`dist/sprint-13/evidence/windows-installed-v250.png`), SQLite DB + WAL preserved (`1,122,304` + `4,140,632` B) | Unsigned (commercial Authenticode cert absent on host) |
| **T02 / NR-02** | Signed Android APK lifecycle & S20 Ultra orientation/death | **Completed** | `MarketPlus-v2.5.0-android-arm64.apk` (`36,580,694` B, `versionCode 250`), same-signature upgrade on `RRCN3008VYE` (`COLD 214ms`), landscape chart (`[116, 295, 2200, 890]`), `force-stop` persistence & `ADB_FATAL_COUNT=0` | None |
| **T03 / NR-03** | Original cross-platform icon | **Completed** | `apps/desktop/ui/public/favicon.svg`, Windows Start Menu `.lnk`, S20 Ultra Recents screenshot (`android-s20u-recents.png`) | None |
| **T04 / MD-01/03** | Provider catalog & monotonic symbol switching | **Completed** | `crates/market-data/{crypto,fx,idx,yahoo,indodax,events,secrets}.rs`, `crates/application`, `SymbolSearchSheet.kt`, `activeReqSeqRef`, `symbolLoadJob` | None |
| **T05 / MD-02** | Live Binance WebSocket kline stream, backoff, gap backfill | **Completed** | `live_binance_ws_receives_real_kline_tick` (`4.35s`), Desktop `Live stream` badge | None |
| **T06 / CH-01/02** | Interactive charting & multi-tool persistent drawings | **Completed** | `DrawToolsSheet.kt` (`skipPartiallyExpanded = true`, `Saved Drawings`, `Hide`/`Show`, `Lock`/`Unlock`, `Undo`/`Redo`, `Delete`), verified on `RRCN3008VYE` (`3 -> 4 -> 4` across restart, `0` bleed on `BBCA`) | None |
| **T07 / EQ-01..03** | IDX fundamentals, screener, broker flow CSV/licensed API | **Partial / BLOCKED** | Desktop `ScreenerPanel.tsx`, Android `Markets` Sort, `IdxAdapter` CSV import | Commercial IDX Broker API `BLOCKED` (`ADR-007`) |
| **T08 / CR-01/02** | Crypto spot depth & trade-derived CVD reconciliation | **Completed** | `crates/application/tests/reconciliation_and_recovery.rs` (`cvd_abs_diff = 0.0`, `imbalance_abs_diff = 0.0`, `300` trades, `50` depth rows, seq `104747550176` -> `dist/sprint-13/evidence/t08_crypto_flow_reconciliation.json`) | None |
| **T09 / AN-01/02** | Technical indicators, causal patterns, research plan | **Completed** | `crates/indicators`, `crates/patterns`, `crates/strategy`, `ConceptHelpButton.tsx`, `ConceptHelpSheet.kt`, `docs/CONCEPTS_AND_FORMULAS.md` | None |
| **T10 / AI-01..03** | RSS news provenance, Rust ML baseline, offline AI | **Completed** | `StoredNewsSentiment`, FTS5 evidence, `ModelCard`, `OllamaClient` honest abstention | None |
| **T11 / FX-01** | FX M5 & daily reference (`USDJPY`, `AUDJPY`, `EURUSD`) | **Partial / BLOCKED** | Yahoo M5 + Frankfurter ECB verified | Commercial FX Economic Calendar & live spread feeds `BLOCKED` on credentials |
| **T12 / UX-01/02** | Responsive desktop/mobile UI, large text, TalkBack, 48dp | **Completed** | Desktop (`1440px`, `1366px`, `1024px`, `reduced-motion: reduce`, `Console errors: 0`), Vitest `10/10` (`5.1.2`, `0` audit vulnerabilities), Vite (`0` chunk warnings), S20 Ultra `1.0x`/`1.3x`/`2.0x` large-text `PASS` + `ConceptHelpSheet` live `PASS` + TalkBack semantics + `>= 48.dp` bounds + Dark/Light toggle | None |
| **T13 / OP** | Offline, invalid HTTP 401 key, rate limit recovery, SQLite preservation | **Completed** | `reconciliation_and_recovery.rs` + S20 Ultra `RRCN3008VYE` Wi-Fi disable/refresh/enable recovery (`PASS`, `ADB_FATAL_COUNT=0`) | Extended >4h overnight soak outside sprint scope |
| **T14 / OP-01** | Signed release builds, SBOM, checksums, CI, docs | **Completed (`v2.5.0`)** | `v2.5.0` (`4` release assets, `966` SPDX packages, secret scan `0`, `no-mock-guard: PASS`, `npm audit` = `0`, Humanizer v4.0.0 docs) | Windows Authenticode cert absent locally |

## 2. Preserved baseline behaviors (regression verified)

- Rust workspace compilation (`14` crates), `no-mock-guard.sh` enforcement, read-only API key rejection (`trade`/`withdraw`/`transfer`/`order`/`execute`), zero brokerage execution UI/FFI.
- SQLite `v1->v4` schema, `recommendation_log` immutability triggers, cross-timeframe drawing anchors, and symbol-isolated UI state (`selectedKey` / `activeReqSeqRef` / `symbolLoadJob`).
- Tauri `async fn start_crypto_stream` + `Handle::try_current()` guard and `uniffi.toml` Android bindings (`arm64-v8a`, `x86_64`) matching release signing cert `e30a28bda8a6b1eea850b3287c5ba7be4f8f5a75e096c8b0f84e719379aca75d`.
