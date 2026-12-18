# Proposal

## Why

`pleand check` reads the text of each file and finds what its names mean, and nothing of what the values are. A product whose price is a text, a category that is a product, a field that the service assigns and a `match` that misses a size pass the check today. The principle B-2 says that every expression has a type and that the types are checked before anything is evaluated, and the evaluation, the migrations and the engine each rest on it.

## What Changes

- The repository gets the crate `pleand-types`. It takes the trees of the files of a project, the meanings of their names and the types of the providers, and gives the faults of the types.
- `pleand check` checks the types when no name has a fault, and prints each fault of a type in the form of the others.
- Every expression gets a type. A value of one type never stands for a value of another, and nothing is converted.
- The type of a `let` and of a parameter between pipes is found from the item that holds it. Where the item leaves it open, as in `let a = []`, the check asks for the type to be written.
- A field of a `struct` that is no `Option` is written, and a field that the type does not have is a fault.
- `cafe24` gives the fields of `Shop`, `Category` and `Product` that the documents use, each required, optional or assigned. The unit of the provider of cafe24 sets the real ones.
- An optional field of a thing that is read gives an `Option`, and an assigned field a `Later`.
- A `match` takes every value of its type, and the fault of one that does not names a value that is missing. A case that no value reaches is a fault.
- A type that holds itself is refused only when no value of it can be written.
- The check of one `match` stops at 10,000,000 rows of patterns, and asks to split a `match` that needs more.
- One mistake gives one fault: what rests on a value with a fault gives none of its own.
- `docs/language.md` and `README.md` are brought to say what the specs of this unit settle beyond them, and the line of result of the command says what was checked.
- Not in this change: whether a recursion ends, whether a target of a `manage` block is named by each environment and has its provider, whether an environment names its `records`, whether a reference finds its thing, the two names and the two things of a `manage` block that are equal, and the evaluation.

## Capabilities

### New Capabilities

- `types-of-a-project`: which type each expression has, what a place takes, and the faults of types.
- `cases-of-a-match`: whether the cases of a `match` take every value of its type, and whether each can be reached.

### Modified Capabilities

- `check-command`: the command checks the types after the names, prints each fault of a type, and its line of result names what was checked. It ends with a status of its own for types of any size.
- `text-of-a-file`: a printed fault of a part of several lines marks what stands on its first line, which the spec left open.

## Impact

- New crate `crates/pleand-types`, and `crates/pleand` depends on it. The table of the providers in `crates/pleand` gets the fields of each type.
- `docs/language.md` and `README.md`.
- No command calls a service, and no file of a project is written.
