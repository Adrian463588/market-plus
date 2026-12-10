# ADR-002: Probabilistic Forecast Inference Runtime

- **Date**: 2026-12-10
- **Status**: Accepted
- **Context**: Sprint 2 (`E3` Task `3.3`) requires running M0/M1/M2 baselines plus an exported quantile tree model (`M3`, trained in `research/` with LightGBM-compatible depth-limited regression trees for `q10`/`q50`/`q90`) inside the local Rust core on both Windows x64 and Android `arm64-v8a`.
- **Options Considered**:
  1. `ort` / ONNX Runtime C++ bindings across Windows + Android NDK `arm64-v8a`/`x86_64`.
  2. Pure-Rust JSON tree evaluator (`serde_json`) for `M3` exported decision trees alongside native Rust `M0`/`M1`/`M2`.
- **Decision**: Choose Option 2 (Pure-Rust JSON tree evaluator in `crates/forecast`).
- **Consequences**:
  - Zero native C++ linker risk on Android NDK cross-compilation (`aarch64-linux-android` & `x86_64-linux-android`).
  - Zero permissive/unknown native binary redistribution issues in Windows installer or APK size.
  - Identical IEEE-754 threshold comparisons (`<= threshold`) between Python `research/scripts/train_lgbm_quantile.py` export and Rust inference, deterministic and auditable.
  - Can still swap or add ONNX later behind the same `ForecastModel` trait without changing callers or ledger schemas.
