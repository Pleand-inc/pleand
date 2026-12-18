# Proposal

## Why

`pleand check` accepts a project whose evaluation never ends. `fn forever(n: Int) -> Int { forever(n + 1) }` passes today, and the principle B-4 says that a recursion is accepted only in a form that is checked to end. The evaluation, which comes after this unit, has no limit on time and rests on that check.

The sentence of `docs/language.md` on recursion leaves two ways open, and both pass today:

- A function whose calls each take a part of another parameter than the call before can go on without end.
- With `enum Loop { Again(fn(Loop) -> Int) }`, a function reaches itself through a value, and no function names itself.

The same sentence refuses the usual walk of a tree, such as categories that hold categories, because it counts only what a pattern takes out of a parameter, and a field is read without a pattern.

## What Changes

- The repository gets the crate `pleand-recursion`. It takes the trees of the files of a project and the meanings of their names, and gives the faults of the recursion.
- `pleand check` checks the recursion when no type has a fault, and prints each fault in the form of the others.
- A function may call itself only on a part of what one of its parameters holds, and that parameter is the same one in each of its calls.
- A part is what a pattern takes out of the value, a field that is read from it, or a value of a list that `map`, `filter`, `flat_map` or `fold` gives to a function between pipes. A part of a part is a part.
- A function uses its own name in no other way than in such a call.
- A `struct` or an `enum` does not hold itself in a parameter of a function. `enum Step { Done, More(fn() -> Step) }` stays allowed.
- `docs/language.md` and `README.md` are brought to say this, and the line of result of the command says that the recursion was checked.
- Not in this change: how long an evaluation takes. `range(1, 9000000000000000000)` ends by this check, and no computer holds its result. The unit of the evaluation settles what it does with a project that asks for too much.
- Not in this change: whether a target of a `manage` block is named by each environment, whether a reference finds its thing, and the evaluation.

## Capabilities

### New Capabilities

- `recursion-of-a-project`: which calls of a function to itself are accepted, and which types may hold themselves.

### Modified Capabilities

- `check-command`: the command checks the recursion after the types, prints each fault of it, and its line of result names it.

## Impact

- New crate `crates/pleand-recursion`, and `crates/pleand` depends on it.
- `docs/language.md` and `README.md`.
- A project that passed before is refused when one of its functions may not end. The example project has no recursion.
- No command calls a service, and no file of a project is written.
