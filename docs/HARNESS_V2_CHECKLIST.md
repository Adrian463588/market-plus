# Market Plus — Harness v2 Alignment Checklist (`v2.2.0`)

Tracks alignment against `marketplus-harness-v2` (`S1..S7`, `D-01..U-08`, `AC-01..AC-14`).

## Audit Items (`00-AUDIT.md`)

| ID | Description | Status | Implementation / Verification |
|---|---|---|---|
| **D-01..D-08** | Live APIs (`data-api.binance.vision`, `query1.finance.yahoo.com`, `.JK` IDX, `^JKSE`, `=X` FX), `Interval::M30`, `fetch_live_quote`, dynamic search, zero mocks | Verified | `scripts/no-mock-guard.sh` (`PASS`), `crates/market-data`, `LIVE_REALITY_GATE=1` (`20/20`, `0` failures) |
| **D-04 / U-05** | Batch quotes per row in Watchlist / Markets | Verified | `fetch_batch_quotes` (`crates/application`, `src-tauri`, `ffi`) + Desktop `batchQuotes` + Android `quoteByKey` |
| **D-02** | Delete hardcoded 7-chip Research symbol picker on Android | Verified | Removed `chipGroups` from `MarketPlusMobileApp.kt`; replaced with global `SymbolSearchSheet` + topbar switcher |
| **C-01..C-07** | Chart-First terminal, candles/OHLC/HA/Line, 10 interactive drawings, `MA20/30/45` + `Stoch(14,3)` + `macd_line`, `T/H/F/R` shortcuts, cross-TF drawings (`AC-08`), plan overlay | Verified | `ChartWorkspace.tsx`, `ChartDrawingOverlay.tsx`, `InteractiveChartCanvas.kt`, `crates/indicators` (`macd_line`, `stoch_k`, `stoch_d`) |
| **A-01..A-07** | `Score ±X/100`, `TP1 >= 1.0R` Hold/Watch downgrade, `is_watch_only`, tick-rounded prices (`round_for_instrument`), Wyckoff vs CVD divergence explanation, causal 15-bar pattern exclusivity, `ANALYSIS-SPEC §6` section order | Verified | `crates/strategy`, `crates/flow`, `crates/patterns`, `crates/indicators`, `App.tsx`, `MarketPlusMobileApp.kt` |
| **U-01..U-08** | Single `DataStateChip`, compact header/actions, Android TopBar symbol switcher, collapsible `More / Labs` + `labs.paperTrading: OFF`, WCAG & responsive overflow checks | Verified | `docs/design-review.md`, `App.test.tsx` (`4/4`), `desktop-ui.mjs` (`1440px`/`1024px`), `:androidApp:lintDebug` |

## Sprints & Acceptance Criteria

- **S1 — Audit & Guardrails**: [x] Complete (`docs/audit-results.md`, `ADR-008`, `scripts/no-mock-guard.sh`, CI jobs).
- **S2 — Core Market Data & Navigation**: [x] Complete (`fetch_batch_quotes`, global search, `More / Labs`, `SymbolSearchSheet`).
- **S3 — Analysis Consistency**: [x] Complete (`StrategySpec::default()` `MA20/30/45`, `round_for_instrument`, `TP1 < 1.0R` downgrade + `is_watch_only`, causal pattern exclusivity, `macd_line`/`stoch_k`/`stoch_d`).
- **S4 — Desktop Charting & UI Polish**: [x] Complete (`ChartWorkspace.tsx`, `App.tsx`, `App.test.tsx`, `desktop-ui.mjs`).
- **S5 — Android Charting & UI Polish**: [x] Complete (`MarketPlusState.kt`, `StateTests.kt`, `InteractiveChartCanvas.kt`, `MainActivity.kt`, `MarketPlusMobileApp.kt`).
- **S6 — End-to-End Verification & Device Proof**: [x] Live Reality Gate (`20/20`), Desktop E2E, Windows native & physical Android checks.
- **S7 — Release `v2.2.0`**: [x] Complete (NSIS + signed arm64 APK + SPDX SBOM + `SHA256SUMS.txt` + GitHub Release `v2.2.0`).

## Blocked Paid Feeds (Honest Disclosure)
- Live commercial IDX Broker Summary API (`ADR-007`) and paid FX Economic Calendar remain **BLOCKED** pending user-supplied credentials (`csv` / `json` authorized import remains active).
