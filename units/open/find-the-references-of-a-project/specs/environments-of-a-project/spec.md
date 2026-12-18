## Purpose

What an `environment` block names, so that each command finds the store and the targets of the environment that it is given.

## ADDED Requirements

### Requirement: A project has an environment

A `project.pleand` without an `environment` block is a fault of that file, without a place in it.

#### Scenario: No environment

- **WHEN** `project.pleand` is empty
- **THEN** the check gives one fault of `project.pleand` that says that it holds one `environment` block or more

### Requirement: Each environment names `records` and each target that `main.pleand` manages

An environment that lacks one or more of them gives one fault, at its name, that names each that it lacks: `records` first, and then the targets in the order of their blocks. A block without an entry is managed too.

#### Scenario: One environment of two that lacks a target

- **WHEN** `main.pleand` holds `manage shop { … }`, and `project.pleand` holds `develop` with `records` and `shop` and `main` with `records` alone
- **THEN** the check gives one fault, at the name `main`, that names `shop`

#### Scenario: An environment that lacks all

- **WHEN** `main.pleand` holds `manage shop { … }` and `manage other { }`, and `project.pleand` holds `environment develop { }`
- **THEN** the check gives one fault, at the name `develop`, that names `records`, `shop` and `other`, in that order

### Requirement: An environment may name a target that no block manages

#### Scenario: A target whose block was taken out

- **WHEN** `develop` names `records`, `shop` and `old`, and `main.pleand` manages `shop` alone
- **THEN** the check gives no fault

### Requirement: The entries of a block are things of one provider

The fault stands at the first entry whose provider is not that of the first entry of the block, and names both providers.

#### Scenario: Things of two providers in one block

- **WHEN** a block holds a thing of `cafe24` and then two things of another provider
- **THEN** the check gives one fault, at the second entry, that names both providers

### Requirement: An environment names a target of the provider of the things

The fault stands at the value of the target, and names the block and both providers. A block without an entry takes a target of each provider.

#### Scenario: A target of another provider in one environment

- **WHEN** the entries of `manage shop { … }` are things of `cafe24`, `develop` names a `shop` of `cafe24`, and `main` names a `shop` of another provider
- **THEN** the check gives one fault, at the value of the `shop` of `main`

#### Scenario: A block without an entry

- **WHEN** `main.pleand` holds `manage shop { }`, `develop` names a `shop` of `cafe24`, and `main` one of another provider
- **THEN** the check gives no fault
