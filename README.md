![Market Plus — multi-asset financial research workstation for Windows and Android](assets/github-banner.png)

# Market Plus

Market Plus is a local-first market intelligence, quantitative research, and recommendation journal workstation for Windows and Android. Latest published release: [`v2.6.0`](https://github.com/Adrian463588/market-plus/releases/tag/v2.6.0) (`versionCode 260` on Android).

## 1. What Market Plus is

Market Plus combines multi-asset price charting, technical and fundamental analysis, order-flow inspection, walk-forward strategy testing, and an append-only recommendation journal in one offline-capable desktop and mobile tool. A shared Rust engine performs all math and stores data locally in SQLite WAL, while platform interfaces render charts natively on Windows (Tauri 2 + React + TradingView Lightweight Charts) and Android (Kotlin Multiplatform + Jetpack Compose).

Market Plus never places orders, holds funds, or connects to brokerage execution accounts. Every API key validator rejects keys containing trade, withdrawal, or transfer permissions.

## 2. Who it is for

- Retail traders and investors studying Indonesian equities (IDX), crypto spot pairs, or reference FX rates on both laptop and phone.
- Undergraduate and graduate computer science or finance students inspecting clean Rust financial algorithms, SQLite migrations, UniFFI bindings, and deterministic testing.
- Quantitative researchers who need causal indicator evaluation, point-in-time database queries (`available_ts <= decision_ts`), and reproducible walk-forward backtests without silent lookahead bias.

## 3. What problems it solves

- Splits research across fewer apps: view charts, draw trendlines that survive restarts, read valuation multiples or broker concentration, and check recent headlines in one workspace.
- Separates verified observations from unavailable or estimated data: missing fields stay explicit (`N/A` or `Spread N/A on public M5`), delayed feeds show freshness labels, and AI summaries abstain when evidence is absent.
- Preserves an honest track record: logged setups sit in an immutable SQLite `recommendation_log` evaluated conservatively against subsequent bars instead of editable screenshots.

## 4. Key capabilities

- Interactive multi-timeframe charts (`1m` to `1M`) with 10 drawing tools (`Trendline`, `Horizontal line`, `Ray`, `Vertical line`, `Parallel channel`, `Fibonacci`, `Rectangle`, `Brush`, `Price measure`, `Crosshair/Select`), magnet snap, undo/redo, hide/show, lock/unlock, and UTC persistence across restarts.
- Over 20 technical indicators (SMA, EMA, WMA, ALMA, KAMA, LSMA, Wilder RSI, MACD, Stochastic `%K/%D`, Bollinger `%B`, Keltner Channel, Supertrend, ADX, Ichimoku, OBV, ATR, pivots, Fibonacci retracements, session VWAP, volume profile) plus causal zero-repainting patterns.
- IDX financial filing import, ratio math (`P/E`, `P/B`, `ROE`, margins), peer comparisons, DCF valuation, and authorized broker-flow concentration (`HHI` and top-N skew).
- Crypto spot market microstructure (`aggTrades` Cumulative Volume Delta, sequence-checked Level 2 depth, bid/ask imbalance) and optional Gate.io perpetual stats.
- Causal walk-forward backtester (declarative TOML/JSON strategies + `sma-cross`, `rsi-mean-reversion`, `donchian-breakout`, `buy-and-hold`), IDX T+2 cash settlement, ARA/ARB & zero-volume fill rejection, Deflated Sharpe parameter sweeps, and Python reference parity (`<= 0.1%`).
- Probabilistic 7D & 20D quantile forecasts (`q10` / `q50` / `q90`) in `crates/forecast`, gated against both `M0` naive empirical quantiles and `M1` EWMA Student-t baselines with 90% block-bootstrap CI checks, append-only SQLite `forecast_ledger`, and honest `"baseline, no edge detected"` fallback.
- `Ctrl/Cmd+K` ARIA `CommandBar` accepting symbol + mnemonic commands (`GP`, `DES`, `FC`, `BT`, `CMP`, `SCR`, `FA`, `N`, `AI`), persisted Pastel Bento grid workspace with keyboard reorder, multi-instrument comparison (`<= 4` symbols), RSS/Fear & Greed SQLite FTS5 storage, and local-only multi-role Ollama (`127.0.0.1:11434`) analysts validated for 100% numeric faithfulness.
- Bilingual inline `?` concept help panels across Desktop and Android giving both plain-language explanations and exact equations.

For detailed equations, assumptions, and limitations of every metric, read [docs/CONCEPTS_AND_FORMULAS.md](docs/CONCEPTS_AND_FORMULAS.md).

## 5. Screenshots and application previews

Runtime screenshots from the desktop workstation and the signed APK running on physical Android hardware (`Samsung Galaxy S20 Ultra`, `RRCN3008VYE`):

| Native Windows workstation | Android Chart (`BMRI`) | Android Crypto (`XRPUSDT` drawing) | Android FX (`AUDJPY`) |
|---|---|---|---|
| ![Native Windows Terminal](docs/reality/evidence/windows_native_terminal.png) | ![Android BMRI Chart](docs/reality/evidence/dd_android_chart_bmri.png) | ![Android XRPUSDT Drawing](docs/reality/evidence/dd_android_drawing.png) | ![Android AUDJPY Chart](docs/reality/evidence/dd_android_chart_audjpy.png) |
| Live watchlist quotes, `MA20/30/45`, drawing rail, Signal Inspector | Top-bar symbol picker, right price scale, indicators | Cross-timeframe UTC trendline persisted across restarts | Isolated per-symbol state, intraday FX range clamp |

| Desktop Markets (Light) | Desktop Markets (Dark) | Desktop Historical Test | Desktop Recommendation Journal |
|---|---|---|---|
| ![Desktop Markets Overview Light](docs/screenshots/desktop/desktop-markets.png) | ![Desktop Dark Mode](docs/screenshots/desktop/desktop-markets-dark.png) | ![Desktop Historical Test](docs/screenshots/desktop/desktop-backtest.png) | ![Desktop Recommendation Journal](docs/screenshots/desktop/desktop-journal.png) |

| Android LTCUSDT flow | Android EUR/USD M5 | Android Journal | Android Settings |
|---|---|---|---|
| ![Android LTCUSDT](docs/reality/evidence/device_ltcusdt.png) | ![Android EURUSD M5](docs/reality/evidence/device_eurusd.png) | ![Android Journal](docs/reality/evidence/device_journal.png) | ![Android Settings](docs/reality/evidence/device_settings.png) |

Additional design frames and icons live under [design/figcraft/](design/figcraft/) and [design/exports/](design/exports/).

## 6. Supported asset classes

- **Indonesian equities (IDX)**: Public KSEI registered share catalog, delayed/EOD Yahoo Finance bars (`.JK`) and fundamentals timeseries, WIB trading calendar, 100-share lot and IDX price tick normalization, and authorized `.csv`/`.json` import for corporate filings and broker summaries. Commercial IDX Broker Summary live APIs stay blocked unless user-owned licensed credentials are configured ([ADR-007](docs/adr/ADR-007-idx-broker-summary-source.md)).
- **International equities (where supported)**: Stocks resolvable through Yahoo Finance chart search and timeseries endpoints can be charted and analyzed with indicators, patterns, and walk-forward replay, subject to Yahoo public delay and availability.
- **Cryptocurrency**: Binance Vision Spot WebSocket (`data-api.binance.vision` / stream) and REST bars, executed `aggTrades`, and Level 2 depth, with automatic labeled fallback to Gate.io Spot (`api.gateio.ws`) when ISPs block Binance DNS, plus Indodax public spot and Gate.io perpetual futures stats.
- **Foreign exchange (FX)**: Frankfurter (European Central Bank daily reference closes without artificial intraday bars or volume), Yahoo Finance M5 and D1 bars, Gold API spot (`XAU/USD`), and optional read-only Twelve Data or OANDA v20 feeds via vault credentials. Commercial economic calendars stay blocked without paid credentials.

## 7. Architecture overview

Market Plus uses a modular monolith in Rust so desktop and Android share identical financial formulas, order-book sequence validation, and storage invariants. See [ARCHITECTURE.md](ARCHITECTURE.md) for sequence diagrams and ADRs.

```mermaid
flowchart TD
  Feeds["Public Feeds & Authorized CSV/JSON (Binance, Gate.io, Yahoo, Frankfurter, IDX CSV)"] --> MD["crates/market-data (Submodules: crypto, fx, idx, yahoo, indodax, news, events, secrets)"]
  MD --> Store["crates/storage (SQLite WAL, Migrations v1-v5, FTS5, AES-256-GCM Export)"]
  Store --> App["crates/application (MarketPlusEngine Facade)"]
  Quant["crates/{indicators,patterns,fundamentals,flow,strategy,backtest,risk,ml,forecast}"] --> App
  AI["crates/retrieval (FTS5 Search, Prompt Guard, Local Ollama / Abstain)"] --> App
  App --> IPC["apps/desktop/src-tauri (Tauri 2 Strict CSP IPC)"]
  App --> FFI["crates/ffi (UniFFI Kotlin Bindings)"]
  IPC --> DesktopUI["apps/desktop/ui (React 19 + TypeScript + Lightweight Charts)"]
  FFI --> Mobile["apps/mobile/{shared,androidApp} (KMP + Jetpack Compose Material 3)"]
```

## 8. Technology stack

| Layer | Technology | Pinned version / location |
|---|---|---|
| Core compute | Rust (`rustc` / `cargo`) | `1.100.0` (Edition 2021) |
| Storage | `rusqlite` (bundled SQLite + FTS5 + WAL) | `0.32.1`, [DATABASE.md](DATABASE.md) |
| Crypto, HTTP & math | `rust_decimal` `1.43.0`, `aes-gcm` `0.10.3`, `pbkdf2` `0.12.2`, `reqwest` `0.12.28` (`rustls`), `tokio` `1.54.1` | `Cargo.lock` |
| Desktop host & UI | Tauri `2.13.0`, React `19`, TypeScript `5.7+`, Vite `7.3`, `lightweight-charts` `5` | `apps/desktop/ui/package.json` |
| Mobile & FFI | Kotlin Multiplatform `2.1.10`, AGP `8.13.2`, Compose BOM `2025.02.00`, `uniffi` `0.28.3` | `apps/mobile/gradle/libs.versions.toml` |
| Local AI | Ollama (`http://127.0.0.1:11434`, `gemma4:e2b`) and Android `OnDeviceInferenceAdapter` | Optional local runtime |

## 9. Installation

Download verified release builds and checksums from [GitHub Releases](https://github.com/Adrian463588/market-plus/releases/tag/v2.6.0).

| Artifact (`v2.6.0`) | Target | Size | Verification notes |
|---|---|---:|---|
| `MarketPlus-v2.6.0-windows-x64-setup.exe` | Windows 10 22H2 / 11 (x64, WebView2) | 4.59 MiB (`4,815,524` B) | Unsigned NSIS installer; SHA-256 `eefab885bdbc1c7987c9078c8f189cc281c6fdee9c5d7eae804e88ea51d9eb6c` |
| `MarketPlus-v2.6.0-android-arm64-unsigned.apk` | Android 10+ (`arm64-v8a`, `versionCode 260`) | 35.61 MiB (`37,338,522` B) | Unsigned release APK (sign before sideloading); SHA-256 `27495a23521a21015e3699310749ca72c78515582964e0a990b15405120cccbc` |
| `sbom.spdx.json` | SPDX 2.3 dependency manifest | `207,200` B (`967` packages) | SHA-256 `51c5c733dc60be0247ceebde28e79f22fbb542546bf0624587b3e7b20f9b2bbd` |
| `SHA256SUMS.txt` | Digest manifest | `301` B | SHA-256 `7b10b82f434db8454efab488751ba28da12f763e3fc2eb021ec2db8b1090669f` |

## 10. Windows desktop setup

1. Ensure Microsoft Edge WebView2 Runtime is installed (included by default on Windows 11).
2. Download `MarketPlus-v2.5.0-windows-x64-setup.exe` and `SHA256SUMS.txt`, then confirm the file hash matches:
   ```powershell
   Get-FileHash .\MarketPlus-v2.5.0-windows-x64-setup.exe -Algorithm SHA256
   ```
3. Run the installer (`More info -> Run anyway` if SmartScreen flags the unsigned publisher) or run silently with `/S`.
4. Launch **Market Plus** from the Start Menu. Your database and settings live in your local user app-data directory, separate from any repository checkout.

## 11. Android installation

1. Download `MarketPlus-v2.5.0-android-arm64.apk` onto your phone or install via USB ADB:
   ```powershell
   adb -s <device-serial> install -r .\MarketPlus-v2.5.0-android-arm64.apk
   ```
2. Release APKs use APK Signature Scheme v2 signed by the release keystore. If you previously installed a local `assembleDebug` build, uninstall it before installing a release APK (`adb uninstall com.adriansyahabidin.marketplus`).

## 12. First-time configuration

- Open **Settings** on Windows or Android.
- All public feeds (`Binance Vision`, `Gate.io`, `Yahoo Finance`, `Frankfurter / ECB`, `KSEI`) work without API keys.
- If you own licensed read-only keys (`idx_licensed_api_key`, `twelvedata_api_key`, `oanda_v20_api_key`, `coingecko_api_key`), save them into Windows Credential Manager or Android Keystore from **Settings**. Keys with trade or withdrawal keywords are rejected automatically.
- To enable optional local narrative explanations on Windows, install Ollama, pull `gemma4:e2b`, and keep `http://127.0.0.1:11434` running locally.

## 13. Connecting real market data

- Crypto pairs stream live M1/interval klines over WebSocket on Windows Desktop (`Live stream` badge) with REST backfill on gaps, or fall back to Gate.io Spot if Binance is unreachable on your network.
- IDX equities fetch delayed/EOD candles and statements via Yahoo Finance and registered tickers via KSEI. For IDX files not on public endpoints, click **Import File** in Desktop to load authorized `.csv` or `.json` files (25 MB limit).
- All provider adapters enforce a 60-second sliding rate budget (`ProviderRateBudget`), 5-second connect / >=15-second request timeouts, TLS certificate checks (`rustls`), and local caching so temporary offline periods preserve saved bars.

## 14. Using charts and technical indicators

- Select any asset from the watchlist, search (`Ctrl+K` / `/` on desktop; symbol button on Android), or **Markets** tab.
- Switch intervals (`1m`, `5m`, `15m`, `30m`, `1h`, `4h`, `1d`, `1w`, `1mo`) and toggle overlays (`MA20`, `MA30`, `MA45`, `SMA/EMA`, Bollinger Bands, `VWAP`, `RSI(14)`, `MACD`, `Stoch(14,3)`).
- Activate drawing tools directly on canvas with mouse or touch, snap anchors to candle OHLC levels, hide/lock objects, and undo/redo edits. Drawings persist in SQLite keyed by UTC time and price.

## 15. Technical and fundamental analysis

- Technical signals combine deterministic trend alignment, momentum (`RSI`, `MACD`), volatility (`ATR`), and causal patterns (such as reversals, continuations, harmonics, and Wolfe Wave Point-5 markers) with explicit entry zones, invalidation/stop-loss, targets, and R multiples.
- Fundamental analysis calculates valuation ratios (`P/E`, `P/B`, `ROE`, net margin), banking ratios where filings provide fields, winsorized peer multiples, and DCF sensitivity. Missing balance-sheet items stay `N/A` rather than zero-filled.
- The **Historical Test** tab evaluates moving-average + momentum setups out-of-sample with transaction fees, slippage, and IDX lot/tick normalization. Click **?** beside any metric header for formulas and limitations.

## 16. Broker and market-flow analysis

- **IDX Flow**: Computes per-broker net rupiah value, gross-buy HHI concentration, top-3 and top-5 cohort skew, and foreign/domestic net breakdown from authorized CSV imports. Because IDX broker codes aggregate thousands of accounts, these metrics act as descriptive flow proxies and never identify beneficial owners.
- **Crypto Order Flow & Liquidity**: Computes spot `aggTrades` CVD, top-tier order-book bid/ask imbalance (`[-1, +1]`), spread in basis points, and Value Area / Point of Control (`VAL` / `POC` / `VAH`) zones alongside optional Gate.io perpetual OI and funding.

## 17. News and sentiment

Market Plus fetches public Yahoo Finance and CoinTelegraph RSS items plus Alternative.me Crypto Fear & Greed snapshots, stores deduplicated summaries in SQLite FTS5, and scores lexicon sentiment with uncertainty bounds. When zero headlines exist for a symbol (common for `.JK` tickers on Yahoo RSS), Market Plus reports an honest empty state and abstains from generated sentiment prose.

## 18. Data storage and privacy

- All bars, drawings, alerts, filings, news documents, and recommendations live locally in a single SQLite WAL database.
- `recommendation_log` has append-only database triggers (`migrations/0004_recommendation_journal.sql`) preventing retroactive alteration or deletion of past signal records.
- **Settings -> Export Encrypted Backup** encrypts watchlists, drawings, and journal notes with `AES-256-GCM` + `PBKDF2` passphrase derivation and strips all credential-vault API keys.

## 19. Security and limitations

- Strict analysis-only design: zero order execution, zero withdrawal endpoints, zero cloud upload of personal notes or API keys.
- Security controls are audited in [SECURITY.md](SECURITY.md) and [docs/SECURITY_AUDIT.md](docs/SECURITY_AUDIT.md).
- Known blockers documented honestly:
  - Commercial Windows Authenticode signing certificate is absent on the build host (EXE is unsigned).
  - Commercial live IDX Broker Summary API (`ADR-007`) and paid FX Economic Calendar require user-supplied licensed keys.

## 20. Development setup

Prerequisites on Windows:

- Rust `1.100+` (`x86_64-pc-windows-msvc`, `aarch64-linux-android`, `x86_64-linux-android` targets)
- Node.js `24+`, npm `11+`, Edge WebView2 Runtime, NSIS (`makensis`)
- JDK `21` (`JAVA_HOME`), Android SDK `35` and NDK `27` (`ANDROID_HOME`)

Build commands (Windows PowerShell):

```powershell
# 1. Rust workspace checks and tests
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. Desktop UI and Windows NSIS installer
cd apps/desktop/ui
npm ci; npm audit --omit=dev; npm run lint; npx tsc --noEmit; npm run test; npm run build
cd ..
.\ui\node_modules\.bin\tauri.cmd build --bundles nsis

# 3. Android UniFFI bindings and APK build
.\scripts\build-android-ffi.ps1
cd apps/mobile
.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :shared:lintDebug :androidApp:lintDebug :androidApp:assembleDebug
```

See [docs/USER_GUIDE.md](docs/USER_GUIDE.md) for daily workflow instructions.

## 21. Testing

Verification gates cover:

- `scripts/no-mock-guard.sh` ensuring zero fixture/demo markers in runtime source directories.
- All 14 Rust workspace crates (`cargo test --workspace`), live crypto CVD/depth reconciliation (`cvd_abs_diff = 0.0`, `imbalance_abs_diff = 0.0`), live WebSocket tick ingestion, `LIVE_REALITY_GATE=1` 20-symbol checks, HTTP `401`/offline recovery, and `--release` hardware benchmarks ([docs/BENCHMARKS.md](docs/BENCHMARKS.md)).
- Desktop `npm audit` (0 production and 0 dev vulnerabilities after Vitest 5 upgrade), ESLint, `tsc --noEmit`, Vitest unit tests, Vite bundle build, and Playwright checks across `1440px`, `1366px`, `1024px`, Light/Dark themes, and `reduced-motion: reduce`.
- Android unit tests, `:lintDebug`, `:lintVitalRelease`, `apksigner` v2 signature verification, and end-to-end instrumentation tests on physical **Samsung Galaxy S20 Ultra (`RRCN3008VYE`)** covering `1.0x`/`1.3x`/`2.0x` large-text scaling, landscape charts, drawing hide/show/restart persistence, `48.dp` targets, TalkBack semantics, and live Wi-Fi offline recovery.

Detailed per-command logs live in [docs/EVIDENCE.md](docs/EVIDENCE.md) and [docs/STATE.md](docs/STATE.md).

## 22. Troubleshooting

Common answers for SmartScreen unsigned binary warnings, Gate.io crypto fallback, empty `.JK` RSS headlines, offline Ollama abstention, HTTPS proxy `SSL_CERT_FILE`, and release/debug Android signature conflicts are covered in [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md).

## 23. Roadmap

Foundation Sprints `0` through `13` (`v2.5.0`) and Sprint 2 Quant Terminal (`v2.6.0`) are complete and archived under `openspec/changes/archive/sprint-2-quant-terminal/`. Full sprint traceability lives in [ROADMAP.md](ROADMAP.md) and [docs/EXECUTION_LEDGER.md](docs/EXECUTION_LEDGER.md).

## 24. Contributing

Follow [CONTRIBUTING.md](CONTRIBUTING.md) for branch workflow, Conventional Commits, crate boundaries, and required CI gates before submitting a Pull Request.

## 25. License

Repository source license selection is pending final owner notice (Apache-2.0 candidate); third-party data providers, Rust/npm/Gradle packages (cataloged in `sbom.spdx.json`), and local model weights remain subject to their own upstream licenses.

---

**Author**: Adrian Syah Abidin · [adriansyahabidin.vercel.app](https://adriansyahabidin.vercel.app/) · Attribution ledger: [referencesRepo.md](referencesRepo.md)
