# Market Plus — Quality Gate & Release Evidence Log (`v1.2.3`)

Every command listed below was executed directly on branch `feature/ui-refinement` (`v1.2.3`).

| Gate | Exact Command | Exit Code | Pass / Fail / Skip | Evidence / Artifact Path |
|---|---|---|---|---|
| **Rust Formatting** | `cargo fmt --all -- --check` | `0` | Clean (`0` diffs) | Workspace (`Cargo.toml`) |
| **Rust Linter** | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | `0` warnings / `0` errors | Workspace (`Cargo.toml`) |
| **Rust Unit, Property, Parity & E2E Tests** | `cargo test --workspace` | `0` | `39 passed / 0 failed / 0 skipped` | `crates/*/src/lib.rs`, `crates/application/tests/e2e_journeys.rs`, `crates/ffi/tests/parity.rs` |
| **Live Market API Acceptance Suite** | `cargo run -p market-plus-application --example live_acceptance_tests` | `0` | `4/4` live feeds passed (`BBCA.JK`, `LTCUSDT`, `BNBUSDT`, `USDJPY M5`) | `docs/LIVE_ACCEPTANCE_REPORT.md` |
| **Desktop ESLint** | `npm run lint` (`apps/desktop/ui`) | `0` | `0` errors / `0` warnings | `apps/desktop/ui/src/` |
| **Desktop TypeScript** | `npm run typecheck` (`tsc --noEmit`) | `0` | Clean (`0` errors) | `apps/desktop/ui/tsconfig.json` |
| **Desktop Unit Tests** | `npm run test` (`vitest run`) | `0` | `3 passed / 0 failed / 0 skipped` | `apps/desktop/ui/src/App.test.tsx` |
| **Desktop Web Bundle** | `npm run build` (`tsc -b && vite build`) | `0` | Built (`40` modules) | `apps/desktop/ui/dist/` |
| **Desktop E2E & After Visual Captures** | `node tests/e2e/desktop-ui.mjs` + `desktop_audit_capture.mjs after` | `0` | Passed (`1440px`, `1280px`, `1024px`, Light/Dark, `0` overflow) | `docs/ui-audit/after/desktop-*.png`, `docs/screenshots/desktop/*.png` |
| **Windows NSIS Installer Build** | `.\ui\node_modules\.bin\tauri.cmd build --bundles nsis` | `0` | `4,280,179` bytes (unsigned; SHA-256 `abdcd3860345b4b4a24bc254117b36dc3d7943de25f7161c2378ce3dfc432037`) | `dist/release/MarketPlus-v1.2.3-windows-x64-setup.exe` |
| **Android Unit Tests, Lint & Signed APK** | `.\gradlew.bat :shared:testDebugUnitTest :androidApp:testReleaseUnitTest :androidApp:lintDebug :androidApp:assembleRelease` | `0` | `BUILD SUCCESSFUL` (symbol isolation, `UiErrorMapper`, EN/ID, parity tests; `versionCode = 123`, `25,706,664` bytes) | `dist/release/MarketPlus-v1.2.3-android-arm64.apk` |
| **APK Signature Verification** | `apksigner.bat verify --verbose dist/release/MarketPlus-v1.2.3-android-arm64.apk` | `0` | APK Signature Scheme v2 verified (`1` signer) | `dist/release/MarketPlus-v1.2.3-android-arm64.apk` |
| **Physical Device E2E (`RRCN3008VYE`)** | `adb -s RRCN3008VYE install -r ...` + `android_audit_capture.py after` | `0` | Live Chart/BBCA/LTC/BNB/USDJPY + Dark + `1.3x` font scale + symbol-isolation assertion, `ADB_FATAL_COUNT=0` | `docs/ui-audit/after/android-*.png`, `docs/screenshots/android/live-*.png` |
| **WCAG 2.2 AA Contrast Audit** | `wcag_audit.py` across `tokens.css` & `Theme.kt` | `0` | All text pairs `4.59:1`–`15.53:1` (AA/AAA); `--mp-border-strong` `3.05:1` / `3.27:1` | `DESIGN.md` |
| **Full Repo & Git History Secret Scan** | Python scan of tracked files, `git log --all -p`, and `.git/config` | `0` | `0` leaked credentials or tokens | Git repository & `.git/config` |
| **SBOM & Checksums** | `node scripts/gen-release-meta.mjs` + SHA-256 script | `0` | `887` SPDX packages | `dist/release/sbom.spdx.json`, `dist/release/SHA256SUMS.txt` |

## Host Tooling Limitations (Honest Record)
- `cargo-audit`, `cargo-deny`, `gitleaks`, `ktlint`, and `detekt` CLIs are not installed on this Windows host; Android lint runs via Gradle `:androidApp:lintDebug`, dependency inventory via SPDX 2.3, and secret scanning across full Git history via Python.
- Commercial Windows Authenticode signing certificate is absent on build host (`MarketPlus-v1.2.3-windows-x64-setup.exe` is unsigned).
