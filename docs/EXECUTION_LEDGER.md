# Market Plus — Persistent Execution Ledger

Canonical schedule: **Sprint 0–9** (`ROADMAP.md`, `REVIEW.md`).
Author: Adrian Syah Abidin.

## Sprint Status Summary
| Sprint | Title | Status | Gate Evidence | Commit |
|---|---|---|---|---|
| 0 | Foundation, ADRs, FigCraft IA/Wireframes/Hi-Fi, Provider/Model Spikes | VERIFIED | `docs/adr/`, `design/`, `docs/spikes/sprint0-spikes.md` | verified |
| 1 | Rust domain, SQLite migrations, adapters, event bus | IN_PROGRESS | `crates/domain`, `crates/storage`, `crates/market-data`, `crates/application` | — |
| 2 | Tauri 2 desktop shell, tokens, charting, drawings, watchlists | NOT_STARTED | — | — |
| 3 | Technical indicators, causal patterns, screener | NOT_STARTED | — | — |
| 4 | IDX fundamentals, historical constituents, broker flow | NOT_STARTED | — | — |
| 5 | Crypto order book/flow, FX tick-volume, sentiment | NOT_STARTED | — | — |
| 6 | Strategy DSL, event-driven backtester, risk, paper portfolio | NOT_STARTED | — | — |
| 7 | Quant ML, FTS5 retrieval, local AI assistant (Ollama) | NOT_STARTED | — | — |
| 8 | KMP Android app, UniFFI Rust bindings, on-device AI | NOT_STARTED | — | — |
| 9 | Hardening, verification, packaging, screenshots, docs, release | NOT_STARTED | — | — |

## Requirement Traceability Matrix

| ID | Priority | Sprint | State | Implementation Paths | Verification | Evidence |
|---|---|---|---|---|---|---|
| R01 | P0 | 1 | NOT_STARTED | `crates/domain`, `crates/storage`, `crates/market-data` | `cargo test --workspace` | — |
| R02 | P0 | 2 | NOT_STARTED | `apps/desktop/ui`, `apps/desktop/src-tauri` | `npm run test`, Playwright | — |
| R03 | P0 | 3 | NOT_STARTED | `crates/indicators`, `tests/golden` | `cargo test -p market-plus-indicators` | — |
| R04 | P0 | 2 | NOT_STARTED | `crates/storage`, `apps/desktop/ui` | `cargo test`, Playwright | — |
| R05 | P1 | 3 | NOT_STARTED | `crates/patterns` | `cargo test -p market-plus-patterns` | — |
| R06 | P0 | 4 | NOT_STARTED | `crates/fundamentals`, `apps/desktop/ui` | `cargo test -p market-plus-fundamentals` | — |
| R07 | P1 | 4 | NOT_STARTED | `crates/flow`, `crates/market-data` | `cargo test -p market-plus-flow` | — |
| R08 | P1 | 5 | NOT_STARTED | `crates/market-data`, `crates/flow` | `cargo test -p market-plus-flow` | — |
| R09 | P1 | 6 | NOT_STARTED | `crates/strategy`, `crates/risk` | `cargo test -p market-plus-strategy` | — |
| R10 | P1 | 6 | NOT_STARTED | `crates/backtest`, `crates/risk` | `cargo test -p market-plus-backtest` | — |
| R11 | P1 | 7 | NOT_STARTED | `crates/retrieval`, `apps/desktop/ui` | `cargo test -p market-plus-retrieval` | — |
| R12 | P1 | 7 | NOT_STARTED | `crates/ml` | `cargo test -p market-plus-ml` | — |
| R13 | P1 | 8 | NOT_STARTED | `crates/ffi`, `apps/mobile` | `gradlew.bat testDebugUnitTest` | — |
| R14 | P0 | 2 | NOT_STARTED | `crates/application`, `apps/desktop/ui` | `cargo test`, `npm run test` | — |
| R15 | P1 | 7 | NOT_STARTED | `crates/application`, `apps/desktop/ui` | `cargo test` | — |
| R16 | P1 | 5 | NOT_STARTED | `crates/market-data`, `crates/flow` | `cargo test` | — |
| R17 | P1 | 2–3 | NOT_STARTED | `apps/desktop/ui`, `crates/storage` | `npm run test`, Playwright | — |
| R18 | P1 | 7 | NOT_STARTED | `crates/retrieval` | `cargo test -p market-plus-retrieval` | — |
| R19 | P1 | 4 | NOT_STARTED | `crates/fundamentals` | `cargo test -p market-plus-fundamentals` | — |
| R20 | P1 | 8 | NOT_STARTED | `crates/ffi`, `apps/mobile` | `gradlew.bat test` | — |
| R21 | P1 | 9 | NOT_STARTED | `README.md`, `dist/release/`, `docs/screenshots/` | Checksums, installers, screenshots | — |
| DS-01..DS-09 | M/S | 1,4,5 | NOT_STARTED | `crates/market-data`, `crates/storage` | `cargo test` | — |
| CH-01..CH-09 | M/S | 2,8 | NOT_STARTED | `apps/desktop/ui`, `apps/mobile` | `npm run test`, `gradlew.bat` | — |
| IN-01..IN-10 | M/S/C | 3 | NOT_STARTED | `crates/indicators`, `crates/patterns` | Golden + causal tests | — |
| SG-01..SG-09 | M/S | 6 | NOT_STARTED | `crates/strategy`, `crates/backtest`, `crates/risk` | Determinism & OOS tests | — |
| FL-01..FL-04 | M/S | 4,5 | NOT_STARTED | `crates/flow` | Flow reconciliation & sequence tests | — |
| FD-01..FD-03 | M/S | 4 | NOT_STARTED | `crates/fundamentals` | Accounting & peer tests | — |
| SN-01..SN-02 | S | 5 | NOT_STARTED | `crates/market-data`, `crates/retrieval` | Dedupe & scoring tests | — |
| AI-01..AI-04 | M/S | 7,8 | NOT_STARTED | `crates/retrieval`, `apps/mobile` | Grounding & injection tests | — |
| UX-01..UX-06 | M/S | 0,2,8 | IN_PROGRESS | `design/`, `apps/desktop/ui`, `apps/mobile` | FigCraft QA + UI tests | — |

## Active External Blockers (Recorded Truthfully)
1. **GitHub CLI authentication (`gh auth status`)**: Stored token for `Adrian463588` in keyring is invalid. Requires user to run `gh auth refresh -h github.com` and authorize repository creation/visibility (`private` default vs `public`) and final legal license before remote push/release.
2. **Paid IDX / OANDA credentials**: No IDX licensed broker-summary/fundamentals API key or OANDA v20 API key was supplied. Adapters will implement full OS-keyring-gated contracts and authorized CSV/JSON imports, returning `MarketError::Entitlement` when live API keys are absent.
3. **Windows Authenticode signing**: No commercial EV/OV code-signing certificate is configured on this machine; Windows NSIS installer will be built, verified, and SHA-256 checksummed with explicit unsigned disclosure.
