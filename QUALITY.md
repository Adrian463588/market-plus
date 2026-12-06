# Verification and release gates
| Layer | Tests and tools |
|---|---|
| Rust | cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace; cargo nextest where configured; proptest for OHLC, accounting, events; criterion benchmarks |
| Frontend | package manager locked install; lint, tsc --noEmit, Vitest, Playwright browser harness + Tauri Windows integration (WebView2 support verify) |
| Android | Gradle lint, unit tests, assembleDebug, connected instrumentation tests on emulator and physical device; Compose UI tests, Macrobenchmark; Rust ABI tests |
| Data | contract tests per provider; real smoke with secrets in vault; quota-aware tests; reconnect, timeout, duplicates, schema drift, gaps, stale, corporate actions, historical membership |
| Quant | independent golden values, causal features, no lookahead, fee/slippage, ledger balance, determinism, risk rejection, benchmark sensitivity |
| AI | grounded factuality, missing source abstain, injection, invalid evidence IDs, malformed JSON, cancellation, memory, Indonesian/English sentiment evaluation |
| Security | cargo audit/deny, dependency and secret scans, SBOM, IPC permission tests, file import validation, model checksum, no live order/withdrawal capability |
| UX | screenshot regression, contrast, keyboard, TalkBack, font scaling, offline/empty/error, responsive panels, chart gestures |

E2E scenarios: authorized IDX filing + broker-flow research → report; public crypto history/stream → indicator → replay → paper fill; FX history → risk report; Android offline → cached chart → local explanation → encrypted export/import. If provider unavailable, mark scenario BLOCKED, not PASS. Tests may use synthetic fixtures explicitly labeled for deterministic edge cases. No production demo generated data presented as real.

Release checklist: reproducible build, dependency review, tests logged, migrations backup/restore, artifacts malware scan, SHA256, signing if available (otherwise disclose unsigned), version consistency, release notes, screenshots from actual app, user guide, license notices, rights review, clean git status. Report pass/fail/blocked with exact command and artifact path. Performance targets are budgets until measured. Track p50/p95, environment, sample size, dataset version and baseline. Do not claim industry leaderboard superiority.


## Benchmark reconciliation
Baseline thresholds are those in PRD nonfunctional section. The S2 5,000-candle 60fps desktop/30fps phone and 90% core coverage targets are stretch goals; S4 one-million-bar rendering is a stress test with viewport virtualization, not an MVP acceptance promise. Test on named hardware, report p50/p95 and dataset size, distinguish cached from network time. Set absolute and relative tolerances per indicator and warm-up convention; 1e-9 is not universally appropriate. No beta crash-free or coverage claim before measured evidence.
