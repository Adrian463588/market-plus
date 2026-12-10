# ADR-001: Reference Repositories, Provenance & Copyleft Boundary

- **Date**: 2026-12-10
- **Status**: Accepted
- **Rule**: Zero copyleft (`AGPL`/`GPL`/`LGPL`) or commercial source code is copied or linked into the shipped Rust/Tauri/Android application. All production modules in `crates/` and `apps/` are written from scratch in this repository using only permissive OSS crates (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `MPL-2.0`).

| Repository | Checked SHA (`git ls-remote` 2026-12-10) | License Posture | Role in Market Plus |
|---|---|---|---|
| `OpenBB-finance/OpenBB` | `97d575ea360144bafb71e986040f27f9df5d6cef` | `PAT` (AGPL-3.0 upstream; never bundled) | TET (`transform_query -> extract -> transform_data`) provider boundary design |
| `Fincept-Corporation/FinceptTerminal` | `914134de5fd227fe66969c4591ac9ca7e461cdf4` | `PAT` (never bundled) | Keyboard `CommandBar` mnemonics & high-density bento workspace UX |
| `nautechsystems/nautilus_trader` | `ffc2dd1bc7d7b4e97cee0a8ba59e07b4d9bbbfe8` | `PAT` (LGPL-3.0 upstream; never bundled) | Bar-by-bar event loop, `t->t+1` open fills, market-rule settlement/limit checks |
| `polakowo/vectorbt` | `16eae937db92ce990db544af5ac9434b1b1f4226` | `SIDE` (research-only parity fixtures) | Independent Python equity-curve parity reference (`crates/backtest/tests/fixtures/`) |
| `ranaroussi/quantstats` | `d1a214fb906e76f974f45cdccf923b601c67a756` | `SIDE` (research-only metrics reference) | Sharpe/Sortino/Calmar/MaxDD reference parity equations |
| `ranaroussi/yfinance` | `8bbe0698f6894af24caec2f06606b42bbb55b7c4` | `PAT` + `SIDE` (Apache-2.0) | Yahoo split/adjustment discontinuity handling & TTL cache patterns |
| `ccxt/ccxt` | `a3b351fc84702147e79d27444c484de9ea382e3e` | `PAT` (MIT) | Uniform exchange precision/symbol normalization concepts |
| `microsoft/qlib` | `8a165037314818e6d6b93dc165841e5582063a74` | `PAT` + `SIDE` (MIT) | Lagged feature pipeline (`<= 30` features), expanding walk-forward & quantile GBDT export |
| `TauricResearch/TradingAgents` | `647ae8b7dde9571767a466cae08fe4290ef58f22` | `PAT` | Multi-role analyst separation (`Technical`, `News/Sentiment`, `Risk`, `Synthesizer`) |
| `virattt/ai-hedge-fund` | `4b9a91e472baa05fe7c6fed0804fee8370b2fdb0` | `PAT` (MIT) | Structured per-role briefs feeding deterministic synthesis & validation |
