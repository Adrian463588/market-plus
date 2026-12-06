# Sprint 0 — Provider, Design & Runtime Spikes

Executed on `2026-12-06` in the local Windows workstation environment.

## 1. Public Market Data & Sentiment Endpoint Probes
| Endpoint | Status | Latency | Sample SHA-256 / Outcome | Notes |
|---|---|---|---|---|
| `https://data-api.binance.vision/api/v3/klines?symbol=BTCUSDT&interval=1h&limit=3` | **HTTP 200** | 3153 ms | `48756eda50c9e34a57a2da3119f8cd8869d4843c48233f0f427e412c1b7698ab` | Public read-only klines operational |
| `https://data-api.binance.vision/api/v3/depth?symbol=BTCUSDT&limit=5` | **HTTP 200** | 547 ms | `lastUpdateId=104673360513` | Public order-book depth snapshot operational |
| `https://api.coingecko.com/api/v3/simple/price?ids=bitcoin,ethereum&vs_currencies=usd,idr` | **HTTP 200** | 382 ms | `bitcoin: 43996 USD / 808919166 IDR` | Public crypto reference rates operational |
| `https://api.frankfurter.app/latest?from=USD&to=IDR,EUR` | **HTTP 200** | 838 ms | `7c405d144352a83120c53b28d914fca0c9e83521edc431e077b40923014cc43d` | Public reference FX rates operational (flagged `TickVolume`/`Reference`) |
| `https://api.alternative.me/fng/?limit=2` | **HTTP 200** | 827 ms | `dc24d7db08b0b4fcc5723daab5438888f551e30367217256abce2b214e2dcf3d` | Crypto Fear & Greed Index operational |
| `https://api.exchange.coinbase.com/products/BTC-USD/candles?granularity=3600` | **BLOCKED (ISP TLS)** | 100 ms | `ERR_TLS_CERT_ALTNAME_INVALID` (`internetbaik.telkomsel.com`) | Regional ISP DNS/TLS filter in execution environment; adapter implemented with explicit error reporting & zero bypass |
| `https://fapi.binance.com/fapi/v1/premiumIndex?symbol=BTCUSDT` | **BLOCKED (ISP TLS)** | 81 ms | `ERR_TLS_CERT_ALTNAME_INVALID` (`internetbaik.telkomsel.com`) | Regional ISP filter on `fapi.binance.com`; futures funding adapter degrades cleanly to unavailable when unreachable |

## 2. IDX & OANDA Entitlement Status
- **IDX Data Services / Index Alpha / idxapi**: No paid API credentials supplied. `IdxAdapter` will enforce OS Credential Manager / Android Keystore checks for live endpoints (`MarketError::Entitlement` when missing) and provide full authorized CSV/JSON import for OHLCV, LQ45/KOMPAS100 historical constituents, financial filings, and daily broker summary.
- **OANDA v20**: No practice/live key supplied; `FxProvider` uses Frankfurter public rates by default (`TickVolume` label) and gates OANDA v20 on OS vault API token.

## 3. Local AI Runtime Spike (Ollama)
- `http://127.0.0.1:11434/api/tags`: **HTTP 200** (150 ms), SHA-256 `9b378d9e074c8fb32b43160e4890a813cb1faaacce515b934d01a8cd0d6e8b7d`.
- Verified local models installed: `gemma4:e2b` (4.6 GB), `gemma4:e4b` (6.6 GB).
- Structured JSON Schema chat test (`gemma4:e2b`, cold load): **44,563 ms**, valid JSON output:
  `{"as_of":"2026-12-06","thesis":"BBCA close price is above the SMA20.","evidence_ids":["EV-BAR-1"],"abstain":true}`.

## 4. ArtCraft FigCraft CLI Gate
- Verified `D:\ArtCraft\FigCraft\figcraft-cli.exe` v0.19.0.
- Generated editable `.figcraft` documents:
  - `design/figcraft/desktop-wireframes.figcraft`
  - `design/figcraft/desktop-hifi.figcraft` (`design.audit` accessibility score: **100.0**, 0 findings across 568 nodes)
  - `design/figcraft/android-hifi.figcraft` (`design.audit` accessibility score: **100.0**, 0 findings across 138 nodes)
- Exported PNG & SVG previews to `design/exports/{wireframes,desktop,android}/` and visually verified alignment, token palette, tabular numbers, `SIMULATED` markings, and zero clipping.

## 5. Android & Rust Cross-Compile Environment
- `rustc 1.100.0`, `cargo 1.100.0`; installed targets: `x86_64-pc-windows-msvc`, `aarch64-linux-android`, `x86_64-linux-android`.
- Android SDK (`android-29`..`android-36`), NDK `27.0.12077973` & `28.0.13004108`, physical device `RRCN3008VYE` connected via `adb`.
