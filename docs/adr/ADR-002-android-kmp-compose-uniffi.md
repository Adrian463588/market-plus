# ADR-002: Android KMP Architecture & Rust UniFFI Bindings

- **Status**: Accepted
- **Date**: 2026-12-06
- **Deciders**: Market Plus Architecture (`ARCHITECTURE.md`, `REVIEW.md`)

## Context
Market Plus must deliver an Android 10+ (API 29+) mobile application sharing deterministic Rust analytics, indicators, signals, and SQLite persistence with the Windows desktop app, while adhering to native Material 3 Jetpack Compose UX.

## Decision
Use **Kotlin Multiplatform (`apps/mobile/shared`)** for shared presentation state, domain view models, formatting, and EN/ID localization, paired with **Jetpack Compose (`apps/mobile/androidApp`)** for Android UI, and **UniFFI (`crates/ffi`)** compiling `libmarket_plus_ffi.so` for `aarch64-linux-android` and `x86_64-linux-android`.
- Do NOT use Tauri Mobile for Android.
- Do NOT duplicate authoritative SQLite tables inside Android Room; Rust owns SQLite persistence.
- All FFI calls cross the JNI boundary as bounded typed batches/records; no per-tick FFI callbacks on the UI thread.
- Android Keystore stores user provider secrets; `OnDeviceInferenceAdapter` checks available RAM/model artifacts for LiteRT-LM compatibility and falls back cleanly to grounded deterministic summaries when local model weights are absent.

## Consequences
- Desktop and Android execute identical Rust math for indicators, signals, and paper risk checks.
- Build pipeline compiles Rust native libraries via NDK (`27.0.12077973`) before Gradle APK assembly.
