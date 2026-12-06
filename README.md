![Market Plus — Research with clarity: pastel multi-asset financial research workstation for Windows and Android](assets/github-banner.png)

# Market Plus

**Local-first multi-asset market intelligence and quantitative research workstation for Windows and Android.**

![Platform](https://img.shields.io/badge/platforms-Windows%20x64%20%7C%20Android%20arm64-3455A4)
![Stack](https://img.shields.io/badge/core-Rust%20%7C%20Tauri%202%20%7C%20KMP%20Compose-16734D)
![Mode](https://img.shields.io/badge/execution-Research%20%26%20SIMULATED%20Only-53647A)

> Brand & repository preview assets: [`assets/branding/market-plus-banner.svg`](assets/branding/market-plus-banner.svg) · [`assets/branding/market-plus-banner.png`](assets/branding/market-plus-banner.png) · social preview card [`assets/github-social-preview.png`](assets/github-social-preview.png) · governance logs [`docs/DATA_SOURCES.md`](docs/DATA_SOURCES.md), [`docs/EVIDENCE.md`](docs/EVIDENCE.md), [`docs/SKILLS_LOCK.md`](docs/SKILLS_LOCK.md).

## Download Market Plus

> **Release Status (`v1.2.2` Public Release — GitHub `https://github.com/Adrian463588/market-plus`):**
> Verified `v1.2.2` installers, full causal indicators (`MA7`/`MA30`/`MA50`/`MACD`/`Bollinger`/`Volume`/`Fibonacci`), structural/continuation (incl. `Symmetrical Triangle`)/harmonic (with PRZ bounds)/Elliott/Wolfe Wave `BUY`/`SELL` Point-5 signals + `1-3-5` / `2-4` dashed channels, scannable Android `MetricTile` cards, synced Signal Inspector/Summary, and live multi-asset acceptance outputs have been built, verified, and published cleanly (see [`docs/EVIDENCE.md`](docs/EVIDENCE.md) & [`docs/LIVE_ACCEPTANCE_REPORT.md`](docs/LIVE_ACCEPTANCE_REPORT.md)).

| Platform | Target Asset | OS / ABI Requirement | Signing & Integrity Status |
|---|---|---|---|
| **Windows** | `MarketPlus-v1.2.2-windows-x64-setup.exe` (NSIS, 4.08 MiB / `4,277,763` bytes) | Windows 10 22H2 / 11 (x64, WebView2) | **Unsigned** (no commercial Authenticode cert on build host) · SHA-256: `fd11acd608ff2f93c97393b8c43fffa2298dee90bdaab9845b19c9daa6e9f3ac` |
| **Android** | `MarketPlus-v1.2.2-android-arm64.apk` (24.44 MiB / `25,624,744` bytes, `versionCode 122`) | Android 10+ (API 29+, `arm64-v8a`) | **APK Signature Scheme v2 Verified** (local release keystore) · SHA-256: `82c456a6916741c7c4a78c66d162f98e23f2717de92269d7a79186bb25079c63` |
| **Manifests** | `SHA256SUMS.txt` · `sbom.spdx.json` | — | Generated from built binaries & lockfiles (887 SPDX packages · SHA-256: `d998d6f76cc23586f9adf0f1b0aa2b8c713ad017ad92568f4b9a10ff8dbc9001`) |

---

## Project Overview

Market Plus unifies IDX equities, global cryptocurrencies, and reference FX research in a single deterministic Rust core shared across a **Windows Tauri 2 workstation** and an **Android Kotlin Multiplatform + Jetpack Compose** app via **UniFFI**.

- **Audiences**: Equity analysts, quantitative researchers, and independent developers.
- **Core Capabilities**: Multi-pane charting with TradingView Lightweight Charts, persistent time/price drawings, 20+ technical indicators (including ALMA, KAMA, LSMA, Supertrend, Bollinger `%B`/squeeze, and Classic/Fibonacci/Camarilla/Woodie pivots) + safe custom expression evaluator, zero-repainting causal chart patterns, IDX financial statements/ratios/banking LDR & CASA/winsorized peer ranking/DCF/Comps/Bandarmology skew + 5/10/20-day event studies, live public crypto order-book depth/imbalance, immutable append-only SQLite signal audit triggers, configurable alert rules, walk-forward backtesting with IDX lot/tick rules, `SIMULATED` paper portfolio with kill switch, L2 logistic regression calibration, and grounded local AI explanations via Ollama (`gemma4:e2b`).
- **Disclaimer & Limitations**: Strictly **research and paper trading (`SIMULATED`) only**—zero real-money execution, custody, or live order endpoints exist. Paid IDX Broker Summary / OANDA live APIs are entitlement-gated on user-owned OS vault credentials or authorized CSV/JSON imports. In the local test environment, `api.exchange.coinbase.com` and `fapi.binance.com` are filtered at the ISP TLS layer, so public crypto history/depth uses `data-api.binance.vision`.

---

## Screen Menu & Runtime Screenshots

Actual runtime captures from the built desktop UI bundle (`tests/e2e/desktop-ui.mjs`) and the signed Android release APK running on physical Android hardware (`RRCN3008VYE`):

| Desktop Workstation (Light) | Desktop Workstation (Dark) |
|---|---|
| ![Desktop Markets Overview Light](docs/screenshots/desktop/desktop-markets.png) | ![Desktop Dark Mode](docs/screenshots/desktop/desktop-markets-dark.png) |
| **Markets Overview & Onboarding** — Pastel Bento Grid, provider status, authorized IDX import | **Dark Theme** — `#111827`/`#1B2535` surface parity & persistent `SIMULATED ONLY` badge |

| Desktop Backtest Lab | Desktop Paper Portfolio |
|---|---|
| ![Desktop Walk-Forward Backtest Lab](docs/screenshots/desktop/desktop-backtest.png) | ![Desktop Paper Portfolio](docs/screenshots/desktop/desktop-paper.png) |
| **Walk-Forward Backtest Lab** — IS/OOS separation, IDX lot/tick rules, Markdown/CSV export | **Paper Portfolio (`SIMULATED`)** — Double-entry ledger, risk caps, and Kill Switch |

| Android Markets | Android Chart | Android Research | Android Paper Portfolio |
|---|---|---|---|
| ![Android Markets](docs/screenshots/android/android-markets.png) | ![Android Chart](docs/screenshots/android/android-chart.png) | ![Android Research](docs/screenshots/android/android-research.png) | ![Android Portfolio](docs/screenshots/android/android-portfolio.png) |
| **Markets** — Rust SQLite watchlist | **Touch Chart** — 120 live BTCUSDT bars | **Research** — Deterministic signal + RAM check | **Portfolio** — `SIMULATED` ledger & Kill Switch |

| Android Live BBCA | Android Live LTCUSDT Flow | Android Live BNBUSDT Flow | Android Live USD/JPY M5 | Android Live Chart Overlay |
|---|---|---|---|---|
| ![Android Live BBCA](docs/screenshots/android/live-bbca.png) | ![Android Live LTCUSDT](docs/screenshots/android/live-ltc.png) | ![Android Live BNBUSDT](docs/screenshots/android/live-bnb.png) | ![Android Live USDJPY M5](docs/screenshots/android/live-usdjpy.png) | ![Android Live Chart](docs/screenshots/android/live-chart.png) |
| **IDX BBCA Live** — 476 bars (`2026-12-04`), fundamentals & tick targets | **LTCUSDT Live Flow** — CVD, Gate.io OI, Accumulation/Distribution zones | **BNBUSDT Live Flow** — L2 imbalance, Wyckoff phase, setup | **USD/JPY M5 Live** — 1,416 M5 bars, pip targets & causal replay | **Live Chart Overlay** — MA7/30/50 + green BUY / red SELL Wolfe P5 triangles |

> Editable FigCraft wireframes and high-fidelity design frames are archived separately under [`design/figcraft/`](design/figcraft/) and [`design/exports/`](design/exports/). See [`docs/LIVE_ACCEPTANCE_REPORT.md`](docs/LIVE_ACCEPTANCE_REPORT.md) for full real-data acceptance outputs.

---

## Framework & Architecture

Market Plus follows a **Modular Monolith** with strict inward dependency rules (`ARCHITECTURE.md`). Rust owns all domain logic, calculations, and persistence; platform shells remain thin adapters.

```mermaid
flowchart TD
  Feeds["Authorized Feeds & CSV/JSON (Binance, Frankfurter, CoinGecko, IDX CSV)"] --> MD["crates/market-data (Adapters, Bounded EventBus, Gap Resync, Keyring)"]
  MD --> Store["crates/storage (SQLite WAL, Forward Migrations, FTS5, AES-256-GCM Export)"]
  Store --> App["crates/application (MarketPlusEngine Facade)"]
  Quant["crates/{indicators,patterns,fundamentals,flow,strategy,backtest,risk,ml}"] --> App
  AI["crates/retrieval (FTS5 Search, Prompt-Injection Guard, Ollama gemma4:e2b)"] --> App
  App --> IPC["apps/desktop/src-tauri (Tauri 2 Strict CSP IPC)"]
  App --> FFI["crates/ffi (UniFFI Kotlin Bindings)"]
  IPC --> DesktopUI["apps/desktop/ui (React 19 + TS + Lightweight Charts)"]
  FFI --> Mobile["apps/mobile/{shared,androidApp} (KMP + Jetpack Compose M3)"]
```

---

## Data Schema

SQLite WAL persistence (`migrations/0001_initial_schema.sql`, `migrations/0002_fts5_evidence.sql`) enforces canonical composite keys (`venue:symbol:asset_class:quote`), UTC epoch millisecond timestamps, explicit revision/as-of visibility (`available_ts <= decision_ts`), and canonical decimal string precision. See [DATABASE.md](DATABASE.md).

```mermaid
erDiagram
  INSTRUMENT ||--o{ BAR : has
  INSTRUMENT ||--o{ FILING : publishes
  FILING ||--o{ FACT : contains
  INSTRUMENT ||--o{ BROKER_FLOW : records
  INSTRUMENT ||--o{ SIGNAL : generates
  SIGNAL ||--o{ SIGNAL_EVIDENCE : cites
  INSTRUMENT ||--o{ DRAWING : annotates
  INSTRUMENT ||--o{ PAPER_ORDER : simulates
  PAPER_ORDER ||--o{ PAPER_FILL : settles
```

---

## User Flow

```mermaid
flowchart LR
  Launch["Onboarding & Provider Health"] --> Auth{"Public Feed or Key/CSV?"}
  Auth -- "Binance / Frankfurter" --> Markets["Markets Overview"]
  Auth -- "OS Vault / Authorized CSV" --> Markets
  Markets --> Chart["Chart Workspace & Drawings"]
  Chart --> Research["Fundamentals / IDX Flow / Patterns"]
  Research --> AI["Local AI (FTS5 + Ollama / Abstain)"]
  Research --> Backtest["Walk-Forward Backtest Lab"]
  Backtest --> Paper["SIMULATED Paper Portfolio & Kill Switch"]
  Paper --> Export["Export MD / HTML / CSV / Encrypted Bundle"]
```

---

## Technology Stack & Verified Versions

| Layer | Technology / Crate | Verified Version |
|---|---|---|
| Core Language | Rust (`rustc` / `cargo`) | `1.100.0` (Edition 2021) |
| Persistence | `rusqlite` (bundled SQLite + FTS5 + backup) | `0.32.1` |
| Quantitative & Security | `rust_decimal` `1.43.0`, `aes-gcm` `0.10.3`, `pbkdf2` `0.12.2`, `reqwest` `0.12.28` (`rustls`), `tokio` `1.54.1` | Lockfile pinned |
| Desktop Shell | Tauri `2.13.0` (`tauri-build` `2.8.0`) | `apps/desktop/src-tauri` |
| Desktop Frontend | React `19`, TypeScript `5.7+`, Vite `7.3`, TradingView `lightweight-charts` `5` | `apps/desktop/ui/package.json` |
| Mobile & FFI | Kotlin Multiplatform `2.1.10`, AGP `8.13.2`, Jetpack Compose BOM `2025.02.00`, `uniffi` `0.28.3`, `jna` `5.14.0` | `apps/mobile/gradle/libs.versions.toml` |
| Local AI | Ollama (`http://127.0.0.1:11434`, `gemma4:e2b` / `gemma4:e4b`) + Android `OnDeviceInferenceAdapter` | Local runtime |
| Design Tooling | ArtCraft FigCraft CLI | `0.19.0` |

---

## Installation & Build from Source

### Prerequisites
- Rust `1.100+` with `x86_64-pc-windows-msvc` and `aarch64-linux-android` targets
- Node.js `24+` & npm `11+`, WebView2 runtime, NSIS (`makensis`)
- JDK 21 (`JAVA_HOME`), Android SDK 35 & NDK 27 (`ANDROID_HOME`)
- Optional: Ollama running locally (`ollama pull gemma4:e2b`)

### Build Commands (Windows PowerShell)
```powershell
# 1. Rust core workspace check & tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. Desktop UI & Windows NSIS Setup EXE
cd apps/desktop/ui
npm ci; npm run lint; npx tsc --noEmit; npm run test; npm run build
cd ..
.\ui\node_modules\.bin\tauri.cmd build --bundles nsis

# 3. Android UniFFI cross-compile & APK build
.\scripts\build-android-ffi.ps1
cd apps/mobile
.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :androidApp:assembleDebug
```

- **Provider Keys**: Never stored in `.env` or SQLite; configure optional paid keys (`idx_licensed_api_key`, `oanda_v20_api_key`) in **Settings → OS Credential Vault**, or use public Binance/Frankfurter feeds and authorized IDX CSV/JSON import.
- **Offline Behavior**: Reads cached SQLite WAL bars, drawings, and FTS5 evidence offline; dependent live signals mark staleness cleanly without inventing prices.

---

## Testing & Reproducibility

- **Rust Workspace**: 33 unit, E2E journey, and Desktop-vs-Android UniFFI parity tests passing (`cargo test --workspace`), 0 clippy warnings (`-D warnings`).
- **Desktop UI**: ESLint, `tsc --noEmit`, Vitest (2/2 tests passing), Vite production bundle, and Playwright E2E (`tests/e2e/desktop-ui.mjs`) passing.
- **Android KMP**: `:shared:testDebugUnitTest`, `:androidApp:testDebugUnitTest`, `:androidApp:lintDebug`, `assembleRelease` (`apksigner` v2 verified), and physical device upgrade verification on `RRCN3008VYE` (`ADB_FATAL_COUNT=0`) passing.
- **Benchmarks & Security**: See [docs/BENCHMARKS.md](docs/BENCHMARKS.md) (10k-bar enriched indicator bundle p95 = `23.191 ms`; 10k-bar SQLite query p95 = `33.149 ms`; 5y backtest p95 = `77.322 ms`) and [docs/SECURITY_AUDIT.md](docs/SECURITY_AUDIT.md).
- **Checklists & Attribution**: Feature verification ledger in [docs/FEATURE_CHECKLIST.md](docs/FEATURE_CHECKLIST.md), release gates in [docs/SKILLS_AND_RELEASE.md](docs/SKILLS_AND_RELEASE.md), and Clean-Room Architecture Study & Adoption Ledger in [referencesRepo.md](referencesRepo.md). Code license pending owner final selection (Apache-2.0 candidate); third-party data and model terms remain separate.
- **Execution Ledger**: Full Sprint 0–9 traceability, commits, and external blockers in [docs/EXECUTION_LEDGER.md](docs/EXECUTION_LEDGER.md).

---

## Author

**Adrian Syah Abidin**
Software Engineering · Quantitative Technology · AI Engineering
Portfolio: https://adriansyahabidin.vercel.app/
