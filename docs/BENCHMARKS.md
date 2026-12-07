# Market Plus — Measured hardware benchmarks (`v2.5.0`)

Measured on `2026-12-07` in `--release` profile (`v2.5.0`, `rustc 1.100.0`).

## Test hardware and environment

- CPU: AMD Ryzen 7 4800H with Radeon Graphics (8 cores / 16 threads)
- RAM: 39.4 GB
- OS: Windows x64
- Android Test Device: Samsung Galaxy S20 Ultra (`RRCN3008VYE`, `SM_G988B`, `420` dpi, Android API 33)

## Rust core release benchmarks (`cargo run --release -p market-plus-application --example benchmark_suite`)

| Benchmark | Sample size | p50 | p95 | Target budget (`PRD.md`) | Status |
|---|---:|---:|---:|---|---|
| 10,000-bar full indicator bundle (SMA/EMA/ALMA/KAMA/LSMA/RSI/MACD/Stoch/BB/Supertrend/ATR/VWAP/OBV/ADX) | 20 runs | **35.799 ms** | **38.966 ms** | < 50 ms p95 (`v2.2.0+` expanded bundle) | **PASS** |
| 10,000-bar SQLite WAL transactional upsert | 1 run | **45.517 ms** | — | Durable WAL | **PASS** |
| 10,000-bar SQLite WAL point-in-time query (`available_ts <= as_of`) | 20 runs | **26.807 ms** | **27.501 ms** | < 1,000 ms | **PASS** |
| 5-year daily (1,260 bars) walk-forward backtest (IS/OOS + block bootstrap CI) | 10 runs | **65.518 ms** | **75.377 ms** | < 30,000 ms | **PASS** |

## Android cold start (`Samsung Galaxy S20 Ultra`, `RRCN3008VYE`)

- `adb -s RRCN3008VYE shell am start -W -n com.adriansyahabidin.marketplus/.MainActivity`: **214 ms** (`TotalTime`, `v2.5.0`, `versionCode 250`).

## Local AI runtime (`Ollama`)

- Model: `gemma4:e2b` (4.6 GB, `http://127.0.0.1:11434`)
- Cold-load structured JSON schema inference: **44,563 ms** (`docs/spikes/sprint0-spikes.md`).
- Android on-device adapter reports `10.6 GB` memory and abstains honestly when `.litertlm` weights are absent.
