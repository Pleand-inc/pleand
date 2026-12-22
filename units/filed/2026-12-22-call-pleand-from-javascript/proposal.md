# Proposal

## Why

A person can keep the state of a shop in a program of their own: a page on which prices are set, or a server that holds the texts of a project beside its other data. Such a program has the texts in memory. It has no folder in which they stand, and it is often written in JavaScript.

`pleand` gives its answers to a person at a command line alone. `pleand check`, `pleand generate` and `pleand plan --after` read a folder and print lines. A program that wants to know what a changed price would do has to write a folder, start the command, read the lines back out of its output, and hope that their words stay. Where no folder can be written, such as in a browser, it cannot ask at all.

The parts below the commands take values and no folder already. What joins them stands only in the command: the order of the checks, the types of the providers, the rule on which block stands in which file, and how a migration is made from the answers of a person. A second caller would have to write all of it again, and the two would come to differ.

## What Changes

- A new crate, `pleand-project`, holds what only the command holds now. It takes the texts of a project with their paths and gives the faults, or the managed things; the files of the next migration; and the plan after a migration. It reads no folder, no variable of the process and no database.
- The commands go through that crate. They keep what they read, what they print and how they end.
- A new crate, `pleand-javascript`, is built for WebAssembly and gives the same to a JavaScript program as data: each fault with its file and its place, the things by their addresses with their fields, the texts of the files that `pleand generate` would write, and a plan with the kind, the address and the values before and after of each operation.
- One script builds the module, and the checks of the repository build it and call it from Node.
- `README.md`, `docs/scope.md`, `docs/decisions.md` and `docs/language.md` are brought to say this. The scope gets the sentence S-9, and no other sentence of it changes.
- Not in this change: the records. `pleand plan --env` stays a matter of the command, because the records are a database.
- Not in this change: calls of a service, and a release of the module or of a crate to a registry. S-8 of the scope stays as it is, and so nothing is promised about what stays the same between two versions.

## Capabilities

### New Capabilities

- `project-in-memory`: what a program gets that holds the texts of a project and has no folder for them.
- `module-for-javascript`: how a JavaScript program loads the module, what it hands in, and the shape of each answer.

### Modified Capabilities

None. The specs of the commands hold as they are, and their tests run unchanged.

## Impact

- `crates/pleand` loses the order of the checks, the types of the providers, the rule on the blocks and the making of a migration to `crates/pleand-project`. It keeps the reading and the writing of folders, the printing, and the records.
- `crates/pleand-javascript` uses `wasm-bindgen`, `js-sys`, `serde` and `serde_json`. All four are in `Cargo.lock` already.
- Building the module needs the target `wasm32-unknown-unknown` of Rust and `wasm-bindgen-cli` in the version that `Cargo.lock` has for `wasm-bindgen`. The script puts the second one into `target/`.
- The workflow `check` gets that target and the step that builds and calls the module.
- The script and the tests that call the module are the first files of TypeScript of the repository beside `commitlint.config.ts`. They get Oxlint, Oxfmt and a check of their types, with the settings of `code-checks`.
