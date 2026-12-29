# Proposal

## Why

`pleand plan --after <migration>` prints what an environment would get, when a person says which migration it has. Nothing holds that by itself. The language settles that a database of PostgreSQL holds it for each environment, as its records, and no code reads or writes such a database.

A run of `pleand migrate` sends hundreds of requests to a service, and it can be cut between any two of them: the computer sleeps, a job on a runner is stopped, an answer is lost on its way. The services that `pleand` is for make a second product when a making is sent twice. So what the records hold before and after each request decides whether the result is right, and it has to be settled and tried before the first request goes to a shop.

## What Changes

- A new crate, `pleand-engine`, keeps the records of an environment in the schema `pleand` of its database: the migrations that were carried out with their hashes, the targets, each thing as it was last written with what the service gave to it, and the request whose answer is not known yet.
- The engine carries out the steps that an environment lacks, one request at a time. It writes a request into the records before it goes out, and its result before the next one goes out.
- A run that was cut is gone on with by the next one, which plans again from what the records hold. When the last request has no answer, the next run waits until that request can no longer be on its way and finds out what became of it, so that nothing is made twice.
- One run works on an environment at a time, without a lock of the database: each run takes a number, and a run whose number is no longer the last one writes nothing and sends nothing more.
- The engine refuses, before its first request, records of another environment, a text that PostgreSQL cannot keep, a migration that was changed after it was carried out, a target that is another shop than the one that the records know, and an environment that does not name the target of an operation.
- `pleand plan --env <name>` reads the records of an environment and prints what it lacks. It writes nothing, and it calls no service.
- Folding starts from what each thing has, and no longer from one migration for all things. A step of one migration is folded like every other step.
- A model in Quint, `models/carrying-out.qnt`, holds the order of the writes and the requests. A test goes through all of its states, and another one replays its paths against the code and a database.
- `docs/language.md`, `docs/decisions.md`, `docs/principles.md`, `docs/scope.md` and `README.md` are brought to say this.
- Not in this change: `pleand migrate`. No provider has requests yet, so the command could carry out nothing. It comes with the requests of the provider of cafe24, after the next unit. Until then the engine is driven by its tests.
- Not in this change: reading a service before a write, to keep the value that was there and to tell a change that was made outside the tool. It is the next unit, and no request goes to a service before it.
- Not in this change: several things in one request, several requests at once, the limits of a service and its tokens.

## Capabilities

### New Capabilities

- `records-of-an-environment`: what the database of an environment holds, and which records are refused.
- `carrying-out-of-migrations`: in which order the requests and the writes of the records stand, and how a run goes on after one that was cut.

### Modified Capabilities

- `folding-of-migrations`: a step starts from what each thing has, and a step of one migration is folded too.
- `plan-command`: `--env <name>`.

## Impact

- `crates/pleand-engine` and `models/` are new. `crates/pleand-migrations` plans from the records, `crates/pleand-state` gives the environments of a project with their targets, and `crates/pleand` gets the option.
- New dependencies of the tool: `postgres`, `tokio-postgres-rustls`, `rustls` with `aws-lc-rs`, `webpki-roots`, `serde` and `serde_json`. They bring about a hundred crates, and a build of the tool needs a compiler of C. New for the tests: `rcgen`, the package `@informalsystems/quint`, Java 21, and a PostgreSQL that the tests start with Docker, or whose address a person gives.
- `pleand plan --env` is the first command that reads a variable of the environment and opens a connection. `pleand check`, `pleand generate` and `pleand plan --after` do neither, as before.
- `pleand plan --after` can print the fields of one thing that is changed or deleted in another order than the file of its migration.
