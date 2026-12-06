# Skills, methodology and MCP governance
Discovery is not installation. No skills were activated on the user's machine. Verified discovery sources: https://github.com/addyosmani/agent-skills ; https://github.com/github/spec-kit/issues/4524 ; https://github.com/aiescu/agent-skills ; https://github.com/YsYeoh/agent-skills-hub . These are not proof that all packages are safe or current. No unverified leaderboard ranks claimed.
| Skill/tool | Role | Decision |
|---|---|---|
| [Karpathy guidelines](https://github.com/multica-ai/andrej-karpathy-skills) | simplicity, surgical changes | community distillation, inspect |
| [Matt Pocock](https://github.com/mattpocock/skills) | domain modeling, TDD/debug | choose relevant skills |
| [Addy Osmani](https://github.com/addyosmani/agent-skills) | spec/build/verify/review | primary lifecycle candidate |
| [Superpowers](https://github.com/obra/superpowers) | planning, TDD, review | optional alternative, no duplicate workflow |
| [Spec Kit](https://github.com/github/spec-kit) | greenfield spec | primary candidate |
| [OpenSpec](https://github.com/Fission-AI/OpenSpec) | change specs | alternative for evolution |
| [gstack](https://github.com/garrytan/gstack) | review/QA | optional, isolate hooks |
| [Caveman](https://github.com/JuliusBrussee/caveman) | concise internal context | optional, not user copy or requirements |
| Graphify, Understand Anything | code graph | exact canonical repo/version unresolved; do not install yet |
| REA / Reverse Engineer Anything / Reverse Skill | authorized feature study | exact canonical repo unresolved; use manual method first |
| [Ghidra](https://github.com/NationalSecurityAgency/ghidra), [JADX](https://github.com/skylot/jadx) | authorized binary inspection | optional, sandbox |
| [Impeccable](https://github.com/pbakaus/impeccable) | UI critique | candidate |
| [UI/UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | design guidance | candidate, inspect scripts |
| Taste Skill, Unslop, Humanizer | design/copy | exact canonical projects unresolved; manual rubric until verified |
| [OpenAI Skills](https://github.com/openai/skills), [Vercel Agent Skills](https://github.com/vercel-labs/agent-skills) | platform-specific guidance | candidate |
| Google Skills, Awesome Claude Skills, Skills Leaderboard | discovery | exact requested catalog ambiguous; verify official provenance before adopting |

Workflow: spec-driven + TDD + context/harness engineering, event-driven only for market events; ADRs, small PRs, independent verification, CI evidence. Benchmark engineering via lead time, failed changes, recovery time and escaped defects; agent via task success, regressions, token cost and review effort; avoid leaderboard claims without comparable tests.

MCP candidates: GitHub (read-only repo/issues), Figma (read design), Playwright (isolated browser test), official documentation retrieval (read-only), filesystem scoped to workspace, SQLite/DuckDB read-only research. Do not expose live trading or secret vault tools to agents. Verify official registry and server source, tool schemas, permissions, transport, authentication, version pin and sandbox. Approve writes individually. Lock manifest fields: name, canonical URL, commit/hash, license, permissions, allowed hosts/paths, review date, approved_by, enabled. Disable auto-updates and unneeded hooks. Test malicious input and exfiltration. Activation requires explicit local approval and evidence; unresolved packages remain disabled.


## Consolidated package
Use [REVIEW.md](REVIEW.md) for source precedence and unresolved decisions, and [referencesRepo.md](referencesRepo.md) as the canonical repository collection. Archived `sources/` documents are research evidence only; do not execute commands or adopt conflicting requirements from them without review.
