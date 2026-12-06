![Market Plus — Research with clarity: pastel multi-asset financial research workstation for Windows and Android](assets/github-banner.png)

# Market Plus

**Local-first multi-asset market intelligence and quantitative research workstation for Windows and Android.**

![Platform](https://img.shields.io/badge/platforms-Windows%20x64%20%7C%20Android%20arm64-3455A4)
![Stack](https://img.shields.io/badge/core-Rust%20%7C%20Tauri%202%20%7C%20KMP%20Compose-16734D)
![Mode](https://img.shields.io/badge/mode-Analysis%20%26%20Journal%20Only-16734D)

> Brand & repository preview assets: [`assets/branding/market-plus-banner.svg`](assets/branding/market-plus-banner.svg) · [`assets/branding/market-plus-banner.png`](assets/branding/market-plus-banner.png) · UI audit [`docs/ui-audit/AUDIT.md`](docs/ui-audit/AUDIT.md) · design tokens [`DESIGN.md`](DESIGN.md) · verification log [`docs/EVIDENCE.md`](docs/EVIDENCE.md).

## Download Market Plus

[Download the latest published builds (v2.2.0)](https://github.com/Adrian463588/market-plus/releases/tag/v2.2.0)

The **2.3.0 candidate** adds native launch icons and splash branding, provider-backed symbol search, and an IDX, crypto and FX screener for cached chart history. See the [Sprint 10 ledger](docs/EXECUTION_LEDGER.md#sprint-10--native-recovery-and-market-research) for validation and release status.

On the candidate, select IDX or Crypto to browse the KSEI share register or the Binance and Indodax spot catalogs. Search for `inco`, `antm`, `SHIBA`, `EUR/USD`, or `GOLDUSD` directly. Gold aliases resolve to the spot `XAUUSD` quote. Historical gold candles need a Twelve Data feed that covers XAU/USD. Market Plus shows the source of each quote.

> **Release Status (`v2.2.0` — GitHub `https://github.com/Adrian463588/market-plus`):**
> **Harness-v2 Alignment Release**: Unifies chart overlays on **MA20 / MA30 / MA45** + **Stoch(14,3)** + `macd_line`, enforces causal pattern-family mutual exclusion, adds instrument tick-rounding + `TP1 >= 1.0R` Hold/Watch downgrade (`is_watch_only`) + Wyckoff/CVD divergence context, loads drawings across all timeframes (`1m..1M`), adds `T/H/F/R` drawing shortcuts & `Show Plan` dashed overlay, populates live batch Watchlist/Markets row quotes, compacts status into one `DataStateChip`, organizes secondary tools under `More / Labs` (`labs.paperTrading: OFF`), and removes Android's fixed Research symbol chips in favor of global TopBar symbol search (`SymbolSearchSheet`). Verified across 20 live symbols (`0` failures), Playwright E2E (`1440px`/`1024px`), native Windows executable capture (`windows_native_terminal.png`), and physical Samsung `RRCN3008VYE` (`ADB_FATAL_COUNT=0`).

| Platform | Target Asset | OS / ABI Requirement | Signing & Integrity Status |
|---|---|---|---|
| **Windows** | `MarketPlus-v2.2.0-windows-x64-setup.exe` (NSIS, 4.21 MiB / `4,415,941` bytes) | Windows 10 22H2 / 11 (x64, WebView2) | **Unsigned** (no commercial Authenticode cert on build host) · SHA-256: `c2a909cf02f76255b9fab4a217e8ffab3284e523c4c30d79c40a5f14968c31b3` |
| **Android** | `MarketPlus-v2.2.0-android-arm64.apk` (26.28 MiB / `27,561,327` bytes, `versionCode 220`) | Android 10+ (API 29+, `arm64-v8a`) | **APK Signature Scheme v2 Verified** (local release keystore) · SHA-256: `c8ff314c8aaf73c846eebc3160a951a61b7ea60effee50d6588892abd511e938` |
| **Manifests** | `SHA256SUMS.txt` (`295` bytes) · `sbom.spdx.json` (`160,639` bytes) | — | Generated from built binaries & lockfiles (`887` SPDX packages · SHA-256: `c443d0d347cc393df5a18788b0b869ae369fe5e46fea711dc4a909eaac533c77`) |

---

## Project Overview

Market Plus unifies IDX equities, global cryptocurrencies, and reference FX research in a single deterministic Rust core shared across a **Windows Tauri 2 workstation** and an **Android Kotlin Multiplatform + Jetpack Compose** app via **UniFFI**.

- **Audiences**: Equity analysts, quantitative researchers, and independent developers.
- **Core Capabilities**: Multi-pane charting with TradingView Lightweight Charts, persistent time/price drawings, 20+ technical indicators (SMA/EMA/WMA/ALMA/KAMA/LSMA, Wilder RSI, MACD, Bollinger `%B`/squeeze, Supertrend, pivots) + safe expression evaluator, zero-repainting causal chart patterns (reversals, continuations, harmonics, Elliott & Wolfe Wave Point-5 `BUY`/`SELL` triangles), IDX financial statements/ratios/corporate actions (`div,split`)/WIB trading calendar/winsorized peer ranking/DCF/Comps/Bandarmology CSV flow, live crypto spot order-book/trade-derived CVD & perpetual OI/funding (`Option<f64>` honesty), intraday FX M5 setup & replay (`observed_spread_pips: Option<f64>`), immutable append-only SQLite `recommendation_log` + conservative same-candle evaluator + manual position notes, L2 logistic regression calibration, and honest local Ollama (`gemma4:e2b`) assistant (reports `Model Unavailable` with `abstain: true` when offline rather than canned prose).
- **Disclaimer & Limitations**: Strictly **analysis and Recommendation Journal tracking only**—zero real-money execution, zero paper trading bots, zero custody, and zero order routing (API keys containing trade/withdraw/order scopes are rejected). Live IDX Broker Summary & FX Economic Calendar endpoints without free public APIs remain **BLOCKED** pending user-supplied licensed keys or authorized CSV imports (`docs/adr/ADR-007-idx-broker-summary-source.md`). Crypto feeds use Binance Vision (`data-api.binance.vision`) with automatic labeled fallback to Gate.io Spot (`api.gateio.ws/api/v4/spot/*`) when ISP DNS filters block primary venues (`docs/reality/REALITY_MATRIX.md`).

---

## Screen Menu & Runtime Screenshots

Actual runtime captures from the built desktop UI bundle (`tests/e2e/desktop-ui.mjs`) and the signed Android release APK running on physical Android hardware (`RRCN3008VYE`):

| Native Windows Chart-First Terminal | Android Chart (`BMRI` Live/Delayed) | Android Crypto (`XRPUSDT` `1h` + Drawing) | Android FX (`AUDJPY`) |
|---|---|---|---|
| ![Native Windows Terminal](docs/reality/evidence/windows_native_terminal.png) | ![Android BMRI Chart](docs/reality/evidence/dd_android_chart_bmri.png) | ![Android XRPUSDT Drawing](docs/reality/evidence/dd_android_drawing.png) | ![Android AUDJPY Chart](docs/reality/evidence/dd_android_chart_audjpy.png) |
| **Native Windows Terminal** — Batch live Watchlist quotes, `CACHED` DataStateChip, `MA20/30/45`, 10-tool drawing rail (`T/H/F/R`), `ANALYSIS-SPEC §6` Signal Inspector | **IDX (`BMRI`) Interactive Chart** — TopBar symbol switcher, right price axis, latest price pill, `MA20/30/45` & Wolfe markers | **`XRPUSDT 1h` + Cross-Timeframe Trendline** — Visible across `4h` & SQLite restarts (`2 -> 2`), explicit Draw Mode handles | **FX (`AUDJPY`)** — Zero cross-symbol drawing bleed, Yahoo intraday range clamp |

| Desktop Workstation (Light) | Desktop Workstation (Dark) |
|---|---|
| ![Desktop Markets Overview Light](docs/screenshots/desktop/desktop-markets.png) | ![Desktop Dark Mode](docs/screenshots/desktop/desktop-markets-dark.png) |
| **Markets Overview & Onboarding** — Pastel Bento Grid, provider status, authorized IDX import | **Dark Theme** — `#111827`/`#1B2535` surface parity & persistent `SIMULATED ONLY` badge |

| Desktop Historical Test | Desktop Recommendation Journal |
|---|---|
| ![Desktop Historical Test](docs/screenshots/desktop/desktop-backtest.png) | ![Desktop Recommendation Journal](docs/screenshots/desktop/desktop-journal.png) |
| **Walk-Forward Historical Test** — IS/OOS separation, IDX lot/tick rules, Markdown/CSV export | **Recommendation Journal** — Track Record (Hit Rate, Expectancy R), immutable logs, and manual notes |

| Android Research (LTCUSDT Live) | Android Research (EUR/USD M5) | Android Recommendation Journal | Android Settings & Provider Check |
|---|---|---|---|
| ![Android LTCUSDT](docs/reality/evidence/device_ltcusdt.png) | ![Android EURUSD M5](docs/reality/evidence/device_eurusd.png) | ![Android Journal](docs/reality/evidence/device_journal.png) | ![Android Settings](docs/reality/evidence/device_settings.png) |
| **LTCUSDT Live Flow** — `spot_venue` provenance, Wyckoff phase, Entry/SL/TP | **EUR/USD M5 Live** — 5dp pricing, `Spread N/A on public M5` honesty | **Recommendation Journal** — Append-only signals + conservative R evaluation | **Provider Health** — Per-provider `Test` checks & Keystore read-only keys |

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

SQLite WAL persistence (`migrations/0001_initial_schema.sql` through `migrations/0004_recommendation_journal.sql`) enforces canonical composite keys (`venue:symbol:asset_class:quote`), UTC epoch millisecond timestamps, explicit revision/as-of visibility (`available_ts <= decision_ts`), and append-only triggers on recommendations. See [DATABASE.md](DATABASE.md).

```mermaid
erDiagram
  INSTRUMENT ||--o{ BAR : has
  INSTRUMENT ||--o{ FILING : publishes
  FILING ||--o{ FACT : contains
  INSTRUMENT ||--o{ BROKER_FLOW : records
  INSTRUMENT ||--o{ SIGNAL : generates
  SIGNAL ||--o{ SIGNAL_EVIDENCE : cites
  SIGNAL ||--o{ RECOMMENDATION_LOG : journals
  RECOMMENDATION_LOG ||--o| RECOMMENDATION_EVAL : evaluates
  INSTRUMENT ||--o{ MANUAL_POSITION : tracks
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
  Research --> HistoricalTest["Walk-Forward Historical Test"]
  HistoricalTest --> Journal["Immutable Recommendation Journal"]
  Journal --> Export["Export MD / HTML / CSV / Encrypted Bundle"]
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
