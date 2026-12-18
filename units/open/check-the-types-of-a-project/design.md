# Design

## Context

- The crate `pleand-names` gives, for each file, what the name at each place means. It gives no fault for a name after a point, for the name of a field, and for the count of the types between angle brackets.
- A `fn` writes the types of its parameters and of its result. A `let` may write its type, and a parameter between pipes has no place for one in the grammar. A person writes no type that takes a type as a parameter; the functions over a list are the only generic ones, with `Some`, `None` and `[]`.
- The names at the top of the files use each other in no circle, so the types of the `let` items can be found in an order in which each comes after those that it names.
- The reader gives trees of 256 levels at most. A type that is found and not written has no such bound: 200,000 lines that each put the value of the line before into a list give a type of 200,000 levels, and lines that each put it twice into a tuple give a type whose written form doubles with each line.
- What makers of other languages chose and what it cost them was read before this design, in `domains/language-implementation/` of the harness that this repository is worked on from: the files on type inference, on the cases of a match and on type checkers.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- Each fault of a type in a project is told once, at its place, with the type that is taken and the one that is given.
- The check ends for each project that it can read, with no signal and in no time that doubles with each line.

**Non-Goals:**

- Types and functions that take a type as a parameter, written by a person.
- A result for the steps after the check. The evaluation says what it needs of the types, and takes it then.

## Decisions

### A crate of its own checks the types, and gives its faults alone

- `pleand-types` depends on `pleand-syntax` and `pleand-names`. It knows no file system and no provider by name.
- Reason: the types change for other reasons than the names do, and the tests give it trees without a program.
- Rejected: a map from each expression to its type in the result. No step that is built reads one.

### A provider is given to the crate as a table of its types with their fields

- A type of a provider is a thing or a target, and each field has a name, a type and whether it is required, optional or assigned. The table stands in `crates/pleand`, and the names of the types that `pleand-names` takes are read from it.
- Reason: D-1, the engine and the language know no service. One table keeps the names and the fields of a provider together.

### The type is passed down where it is known, and open types are solved inside one item

- The check passes the type that a place takes down into the expression, and finds the type of an expression where the place takes none. An open type, such as the element of `[]` or a parameter between pipes, is a variable that the rest of the same item can settle. Nothing is generalized: a function bound by a `let` has one type.
- An item is a `let` at the top, a `fn`, or a block of `manage` or `environment`. When it ends, a variable that is still open is a fault.
- Reason: with the types of each `fn` written, almost every type is known before it is needed, and a fault stands where the value is and not in another item.
- Rejected: inference for a whole file without written types, as in Elm and Roc. A mistake is then told far from its place, and a person writes the types anyway to find it.
- Rejected: passing types down with no variables at all. `let same = |x| x` in a block, `[]` as the start of a `fold` and `None` in a list would each need a written type, and the grammar has no place for one at a parameter between pipes.
- Rejected: functions without a written type that stand for each type. A block has no need for them that a run showed, and they make a fault harder to place.
- Cost: `|p| p.amount` bound by a `let` without a type is refused, because the field is read before a use settles `p`. The person writes `let read: fn(Price) -> Int = |p| p.amount`.
- A function after a point is one over a list, so `|xs| xs.len()` makes `xs` a list and is checked. A field says nothing of the kind: several types may have one of that name.

### An operator asks what it takes when its item ends

- `+` makes the types of its two sides one, and the question whether that type is an `Int` or a `Decimal` is asked when the item ends. `==`, `<`, `contains` and a text do the same.
- Reason: `|x, y| x + y` is checked without a guess and without a search. Swift tries each meaning of an operator in turn, and its makers name that as a cause of the slow check.
- Rejected: an `Int` where nothing settles the type. The fault would stand at a later place than the cause.

### The arguments of a call are checked in their order

- Reason: each generic function takes its list or its start before its function, so the type of a parameter between pipes is known when the function is checked.
- Rejected: two rounds, with the functions after the other arguments, as C# and rustc do. No call of this language needs it.

### A type that holds itself is refused when no value of it can be written

- `struct Link { next: Option<Link> }` is allowed and `struct Loop { next: Loop }` is refused.
- Reason: a value of the language is finite, and how it is held in memory is no matter of the person who writes it.
- A function counts as a value that can be written, whatever it gives, so `struct Step { next: fn() -> Step }` is allowed. Whether a function ends is checked by the unit of the recursion.

### `Secret`, `Records` and `Later` are types like the others, and no operation takes them

- A `let`, a list and a field of a `struct` may hold one. A text, a comparison, an operator and the condition of an `if` refuse it by their own rules, and no pattern but a name or `_` fits it.
- Reason: what is kept is that a secret is never shown and that nothing is computed from a value that a service assigns. Both hold without a rule on where such a value may stand.
- Rejected: the sentences of `docs/language.md` that let a `Secret` stand in a field or a parameter and nowhere else, and a `Later` in a field of a thing and nowhere else. They refuse `let app = secret("APP")`, which shows nothing. The document is brought to the rule of this unit.

### An optional field of a thing gives an `Option` when it is read

- Reason: the field may be left out, and the one who reads it has to say what holds then.
- Rejected: a fault when a field that was left out is read. Whether it was left out is known only when the file is evaluated.
- Cost: `stock: shirt.stock` is refused, because the field takes an `Int` and the value is an `Option<Int>`.

### The check of the cases follows Maranget

- The function that tells whether a row of patterns is useful after the rows before it answers both questions: a `match` misses a value when a row of `_` is useful after all its cases, and a case is never reached when it is not useful after those before it. The variant that returns an example gives the value that is named.
- Reason: one function answers both, and OCaml, Elm, Roc and rustc rest on it.
- Rejected: the decision tree of Jacobs, which Gleam uses. It is made to compile a `match`, and the evaluation of this language tries the cases in their order.
- Cost: the question is NP-complete, and a `match` can be written whose check takes a time that doubles with each column. Maranget found the cost low on ordinary programs.

### The check of one `match` stops at 10,000,000 rows

- Beyond them the `match` is a fault that asks to split it.
- Reason: the check is to end for each project that it can read. A count of the rows was made with a script of its own, which goes through the columns from the left: a `match` made to be hard looked at 499,684 rows with 25 columns, at 12,582,876 with 33 and at more than 50,000,000 with 41. One with 40 cases that each have a `true` at another place looked at 820.
- Rejected: no limit, with the cost told. By the growth of those counts, a `match` of 62 cases then keeps the command from ending in a time that a person waits for.
- Cost: a `match` that is right and passes the limit is refused. The scenario of 1,000 variants holds the size that has to pass, and the build counts its rows.

### A case that no value reaches is a fault

- Reason: the language has no warnings, and such a case is a mistake of the one who wrote it or a rest of a variant that is gone.
- Cost: `_` after each variant is listed is refused.

### Each type is held once, and a type has a depth

- Two types of one form are one entry of a table, so two types are compared by their numbers and a walk looks at each entry once. The depth of a type is kept with it, and a type of more than 256 levels is a fault where it is made.
- Reason: a type whose written form doubles with each line has one entry a line. The limit on the depth lets each walk descend, as the limit of the reader does for a tree.
- Rejected: a tree of its own for each type. Two such trees of 100 lines are compared in 2^100 steps.
- A walk from a `struct` to the types of its fields is no descent of a type, and is written as a loop over a list, because 10,000 types may each hold the next.

### A value with a fault has an unknown type that fits each place

- Reason: what follows from a mistake is no fault of its own. rustc, Elm and Roc each do the same.

### No model and no proof for this unit

- Reason: the rules hold no state and no order of events, which is what the models of this project are for. Tests of each scenario and the mutation run carry them.

## Answers to the questions of the levels

- Responsibility: `pleand-types` owns what type a value has and what a place takes. `pleand-names` keeps what a name means, and `pleand` the providers, the order of the checks and the output.
- Mixed reasons to change: the check of the cases stands in a module of its own, which takes a type and patterns and knows no expression.
- External values: none beyond the trees, which the reader checked.
- The combined path: the scenarios of `check-command` run the program on files with faults of types, and on the example project.
- Boundaries and dependencies: `pleand` -> `pleand-types` -> `pleand-names` -> `pleand-syntax`. No arrow goes back.
- Owner of a rule: the fields of `cafe24` are owned by the table in `crates/pleand`, and the spec `types-of-a-project` names them until the unit of the provider has a spec.
- Compatibility: a project that passes the check today and has a fault of a type is refused from this change on, and no version is promised (S-8).
- Partial failure: a fault of one item keeps no other item from being checked.

## Scenario review

One run searched 28 requirements with 87 scenarios. It returned 123 clauses, 29 clauses that no scenario shows or that the scenarios show in part, and 13 behaviors.

Ended: 2026-12-18T06:56:47Z

Cut:

- Split: "A type is nested 256 levels deep at most" also stated the fault of a type that would hold itself, which is another behavior and became "No type that is found holds itself", with its scenario.
- Split: "A fault writes a type as a file writes it" also stated the cut below the fourth level, which became "A fault writes a type down to its fourth level", and its scenario got the type of four levels that is written whole.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| 25 of the 29 clauses: the count of types of `Later`, of a `struct` and of each built-in type; the required and the assigned fields of `cafe24`; the operators with a type that they do not take, and `==` and `!=` as a `Bool`; two types under `==` and what a type holds deeper; the arguments of `map`, `zip`, `contains` and `len`; `rem`; a pattern `true`; a pair whose first value is no `Text`; an operator over a value with a fault; a type of 300 `struct`; a type of another file in a fault; the variant that is named of several; the types without a pattern; the words of a case that no value reaches; and a `match` whose value has a fault, twice | The requirements hold them | A scenario of each requirement that shows it, or the missing thing named in the one that shows the rest |
| A `struct` that holds one without a value gets a fault too | The proposal: one mistake gives one fault | The requirement on values that can be written, and "A type that holds one without a value" |
| `let a: Int = []` gives two faults | The same | "A value that is open and stands in a wrong place" |
| `"a" + 1` gives two faults | The same | The requirement on operators names the one, and "Two sides of different types" rejects the second |
| A side of an `if` and the whole `if` both get a fault | The same | The requirement on sides and cases, and "A whole whose type is written" |
| A record over a value of another type also lacks its fields | The same | "A value of another type after `..`" asks for one fault |
| A name of a pattern with a fault, a parameter whose type has a fault, and a parameter that a value with a fault leaves open each get a fault | The same | The requirement on faults that follow, "A name of a pattern with a fault", "A parameter whose type has a fault" and "A value with a fault that is used" |
| The `xs` of `\|xs\| xs.len()` is not known | The requirement on the type of a parameter: the uses inside the item give it | The requirement on the functions over a list, and "A parameter that a function over a list makes a list" |

Asked:

- Four behaviors that nothing written allowed or forbade were not asked one by one. The session settled each with a sentence of a requirement and a scenario, and puts them to the team member together, with the approval of the proposal: the entries of a list are compared with the type that its place takes, and with the first entry elsewhere; a part of a type that is not known is written as `_`; a fault of a part of several lines marks what stands on its first line; and the check of one `match` stops at 10,000,000 rows.

Dropped:

- The kind of a type of `cafe24`: "A value that is no thing" of the `manage` blocks and "A value of another type" of the `environment` blocks show it.
- A written type that is nested: the limit of the reader on the levels of a file holds it, and the sentence no longer speaks of it.
- An optional field that is left out is `None`: the check sees no value, and the sentence left the requirement. The evaluation settles it.
- The module before a name when two types of one name stand in a fault: "Two types of one name" shows it.

Not searched: every scenario and sentence that the rows above and the list under Asked added, the requirement "The check of one `match` has an end that is near", and the delta of `text-of-a-file`.
