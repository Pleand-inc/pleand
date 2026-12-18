# Design

## Context

Read on 2026-12-18, with `develop` at 17e4180:

- The repository holds `docs/language.md`, `docs/principles.md`, `docs/scope.md`, `docs/decisions.md` and `examples/shop`, its checks, and no Rust code.
- S-2 of the scope puts the state files, the engine and one provider first. Each of them reads files, so the reading of a file comes before them.
- Domains of Home that were read: `language-implementation` (parsers, error messages, testing), `configuration-languages` and `rust`.

The unit decides at the level of code and of architecture. It has no screen, and its output on a terminal is text that the level of content does not cover.

## Goals / Non-Goals

**Goals:**

- Each form of `docs/language.md` is read into one tree, or refused with a fault that names its place.
- The files of `examples/shop` are read by a test.

**Non-Goals:**

- What a tree means: types, names that are not found, a recursion that does not end, references.
- The files of `migrations/`.
- Going on after a fault, which an editor needs.

## Decisions

### The parser is written by hand, as recursive descent with a climb over the operators

- Reason: most languages and tools written in Rust that were read write theirs by hand, and give control of the faults and of the edge cases as the reason. One of them left a generated parser for it.
- Rejected: a parser generator such as lalrpop. Its faults name tokens, and not what was expected in the words of the language.
- Rejected: a crate of parser combinators such as chumsky. Its repository on GitHub is archived, and the grammar would hide in types.
- Cost: no tool proves that the grammar reads in one way. The scenarios of the spec and the test of mutants carry that.

### Two crates, and the program depends on the reader

- `pleand-syntax` takes the text of one file and its name, and gives a tree or one fault. It reads no file and prints nothing.
- `pleand` finds the files, reads them, calls the reader, prints, and sets the status. It holds no rule of the grammar.
- Reason: a formatter and a language server call the reader without the program, and the reader is tested without a file system.

### The reader depends on the standard library alone

- Reason: a public tool that calls services with tokens keeps the code of other parties small. The reader needs none.
- Cost: the printing of a fault with its line and its mark is written by hand.

### The tree owns its text, and each node holds the place where it starts and ends

- A place is a pair of offsets in bytes into the text of the file. A line and a column are computed when a fault is printed.
- Reason: the rules of Rust code of this repository give no type a borrow.
- Cost: the tree copies each name and each text once.
- Comments and blank lines are not kept in the tree. The unit of the formatter decides how they are kept, and may change the tree for it.

### The first fault ends the reading of a file

- Reason: going on after a fault is a concern apart from reporting it, and what it serves is an editor, which is out of the scope.
- Rejected: a list of the faults of one file. Without recovery the second fault of a file is often an effect of the first.
- Cost: a person who made two mistakes in one file runs the check twice.

### The depth of an expression has a limit of 256

- Reason: a parser of recursive descent uses the stack of the program for each level, and a file that nests without end would end the program without a fault.

### The program reads each file on a thread whose stack it sets to 16 MB

- Reason: at 256 levels a build without optimization used about 3 MB of stack, by a measurement of the run that built the reader, and the main thread of a program has 1 MB on Windows and a thread of Rust 2 MB.

### A level of depth is a place where the reader descends

- A chain that is read from the left, such as `a + b + c` or `a.b.c`, adds no level, though each part stands inside the next in the tree.
- Reason: the limit guards the stack, and the reader reads such a chain in a loop.

### `>` and `=` without a space between them are one word

- `let a: Option<Int>= b` is a fault at `>=`.
- Reason: the words of a file are read before their places are known. The formatter writes the space.
- Cost: the fault names `>=` and not the missing space.

### A variant that holds a value is read as a call

- `Fixed(3000)` and `tee(S)` have one form. The reader gives both as a call of a name, and the unit of the types tells them apart.
- Reason: the text does not say which names are variants.

### `check` reads the folder that it is given, and does not look in the folders above

- Reason: a command that finds a project above the folder where it runs can check another project than the one that was meant.

### The reader prints the faults of the program too

- The reader has a trait `Placed`, a message with a place or without one, and prints whatever has it. The fault of the reader and the fault of the program each have it.
- Reason: a fault of a file that could not be read and a fault of an item in the wrong file are printed in the lines of the spec `text-of-a-file`, and those lines are written once.
- Rejected: the program builds a fault of the reader. The messages of the program would stand among the kinds of fault of the grammar.

### A `manage` block in `project.pleand` gets the fault of that file

- It breaks two sentences, and gets the one that says that `project.pleand` holds `environment` blocks alone.
- Reason: that message tells the person what the file may hold, and the other one only where the block goes.

### Three tests run on Unix alone

- The tests of a symbolic link, of a file that may not be read and of a folder that may not be listed are compiled on Unix alone, and with the first of them the parts of its scenario on `migrations` and on a hidden folder.
- Reason: the standard library makes a link and takes a permission away in a form of Unix, and the workflow runs on Linux.
- Cost: on Windows no test shows those behaviors.

### No model and no proof for this unit

- Reason: the reader has no state between calls and no order of steps, which is what a model of Quint describes, and by a reading of the guide of cargo-anneal 0.2.0-alpha.19 its first profile reads numbers and enums without fields, which a tree is not. No run of cargo-anneal on this code checked that.

## Answers to the questions of the levels

- Responsibility: the reader takes a text and a file name and gives a tree or a fault, and changes nothing. The program takes arguments, reads files, writes to the two outputs and gives a status.
- Mixed reasons to change: the grammar changes in `pleand-syntax`, and the finding of files and the output in `pleand`.
- External values: the arguments, the names of the files and the bytes of each file. Bytes that are not UTF-8, a missing `project.pleand` and an unknown command each give a fault of their own.
- The combined path: the scenarios of `check-command` run the program on folders of files.
- Owner of a rule: the specs of this unit own the grammar from its merge on, and `docs/language.md` follows them.
- Dependencies: `pleand` depends on `pleand-syntax`, and never the other way.
- Compatibility: nothing reads the tree but this repository, and no version is promised (S-8).
- Partial failure: a file that cannot be read is a fault of that file, and the other files are still read.

## Scenario review

One run searched 32 requirements with 92 scenarios. It returned 110 clauses, 44 clauses that no scenario shows or that the scenarios show in part, and 21 behaviors.

Ended: 2026-12-18T03:01:07Z

Cut:

- Split: the requirement "A fault is the first one of its file, and names its place" stated two behaviors, and became "The reader gives the first fault of a file" and "A printed fault shows its line and its column", each with its scenarios.
- Nothing else was cut: each other requirement of the two delta specs states one behavior, and no scenario joins two requirements.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The 44 clauses, each a part of a form or a thing of a list that no scenario named: the parts of `let`, `fn`, `struct`, `enum`, `if`, `match` and `environment`, the kinds of names, the keywords, the escapes, the levels and the grouping of the operators, the forms of a pattern, the kinds of entries with commas, the depth of a pattern and of a type, the offsets and the lines of a fault, `migrations` and `main.pleand` below the top | None was needed: the requirement held the clause | A scenario "A part that is missing" under each form, and scenarios that name each thing of each list |
| When a file has a fault, the command prints no line of what it checked | The proposal said that the last line of the command says what was not checked | The proposal and the requirement on faults now say that a run with a fault prints no line of result, and "Two files with a fault each" shows it |
| Two `manage` blocks in a module give two faults | The proposal: not in this change, a second fault of one file | The requirement gives one fault a file, and "Two blocks in the wrong file" and "A block in the wrong file after a fault of the text" show it |

Asked:

- Nineteen behaviors that nothing written allowed or forbade were not asked one by one. The session settled each with a sentence of a requirement and a scenario, and puts them to the team member together, with the approval of the proposal: a carriage return is a space; the name of a module, of a target and of an environment starts with a lower-case letter; `\}` writes a brace, and a `}` alone and an unknown escape are faults; `use` with empty braces is a fault; a `struct` may have no field; `fn() -> Int` is a type; a call and a field bind tighter than `!` and `-` before the value; `(1,)` is a fault; a block stands wherever an expression stands; a `manage` block holds spreads at any place; a comma may follow the last pattern, type and parameter between pipes; the line of marks copies a tab and counts a wide character as one; a fault of a file that is not UTF-8 has no line; a path that is no folder ends with 2; the path by which a project is given may start with a point; no symbolic link is followed; a folder that cannot be read is a fault; `project.pleand` and `main.pleand` below the top are modules; and an argument after `check` that starts with `-` prints the usage.

Dropped:

- none

Not searched: every scenario and sentence that the rows above and the list under Asked added, and the two sentences with their scenarios that the building added after the search: one `^` for a part without a character, and the fault of a `manage` block in `project.pleand`.
