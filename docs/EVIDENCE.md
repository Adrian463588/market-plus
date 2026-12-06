# Market Plus — Quality Gate & Release Evidence Log (`v2.2.0`)

Every command listed below was executed directly on branch `feature/harness-v2-alignment` (`v2.2.0`).

| Gate | Exact Command | Exit Code | Pass / Fail / Partial | Evidence / Artifact Path |
|---|---|---|---|---|
| **Runtime No-Mock Guard** | `bash scripts/no-mock-guard.sh` | `0` | `no-mock-guard: PASS` | `scripts/no-mock-guard.sh` |
| **Rust Formatting** | `cargo fmt --all -- --check` | `0` | Clean (`0` diffs) | Workspace (`Cargo.toml`) |
| **Rust Linter** | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | `0` warnings / `0` errors | Workspace (`Cargo.toml`) |
| **Rust Workspace, Parity & E2E Tests** | `cargo test --workspace` | `0` | All 14 crates passed (`0` failed / `0` skipped; includes `macd_line`/`stoch_k`/`stoch_d`, pattern mutual exclusion, `round_for_instrument`, `TP1 >= 1.0R` downgrade, FFI parity `1.48s`) | `crates/*/src/lib.rs`, `crates/application/tests/e2e_journeys.rs`, `crates/ffi/tests/parity.rs` |
| **20-Symbol Daily Driver Live Gate** | `$env:LIVE_REALITY_GATE='1'; cargo run --example daily_driver_acceptance -p market-plus-application` | `0` | `20` symbols verified, `0` failures (`sha256=2cbbb23382d0b46516804c55bff1a6ff2ad729bef16ee2e96f8e2f2422ce43bb`) | `docs/reality/evidence/daily_driver_acceptance.json` |
| **Desktop ESLint / TS / Vitest / Vite** | `npm run lint; npx tsc --noEmit; npm run test; npm run build` | `0` | ESLint `0` errors/warnings, `tsc` clean, Vitest `4/4` (`1.30s`), Vite `41` modules (`525.13 kB` / `159.01 kB` gzip) | `apps/desktop/ui/src/App.test.tsx`, `apps/desktop/ui/dist/` |
| **Desktop Playwright E2E** | `node tests/e2e/desktop-ui.mjs` | `0` | Passed (`1440px`, `1024px`, `30m`, `Parallel Channel`, `Markets`, `More / Labs`, `Historical Test`, `Journal`, Light/Dark, `0` horizontal overflow) | `docs/screenshots/desktop/*.png` |
| **Native Windows Executable Validation** | `powershell -ExecutionPolicy Bypass -File 'scratch\windows_native_verify.ps1'` | `0` | Launched `target/release/market-plus-desktop.exe` (`pid 29084`), HWND `1456x939` `"Market Plus — Quantitative Research Workstation"` (`responding: true`), verified `Invalidation: 63,407.47`, batch Watchlist quotes, `CACHED` chip | `docs/reality/evidence/windows_native_terminal.png` |
| **Windows NSIS Installer Build** | `..\ui\node_modules\.bin\tauri.cmd build --bundles nsis` | `0` | `4,415,941` bytes (`4.21 MiB`, unsigned; SHA-256 `c2a909cf02f76255b9fab4a217e8ffab3284e523c4c30d79c40a5f14968c31b3`) | `dist/release/MarketPlus-v2.2.0-windows-x64-setup.exe` |
| **Android Unit Tests, Lint & Signed APK** | `.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :androidApp:lintDebug :androidApp:assembleRelease` | `0` | `BUILD SUCCESSFUL` in `1m 44s` (`versionCode = 220`, `versionName = "2.2.0"`, `27,561,327` bytes) | `dist/release/MarketPlus-v2.2.0-android-arm64.apk` |
| **APK Signature Verification** | `apksigner.bat verify --verbose dist\release\MarketPlus-v2.2.0-android-arm64.apk` | `0` | APK Signature Scheme v2 verified (`1` signer) | `dist/release/MarketPlus-v2.2.0-android-arm64.apk` |
| **Physical Device Validation (`RRCN3008VYE`)** | `python scratch\dd_android_verify.py` | `0` | `markets_loaded=true`, `bmri_chart_loaded=true`, `research_no_hardcoded_chips_d02=true`, `xrp_chart_1h_loaded=true`, `after_draw_count=2`, `xrp_4h_cross_tf_draw_count=2` (`AC-08`), `audjpy_draw_count_no_bleed=0`, `relaunch_xrp_draw_count=2`, `ADB_FATAL_COUNT=0` | `docs/reality/evidence/dd_android_report.json`, `docs/reality/evidence/dd_android_*.png` |
| **SBOM & Checksums** | `node scripts/gen-release-meta.mjs` + SHA-256 hash generation | `0` | `887` SPDX packages (`sbom.spdx.json` `160,639` bytes, `SHA256SUMS.txt` `295` bytes) | `dist/release/sbom.spdx.json`, `dist/release/SHA256SUMS.txt` |

## Host Tooling & Data Limitations (Honest Record)
- `cargo-audit`, `cargo-deny`, `gitleaks`, `ktlint`, and `detekt` CLIs are not installed on this Windows host; Android lint runs via `:androidApp:lintDebug`, dependency inventory via SPDX 2.3, and secret scanning across tracked files + full Git history + `.git/config` via `scratch/secret_scan.py`.
- Commercial Windows Authenticode signing certificate is absent on build host (`MarketPlus-v2.2.0-windows-x64-setup.exe` is unsigned).
- Live IDX Broker Summary API (`docs/adr/ADR-007-idx-broker-summary-source.md`) and FX Economic Calendar remain `BLOCKED` pending commercial/user credentials.
