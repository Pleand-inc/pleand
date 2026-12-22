# environments-of-a-project

## Purpose

What an `environment` block names, so that each command finds the store and the targets of the environment that it is given.

## Requirements

### Requirement: A project has an environment

A `project.pleand` without an `environment` block is a fault of that file, without a place in it.

#### Scenario: No environment

- **WHEN** `project.pleand` is empty
- **THEN** the check gives one fault of `project.pleand`, without a line, that says that it holds one `environment` block or more

### Requirement: No `manage` block bears the name `records` or `on_drift`

An environment gives these two names another meaning. The fault stands at the name of the block, and the block is not looked for in the environments.

#### Scenario: A block of each name

- **WHEN** `main.pleand` holds `manage records { }` and `manage on_drift { }`, and `project.pleand` holds an environment that names `records` alone
- **THEN** the check gives two faults, at `records` and at `on_drift` of `main.pleand`, that say that no target has that name

### Requirement: Each environment names `records` and each target that `main.pleand` manages

An environment that lacks one or more of them gives one fault, at its name, that names each that it lacks: `records` first, and then the targets in the order of their blocks. A block without an entry is managed too.

#### Scenario: One environment of two that lacks a target

- **WHEN** `main.pleand` holds `manage shop { … }`, and `project.pleand` holds `develop` with `records` and `shop` and `main` with `records` alone
- **THEN** the check gives one fault, at the name `main`, that names `shop`

#### Scenario: An environment that lacks all

- **WHEN** `main.pleand` holds `manage shop { … }` and `manage other { }`, and `project.pleand` holds `environment develop { }`
- **THEN** the check gives one fault, at the name `develop`, that names `records`, `shop` and `other`, in that order

### Requirement: The check reads no variable of the environment

A secret is known by its name alone, whether its variable is there or not.

#### Scenario: A variable that holds no address

- **WHEN** `records` is `postgres(secret("A"))`, and the process of the check has the variable `A` with the value `no address`, or has none of that name
- **THEN** the check gives no fault, and nothing that it prints holds `no address`

### Requirement: An environment may name a target that no block manages

The things of a block that was taken out are still to be deleted at that target.

#### Scenario: A target whose block was taken out

- **WHEN** `develop` names `records`, `shop` and `old`, and `main.pleand` manages `shop` alone
- **THEN** the check gives no fault

### Requirement: The entries of a block are things of one provider

The fault stands at the first entry whose provider is not that of the first entry of the block, or at the list after `..` that gives it, and names both providers. The targets of such a block are not compared with its things.

#### Scenario: Things of two providers in one block

- **WHEN** a block holds a thing of `cafe24` and then two things of another provider, and one environment names a target of the first provider and another one a target of the second
- **THEN** the check gives one fault, at the second entry, that names both providers

#### Scenario: A list after `..` that gives a thing of a second provider

- **WHEN** a block holds a thing of `cafe24` and then `..others`, which gives a thing of another provider
- **THEN** the check gives one fault, at `others`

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
