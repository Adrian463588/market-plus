# Contributing to Market Plus

## Development workflow

1. Read `AGENTS.md`, `ARCHITECTURE.md`, `DESIGN.md`, `QUALITY.md`, and [docs/CONCEPTS_AND_FORMULAS.md](docs/CONCEPTS_AND_FORMULAS.md).
2. Use Conventional Commits (`feat:`, `fix:`, `refactor:`, `security:`, `docs:`, `test:`, `chore:`).
3. Keep domain rules, financial math, and persistence inside `crates/*`, leaving desktop (`apps/desktop`) and mobile (`apps/mobile`) shells focused on presentation and platform adapters.
4. Never commit API keys, proprietary broker datasets, `.jks` / `.keystore` signing keys, or large model weight binaries.

## Required verification gates

Run all checks matching the files you touched before opening a Pull Request:

- No-mock runtime guard: `bash scripts/no-mock-guard.sh`
- Rust workspace: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- Desktop UI (`apps/desktop/ui`): `npm audit --omit=dev`, `npm run lint`, `npx tsc --noEmit`, `npm run test`, `npm run build`
- Android (`apps/mobile`): `.\gradlew.bat :shared:testDebugUnitTest :androidApp:testDebugUnitTest :shared:lintDebug :androidApp:lintDebug`
