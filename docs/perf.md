# Market Plus Performance & Quality Baseline (`v2.2.0`)

Measured directly on the `v2.2.0` workspace and release binaries (Windows 11 x64 + Samsung `RRCN3008VYE` Android `arm64-v8a`):

| Area | Metric / Gate | Measured Result |
|---|---|---|
| **Indicator Engine (`crates/indicators`)** | `indicator_performance_10k_bars_under_50ms` (`10,000` OHLCV bars) | `< 50 ms` budget passed (`0.00s` crate test run) |
| **Rust Workspace (`cargo test --workspace`)** | Full 14-crate workspace + `e2e_journeys.rs` + `parity.rs` | `0` failed, `0` skipped (`parity.rs` `1.48s`) |
| **20-Symbol Live Reality Gate** | `LIVE_REALITY_GATE=1 cargo run --example daily_driver_acceptance` | `20` symbols verified, `0` failures (`sha256=2cbbb233...`) |
| **Desktop Vite Bundle (`apps/desktop/ui`)** | `npm run build` (`vite 7.3.8`, `41` modules) | `525.13 kB` JS (`159.01 kB` gzip) · `7.46 kB` CSS (`2.05 kB` gzip) · built in `1.45s` |
| **Desktop Unit & Playwright E2E** | Vitest (`App.test.tsx`) + `tests/e2e/desktop-ui.mjs` (`1440px` & `1024px`) | Vitest `4/4` (`1.30s`) · `0` horizontal overflow at `1440px`/`1024px` |
| **Native Windows Desktop (`target/release/market-plus-desktop.exe`)** | Launch + HWND visibility + Tauri NSIS installer (`v2.2.0`) | `1456x939` responding (`capture_ok: true`) · NSIS `4,415,941` bytes (`4.21 MiB`) |
| **Android Gradle & Release APK (`v2.2.0`, `versionCode 220`)** | `:shared:testDebugUnitTest :androidApp:testDebugUnitTest :androidApp:lintDebug :androidApp:assembleRelease` | `BUILD SUCCESSFUL` (`1m 44s`) · APK `27,561,327` bytes (`26.28 MiB`) |
| **Physical Android (`RRCN3008VYE`)** | Live `Markets`, `BMRI` Research (`D-02`), `XRPUSDT 1h -> 4h` draw (`AC-08`), `AUDJPY` zero bleed, force-stop restart persistence | `after_draw_count: 2` -> `4h: 2` -> `relaunch: 2` · `ADB_FATAL_COUNT=0` |
