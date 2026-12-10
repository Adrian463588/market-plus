## ADDED Requirements
### Requirement: Next-bar fills
The engine SHALL fill orders generated at bar t at the open of bar t+1.
#### Scenario: No same-bar lookahead
- **WHEN** a signal is computed from bar t close
- **THEN** the fill price is the bar t+1 open plus slippage

### Requirement: IDX market rules
The engine SHALL round IDX orders to 100-share lots and valid ticks, and SHALL reject fills on zero-volume bars.
#### Scenario: Odd quantity
- **WHEN** a target of 250 shares is requested
- **THEN** 200 shares are ordered

### Requirement: Reproducible runs
The engine SHALL persist config, data and engine hashes and SHALL return identical results for identical hashes.
