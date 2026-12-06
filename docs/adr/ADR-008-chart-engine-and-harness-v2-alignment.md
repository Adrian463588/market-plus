# ADR-008: Chart Engine Architecture & Harness v2 Feature Flags

- **Status:** Accepted  
- **Date:** 2026-12-06  
- **Context:**  
  `marketplus-harness-v2` (`docs/ARCHITECTURE-DELTA.md` §4 & §7, `docs/CHART-SPEC.md` §1) suggests evaluating a single shared KLineChart `chart-web/` TypeScript bundle hosted in both Desktop Tauri WebView and an Android WebView, and placing legacy features (`labs.paperTrading`, `labs.backtest`, `labs.sentiment`) behind explicit feature flags while never dropping backward compatibility or breaking existing tests.  
  Currently on `main@cf230c1`, Market Plus already ships a fully tested, production-verified **Desktop TradingView Lightweight Charts v5 + React SVG `ChartDrawingOverlay.tsx`** stack AND a zero-WebView, hardware-accelerated **Android Jetpack Compose `InteractiveChartCanvas.kt`** sharing the exact same deterministic Rust core (`crates/indicators`, `crates/patterns`, `crates/strategy`, `crates/storage` SQLite `drawings` table via Tauri IPC and UniFFI).

- **Decision:**  
  1. **Keep Dual Native Renderers Over Single Core Contract:** Rather than discarding working Lightweight Charts v5 (Desktop) and native Jetpack Compose Canvas (Android) implementations to build a greenfield `chart-web/` KLineChart wrapper, retain both renderers and enforce identical core parity over the shared Rust domain contract:
     - All indicators (`MA20/MA30/MA45`, `EMA`, `Bollinger`, `RSI`, `MACD`, `Stochastic`, `Volume`, `Fib`, `Wolfe`) computed solely in `crates/indicators` and `crates/patterns`.
     - Drawings persisted in world coordinates `(timestamp_ms, price)` keyed by canonical `InstrumentId` without interval lock (`listDrawings(instrumentKey, None)`), so drawings survive timeframe switches (`1h` ↔ `4h` ↔ `1d`) and application restarts across both platforms.
  2. **Feature Flag Governance (`ARCHITECTURE-DELTA.md` §7):**
     - `labs.paperTrading`: defaults **OFF** (`false`), code/tables/kill-switch guards remain compiled behind storage/risk crates (`Recommendation Journal` is the active surface).
     - `labs.backtest` (`Historical Test`) & `labs.sentiment` (`Fear & Greed`): defaults **ON** because both run over real stored bars / live public feeds (`Alternative.me`), tucked under Desktop's collapsible **Labs / More** navigation group and controllable via Settings toggles.
  3. **Honest Sourcing (`S6`):** Paid commercial BEI IDX Broker Summary APIs and commercial Forex Economic Calendar feeds remain `BLOCKED` without user-supplied licensed keys or authorized CSV imports (`ADR-007`).

- **Consequences:**  
  - Zero rewrite risk to passing Rust/Desktop/Android tests and native device smoothness.  
  - Indicator/signal numbers displayed on charts and in Research/Inspector stay 100% deterministic and byte-identical from Rust core.
