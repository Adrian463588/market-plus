# Market Plus — Quality Gate & Release Evidence Log (`v2.1.0-rc.1`)

Every command listed below was executed directly on branch `feature/daily-driver-charting` (`v2.1.0-rc.1`).

| Gate | Exact Command | Exit Code | Pass / Fail / Partial | Evidence / Artifact Path |
|---|---|---|---|---|
| **Rust Formatting** | `cargo fmt --all -- --check` | `0` | Clean (`0` diffs) | Workspace (`Cargo.toml`) |
| **Rust Linter** | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | `0` warnings / `0` errors | Workspace (`Cargo.toml`) |
| **Rust Workspace, Parity & E2E Tests** | `cargo test --workspace` | `0` | All 14 crates passed (`0` failed / `0` skipped; includes `parses_binance_catalog_ticker_and_yahoo_search_with_m30`, `desktop_engine_and_android_uniffi_produce_identical_signals_and_safe_exports` w/ channel drawing parity) | `crates/*/src/lib.rs`, `crates/application/tests/e2e_journeys.rs`, `crates/ffi/tests/parity.rs` |
| **20-Symbol Daily Driver Live Gate** | `$env:LIVE_REALITY_GATE='1'; cargo run --example daily_driver_acceptance -p market-plus-application` | `0` | `20` symbols verified (`0` failures: IDX `BBCA`/`BMRI`/`BBRI`/`BBNI`/`TLKM`/`IHSG`, Crypto `XRPUSDT`/`SOLUSDT`/`TRXUSDT`/`DOGEUSDT`/`BTCUSDT`/`ETHUSDT`/`LTCUSDT`/`BNBUSDT`, FX `AUDJPY`/`USDJPY`/`EURUSD`/`GBPUSD`/`AUDUSD`/`USDIDR`), SQLite restart drawing persistence + zero bleed | `docs/reality/evidence/daily_driver_acceptance.json` |
| **Desktop ESLint / TS / Vitest / Vite** | `npm run lint; npx tsc --noEmit; npm run test; npm run build` | `0` | ESLint `0` errors/warnings, `tsc` clean, Vitest `4/4` passed, Vite `41` modules built (`market-plus-ui@2.1.0`) | `apps/desktop/ui/src/App.test.tsx`, `apps/desktop/ui/dist/` |
| **Desktop Playwright E2E** | `node tests/e2e/desktop-ui.mjs` | `0` | Passed (`1440px`, `1024px`, `30m`, `Parallel Channel`, `Markets`, `Historical Test`, `Journal`, Light/Dark, `0` horizontal overflow) | `docs/screenshots/desktop/*.png` |
| **Native Windows Executable Validation** | `powershell -ExecutionPolicy Bypass -File 'scratch\windows_native_verify.ps1'` | `0` | Launched `target/release/market-plus-desktop.exe`, verified HWND `1456x939` `"Market Plus — Quantitative Research Workstation"` (`responding: true`) and captured screenshot | `docs/reality/evidence/windows_native_terminal.png` |
| **Windows NSIS Installer Build** | `..\ui\node_modules\.bin\tauri.cmd build --bundles nsis` | `0` | `4,392,458` bytes (unsigned; SHA-256 `9f045bc4b431bbd7a884fdb066d01d4e39cd1fba3590c33f893ddd349ec55d8f`) | `dist/release/MarketPlus-v2.1.0-rc.1-windows-x64-setup.exe` |
| **Android Unit Tests, Lint & Signed APK** | `.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :androidApp:lintDebug :androidApp:assembleRelease` | `0` | `BUILD SUCCESSFUL` (`versionCode = 210`, `versionName = "2.1.0"`, `27,331,951` bytes) | `dist/release/MarketPlus-v2.1.0-rc.1-android-arm64.apk` |
| **APK Signature Verification** | `apksigner.bat verify --verbose dist\release\MarketPlus-v2.1.0-rc.1-android-arm64.apk` | `0` | APK Signature Scheme v2 verified (`1` signer) | `dist/release/MarketPlus-v2.1.0-rc.1-android-arm64.apk` |
| **Physical Device Validation (`RRCN3008VYE`)** | `python scratch\dd_android_verify.py` | `0` | `BMRI`, `SOLUSDT 30m`, `AUDJPY 30m`, Trendline draw -> force-stop restart persistence (`2 -> 2`), zero cross-symbol bleed (`audjpy_draw_count_no_bleed: 0`), `ADB_FATAL_COUNT=0` | `docs/reality/evidence/dd_android_report.json`, `docs/reality/evidence/dd_android_*.png` |
| **SBOM & Checksums** | `node scripts/gen-release-meta.mjs` + SHA-256 hash generation | `0` | `887` SPDX packages (`sbom.spdx.json` `160,649` bytes, `SHA256SUMS.txt` `302` bytes) | `dist/release/sbom.spdx.json`, `dist/release/SHA256SUMS.txt` |

## Host Tooling & Data Limitations (Honest Record)
- `cargo-audit`, `cargo-deny`, `gitleaks`, `ktlint`, and `detekt` CLIs are not installed on this Windows host; Android lint runs via `:androidApp:lintDebug`, dependency inventory via SPDX 2.3, and secret scanning across tracked files + full Git history + `.git/config` via `scratch/secret_scan.py`.
- Commercial Windows Authenticode signing certificate is absent on build host (`MarketPlus-v2.1.0-rc.1-windows-x64-setup.exe` is unsigned).
- Live IDX Broker Summary API (`docs/adr/ADR-007-idx-broker-summary-source.md`) and FX Economic Calendar remain `BLOCKED` pending commercial/user credentials.
