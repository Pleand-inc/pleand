# Proposal

## Why

`pleand check` says of its own result that it did not check the references and the environments. Each of these projects passed it on 2026-12-18:

- a product whose `category` is a thing that no entry of its block holds, also when the two names differ by one letter;
- a product of the block `shop` whose category stands in the block `other`;
- two entries of one block that hold the same thing;
- a project whose environment names no `records`, or does not name the target that `main.pleand` manages;
- `manage records { }`, although an environment gives the name `records` to its store;
- a project without an environment.

`pleand generate` cannot write a migration from such a project. It writes a reference as an address, such as `shop.tops`, so one entry has to be found for it and no second one. `pleand migrate` finds the store and the account of a shop by the names that the environment gives.

## What Changes

- The repository gets the crate `pleand-state`. It takes the values of a project and gives its things with each reference as the address of an entry, or the faults.
- A field that holds a thing which no entry of its block is equal to is a fault. So are two entries of one block that are equal, and things of two providers in one block.
- No `manage` block bears the name `records` or `on_drift`.
- A project has one environment or more. Each names its `records`, and each target that `main.pleand` manages, with a target of the provider whose things the block holds.
- `pleand check` does this after the evaluation. Its line of result no longer says that references and environments were not checked, and says that migrations were not.
- `docs/language.md`, `docs/scope.md` and `README.md` are brought to say this.
- Not in this change: a thing of one target that refers to a thing of another, which `docs/scope.md` holds as not decided. It is a fault, as `docs/language.md` says.
- Not in this change: whether a variable of the environment holds the secret that a file names. A command that needs the value reads it.

## Capabilities

### New Capabilities

- `references-of-a-project`: which entry a field means that holds another thing, and what is refused.
- `environments-of-a-project`: what each environment names.

### Modified Capabilities

- `check-command`: the command finds the references and reads the environments after the evaluation, and its line of result says so.

## Impact

- New crate `crates/pleand-state`, and `crates/pleand` depends on it. `crates/pleand-evaluation` gives the place of each entry and of each environment with its value.
- `docs/` and `README.md`.
- A project that passed before is refused when a reference finds no entry, when two entries are equal, or when an environment is incomplete. The example project passes.
- No command calls a service, reads a variable of the environment, or writes a file of a project.
