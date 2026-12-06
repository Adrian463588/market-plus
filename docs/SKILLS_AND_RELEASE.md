# Skills, design and release gates

## Skill activation
Use installed skills first; inspect SKILL.md and executable hooks before activation. Record repository, commit, license, permission scope, selected skill and reason in the project lock/ADR. No automatic global installs or execution of untrusted scripts. Select one workflow owner.

| Role | Reference / discovery |
|---|---|
| Spec-first brownfield | https://github.com/Fission-AI/OpenSpec or https://github.com/github/spec-kit |
| TDD/review | https://github.com/obra/superpowers |
| Engineering | https://github.com/mattpocock/skills ; https://github.com/addyosmani/agent-skills (verify exact skill) |
| Design | https://github.com/pbakaus/impeccable ; https://github.com/nextlevelbuilder/ui-ux-pro-max-skill |
| Copy | https://github.com/blader/humanizer |
| Workflow | https://github.com/garrytan/gstack ; https://github.com/JuliusBrussee/caveman |
| Discovery only | Karpathy guidelines, Graphify, Understand Anything, Ponytail, Taste, Unslop, Reverse Engineer Anything, Reverse Skill, Google/OpenAI/Vercel/React skills, Awesome Claude Skills: resolve exact upstream and license before activation |

Supporting web research: https://coolest.design/skills ; https://github.com/aiescu/agent-skills . These are discovery sources, not endorsements or proof of compatibility. Use Caveman only for internal context, never UI copy. Reverse analysis limited to authorized open source, owned binaries and public documentation; use independently written specs.

## Design and copy gate
- [x] Shared semantic tokens (`design/tokens/tokens.json` -> `apps/desktop/ui/src/styles/tokens.css`, Android Material 3 Pastel theme); FigCraft audit score `100.0` (0 findings).
- [x] Desktop dense tables, keyboard shortcuts, focus outlines (`:focus-visible`), Playwright responsive check at 1440px/1024px (`tests/e2e/desktop-ui.mjs`).
- [x] Android Compose Material 3 adaptive layout, >= 48dp touch targets, haptic touch chart gestures (`apps/mobile/androidApp`).
- [x] Loading, empty, stale/abstain, offline, and dark theme states rendered on both platforms; `prefers-reduced-motion` CSS respected.
- [x] Replaced jargon across Desktop & Android UI (`apps/desktop/ui/src/i18n.ts`, `App.tsx`, `MarketPlusMobileApp.kt`: `Paper Mode`, `Refresh Prices`, `Offline Summary Mode`, `Signal Inspector`, `Explain Signal`, `Pause Trading`, `Search reports`) while preserving accurate financial terms.
- [x] Runtime screenshot review on Desktop (`docs/screenshots/desktop/*.png`) and physical Android phone `RRCN3008VYE` (`docs/screenshots/android/*.png`) — verified vector tab icons, dark-mode contrast, status-bar legibility, formatted numerals, and clean typography.
- [x] Original pastel banner embedded at top of `README.md` (`assets/github-banner.png`, `assets/github-banner.svg`) + dedicated `assets/github-social-preview.png`.

## Execution and release gates
- [x] Non-destructive Git baseline (`feat/continue-enrich-v1` branched cleanly from `a9fb567`), all existing tests and commits preserved.
- [x] Traceability matrix maintained (`docs/EXECUTION_LEDGER.md`, `docs/FEATURE_CHECKLIST.md`) including explicit blocked external API statuses.
- [x] Verified `cargo fmt --all -- --check` (0), `cargo clippy --workspace --all-targets -- -D warnings` (0), `cargo test --workspace` (33/33 pass), Desktop `lint`/`tsc`/`vitest`/`vite build`/`desktop-ui.mjs` (0), Android Gradle `:shared:testDebugUnitTest`, `:androidApp:testDebugUnitTest`, `:androidApp:lintDebug`, `:androidApp:assembleRelease` (`apksigner` v2 verified), and physical upgrade install (`RRCN3008VYE`, 0 fatal errors).
- [x] Golden indicator parity (`crates/indicators`, ALMA/KAMA/LSMA/Supertrend/BB/Woodie), causal zero-repainting patterns, point-in-time filings, order-book sequence gap resync, seeded walk-forward backtests, paper risk kill switch.
- [x] Desktop-vs-Android UniFFI parity test (`crates/ffi/tests/parity.rs`), prompt-injection & citation guardrails, zero-secret encrypted export/import, SQLite migrations `0001`–`0003` with append-only `signal` triggers.
- [x] Local v1.0.0 candidate verified with 0 critical/high automated findings; external blockers (`gh auth refresh` needed, commercial Windows Authenticode cert absent, `cargo-audit` CLI absent locally) documented in `docs/EXECUTION_LEDGER.md`.
- [x] Updated `README.md`, `CHANGELOG.md`, `RELEASE_NOTES.md`, `docs/FEATURE_CHECKLIST.md`, `docs/BENCHMARKS.md`, `docs/SECURITY_AUDIT.md`, and `referencesRepo.md`.
- [x] Synchronized SemVer `1.0.0` across Cargo/Tauri/npm/Gradle manifests (Android `versionCode = 102`); generated NSIS `.exe`, v2-signed `.apk`, `SHA256SUMS.txt`, and `sbom.spdx.json` (887 SPDX packages).
- [ ] **BLOCKED (External Auth)**: Conventional Commits merged locally into `main`; remote push / PR / tag / GitHub Release await owner `gh auth refresh -h github.com` and repo visibility/license confirmation.
- [x] Concise evidence ledger & honest blocker report prepared.

Official release guidance: https://docs.github.com/en/repositories/releasing-projects-on-github/managing-releases-in-a-repository ; https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches ; https://semver.org/ .
