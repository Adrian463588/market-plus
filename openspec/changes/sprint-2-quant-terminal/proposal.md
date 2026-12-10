# Change: sprint-2-quant-terminal

## Why
Users need a terminal-style research flow with credible backtests and 7D/20D forecasts for IDX and crypto, using local AI only.

## What changes
- ADD provider layer standard models, Yahoo/Binance/Indodax/FX providers, quality gate (E1)
- ADD backtest engine with IDX/crypto/FX rules and validation modes (E2)
- ADD forecast pipeline, promotion gate, ledger (E3)
- ADD command bar + bento workspace (E4)
- ADD Ollama analyst agents with validators (E5)
- ADD research sidecar + Obsidian corpus (E6)
- ADD CI gates: allowlist, license, contrast, axe (E7)

## Impact
New crates/modules (names `[VERIFY]`): `backtest`, `forecast`, `quant-core`, `ai-analyst`. UI additions in `apps/desktop` and Android. No breaking changes to existing symbol catalogs or cache schema (migration only).

## Out of scope
Live execution, paid services, cloud LLMs, futures/funding, options.

## Spec deltas
See `specs/` (one capability per folder; created during Task 0.3).
