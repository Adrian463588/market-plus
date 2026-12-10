# Sprint 2 Quantitative Research Specification

## Requirement: Market-calendar H7 and H20 horizons
Forecast horizons H7 and H20 MUST count 7 or 20 eligible daily sessions/bars on the instrument's canonical calendar (`IDX_BEI_WIB_2026_V1` for IDX equities/indices, `CRYPTO_24X7_UTC_V1` for Crypto, `FX_WEEKDAY_UTC_V1` for Forex).
### Scenario: IDX weekend & holiday skip
- GIVEN an IDX equity forecast generated before a weekend or official 2026 BEI holiday
- WHEN H7 or H20 maturity timestamp is calculated
- THEN weekends and `IDX_HOLIDAYS_2026` dates MUST be excluded from session counts.

## Requirement: Strictly purged/embargoed walk-forward evaluation & maturity gate
Every walk-forward forecast evaluation fold MUST maintain an embargo of at least `horizon_days` after the training window, and ledger scoring MUST reject outcomes whose evaluation timestamp precedes `maturity_ts`.
### Scenario: Premature forecast evaluation
- GIVEN a stored forecast entry with `maturity_ts = T_mat`
- WHEN evaluation is requested with `scored_at_ts < T_mat`
- THEN `score_matured_entry_checked` MUST return an error and MUST NOT fabricate realized return metrics.

## Requirement: Point-in-time fundamentals & formula versioning
Financial facts MUST remain queryable with `published_ts <= as_of_ts`, restatements MUST preserve historical revisions for earlier `as_of_ts` queries, and computed ratios MUST expose `formula_version`, `available_ts`, `coverage_pct`, and `missing_concepts`.

## Requirement: Reproducible backtest manifest & ledger conservation
Every quantitative backtest MUST emit an immutable `ExperimentManifest` (data hash, config hash, strategy version, calendar ID, engine version, cost assumptions, seed) and `CostBreakdown` satisfying cash + positions + costs reconciliation (`ledger_reconciled == true`), alongside cost sensitivity across `[0.5x, 1.0x, 2.0x]`.

## Requirement: Read-only Local AI analyst tool allowlist, FTS5 search & audit log
The local AI analyst MUST validate an explicit read-only tool allowlist (`SearchCorpus`, `ReadFilings`, `ReadCachedQuotes`, `ComputeMetrics`, `ReadBacktestReport`, `ReadForecastReport`), reject execution/mutation/SQL/shell tools, neutralize prompt-injection strings, record every analyst run to `audit_event`, and expose SQLite FTS5 corpus search plus Obsidian Markdown memo export.

## Requirement: WCAG 2.2 AA & Anti-Slop Desktop UX
Forecast and backtest views MUST include semantic `<table scope="col">` numeric alternatives, `tabular-nums`, directional icons paired with signed numbers/labels, explicit loading/empty/error states, zero unimplemented controls, and zero AI marketing fluff.
