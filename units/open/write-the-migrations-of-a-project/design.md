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

- Reason: after the renames, the things that stay have their new addresses. A thing that is made refers only to one that is there or was made before it, because the references of a state form no circle. A change then finds every thing of the new state. What is deleted is referred to only by other things that are deleted.
- A throwaway script carried the operations out one by one for every pair of the 121 states of three addresses, with both answers for the 240 pairs that have a question on a rename. After each operation every reference named a thing that was there, and after the last one the state was the written one. With two kinds of operation changed in their order, or with the deletions in the order of the makings, the same script found pairs that break. The unit gets this trial as a test of its code.
- Rejected: a model in Quint. It would check a copy of the rule, and the test checks the rule as it runs. Nothing here happens between two calls. The engine, which can be cut, is modelled.
- Cost: a thing that is made before another one is deleted can meet it at the service, such as two products with one code. The provider of cafe24 says which values a shop wants to be unique, and its unit settles what is done then.

### A rename is found by equal things, and never by similar ones

- A pair is one question when type, fields and values are equal. References are compared by address, and a pair that was found counts for the things that refer to it, so a category and its products can be renamed at once.
- The new things are gone through after the things that they refer to, and each is looked up once among the things that are gone. The time follows the count of the things.
- Rejected: to ask about similar things. What is similar enough is a guess, and 100 products that were replaced would give 10,000 pairs.
- Reason for `--rename` with two things that differ: the person knows, and the tool can check the rest.

### Every deletion is agreed to with one option

- Reason: `docs/language.md` asks for it. A list that loses a product gives a migration that deletes it, and the message names each address, ten at most.
- Rejected: an agreement for each address. A block that is taken out would need one option for each of its things.

### An address keeps its type, and a block its provider

- Reason: a thing of another type at one address is a deletion and a making. The fields that referred to the address may refer to it still, and then no order of the operations keeps each reference on a thing that is there. A new name takes the case away.
- Reason for the provider: an environment names one target for a block. Things of the provider before could not be deleted any more, because no environment names their target.
- It follows that a migration needs no provider beside a type, and keeps the form that `docs/language.md` gives.

### The snapshot is a text in the form of the state

- One thing a line, in the order of the addresses, with the provider before the type.
- Reason: a person reads the change of the snapshot in git as the change of the state. The order of the addresses makes it follow from the state alone, also when entries of `main.pleand` change places.
- The reader of the language reads it. `pleand migrate` will read the same values in the migrations.
- Rejected: JSON. It needs a library and a second form for each value, and a migration file has to be read in this form anyway.

### `sum` covers the snapshot

- Reason: the next migration is the difference from the snapshot. A snapshot that was changed by hand, or a merge that took one side of it, would give a wrong migration without a word.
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
- Reason: whatever a cut run leaves does not fit `sum`, and the fault says how to go back.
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
- [A migration shows each value] → A text of a product stands in the state file, in the migration and in the snapshot. A repository with 100,000 products gets three copies.
- [A new dependency] → `sha2` 0.11.3 brings eight other crates into the program, each under MIT or Apache-2.0, as a throwaway build listed them. `Cargo.lock` holds their versions, and `lock:check` refuses another one.
