# Security policy for Market Plus

## Supported scope

Market Plus is a local-first market research and recommendation journal workstation. It contains zero live order routing, zero brokerage paper-trading bots, zero custody, and zero withdrawal functionality.

## Security controls

- Credentials: Optional user-owned API keys stay inside Windows Credential Manager (`keyring`) or Android Keystore (`AES/GCM`). Keys are never written to SQLite, logs, or encrypted backup bundles, and `validate_readonly_provider_key` rejects any key containing trade, withdraw, transfer, or order-write permissions.
- Desktop WebView CSP: `apps/desktop/src-tauri/tauri.conf.json` restricts the WebView with `default-src 'self'`, `script-src 'self'`, and minimal Tauri capabilities (`core:default`).
- Untrusted content isolation: Public RSS headlines and corporate filing snippets are treated as untrusted text and stripped of control directives before reaching local AI prompts. Local language models have zero write tools or order execution access.
- Supply chain: `Cargo.lock` and `apps/desktop/ui/package-lock.json` pin dependencies, and release builds publish an SPDX 2.3 SBOM (`sbom.spdx.json`). Third-party market data licenses and model terms remain separate from this source tree.

## Reporting a vulnerability

Report security vulnerabilities privately to the repository owner (`Adrian463588` / Adrian Syah Abidin) before public disclosure. Never include API keys or private brokerage records in public issues.
