# Principles

These sentences are kept whatever is built. When one of them changes, `pleand` is another tool.

What is in and what is out is in the [scope](scope.md), the grammar and the commands are in the [language](language.md), and the reasons are in the [decisions](decisions.md).

The number of a sentence is not changed. Other documents and checks point to a sentence by its number.

## Words

- thing: one object of a service that the tool makes, changes and deletes, such as a product of a shop.
- state: the things that a person wrote as managed, with their fields.
- target: one account of a service that things are written to, such as one shop.
- environment: a named set of targets, with the records of what was written to them.
- migration: a file that the tool writes, with the operations that take the targets from one state to the next.
- records: the store of an environment. It holds which migrations were carried out, what each thing was last written as, and each value that was written over.
- provider: the part of the tool that knows one service.

## A. Who writes what

- A-1 A person writes the state, and never a migration.
- A-2 The tool writes each migration from the difference between the written state and the state after the last migration.
- A-3 A migration that was written is not changed.
- A-4 The tool carries out the migrations that an environment lacks with as few calls as give the same result.

## B. The language

- B-1 The language has a grammar of its own.
- B-2 Every expression has a type, and the types are checked before anything is evaluated.
- B-3 A file gives the same state each time it is evaluated: it reads no clock, no network, no random number and no file other than the modules that it names.
- B-4 The evaluation of a file ends: a recursion is accepted only in a form that is checked to end.
- B-5 The evaluation ends before the first call of a service, and its result is the list of the managed things.
- B-6 A managed thing has an address that the evaluation of the files gives, and a value that a service assigns is never part of an address.

## C. What the tool touches

- C-1 The tool calls only a target that the environment names.
- C-2 The tool writes only the fields of a thing that the state names, and reads no other field, except the whole of a thing that it is about to delete.
- C-3 Before a value of a service is written over or deleted, the value that was there is kept in the records.
- C-4 A secret is named in a file and never held in one: not in a state file, a migration, the records or the output.
- C-5 A change that was made outside the tool is handled as the environment says: told, taken back or not looked for. It is told when the environment says nothing.

## D. Services

- D-1 The engine knows no service: a provider gives the types of the things of a service and says which requests an operation needs.
- D-2 A provider sends no request. The engine sends each request, keeps the limits of the service and holds its tokens.

## Checks that keep the principles

- A-2: `pleand check` refuses a state that no migration holds, as the spec `check-command` says. A test carries out the operations between each two of 121 small states, and each time gets the second one.
- A-3: `pleand check`, `pleand generate` and `pleand plan` refuse a migration that no longer fits `sum`, as the spec `files-of-migrations` says.
- A-4, the same result: a test folds each of 279,345 short histories of small states and carries the operations out, and each time gets the state that the migrations give one by one, with no more operations. Other tests cut the runs at each place, go through every state of the model `models/carrying-out.qnt` and replay its paths in the engine: each run that ends well leaves that state too.
- B-2: `pleand check` gives each fault of a type, as the specs `types-of-a-project` and `cases-of-a-match` say.
- B-4: `pleand check` gives each recursion that may not end, as the spec `recursion-of-a-project` says. A test makes projects at random and evaluates them: each one that the check accepts ends far below the limits of an evaluation.
- C-1: a run ends before its first call when an operation needs a target that the environment does not name, as the spec `carrying-out-of-migrations` says, and when a target is another account than the one that the records know, as the spec `records-of-an-environment` says.
- C-3: a call goes out after what the service held stands in the records, as the spec `values-of-a-service` says. In each state of the model `models/carrying-out.qnt`, each value of a person that a call wrote over stands there, but for a value that was set between the reading and the call.
- C-4, the records and the requests: they hold the name of a secret, as the specs `records-of-an-environment` and `carrying-out-of-migrations` say.
- C-5: a run ends, writes back or looks for nothing, as the spec `values-of-a-service` says, and the same model is gone through with each value of `on_drift`.

Without a check yet: A-1, how few the calls of A-4 are, B-1, B-3, B-5, B-6, C-2, what C-4 says of the output of a run, D-1 and D-2.
