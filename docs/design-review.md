# Market Plus Design & UX Review (`v2.2.0`)

Audited against `marketplus-harness-v2/docs/DESIGN.md`, `CHART-SPEC.md`, `ANALYSIS-SPEC.md`, and the 13 baseline screenshots.

## Improvements Verified in `v2.2.0`

1. **U-01 — Single Compact Data-State Chip (`LIVE` / `DELAYED` / `CLOSED` / `CACHED` / `OFFLINE`)**:
   - Replaced redundant stacked status banners across Desktop (`App.tsx` `.mp-topbar`) and Android (`MarketPlusMobileApp.kt` TopBar) with one color-coded pill alongside the active symbol and analysis-only badge.
2. **U-02 & U-03 — Global Symbol Search Everywhere (Android TopBar & Desktop `Ctrl+K` / `/`)**:
   - Android top bar now exposes a tappable `<SYMBOL> ▾ · Switch` surface opening a modal `SymbolSearchSheet` with asset-class filters (`All`, `IDX`, `Crypto`, `FX`) and provider-backed search from any tab.
   - Deleted the hardcoded 7-chip Research symbol picker (`D-02`: `BBCA`, `TLKM`, `LTCUSDT`, `BNBUSDT`, `ETHUSDT`, `USDJPY`, `EURUSD`) on Android `Research`.
3. **U-04 — Consistent MA20 / MA30 / MA45 & Stochastic Overlays**:
   - Unified default moving-average overlays across `crates/strategy` (`StrategySpec::default()`), Desktop (`ChartWorkspace.tsx`), and Android (`InteractiveChartCanvas.kt`, `MainActivity.kt`) on **MA20 / MA30 / MA45** (`MA7`/`MA50` optional), plus added `Stoch(14,3)` (`stoch_k`, `stoch_d`) and fixed `macd_line` rendering.
4. **U-05 — Live Batch Row Quotes in Watchlist & Markets**:
   - Added bounded-concurrency `fetch_batch_quotes` across Rust core, Tauri IPC, and Android UniFFI (`fetchBatchQuotesJson`), populating row prices, `▲/▼ %` deltas, and state chips on Desktop Watchlist/Markets and Android Markets rows.
5. **U-06 — Navigation Focus & Feature Flags (`More / Labs`)**:
   - Grouped secondary analytical tools (`Journal`, `Historical Test`, `Sentiment`, `Assistant`) inside a collapsible `More / Labs` section on Desktop with explicit Settings toggles (`labs.backtest`, `labs.sentiment`) and disabled `labs.paperTrading: OFF`.
6. **U-07 — `ANALYSIS-SPEC §6` Ordering & Watch-Only Clarity**:
   - Both Desktop `Signal Inspector` and Android `Research` follow `1. Verdict -> 2. Plan / Watch Levels -> 3. Why -> 4. Evidence -> 5. Context -> 6. Warnings`. Neutral/Hold setups and `TP1 < 1.0R` downgraded setups label `Watch Levels` (`is_watch_only: true`) and never display conflicting `BUY` action cards alongside `Hold` verdicts.
7. **U-08 — Cross-Timeframe Drawing Persistence (`AC-08`)**:
   - Loaded drawings per canonical instrument (`listDrawings(key)` / `listDrawingsJson(key, null)`) across `1m..1M` so trendlines/channels/Fib levels drawn on `1h` remain visible on `4h` and across restarts, isolated strictly per symbol.
8. **Accessibility & Layout Hygiene**:
   - Android interactive controls meet `>= 48dp` minimum touch target size; Desktop passes Playwright responsive overflow checks (`0` horizontal overflow at `1440px` and `1024px`) and Light/Dark theme polarity checks.
