# Market Plus — Quality Gate & Release Evidence Log (`v1.2.2`)

Every command listed below was executed directly against branch `feat/patterns-v122-governance` (merged into `main` for release `v1.2.2`).

| Gate | Exact Command | Exit Code | Pass / Fail / Skip | Evidence / Artifact Path |
|---|---|---|---|---|
| **Rust Formatting** | `cargo fmt --all -- --check` | `0` | Clean (`0` diffs) | Workspace (`Cargo.toml`) |
| **Rust Linter** | `cargo clippy --workspace --all-targets -- -D warnings` | `0` | `0` warnings / `0` errors | Workspace (`Cargo.toml`) |
| **Rust Unit, Property, Parity & E2E Tests** | `cargo test --workspace` | `0` | `39 passed / 0 failed / 0 skipped` | `crates/*/src/lib.rs`, `crates/application/tests/e2e_journeys.rs`, `crates/ffi/tests/parity.rs` |
| **Live Market API Acceptance Suite** | `cargo run -p market-plus-application --example live_acceptance_tests` | `0` | `4/4` live feeds passed (`BBCA.JK`, `LTCUSDT`, `BNBUSDT`, `USDJPY M5`) | `docs/LIVE_ACCEPTANCE_REPORT.md` |
| **Desktop ESLint** | `npm run lint` (`apps/desktop/ui`) | `0` | `0` errors / `0` warnings | `apps/desktop/ui/src/` |
| **Desktop TypeScript** | `npm run typecheck` (`tsc --noEmit`) | `0` | Clean (`0` errors) | `apps/desktop/ui/tsconfig.json` |
| **Desktop Unit Tests** | `npm run test` (`vitest run`) | `0` | `2 passed / 0 failed / 0 skipped` | `apps/desktop/ui/src/App.test.tsx` |
| **Desktop Web Bundle** | `npm run build` (`tsc -b && vite build`) | `0` | Built (`40` modules) | `apps/desktop/ui/dist/` |
| **Desktop E2E & Responsive/A11y** | `node tests/e2e/desktop-ui.mjs` | `0` | Passed (`1440px` & `1024px`, `0` overflow) | `docs/screenshots/desktop/*.png` |
| **Windows NSIS Installer Build** | `.\ui\node_modules\.bin\tauri.cmd build --bundles nsis` | `0` | `4,277,763` bytes (unsigned; SHA-256 `fd11acd608ff2f93c97393b8c43fffa2298dee90bdaab9845b19c9daa6e9f3ac`) | `dist/release/MarketPlus-v1.2.2-windows-x64-setup.exe` |
| **Android Native FFI (`arm64-v8a`)** | `.\scripts\build-android-ffi.ps1` | `0` | Built `libmarket_plus_ffi.so` + UniFFI bindings | `apps/mobile/shared/src/androidMain/` |
| **Android Unit Tests & Signed Release APK** | `.\gradlew.bat :shared:testDebugUnitTest :androidApp:testReleaseUnitTest :androidApp:assembleRelease` | `0` | `2` Gradle suites (`1 + 1 passed / 0 failed / 0 skipped`), `versionCode = 122`, `25,624,744` bytes | `dist/release/MarketPlus-v1.2.2-android-arm64.apk` |
| **APK Signature Verification** | `apksigner.bat verify --verbose dist/release/MarketPlus-v1.2.2-android-arm64.apk` | `0` | APK Signature Scheme v2 verified (`1` signer) | `dist/release/MarketPlus-v1.2.2-android-arm64.apk` |
| **Physical Device E2E (`RRCN3008VYE`)** | `adb -s RRCN3008VYE install -r ...` + `capture_android_v121.py` | `0` | `5/5` live captures, `ADB_FATAL_COUNT=0` | `docs/screenshots/android/live-*.png` |
| **Fixture Isolation Boundary Check** | Python scan verifying zero `tests/fixtures` / `.fixture.json` imports in `src/` | `0` | `0` violations | All `crates/*/src`, `apps/*/src` |
| **Full Repo & Git History Secret Scan** | Python scan of tracked files, `git log --all -p`, and `.git/config` | `0` | `0` leaked credentials or tokens | Git repository & `.git/config` |
| **SBOM & Checksums** | `node scripts/gen-release-meta.mjs` + SHA-256 script | `0` | `887` SPDX packages | `dist/release/sbom.spdx.json`, `dist/release/SHA256SUMS.txt` |

## Host Tooling Limitations (Honest Record)
- `cargo-audit`, `cargo-deny`, and `gitleaks` CLIs are not installed on this Windows host (`NOT_INSTALLED`); dependency inventory is captured in SPDX 2.3 (`dist/release/sbom.spdx.json`), secret scanning runs via Python across tracked files + full `git log --all -p`, and GitHub Actions CI (`ubuntu-latest` / `windows-latest`) provides cloud validation on `main`.
- Commercial Windows Authenticode signing certificate is not installed on this host (`MarketPlus-v1.2.2-windows-x64-setup.exe` is unsigned).
