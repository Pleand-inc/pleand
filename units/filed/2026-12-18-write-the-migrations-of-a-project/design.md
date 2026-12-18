# Design

## Context

- `pleand-state` gives the things of a project with their addresses, and each reference as an address. That is the form that a migration writes.
- `docs/language.md` settles the form of a migration file, the questions on a rename and on a deletion, the snapshot and `sum`. It leaves the form of the snapshot and of `sum` open.
- `examples/shop` holds two migrations that were written by hand, and neither a snapshot nor a `sum`.
- Read before it: the domains of Home on generated migrations and on declarative engines, which hold what Django, Alembic, Atlas, Prisma, EF Core, Drizzle Kit, Terraform and Pulumi do.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- A migration whose operations, carried out one by one on the state before, give the written state.
- A command that gives the same files for the same project and the same answers, in a terminal, in a script and on a runner.
- A change of a migration that was written is found by `pleand check`.

**Non-Goals:**

- Reading a migration back, and folding operations of several migrations. `pleand migrate` needs both.
- Which values a service wants to be unique.
- A `Later` in a field of a thing. No type of a provider has such a field yet.

## Decisions

### `generate` asks no question

- It says each answer that is missing, all in one run, and takes them as options.
- Reason: one command line gives one result wherever it runs, and the line can be kept in a script. Drizzle Kit asks on a rename in a terminal, and without one it writes no file and ends with 0.
- Changes a sentence of `docs/language.md`, by which a terminal is asked.
- Rejected: to ask in a terminal and to take options elsewhere. Two ways to answer are two things to build and to test, and a person who is asked learns no line for the next run.
- Cost: a person who renames a thing runs the command twice.

### The order is renames, makings, changes, deletions

- Reason: after the renames, the things that stay have their new addresses. A thing that is made refers only to one that is there or was made before it, because the references of a state form no circle. A change then finds every thing of the new state. A change comes after the changes of what it refers to, so what was changed refers only to what is as it will be, and what waits refers as before. A circle would have to lie whole in one of the two states, and neither has one. What is deleted is referred to only by other things that are deleted.
- A throwaway script carried the operations out one by one for every pair of the 121 states of three addresses, with both answers for the 240 pairs that have a question on a rename. After each operation every reference named a thing that was there and no thing referred to itself through others, and after the last one the state was the written one. The same script found pairs that break with two kinds of operation changed in their order, with the deletions in the order of the makings, and with the changes in the order of the entries: there two categories that change places are each the parent of the other for a moment. The unit gets this trial as a test of its code.
- Rejected: a model in Quint. It would check a copy of the rule, and the test checks the rule as it runs. Nothing here happens between two calls. The engine, which can be cut, is modelled.
- Cost: a thing that is made before another one is deleted can meet it at the service, such as two products with one code. The provider of cafe24 says which values a shop wants to be unique, and its unit settles what is done then.

### A rename is found by equal things, and never by similar ones

- A pair is one question when type, fields and values are equal. References are compared by address, and a pair that was found counts for the things that refer to it, so a category and its products can be renamed at once.
- The new things are gone through after the things that they refer to, and each is looked up once among the things that are gone. The time follows the count of the things.
- Rejected: to ask about similar things. What is similar enough is a guess, and 100 products that were replaced would give 10,000 pairs.
- Reason for `--rename` with two things that differ: the person knows, and the tool can check the rest. Such a name also says what became of both addresses, so no question is left on them.
- `--no-rename` answers for the pairs that no `--rename` names, so a project in which some pairs are a rename and others are not can be answered in one line.
- Every pair is named in the message, because each needs an option of its own.
- Cost: 100 entries that get another name need 100 options, which the message gives to copy.

### Every deletion is agreed to with one option

- Reason: `docs/language.md` asks for it. A list that loses a product gives a migration that deletes it, and the message names each address, ten at most.
- Rejected: an agreement for each address. A block that is taken out would need one option for each of its things.

### An address keeps its type, and a block its provider

- Reason: a thing of another type at one address is a deletion and a making. The fields that referred to the address may refer to it still, and then no order of the operations keeps each reference on a thing that is there. A new name takes the case away. A thing of another type can also take the address in a migration after the one that deleted the first thing, because nothing refers to the address between the two.
- Reason for the provider: an environment names one target for a block. Things of the provider before could not be deleted any more, because no environment names their target.
- It follows that a migration needs no provider beside a type, and keeps the form that `docs/language.md` gives.

### The snapshot is a text in the form of the state

- One thing a line, in the order of the addresses, with the provider before the type.
- Reason: a person reads the change of the snapshot in git as the change of the state. The order of the addresses makes it follow from the state alone, also when entries of `main.pleand` change places.
- The reader of the language reads it. `pleand migrate` will read the same values in the migrations.
- The fields stand in the order of the type, so a person who changes their places in `main.pleand` changes no file.
- Whether the type has a field is not looked at. A provider that drops a field in a later version would otherwise make each project with that field unreadable. The next migration then stops managing the field.
- Rejected: JSON. It needs a library and a second form for each value, and a migration file has to be read in this form anyway.

### `sum` covers the snapshot

- Reason: the next migration is the difference from the snapshot. A snapshot that was changed by hand, or a merge that took one side of it, would give a wrong migration without a word.
- A person who changes a file and `sum` with it is not found. The check is there for mistakes, and git shows who changed what.
- The hash of a line covers the line before it, so a migration in the middle that was changed, taken out or put in is found, and the snapshot at the end covers all of them.
- The hash is SHA-256 of the crate `sha2`. Rejected: a hash of the standard library of Rust, whose algorithm may change between releases. Rejected: to write SHA-256 again.
- The hash takes a carriage return before an end of line as not there, because git on Windows writes one. A text inside a line writes its ends of lines as `\n`, so nothing else is passed over.

### A branch of git writes its migration again with the same command

- When two branches each wrote a migration, the later one takes the folder `migrations` as the other branch has it, and runs `pleand generate`. The snapshot is then the state of the other branch, and the difference is what the later branch wants.
- Settles what `docs/scope.md` held as not decided.
- EF Core documents the same way: remove one's own migration, merge, and add it again.
- Rejected: a command that puts a migration behind another one. Its values before the change would be wrong where both branches changed one field.
- Cost: the answers on renames and deletions are given again.

### The files are written one after the other

- The migration, then the snapshot, then `sum`. A migration that is there is not written over.
- Reason: whatever a cut run leaves does not fit `sum`, and the fault says how to go back: the files that git has, and none that it does not have. This also holds for the first run of a project, after which git has no folder `migrations` and the person takes it out.
- Rejected: files with other names that are moved into place at the end. Three moves can be cut too, and the check is needed anyway.

### `check` refuses a state that no migration holds

- Reason: `docs/language.md` settles it. A pull request whose state has no migration would change nothing when it is merged.
- A question on a rename or on a deletion is left to `generate`, because `check` takes no answers.

### The line of result names no checks

- Reason: the line listed what was checked as long as something was not. The list would be ten words long now and say nothing.

### The crate `pleand-migrations`

- It takes two states and the answers, and gives the operations, the texts of the files and the hashes. It reads and writes no file. `pleand` does that.
- Reason: `pleand migrate` uses the same texts and hashes, and a test gives two states without a folder.

## Risks / Trade-offs

- [Entries that are named by a count] → `range(0, 100).map(|n| ("p_{n}", …))` gives the second product the address of the first when the first is taken out of the list. The migration is right by its rule and changes 99 products and deletes the last. `docs/language.md` gets a sentence that says to name an entry by what the thing is, as the example does with its sizes.
- [A reference that is left out] → A field that is left out is not managed, and the service keeps what it has. When a product stops writing its `category` in the migration that deletes that category, the product still has it at the service, and the tool sees no reference. What a service does then is settled by the unit of its provider.
- [A migration shows each value] → A text of a product stands in the state file, in the migration and in the snapshot. A repository with 100,000 products gets three copies.
- [A new dependency] → `sha2` 0.11.3 brings eight other crates into the program, each under MIT or Apache-2.0, as a throwaway build listed them. `Cargo.lock` holds their versions, and `lock:check` refuses another one.

## Scenario review

One run searched 27 requirements with 55 scenarios: each of the three new specs, the two new requirements of `check-command`, and what the delta words anew in its three modified ones. It returned 118 clauses, 24 clauses that no scenario shows or that the scenarios show in part, and 13 behaviors.

Ended: 2026-12-18T10:01:37Z

Cut:

- `migrations-of-a-project`, "An address keeps its type, and a block keeps its provider": split into "An address keeps its type" and "A block keeps its provider", one behavior each.
- `files-of-migrations`, "Two branches that each wrote a migration": what `pleand generate` then writes was taken out, because it is no behavior of the folder. It is the scenario "A branch that writes its migration again" of `generate-command`.
- `generate-command`, "A run that cannot write says so and leaves a folder that is told": split into "A file that cannot be read or written is told" and "A run that was cut leaves a folder that is told, or no change".
- `generate-command`, "When nothing differs the command writes nothing": "whatever answers it was given" was reworded, because a rename that cannot be one is refused also then. The scenario got a run without options.
- `check-command`, "The command checks the migrations of a project whose state has no fault": split into "The command checks the folder `migrations` of a project whose state has no fault" and "The command refuses a state that no migration holds". The count of each kind of operation was taken out of the fault.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The renames come first, and things that are free of each other are deleted in the order of their addresses | none | "Renames, and deletions that are free of each other" |
| A pair is of a thing that is gone and one that is new, with the same fields | none | "A thing that is nearly equal, an equal one of another block and one that is equal to a thing that stays" |
| Until a question is answered there are no operations | none | "Two renames of which one refers to the other" |
| A rename that cannot be one is refused with what is wrong, and gives no operations | none | "Pairs that cannot be a rename" |
| One answer covers all deletions | none | "One agreement to two deletions" |
| A fault of a type or of a provider gives no operations | none | "A category at the address of a product" and "Things of another provider in a block" |
| The time and the memory follow the count of the things | none | The sentence was taken out, because a requirement on a time needs a number. The unit measures the time, and its pull request gives it |
| The fault of the folder says what a person does | none | "One change of each kind" |
| The missing answers are printed on the error output, with a terminal and without one, and nothing is read from the input | none | "All answers are missing" and "A terminal, and an input that holds an answer" |
| The faults of the state are those of `pleand check`, also on an environment, and come before the folder | none | "Faults of the state beside a migration that was changed" |
| A file that cannot be read is told | none | "A file that cannot be read" |
| The files are written in their order, and a migration that is there is not written over | none | "A run that may not write one of the files" and "A migration that another run wrote meanwhile" |
| Each refused command line prints the usage, and a folder without `project.pleand` is no project | none | "Each of these command lines" and "A folder that is no project" |
| A fault of an environment keeps the migrations from being checked | none | "A fault of a reference or of an environment keeps the migrations from being checked" |
| Two categories that change places are each the parent of the other for a moment | The proposal: the operations stand in an order in which each can be carried out. The requirement now says the order of the changes, and that no thing refers to itself through others | "Two categories that change places" and "Every pair of small states" |
| A snapshot that names another migration than the last one is read | The requirement: its first line names the last migration | "A snapshot that the tool did not write" |
| A snapshot without a migration and without a `sum` is the state before | The proposal: a snapshot that does not fit `sum` is refused. The requirement now names a file without the two others | "One file alone" |
| Two of twelve pairs that may be a rename are not named | The proposal: the command says each answer that is missing. The requirement now limits the deletions alone | "More than ten pairs that may be a rename" |
| A file of the state in a folder below `migrations` is read | The main spec of `check-command`: nothing in the folder `migrations` at the top is read. The requirement now says it again | "A file in `migrations`, in a hidden folder, and behind a link" |

Asked:

- Eight behaviors that nothing written allowed or forbade were not asked one by one. The session settled each with a sentence of a requirement and a scenario, and puts them to the team member together, with the approval of the proposal: renames stand in the order of the addresses that are gone; a named rename answers for both of its addresses; an address whose thing an earlier migration deleted takes a thing of any type; the fields of a thing stand in the order of its type; a field that a provider has no more is read and then no longer managed; each file that ends with `.migration` is a migration; `--no-rename` stands beside `--rename` and answers for the other pairs; and after a run that was cut a person gives the folder the files that git has and takes out the others.

Dropped:

- none

Not searched: each scenario that the table names, the scenarios of the eight behaviors, and the sentences that a requirement got.
