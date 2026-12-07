# Market Plus v2.5.0 release notes

GitHub repository: `https://github.com/Adrian463588/market-plus`

## Highlights

Market Plus `v2.5.0` (`versionCode 250` on Android) resolves all desktop `npm audit` security advisories, cleans up oversized Rust, TypeScript, and Kotlin modules, adds inline plain-language plus formula-level concept help across desktop and Android, and rewrites project documentation with `blader/humanizer` (`v4.0.0`).

- **Security remediation (`apps/desktop/ui`)**: Upgraded `vitest` to `^5.1.2` (`package.json`, `package-lock.json`), eliminating the 3 dev-only `@vitest/mocker` and `tinypool` advisories. Both `npm audit --omit=dev` and `npm audit` report `0` vulnerabilities.
- **Modular architecture across Rust, Desktop, and Android**:
  - Split `crates/market-data/src/lib.rs` into focused modules (`events.rs`, `secrets.rs`, `crypto.rs`, `fx.rs`, `idx.rs`, `yahoo.rs`, `news.rs`, `indodax.rs`, `tests.rs`) without altering public exports.
  - Extracted `ScreenerPanel.tsx`, `BacktestPanel.tsx`, `JournalPanel.tsx`, and `SettingsPanel.tsx` from `App.tsx`, plus `CommonComponents.kt`, `DrawToolsSheet.kt`, `SymbolSearchSheet.kt`, and `ConceptHelpSheet.kt` from `MarketPlusMobileApp.kt`.
- **Dual-level concept help and documentation**:
  - Added accessible `?` concept dialogs on Desktop (`ConceptHelpButton.tsx`, `conceptGlossary.ts`) and `ModalBottomSheet` help chips (`RSI?`, `CVD / Depth?`, `Broker Summary?`, `Sentiment?`) on Android (`ConceptHelpSheet.kt`), verified live on Samsung Galaxy S20 Ultra (`RRCN3008VYE`).
  - Added [docs/CONCEPTS_AND_FORMULAS.md](docs/CONCEPTS_AND_FORMULAS.md), [docs/USER_GUIDE.md](docs/USER_GUIDE.md), and [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md), and rewrote `README.md`, `ARCHITECTURE.md`, `DATABASE.md`, `QUANT_AI.md`, `SECURITY.md`, `CONTRIBUTING.md`, and `ROADMAP.md`.

## Verified artifacts (`dist/release/`)

| Artifact | Size | SHA-256 | Notes |
|---|---:|---|---|
| `MarketPlus-v2.5.0-windows-x64-setup.exe` | `4,706,784` B (`4.49 MiB`) | `99d285f5bab784ec901bee937fe3cf750677ff7ed617d214263594d22d50b628` | Unsigned Windows NSIS installer; verified installed & launched outside repo |
| `MarketPlus-v2.5.0-android-arm64.apk` | `36,580,694` B (`34.89 MiB`) | `5254d53149ca1f09f76cf9a29ac7ae30f87f8863696a28586259b58b33cf849a` | Signed APK v2 (`versionCode 250`); verified on Samsung Galaxy S20 Ultra (`RRCN3008VYE`) |
| `sbom.spdx.json` | `206,989` B | `8a4f317ec6d8eddbd460dc121d45bddcb2c83c7054d7a397f4984b22ceea2c47` | SPDX 2.3 manifest covering `966` Cargo, npm, and Gradle runtime packages |
| `SHA256SUMS.txt` | `292` B | `bb1c476361266b68e58420220c8d1673d7d61057e33c8f3d355734b81c35066a` | Digest manifest matching all three release artifacts |

## Upgrade instructions

- **Windows**: Download `MarketPlus-v2.5.0-windows-x64-setup.exe`, verify SHA-256 against `SHA256SUMS.txt`, and run the installer (`More info -> Run anyway` if SmartScreen warns about an unsigned publisher).
- **Android**: Same-signature upgrade supported over `v2.3.0` / `v2.4.0` (`adb install -r MarketPlus-v2.5.0-android-arm64.apk`). Uninstall debug builds first if installing from a local `:assembleDebug` environment.

## Honest limitations and blockers

- **Analysis only**: Order execution, paper trading bots, and brokerage custody are disabled (`labs.paperTrading = OFF`).
- **Windows code signing**: Commercial Authenticode EV/OV certificate is absent on the build host, so `MarketPlus-v2.5.0-windows-x64-setup.exe` is unsigned.
- **Commercial data feeds**: Live IDX Broker Summary API (`docs/adr/ADR-007-idx-broker-summary-source.md`) and paid FX Economic Calendar remain `BLOCKED` without licensed user credentials. Yahoo RSS returns `0` headlines for unindexed `.JK` equities (`BBCA.JK`) and abstains honestly.
