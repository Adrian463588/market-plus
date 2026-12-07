# Troubleshooting guide

## 1. Windows SmartScreen warns about an unknown publisher

The Windows installer (`MarketPlus-*-windows-x64-setup.exe`) is currently unsigned because no commercial Authenticode certificate is provisioned on the build host. Before trusting a release binary, verify its SHA-256 checksum against `SHA256SUMS.txt` from the GitHub Release page using PowerShell:

```powershell
Get-FileHash .\MarketPlus-v2.5.0-windows-x64-setup.exe -Algorithm SHA256
```

## 2. Crypto quotes show Gate.io instead of Binance

Some Indonesian and corporate ISPs block `stream.binance.com` or `data-api.binance.vision` at the DNS level. When Binance fails, Market Plus switches to `api.gateio.ws` public spot endpoints and updates the venue badge on screen so you know which exchange supplied the bars.

## 3. News sentiment says "No matching public RSS headlines stored yet" for IDX stocks

Public Yahoo Finance RSS feeds frequently return zero headlines for `.JK` tickers such as `BBCA.JK` or `BMRI.JK`. Rather than inventing placeholder commentary, Market Plus abstains honestly and keeps quantitative technical and fundamental panels available.

## 4. "AI Model Unavailable" or abstained explanation

The Research Assistant queries a local Ollama server at `http://127.0.0.1:11434` (configured default `gemma4:e2b`) on desktop, or checks on-device LiteRT-LM memory capacity on Android. If Ollama is not running, deterministic indicators, charts, screener results, and recommendation levels continue working without generated prose.

To enable local summaries on Windows:

```powershell
ollama pull gemma4:e2b
ollama serve
```

## 5. Offline mode or HTTP 401/429 provider error

- If Wi-Fi drops or a provider rejects an API key (`401`) or rate-limits requests (`429`), Market Plus keeps previously saved SQLite WAL bars, drawings, and journal rows intact and shows a plain error banner with **Retry** and collapsible **Technical details**.
- If you run builds or automated scripts behind a local HTTPS proxy that injects a custom root certificate, set `SSL_CERT_FILE` before launching CLI tests or release helpers. Local loopback test servers bypass system proxy settings automatically via `.no_proxy()`.

## 6. IDX Broker Summary shows no data

Live commercial IDX Broker Summary API feeds require a paid licensed key (`ADR-007`). Without a commercial key, click **Import File** in the top toolbar and select an authorized `.csv` broker summary file (under 25 MB). See `crates/market-data/src/idx.rs` for the expected CSV columns (`session_date,broker_code,segment,investor_type,buy_volume,sell_volume,buy_value,sell_value,avg_buy_price,avg_sell_price`).

## 7. Android APK installation fails with "App not installed / conflicting signature"

Release builds are signed with the release keystore (`marketplus-release.jks`), whereas local `:androidApp:assembleDebug` APKs use a debug keystore. Always uninstall a debug build before installing a signed release APK, or upgrade using a release build signed with the same certificate (`adb install -r`).
