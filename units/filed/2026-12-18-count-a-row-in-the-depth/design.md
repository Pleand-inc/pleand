# Design

## Context

Run on 2026-12-18 on macOS (arm64), with `develop` at 58ac085, the program built without and with optimization. Each line is a file `main.pleand` that holds one row of that form, with 300 and with 200,000 parts:

| Form | 300 parts | 200,000 parts |
| --- | --- | --- |
| `a + a + …` | passes | ends by SIGABRT |
| `a.x.x…` | passes | ends by SIGABRT |
| `a()()…` | passes | ends by SIGABRT |
| `a.m().m()…` | passes | ends by SIGABRT |
| `!!!…a`, `- - -…a` | fault: nested too deep | fault: nested too deep |
| `fn() -> fn() -> … Int` | fault: nested too deep | fault: nested too deep |
| `if … else if … else` | fault: nested too deep | fault: nested too deep |
| `\|x1\| \|x2\| … 1` | fault: nested too deep | fault: nested too deep |

Both builds gave the same lines. With 20,000 parts the first form passed in the build without optimization.

- The tree holds the left side of an operator, the value before a call, the value before a field and the value before a function over it in a `Box`, so a row is as deep in the tree as it is long.
- The reader counts a level in `nested`, which it calls for an expression between signs, for the right side of an operator, for the operand of `!` and `-`, for an `if` after `else`, for a pattern and for a type. It reads a row in a loop and calls `nested` for none of its left sides.
- The entries of a list, of a tuple, of a block, of a `match` and of a text stand beside each other in the tree, by a reading of `crates/pleand-syntax/src/tree.rs`, and were not run.
- The filed design of `read-the-text-of-a-project` decided that a level of depth is a place where the reader descends, with the reason that the limit guards the stack and the reader reads a row in a loop. It looked at the stack of the reader and not at what holds the tree afterwards.
- No scenario of the spec and no test held a row longer than a few parts.

Other files that were run the same day, each with 200,000 parts, in the build without optimization:

| File | What the command did |
| --- | --- |
| `let a =`, 200,000 times `(`, `1`, 200,000 times `)` | one fault: nested too deep, status 1 |
| a pattern of 200,000 times `[` | one fault: nested too deep, status 1 |
| a list of 200,000 values | passed, in 0.3 s |
| 200,000 lines `let aN = 1` | passed, after 230 s |

- The time of the check of names grows with the square of the count of the items at the top of a file: 40,000 `let` lines took 15 s without optimization and 1.1 s with it, and a list of 40,000 names in one `let` took 0.1 s.
- By a reading of `crates/pleand-names/src/circles.rs`, two places of the search for a circle of names take that time: for each item, the list of the values at the top of the file is read from its start to see whether its name is there, and for each group that the search gives, the list of every use of a name. The search itself keeps its path in a list and calls no function of its own, so the length of a chain of names adds nothing to the stack. A chain of `let` lines that each name the next passed with 120,000 lines without optimization and with 200,000 with it.

Not looked at: Linux and Windows, the depth at which each later step would overflow, and a chain of names longer than those two runs.

The unit decides at the level of code. It has no screen.

## Goals / Non-Goals

**Goals:**

- No tree that the reader gives is deeper than 256 levels.
- The command ends with a status of its own for a row of any length.

**Non-Goals:**

- A drop and a walk that do not descend.
- A limit on the length of the line that a printed fault shows.
- The time of the check of names on a file of many items. It is a fault of another kind than the depth of a tree.

## Decisions

### A part of a row is a level of depth

- The reader counts a level for the left side of an operator and for the value before a call, a field or a function over it, and keeps the count until the row ends.
- Reason: the spec already says that each expression that stands inside another is one level deeper, and one limit on the depth of the tree lets every later step, the drop among them, descend without a count of its own.
- Rejected: no limit on a row, with a drop and walks that do not descend. Each later step, the check of types and the evaluation among them, would have to be written without descending, for a row that no state file needs.
- Rejected: a second, larger limit for rows. A row inside a row inside parentheses multiplies the two limits, so the depth of a tree would again have no small bound.
- Cost: a sum of more than 256 terms, or more than 256 calls after each other, is refused. A person writes the terms as a list and folds it.
- This replaces the decision "A level of depth is a place where the reader descends" of the filed unit `read-the-text-of-a-project`.

### The depth of the tree is counted, and not the count of the parts of a row

- `b * b + b * b + …` with 150 `+` is read: its first `b` stands 151 levels deep.
- Reason: what the limit promises to the later steps is the depth of the tree, and a count of parts would refuse a tree that is no deeper than another that is read.

### The levels are counted from the value and from the type that an item holds

- The pattern of a case stands one level below its `match`, as the reader counted it before this change. A pattern of 255 `[` is read in a `match` that is the value of a `let`, and one of 256 is refused.
- A block after `else` is a level, and its value another. The reader counted no level for that block, so `if b { 1 } else { … }` nested 256 times gave a tree 512 expressions deep.
- Parentheses count a level and leave no node in the tree, as before this change.
- Reason: the promise to the later steps is a bound on the whole tree of an item, by each step from an expression, a pattern or a type to one that it holds. A count that starts again at a pattern, or that passes over a block, bounds no tree.
- Rejected: a count of its own for each kind, so that a pattern holds 256 levels wherever it stands. A tree would then be as deep as the three counts together.
- Cost: `if b { 1 } else ` written 256 times before a last block was read and is refused, and is read 255 times.
- Not counted as a step: a struct of the tree that is no expression, pattern or type and stands between two of them, such as a case or a field of a record. By a reading of `crates/pleand-syntax/src/tree.rs`, each such struct holds expressions that the reader counts one level below the expression around it.

### The fault stands at the part that is one too many

- The fault stands at the first sign of that part: `+`, `.` or `(`.
- Reason: the text before it is what the reader accepts, and the place tells the person where to cut the row.

### The test of 200,000 parts runs through the program

- Reason: the overflow came when the program dropped the tree, outside the reader, and a test of the reader alone would pass with a reader that gives a deep tree.
- Each file of that test holds a second line `let b = 1`. Without a `b` in reach, the program before this change did not come to the overflow: it printed a fault of names for each `b`, each with the whole line, and a row of 20,000 parts had not ended after 60 s.

## Answers to the questions of the levels

- Responsibility: the reader owns the limit, and nothing else counts depth.
- Mixed reasons to change: none is added.
- External values: the text of a file, of any length.
- The combined path: the scenario of `check-command` runs the program on a file with a row of 200,000 parts.
- Owner of a rule: the requirement on depth of the spec `text-of-a-file`.
- Dependencies: unchanged.
- Compatibility: a file with a row of more than 256 parts is refused from this change on, and no version is promised (S-8).
- Partial failure: the fault of depth is the fault of its file, and the other files are read.

## Scenario review

One run searched 2 requirements with 7 scenarios. It returned 5 clauses, each shown in part, and 2 behaviors.

Ended: 2026-12-18T05:20:25Z

Cut:

- Nothing was cut: the modified requirement and the added one each state one behavior, and no scenario joins two requirements.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The ways of standing inside another that no scenario named: after `!` and `-`, after `else`, after pipes, after `->`; 256 levels of a pattern and of a type; the depth in the tree for those | None was needed: the requirement held the clause | The requirement names each way, and the scenarios "256 levels of a pattern and of a type", "256 and 257 levels in each other way" and "An `if` after `else`, many times" show them |
| The command and a nesting of 200,000 parts between signs and after `!`, and a file that is long and not deep | None was needed: the requirement held the clause | "A row and a nesting of 200,000 parts" names them, and "A file that is long and not deep" shows the other side |
| The command prints a fault for each part after the 256th | The spec `text-of-a-file`: the reader gives the first fault of a file | The requirement of `check-command` says one fault, and the scenarios of both specs say one |

Asked:

- One behavior that nothing written allowed or forbade was settled by the session and is put to the team member with the approval of the proposal: a row is counted by the depth of its parts in the tree, so that a row of 301 operators of two kinds, 151 levels deep, is read.

Dropped:

- The clause that a side of an operator is a level, for the right side: the right side of an operator is deeper than the operator only through a tighter operator, of which the language has five kinds, or between signs, which "257 levels of an expression, of a pattern and of a type" shows.

Not searched: every scenario and sentence that the rows above and the list under Asked added, and what the build added after the search: the sentence on where the levels are counted from, the scenarios "256 levels of a type", "A pattern stands one level below its `match`", "A block after `else` is a level, and its value another" and "A row over a value that is nested in another way", and the line `let b = 1` of "A row and a nesting of 200,000 parts". The scenario "256 levels of a pattern and of a type", which the review added, named a text that the reader refuses, and was split into the first two of those.
