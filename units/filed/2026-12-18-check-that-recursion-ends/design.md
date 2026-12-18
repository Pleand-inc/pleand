# Design

## Context

- The names check refuses two functions that call each other, and a `let` that uses itself. What is left is a `fn` that names itself, and a function that is reached as a value.
- The types check accepts a `struct` and an `enum` that hold themselves when a value of them can be written, and counts every function as such a value.
- The values of the language are finite, and nothing changes one after it was made.
- `map`, `filter`, `flat_map` and `fold` cover what a recursion over a list does elsewhere. A recursion is left for what holds itself, such as a tree of categories, and `flat_map` is the one way to put lists together.
- Nine projects were given to the program of `develop` on 2026-12-18, each with a function that may not end or a type that allows one, and it accepted each. In a copy of their calls in TypeScript, the calls that take parts of two parameters in turn still went on after 1,000,000, and those through `enum Loop { Again(fn(Loop) -> Int) }` until the stack was full.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- The evaluation of each project that the check accepts ends.
- The walk of a tree in its usual form is accepted.

**Non-Goals:**

- A limit on the time or the memory of an evaluation. [Dhall](https://docs.dhall-lang.org/discussions/Safety-guarantees.html), in which every evaluation ends, says that "finite" can still be very long.
- A form in which a person states why a recursion ends.

## Decisions

### A crate of its own checks the recursion, after the types

- `pleand-recursion` depends on `pleand-syntax` and `pleand-names`, and gives its faults alone. The command runs it when no type has a fault.
- Reason: it needs the meaning of each name and no type. It changes when the accepted form of a recursion changes, and the types check does not.
- Reason for the order: a call with a value of a wrong type would get a second fault for the same mistake.

### One parameter gets a part in every call

- Reason: the value of that parameter gets smaller with each call, and a finite value has an end. Without "the same one", `f([], [1])` of the scenario "Parts of two parameters in turn" goes on without end.
- [Lean](https://lean-lang.org/doc/reference/latest/Definitions/Recursive-Definitions/) asks for the same in its structural recursion, and [Rocq](https://rocq-prover.org/doc/V9.0.0/refman/language/core/inductive.html) for one decreasing argument.
- Rejected: an order of several parameters, as in [Agda](https://agda.readthedocs.io/en/latest/language/termination-checking.html), where a later one may get smaller while the earlier ones stay the same. Nothing that a project of this language needs was found that asks for it. To accept it later refuses no file that is accepted now.
- Cost: the merge of two sorted lists, which takes a value from the one or from the other, is refused although it ends.
- Rejected: a number that gets smaller, as in `down(n - 1)`. `down(-1)` would not end, and the check would have to know what each comparison before the call says. `range` with `fold` does what such a function does.

### A field and a value that a function over a list gives are parts too

- Reason: a field stands inside its record, and a value of a list inside its list, so each is smaller than what holds it, as what a pattern takes out is. The functions over a list are part of the language, so it is known that they give the values of the list and no other.
- Reason: without it no function can walk a `struct` that holds itself, because a field is read without a pattern. The usual walk, `branches.flat_map(|branch| …names(branch.children)…)`, is refused too.
- Rejected: the sentence of `docs/language.md` as it stands, which counts what a pattern takes out alone. A person would have to write a tree as an `enum` without the names of its fields, or walk its lists with a second pattern.
- A function that is named and not written there, as in `children.map(count)`, is not looked into.

### What a block, an `if` and a call give is no part

- Reason: the form that is accepted can be told in one sentence, and a fault names one place. `let more = rest; f(more)` is accepted, because the line gives a name and nothing else.
- Cost: `f(if long { rest } else { more })` is refused although it ends. Two calls, one in each side of the `if`, are accepted.

### A function that hands its own name on is refused

- Reason: what is handed on can be called with any value, and the check sees no call.
- Cost: `children.map(count)` inside `count` is refused, and `children.map(|child| count(child))` is written in its place.

### A type holds itself in no parameter of a function

- Reason: `fn apply(one: Loop) -> Int { match one { Again(f) => f(one) } }` with `apply(Again(apply))` calls itself without end, and no function in it names itself. The manual of Rocq refuses such a type for the same reason and shows the loop that it would allow.
- A type in the parameters of a function that stands in the parameters of another is refused too, as in [Lean](https://lean-lang.org/doc/reference/latest/The-Type-System/Inductive-Types/): "no matter how many function types are nested around it".
- Reason: the sentence is short, and no use of the form that it refuses beyond need was found.
- Rejected: to refuse the call in place of the type. The check would have to follow each function through each value that may hold it.
- Rejected: to refuse every function in a type that holds itself. `enum Step { Done, More(fn() -> Step) }` gives no way to go on without end.
- The types that hold each other are found with the search for groups that `pleand-names` has.

### Each call without a part gets a fault, and calls that differ get one

- Reason: each call without a part is a mistake of its own. When the calls only differ in their parameter, one decision of the person mends them all. The fault stands at the first call that leaves no parameter, and not at the first call of the function, because the calls before it agree.
- When a call without a part stands beside calls that differ, the first is told alone.

## Why this is enough

This is an argument and no proof, and no program has run it: the language has no evaluation yet.

- A chain of calls of one `fn` to itself gives one parameter a smaller value each time, and a value is finite, so the chain ends.
- A `fn` that does not call itself calls functions of other names, which form no circle, or a function that it got as a value.
- A function that is a value was written at a place in the files. To go on without end it has to get itself, or a value that holds it, as an argument. The type of that argument then stands in the parameters of the type of the function, and holds it. A type that is written in no declaration cannot hold itself, which `types-of-a-project` says, and a declared one that does so is refused here.

The unit of the evaluation tests it: it evaluates generated projects that the check accepts, and none may go on without end.

## What was measured

Each was run once on macOS arm64 on 2026-12-18, with the program that is built for use and with nothing else of the work running. The whole command took:

- 0.36 seconds for 10,000 functions that each call themselves, and 0.02 for one function with 10,000 calls of itself.
- 0.09 seconds for a function of 300 parameters that calls itself 300 times.
- 0.04 seconds for 10,000 types that hold each other in one circle.
- 1.26 seconds for 10,000 such types with a fault in each.

## Risks / Trade-offs

- [A form that the check accepts does not end] → Each way to take a part has a scenario that shows what is no part beside it. The unit of the evaluation runs generated projects.
- [A person is refused a function that ends] → The fault names the call, and `docs/language.md` gives the form that is accepted. Every form that is refused now can be accepted later without a change of a file.
- [A project asks for more than the computer has, and ends by this check] → `docs/language.md` says that the check tells that an evaluation ends and not when.

## Scenario review

One run searched 7 requirements with 38 scenarios. It returned 47 clauses, 17 clauses that no scenario shows or that the scenarios show in part, and no behavior.

Ended: 2026-12-18T08:02:03Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A call gives at least one parameter a part, and not every one | none | "One parameter of two gets a part" |
| A call counts wherever it stands in the body | none | "A call in each other place of a body" |
| The fault of a call without a part says so | none | "A number that changes with each call" |
| The rest of a list after two values or more | none | "The rest after two values" |
| A name that a pattern gives to the whole stands for it | none | "A name that a pattern gives to the whole" |
| What an operator, a `match` and each function over a list give is no part | none | "What something else gives" |
| What is taken out of such a result is no part | The requirement on parts now says so | "A pattern, a field and a function over a list over what a call gives" |
| The fault of calls that differ stands at the first call that leaves no parameter | none | "The third call of four" |
| That fault names the function and says what is wrong | none | "Parts of two parameters in turn" |
| Each place where a function uses its own name gets a fault | none | "Its own name at two places" |
| That fault names the function and says what is wrong | none | "Its own name as an argument and in a `let` line" |
| A type that holds itself may take another type in a function | none | "A type that holds itself and takes another" |
| The fault of a type names the type and says what is wrong | none | "A type that takes itself" and "Through another type" |
| Each other check that finds a fault keeps the recursion from being checked | none | "A fault of another check keeps the recursion from being checked" |
| The faults of one file stand in the order of their places, whatever their kind | none | "Faults of the recursion in two files" |

Asked:

- none

Dropped:

- none

Not searched: each scenario that the table names, and the words "nor what is taken out of that" of the requirement on parts.
