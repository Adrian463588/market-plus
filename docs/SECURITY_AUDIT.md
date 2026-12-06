# Market Plus — Security Audit & Verification Summary

Audited on `2026-12-06` against `ADR-006` and `QUALITY.md`.

## Automated Static & Runtime Checks
| Control | Verification | Result |
|---|---|---|
| Credential isolation | Regex scan across `crates/`, `apps/desktop/`, `apps/mobile/` for AWS/OpenAI/private-key patterns; `OsSecretStore` (`keyring`) + `EncryptedExportEnvelope` exclusion check | **0 matches**; secrets excluded from SQLite & encrypted bundles |
| Zero live order routing | Scan of `crates/` for live exchange order endpoints; inspection of `crates/risk` | **0 matches**; `PaperBrokerEngine` strictly simulated (`simulated: true`) |
| Desktop WebView CSP & Capabilities | Inspected `apps/desktop/src-tauri/tauri.conf.json` & `capabilities/default.json` | Strict `default-src 'self'`, `script-src 'self'`, `core:default` only |
| Prompt-injection & citation guard | Unit tests in `crates/retrieval` (`prompt_injection_sanitized_and_unknown_evidence_rejected`, `empty_evidence_forces_abstain_without_llm_call`) | **PASS** — directives redacted, unknown IDs rejected, empty evidence abstains |
| File import bounds & extension check | `IdxAdapter::read_authorized_file` in `crates/market-data` | **PASS** — rejects `> 25 MB` and non-`.csv`/`.json` files |
| Immutable signal audit triggers | `migrations/0003_immutable_signal_triggers.sql` + `signal_audit_log_is_immutable_and_alert_rules_persist` | **PASS** — SQLite `BEFORE UPDATE`/`BEFORE DELETE` triggers block signal mutation |
| Supply chain SBOM | Generated SPDX 2.3 SBOM from `Cargo.lock` & `package-lock.json` | **887 packages** cataloged in `dist/release/sbom.spdx.json` |
| Signing & advisory audit caveats | `apksigner verify` on Android APK (`versionCode 101`); Windows Authenticode check; `cargo-audit` check | Android APK v2 **VERIFIED**; Windows EXE **UNSIGNED** (no commercial cert); `cargo-audit` CLI not installed locally (blocker noted) |

## Remaining Security / Release Gates
1. **Windows Authenticode Code Signing**: Commercial EV/OV certificate required before public Windows distribution.
2. **GitHub Secret Scanning & Branch Protection**: Pending remote repository creation after `gh auth refresh -h github.com`.
