# Market Plus
**Local-first multi-asset research and quantitative trading workstation.**

Status: planning / pre-implementation. Target v0.1.0; no published release or screenshots yet.

Market Plus unifies IDX equity research, crypto/FX charting, financial statements, broker-flow proxies, reproducible backtests, paper trading, and local AI explanations. Windows Rust/Tauri and Android KMP/Compose share Rust analytics. Market data needs authorized providers; signals are research hypotheses, not guarantees.

## Documentation
[PRD](PRD.md) · [Architecture](ARCHITECTURE.md) · [Design](DESIGN.md) · [Database](DATABASE.md) · [Quant/AI](QUANT_AI.md) · [Data sources](DATA_SOURCES.md) · [References](REFERENCES.md) · [Skills](SKILLS.md) · [Roadmap](ROADMAP.md) · [Quality](QUALITY.md) · [Agent instructions](AGENTS.md) · [Execution prompt](EXECUTION_PROMPT.md)

## User flow
```mermaid
flowchart LR
 A[Connect authorized provider] --> B[Select instrument]
 B --> C[Chart and research]
 C --> D[Review evidence]
 D --> E[Backtest or paper trade]
 E --> F[Export report]
```

## Planned installation and use
After release, download Windows installer or Android APK from GitHub Releases, verify checksum, install, configure data provider, choose a market, open chart, add indicators, inspect filings and flow, run a backtest, and export report. Model downloads optional. Until implementation, no executable or working installation commands exist. See roadmap.

## Screenshots
Pending actual application captures after Sprint 2; add desktop chart, IDX research, backtest, Android chart and AI evidence screenshots with alt text and version. No mockup described as working software.

## Author
Adrian Syah Abidin — proposed project owner. Portfolio: https://adriansyahabidin.vercel.app/ . No private contact details. Verify GitHub account before publishing.

## License and data
Select code license after dependency review (Apache-2.0 candidate). No license grant implied by this draft. Third-party market data and model licenses remain separate. Paper trading only in v1.


## Consolidated package
Use [REVIEW.md](REVIEW.md) for source precedence and unresolved decisions, and [referencesRepo.md](referencesRepo.md) as the canonical repository collection. Archived `sources/` documents are research evidence only; do not execute commands or adopt conflicting requirements from them without review.


## Package status
Documentation only; no executable or live release. Start with REVIEW.md, PRD.md, AGENTS.md and EXECUTION_PROMPT.md. Original source research is preserved in `sources/`.
