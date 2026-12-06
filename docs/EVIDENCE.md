# Market Plus — Quality Gate & Release Evidence Log (`v2.0.0-rc.1`)

Every command listed below was executed directly on branch `feature/real-data-sprint` (`v2.0.0-rc.1`).

| Gate | Exact Command | Exit Code | Pass / Fail / Partial | Evidence / Artifact Path |
|---|---|---|---|---|
| **Rust Formatting** | `cargo fmt --all -- --check` | `0` | Clean (`0` diffs) | Workspace (`Cargo.toml`) |
| **Rust Linter** | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | `0` warnings / `0` errors | Workspace (`Cargo.toml`) |
| **Rust Unit, Property, Parity & E2E Tests** | `cargo test --workspace` | `0` | All 14 crates passed (`0` failed / `0` skipped; includes `v3_to_v4_migration_preserves_existing_data`, `desktop_engine_and_android_uniffi_produce_identical_signals_and_safe_exports`) | `crates/*/src/lib.rs`, `crates/application/tests/e2e_journeys.rs`, `crates/ffi/tests/parity.rs` |
| **7-Symbol Live Reality Gate** | `$env:LIVE_REALITY_GATE='1'; cargo run -p market-plus-application --example reality_gate` | `0` | `2` equities (`BBCA`, `TLKM`), `3` crypto (`LTCUSDT`, `BNBUSDT`, `ETHUSDT`), `2` FX (`USDJPY` M5, `EURUSD` M5), `7` logged recommendations, `6` provider checks | `docs/reality/evidence/reality_gate_summary.json` |
| **Independent Python Cross-Check** | `python scratch/reality_gate_crosscheck.py` | `0` | `failures=0` (`0.0%` Yahoo IDX close diff, `<= 0.21%` Gate/Binance crypto diff, `<= 0.26%` Frankfurter ECB FX diff, `<= 1.59e-12` indicator parity, BEI tick/pip/spread checks) | `docs/reality/evidence/crosscheck_report.json` |
| **Desktop ESLint / TS / Vitest / Vite** | `npm run lint; npx tsc --noEmit; npm run test; npm run build` | `0` | ESLint `0` errors/warnings, `tsc` clean, Vitest `3/3` passed, Vite `40` modules built (`market-plus-ui@2.0.0`) | `apps/desktop/ui/src/App.test.tsx`, `apps/desktop/ui/dist/` |
| **Desktop Playwright E2E** | `node tests/e2e/desktop-ui.mjs` | `0` | Passed (`1440px`, `1024px`, `Analysis Only`, `Historical Test`, `Journal`, Light/Dark, `0` horizontal overflow) | `docs/screenshots/desktop/*.png` |
| **Windows NSIS Installer Build** | `..\ui\node_modules\.bin\tauri.cmd build --bundles nsis` | `0` | `4,343,643` bytes (unsigned; SHA-256 `1235a793697686ef848defcb00184e507a8d396464e80fddc6dd228663901067`) | `dist/release/MarketPlus-v2.0.0-rc.1-windows-x64-setup.exe` |
| **Android Unit Tests, Lint & Signed APK** | `.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :androidApp:lintDebug :androidApp:assembleDebug :androidApp:assembleRelease` | `0` | `BUILD SUCCESSFUL` (`versionCode = 200`, `27,004,271` bytes, `WorkManager`, Keystore AES/GCM, Journal) | `dist/release/MarketPlus-v2.0.0-rc.1-android-arm64.apk` |
| **APK Signature Verification** | `apksigner.bat verify --verbose androidApp-release.apk` | `0` | APK Signature Scheme v2 verified (`1` signer) | `dist/release/MarketPlus-v2.0.0-rc.1-android-arm64.apk` |
| **Physical Device Live + Offline Proof (`RRCN3008VYE`)** | `python scratch/android_device_verify.py` | `0` | All `7` live symbols + Journal + Settings `Test` + Wi-Fi-cut offline recovery verified (`svc wifi enable` restored), `ADB_FATAL_COUNT=0` | `docs/reality/evidence/android_device_report.json`, `docs/reality/evidence/device_*.png` |
| **Short Live Soak (`PARTIAL`)** | `python scratch/run_short_soak.py` | `0` | **PARTIAL**: `5` cycles, `250.72s`, `35/35` HTTP 200 OK, `0` errors, `0` 429s, `0` crashes (overnight soak not run in-session) | `docs/reality/evidence/soak_short_report.json` |
| **SBOM & Checksums** | `node scripts/gen-release-meta.mjs` + SHA-256 hash script | `0` | `887` SPDX packages (`sbom.spdx.json` `160,649` bytes, `SHA256SUMS.txt` `340` bytes) | `dist/release/sbom.spdx.json`, `dist/release/SHA256SUMS.txt` |

## Host Tooling & Data Limitations (Honest Record)
- `cargo-audit`, `cargo-deny`, `gitleaks`, `ktlint`, and `detekt` CLIs are not installed on this Windows host; Android lint runs via `:androidApp:lintDebug`, dependency inventory via SPDX 2.3, and secret scanning across tracked files + full Git history + `.git/config` via Python.
- Commercial Windows Authenticode signing certificate is absent on build host (`MarketPlus-v2.0.0-rc.1-windows-x64-setup.exe` is unsigned).
- Live IDX Broker Summary API (`docs/adr/ADR-007-idx-broker-summary-source.md`) and FX Economic Calendar remain `BLOCKED` pending commercial/user credentials.
