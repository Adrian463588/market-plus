# Contributing to Market Plus

## Development Workflow
1. Read `AGENTS.md`, `PRD.md`, `ARCHITECTURE.md`, `DESIGN.md`, and `QUALITY.md`.
2. Follow Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `chore:`).
3. Keep all domain logic inside `crates/*` and keep platform shells (`apps/desktop`, `apps/mobile`) thin.
4. Never commit API keys, proprietary datasets, `.keystore`/`.jks` files, or model weights.

## Verification Gates
- Rust: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- Desktop UI: `npm run lint`, `npx tsc --noEmit`, `npm run test`, `npm run build`
- Android: `gradlew.bat testDebugUnitTest lint assembleDebug`
