# Design

## Context

- Five checks run before: the text, the names, the types, the recursion and the values. The evaluation gives each `manage` block and each `environment` block as names with values.
- Values stand in one store. A thing that many others hold stands there once when one `let` made it, and once for each time when a function made it anew.
- `docs/language.md` settles what a reference is: the entry of the same block that is equal to the thing in the field, with no two equal entries in one block.
- `docs/language.md` settles what an environment names: `records`, and each target that `main.pleand` manages.
- 16 small projects with a reference, two equal entries or an incomplete environment were given to the program on 2026-12-18. It accepted 14, and refused the other 2 for a type.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- The things of a project in the form that a migration writes: an address, a type, and fields whose values are plain or an address.
- A reference that finds no entry is told before a migration is written, with what a person has to add.

**Non-Goals:**

- A reference from a thing of one target to a thing of another.
- A `Later` in a field of a thing. No type of a provider has such a field yet.
- What a name of a secret may hold, and whether its variable is there.

## Decisions

### A crate of its own finds the references, after the evaluation

- `pleand-state` depends on `pleand-evaluation` and, for the places and the form of a fault, on `pleand-syntax`, and gives the things with their addresses.
- Reason: the unit of the migrations compares two states of this form, and reads one of them from `migrations/snapshot`, which no evaluation made.
- Rejected: a part of `pleand-evaluation`. Everything that reads a snapshot would depend on the evaluation.

### Equal things get one number

- The store is walked once, and a thing gets the number of the first one that has its type, its fields and its values. A thing that holds another is numbered after it.
- Reason: the time follows the count of the values. `pleand check`, built for use, took this time of the processor and this memory, without this unit and with it:

  | What a block holds | Without | With |
  | --- | --- | --- |
  | 100,000 products that share one category | 0.02 s, 46 MB | 0.11 s, 148 MB |
  | 100,000 products that each make that category anew | 0.02 s, 49 MB | 0.14 s, 148 MB |
  | 100,000 categories and a product in each | 0.05 s, 66 MB | 0.27 s, 276 MB |
  | 800,000 categories | 0.16 s, 255 MB | 0.72 s, 915 MB |

- No type of the provider at hand holds a thing of its own type. A throwaway program numbered a category with 1,000,000 parents, each the parent of the one before, in 0.52 s with 330 MB.
- Most of the memory is the things with their addresses: each holds the names of its type and of its fields as texts of its own. They stay so here, and the unit of the migrations, which compares two states, settles whether things share them.

- Rejected: to compare each field with each entry. 100,000 products that each have a category of their own take up to 10,000,000,000 comparisons.
- Reason: the same numbers find two equal entries.
- The walk keeps what waits in a list of its own, as the evaluation does, because a thing can hold a thing for many levels.

### The fault stands at the entry

- Reason: a thing may come from a function that many entries call. What a person adds or corrects is an entry.
- An entry that `..` gives has no place of its own, so the fault stands at the list after `..`, as a name that is given twice does already.
- The message names the address of the entry, the field and the thing, so that a person who misspelled a name sees it.

### A thing that is missing gives one fault

- It stands at the first entry that refers to the thing.
- Reason: 100 products of a category that was left out are one mistake.

### An entry that is equal to an earlier one gives one fault, and the fields that hold its thing give none

- Reason: one mistake gives one fault, as in the evaluation. A person who takes out the second entry has corrected each field too.
- Rejected: a fault for each pair. A list that gives 100 equal entries would print 4,950.

### A block with things of two providers is not compared with the environments

- Reason: whichever provider an environment names, one of the things would not fit it, and the mistake is the entry.

### `records` and `on_drift` are no names of a block

- Reason: an environment would give one name to its store and to a target. `docs/language.md` forbids it, and nothing checked it until now.

### An environment may name a target that no block manages

- Reason: when the block of a shop is taken out, its things are still to be deleted there, and the tool calls only a target that the environment names (C-1).

### `records` has no default

- Reason: without a store the tool can neither know what was carried out nor keep the value that it writes over (C-3). `on_drift` has a default, because `Fail` is right without a word of the person.

### The provider of a target is the one of its things

- The entries of a block are things of one provider, and each environment gives the block a target of that provider.
- The fault of a mixed block stands at the entry, and the fault of a target at the target in `project.pleand`. A person corrects each where it was written.
- A block without an entry says nothing of its provider, so it takes a target of each.

### An environment that lacks several names gives one fault

- Reason: all of them are added at one place, in one block. The message names each, so that a second run does not bring the next one.

### A thing is written in short in a message

- Reason: a product can hold a description of many thousand characters and a category with a parent. The message has to show which thing was looked for, and the line of the file stands below it.

## Risks / Trade-offs

- [Two entries that a person wants to be equal are refused] → A shop that is to hold two things with the same fields cannot be written. The fault names both addresses. In the provider at hand a product has a `code` that tells it from another one, and a category has its `name` alone, so two categories of one name cannot be written. A `parent` of a category comes with the provider of cafe24.
- [A change in one field of a category breaks each reference that was written out] → The message shows the thing that was looked for. A `let` for the category keeps the two in step.

## Scenario review

One run searched 14 requirements with 37 scenarios: each of the two new specs, and what the delta of `check-command` changes. It returned 51 clauses, 10 clauses that no scenario shows or that the scenarios show in part, and 8 behaviors.

Ended: 2026-12-18T09:27:00Z

Cut:

- "100,000 things that refer to one" was taken out of the requirement on equal things, because no clause of it speaks of a size. The requirement "The references of each project that can be evaluated are found" was written for it, with the scenario "A thing that holds others 100,000 levels deep".
- The requirements on `records` and on the targets of an environment became one, because one fault names all that an environment lacks.
- "An environment may name a target that no block manages", "The entries of a block are things of one provider" and "An environment names a target of the provider of the things" were split from the requirement on targets, one behavior each.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The entries stand in the order of the blocks | none | "Two blocks" |
| A field refers to an entry of its own block, of its type, with the same written fields | none | "Entries that are nearly equal, and an equal one of another block" |
| A thing that is missing gives one fault for each block | none | "Two blocks that lack the same thing" |
| A value of each kind is written as a file writes it, and a text of 40 characters is not cut | none | "A value of each other kind" |
| The fault of a project without an environment has no place | none | "No environment" |
| The fault of a target of another provider names the block and both providers | none | "A target of another provider in one environment" |
| A fault of a value keeps the environments from being checked | none | "A fault of a value keeps the references and the environments from being checked" |
| The faults of both kinds stand in one order of places | none | "Faults of the references and of the environments" |
| The fault of an entry that `..` gives stands at the word `manage` | The spec `values-of-a-project`: one list after `..` that gives a name twice is a fault at that list. The requirements now say so for a missing thing and for a second provider | "An entry that `..` gives and whose field finds none" and "A list after `..` that gives a thing of a second provider" |
| One list that gives 100 equal entries gives 4,950 faults | The spec `values-of-a-project`: a place that is reached from several items gets one fault. The requirement now says how many | "Three entries that are equal, and a field that holds their thing" and "A list after `..` that gives equal entries" |
| A field that holds the thing of two equal entries is a fault too | The proposal: a field is a fault when no entry is equal to its thing. The requirement now says so | "Three entries that are equal, and a field that holds their thing" |
| Each field is compared with each entry | No sentence of a spec speaks of the time. The decision "Equal things get one number" settles it | "100,000 things that each refer to another one" |
| `manage records { }` takes the store for its target | `docs/language.md`: no target is named `records` or `on_drift`. It got a requirement | "A block of each name" |
| The check reads the variable of a secret | The proposal: no command reads a variable of the environment. It got a requirement | "A variable that holds no address" |
| A block of two providers gives a second fault at an environment | The spec `values-of-a-project`: one mistake gives one fault. The requirement now says so | "Things of two providers in one block" |

Asked:

- none

Dropped:

- none

Not searched: each scenario that the table names, and the sentences that it says a requirement got.
