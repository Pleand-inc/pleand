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

- `pleand-state` depends on `pleand-evaluation` and `pleand-types`, and gives the things with their addresses.
- Reason: the unit of the migrations compares two states of this form, and reads one of them from `migrations/snapshot`, which no evaluation made.
- Rejected: a part of `pleand-evaluation`. Everything that reads a snapshot would depend on the evaluation.

### Equal things get one number

- The store is walked once, and a thing gets the number of the first one that has its type, its fields and its values. A thing that holds another is numbered after it.
- Reason: the time follows the count of the values. To compare each field with each entry takes the product of both, which is 10,000,000,000 comparisons for 100,000 products in one category each.
- Reason: the same numbers find two equal entries.
- The walk keeps what waits in a list of its own, as the evaluation does, because a thing can hold a thing for many levels.

### The fault stands at the entry

- Reason: a thing may come from a function that many entries call. What a person adds or corrects is an entry.
- The message names the address of the entry, the field and the thing, so that a person who misspelled a name sees it.

### A thing that is missing gives one fault

- It stands at the first entry that refers to the thing.
- Reason: 100 products of a category that was left out are one mistake.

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

- [Two entries that a person wants to be equal are refused] → A shop that is to hold two things with the same fields cannot be written. The fault names both addresses. The providers of the first two services have a field that differs for each thing, such as the code of a product.
- [A change in one field of a category breaks each reference that was written out] → The message shows the thing that was looked for. A `let` for the category keeps the two in step.
