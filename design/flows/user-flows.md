# Market Plus — User Flows

## 1. Onboarding to First Chart & Signal
```mermaid
flowchart LR
  Launch --> CheckVault{"Credentials / Public Feed?"}
  CheckVault -- "Public Crypto / FX" --> Markets["Markets Overview"]
  CheckVault -- "Authorized IDX CSV / Key" --> ImportOrVault["Import / OS Vault"] --> Markets
  Markets --> Chart["Chart Workspace"]
  Chart --> Indicators["Add Indicators & Drawings"]
  Indicators --> Inspector["Right Evidence Inspector (Signal & Citations)"]
  Inspector --> Export["Export Report / PNG"]
```

## 2. Quantitative Strategy -> Backtest -> Paper Portfolio (`SIMULATED`)
```mermaid
flowchart LR
  Editor["Strategy DSL Editor"] --> Validate["Schema & Causal Validation"]
  Validate --> Backtest["Walk-Forward Backtest (IS / OOS)"]
  Backtest --> Risk["Review Drawdown & Assumptions"]
  Risk --> Paper["Paper Portfolio (SIMULATED)"]
  Paper --> KillSwitch["Risk Caps / Kill Switch"]
```

## 3. Offline & Grounded Local AI Flow (Desktop & Android)
```mermaid
flowchart LR
  Request["Ask Local AI"] --> Retrieval["SQLite FTS5 Evidence Lookup"]
  Retrieval --> Check{"Sufficient Fresh Evidence?"}
  Check -- Yes --> Model["Ollama / On-Device Schema JSON"]
  Check -- No --> Abstain["Abstain with Missing Data List"]
  Model --> Verify["Verify Evidence IDs & Numbers"]
  Verify --> Display["Render Citations Beside Factor Breakdown"]
```
