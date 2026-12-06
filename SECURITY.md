# Security Policy — Market Plus

## Supported Scope
Market Plus is a local-first financial research and simulated paper-trading workstation. It contains **zero** real-money order routing, custody, or withdrawal functionality.

## Security Controls
- **Credentials**: User-owned API keys are stored exclusively in Windows Credential Manager (`keyring`) or Android Keystore—never in SQLite, logs, or encrypted sync exports.
- **Tauri WebView CSP**: Strict `default-src 'self'` with least-privilege Tauri capabilities (`core:default`).
- **Untrusted Content Isolation**: RSS news and corporate filing snippets are treated as untrusted data and sanitized prior to local LLM prompting; local AI has zero write or order-submission tools.
- **Supply Chain**: Cargo and npm lockfiles are tracked; third-party market data licenses remain separate from source code.

## Reporting a Vulnerability
Report security issues privately to the repository owner (Adrian Syah Abidin) before public disclosure. Do not submit live API keys or sensitive brokerage data in issues.
