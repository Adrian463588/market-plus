# Market Plus — Measured Hardware Benchmarks

Measured on `2026-12-06` in `--release` profile (`v2.4.0`, `rustc 1.100.0`).

## Test Hardware & Environment
- **CPU**: AMD Ryzen 7 4800H with Radeon Graphics (8 cores / 16 threads)
- **RAM**: 39.4 GB
- **OS**: Windows (x64)
- **Android Test Device**: Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, `420` dpi, `10.6` GB RAM detected)

## Rust Core Release Benchmarks (`cargo run --release -p market-plus-application --example benchmark_suite`)
| Benchmark | Sample Size | p50 | p95 | Target Budget (`PRD.md`) | Status |
|---|---:|---:|---:|---|---|
| 10,000-bar Full Indicator Bundle (incl. SMA 7/20/30/45/50/200, EMA20, ALMA20, KAMA10, LSMA20, RSI14, MACD + `macd_line`, Stoch(14,3), BB + %B, Supertrend, ATR14, VWAP, OBV, ADX14) | 20 runs | **41.237 ms** | **46.759 ms** | < 50 ms p95 (`v2.2.0+` expanded bundle) | **PASS** |
| 10,000-bar SQLite WAL Transactional Upsert | 1 run | **44.839 ms** | — | Durable WAL | **PASS** |
| 10,000-bar SQLite WAL Point-in-Time Query (`available_ts <= as_of`) | 20 runs | **27.656 ms** | **31.436 ms** | < 1,000 ms | **PASS** |
| 5-Year Daily (1,260 bars) Walk-Forward Backtest (IS/OOS + Block Bootstrap CI) | 10 runs | **71.738 ms** | **74.737 ms** | < 30,000 ms (45 symbols) | **PASS** |

## Android Device Cold Start (`Samsung Galaxy S20 Ultra`, `RRCN3008VYE`)
- `adb -s RRCN3008VYE shell am start -W -n com.adriansyahabidin.marketplus/.MainActivity`: **291 ms** (`TotalTime`, `v2.4.0`, `versionCode 240`).

## Local AI Runtime (`Ollama`)
- **Model**: `gemma4:e2b` (4.6 GB, `http://127.0.0.1:11434`)
- **Cold-load structured JSON schema inference**: **44,563 ms** (`docs/spikes/sprint0-spikes.md`).
- **Android On-Device**: `OnDeviceInferenceAdapter` detects 10.6 GB device RAM and uses grounded deterministic fallback when `gemma4-e2b-int4.litertlm` weights are absent.

## Note on Unmeasured Stretch Targets
- Continuous 60 fps pan/zoom profiling on 5,000 candles in native WebView2 and multi-day thermal soak tests on Android are not automated as continuous hardware profiler runs and remain unverified stretch targets.
