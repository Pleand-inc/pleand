# Proposal

## Why

A person can write the state of a shop, and nothing can be done with it. `pleand generate` answers that `generate` is no command of this version. The two migrations of `examples/shop` were written by hand for the document of the language.

`pleand check` says of its own result that the migrations were not checked. On 2026-12-18 a price inside a migration of a copy of `examples/shop` was changed by hand, and the command ended with 0.

Nothing after this unit can be built without migrations: `pleand migrate` carries out the ones that an environment lacks, and `pleand plan` prints them.

## What Changes

- The repository gets the crate `pleand-migrations`. It compares the things of a project with the state after the last migration and gives the operations that lead from one to the other, in an order in which each can be carried out.
- `pleand generate` writes `migrations/<number>_<name>.migration`, `migrations/snapshot` and `migrations/sum`. It calls no service and needs no database.
- `pleand generate` never asks a question. When a person has to decide something, it writes nothing, says each answer that is missing, and ends with 1: `--name` for the name, `--delete` for the deletions, `--rename old=new` for a thing that is gone beside an equal thing that is new, and `--no-rename` for each such pair that no `--rename` names.
- An address keeps its type, and a block its provider, as long as a thing stands there. A thing of another type gets another name.
- `pleand check` refuses a migration or a snapshot that does not fit `sum`, and a state that no migration holds yet. Its line of result gets shorter, because nothing of a project is left unchecked.
- `examples/shop` gets the `snapshot` and the `sum` that the tool writes, and its two migrations are what the tool writes.
- `docs/language.md`, `docs/scope.md`, `docs/decisions.md` and `README.md` are brought to say this. Two sentences change that were settled before: `generate` asks nothing in a terminal either, and a branch of git writes its migration again with `pleand generate` itself, after it took the folder `migrations` of the other branch.
- The program gets its first dependency that is not its own: the crate `sha2`, for the hashes of `sum`.
- Not in this change: reading a migration file back, and folding operations. `pleand migrate` does both.
- Not in this change: a model in Quint. The rule on the order of the operations is tried on every pair of small states by a test of the code itself. The engine, which can be cut between two calls, is modelled.

## Capabilities

### New Capabilities

- `migrations-of-a-project`: which operations lead from one state to the next, in which order, and what a person has to answer.
- `files-of-migrations`: how a migration, the snapshot and `sum` are written, and when a folder of migrations is as the tool wrote it.
- `generate-command`: what `pleand generate` takes, prints and writes, and how it ends.

### Modified Capabilities

- `check-command`: the command checks the migrations after the references and the environments, and its line of result says so.

## Impact

- New crate `crates/pleand-migrations`, and `crates/pleand` depends on it. `crates/pleand-syntax` reads the snapshot.
- `examples/shop/migrations`, `docs/` and `README.md`.
- `pleand check` refuses a project whose state no migration holds, which each project with a thing is until `pleand generate` ran.
- `pleand generate` is the first command that writes files: three, in the folder `migrations` of the project, and no other.
- No command calls a service or reads a variable of the environment.
