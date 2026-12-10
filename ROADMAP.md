# Delivery roadmap and gates

Market Plus ships in verifiable increments. Each milestone requires passing builds, tests, runtime checks against live market data, and preservation of prior features.

## Core foundation sprints (0–9)

| Sprint | Scope | Exit gate |
|---|---|---|
| 0 | Discovery, repository layout, data rights, threat model, design tokens, provider spikes | Real public crypto sample, authorized IDX/FX plan, CI baseline, ADRs (`0d30247`) |
| 1 | Rust domain models, SQLite WAL migrations, feed adapters, bounded event bus | History persistence, gap/reconnect tests, point-in-time queries |
| 2 | Tauri 2 desktop shell, Light/Dark tokens, Lightweight Charts, drawings, watchlists | Interactive chart, persisted UTC annotations, Playwright trace |
| 3 | Technical indicators, causal patterns, multi-symbol screener | Golden formula parity, zero-repainting pattern tests |
| 4 | IDX fundamentals, peer multiples, broker summary CSV analysis | Filing trace, ratio validation, licensed broker API documented blocked (`ADR-007`) |
| 5 | Crypto order book/CVD, Gate derivatives, FX daily/M5, RSS sentiment | Order-book sequence gap recovery, venue attribution, FX contract |
| 6 | Strategy rules, causal walk-forward backtest, risk limits | Reproducible walk-forward report with fees, slippage, IDX lot rules |
| 7 | Advisory L2 logistic calibration, FTS5 retrieval, local Ollama assistant | Naive baseline comparison, citation/numeric guard, offline abstention |
| 8 | Kotlin Multiplatform shared state, UniFFI bindings, Jetpack Compose Android app | Unit tests, lint, physical arm64 APK verification |
| 9 | Security audit, packaging, screenshots, docs, initial releases | Signed Android APK, unsigned Windows NSIS EXE, SPDX SBOM, SHA-256 sums |

## Daily-driver, hardening, and clarity sprints (10–13)

| Sprint | Release | Summary |
|---|---|---|
| 10 | `v2.2.0` | Native Windows/Android chart-first UX recovery, flat IDX calendar fix, 10 drawing tools, Recommendation Journal (`migrations/0004`) |
| 11 | `v2.3.0` | Live Binance WebSocket kline streaming (`async fn start_crypto_stream`), RSS provenance, Rust ML `ModelCard` UI |
| 12 | `v2.4.0` | Physical Samsung Galaxy S20 Ultra (`RRCN3008VYE`) verification, Android `Hide`/`Show` drawings, landscape chart, `2.0x` text reflow, live `BTCUSDT` CVD/depth reconciliation (`0.0` diff), desktop chunking & `/favicon.svg` |
| 13 | `v2.5.0` | Vitest 5 upgrade (`0` npm audit vulnerabilities), Rust/Desktop/Android modularization, dual-level inline concept help, documentation rewrite (`humanizer` v4.0.0), and S20 Ultra `RRCN3008VYE` verification |
| 14 | `v2.6.0` | Sprint 2 Quant Terminal: `CommandBar` mnemonics, Bento grid, declarative backtester + Deflated Sharpe sweeps, 7D/20D quantile forecasts (`M0`/`M1` Promotion Gate), multi-role loopback Ollama analysts, migration `0005` |
| 15 | `v2.7.0` | Sprint 2 cross-platform parity (`MobileCommandParser`, matured forecast scoring, `QuantBacktestSection`, `AiConsensusSection` on Android), Desktop chart indicator/pan persistence fixes, WCAG UI overhaul, updated `DATABASE.md` ERD & menu-by-menu `README.md` |
| 16 | `v2.8.0` | Android Sprint 2 overhaul (`MA`/`RSI(14)`/`Vol` sub-panes + `"Latest →"` pan persistence, `IdxIntelligenceCard`, `QuantBacktestSection` Equity Curve + Trade Log, `News & Sentiment` distribution bar + RSS links, `PullToRefreshBox`), anti-AI-slop copy cleanup, and live emulator `v2.8.0` verification |

## Remaining external milestones

These items wait on commercial credentials or certificates outside source control:

- Provision a commercial Windows Authenticode EV/OV certificate to sign the NSIS installer.
- Add licensed IDX Broker Summary and commercial FX Economic Calendar credentials when available (`docs/adr/ADR-007-idx-broker-summary-source.md`).
