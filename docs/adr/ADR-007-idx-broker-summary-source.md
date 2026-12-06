# ADR-007: IDX Broker Summary & Foreign Flow Source Decision

**Status:** Accepted (Active `BLOCKED` Live API Gate + Authorized Local Import Path)  
**Date:** 2026-12-06  

## Context
Market Plus displays Indonesia Stock Exchange (IDX / BEI) broker activity, top net buyers/sellers, HHI concentration, and Foreign vs. Domestic net flow (`crates/flow` `analyze_broker_flow`). Zero fake or simulated broker data is permitted (Guardrail R1 & R6).

## Evaluated Options

| Option | Legality & ToS | Cost & Auth | Reliability / Schema | Decision |
|---|---|---|---|---|
| 1. **Official IDX Data Feed** (`data.idx.co.id` / IDX Data Services) | Official licensed BEI distribution | Commercial subscription + formal data license + `$IDX_API_KEY` | Authoritative broker code (`RG`/`TN`/`NG`), foreign/domestic split, EOD settlement | **Primary licensed target** (`idx_licensed_api_key`) |
| 2. **Licensed Commercial Market Vendors** (Refinitiv/LSEG, Bloomberg, RTI Business Enterprise, IndoPremier institutional API) | Licensed per-seat vendor agreements | Paid enterprise seat / commercial contract | Standardized broker summary & foreign flow feeds | **Supported via key-gated adapter** |
| 3. **Unofficial Web/App Scraping** (`stockbit.com` / reverse-engineered mobile APIs behind Cloudflare/login) | Violates platform ToS; brittle Cloudflare WAF blocks | Free/unofficial | Unacceptable legal, reliability, and security risk (violates R6) | **Rejected** |
| 4. **User-Owned Authorized CSV/JSON Import** (exported from user's own licensed securities broker terminal or IDX Portal) | Legal when imported from user's licensed account for personal analysis | User-supplied CSV (`session_date,broker_code,segment,investor_type,...`) | Deterministic `IdxAdapter::parse_broker_flow_csv` + SQLite `broker_flow` storage | **Implemented & Active** |

## Decision
1. **Do NOT scrape** Stockbit or reverse-engineer mobile broker endpoints.
2. Require a **read-only licensed key** (`idx_licensed_api_key`) plus licensed vendor endpoint configuration for automated live IDX broker summary pulls; mark live IDX broker summary **BLOCKED** in `docs/reality/REALITY_MATRIX.md` until the user provides a licensed subscription key and endpoint.
3. Preserve `IdxAdapter::parse_broker_flow_csv` (`market_plus_engine::import_idx_broker_csv`) as the legal personal-research import path for licensed broker exports.
4. Keep the mandatory disclosure on every summary: *"Broker codes aggregate multiple clients; estimated accumulation/distribution proxies do not identify beneficial owners or market-maker intent."*

## Exact Unblock Steps for User
1. Obtain a licensed BEI / vendor read-only data feed key (`idx_licensed_api_key`).
2. Save the read-only key in **Settings -> Data Providers -> IDX Licensed Key** (or export your broker's daily CSV in the documented 10-column schema and import via Markets -> Import Authorized CSV).
