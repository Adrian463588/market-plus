# **Market Plus — Intelligent Trading & Quantitative Research Platform**

**Multi-Asset Market Intelligence, Quantitative Research, Algorithmic Trading & Local AI Workstation**

I recommend positioning this project as a **Bloomberg Terminal–inspired quantitative research workstation combined with TradingView-style charting, MetaTrader-style strategy automation, Indonesian broker-flow analytics, and an on-device AI financial research assistant.**

Rather than building another application that merely generates buy and sell signals, the platform should demonstrate competencies relevant to investment banking, equity research, quantitative development, asset management, financial technology, and professional trading.

The working name I propose is **Market Plus**, consistent with your other engineering portfolio projects.

[Fintech Dashboard UI: Dark & Light Theme by tubik on Dribbble](https://images.openai.com/static-rsc-4/cxy4E458LmzzsaEBdGMgLHfhvBF0S-ioPpNYLc87qeQ17ZHZBT41DYnEM-_dkRVw92_zsVCvsFXqyVxfHaCLjXz8ccwAmzcglFPUPUgf9Mctkm7NGGo4rtGnl-Vpd0FHwIBiy26Uv9FJNyEbLsqGN13AdrM36vJkoc3qmLEi72c?purpose=inline)

**Windows research workstation**

Rust, Tauri and interactive financial charting

[Cryptocurrency Trading Mobile App UI Kit by UI Workshop on Dribbble](https://images.openai.com/static-rsc-4/umuywXP011JeNIS8aPBOrBHcGr9tuDa3tLNyTW-D8nJlOm23PkxtEV9v21BzAmdifv3nyrbwqWilnHYNim2GP0MGjY0ylyrdYbTerRzP-Rv_513mJfHZ6gX7niprBO_m9xqCSdMNPdGVKRyQ7Q_hFVr9jAfJHhjXjRbc1QsSphE?purpose=inline)

**Android market intelligence**

Kotlin Multiplatform, Jetpack Compose and Rust

[New Course - Full-Time Trader Academy](https://images.openai.com/static-rsc-4/7Qg3rU8dqSDbwaTgc2gDAWv0yDT59oad4ybzwuKHDK2kcEEVd1MPcDJ3H1uT4S6fuJ_gRa4KCcAGQFLc7s0PQ2zOFs2DO0rSRtlDlVyQgQAsKDV4tQCqdYpwTSVbQK23vBVvX1pM2Mzg2qija1RLi_cR_LvU8Dza4IhZNhIJQvs?purpose=inline)

**Market microstructure**

Broker flow, accumulation, distribution and liquidity

[Quick guide on how to use Financial Analysis Templates - Koyfin](https://images.openai.com/static-rsc-4/2a_IjA6yC-465oiJRcd4jRIbMfLkMhMw77fD2ToY34b00PimFs6RYyR-_6U3EPijUlqI5VW-9RZI2HpabhYYF1sXc72MiwZeleorSEl0Fn2PqKACGNL3HiqO_Oo8E8Um3JQTR1N_pONR7fDjlmrJ-tk1x-gG0DmJU-kKcVvi_eI?purpose=inline)

**Fundamental research**

Financial statements, valuation and company screening

Visual references for the proposed design direction, not screenshots of an implemented Market Plus application.

## **1. Product vision**

| Specification             | Proposed implementation                              |
| ------------------------- | ---------------------------------------------------- |
| Product name              | Market Plus                                          |
| Repository name           | `market-plus`                                        |
| Windows application       | Rust + Tauri 2                                       |
| Android application       | KMP + Jetpack Compose                                |
| Shared computation engine | Rust                                                 |
| Asset classes             | Equities, cryptocurrency, forex                      |
| Priority equity market    | Indonesia Stock Exchange                             |
| Equity screening          | LQ45, KOMPAS100, IDX-listed equities                 |
| Charting                  | TradingView Lightweight Charts with custom tools     |
| Local AI desktop          | Ollama + Gemma 4                                     |
| Local AI mobile           | Gemma 4 E2B/E4B + LiteRT-LM                          |
| Quantitative ML           | Rust, ONNX Runtime, Candle                           |
| Trading automation        | Strategy engine, backtesting, paper trading          |
| Database                  | SQLite, DuckDB, Parquet                              |
| Design                    | Professional pastel financial dashboard              |
| Connectivity              | Local-first, internet-connected market-data adapters |
| Target initial release    | v0.1.0                                               |
| Target stable release     | v1.0.0                                               |

The distinction between **local-first** and fully offline is important. Indicators, downloaded financial reports, backtesting, portfolio analysis, and local AI inference can operate offline. Fresh prices, broker summaries, news, and exchange feeds require an internet connection.

## **2. Competitive product positioning**

**TradingView**

Advanced charting, indicators and drawing tools

**Bloomberg Terminal**

Market intelligence, financial research and valuation

**MetaTrader**

Automated strategies and trading signals

**Stockbit**

Indonesian equity research and broker-flow analysis

**QuantConnect**

Quantitative strategy development and backtesting

**Market Plus**

Unified research, local AI and multi-asset quantitative intelligence

Market Plus should adopt independently implemented capabilities from these product categories without copying proprietary source code, branding, paid indicators, or restricted market data.

The strongest differentiator for your portfolio would be the combination of **technical analysis, fundamental valuation, broker-flow analytics, quantitative validation, and explainable AI** in one research platform.

## **3. Download the complete engineering harness**

I have created a modular documentation package containing 13 Markdown files, designed to be used by agentic development environments such as Codex, Claude Code, Antigravity, and Cursor.

## **Market Plus — Engineering Harness**

13 Markdown documents · ZIP archive · December 2026PRD, architecture, database, design, research, methodology and execution instructions

Download complete engineering harness

### **Individual documentation files**

| Document             | Purpose                                                |
| -------------------- | ------------------------------------------------------ |
| PRD.md⁠              | Product requirements and acceptance criteria           |
| AGENTS.md⁠           | Mandatory agent development rules                      |
| ARCHITECTURE.md⁠     | System architecture, contracts and sequence diagrams   |
| DESIGN.md⁠           | Pastel design system and UI/UX specification           |
| DATABASE.md⁠         | Database schema, ERD and persistence                   |
| QUANT_AI.md⁠         | Quantitative finance, ML and AI methodology            |
| DATA_SOURCES.md⁠     | Market-data providers and API strategy                 |
| REFERENCES.md⁠       | 34 GitHub repository references                        |
| SKILLS.md⁠           | Agent skills, MCP and security governance              |
| ROADMAP.md⁠          | Sprint 0–9 development roadmap                         |
| QUALITY.md⁠          | Testing strategy and release gates                     |
| README.md⁠           | GitHub-ready project documentation draft               |
| EXECUTION_PROMPT.md⁠ | Master agentic development prompt and repository setup |

The documentation uses Mermaid diagrams, so architecture diagrams, sequence diagrams, ERDs and user flows can render directly on GitHub.

## **4. Comprehensive feature requirements**

### **A. Advanced technical analysis**

[Cách sử dụng và vẽ Fibonacci thoái lui (Fibonacci retracement) | EBC Financial Group](https://images.openai.com/static-rsc-4/L61XsiD6s5gvtTautQgb696tSpeaEE2zJd6yKIkxXejbxjo-582oR5tI6hoXiJCMK65DVPqA378Cvt8U-YZ8C_INk5DTMe1XTtbe4BuR18huna9FN7JQ-zpfCo_7hcwGcHLn5gZXrGxtgDZkfaxD9Ry37RsGCLjd65qpiAEllWw?purpose=inline)

[Валютная пара EUR/USD в ожидании решения ФРС: что говорят эксперты?](https://images.openai.com/static-rsc-4/q2lJ7I1oKnsun-St7QxXAje8V99X5u0dgef-Oz_FKmDS6Fj1I890qZscIg8FwLDOI5TVSfM37Mpd23iHAjdMGcRLkXeAPk1uQeDuTgEX-dJBu_Bx0zwQ5cS18zPri2aM4G7l81lEBDZCPDdzKMmUChB6V9xXjT3kVdR-xvVDnzc?purpose=inline)

[Orderflow/Market Profile｜EGG](https://images.openai.com/static-rsc-4/qmTquajWTMFCMHDbdJY0wSv_c1psbCiwNf8LZezLGtKIJeJRdHUsVIYHODjmLxxt0EgKpkXPBXK2Q3Jud3c38A4lPGkKrekb1hCrQPNoUXCx4p-UcbUfNooS2Rs7rEsGGTedBWrqAujbtpmEBFK9Gdw4ItthGgMNIA7fNGY7Kt8?purpose=inline)

15

| Category            | Features                                                                          |
| ------------------- | --------------------------------------------------------------------------------- |
| Moving averages     | SMA20, SMA30, SMA45, SMA50, SMA200, EMA, WMA                                      |
| Momentum            | RSI, MACD, Stochastic, ROC                                                        |
| Volatility          | Bollinger Bands, ATR                                                              |
| Trend               | ADX, Ichimoku, Supertrend candidates                                              |
| Volume              | OBV, VWAP, Volume Profile                                                         |
| Price levels        | Support, resistance, Fibonacci, pivot points                                      |
| Chart patterns      | Bull/bear flags, pennants, triangles, double tops and bottoms, head and shoulders |
| Wave analysis       | Elliott Wave candidate detection                                                  |
| Drawing tools       | Trendline, horizontal line, rectangle, channel, Fibonacci, annotations            |
| Timeframes          | Intraday, daily, weekly and monthly, subject to provider coverage                 |
| Analysis automation | Indicator combinations, alerts, pattern recognition, screeners                    |
| Research tools      | Historical replay, multi-chart comparison, strategy testing                       |

For charting, use [TradingView Lightweight Charts](https://github.com/tradingview/lightweight-charts?utm_source=chatgpt.com). It is open-source, but the full proprietary TradingView charting experience is not automatically included. Advanced drawing tools, indicator management and persistence must be implemented independently. Attribution requirements also apply.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+1



### **B. Fundamental analysis and equity research**

[EquiSpot - Analýza akcií a portfolio tracker](https://images.openai.com/static-rsc-4/bz3yMzt3Gy7zGwseBJnhD7O7M_1hampCq_tVVQERr4LOeHABXO3RLwp9Qx7rfS4XQ4LE2YOFutszwq0vFS1ssulq3G0rK4SFgzy1f70yoWXoDgKt_b4wVwduYzeRKxbSzF2jaCQTR4i8-0tEK7w-0oI4wrmLyi02YlMrOkOmD9o?purpose=inline)

[Walmart Undervalued 2025: WMT Stock Analysis | ValueSense](https://images.openai.com/static-rsc-4/Mi9AiR5PLs3dgrAmaHcD7aMKKENux_-fNQI9EINPVIA1B59h52CMPYpXB1oIN52xo0MB2_qlhevsGW38hF4pLiDCZilYn6VR5v7w9ZO-HgFJ14nVEeoZPAvMdhSxQDcVv-Arxaj5nX7rGIXkGIvVJko3-CRNBdlH-EYPwa8sph4?purpose=inline)

[The Geometry of Value: A 2026 Macro-Adjusted Valuation Framework](https://images.openai.com/static-rsc-4/Dr6sL42-6XwQaG1Cj3wYeUNcd21tC0tHFMpTchvOHmyRU7DTHHZrc51t4koJJV20WWlQJOlxZGLWYnTYR_Tg2ns8tnFpo-VEkGBUoP7dNHxeKT95h6Vmzq-pwoHtA4QLgreG_pxCYVkTF9MWJihmJg6DVsX0lqqOqqNuwvW43qE?purpose=inline)

13

This module is particularly valuable for investment banking, Big Four financial advisory and equity research roles.

| Module              | Analytics                                                    |
| ------------------- | ------------------------------------------------------------ |
| Income statement    | Revenue, COGS, gross profit, EBIT, EBITDA, net income        |
| Balance sheet       | Assets, liabilities, equity, debt and working capital        |
| Cash flow           | Operating, investing, financing cash flow and FCF            |
| Profitability       | ROA, ROE, ROIC, gross and net profit margin                  |
| Valuation           | P/E, P/B, EV/EBITDA, dividend yield                          |
| Growth              | YoY, QoQ, historical growth and CAGR                         |
| Financial health    | Debt-to-equity, liquidity, interest coverage                 |
| Banking analysis    | NIM, NPL, CAR, cost-to-income ratio                          |
| Financial modelling | DCF, comparable company analysis, sensitivity analysis       |
| Equity screening    | LQ45, KOMPAS100, sector and financial-ratio filters          |
| Reporting           | AI-assisted financial research reports with source citations |

The platform must preserve the actual publication dates of financial statements. A strategy backtested in June cannot use a quarterly report that was only released in August. This is essential for avoiding look-ahead bias.

### **C. Indonesian broker-flow intelligence — Bandarmology**

[Butuh Aplikasi Bandarmology? Coba Fitur Bandar Detector di Stockbit — Stockbit Snips | Berita Saham](https://images.openai.com/static-rsc-4/4F7rF-Vl3AUOuqaq85gIA_e__my64nCBm8fpCzfQmH1WffI1k6Zbn7WqBlmGUpiFAisRTvm6xwSUeMdmMftPBTVadM4GrXw3rzKlV1sqj-r3V5mG-LX_HfGLKS3nV8ezc-YzA4PP-YUSLNMM4tidCSp7Wb9nDcZEMZEP_Sbkt7U?purpose=inline)

[Intip Siapa yang Mengontrol Harga Saham Lewat Ajaib Terminal dengan Inventory Analysis - Ajaib](https://images.openai.com/static-rsc-4/JUgbYO0YlXFe0sZDiJApfh8gVWlABLZvo8tcTLZs7vOKpsirnaJW6I3m9EfLs9iBUf1l6SfkfdaCe3v2imVZZBOgZBbsTSYhc5DXZbBqvoNNUj9KZFB5WdPCLP4DAzezCQwpXvtkWKLaCVeXmAJZYo-G3Er1VLLsXyq-OMU9d_A?purpose=inline)

[Mendulang Cuan Lewat Strategi Bandarmology — Stockbit Snips | Berita Saham](https://images.openai.com/static-rsc-4/wXzq5VdDne0wGtkcRgAxQYPZ2sONwYqm1txmJ7x6rT3qrdi1weyNdIYppWJZ5v78qpUu53g5VunEHoE-jkFQMJOFywPTbNQiEF-5Mfn1nAzeuBojqntKA0GTaZ1EABGzAD8JxFliywX1e_aCtFLhnzPNeK0cu_1NrXEP0Ag-m2g?purpose=inline)

12

This is one of the features that could distinguish Market Plus from generic international trading applications.

| Feature                   | Function                                          |
| ------------------------- | ------------------------------------------------- |
| Broker summary            | Rank brokers by buy/sell volume and value         |
| Broker flow               | Track historical net buying and selling           |
| Accumulation proxy        | Identify persistent net-buying broker cohorts     |
| Distribution proxy        | Identify persistent net-selling broker cohorts    |
| Foreign flow              | Monitor foreign net buy and sell activity         |
| Broker concentration      | Measure transaction concentration                 |
| Average transaction price | Compare broker average prices with current prices |
| Cross-stock analysis      | Track activity across LQ45 and KOMPAS100          |
| Flow divergence           | Compare broker activity against price trends      |

**Example broker-flow calculation:**

\\[ \text{Net Broker Value}=\text{Buy Value}-\text{Sell Value} \\]

A positive value for a selected broker or group indicates net buying during the selected period. However, broker codes represent multiple customers and do not establish the identity or intentions of a particular market maker.

The platform should therefore display *estimated accumulation*, *estimated distribution* and the supporting evidence rather than claim it has identified a hidden market maker.

I found several potentially useful Indonesian data providers, including Index Alpha, which advertises broker-summary history starting on January 1, 2025, and Api.co.id, which advertises broker-flow, foreign-flow and index membership endpoints.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://indexalpha.id\&sz=32)

indexalpha.id+1



### **D. Cryptocurrency market intelligence**

[Quantower DOM Surface. The heatmap of market liquidity](https://images.openai.com/static-rsc-4/CpE5iBp0S5BLd2aDLm-iw8cSsSQcCxcJK0r8pGsd6p266nc7OZx7MrkgmmvNCZ-kl_fCE_f1lJH6Jr0nJc5_9iTlDM4JFhBRAEOA_qYjOvApxDIa8wfHou4PyaFzifOkfGW_o1yQo_T5qu85HEGDClp9bvPckPcvGWo6lleM_e4?purpose=inline)

[Why do Trump’s steep tariff hikes cause the crypto market to tumble?](https://images.openai.com/static-rsc-4/4wevejmFa5KwqRo1K_7MjD3S3IXiiM0_d8gZTe69-nDHCAPFd8A3jNtFYt3491zLni_JCw23G-2oSHPMiN2sNyE6F7CLlGi_oPk18Q-GAvOkxh67O2AdOo7owFdjQev7C8ZTCANg2KtjjUOncPubHJsHDw9vq5TEif0NSGV4rN0?purpose=inline)

[FeelBit - UX/UI Dashboard Design for Crypto Insights by Lika Chernysheva on Dribbble](https://images.openai.com/static-rsc-4/sgFOuwUkB_B_kH0Jc2s_kDS7APVegJvfgnx802p66Yi6ypZkrNcNWvfCdwu0ot4JCI_yAL5GHZ06KlhLFBwzSRtzC7H5Ydda80L0AnG3LjwMR8uFismONnNhqnOyc7_JLb5NmKfKbR1ZhVfQ6P12XF80yX1LELTlBJWC5xJDKZk?purpose=inline)

16

| Feature                  | Purpose                                     |
| ------------------------ | ------------------------------------------- |
| Order book               | Bid and ask liquidity                       |
| Order-book imbalance     | Relative buying/selling depth               |
| Cumulative Volume Delta  | Trade aggressor activity                    |
| Open interest            | Outstanding derivatives positions           |
| Funding rate             | Perpetual futures positioning               |
| Liquidity heatmap        | Distribution of displayed liquidity         |
| Spread analysis          | Market liquidity conditions                 |
| Sentiment analysis       | News and social-market sentiment            |
| On-chain analysis        | Public blockchain activity where available  |
| Cross-exchange analytics | Price and liquidity differences             |
| Market regime            | Trending, ranging and volatility conditions |

One useful quantitative metric is order-book imbalance:

### **Interactive order-book imbalance calculator**

Illustrative data — not live exchange information

Bid depth

**650**

Ask depth

**350**

Imbalance

# **30.00%**

Displayed liquidity

## **Bid dominant**

\\[ I=\frac{V\_{bid}-V\_{ask}}{V\_{bid}+V\_{ask}} \\]

Displayed liquidity can change or disappear. Imbalance alone does not reliably predict the next price movement.

### **E. Quantitative strategy and automated trading bots**

The first stable release should include a full strategy engine operating in paper-trading mode.

- Rule-based strategy builder and automated signal screening.
- Historical backtesting with transaction fees, spreads and slippage.
- Parameter sensitivity analysis and walk-forward validation.
- Portfolio allocation, risk limits, position sizing and drawdown monitoring.
- Automated paper-trading bots, trade journals and performance reports.
- Reproducible research with recorded strategy versions, datasets and assumptions.

NautilusTrader and Barter are particularly suitable architectural references because both implement event-driven trading and backtesting using Rust.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://nautilustrader.io\&sz=32)

NautilusTrader+1



## **5. System architecture**

I recommend **Clean Architecture with a modular monolith and an event-driven market-data engine**, rather than introducing microservices unnecessarily.

MARKET PLUS — SYSTEM ARCHITECTURE

IDX / Equity APIs

Crypto exchanges

Forex APIs

**Data ingestion and normalization**

REST · WebSocket · Filing import · Validation · Provenance

**Rust event-driven analytics core**

Technical analysis

Fundamental analysis

Broker-flow engine

Market sentiment

Strategy & backtesting

Portfolio & risk

**Local storage**

SQLite · DuckDB · Parquet

**Local AI engine**

Gemma 4 · ONNX · Ollama · LiteRT

**Windows**

Tauri + Rust + Chart UI

**Android**

KMP + Compose + Rust FFI

### **Recommended technology stack**

| Layer                   | Framework or technology          |
| ----------------------- | -------------------------------- |
| Desktop framework       | Tauri 2                          |
| Desktop frontend        | TypeScript, React or SolidJS     |
| Financial charts        | Lightweight Charts               |
| Android architecture    | KMP, Jetpack Compose, MVVM       |
| Kotlin–Rust integration | Mozilla UniFFI                   |
| Core processing         | Rust                             |
| Async runtime           | Tokio                            |
| HTTP client             | Reqwest                          |
| WebSocket               | Tokio Tungstenite                |
| ORM and SQL access      | SQLx                             |
| Financial arithmetic    | rust_decimal                     |
| Transactional database  | SQLite                           |
| Analytical database     | DuckDB                           |
| Historical data         | Apache Parquet                   |
| Serialization           | Serde                            |
| Local machine learning  | Candle, ONNX Runtime             |
| Desktop LLM             | Ollama                           |
| Android LLM             | LiteRT-LM                        |
| Document search         | SQLite FTS5, optional OpenSearch |
| Observability           | Tracing, structured logs         |
| CI/CD                   | GitHub Actions                   |

**Why not build absolutely everything in Rust?** Rust should be responsible for the financial computation, strategy engine, persistence, networking and shared business logic. The charting frontend benefits from mature JavaScript financial-chart libraries, while Android benefits from native Jetpack Compose components.

That combination delivers a stronger application than forcing every layer to use a single programming language.

### **Proposed repository structure**

```
market-plus/
├── AGENTS.md
├── PRD.md
├── README.md
├── Cargo.toml
├── apps/
│   ├── desktop/
│   │   ├── src-tauri/
│   │   └── ui/
│   └── mobile/
│       ├── shared/
│       └── androidApp/
├── crates/
│   ├── domain/
│   ├── application/
│   ├── market-data/
│   ├── indicators/
│   ├── patterns/
│   ├── fundamentals/
│   ├── flow/
│   ├── strategy/
│   ├── backtest/
│   ├── risk/
│   ├── ml/
│   ├── retrieval/
│   ├── storage/
│   └── ffi/
├── contracts/
├── migrations/
├── specs/
├── docs/
├── tests/
│   ├── golden/
│   ├── contract/
│   └── e2e/
└── .github/
    └── workflows/
```

## **6. AI and machine learning architecture**

### **Gemma 4 availability in December 2026**

Google officially documents Gemma 4 E2B and E4B for mobile and edge devices through LiteRT-LM. Larger Gemma 4 variants target workstations and consumer GPUs.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://developers.google.com\&sz=32)

Google for Developers+1



The name **Gemma 4 E2B8** you mentioned is not a model identifier I have verified. I have therefore specified E2B and E4B, with configurable quantization and model selection.

**Windows inference**

Runtime

Ollama

Initial model

Gemma 4 E2B

Optional upgrade

Gemma 4 E4B

**Android inference**

Runtime

Google LiteRT-LM

Initial model

Gemma 4 E2B

Optional upgrade

E4B on capable devices

For your HP Omen with RTX 2060 and 16 GB RAM, start with the smaller E2B model and benchmark E4B before making it the default. Actual inference performance has not been measured on your device.

### **Separate AI into three responsibilities**

| Engine                            | Responsibility                                                                |
| --------------------------------- | ----------------------------------------------------------------------------- |
| Deterministic quantitative engine | Calculate indicators, ratios, order flow and risk accurately                  |
| Statistical ML engine             | Learn patterns, classify market regimes and produce validated probabilities   |
| Gemma LLM research assistant      | Explain findings, summarize filings, synthesize evidence and generate reports |

The local LLM should **not** be the component directly calculating financial ratios or determining and executing orders.

Instead, Rust calculates the financial evidence, the ML model produces validated statistical outputs, and Gemma explains those results in natural language.

### **Illustrative signal interface**

### **Multi-factor research signal**

Illustrative

Adjust the hypothetical input scores to explore how a weighted research engine could behave.

Technical analysis

35% weight

75

Fundamental analysis

30% weight

65

Broker flow

25% weight

80

Market sentiment

10% weight

55

Combined research score

# **71.3 / 100**

**Bullish candidate**

Reset exampleThese weights and thresholds are illustrative, not empirically validated. The score is not a probability of profit or an actionable trade recommendation.

The production version must validate weights against historical, out-of-sample data and support abstention when inputs are stale, unavailable or contradictory.

The Ollama registry also confirms these available model identifiers:&#x20;

[image](https://www.google.com/s2/favicons?domain=https://ollama.com\&sz=32)

Ollama+2



```
ollama run gemma4:e2b
```

For the 8-bit quantized variant you may have been referring to:

```
ollama run gemma4:e2b-it-q8_0
```

The smaller quantized variant is also available:

```
ollama run gemma4:e2b-it-q4_K_M
```

Benchmark memory consumption, inference latency, tokens per second and financial explanation accuracy before selecting a production default.

## **7. Market-data API research**

One of the most important architectural decisions is separating the market-data providers from the analytical engine. This allows users to switch providers without rewriting the entire application.

| API provider                                                                  | Data                                         | Priority |
| ----------------------------------------------------------------------------- | -------------------------------------------- | -------- |
| [IDX Data Services](https://data.idx.co.id/?utm_source=chatgpt.com)           | Official Indonesian equity market data       | P0       |
| [Index Alpha](https://indexalpha.id/?utm_source=chatgpt.com)                  | Broker summary, foreign flow                 | P0       |
| [Api.co.id](https://api.co.id/api-saham-indonesia/?utm_source=chatgpt.com)    | IDX prices, broker flow, indices             | P0       |
| [IDX API](https://idxapi.io/docs?utm_source=chatgpt.com)                      | Financial statements and company information | P0       |
| [Binance API](https://developers.binance.com/?utm_source=chatgpt.com)         | Crypto prices, trades, order books           | P0       |
| [Coinbase API](https://docs.cdp.coinbase.com/?utm_source=chatgpt.com)         | Cryptocurrency market data                   | P1       |
| [CoinGecko API](https://docs.coingecko.com/?utm_source=chatgpt.com)           | Cryptocurrency market research               | P1       |
| [OANDA API](https://developer.oanda.com/?utm_source=chatgpt.com)              | Forex prices and historical data             | P1       |
| [SEC EDGAR](https://www.sec.gov/edgar?utm_source=chatgpt.com)                 | US corporate filings                         | P1       |
| [FRED API](https://fred.stlouisfed.org/docs/api/fred/?utm_source=chatgpt.com) | Macroeconomic indicators                     | P1       |
| [OpenSearch](https://opensearch.org/?utm_source=chatgpt.com)                  | Financial document and news retrieval        | P2       |

IDX, Index Alpha, Api.co.id and idxapi have documented offerings relevant to the Indonesian equity requirements. Binance and Coinbase also document exchange market-data interfaces.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://data.idx.co.id\&sz=32)

data.idx.co.id+5



The remaining providers are integration candidates whose pricing, regional availability, permissions and coverage should be checked during Sprint 0.

**Important:** open-source application code does not make exchange data unrestricted. IDX distinguishes between market-data display and non-display licensing. You must account for those permissions before distributing the application publicly with integrated IDX data.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://data.idx.co.id\&sz=32)

data.idx.co.id



## **8. GitHub reference repositories — 34 projects**

I have identified 34 reference repositories, exceeding your minimum requirement of 20. The complete register is included in `REFERENCES.md`, with individual implementation purposes and verification status.

### **Tier S — Primary architectural references**

[Longbridge Terminal: Rust-based TUI for Stock Trading | Ratatui posted on the topic | LinkedIn](https://images.openai.com/static-rsc-4/qIgksfbsGnToLLrcJFZtn0dXqL94BLLnnYITle9YaDmEyaWtUjRo9TllpYQhb5Gc9fZMML6hAOLXFeiPazTXPSfELz-ZqsuodkMT80gc8MG9zhI2Brhji9mYtZ1BdOv0FOQe_xhMCHpm6EEgXdlrTEc1OD2vtHgwt1qAOdASwAA?purpose=inline)

**1. [Terminal-rs](https://github.com/michaelshimeles/terminal-rs?utm_source=chatgpt.com)**

Rust-based Bloomberg-style financial terminal. Particularly relevant to your intended desktop application and keyboard-driven financial analysis.

Study: charting architecture, terminal workspace and multi-asset analytics.

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub

[Open-Source Finance Terminal for Desktop & TUI | Gloomberb](https://images.openai.com/static-rsc-4/1MrsyBQL4qjdei_mzVDR-HTqWpZILZ2DMhAzuYY18aVm4O6GjpprxefPAUzdi36KfB3ltz5wS3MICa4DGeCp1a_UdElkC2HQIDc8Rkjexf1BcFtZrgo8abF7MzG7gJ_5_2MTqXqunbmWbeqFAmZ7l0nLYgDCLYbNnMSMFIRprMY?purpose=inline)

**2. [Opentern](https://github.com/ahaan-shah/opentern?utm_source=chatgpt.com)**

Local-first trading analysis terminal with financial charts, strategy backtesting, paper trading and Rust-based technical indicators.

Study: local-first design, chart scripting and strategy testing.

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub

[lightweight-charts/src/api/candlestick-series-api.ts at master · tradingview/lightweight-charts · GitHub](https://images.openai.com/static-rsc-4/0W4rVURC4UfjAzSYv_wFbCpohoIDM0OCYmTS6kwOB7qYzleLDH1qFpIDkPZjNjq0Dovg7W6zmpmfNl9b37pT6Rdpd-asVrkJIgy6J1nrPlo_ZBmY6uH-cgmsxKFd88DdxjmRoP7onb0UvJPc_z9MHKj8UwgGXN1zLXBSKEyia6Y?purpose=inline)

**3. [TradingView Lightweight Charts](https://github.com/tradingview/lightweight-charts?utm_source=chatgpt.com)**

Open-source high-performance financial chart rendering.

Study: rendering, chart primitives, overlays and drawing tools.

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub

[NautilusTrader 评测、价格与替代工具 (2026) | utilo](https://images.openai.com/static-rsc-4/GGELBE9UvtBrlvlqk6jXT8vi0jy1l02r4-XdbOS488lWEV4-YuSbn59jAa9hnUqFeTbamB-m7Cx-w5ipsR6qHuDLWTJUuE6An1gU9Dpi_Vx0A1BE6rEQQHjYYnnQjbAEf8NdtU4V_ZpR8txeaN57MZ8iY4_LZOXL3H3wJMXzLLE?purpose=inline)

**4. [NautilusTrader](https://github.com/nautechsystems/nautilus_trader?utm_source=chatgpt.com)**

High-performance event-driven trading and backtesting engine with a Rust core.

Study: event sourcing, deterministic execution, backtesting and risk.

[image](https://www.google.com/s2/favicons?domain=https://nautilustrader.io\&sz=32)

NautilusTrader

[GitHub - barter-rs/barter-rs: Open-source Rust framework for building event-driven live-trading & backtesting systems · GitHub](https://images.openai.com/static-rsc-4/MoeBwIZ62ggDpdjzdmWGJGOfi886N7jg0Ou6R2llI8gj4eqv4rikf1eygIg7cMdfZXpo43AaUOc6sszRNcO1N5VnIRuITlt7_ekmTS41mc0sTo33u4m3Kqfo99feqohjRlIKMELDyUVviHc9AY6SL9M6S24Su2ysFDMViWFreVE?purpose=inline)

**5. [Barter](https://github.com/barter-community/barter?utm_source=chatgpt.com)**

Modular Rust framework for algorithmic trading and backtesting.

Study: exchange connectors, asynchronous market events and strategy interfaces.

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub

### **Remaining reference repositories**

| No. | GitHub repository                                                                                 | Feature reference                |
| --- | ------------------------------------------------------------------------------------------------- | -------------------------------- |
| 6   | [OpenCharts](https://github.com/dylanpersonguy/OpenCharts?utm_source=chatgpt.com)                 | Chart drawing and paper trading  |
| 7   | [Quant Terminal](https://github.com/scilear/quant-terminal?utm_source=chatgpt.com)                | Indicators, screeners and replay |
| 8   | [KLineChart](https://github.com/klinecharts/KLineChart?utm_source=chatgpt.com)                    | Candlestick chart overlays       |
| 9   | [rust_bt](https://github.com/jensnesten/rust_bt?utm_source=chatgpt.com)                           | Rust backtesting                 |
| 10  | [RustQuant](https://github.com/avhz/RustQuant?utm_source=chatgpt.com)                             | Quantitative finance mathematics |
| 11  | [Finalytics](https://github.com/Nnamdi-sys/finalytics?utm_source=chatgpt.com)                     | Financial analytics in Rust      |
| 12  | [ta-rs](https://github.com/greyblake/ta-rs?utm_source=chatgpt.com)                                | Technical indicators in Rust     |
| 13  | [TA-Lib](https://github.com/TA-Lib/ta-lib?utm_source=chatgpt.com)                                 | Indicator validation             |
| 14  | [CCXT](https://github.com/ccxt/ccxt?utm_source=chatgpt.com)                                       | Multi-exchange API abstraction   |
| 15  | [Freqtrade](https://github.com/freqtrade/freqtrade?utm_source=chatgpt.com)                        | Automated crypto strategies      |
| 16  | [Hummingbot](https://github.com/hummingbot/hummingbot?utm_source=chatgpt.com)                     | Market microstructure            |
| 17  | [QuantConnect LEAN](https://github.com/QuantConnect/Lean?utm_source=chatgpt.com)                  | Institutional-style backtesting  |
| 18  | [VectorBT](https://github.com/polakowo/vectorbt?utm_source=chatgpt.com)                           | Quantitative research            |
| 19  | [Backtesting.py](https://github.com/kernc/backtesting.py?utm_source=chatgpt.com)                  | Strategy evaluation              |
| 20  | [Jesse](https://github.com/jesse-ai/jesse?utm_source=chatgpt.com)                                 | Crypto strategy framework        |
| 21  | [Microsoft Qlib](https://github.com/microsoft/qlib?utm_source=chatgpt.com)                        | AI quantitative investment       |
| 22  | [FinRL](https://github.com/AI4Finance-Foundation/FinRL?utm_source=chatgpt.com)                    | Reinforcement learning research  |
| 23  | [QuantStats](https://github.com/ranaroussi/quantstats?utm_source=chatgpt.com)                     | Portfolio performance reports    |
| 24  | [PyPortfolioOpt](https://github.com/robertmartin8/PyPortfolioOpt?utm_source=chatgpt.com)          | Portfolio optimization           |
| 25  | [OpenBB](https://github.com/OpenBB-finance/OpenBB?utm_source=chatgpt.com)                         | Financial data infrastructure    |
| 26  | [Fincept Terminal](https://github.com/Fincept-Corporation/FinceptTerminal?utm_source=chatgpt.com) | Financial research terminal      |
| 27  | [Binance Spot API Docs](https://github.com/binance/binance-spot-api-docs?utm_source=chatgpt.com)  | Exchange data contracts          |
| 28  | [Ollama](https://github.com/ollama/ollama?utm_source=chatgpt.com)                                 | Local LLM inference              |
| 29  | [LiteRT-LM](https://github.com/google-ai-edge/LiteRT-LM?utm_source=chatgpt.com)                   | Android local inference          |
| 30  | [Hugging Face Candle](https://github.com/huggingface/candle?utm_source=chatgpt.com)               | Rust machine learning            |
| 31  | [Mozilla UniFFI](https://github.com/mozilla/uniffi-rs?utm_source=chatgpt.com)                     | Kotlin–Rust bindings             |
| 32  | [Tauri](https://github.com/tauri-apps/tauri?utm_source=chatgpt.com)                               | Windows desktop framework        |
| 33  | [DuckDB](https://github.com/duckdb/duckdb?utm_source=chatgpt.com)                                 | Analytical database              |
| 34  | [OpenSearch](https://github.com/opensearch-project/OpenSearch?utm_source=chatgpt.com)             | Document retrieval and indexing  |

Several of the quantitative projects were also surfaced in recent 2026 repository indexes. The tiers above reflect suitability for Market Plus, not a GitHub popularity ranking. Not every candidate has been individually audited or built.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+4



I would prioritize **Terminal-rs, Opentern, NautilusTrader, Barter, Lightweight Charts and Microsoft Qlib** before studying the remaining projects.

## **9. Mandatory skills and modern development methodology**

The proposed approach is **Spec-Driven Development + Harness Engineering + Context Engineering + TDD**, using event-driven architecture specifically for streaming financial data and strategy execution.

### **Agent skills registry**

| Category            | Skill or repository                                                                                | Application                             |
| ------------------- | -------------------------------------------------------------------------------------------------- | --------------------------------------- |
| Engineering         | [Karpathy Guidelines](https://github.com/multica-ai/andrej-karpathy-skills?utm_source=chatgpt.com) | Simplicity and surgical changes         |
| Engineering         | [Matt Pocock Skills](https://github.com/mattpocock/skills?utm_source=chatgpt.com)                  | Domain modelling, TDD, debugging        |
| Engineering         | [Addy Osmani Agent Skills](https://github.com/addyosmani/agent-skills?utm_source=chatgpt.com)      | Define, plan, build, verify, ship       |
| Engineering         | [Superpowers](https://github.com/obra/superpowers?utm_source=chatgpt.com)                          | Implementation and review workflows     |
| Specification       | [GitHub Spec Kit](https://github.com/github/spec-kit?utm_source=chatgpt.com)                       | Greenfield development                  |
| Specification       | [OpenSpec](https://github.com/Fission-AI/OpenSpec?utm_source=chatgpt.com)                          | Specification-driven changes            |
| Code intelligence   | [Graphify](https://github.com/Graphify-Labs/graphify?utm_source=chatgpt.com)                       | Codebase knowledge graph                |
| Code intelligence   | [Understand Anything](https://github.com/Egonex-AI/Understand-Anything?utm_source=chatgpt.com)     | Architectural understanding             |
| Agent workflow      | [Gstack](https://github.com/garrytan/gstack?utm_source=chatgpt.com)                                | Product, engineering and QA review      |
| Context efficiency  | [Caveman](https://github.com/JuliusBrussee/caveman?utm_source=chatgpt.com)                         | Internal context compression            |
| Reverse engineering | [REA](https://github.com/Graphify-Labs/rea?utm_source=chatgpt.com)                                 | Authorized feature analysis             |
| Reverse engineering | [REA Skill](https://github.com/smartworldarafath/REA_Skill?utm_source=chatgpt.com)                 | Additional candidate analysis workflows |
| Reverse engineering | [Ghidra](https://github.com/NationalSecurityAgency/ghidra?utm_source=chatgpt.com)                  | Authorized binary analysis              |
| Reverse engineering | [JADX](https://github.com/skylot/jadx?utm_source=chatgpt.com)                                      | Authorized Android analysis             |
| UI/UX               | [Impeccable](https://github.com/pbakaus/impeccable?utm_source=chatgpt.com)                         | Design critique and refinement          |
| UI/UX               | [Taste Skill](https://github.com/Leonxlnx/taste-skill?utm_source=chatgpt.com)                      | Art direction and design quality        |
| UI/UX               | [UI/UX Pro Max](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill?utm_source=chatgpt.com)    | Design systems                          |
| UI/UX               | [Unslop](https://github.com/heydamir/unslop?utm_source=chatgpt.com)                                | Anti-slop interface refinement          |
| Copywriting         | Humanizer                                                                                          | Natural financial explanations          |
| Platform            | [OpenAI Skills](https://github.com/openai/skills?utm_source=chatgpt.com)                           | Agent engineering                       |
| Platform            | [Vercel Agent Skills](https://github.com/vercel-labs/agent-skills?utm_source=chatgpt.com)          | Frontend best practices                 |
| Discovery           | [Skills Leaderboard](https://skills.sh/?utm_source=chatgpt.com)                                    | Skill discovery and evaluation          |

Addy Osmani's skills explicitly cover a spec-to-release lifecycle. Recent agent-skill catalogs also surface Matt Pocock, Superpowers, Karpathy-derived guidelines, Gstack, Graphify and design-focused skills.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub+4



Graphify Labs also maintains REA, providing a relevant reference for authorized feature discovery.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://github.com\&sz=32)

GitHub



These tools should not all be installed indiscriminately. Select one primary workflow per responsibility, inspect source code and permissions, and pin approved versions. Humanizer, Google Skills, Reverse Skill and other ambiguous package names still require exact upstream identification.

### **Modern agentic engineering lifecycle**

01

**Product discovery**

PRD, requirements, market research

02

**Specification**

Spec Kit, acceptance criteria, domain models

03

**Architecture**

ADR, contracts, database, threat model

04

**Context engineering**

AGENTS.md, Graphify, relevant code context

05

**Test-driven development**

Failing test, implementation, refactoring

06

**UI/UX engineering**

Design tokens, Figma, platform-specific UI

07

**Integration**

Real providers, Rust core, frontend connectivity

08

**Independent verification**

Regression, security, E2E, benchmarks

09

**Release engineering**

Versioning, documentation, signed artifacts

10

**Continuous improvement**

Monitoring, change specifications, feedback

For benchmark-driven engineering, track development lead time, escaped defects, regression rates, failed changes, agent task success, token consumption and human review effort. Popularity on a skills leaderboard is not itself proof of engineering quality.

## **10. Professional UI/UX design system**

The desired visual direction is **institutional finance × modern minimalism × pastel Bento layout**.

Proposed Market Plus color tokens

Canvas

\#F7F8FC

Surface

\#FFFFFF

Pastel blue

\#E4ECFF

Lavender

\#EEE8FA

Mint

\#E3F4EE

Primary

\#3455A4

Ink

\#17243B

Muted

\#53647A

### **Interactive desktop design concept**

iframe

This is an interactive design concept, not an implemented trading application. The displayed values are illustrative.

For production, the desktop workspace should feature resizable panels, keyboard navigation, persistent drawings and compact financial tables. Android should use native touch gestures, contextual bottom sheets and responsive layouts rather than merely shrinking the desktop interface.

## **11. Development roadmap — Sprint 0 to Sprint 9**

00

Sprint 0

**Foundation & technical discovery**

Repository, API validation, licensing, architecture, skills, CI

01

Sprint 1

**Rust backend engine**

Domain models, database, real-data ingestion, event engine

02

Sprint 2

**Windows charting workstation**

Design system, interactive charts, watchlists, drawing tools

03

Sprint 3

**Technical analysis engine**

Indicators, patterns, screeners, signal validation

04

Sprint 4

**IDX research & bandarmology**

LQ45, KOMPAS100, financial statements, broker-flow analysis

05

Sprint 5

**Crypto & forex intelligence**

Order book, market microstructure, sentiment and FX

06

Sprint 6

**Quantitative trading engine**

Backtesting, paper bots, portfolio and risk management

07

Sprint 7

**Machine learning & local AI**

Gemma, Ollama, ONNX, grounded financial reports

08

Sprint 8

**Android application**

KMP, Jetpack Compose, Rust FFI, LiteRT-LM

09

Sprint 9

**Production hardening & release**

Security, regression, E2E, documentation, Windows EXE and Android APK

### **Release versioning**

| Version  | Target milestone                            |
| -------- | ------------------------------------------- |
| `v0.1.0` | Desktop charting and technical analysis MVP |
| `v0.2.0` | IDX fundamental and broker-flow analysis    |
| `v0.3.0` | Multi-asset market intelligence             |
| `v0.4.0` | Quantitative backtesting and paper bots     |
| `v0.5.0` | Local ML and AI analyst                     |
| `v0.6.0` | Android application                         |
| `v1.0.0` | Verified stable release                     |

Live real-money trading would require a separate release specification, regulated broker connectivity, stronger operational safeguards and legal review. It should not be necessary to demonstrate quantitative engineering competency.

## **12. Testing and quality assurance**

Considering your previous QA engineering experience, make the verification evidence itself a major part of the portfolio.

### **Release acceptance checklist**

0/15

Rust formatting, Clippy and unit tests

Indicator parity against independent reference calculations

Market-data API contract and integration tests

WebSocket disconnect, gap recovery and replay tests

Financial statement reconciliation

Look-ahead and survivorship bias checks

Backtesting determinism, fees and slippage tests

Paper execution and risk-limit tests

Frontend lint, type checking and E2E tests

Android instrumentation and FFI parity tests

Local AI factuality and prompt-injection tests

Security scanning, SBOM and dependency review

Accessibility and screenshot regression

Real-data end-to-end acceptance testing

Windows installer and Android APK verification

All gates start unchecked because implementation and testing have not yet been performed.

The quantitative engine should additionally report maximum drawdown, Sharpe ratio, annualized return, volatility, turnover, profit factor, exposure and benchmark comparisons. Any predictive ML model should undergo chronological out-of-sample validation and calibration testing.

## **13. GitHub repository best practices**

**Repository name:** `market-plus`

**Repository description:**

Local-first multi-asset quantitative research workstation built with Rust, Tauri and Kotlin Multiplatform — featuring advanced financial charting, IDX broker-flow analytics, fundamental valuation, reproducible backtesting, paper trading and on-device AI.

**GitHub topics:**

rust

tauri

kotlin-multiplatform

jetpack-compose

quantitative-finance

algorithmic-trading

technical-analysis

fundamental-analysis

market-data

backtesting

paper-trading

local-ai

machine-learning

idx

cryptocurrency

forex

The supplied README and execution prompt contain repository initialization guidance, GitHub CLI commands, release instructions, a Mermaid user-flow diagram and documentation links.

The README should eventually contain genuine application screenshots, performance benchmark results, architecture diagrams, downloadable installers, a quick-start guide, known limitations and author information.

## **14. How this project strengthens your portfolio**

| Target career               | Features to highlight                                       |
| --------------------------- | ----------------------------------------------------------- |
| Investment banking          | DCF valuation, comparable companies, financial modelling    |
| Equity research             | Fundamental analysis, LQ45 screening, research reports      |
| Big Four financial advisory | Financial statement analytics and valuation                 |
| Quantitative developer      | Rust analytics, event-driven processing, backtesting        |
| Trading analyst             | Market microstructure, indicators, broker-flow analytics    |
| AI/ML engineer              | Financial sentiment, statistical learning, local LLM        |
| Software engineer           | Rust, KMP, modular architecture, desktop/mobile integration |
| QA engineer / SDET          | Quantitative validation, contract testing, E2E automation   |
| DevSecOps engineer          | CI/CD, SBOM, security, release engineering                  |

The most impressive demonstration would not be a chatbot that tells recruiters when to buy Bitcoin. It would be a reproducible research workflow that takes actual market data, evaluates a strategy without look-ahead bias, incorporates realistic execution costs, measures risk and produces a transparent financial research report.

## **15. Start the development**

Download and extract the complete harness into your project workspace.

**Market Plus — Complete Harness**

13 Markdown documents

Download ZIP⁠

Then provide the following instruction to your coding agent:

Act as a senior quantitative software engineer, financial systems analyst, Rust architect, Kotlin Multiplatform engineer, UI/UX designer, QA architect, and DevSecOps engineer.

Read AGENTS.md, PRD.md, ARCHITECTURE.md, DATABASE.md, DESIGN.md, QUANT_AI.md, DATA_SOURCES.md, REFERENCES.md, SKILLS.md, ROADMAP.md, QUALITY.md, README.md, and EXECUTION_PROMPT.md in their entirety.

Begin with Sprint 0 and follow the complete development roadmap sequentially.

Use Spec-Driven Development, Harness Engineering, Context Engineering, Test-Driven Development, Clean Architecture, SOLID, DRY, KISS, YAGNI, and Event-Driven Architecture where appropriate.

Verify the provenance, permissions, compatibility, licensing, and security of every external skill, MCP server, library, and reference repository before use.

Prioritize backend correctness, real market-data acquisition, deterministic financial computation, and independently validated quantitative analysis. Then implement the professional UI/UX, integrate the frontend and backend, and verify complete end-to-end functionality.

Do not introduce dummy production data, fake API integrations, unfinished placeholders, fabricated test results, or generic AI-generated design.

Keep existing functionality intact. Record blockers explicitly. Do not publish a release until all mandatory acceptance criteria and quality gates have passed.

The final deliverables are a working Windows desktop application, an Android application, reproducible quantitative research demonstrations, complete engineering documentation, and a professional GitHub repository.

Proceed with Sprint 0.

**Deliverable status and limitations:** The 13-file engineering harness, repository reference register, architecture specification, quality gates and execution prompt have been created. The GitHub repository itself has not been created or published, skills and MCP servers have not been installed on your computer, provider credentials have not been supplied, and application implementation and testing have not yet occurred. Some reference repositories and skill packages still need direct source and license verification. These are explicit Sprint 0 tasks rather than completed implementation claims.

The recommended starting architecture is local-first, paper-trading-only, and uses Gemma for evidence-backed explanations rather than autonomous financial decisions. This preserves the project's technical ambition while making its research results more credible to professional financial institutions.