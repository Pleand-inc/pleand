# Design

## Context

- `pleand-migrations` goes through the migrations of a folder, follows each thing through them, and folds the migrations after a named one into steps.
- `docs/language.md` settles that the records of an environment are a database of PostgreSQL, that a store belongs to one environment, and what `pleand migrate` does in which order. `docs/scope.md` leaves the tables of the records open.
- Read before it: the domains of Home on PostgreSQL, Docker, Neon, Quint, declarative engines and generated migrations. They hold how Terraform, Pulumi, CloudFormation, Crossplane, Atlas, Flyway, Prisma and Liquibase act when a run fails in the middle and how they keep two runs apart.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- The service and the records end in the state of the migrations, wherever a run was cut, and nothing is made twice.
- A run that was cut needs no act of a person. The next one goes on.
- A person who opens the database sees what each thing was last written as, and which migration gave it.
- The rules are tried in a model before the code, and the code is held to the model.

**Non-Goals:**

- `pleand migrate`, and the requests of a service. The engine gives out what is to be sent and takes the answer, and its tests stand for the service.
- The value that a service held before a write (C-3), and `on_drift`. They need a reading of the service, and no request goes to a service before they are built.
- The fewest requests. One operation is one request here. A service that takes a list in one request changes that with its provider.

## Decisions

### The engine gives out the next act and takes its result

- `Run` owns the connection to the records. It gives the next act: wait, look for a thing, send a request, or end. Whoever drives it does the act and hands the answer back. The engine writes the records in between.
- Reason: principle D-1 says that the engine knows no service. Nothing of a service is in the crate, an act is the same step as in the model, so a path of the model is replayed act by act, and a cut is a run that is dropped.
- Rejected: a trait for the service, with one implementation of the tests alone until the provider of cafe24 is there.
- Rejected: a library of workflows that go on after a cut. Its store would stand beside the records, and the records have to be written anyway.

### A run that was cut is planned again, and its plan is not kept

- The records hold for each thing the migration whose state it has. A thing that a cut run wrote is ahead of the others. The next run folds from what each thing has.
- Reason: a service can refuse an operation for good, such as a name that is too long. A later migration corrects it, and only a new plan folds the two. The rest of an old plan would be refused each time.
- A throwaway script carried out 289,171 short histories with two cuts at each place and with migrations added between them, 33,060,240 runs. Each ended as without a cut, and no step ended before a thing that was ahead. With one migration for all things in place of one for each, 1,319,083 of the 7,831,104 runs of one family could not be carried out, and 89,784 ended in another state.
- Rejected: to keep the steps of a run in the records and to go on with them, as Atlas does with the statements of a file.

### A thing is known by the migration that made it and its address there

- Reason: no later migration changes the two. An address is taken by another thing after a deletion, and a number is given by the service only after the making.

### A request stands in the records before it goes out

- The records hold one request at most. Its result takes it out, in one write with the thing that it changed.
- A run that finds a request without a result does not know what became of it. It waits until the request can no longer be on its way. It looks for a thing that was to be made, and sends a change or a deletion again, because a second one of these gives the same.
- Reason: Naver Commerce takes no key that makes a making happen once, and none is known of cafe24. After a making without an answer Terraform makes the thing again, and Pulumi and Crossplane stop until a person has looked.
- The act to look holds the time at which the request was written down, so that a thing that a person had made before is not taken for it. When two things fit, the run ends and a person decides.
- The run whose request got no answer ends. Rejected for now: to go on by itself. Which failures of the network say that a request never left is known with the requests of a provider.

### One run at a time, by a number and without a lock

- A run raises a number in the records, and each of its writes asks for that number in the same statement. A run that another one replaced fails at its next write. A request is sent only within its time, which the run counts from before it wrote the request down.
- A run that ended says so in the records. One that finds no such word looks at the time of the last write, waits until a request of that run can no longer be on its way, and takes over when nothing was written meanwhile. The database gives the times, so no two clocks are compared.
- The model broke without each of these: the request written before it goes out, the look, the wait, the time of a request, the number, and the order of the operations. It did not break without a lock. So a lock would only tell a person that another run is at work, and the time of the last write tells that too.
- Tried on PostgreSQL 18: a run that wrote while another connection was taking over waited for it and then changed no row, and of six connections that took one number at once one got it.
- Rejected: an advisory lock of a session. A database behind a pooler, such as the pooled address of Neon, does not hold it for one client.
- Rejected: a lock that a transaction holds. It needs a second connection that idles for the whole run, and Neon ends a transaction that idles for five minutes.
- Cost: after a run that was cut, the next one waits for up to the time that a request can be on its way.
- The run measures the time of a request with two clocks, the one of the day and one that nobody can set. The second one stands still on some systems while the computer sleeps, and the first one can be set back. A request goes out only when both say that its time is not over.
- A request whose time was over before it went out, as when the computer slept, is known not to have gone out. It is written down again with a new time, and the run goes on.

### The catalog of the database is read through the snapshot of the reading

- Reason: the functions of PostgreSQL that look a schema up by its name answer from the newest catalog, while a transaction reads its rows from an older snapshot. Records that were read while another run made them looked like a schema that something else made. A test showed it in three of four runs, and in none of twelve after the change.

### The result of a request and the request after it are one statement

- Reason: in the trial of the driver one query to a hosted database in another country took 180 to 210 ms with its preparing. A run of 10,000 requests could spend an hour on two such writes a request.

### The records hold the fields as they were sent

- The engine plans from the migrations of the folder and from the migration of each thing, and reads no field back. The fields stand in the records for people and for queries, and for a copy of the database, as `jsonb`.
- A reference stands as what the service gave to the thing that is referred to. An address would go stale with each rename.
- A text with the character U+0000 is refused before the first request, because PostgreSQL keeps none, and a run would otherwise end in the middle of a step.
- A deleted thing keeps its row. The plan needs to know that it is gone until the step ends, and the values that are kept before a deletion come to the same row with the next unit.

### The records hold the account of each target

- A number of one shop names another product in the next shop. When a person changes the `mall` of an environment, every change would go to a wrong product, so it is refused. It also refuses a block that changed its provider, which the unit on folding left to the engine.
- Rejected: to take another account when nothing of the target is there. A new database is a new environment, and it is rare.

### The records hold the number of the form of their tables

- Reason: an older tool that writes into tables of a newer one would break them without a word, and the number costs one column.

### What a person changed in a row is found only where the plan hangs on it

- The engine checks that each thing has its row and that the row says rightly whether the thing is there. It does not compare the fields.
- Reason: no request is made from the fields of a row, and the next write of the thing puts them right.

### A step of one migration is folded like every other one

- The engine gives each thing one request in a step, and a file that a person wrote can hold two operations of one thing. With one way for all steps a special case goes out.
- In a trial each of 1,182,647 migrations of the short histories was folded by itself. Each gave the operations of its file in their order, and in 14,904 of them the fields of a change or of a deletion stood in another order. Of the files that a person wrote for the tests, one gave another order: it deletes a thing and makes another one at its address.

### The driver of PostgreSQL and TLS

- `postgres`, the driver without `async`, with `rustls`, `aws-lc-rs` and the authorities of `webpki-roots`. A trial with `ring` in place of `aws-lc-rs` connected to a container, and over TLS to a database of Neon at its direct and at its pooled address. With `aws-lc-rs` the tests connect over TLS to a server of their own.
- The driver does not know `sslmode=verify-full`, which such addresses hold. It is read as `require`, and the certificate and the name are checked in each case.
- Rejected: `native-tls`. It needs OpenSSL on Linux, and a program that a person downloads then depends on the system.
- Rejected: `ring`. `rustls` marks it as deprecated since 0.23.48, because it has no algorithm that holds against a quantum computer.
- Cost: `aws-lc-rs` is built with a compiler of C, in about 10 seconds.

### The tests use a real PostgreSQL

- The tests take the address from `PLEAND_TEST_DATABASE`, or start a container of `postgres` with Docker when there is none, and each test makes a database of its own. Without either they fail and say what to do.
- Reason: the rules hang on what one statement does when two connections meet. An imitation of the records would show nothing of it.
- The container stays for the next run of the tests. `README.md` says how to take it away.
- The package `postgres-protocol` is built with optimization for the tests too. Without it the hash of a password takes most of the time of a connection, and the tests make thousands of them.

### The model in Quint

- `models/carrying-out.qnt` holds one step with two things, of which one refers to the other, two runs, migrations that are merged at any time, cuts and late requests. It has 3,484,308 states, and TLC goes through them in about half a minute on a computer that does nothing else.
- The tests run the model with TLC, with each safeguard taken away, and replay its paths against the engine, the database and an imitation of a service.

## Risks / Trade-offs

- [A thing that the service made and nobody can find] → The look needs a way to find a thing that was made. Each provider has to give one, and a type without one cannot be made safely. The provider of cafe24 settles it for categories, which have no code.
- [A service that takes longer than the time that a request is given on its way] → A second thing could be made. The time is set by the provider, from what was measured at the service.
- [The clock of the service and the one of the database differ] → The time that a look gets is the one of the database. The provider allows for the difference when it looks for things that were made since then.
- [A person who changes the number of a thing in the records by hand] → Its next change goes to another thing. The engine does not find it. The next unit reads a thing before it is written over.
- [Records that are put back to an older copy] → What was made after that copy is made again, because nothing in the records says that they are old. A branch of a database that is reset does this. `docs/language.md` says it.
- [An equal thing that a person makes while a making is lost] → When the making never reached the service, the one thing that fits is the one of the person, and the records take it. Its fields are those of the making, and the next unit reads it.
- [Words of a service that repeat a secret] → Principle C-4 keeps a secret out of the output. The engine never has the value of a secret. The unit that sends requests has it, and takes it out of the words before it hands them over.
- [A secret of a target that is missing in the middle of a run] → `pleand migrate` reads each secret that the run needs before its first request. It comes with the command.
- [A hundred crates] → Each licence among them is permissive. They are the price of the TLS and of the driver, and `ureq`, which sends the requests later, shares most of the TLS.
- [Tests that need Docker and Java] → The runner has both. A person without Docker gives an address.

## Scenario review

One run searched 26 requirements with 61 scenarios: each one of the four delta specs. It returned 107 clauses, 32 clauses that no scenario shows or that the scenarios show in part, and 13 behaviors.

Ended: 2026-12-18T13:14:15Z

Cut:

- `records-of-an-environment`, "The address of the records is the value of the variable that the environment names": renamed to "An address that gives no connection is told without being shown", the one behavior that its scenario shows.
- `records-of-an-environment`, "A connection with TLS is made only to a server whose certificate is valid": a sentence was written for the scenario "A server without TLS", which had none.
- `carrying-out-of-migrations`, "A request without an answer ends the run, and the next run finds out what became of it": split into "A request without an answer ends the run", with the new scenario "An answer that does not come", and "The next run finds out what became of a request without an answer".
- `folding-of-migrations`, "Every short history of small states with two cuts": reworded to one cut for each history and a second one for those of two migrations.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| What else the database holds is not read | none | "A new environment beside the tables of an application", with a role that may not read it |
| A database that does not answer, and no part of the address in a message | none | "Each address that gives no connection", with a silent host and the codes of the database |
| The certificate is checked whatever `sslmode` says, `verify-ca`, and TLS without `sslmode` | none | "A server whose certificate is not valid" and "A server with a valid certificate" |
| The provider, the type, the migration and a text in the row of a thing | none | "A product in a category" |
| The time of a migration, its place in the folder, and the first of two that differ | none | "A migration that was carried out", "Migrations that were changed after they were carried out" and "A migration of another branch that was carried out first" |
| The provider and the type of a target | none | "Another account under the same name" |
| One request at a time | none | "The example project in a new environment" |
| A deletion, and the reference of a making, in a request | none | "A product that gets another category and is deleted" |
| The time and each kind of a request in the records | none | "A run that stops before a request goes out" |
| The result and the next request are written together | none | "The answer of one request and the next request" |
| The kind of a refused request in the message | none | "A name that the service does not take" |
| An answer that does not say what became of the request | none | "An answer that does not come, and one that says nothing" |
| What the records hold of a thing that was found | none | "A making whose answer is lost" |
| A request whose time is over is not sent | none | "A computer that slept before a request went out" |
| A run that ended lets the next one start at once, and one that was cut not before its time | none | "After a run that ended, and after one that was cut" |
| Refused records end a run before its first write | none | "Each kind of records that are refused" |
| `plan --env` writes neither a file nor records | none | "What is there after the command" |
| Each refusal on the error output, the faults of the migrations first, and no connection with one of them | none | "Records that are refused, and a target that is not named" and "A project with a fault" |
| A target that gets one more field or loses one is taken as the same | The proposal: a target that is another shop than the one that the records know is refused. The requirement now names both | "Another account under the same name" |
| The migrations of a step without an operation are not written as carried out | The main spec of `plan-command`: the records of an environment hold which migrations it has. The requirement now says it | "A step without an operation" |
| The value of a secret stands in the message of a refusal | Principle C-4. The engine has no value of a secret, and the requirement now says so | "A secret in a request". The words of a service come with the unit that sends requests |

Asked:

- Ten behaviors that nothing written allowed or forbade were not asked one by one. The session settled each with a sentence of a requirement or of this design, and puts them to the team member together, with the approval of the proposal: records in a form that the tool does not know are refused; each other value of `sslmode` is told; an older copy of the records is taken as it is; the content of a row is not compared; a run that loses its records ends, and the next one finds out; a thing that was there before a request is not the one that it made, and two that fit end the run; a request whose time was over before it went out gets a new time; each secret is read before the first request, by the command that sends; a request without an answer that the next run sends again is told on a line of its own and not counted; and `plan --env` says when the last run did not end.

Dropped:

- "`plan --env` calls no service" was taken out of the requirement: the tool has no request that it could send. `docs/language.md` says it.
- "A fault of the folder" was taken out of "What can be refused is refused before the first request": the engine is given migrations that were gone through without a fault, and `plan-command` says what the command does with one.

Not searched: each scenario that the table names, the requirements "Records in a form that the tool does not know are refused", "A run that loses its records ends" and "A request goes out only within its time", and the sentences that a requirement got. Nor were these, which were written while the unit was built: the requirements "A text that the records cannot keep is refused" and "Each environment is given with the variable of its records and its targets", and the scenarios "Records that are read while another run makes them", "A row that the tool did not write so", "A look long after the request", "A database that takes no writes", "Records that lack an earlier migration", "A thing that is ahead of where folding divides", "The time since the last write" and "A run that was cut with nothing to carry out".
