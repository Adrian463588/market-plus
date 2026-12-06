# Market Plus v2.3.0 — General Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v2.3.0` (`versionCode 230` on Android) delivers native launcher branding, expanded KSEI/Binance/Indodax symbol catalogs, cached-history screening, real-time Binance WebSocket kline streaming, sourced RSS news sentiment provenance, Rust ML model evaluation cards, and verified large-text Android accessibility:
- **Live Crypto Streaming (`crates/market-data`, `crates/application`, `apps/desktop`)**:
  - Implemented `BinanceProvider::parse_stream_kline`, `stream_klines_to_channel`, reconnect backoff, and gap backfill (`stream_klines_with_backoff`) driving live `"market:kline-update"` chart events (`Live stream` indicator + 5s poll fallback).
  - Fixed `#[tauri::command] async fn start_crypto_stream` to run safely on Tauri's Tokio runtime and guarded `Handle::try_current()`.
- **Sourced News Provenance & Rust ML Model Card (`crates/storage`, `crates/application`, `crates/ffi`, `apps/desktop`, `apps/mobile`)**:
  - Ingests public Yahoo Finance & CoinTelegraph RSS headlines with `RFC2822`/`RFC3339` UTC timestamps, URLs, and SQLite FTS5 indexing (`StoredNewsSentiment`) for offline grounded AI fallback.
  - Surfaces calibrated L2 logistic regression `ModelCard` walk-forward metrics (`Purged`, Brier, LogLoss vs baseline, Balanced Accuracy) across Desktop (`Sentiment` & `Historical Test`) and Android (`Research`), keeping deterministic rules authoritative.
- **Native Branding, Provider Catalogs & Accessibility**:
  - Original candlestick-plus launcher icons & adaptive/round/monochrome Android assets (`versionCode 230`), SQLite security update (`RUSTSEC-2026-0459`), full KSEI (`980`+)/Binance (`562`+)/Indodax (`418`+) catalog browsing (`inco`, `antm`, `SHIBA`, `GOLDUSD -> XAUUSD`), cached-history Screener, synchronous initial SQLite load on Android startup, UniFFI `arm64-v8a` + `x86_64` bindings, and verified Android font scaling up to `2.0x`.

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v2.3.0-windows-x64-setup.exe` (`4,697,064` bytes / `4.48 MiB`) — Windows NSIS installer (unsigned; SHA-256 `b5d76e202ac5199324c89559d76deb1ca4d7e2bb871f25b36b5c887cbb1106cf`; verified installed launch outside repo & SQLite restart persistence).
- `MarketPlus-v2.3.0-android-arm64.apk` (`36,353,362` bytes / `34.67 MiB`, `versionCode 230`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `474f264d0ec6861987f46c43bd4af9d9eef680756688a414e57d44fc2a807101`; verified same-signature upgrade from `v2.2.0` on physical `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `sbom.spdx.json` (`211,041` bytes, `984` SPDX packages including Cargo, npm, and Gradle release dependencies; SHA-256 `9834da37cc86f8b97415666c482fd71257a79867386e63e5abec8a8a76af04c2`).
- `SHA256SUMS.txt` (`289` bytes; SHA-256 `08b71231adb6791d2786a2350e705cc251d027e6c4393fc359bb8996b6c27264`).

## Honest Known Limitations & Status Disclosures (`v2.3.0`)
- **Analysis Only**: Zero real-money or paper brokerage order execution (`labs.paperTrading` stays permanently OFF).
- **BLOCKED Paid Feeds**: Live IDX Broker Summary API ([ADR-007](docs/adr/ADR-007-idx-broker-summary-source.md); authorized CSV/JSON import supported) and commercial Forex Economic Calendar remain **BLOCKED** pending user-supplied licensed keys. Yahoo RSS returns `0` headlines for unindexed `.JK` tickers (`BBCA.JK`) and abstains honestly.
- **Windows Signing**: Windows Authenticode commercial certificate is absent on the build host (`MarketPlus-v2.3.0-windows-x64-setup.exe` is unsigned; Android APK is v2-signed).
