## MODIFIED Requirements

### Requirement: Each environment is given with the variable of its records and its targets

A target is given with its name, its provider, its type and its fields, and a secret with its name. Its `on_drift` is given as `Fail`, `Revert` or `Ignore`, and as `Fail` when the block does not name it. It is no target.

#### Scenario: Each value of `on_drift`

- **WHEN** three environments name `Fail`, `Revert` and `Ignore`
- **THEN** each is given with the one that it names

#### Scenario: Two environments

- **WHEN** `project.pleand` holds `develop` with `records`, `on_drift` and `shop`, and `main` with `shop`, the target `old` of another provider, with a text, a secret and a number, and `records` after them
- **THEN** each of the two is given with its name, the variable of its records and its targets in their order, each target with its name, its provider, its type and its fields, the secret among them as its name, the first one with its `on_drift`, which is no target, and the second one with `Fail`
