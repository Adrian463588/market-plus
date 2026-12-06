# Market Plus — Screen Specifications & State Matrix

## 1. Responsive Breakpoints & Structural Regions
- **Desktop Standard (1440×900, 1920×1080)**:
  - Top bar (52px): Market selector (`IDX` / `Crypto` / `FX`), Symbol Search (`/`), Timeframe pills (`1m`..`1M`), Freshness & Exchange Timezone badge, EN/ID toggle, Theme toggle.
  - Left Navigation & Watchlist (208px): Navigation (`Markets`, `Chart`, `Screener`, `Fundamentals`, `Flow`, `Crypto/FX`, `Sentiment`, `Strategy & Backtest`, `Paper Portfolio`, `AI Assistant`, `Settings`) + compact watchlist rows.
  - Center Workspace (flexible): Chart-first canvas or analytical workspace. Functional Bento Grid used selectively on Overview and Research summaries—never wrapping dense tables or the primary chart in decorative cards.
  - Right Evidence Inspector (320px): Active signal factor breakdown (`-100..+100`), invalidation price, citation IDs, local AI summary or abstention notice.
  - Bottom Resizable Drawer (200px default): Accessible OHLCV Data Table, Diagnostics/Event Log, Drawing Objects list.
- **Desktop Compact (1024×768)**:
  - Left navigation collapses to icon rail (64px) with expandable watchlist drawer; right inspector toggles into a slide-over drawer so the central chart retains >=600px width.
- **Android Mobile (360×800, 412×915)**:
  - Bottom Navigation (5 destinations, >=48dp touch targets): `Markets`, `Chart`, `Research`, `Portfolio`, `Settings`.
  - Chart uses full-screen viewport with floating timeframe pill, touch pinch/pan, long-press crosshair HUD, and ModalBottomSheet for Indicators, Drawings, and Accessible Data Table.

## 2. Screens Covered
1. **Onboarding & Provider Health**: Select markets, inspect public routes (Binance, Frankfurter FX, RSS) vs keyed routes (IDX licensed API, OANDA), store API keys in OS Vault, or import authorized CSVs. No fabricated market data.
2. **Markets Overview (Bento Grid)**: Index/market summary tiles (pastel blue/mint/lavender accents), top movers, watchlist heatmap, freshness timestamps.
3. **Chart Workspace**: Candlestick/Bar/Line/Area/Heikin-Ashi, Linear/Log, synced multi-pane (Price + Volume + RSI/MACD), Drawing Toolbar (Trendline, Ray, H-Line, V-Line, Channel, Rectangle, Fib, Note, Measure, Magnet Snap, Undo/Redo), Replay scrubber, PNG export.
4. **Screener & Patterns**: Multi-timeframe rule filter, causal confirmed patterns (Bull/Bear Flag, Double Top/Bottom, Triangle, S/R clusters) with confirmation timestamps.
5. **IDX Fundamentals**: Financial statements (Income, Balance Sheet, Cash Flow), sector-aware ratios (Banking: NIM, NPL, CAR; missing = N/A), LQ45/KOMPAS100 as-of membership, DCF sensitivity grid, peer percentiles.
6. **IDX Broker Flow**: Top buyers/sellers by net value, Foreign vs Domestic split, HHI concentration, Accumulation/Distribution proxy phase with explicit non-attribution disclaimer, chart net-flow overlay.
7. **Crypto Depth / FX / Sentiment**: Live order-book bid/ask ladder, depth imbalance, CVD, funding/OI; FX tick-volume disclosure; deduplicated EN/ID news sentiment + Fear & Greed index.
8. **Strategy Editor & Backtest Lab**: Versioned DSL editor, IS/OOS walk-forward equity curve, drawdown, metrics table (CAGR, Sharpe, Sortino, MaxDD, Turnover), trade journal, Markdown/CSV export.
9. **Paper Portfolio (`SIMULATED`)**: Persistent `SIMULATED` banner, order ticket, positions, double-entry ledger, risk caps, and Kill Switch.
10. **Local AI Research Assistant**: Model health (`Ollama gemma4:e2b` / Android runtime), factor breakdown side-by-side with structured explanation, clickable evidence IDs, explicit abstention state.
11. **Settings & Diagnostics**: Vault credentials, provider rate limits/latencies, SQLite cache size, encrypted export/import, language (EN/ID), theme (Light/Dark), reduced motion.

## 3. Mandatory Component State Matrix (Every Screen)
Each screen handles and exposes testable UI states:
- `initial` | `loading` (skeletons keeping layout stable) | `empty` (clear next action, e.g. fetch or import CSV) | `cached/stale` (explicit staleness timestamp & refresh action) | `partial` (missing optional panels disabled cleanly) | `offline` (cached-only banner, network calls paused) | `entitlement_denied` (vault key / CSV import guidance) | `error` (human-readable reason + retry) | `success`.
