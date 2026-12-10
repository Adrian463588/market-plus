## ADDED Requirements
### Requirement: Local-only inference
Analysts SHALL use only a loopback Ollama endpoint.

### Requirement: Numeric faithfulness
Any number in analyst output SHALL match a value in the supplied fact bundle, otherwise the output is rejected.
#### Scenario: Ollama unavailable
- **WHEN** Ollama is not reachable
- **THEN** a deterministic summary from the same facts is shown
