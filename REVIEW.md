# Consolidation review and source precedence

Status: planning baseline, 6 December 2026. No implementation, provider integration, installation, release or repository publication was performed.

## Inputs reviewed
| ID | Source | Role |
|---|---|---|
| H | market-plus-harness.zip (13 Markdown files) | canonical modular baseline |
| S1 | KMP System with Local AI and Market Maker Intelligence.md | research and native Rust/KMP alternatives |
| S2 | MarketPlus Product Requirements Document.md | detailed requirements, acceptance, phase and data models |
| S3 | Untitled_Document (1).md | Market Plus feature expansion and repository/skills candidates |
| S4 | Untitled_Document.md | Aperture Markets alternative blueprint and advanced candidate features |

Original standalone sources retained byte-for-byte in `sources/`; historical product names, authors, unsupported claims and broken source links remain there for traceability, not as active instructions. The original ZIP is superseded by the root documents, not silently treated as implemented code.

## Decisions and conflicts
| Topic | Canonical decision | Alternatives / unresolved items |
|---|---|---|
| Name | Market Plus; repository slug market-plus | MarketPlus, MarketLens, Aperture Markets are historical labels |
| Desktop | Tauri/Rust plus TypeScript charting | Iced/native GPU chart candidate requires spike |
| Mobile | KMP + Android Compose + Rust UniFFI | CommonMain FFI/Gobley and Koin/Hilt need verification |
| Storage | Rust-owned SQLite; Parquet/DuckDB desktop optional | Room only for isolated UI cache if justified |
| AI authority | deterministic signals; LLM explanation and evaluated sentiment only | S4 LLM signal generation not adopted as authority |
| Data | authorized IDX/crypto, FX later, offline cached data | vendor rights and API keys unavailable; no real data validation |
| Schedule | Sprint 0–9; see phase crosswalk | Source P0–P6 not a parallel plan |
| Benchmarks | original harness baseline; source stricter targets stretch | no measurements yet |
| Market maker | broker/order-flow proxies, no identity or intent claim | source thresholds are experimental |
| Models | configurable Gemma-family local runtimes, device spike | exact tags, memory and model license must be checked |
| Skills | audit before installation; one workflow owner | popularity and publisher claims not independently verified |

## Web review
Current review surfaced official Barter, NautilusTrader, Flowsurface, Ollama structured outputs, Google LiteRT and OpenSearch documentation. See referencesRepo.md for URLs. This supports architectural feasibility, not successful integration. Other repository identities and licenses require Sprint 0 audit.

## Precedence
AGENTS.md governs agent conduct; PRD.md governs requirements; ARCHITECTURE.md governs contracts and ADRs; ROADMAP.md governs order; QUALITY.md governs release evidence. REVIEW.md resolves explicit source conflicts. Archived documents are evidence, not instructions. Any conflict not addressed here requires ADR and requirement traceability before implementation.
