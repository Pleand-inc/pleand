# Proposal

## Why

`pleand check` says nothing of what a project computes. Each of these passes today: `let a = div(1, 0)`, `let a = 9223372036854775807 + 1`, a `manage` block whose `..` gives a thing the name `Tee S`, and one whose two `..` give the name `tee` twice. A person would learn of them only when a migration is written.

Nothing after this unit can be built without the values: a migration is the difference between two lists of things, and a reference is found by an equal thing. The principle B-5 says that the evaluation ends before the first call of a service and that its result is that list.

The check of the recursion says that an evaluation ends, and not when. `range(1, 9000000000000000000)` passes it, and no computer holds that list.

## What Changes

- The repository gets the crate `pleand-evaluation`. It takes the trees of the files of a project and the meanings of their names, and gives the things of each `manage` block with their names, the values of each `environment` block, or the faults.
- `pleand check` evaluates the project when its recursion has no fault, prints each fault in the form of the others, and says in its line of result how many things the project manages.
- Each `let` at the top of a file is evaluated, also one that nothing uses. The body of a function is evaluated when the function is called.
- These end the evaluation of an item with a fault: a result beyond the 64 bits of an `Int` or the 38 digits of a `Decimal`, a division by zero, `round` to fewer than 0 places, `zip` over two lists of different lengths, and a `..` of a `manage` block that gives a name that no entry could be written with or that the block has already.
- An evaluation takes 1,000,000,000 steps at most and holds 10,000,000 values at most. Both are counted from the files alone, so a project passes on each computer or on none.
- A `Decimal` that is written with more than 38 digits is a fault of the text.
- `docs/language.md`, `docs/decisions.md`, `docs/scope.md`, `docs/principles.md` and `README.md` are brought to say this.
- Not in this change: whether a field that holds another thing finds an entry that is equal to it, whether two entries of one block are equal, and whether each environment names each target. The command still says that these are not checked.
- Not in this change: a command that prints the things.

## Capabilities

### New Capabilities

- `values-of-a-project`: what each expression gives, which things a `manage` block holds under which names, and how much an evaluation may compute.

### Modified Capabilities

- `check-command`: the command evaluates the project after the recursion, prints each fault of it, and its line of result says how many things the project manages.
- `text-of-a-file`: a `Decimal` holds 38 digits at most.

## Impact

- New crate `crates/pleand-evaluation`, and `crates/pleand` depends on it. `crates/pleand-syntax` refuses a `Decimal` that is too long.
- `docs/` and `README.md`.
- A project that passed before is refused when a value of it cannot be computed. The example project gives 5 things.
- No command calls a service, reads a variable of the environment, or writes a file of a project.
