# environments-of-a-project

## ADDED Requirements

### Requirement: Each environment is given with the variable of its records and its targets

A target is given with its name, its provider, its type and its fields, and a secret with its name. `on_drift` is no target.

#### Scenario: Two environments

- **WHEN** `project.pleand` holds `develop` with `records`, `on_drift` and `shop`, and `main` with `shop`, the target `old` of another provider, with a text, a secret and a number, and `records` after them
- **THEN** each of the two is given with its name, the variable of its records and its targets in their order
