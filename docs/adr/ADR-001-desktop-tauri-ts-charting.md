# ADR-001: Desktop Shell (Tauri 2) & TypeScript Chart Renderer

- **Status**: Accepted
- **Date**: 2026-12-06
- **Deciders**: Market Plus Architecture (reconciled from `ARCHITECTURE.md` & `REVIEW.md`)

## Context
Market Plus requires a Windows 10/11 (x64) research workstation with dense analytical tables, multi-pane interactive candlestick charting (10k+ bars), anchored drawing persistence, strict CSP, and direct access to a Rust quantitative engine without spawning a mandatory external server.

## Decision
Use **Tauri 2** (`apps/desktop/src-tauri`) with a **React + TypeScript** frontend (`apps/desktop/ui`) and **TradingView `lightweight-charts`** (Apache-2.0) paired with a synchronized vector/canvas drawing overlay.
- Rust owns all market data ingestion, SQLite persistence, indicators, pattern detection, fundamentals, broker flow, backtesting, risk checks, paper execution, and local AI orchestration.
- TypeScript handles layout, interactive chart viewport rendering, pointer/keyboard interactions, accessibility tables, and UI state.
- Strict Tauri capabilities and CSP (`default-src 'self'`) prevent untrusted remote scripts from accessing IPC.

## Consequences
- Native Windows NSIS installer output without shipping a separate Electron Chromium binary (~WebView2 system runtime).
- Clean separation between chart rendering and Rust domain math; Iced/Flowsurface remain documented alternatives only if a future GPU-chart spike is needed.
