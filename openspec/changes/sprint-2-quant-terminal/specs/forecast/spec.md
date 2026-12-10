## ADDED Requirements
### Requirement: Probabilistic horizon forecast
The system SHALL produce q10/q50/q90 price estimates for h=7 and h=20 bars.

### Requirement: Promotion gate
A learned model SHALL be displayed as the forecast only if it beats both baselines out-of-sample per QUANT-SPEC §3.
#### Scenario: No edge
- **WHEN** the model fails the gate
- **THEN** the UI shows the baseline band labelled "baseline, no edge detected"

### Requirement: Immutable ledger
Issued forecasts SHALL be appended to a ledger and scored at maturity without modification.
