# Market Plus — Security Audit & Verification Summary (`v2.4.0`)

Audited on `2026-12-06` against `ADR-006`, `ADR-007`, and `QUALITY.md`.

## Automated Static & Runtime Checks
| Control | Verification | Result |
|---|---|---|
| Credential & token isolation | Full scan across `git ls-files`, `git log --all -p`, and `.git/config` for tokens/keys (`ghp_`, `github_pat_`, `AKIA`, `BEGIN PRIVATE KEY`, keystore passwords); `OsSecretStore` (`keyring`) + `AndroidKeystoreSecrets` (AES/GCM) + `EncryptedExportEnvelope` exclusion check | **0 matches** in repository/history; secrets excluded from SQLite & encrypted bundles. *(Advisory: rotate any token ever shared outside git.)* |
| Analysis-only & read-only key enforcement | Paper order/portfolio/kill-switch execution surfaces retired from Tauri IPC, UniFFI FFI, Desktop & Mobile UI; `validate_readonly_provider_key` enforces read-only keys (rejects `trade`/`withdraw`/`transfer`/`order`/`margin`/`execute`) | **PASS** — zero real-money execution, zero order routing, zero custody |
| Desktop WebView CSP & Capabilities | Inspected `apps/desktop/src-tauri/tauri.conf.json` & `capabilities/default.json` | Strict `default-src 'self'`, `script-src 'self'`, `core:default` only |
| Prompt-injection & citation/numeric guard | Unit tests in `crates/retrieval` (`prompt_injection_sanitized_and_unknown_evidence_rejected`, `empty_evidence_forces_abstain_without_llm_call`, `numeric_traceability_rejects_invented_numbers_and_unavailable_abstains`) | **PASS** — directives redacted, unknown IDs/numbers rejected, offline/empty abstains |
| File import bounds & extension check | `IdxAdapter::read_authorized_file` in `crates/market-data` | **PASS** — rejects `> 25 MB` and non-`.csv`/`.json` files |
| Immutable signal & recommendation audit triggers | `migrations/0003_immutable_signal_triggers.sql` + `migrations/0004_recommendation_journal.sql` (`recommendation_log` update/delete triggers) | **PASS** — SQLite triggers block signal/recommendation mutation (`v3_to_v4_migration_preserves_existing_data`) |
| TLS Verification & Security Hardening | `crates/market-data` enforces `reqwest` `rustls-tls` (`webpki-roots`), `connect_timeout(5s)`, `timeout(>=15s)`, 60s sliding rate budget | **PASS** — TLS certificate verification always enabled |
| Invalid HTTP 401 & rate-limit recovery | `crates/application/tests/reconciliation_and_recovery.rs` (`readonly_key_validation_and_rate_budget_recovery`, `invalid_provider_key_http_401_and_offline_preserve_cached_sqlite_state`) | **PASS** — rejects `401`/offline cleanly, throttles & recovers 60s budget, preserves SQLite bars/drawings/journal |
| Supply chain SBOM | Generated SPDX 2.3 SBOM from `Cargo.lock`, `package-lock.json`, and Gradle release dependencies | **984 packages** cataloged in `dist/release/sbom.spdx.json` (`211,041` bytes) |
| Signing & advisory audit caveats | `apksigner verify` on `MarketPlus-v2.4.0-android-arm64.apk` (`versionCode 240`, signer `e30a28bda8...`); Windows Authenticode check; `secret_scan.py` & `no-mock-guard.sh` | Android APK v2 **VERIFIED** (`1` signer); Windows EXE **UNSIGNED** (no commercial cert); `cargo-audit`, `cargo-deny`, `gitleaks`, `ktlint`, `detekt` CLIs absent locally (`secret_scan.py`, Gradle lint & `clippy` used) |

## Remaining Security / Release Gates
1. **Windows Authenticode Code Signing**: Commercial EV/OV certificate required before public Windows distribution.
2. **Licensed Provider Credentials**: IDX Broker Summary API (`ADR-007`) and commercial FX Economic Calendar require user-supplied licensed keys.
