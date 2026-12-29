## MODIFIED Requirements

### Requirement: An environment names a target of the provider of the things

The fault stands at the value of the target, and names the block and both providers. A block without an entry takes a target of each provider.

#### Scenario: A target of another provider in one environment

- **WHEN** the entries of `manage shop { … }` are things of `cafe24`, `develop` names a `shop` of `cafe24`, and `main` names a `shop` of another provider
- **THEN** the check gives one fault, at the value of the `shop` of `main`, that names `shop` and both providers

#### Scenario: A block without an entry

- **WHEN** `main.pleand` holds `manage shop { }`, `develop` names a `shop` of `cafe24`, and `main` one of another provider
- **THEN** the check gives no fault

#### Scenario: A product of `naver` in the block of a shop of `cafe24`

- **WHEN** `main.pleand` holds `manage shop { shirt: naver::Product { code: "SHIRT", name: "기본 셔츠", price: 12000 } }`, and `develop`, the one environment, names `cafe24::Shop { mall: "test-mall", app: secret("CAFE24_APP") }` for `shop`
- **THEN** the check gives one fault, at the value of the `shop` of `develop`, that names `shop`, `cafe24` and `naver`

### Requirement: Each environment is given with the variable of its records and its targets

A target is given with its name, its provider, its type and its fields, and a secret with its name. Its `on_drift` is given as `Fail`, `Revert` or `Ignore`, and as `Fail` when the block does not name it. It is no target.

#### Scenario: Each value of `on_drift`

- **WHEN** three environments name `Fail`, `Revert` and `Ignore`
- **THEN** each is given with the one that it names

#### Scenario: Two environments

- **WHEN** `project.pleand` holds `develop` with `records`, `on_drift` and `shop`, and `main` with `shop`, the target `old` of another provider, with a text, a secret, a number and a `Bool`, and `records` after them
- **THEN** each of the two is given with its name, the variable of its records and its targets in their order, each target with its name, its provider, its type and its fields, the secret among them as its name, the first one with its `on_drift`, which is no target, and the second one with `Fail`
