# Design

## Context

- Four checks run before: the text, the names, the types and the recursion. What reaches the evaluation has no name without a meaning, no value at a place that takes another type, no `match` without a case that fits, and no recursion that may go on without end.
- The trees hold a file as it was written. `pleand-names` gives the meaning of each name by its file and its offset. `pleand-types` gives its faults alone.
- The language has no type that finds a value by a key. A person who looks for a price writes a `filter` over the list of prices, once for each product.
- The lint of this repository refuses a value with two owners, and a type that borrows.
- 20 small projects that compute a wrong, a doubtful or a huge value were given to the program of `develop` on 2026-12-18. It accepted 16, and refused the other 4 for a number that is too long for an `Int` or for a name that was given twice.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- The things of each `manage` block with their names, in a form from which the next units compare two states and find references.
- A mistake that a value shows is told with its place, before a migration is written.
- The command ends with a status of its own whatever a project computes.

**Non-Goals:**

- References, equal entries, and what an environment has to name. They are the next unit.
- A command that prints the things. `pleand generate` writes them.
- What a name of a secret may hold. It is settled where the secret is read.

## Decisions

### A crate of its own evaluates, after the recursion

- `pleand-evaluation` depends on `pleand-syntax`, `pleand-names` and `pleand-types`. From the last one it takes the description of a provider alone, which says which fields of a thing are optional and which are assigned. Its tests depend on `pleand-recursion` too.
- Reason: the next units need the values and not the checks, and the evaluation changes when the meaning of an expression does.
- Reason for the order: a recursion without end has to be refused before anything runs.

### The trees become a list of instructions, and one loop carries them out

- Each body of a function and each item becomes a row of instructions, and the loop keeps the values that wait and the calls that are open in lists of its own.
- Reason: the depth of a recursion is then no matter of the stack of the thread. `total`, the example of `docs/language.md`, calls itself once for each price of its list. A trial kept 1,000,000 open calls in 150 MB.
- Reason: a function between pipes outlives the expression that made it. It would have to borrow its body from the tree or copy it; here it holds the place of its instructions.
- Rejected: a function that walks the tree and calls itself. It is shorter, and needs a limit on the depth that a person meets with a list of some thousand values.
- A name is found when the instructions are made, and not with each evaluation.

### Values stand in one store, and are named by their place in it

- A list, a record, a text and a function are written into the store once and never changed, and a value that holds one holds its place. They are given back together when the evaluation ends.
- Reason: a value that many others hold, such as a category, is held once. To give back a chain of 1,000,000 values one by one would overflow the stack, as it did with a row of 200,000 operators in the unit `read-the-text-of-a-project`.
- Reason: `a == a` is told from the place alone. It is right, because each value that can be compared is equal to itself.
- Cost: a value that nothing needs any more is kept until the end. The limit on values holds that.

### An evaluation has two limits, on its steps and on the values that it holds

- 1,000,000,000 steps and 10,000,000 values for the whole project. What an instruction will cost is counted before it is carried out, so that no single one passes a limit by far.
- Reason: that a recursion ends says nothing of when. [Dhall](https://docs.dhall-lang.org/discussions/Safety-guarantees.html) states the same of its own evaluation.
- Reason: a count gives the same answer on each computer, and the principle B-3 asks that a file gives the same state each time. Kubernetes counts [cost units](https://kubernetes.io/docs/reference/using-api/cel/) that are "independent of system load and hardware", and Starlark in [Go](https://github.com/google/starlark-go/blob/master/starlark/eval.go) and in [Rust](https://docs.rs/starlark/latest/starlark/eval/struct.Evaluator.html) has a limit on steps, the latter one on memory beside it.
- Rejected: a limit on time, such as `--timeout` of [Pkl](https://pkl-lang.org/main/current/pkl-cli/index.html). A project would pass on one computer and fail on another.
- Rejected: no limit. The system ends the program when the memory is full, and nothing says which line asked for it.
- Rejected: one limit. The finished program, built for use, gave the numbers below while other programs loaded the computer. The time is that of the processor, and the best of three:

  | What a project computes | Steps | Values | Time | Memory |
  | --- | --- | --- | --- | --- |
  | 10,000 products, each with two texts | 240,013 | 120,016 | less than 0.01 s | 9 MB |
  | 100,000 products | 2,400,013 | 1,200,016 | 0.03 s | 48 MB |
  | 3,000 codes, each looked for in 3,000 | 72,054,013 | 18,011 | 0.29 s | 3 MB |
  | 5,000 codes, each looked for in 5,000 | 200,090,013 | 30,011 | 0.80 s | 4 MB |
  | A recursion over 1,000,000 numbers | 16,000,015 | 8,000,007 | 0.04 s | 203 MB |
  | A list of 9,000,000 numbers | 9,000,006 | 9,000,003 | less than 0.01 s | 209 MB |
  | A comparison that passes the limit on steps | 1,000,000,000 | | 4.24 s | 3 MB |
  | Texts that pass the limit on values | | 10,000,000 | less than 0.01 s | 261 MB |

  A limit on steps that keeps the memory of the list small refuses the third row, which a person writes to find a price. So steps guard the time, and values guard the memory.
- Cost: a project that is right and passes a limit is refused. It has to look for its values in smaller lists or in fewer.
- The numbers may be raised later without a change of a file.

### Each `let` at the top is evaluated, also one that nothing uses

- Reason: a person sees a mistake in the line where it was made, and not in the week in which something uses it.
- A `let` is evaluated when it is first needed, and the others follow in the order of the files.
- Rejected: to evaluate what a `manage` block needs alone. `pleand check` would pass a module of prices with a division by zero until a product takes one.

### `zip` refuses two lists of different lengths

- Reason: the values that are left over would be dropped without a word. A list of products that loses its last one gives a migration that deletes that product.
- [PEP 618](https://peps.python.org/pep-0618/) gave `zip` of Python a check of the lengths, because the default way "could easily result in silently losing data".
- Cost: who wants the shorter length writes it, such as with a list that is made by `filter`.

### A `Decimal` holds 38 digits, in 128 bits

- Reason: the digits are kept as one whole number with the count of its places, and 38 digits are the most that each whole number of 128 bits with a sign holds. No crate is needed.
- Reason: a result that needs more is a fault, as one beyond the 64 bits of an `Int` is, so no digit is dropped without a word.
- Rejected: [`rust_decimal`](https://docs.rs/rust_decimal/latest/rust_decimal/struct.Decimal.html), which holds 96 bits and 28 places.
- Rejected: [`bigdecimal`](https://docs.rs/bigdecimal/latest/bigdecimal/), with digits without an end. Each product would add up the places of both factors, and the limit on values would have to count digits.
- A literal that is too long is refused by the reader, where an `Int` that is too large is refused too.

### An item ends at its first fault, and one place gives one fault

- Reason: after a fault there is no value to go on with. What uses the item gets no fault, as in the checks before.
- Reason for one fault a place: a function that divides by zero for each of 1,000 products is one mistake.

### The message names the item when the place stands in a function

- `div(n, 0)` in a module says nothing of which of the calls led there. The message names the `let` or the entry, and the values of the operation, such as `div(4, 0)`.
- Rejected: each call on the way, as a trace. It is longer than the fault, and a recursion gives as many lines as it has calls.
- A message shows numbers, lengths and names of entries. It shows no secret, because the evaluation knows only its name.

### A state that the checks before rule out is told as a fault of `pleand`

- The loop meets places that the checks before make impossible, such as a `match` without a case that fits. It ends with a message that says that this is a mistake of `pleand` and not of the file.
- Reason: the lint refuses a stop of the program, and a value made up in its place would go into a migration.

### The command prints how many things a project manages

- Reason: the number changes with the files, so a person sees that a `..` gave something.

### No model and no proof for this unit

- Reason: the evaluation has no order of events from outside and no state that outlives it, which is what the models of this project are for.
- The argument of the unit `check-that-recursion-ends` is tried here. A test makes projects at random, with a fixed start of its numbers, whose functions call themselves in each way that a tree allows. Each project that the check of the recursion accepts has to end without meeting a limit, over values small enough that a recursion that ends stays far from it. Among those that the check refuses, some have to meet the limit, which shows that the test can tell the two apart.

## Risks / Trade-offs

- [The instructions give another value than the expression] → Each form of an expression has a scenario with its value. A test also puts each form between two other parts, because the mutants of the crate showed that a wrong place of a name went unnoticed without it.
- [A limit is too low for a shop] → The table above gives what common projects need, and the fault names the limit.
- [A limit is too high for a small computer] → The table above gives the memory of a project at the limit on values and the time of one at the limit on steps, on one computer.

## Scenario review

One run searched 30 requirements with 81 scenarios. It returned 141 clauses, 23 clauses that no scenario shows or that the scenarios show in part, and 5 behaviors.

Ended: 2026-12-18T08:32:31Z

Cut:

- "Each `let` at the top of a file gets a value, and a function is evaluated when it is called" was split in two, because it stated two behaviors. The second part got the scenario "Two calls with other arguments".
- "A comparison looks at what the two values hold" was split into the one on `<`, `<=`, `>` and `>=` and the one on `==`, and its scenario "Numbers and texts" into three.
- "Each kind of pattern" and "Lists" got other names in their patterns, because the checks before refuse a name that is in reach already.
- "An `environment` block gives each of its entries a value" got its sentence.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A `fn` reads the names of its own file | none | "A `fn` of another file that reads a name of its own file" |
| A difference of more than 38 digits | none | "A sum and a difference of 39 digits, and zeros that are not counted" |
| Zeros directly after the point count as digits of a result | none | "Products of 38 and of 39 digits" |
| `<=`, `>` and `>=` over texts, and `>=` over two `Decimal` | none | "Texts" and "Numbers" |
| One variant with two values, and two tuples that differ | none | "Values that hold others" |
| Two things with the same fields and another value | none | "Things" |
| Everything else that an expression holds is evaluated | none | "A part that nothing reads" |
| No variable of the environment is read, also when it is there | none | "A name that is computed" |
| A name with an end of line gives a message of two lines | The proposal: each fault is printed in the form of the others. The requirement now says how the name is written | "A name with an end of line" |
| Nothing says what an `on_drift` that is left out is | `docs/language.md`: it is `Fail`. The requirement now says so | "An environment without `on_drift`" |
| An entry ends at its first fault | none | "Two faults in one item" |
| A part is evaluated before the expression that takes it | none | "Two faults in one item" |
| One place that items of two files reach | none | "One place that items of two files reach" |
| A fault inside an entry names no item | none | "A fault inside the item" |
| An entry that starts with `..` is not named by the message | The requirement asks for the entry, and now says by what it is named | "A list after `..` that calls a function of another file" |
| Steps are counted for expressions, for values that a function is given, and for the bytes of a text that is compared | none | "Each other kind of work" |
| The count depends on the files alone | none | "One project twice" |
| The evaluation of the whole project ends at the limit on steps | none | "A fault before the limit, and one after it" |
| A tuple, a record, a variant, a function and a text count as holding values | none | "Each kind of value that holds another" |
| What waits counts | none | "A recursion of 5,000,000 calls" |
| What waits counts only while it does | none | "Two recursions of 1,000,000 calls, one after the other" |
| A value counts until the end | none | "Values that nothing needs any more" |
| The evaluation of the whole project ends at the limit on values | none | "A list that no computer holds" |
| The memory of the computer decides whether a project passes | The proposal: both limits are counted from the files alone. The requirement on values now says so too | "One project twice" for the steps. No scenario changes the memory of a computer |
| The faults stand in the order of their places and not in that of the evaluation | none | "A fault in a function that stands after another fault" |
| Zeros directly after the point count as digits of a number that is written | none | "A decimal number of 38 and of 39 digits" |
| Zeros at the end before the point are not counted | The proposal: a `Decimal` that is written with more than 38 digits is a fault. The requirement now leaves out the zeros on the right of the point alone | "A decimal number of 38 and of 39 digits" |

Asked:

- none

Dropped:

- none

Not searched: each scenario that the table names, and the sentences that it says a requirement got. The steps for a text that is made were taken out of the requirement on steps, because such a text counts among the values that are held.
