# Market Plus — Measured Hardware Benchmarks

Measured on `2026-12-06` in `--release` profile (`rustc 1.100.0`).

## Test Hardware & Environment
- **CPU**: AMD Ryzen 7 4800H with Radeon Graphics (8 cores / 16 threads)
- **RAM**: 39.4 GB
- **OS**: Windows (x64)
- **Android Test Device**: Samsung (`RRCN3008VYE`), 10.6 GB RAM detected by `OnDeviceInferenceAdapter`

## Rust Core Release Benchmarks (`cargo run --release -p market-plus-application --example benchmark_suite`)
| Benchmark | Sample Size | p50 | p95 | Target Budget (`PRD.md`) | Status |
|---|---:|---:|---:|---|---|
| 10,000-bar Indicator Bundle (SMA 20/30/45/50/200, EMA20, ALMA20, KAMA10, LSMA20, RSI14, MACD, BB + %B, Supertrend, ATR14, VWAP, OBV, ADX14) | 20 runs | **19.371 ms** | **23.191 ms** | < 50 ms single / < 20 ms incremental | **PASS** |
| 10,000-bar SQLite WAL Transactional Upsert | 1 run | **52.533 ms** | — | Durable WAL | **PASS** |
| 10,000-bar SQLite WAL Point-in-Time Query (`available_ts <= as_of`) | 20 runs | **30.876 ms** | **33.149 ms** | < 1,000 ms | **PASS** |
| 5-Year Daily (1,260 bars) Walk-Forward Backtest (IS/OOS + Block Bootstrap CI) | 10 runs | **69.465 ms** | **77.322 ms** | < 30,000 ms (45 symbols) | **PASS** |

## Local AI Runtime (`Ollama`)
- **Model**: `gemma4:e2b` (4.6 GB, `http://127.0.0.1:11434`)
- **Cold-load structured JSON schema inference**: **44,563 ms** (`docs/spikes/sprint0-spikes.md`).
- **Android On-Device**: `OnDeviceInferenceAdapter` detects 10.6 GB device RAM and uses grounded deterministic fallback when `gemma4-e2b-int4.litertlm` weights are absent.

## Note on Unmeasured Stretch Targets
- Continuous 60 fps pan/zoom profiling on 5,000 candles in native WebView2 and multi-day thermal soak tests on Android are not automated as continuous hardware profiler runs and remain unverified stretch targets.
