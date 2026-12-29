# Proposal

## Why

`pleand generate` writes one migration for each change of the state, and an environment can lack several of them: `develop` gets each one as it comes, and `main` gets them together at a release. Carried out one by one, a price that was changed ten times is sent ten times, and a product that was made and taken out again is made and deleted. The services that `pleand` is for limit the calls.

Nothing reads a migration back. `examples/shop` holds two migrations with six operations. An environment that lacks both needs five of them, because the second one changes the price of a product that the first one makes, and no command can say so.

`pleand migrate` needs this before its first call: it sends what is left after the operations of all migrations that an environment lacks were folded.

## What Changes

- `pleand-migrations` reads a migration that the tool wrote, and goes through the migrations from nothing to the state after each of them. A migration that does not fit the state that it meets is a fault, and so is a snapshot that the migrations do not give.
- It folds the operations of several migrations: a thing gets one operation in place of many, and none when nothing of it changes in the end. The target ends in the same state as when each migration is carried out by itself.
- Where folding would give another state, the migrations are divided into steps that are folded one by one. There are two such places: an address that gets another thing after its thing was deleted, and a field that was written and is then no longer managed.
- A new command, `pleand plan --after <migration>`, prints what an environment would get whose last migration is that one, and with `--after nothing` what a new environment would get. It reads the files of the project alone: no service, no records and no secret.
- `docs/language.md`, `docs/decisions.md`, `docs/principles.md`, `docs/scope.md` and `README.md` are brought to say this.
- Not in this change: `pleand plan --env <name>`. It reads from the records which migrations an environment lacks, and the records come with `pleand migrate`.
- Not in this change: a value that a service wants to be unique, such as the code of a product. Which values are unique is said by the provider, and the unit of the provider of cafe24 makes a place to divide of it.
- Not in this change: a model in Quint. Folding happens before the first call, and a test of the code itself goes through every short history of small states. The engine, which can be cut between two calls, is modelled.

## Capabilities

### New Capabilities

- `folding-of-migrations`: which operations are left when several migrations are carried out together, and where they are divided into steps.
- `plan-command`: what `pleand plan` takes and prints, and how it ends.

### Modified Capabilities

- `files-of-migrations`: a migration is read back, and has to fit the migrations before it.
- `check-command`: the usage names `plan`.

## Impact

- `crates/pleand-syntax` reads the text of a migration, `crates/pleand-migrations` folds, and `crates/pleand` gets the command.
- `docs/` and `README.md`.
- `pleand plan` writes no file, calls no service and reads no variable of the environment. `pleand check` and `pleand generate` stay as they are, except that the usage names the new command.
