# Delivery roadmap and gates
Each sprint is a proposed 1–2 week planning unit, not a promised duration. Exit requires actual evidence and no broken prior features.
| Sprint | Scope | Exit gate |
|---|---|---|
| 0 | Discovery, repo, data rights, threat model, skills lock, Figma IA, provider proof | Real public crypto sample + authorized IDX/FX access plan; CI baseline; ADRs |
| 1 | Rust domain, persistence, migrations, feed normalization, event replay | Real history, gap/reconnect tests, point-in-time queries |
| 2 | Desktop shell, design system, chart, drawing and watchlists | Real chart, persisted annotations, keyboard/accessibility, performance trace |
| 3 | Indicators and patterns, screener | Golden parity, causal pattern tests, multi-timeframe alignment |
| 4 | IDX fundamentals and broker flow | Real filing trace, ratios reconciled, licensed flow or explicitly blocked |
| 5 | Crypto and FX, sentiment data | Order-book sequence tests, venue-specific evidence, FX provider contract |
| 6 | Strategy DSL, backtest, portfolio/risk, paper bot | Reproducible report, fees and out-of-sample tests, kill switch |
| 7 | ML and local AI, evidence retrieval | Baseline comparison, calibration, citation and injection evaluation |
| 8 | KMP Android, Rust FFI, LiteRT-LM, offline/export | Device instrumentation, desktop parity, memory/thermal tests |
| 9 | Hardening, end-to-end integration, documentation and release | Windows installer/APK, SBOM, checksums, actual screenshots, no critical/high findings |

Release targets: v0.1.0 research/chart MVP (S0–3), v0.2.0 equity/flow (S4), v0.3.0 multi-asset (S5), v0.4.0 quant/paper (S6), v0.5.0 AI (S7), v0.6.0 Android (S8), v1.0.0 after S9 and evidence review. Version tags only after gates; no fake releases.


## Legacy phase crosswalk (S2)
| Source phase | Canonical sprint(s) |
|---|---|
| P0 foundations | 0 |
| P1 desktop core | 1–3 |
| P2 signals/backtest | 3, 6 |
| P3 flow/fundamentals | 4–5 |
| P4 sentiment/local AI | 5, 7 |
| P5 Android | 8 (FFI/device spike in 0) |
| P6 Forex/release | 5, 9 |
Do not treat legacy phases as a second schedule. Sprint 0 may revise sequencing through an ADR; no release until relevant gates pass.
