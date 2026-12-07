# Market Plus — Security audit and verification summary (`v2.5.0`)

Audited on `2026-12-07` against `ADR-006`, `ADR-007`, and `QUALITY.md`.

## Automated static, dependency, and runtime checks

| Control | Verification | Result |
|---|---|---|
| Credential & token isolation | Scan across `305` tracked files, `.git/config`, and `8.52 MB` of `git log --all -p` (`secret_scan.py`) | **`0` secret findings**; keys live exclusively in Windows Credential Manager (`keyring`) or Android Keystore (`AES/GCM`) and stay excluded from SQLite & encrypted bundles |
| Desktop npm dependency audit | Upgraded `vitest` to `^5.1.2` in `apps/desktop/ui/package.json`; ran `npm ci`, `npm audit --omit=dev`, and `npm audit` | **`found 0 vulnerabilities`** in both production and full dev dependency trees (eliminates the three prior `@vitest/mocker` and `tinypool` advisories) |
| Analysis-only & read-only key enforcement | Paper trading/execution retired from all Tauri IPC, UniFFI FFI, Desktop & Mobile UI; `validate_readonly_provider_key` rejects `trade`/`withdraw`/`transfer`/`order`/`execute` | **PASS** — zero real-money execution, custody, or order routing |
| Desktop WebView CSP & capabilities | Inspected `apps/desktop/src-tauri/tauri.conf.json` & `capabilities/default.json` | Strict `default-src 'self'`, `script-src 'self'`, `core:default` only |
| Prompt-injection & citation/numeric guard | Unit tests in `crates/retrieval` | **PASS** — directives stripped, unknown evidence IDs & ungrounded numbers force abstention |
| File import bounds & extension check | `IdxAdapter::read_authorized_file` in `crates/market-data/src/idx.rs` | **PASS** — enforces 25 MB limit and `.csv`/`.json` extensions only |
| Immutable signal & recommendation audit triggers | `migrations/0003_immutable_signal_triggers.sql` & `migrations/0004_recommendation_journal.sql` | **PASS** — triggers block modification/deletion of journaled recommendations |
| TLS verification & HTTP recovery | `crates/market-data/src/secrets.rs` (`rustls-tls`, 5s connect, >=15s request timeout, `.no_proxy()` for loopback tests, 60s rate budget) | **PASS** — HTTP `401`/offline/rate-limit recovery preserves SQLite state (`reconciliation_and_recovery.rs`) |
| Supply chain SBOM | SPDX 2.3 SBOM from `Cargo.lock`, `package-lock.json`, and Gradle `releaseRuntimeClasspath` | **`966` SPDX packages** in `dist/release/sbom.spdx.json` (`206,989` B) |
| Signing & local CLI caveats | `apksigner verify` on `MarketPlus-v2.5.0-android-arm64.apk` (`versionCode 250`, signer `e30a28bda8...`); Windows EXE check; CLI availability | Android APK v2 **VERIFIED** (`1` signer); Windows EXE **UNSIGNED** (no commercial cert); `cargo-audit`, `cargo-deny`, `gitleaks`, `ktlint`, `detekt` absent locally (`secret_scan.py`, `no-mock-guard.sh`, `npm audit`, Gradle lint, and `cargo clippy -D warnings` substituted) |

## Remaining security and release gates

1. Provision a commercial Windows Authenticode EV/OV certificate to sign Windows installer binaries before broad public distribution.
2. User-supplied licensed credentials remain necessary for commercial IDX Broker Summary APIs (`ADR-007`) and paid FX Economic Calendar endpoints.
