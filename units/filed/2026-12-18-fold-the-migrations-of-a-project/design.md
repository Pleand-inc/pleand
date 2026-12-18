# Design

## Context

- `pleand generate` writes migrations whose operations stand in an order in which each can be carried out. The order follows from two states alone, and a test goes through every pair of small states.
- `docs/language.md` settles that `pleand migrate` folds the operations of the migrations that an environment lacks, only when the targets end in the same state, and that `pleand plan --env <name>` prints them. `docs/scope.md` leaves the table of what folds into what open.
- Read before it: the domain of Home on generated migrations, which holds how Django folds operations and what went wrong there.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- The same state of a target, whether an environment got each migration as it came or all of them at once.
- As few operations as this allows, where the operations are divided at few places that can be named.
- A person sees the result for an environment without the address of its records, such as in the check of a pull request.

**Non-Goals:**

- How many requests an operation needs. The provider says it.
- Which migrations an environment lacks. The records say it.
- The shortest list in each case. See the decision on steps.

## Decisions

### The operations are the difference of two states, and not a list that is made shorter

- What is left of several migrations is the difference between the state before the first and the state after the last one, with the renames between them. The order is the one of `migrations-of-a-project`.
- Reason: one rule gives the operations of one migration and of many, and its order has been tried. A thing gets one operation at most, because it is compared once.
- Rejected: to fold two operations of the list at a time, as Django does. Each pair of kinds needs a rule, and each rule needs to know what may stand between the two. A ticket of Django that is open since 2020 shows a model that is made before the one that it refers to.

### A thing is followed by what happened to it, and not by its address

- Going through the migrations gives for each thing at the end the address that it had at the start, or that it is new. A deletion and a making at one address are two things.
- Reason: a product that was deleted and one that was made later have two numbers at the service, and orders and reviews hang on the number. An address alone would make a change of the first one out of it.

### Migrations are divided into steps where folding would give another state

- Two things divide. A thing that was there at the start of a step is deleted in it, and another thing has at the end the address that it had at the start: one operation at that address cannot say both. Or the last value that a field had in the step is another one than at the start, and the field is not managed at the end: the service would keep the value, and the folded operations do not hold it.
- A step takes as many migrations as it can, up to the last one after which neither is the case. One migration alone is always a step, because `generate` writes neither of the two into one migration.
- A throwaway script carried out every history of small states both ways, against a service that keeps the value of a field that is no longer managed: three migrations over 34 states of two addresses with a number and a reference, and four migrations over the eight states of three addresses, with every choice of renames. In 1,529,382 histories no state differed, no reference named a thing that was not there, and no history got more operations. Without the rule on fields 730,292 of 1,402,918 histories ended in another state, and without the rule on addresses 66,847 of 126,464 ended in another state or could not be carried out. The unit gets the trial as a test of its code, over four smaller families with 279,345 histories. One of them, three addresses whose things have one of the others as parent or none, was not in the trial at first: there a thing refers to a changed one through a thing that stays. In the four families the operations that are not sent were counted too, and no history got more. Three of the families end in another state without either rule, and the fourth one, whose things have no field, without the rule on addresses.
- Rejected: to divide at the first migration at which one of the two is the case. A thing that is deleted, made again and deleted again at one address needs no second step.
- Rejected: an operation that writes a value and stops managing it. It would be a form that no migration has, for a case that is rare.
- Cost: a thing that changes on both sides of such a place gets two operations, where a longer rule could give one.

### What is free of each other stands in the order in which the migrations name it

- A step of one migration then has the operations of its file, in the order of the file, so that a person finds in a plan what was reviewed. The order of the entries of `main.pleand` is in no migration.
- Rejected: the order of the addresses. A plan of one migration would differ from its file.

### A rename is no call, and the renames of a step are one change

- The service does not know an address. A rename changes the records alone, and so does a change in which fields are only no longer managed.
- The renames of a step are carried out at once. Two things that change their names in three migrations are two renames that meet, and no order of them works one by one.
- A thing that was renamed and then deleted has in each operation the address that it had at the start of the step, and the rename is left out. An environment never had the address between.
- Migrations of which no operation is left are still to be carried out. The records have to hold that the environment has them, and `plan` names them.

### `plan` goes through the migrations from the first one

- The state after the named migration is computed from the migrations, and each operation has to fit the state that it meets: its values before, its type, its addresses and its references. After the last one the state has to be the one of the snapshot.
- Reason: a plan on a wrong state before would send wrong operations. `sum` finds a change by mistake, and this finds a folder whose `sum` was made to fit.
- `pleand check` does not do it. A person who makes `sum` fit is not who it is for, and it would read every migration at each check.
- Things that refer to each other in a circle are not looked for. `generate` writes no such migration, and the last state is the one of the project, in which `check` refuses a circle. A person who writes a migration and its hash by hand could hide one between two migrations.

### `plan --after` beside `plan --env`

- Reason: the records of an environment need a secret, and a pull request from a fork or on a computer of a person has none. Folding can also be seen and tried before the records are there.
- Grounds against: an option that is kept beside `--env`. It was weighed against a unit without a command, whose result nobody could see.
- It first does what `pleand check` does, so that it speaks of the state that the project has.

### A migration is read by the reader of the language

- The reader of the snapshot reads the same values. The fields of a thing stand in the order in which the migrations give them.
- An operation holds no provider, because the form of a migration has none. What a thing is at the service is in the records.

## Risks / Trade-offs

- [A thing is made before another one is deleted] → Folding can put a making before a deletion of an earlier migration. When a shop refuses two products with one code, the migrations would pass one by one and fail together. The provider has to say which values are unique, and an equal one then divides like an address. The unit of the provider of cafe24 settles it, and no call is sent before it.
- [A block that changes its provider] → A migration that empties a block and a later one that fills it with things of another provider are folded into one step, and an environment names one target for the block. The engine has to refuse it before its first call, because the records know the provider of each thing.
- [Time with many migrations] → Each step goes through the migrations that are left. A folder in which every migration divides takes time with the square of their count. Such a folder deletes and makes one address again in each migration.

## Scenario review

One run searched 16 requirements with 31 scenarios: each one of the three delta specs that were there. It returned 64 clauses, 19 clauses that no scenario shows or that the scenarios show in part, and 13 behaviors.

Ended: 2026-12-18T11:46:59Z

Cut:

- `files-of-migrations`, "A migration is read back": the faults of a file that is no migration were split into "A file that is no migration is a fault".
- `files-of-migrations`, "A migration fits the state that it meets": the comparison with the snapshot was split into "The migrations give the snapshot". The scenario "The state after each migration of the example project" got the name "The migrations of the example project".
- `plan-command`, "A project with a fault gets no plan": the name that the folder does not have was split into "The migration after `--after` is one of the folder".

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The fault of the snapshot names the first address that differs | none | "A snapshot that the migrations do not give", with two products |
| The renames come first, in the order of the addresses at the start, and every other operation names the addresses at the end | none | "Two things that change their names" and "A renamed thing that is changed, and a new thing that refers to it" |
| What is changed and what is deleted stands in an order | none | "A category that is replaced over three migrations" |
| Only a thing that was there at the start of a step divides | none | "An address whose first thing was made in the same step" |
| A field divides only when its thing is there at the end and the field is not managed there | none | "A field that is written, and whose value or thing does not stay" |
| No row gets more operations, also of those that are not sent | none | "Every short history of small states" |
| Without a folder the command takes the one where it runs | none | "Two steps, in the folder where it runs" |
| The first line names ten migrations at most | none | The requirement says it, and "More than ten migrations" shows it |
| A line has the form of a migration | none | "A new environment" |
| The command writes no file | none | "The files and the variables" |
| A change that stops managing one field and changes another is sent | none | "A rename and a field that is no longer managed" |
| A fault in a migration that stands before the named one is told, and nothing is on the standard output | none | "A migration that does not fit" |
| A migration that cannot be read is a fault of the command | none | "A migration that cannot be read, and a snapshot that the migrations do not give" |
| A name that the folder does not have is told on the error output | none | "A migration that the folder does not have" |
| What is wrong stands before the usage, and a folder that is no project ends with 2 | none | "Each of these command lines" and "A folder that is no project" |
| A migration with the ends of line of Windows is a fault | The main spec of `files-of-migrations`: such a folder is as it was written. The requirement now says it of a migration | "A migration that git wrote on Windows" |
| A deletion of a thing as one of another type is no fault | The proposal: a migration that does not fit the state that it meets is a fault. The requirement now names the type | "An operation that does not fit" |
| A field that ends as it began is part of a change | The main spec of `migrations-of-a-project`: a thing is changed in the fields that differ and in no other. The requirement now says it | "A change that is taken back" |
| A deep row of references ends the program | The main spec of `migrations-of-a-project`: no depth of references ends it. The requirement now says it | "100,000 categories, each in the one before it" |
| The command reads the variable of a secret | The proposal: `pleand plan` reads no variable of the environment. The requirement now says it | "The files and the variables" |
| The usage does not name `plan` | The proposal: the usage names the new command. The unit changes `check-command` | "No command" |

Asked:

- Seven behaviors that nothing written allowed or forbade were not asked one by one. The session settled each with a sentence of a requirement, and puts them to the team member together, with the approval of the proposal: things that refer to each other in a circle are not looked for in a migration; a thing that is renamed and deleted in a step has in each operation the address that it had at the start; what is free of each other stands in the order in which the migrations name it; the address at the start of the step, and not a later one, decides whether an address divides; a plan of two steps has no sign between them; migrations of which no operation is left are printed as migrations to carry out; and `plan`, not `check`, tells a snapshot that the migrations do not give.

Dropped:

- none

Not searched: each scenario that the table names, the scenarios of the seven behaviors, the changed requirement of `check-command`, and the sentences that a requirement got.
