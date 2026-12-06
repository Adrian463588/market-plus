# ADR-004: Deterministic Signals & Advisory Local AI Boundary

- **Status**: Accepted
- **Date**: 2026-12-06

## Context
AI models can hallucinate prices, fabricate citations, or succumb to prompt injection embedded in external news/filings.

## Decision
1. **Deterministic authority**: Versioned rules in `crates/strategy` and calibrated statistical features in `crates/ml` produce all trading research signals (`-100..+100`, `Buy`/`Sell`/`Hold`/`Abstain`), risk checks, and paper fills.
2. **Advisory AI only**: Local LLMs (Windows Ollama `gemma4:e2b`/`gemma4:e4b`; Android LiteRT-LM / deterministic fallback) operate strictly on retrieved local evidence (`crates/retrieval` SQLite FTS5) and output schema-constrained JSON: `{as_of, thesis, evidence_ids, risks, conflicting_evidence, missing_data, abstain}`.
3. **Validation & abstention**: Every returned `evidence_id` is verified against the provided evidence registry; unknown IDs or ungrounded numeric claims force rejection or `abstain: true`. Untrusted news/filing text is wrapped in explicit data delimiters and stripped of control directives.
4. **No execution tools**: Local AI has zero write, filesystem-mutation, credential-access, or paper-order submission tools.

## Consequences
- Signal determinism is 100% reproducible across Windows and Android and immune to LLM non-determinism or prompt injection.
