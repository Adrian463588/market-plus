# ADR-006: Security & Threat Model

- **Status**: Accepted
- **Date**: 2026-12-06

## Threats & Mitigations
| Threat | Impact | Mitigation | Verification |
|---|---|---|---|
| Credential leakage in DB, logs, exports, or git | API key theft | OS vault (`keyring` on Windows, Android Keystore); zero secret columns in SQLite; log redaction; export bundle excludes secrets; `.gitignore` blocks `.env`/keystores | Secret scan + export bundle unit test |
| Prompt injection in RSS/news/filings | Fake thesis or tool misuse | Treat external text as untrusted data; strip directive patterns; read-only AI with zero execution tools; strict JSON schema & evidence ID check | Injection unit tests in `crates/retrieval` |
| Poisoned/stale feed driving signals | Bad research signals | Explicit timestamps, sequence-gap invalidation, staleness threshold (`DataStale`), disable dependent signals and require fresh snapshot | Gap & stale-rejection tests |
| Tauri IPC / WebView XSS | Arbitrary local command execution | Strict CSP (`default-src 'self'`), no remote origins in WebView, least-privilege capabilities, typed input validation in Rust | `tauri.conf.json` & capability checks |
| Path traversal / oversized file import | Arbitrary file read or OOM | Canonicalize import paths, enforce extension/size bounds (`<= 25 MB`) and CSV/JSON schema validation | Import boundary tests |
| Unintended real-money execution | Financial loss | No broker order-routing endpoints or withdrawal permissions exist anywhere in the codebase; persistent `SIMULATED` badges & paper kill switch | Static code audit & paper-only tests |
