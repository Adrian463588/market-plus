# Market Plus — Quality gate and release evidence log (`v2.5.0`)

Every command listed below was executed directly on branch `feat/sprint-13-humanize-harden` (`v2.5.0`), using physical **Samsung Galaxy S20 Ultra (`RRCN3008VYE`)** for all Android verification.

| Gate | Exact command | Exit code | Result | Evidence / artifact path |
|---|---|---:|---|---|
| Runtime no-mock guard | `bash -c "tr -d '\r' < scripts/no-mock-guard.sh \| bash"` | `0` | `no-mock-guard: PASS` | `scripts/no-mock-guard.sh` |
| Repository & history secret scan | `python ...\scratch\secret_scan.py` | `0` | `SCANNED_TRACKED_FILES=305`, `SECRET_FINDINGS=0` | `.git`, tracked tree |
| Rust formatting & clippy | `cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings` | `0` | Clean (`0` diffs / `0` warnings) | Workspace (`Cargo.toml`) |
| Rust workspace & recovery tests | `cargo test --workspace` | `0` | All 14 crates passed | `crates/market-data/src/`, `crates/application/tests/` |
| Live T08 CVD/depth reconciliation & WS | `live_crypto_cvd_and_depth_reconcile_against_raw_venue_payload` & `live_binance_ws_receives_real_kline_tick` (`--ignored`) | `0` | `binance_public` `BTCUSDT`: `300` trades, `50` L2 rows, seq `104747550176`, `cvd_abs_diff=0.0`, `imbalance_abs_diff=0.0`; WS `4.35s` | `dist/sprint-13/evidence/t08_crypto_flow_reconciliation.json` |
| 20-symbol daily driver live gate | `$env:LIVE_REALITY_GATE='1'; cargo run --example daily_driver_acceptance -p market-plus-application` | `0` | `Search coverage: SOLUSDT=2, BMRI=1, AUDJPY=1`, `20` symbols, `0` failures (`sha256=dae7844699f901d8c93c816b98f7dd731a7463a5639e7a6020bb5ec6323f232b`) | `docs/reality/evidence/daily_driver_acceptance.json` |
| Release benchmarks | `cargo run --release -p market-plus-application --example benchmark_suite` | `0` | `INDICATORS p50=35.799ms p95=38.966ms`, `SQLITE_UPSERT=45.517ms`, `SQLITE_QUERY p50=26.807ms`, `BACKTEST_5Y p50=65.518ms` | `docs/BENCHMARKS.md` |
| Desktop npm audit (`prod` & `all`) | `npm ci; npm audit --omit=dev; npm audit` | `0` | `found 0 vulnerabilities` (Vitest `5.1.2` resolved all 3 dev advisories) | `apps/desktop/ui/package.json` |
| Desktop ESLint / TS / Vitest / Vite | `npm run lint; npx tsc --noEmit; npm run test; npm run build` | `0` | ESLint clean, `tsc` clean, Vitest `10/10`, Vite chunked build (`0` warnings; `358.35 kB` + `182.39 kB` + `11.99 kB`) | `apps/desktop/ui/src/App.test.tsx` |
| Desktop Playwright E2E | `$env:MARKETPLUS_E2E_SCREENSHOTS='dist/sprint-13/evidence/desktop-e2e'; node tests/e2e/desktop-ui.mjs` | `0` | `PASSED. Console errors: 0` across `1440px`/`1366px`/`1024px`, Light/Dark, `reduced-motion: reduce` | `dist/sprint-13/evidence/desktop-e2e/*.png` |
| Windows NSIS build & outside-repo launch | `tauri.cmd build --bundles nsis` + silent `/S` + `$env:TEMP` dual launch + `PrintWindow` | `0` | `4,706,784` B (`4.49 MiB`, unsigned, SHA-256 `99d285f5bab784ec901bee937fe3cf750677ff7ed617d214263594d22d50b628`), `INSTALLED_VERSION=2.5.0`, `.lnk` `ICON=,0`, `1456x939` (`RESPONDING=True`, live `BTCUSDT 46,508.66`), SQLite + WAL preserved | `dist/release/MarketPlus-v2.5.0-windows-x64-setup.exe`, `dist/sprint-13/evidence/windows-installed-v250.png` |
| Android UniFFI, unit tests, lint & signed APK | `.\scripts\build-android-ffi.ps1`; `.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :shared:lintDebug :androidApp:lintDebug :androidApp:lintVitalRelease :androidApp:assembleRelease` + `apksigner` | `0` | `BUILD SUCCESSFUL` (`versionCode 250`, `versionName 2.5.0`, `36,580,694` B, SHA-256 `5254d53149ca1f09f76cf9a29ac7ae30f87f8863696a28586259b58b33cf849a`, v2 signer `e30a28bda8...`) | `dist/release/MarketPlus-v2.5.0-android-arm64.apk` |
| Physical S20 Ultra large-text (`RRCN3008VYE`) | `python tests/e2e/android-large-text.py RRCN3008VYE --allow-physical-device --screenshots dist/sprint-13/evidence` | `0` | `PASS` on `1.0x`, `1.3x`, and `2.0x` font scales | `dist/sprint-13/evidence/android-markets-2.0.png` |
| Physical S20 Ultra full acceptance & ConceptHelp (`RRCN3008VYE`) | `python tests/e2e/android-s20-ultra-acceptance.py RRCN3008VYE --screenshots dist/sprint-13/evidence` + `ConceptHelpSheet` live verification | `0` | `COLD 214ms`, landscape chart `[116, 295, 2200, 890]`, `Draw` `Hide`/`Show` + `3 -> 4 -> 4` persist + `0` bleed `BBCA`, `>= 48dp` & TalkBack, Dark toggle, Wi-Fi offline/recovery `PASS`, `S20U_CONCEPT_SHEET_PASS`, `ADB_FATAL_COUNT=0` | `dist/sprint-13/evidence/s20_ultra_acceptance.json`, `dist/sprint-13/evidence/android-s20u-*.png` |
| SBOM & checksums | `node scripts/gen-release-meta.mjs dist/release dist/sprint-13/gradle-release-dependencies.txt` + `SHA256SUMS.txt` | `0` | `966` SPDX packages (`206,989` B, SHA-256 `8a4f317ec6d8eddbd460dc121d45bddcb2c83c7054d7a397f4984b22ceea2c47`); `SHA256SUMS.txt` `292` B (`bb1c476361266b68e58420220c8d1673d7d61057e33c8f3d355734b81c35066a`) | `dist/release/sbom.spdx.json`, `dist/release/SHA256SUMS.txt` |

## Host tooling and data limitations

- `cargo-audit`, `cargo-deny`, `gitleaks`, `ktlint`, and `detekt` CLIs are absent on this Windows host; substituted `secret_scan.py`, SPDX 2.3 inventory, `npm audit`, `cargo clippy -D warnings`, and Gradle Android Lint (`:lintDebug`, `:lintVitalRelease`).
- Commercial Windows Authenticode certificate is absent (`MarketPlus-v2.5.0-windows-x64-setup.exe` is unsigned).
- Live IDX Broker Summary API (`docs/adr/ADR-007-idx-broker-summary-source.md`) and paid FX Economic Calendar remain `BLOCKED` pending licensed user credentials.

---

## Sprint 2 Reconciled Delta Verification (`feat/sprint-02-quant-research`, 2026-12-10)

All commands below were executed on branch `feat/sprint-02-quant-research` after final code edits (`64273b4`):

| Gate | Exact Command | Exit Code | Result | Evidence / Notes |
|---|---|---:|---|---|
| Rust format & clippy | `cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings` | `0` | Clean (`0` diffs, `0` warnings) | All 15 Rust workspace crates |
| Rust full workspace tests | `cargo test --workspace` | `0` | Passed across all 15 crates (`domain` 7/7, `fundamentals` 2/2, `storage` 10/10, `strategy` 3/3, `backtest` 1/1 + 5/5 `quant_tests`, `forecast` 4/4, `retrieval` 4/4 + 4/4 `eval_analysts`, `application` 5/5 lib + 2/5 e2e non-live + 2/3 reconciliation non-live, 4 live-network tests `#[ignore]`) | Exercises real local Ollama `gemma4:e2b` in `e2e_idx_research_signal_event_study_and_grounded_report` |
| Desktop lint & typecheck | `npm run lint; npm run typecheck` (in `apps/desktop/ui`) | `0` | Clean (`0` ESLint errors/warnings, clean TypeScript) | Covers new IPC & QuantTerminal types |
| Desktop Vitest unit suite | `npm test` (in `apps/desktop/ui`) | `0` | `3` test files, `19` tests passed (0 stderr warnings) | Includes `CommandBar`, `BentoGrid`, `ForecastCard` tabular accessibility, `BacktestPanel` manifest/cost breakdown, `AiAnalystsPanel` FTS5 search & `.md` export |
| Desktop production build | `npm run build` (in `apps/desktop/ui`) | `0` | `vite build` succeeded cleanly in `1.57s` | Bundled JS `390.44 kB` + `182.39 kB` (`lightweight-charts`) |
| Desktop dependency audit | `npm audit` (in `apps/desktop/ui`) | `0` | `found 0 vulnerabilities` | Clean |
| Desktop Playwright E2E + A11y | `node tests/e2e/desktop-ui.mjs` | `0` | `PASSED. Console errors: 0` | `1440px`/`1366px`/`1024px`, Light/Dark, `reduced-motion: reduce`, [desktop-terminal-bento.png](file:///d:/SEMESTER13/KodeProject/MarketPlus/MarketPlus/MarketPlus/docs/screenshots/desktop/desktop-terminal-bento.png) |
| WCAG 2.2 AA Contrast Check | `node scripts/check-contrast.mjs` | `0` | `PASS (light & dark themes >= 4.5:1)` | CSS design tokens verified |
| Allowlist & License Guard | `node scripts/check-allowlist-and-licenses.mjs` | `0` | `allowlist check: PASS (0 violations)`; `license check: PASS (560 workspace + transitive crates, 0 copyleft)` | Zero copyleft runtime dependencies |
| Secret Scan | `python scripts/secret_scan.py` | `0` | `secret_scan: PASS (0 secret patterns matched)` | Repo tree scanned |
| Runtime No-Mock Guard | `bash scripts/no-mock-guard.sh` | `0` | `no-mock-guard: PASS` | Production paths clean |
| Python Sidecar Lint | `ruff check research` | `0` | `All checks passed!` | Offline `research/` sidecar clean |
| Android Gradle Lint & Unit Tests | `./gradlew.bat :shared:testDebugUnitTest :androidApp:lintDebug :androidApp:testDebugUnitTest --no-daemon` | `0` | `BUILD SUCCESSFUL in 1m 59s` (`78` actionable tasks) | Verified Android compatibility after Rust updates |

---

## Sprint 2 Parity & Release `v2.7.0` Verification (`feat/sprint-02-quant-research`, 2026-12-10)

| Gate | Exact Command | Exit Code | Result | Notes |
|---|---|---:|---|---|
| Rust format, clippy & workspace tests | `cargo fmt --all -- --check; cargo clippy --workspace --all-targets -- -D warnings; cargo test --workspace` | `0` | Clean (`0` diffs, `0` clippy warnings); all 15 Rust workspace crates passed | 4 live-network `#[ignore]` external provider tests skipped cleanly (`browse_full_provider_catalogs`, `provider_catalog_history_and_model_report_use_real_observations`, `provider_search_covers_reported_missing_instruments`, `live_crypto_cvd_and_depth_reconcile_against_raw_venue_payload`) |
| Desktop lint, typecheck, unit tests, build & audit | `npm run lint; npm run typecheck; npm test; npm run build; npm audit` | `0` | `0` ESLint errors, clean `tsc --noEmit`, Vitest `4 files / 21 tests passed` (incl. `ChartWorkspace.test.tsx`), `vite build` `1.61s`, `0` npm vulnerabilities | Covers primary hover fix (`tokens.css`) and chart Bug #1/#2 unit assertions |
| Desktop Playwright E2E & A11y | `node scripts/check-contrast.mjs; node tests/e2e/desktop-ui.mjs; node tests/e2e/capture-readme-screenshots.mjs` | `0` | WCAG `>= 4.5:1` PASS; `PASSED. Console errors: 0` (incl. `1d -> 1w -> 1M` & `15.5s` historical pan soak); 11 Desktop menu screenshots captured | Verified at `1440×900`, `1280×800`, `1024×768` |
| Security, no-mock & README links | `bash scripts/no-mock-guard.sh; node scripts/check-allowlist-and-licenses.mjs; python scripts/secret_scan.py` + README image check | `0` | `no-mock-guard: PASS`; allowlist `0` violations; `license check: PASS` (`560` crates, `0` copyleft); `secret_scan: PASS`; `17/17` README images verified on disk | Runtime paths clean |
| Windows Desktop NSIS Installer (`v2.7.0`) | `..\ui\node_modules\.bin\tauri.cmd build --bundles nsis` (in `apps/desktop/src-tauri`) | `0` | Built `Market Plus_2.7.0_x64-setup.exe` (`4,823,329` B) & `market-plus-desktop.exe` (`18,268,672` B) | Unsigned installer (Authenticode certificate absent on host) |
| Android UniFFI, lint, unit tests & APKs (`v2.7.0`) | `.\scripts\build-android-ffi.ps1`; `./gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :shared:lintDebug :androidApp:lintDebug :androidApp:assembleDebug :androidApp:assembleRelease --no-daemon` | `0` | `BUILD SUCCESSFUL in 2m 53s` (`versionCode 270`, `versionName "2.7.0"`, `androidApp-debug.apk` `42,116,317` B, `androidApp-release-unsigned.apk` `37,221,158` B) | Built `arm64-v8a` & `x86_64` `.so`; physical `RRCN3008VYE` stays on release-signed `v2.5.0` (`e30a28bda8...`) pending external `MARKETPLUS_KEYSTORE_PATH` |
