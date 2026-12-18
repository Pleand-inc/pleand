# Proposal

## Why

The language is settled in `docs/language.md`, and no program reads it. Until one does, nobody knows whether the grammar of that document can be read in one way, and the files of `examples/shop` are checked by no test.

## What Changes

- The repository gets its Rust workspace, with two crates: `pleand-syntax`, which reads the text of one file into a tree or into a fault, and `pleand`, the program.
- `pleand check <folder>` reads each `.pleand` file of the project in that folder, prints the fault of each file that has one, and ends with 0 when no file has a fault.
- The check covers the text alone: the words, the items, the expressions, the patterns and the types as they are written, and the file in which a `manage` block and an `environment` block may stand. When it finds no fault, its one line of result says that types and references were not checked.
- Each file gives one fault at most: the first of its text, or, when its text has none, the first item that stands in the wrong file.
- `docs/language.md` is brought to say what the specs of this unit settle beyond it: the escapes `\}` and `\n` and a `}` alone in a text, the carriage return, the case of the name of a module, of a target and of an environment, the forms of `use`, a `struct` without a field, the type of a function without a parameter, `else if`, a block wherever an expression stands, `!` and `-` before a call or a field, a spread at any place of a `manage` block, a comma after the last entry of each kind, the limit on the depth, and the lines of a printed fault.
- The workflow `check` also formats, lints and tests the Rust code.
- Not in this change: types, the check of recursion, references, the evaluation, the migrations, the formatter, and a second fault of one file.

## Capabilities

### New Capabilities

- `text-of-a-file`: what the text of a `.pleand` file may be, and the fault that a text outside it gives.
- `check-command`: which files `pleand check` reads, what it prints and how it ends.

### Modified Capabilities

None.

## Impact

- `Cargo.toml`, `Cargo.lock`, `crates/pleand-syntax/`, `crates/pleand/`, `.github/workflows/check.yml`, `package.json`, `docs/language.md` and `README.md`.
- The crates depend on the standard library alone.
- `cargo test` reads the files of `examples/shop`, so a change of the grammar that breaks an example fails a test.
