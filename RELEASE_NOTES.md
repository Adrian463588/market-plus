# Market Plus v2.0.0-rc.1 — Pre-Release (`https://github.com/Adrian463588/market-plus`)

## Highlights
Market Plus `v2.0.0-rc.1` transitions Market Plus into a strictly real-data, analysis-only market research workstation and Recommendation Journal, verified across Windows Desktop and physical Android hardware (`RRCN3008VYE`):
- **Real-or-Nothing Data Honesty**:
  - **Crypto**: Primary Binance Vision (`data-api.binance.vision`) with automatic labeled fallback to Gate.io Spot (`api.gateio.ws/api/v4/spot/*`), 5s connect / >=15s request timeouts + 3-attempt jittered retry + 60s rate budgets, trade-derived nullable `cvd_net: Option<f64>`, nullable Gate.io perpetual OI/funding/LSR/liquidations (`Option<f64>`), and forward SQLite L2 snapshots.
  - **IDX Equities**: Official WIB trading hours & 2026 holiday calendar (`idx_calendar.rs`), BEI tick/lot rules, Yahoo `events=div,split` corporate actions, strict filing timestamp parsing, `BBCA` & `TLKM` live verification, and honest `BLOCKED` status + `docs/adr/ADR-007-idx-broker-summary-source.md` for live IDX Broker Summary without paid license.
  - **Forex M5**: Twelve Data FX adapter (`twelvedata_api_key`), 5dp non-JPY FX precision, `VolumeKind::Unavailable` for zero-volume/ECB rates, and honest nullable `observed_spread_pips` (`Spread N/A on public M5` on Yahoo charts).
- **Retire Simulation & Launch Immutable Recommendation Journal**:
  - Removed all `Paper Mode`, `Paper Portfolio`, `Kill Switch`, and paper-order execution UI/IPC/FFI surfaces and enforced read-only API keys (`validate_readonly_provider_key` rejects trade/withdraw keys).
  - Added forward-only migration `0004_recommendation_journal.sql` preserving all `v3` data, append-only `recommendation_log` triggers, conservative same-candle SL+TP (`-1.0R`) evaluator, Track Record summary (`Hit Rate %`, `Expectancy R`), and optional `ManualPosition` logger.
- **WorkManager, Auto-Refresh Scheduler & Honest AI**:
  - Added `MarketRefreshWorker` (Android WorkManager 15m Wi-Fi/battery-safe refresh), Android Keystore AES/GCM storage for read-only provider keys, Desktop Auto-Refresh Scheduler (`Off`/`5m`/`15m`), per-provider `Test Connection` controls, cached-stale cold-start banners, and `AI Model Unavailable` (`abstain: true`) reporting instead of canned fallback text.

## Included Release Artifacts (`dist/release/`)
- `MarketPlus-v2.0.0-rc.1-windows-x64-setup.exe` (`4,343,643` bytes / `4.14 MiB`) — Windows NSIS installer (unsigned; SHA-256 `1235a793697686ef848defcb00184e507a8d396464e80fddc6dd228663901067`).
- `MarketPlus-v2.0.0-rc.1-android-arm64.apk` (`27,004,271` bytes / `25.75 MiB`, `versionCode 200`) — Android `arm64-v8a` release APK (APK Signature Scheme v2 verified; SHA-256 `f4259a9a38cc75e0adaf98d043fad9ed2a9662d6abe39885c618d12c58f7bd52`; verified on `RRCN3008VYE` with `ADB_FATAL_COUNT=0`).
- `SHA256SUMS.txt` (`340` bytes) & `sbom.spdx.json` (`160,649` bytes, `887` SPDX packages, SHA-256 `abed00d339e4121abba59c235bdff4a8c56de16427d54a2dec46036ab92ebfc7`).

## Honest Known Limitations & Status Disclosures (`v2.0.0-rc.1`)
- **Analysis Only**: Zero real-money or paper brokerage execution exists in the application.
- **BLOCKED Feeds Without Paid License**: Live IDX Broker Summary API (see [ADR-007](docs/adr/ADR-007-idx-broker-summary-source.md); authorized CSV import supported) and commercial Forex Economic Calendar remain **BLOCKED** pending user-supplied licensed keys.
- **Soak Coverage (`PARTIAL`)**: Verified 5-cycle ~4-minute multi-endpoint live soak (`35/35` HTTP 200 OK, `0` errors, `0` HTTP 429s in `docs/reality/evidence/soak_short_report.json`); full multi-hour overnight / full-IDX-session soak was not run inside this session.
- **Windows Signing**: Windows Authenticode commercial certificate is not configured on the build host (NSIS installer is unsigned; Android APK is v2-signed).
