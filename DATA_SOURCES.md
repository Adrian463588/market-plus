# Provider register and acquisition policy
Verified web evidence dated 2026-12-06; access/terms still require owner verification. No provider credentials supplied.
| Provider | Intended role | Gate |
|---|---|---|
| [IDX Data Services](https://data.idx.co.id/our_product.php?p=JNswtPv5ZbpTGUz) | Official market data, index/statistics licensing | Contract/display/non-display permission, historical membership |
| [IDX](https://www.idx.co.id/) | Official issuer filings/index announcements | Verify permitted download and actual publication dates |
| [Index Alpha](https://indexalpha.id/id/broker-summary-api) | IDX broker summary and foreign flow | Vendor advertises data from 2025-01-01; validate contract, quota, session segmentation, historical coverage |
| [Api.co.id](https://api.co.id/api-saham-indonesia/) | Alternative IDX prices, broker and index data | Verify rights, provider accuracy, plan coverage |
| [idxapi](https://idxapi.io/docs) | Normalized company statements | API key and coverage; reconcile original filing |
| [Binance](https://developers.binance.com/en/docs/introduction) | Public crypto OHLC/trades/books | Regional availability and terms; read-only market data |
| [Coinbase](https://help.coinbase.com/en/developer-platform/websocket-feeds/exchange) | Crypto venue comparison | Sequence semantics and coverage |
| [CoinGecko](https://docs.coingecko.com/) | Crypto reference market data | Candidate, verify plan/attribution |
| [OANDA](https://developer.oanda.com/rest-live-v20/introduction/) | FX quotes/history | Candidate, verify region/account/practice access; venue-specific |
| [SEC EDGAR](https://www.sec.gov/search-filings/edgar-application-programming-interfaces) | US filings | Candidate, fair-access policy and user-agent |
| [FRED](https://fred.stlouisfed.org/docs/api/fred/) | Macro data | Candidate, revision and series rights |
| [OpenSearch](https://opensearch.org/docs/latest/) | Optional indexing/search for filings/news | Candidate; not a market-data provider |
| Authorized news/RSS and public exchange announcements | Sentiment | Per-source terms, quote limits, timestamp and dedupe |

Data adapter acceptance: provider docs, contract/entitlement, rate limit, timezone, schema, historical depth, adjustment rules, redistribution, retention, error handling and actual captured sample hash. Store provenance. Do not scrape private endpoints or circumvent auth/paywalls. Data license separate from code license. Public APIs are not automatically unrestricted redistribution. Use user-owned credentials and licensed imports; no credential in GitHub. Demo uses public/authorized data only, and distribute derived report only if permitted.
