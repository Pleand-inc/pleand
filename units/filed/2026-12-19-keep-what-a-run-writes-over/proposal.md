# Proposal

## Why

A person who runs a shop changes a price or a name by hand in its admin, beside the tool. The engine sends the values of the migrations without looking at what the service holds. The work of that person is then gone, and nobody can say what it was.

The principles say two things about this, and nothing keeps them yet. A value is kept in the records before it is written over or deleted (C-3). A change that was made outside the tool is handled as the environment says: told, taken back or not looked for (C-5). `on_drift` can be written in an environment and does nothing.

No command of the tool writes to a service yet. The requests of the provider of cafe24 come after this unit, and they are not to go out before both principles are kept.

## What Changes

- The engine gets one more act: to read things of the service. It names up to a given count of things of one type, with the fields that it needs, and takes back what the service holds. As with the other acts, whoever drives the engine does the reading.
- Before a thing is changed or deleted, it is read. The values that are written over, and the whole of a thing that is deleted, are kept in a new table of the records, `pleand.kept`, with the time, the migration, and whether they are the ones that the tool had last written. What a person changes between the reading and the request, which follow each other within a time that the provider gives, is written over and not kept: no change of a service is known that fails then.
- `on_drift` works. With `Fail` and `Revert` a run first reads each managed thing. With `Fail` it ends before its first write when a person changed something, and names each thing, field and value. With `Revert` it writes the values of the migrations back, in the same request as a change of that thing where the first step has one. With `Ignore` it reads only what it changes or deletes.
- A change that a person takes over into the state files is no difference any more: a value that the service already has as the migrations give it in the end lets the run go on.
- A change or a deletion whose answer is lost is no longer sent again at once. The next run reads the thing first, as it already does for a making. Otherwise a value that a person set in between would be written over unseen.
- The model in Quint gets a person who changes values at any time, the readings and the kept values.
- `docs/language.md`, `docs/principles.md`, `docs/decisions.md` and `docs/scope.md` are brought to say this.
- Not in this change: `pleand migrate`, `pleand drift` and `pleand history`. Until a provider can read and write, no command of a person puts anything into the records. The engine is driven by its tests, as before.
- Not in this change: the requests with which a provider reads things, and how it brings the values of a service into the form of the language.

## Capabilities

### New Capabilities

- `values-of-a-service`: what a run reads of a service, what it does with a value that a person changed, and which values it keeps.

### Modified Capabilities

- `carrying-out-of-migrations`: what becomes of a change or a deletion without an answer, and of a request whose time is over.
- `records-of-an-environment`: the table of the kept values.
- `environments-of-a-project`: an environment is given with its `on_drift`.
- `plan-command`: what the next run does first with a change that has no answer.

## Impact

- `crates/pleand-engine`, its table of the requests and `models/carrying-out.qnt` change. `crates/pleand-migrations` gives the state of each thing, and `crates/pleand-state` gives `on_drift`.
- The number of the form of the records stays 1. No command has made records yet, so none exist in the older form.
- A run sends more requests than before: one reading for each group of things. For 1,000 managed things and 100 things a reading, these are 10 more with `Fail` or `Revert`.
- No new dependency.
