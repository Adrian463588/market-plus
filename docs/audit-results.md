# Phase 0 Audit Results — Harness v2 Verification Against `main@cf230c1` (`v2.1.0-rc.1`)

**Audit Date:** 2026-12-06  
**Codebase Audited:** `Market Plus` on `main@cf230c1` (`v2.1.0-rc.1`).

---

## 1. Live Endpoint Probe (`scripts/verify-endpoints.sh` Equivalent)

Executed from workspace host against live upstream APIs (`User-Agent: MarketPlus-endpoint-probe/1.0`, timeout 15s):

| Endpoint Group | Checks | Result | Notes |
|---|---|---|---|
| **Binance Vision Spot** (`data-api.binance.vision`) | `BTCUSDT`, `XRPUSDT`, `SOLUSDT`, `TRXUSDT`, `DOGEUSDT`, `BNBUSDT`, `LTCUSDT` (`1h`, 50 rows each) + `BTCUSDT` (`1M`, 24 rows) | `PASS 8 / 8` (`HTTP 200`) | Primary keyless spot OHLCV & `exchangeInfo` active; Gate.io Spot configured as fallback. |
| **Yahoo Finance IDX** (`query1.finance.yahoo.com`) | `BBCA.JK`, `BMRI.JK`, `BBRI.JK`, `TLKM.JK` (`1d/1mo`, 23 rows each), `BBCA.JK` (`1mo/5y` 61 rows, `5m/5d` 435 rows) | `PASS 6 / 6` (`HTTP 200`) | Delayed/EOD IDX equity history & intraday bars active without key. |
| **Yahoo Finance FX** (`query1.finance.yahoo.com`) | `AUDJPY=X`, `USDJPY=X`, `EURUSD=X` (480 rows `15m/5d` each), `USDIDR=X` (466 rows `15m/5d`) | `PASS 4 / 4` (`HTTP 200`) | Intraday & weekly reference active (`VolumeKind::Unavailable`, spread N/A on public M5). |
| **Total Live Probe** | `18` checks | **`PASS=18 FAIL=0`** | `Twelve Data` FX optional behind user-entered keystore credential. Live IDX Broker Summary & FX Economic Calendar remain **BLOCKED** (`ADR-007`). |

---

## 2. Runtime Mock / Fixture Scan

Checked `crates/`, `apps/desktop/src-tauri/src`, `apps/desktop/ui/src`, `apps/mobile/shared/src/commonMain`, `apps/mobile/androidApp/src/main` excluding test directories:
- **Hits:** `0` (`recorded_|/fixtures/|sampleBars|mockPrices|FakeProvider|demoSymbols|dummyData|DummyData|MOCK_DATA`).
- Guard script wired into `.github/workflows/ci.yml` via `scripts/no-mock-guard.sh`.

---

## 3. Verification of `00-AUDIT.md` Findings

### A. Data and Symbols
- **D-01 (`P0`, fixed selector of 6 symbols):** **already-fixed in `v2.1.0-rc.1`** (`crates/application/src/lib.rs` `search_instruments`, `BinanceProvider::fetch_spot_catalog`, `YahooPublicProvider::search_symbols`, `App.tsx`, `MarketPlusMobileApp.kt`). Expanded default seed list includes `BBCA`, `BMRI`, `BBRI`, `BBNI`, `TLKM`, `IHSG`, `XRPUSDT`, `SOLUSDT`, `TRXUSDT`, `DOGEUSDT`, `BTCUSDT`, `ETHUSDT`, `LTCUSDT`, `BNBUSDT`, `AUDJPY`, `USDJPY`, `EURUSD`, `GBPUSD`, `AUDUSD`, `USDIDR`.
- **D-02 (`P0`, 4 hardcoded Research chips):** **partially-fixed / confirmed on Android Research tab** (`MarketPlusMobileApp.kt` still keeps 7 quick-pick chips under `MobileNavTab.Research`). **Fixing in Step 3**: replace hardcoded Research chips with global `SymbolSearchSheet` + single authoritative `selectedKey`.
- **D-03 (`P0`, Chart tab stuck on `BTCUSDT`):** **already-fixed in `v2.1.0-rc.1`** (`selectedKey` shared across tabs with `activeReqSeqRef` on Desktop and `AtomicLong` + immediate buffer clearing on Android).
- **D-04 (`P0`, Markets rows lack price, change %, freshness):** **confirmed** (`MarketPlusMobileApp.kt` shows quote only when individually loaded; `App.tsx` Watchlist sidebar omits price & change %). **Fixing in Steps 1–3**: add `fetch_batch_quotes` engine/IPC/FFI method and render price + ▲/▼% + state dot on rows.
- **D-05 (`P0`, Desktop IDX requires manual CSV):** **already-fixed in `v2.1.0-rc.1`** (`MarketPlusEngine::refresh_bars_range` and `analyze_equity_live` fetch `.JK` & `^JKSE` live via `YahooPublicProvider`; CSV import retained strictly as optional extra).
- **D-06 (`P1`, unclear source/live vs fixture):** **already-fixed in `v2.1.0-rc.1`** (`Quote` carries `provider_id`, `market_state`, `as_of_ts`; bars carry `provider_id`).
- **D-07 (`P1`, generalized adapters):** **already-fixed in `v2.1.0-rc.1`** (generalized `BinanceProvider`, `GateSpotProvider`, `YahooPublicProvider`, `TwelveDataFxProvider`).
- **D-08 (`P1`, Paper Mode badge everywhere):** **already-fixed in `v2.0.0-rc.1` / refined in Step 2** (Paper Trading retired into `Recommendation Journal`; header shows `Analysis Only` + compact `DataStateChip`; `labs.paperTrading` remains `false`).

### B. Chart
- **C-01 (`P0`, no drawing tools):** **already-fixed in `v2.1.0-rc.1` + gap found (`AC-08`):** All 10 tools work in `ChartDrawingOverlay.tsx` and `InteractiveChartCanvas.kt`, **however** both Desktop (`ChartWorkspace.tsx` line 161) and Android (`MainActivity.kt` line 444) currently pass `interval` into `listDrawings`, filtering out drawings when switching from `1h` to `4h`. **Fixing in Steps 2–3**: query `listDrawings(instrumentKey, null)` so drawings persist per instrument across all timeframes.
- **C-02 (`P0`, no axes/crosshair/timeframes):** **already-fixed in `v2.1.0-rc.1`** (`InteractiveChartCanvas.kt` renders right price axis, latest-price pill, bottom time axis, tap crosshair HUD, `1m..1M` timeframes).
- **C-03 (`P1`, BTCUSDT-only Chart):** **already-fixed in `v2.1.0-rc.1`**.
- **C-04 (`P1`, MA7/30/50 vs MA20/30/45 mismatch):** **confirmed** (`ChartWorkspace.tsx` defaults `showSma7/30/50 = true`, `showSma20 = false`; `MarketPlusMobileApp.kt` & `InteractiveChartCanvas.kt` draw `ma7/ma30/ma50` while `StrategySpec::default()` evaluates `fast_ma=20, mid_ma=30, slow_ma=45`). **Fixing in Steps 1–3**: align chart default MAs to **MA20 / MA30 / MA45** + expose `macd_line` & `stoch_k`/`stoch_d`.
- **C-05 (`P1`, mutually exclusive patterns in same window):** **confirmed** (`crates/patterns/src/lib.rs` emitted both `Ascending Triangle` & `Descending Triangle` in one window). **Fixing in Step 1**: resolve opposing structural bias conflicts within a rolling window, keeping at most one per direction.
- **C-06 (`P1`, indicator toggles / RSI / MACD / Stoch):** **confirmed (Stochastic missing in chart UI & `macd_line` key mismatch in `ChartWorkspace.tsx`)**. **Fixing in Steps 1–2**.
- **C-07 (`P1`, historical ranges & monthly view):** **already-fixed in `v2.1.0-rc.1`** (`1M` interval + `1D..All` independent range buttons + Yahoo intraday clamping).

### C. Analysis Text and Numbers (`A-01..A-07` — Confirmed & Fixing in Step 1)
- **A-01 (`P0`):** **confirmed** — `StrategySpec::default().name` (`"MA20/30/45 Alignment + RSI Filter"`) alongside negative score or contradictory component phrasing needs explicit strength + non-contradictory templated text.
- **A-02 (`P1`):** **confirmed** — `compute_equity_trade_setup` in `crates/strategy/src/lib.rs` did not downgrade setups when `rr1 < 1.0`.
- **A-03 (`P1`):** **confirmed** — `evaluate_signal` used `.round_dp(4)` unconditionally (producing 4 decimals on BTC). Fixing via `round_for_instrument`.
- **A-04 (`P1`):** **confirmed** — `"Buy (36%)"` lacked `"Score X/100 · Strength"` definition.
- **A-05 (`P2`):** **confirmed** — combination rule (`60% Tech + 40% Fund`) not shown in rationale.
- **A-06 (`P1`):** **confirmed** — `compute_equity_trade_setup` (`Hold`) & `analyze_crypto_microstructure` (`Neutral`) still populated directional entry/SL/TP instead of flagging `is_watch_only`.
- **A-07 (`P2`):** **confirmed** — `crates/flow/src/lib.rs` emitted `Wyckoff Accumulation` alongside `Sell Aggressor Dominance` without a one-line divergence note.

### D. Design (`U-01..U-08`)
- **U-01 (`P1`):** **confirmed** — large cached/offline banners still sit above charts/markets. Replacing with single compact `DataStateChip`.
- **U-02 (`P1`):** **confirmed** — Android `Markets` shows full-width primary pill button `"Refresh Prices"`. Reducing button hierarchy to compact action strip.
- **U-03 (`P1`):** **confirmed** — Android header symbol label is static, not tappable for global search.
- **U-04 (`P1`):** **partially-fixed** in `v2.1.0-rc.1` (Research sections tightened in Step 3).
- **U-05 (`P2`):** **confirmed** — Watchlist / Markets rows lack batch price + change %.
- **U-06 (`P2`):** **confirmed** — Desktop inspector does not strictly follow `Verdict → Plan → Why → Evidence → Context → Warnings` order.
- **U-07 (`P2`):** **confirmed** — Desktop nav lists all 11 tabs at equal weight (`Journal`, `Historical Test`, `Sentiment`, `Assistant` should move under collapsible `More / Labs`).
- **U-08 (`P2`):** **already-fixed in `v2.0.0-rc.1`** (`Paper Portfolio` tab retired).
