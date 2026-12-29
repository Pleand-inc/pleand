# module-for-javascript

## Purpose

How a program in JavaScript calls `pleand` with the texts of a project that it holds in memory: how it loads the module, what it hands in, and the shape of each answer. What the answers hold is in the spec `project-in-memory`.

## Requirements

### Requirement: The module gives three functions to a program that loaded it

The module is an ES module, `pleand.js`, with the file `pleand_bg.wasm` beside it. The program gives the bytes of the second one to `initSync({ module })` once, and the module reads no file for that. The module uses nothing that Node alone gives. Then the program calls:

- `things(files)`, for the managed things,
- `generate(files, answers)`, for the files of the next migration,
- `planAfter(files, migration)`, for the plan after a migration.

Each function gives its answer when it returns, as an object whose `kind` says which answer it is. An answer holds only objects, arrays, texts, numbers, `true`, `false` and `null`, so it stays the same when it is written as JSON and read again.

#### Scenario: A program that runs in Node

- **WHEN** a program in Node imports the module, reads the bytes and gives them to `initSync`, and calls the three functions with the texts of `examples/shop`, `{}` as the answers and `0001_first` as the migration
- **THEN** the kinds of the answers are `things`, `nothing` and `plan`, and each answer is equal to what `JSON.parse(JSON.stringify(answer))` gives

#### Scenario: A call before the bytes were given

- **WHEN** a program calls `things` before `initSync`
- **THEN** the call throws

#### Scenario: A context without what Node gives

- **WHEN** a program runs in a context of Node that has `TextDecoder` and `TextEncoder` and no other object that Node adds to the language, and in which each import but the one of the module fails, imports `pleand.js` from a folder without `pleand_bg.wasm`, gives the bytes to `initSync`, and calls the three functions as in "A program that runs in Node"
- **THEN** the kinds of the answers are `things`, `nothing` and `plan`

### Requirement: A project is an object with each text at its path

`files` is a plain object. Each key is a path as `project-in-memory` says, such as `main.pleand` and `migrations/sum`, and its value is the text of that file. The order of the keys means nothing. The `files` of an answer of `generate` have the same form.

#### Scenario: The files of the next migration put beside the others

- **WHEN** a program changes the price of `shirt` in the texts of `examples/shop`, calls `generate` with the name `price`, and then calls `planAfter({ ...files, ...migration.files }, "0002_tees")`
- **THEN** the plan holds the migration `0003_price` and the one change of that price

#### Scenario: The same files in two orders

- **WHEN** each of the three functions is called with the texts of `examples/shop`, and again with the same keys in the opposite order
- **THEN** both answers of each function are equal

#### Scenario: A text with letters of Korean, a character outside the first 65,536 and the ends of line of Windows

- **WHEN** the `name` of a product is `셔츠 👕`, and each line of `main.pleand` ends with a carriage return and an end of line
- **THEN** the thing has the `name` `셔츠 👕`

### Requirement: Faults are a list with the file, the place and the message of each

When the project has a fault, each of the three functions gives `{ kind: "faults", faults }`. A fault is `{ file, place, message }`. `place` is `{ line, column }`, or `null` for a fault of a whole file. Both count from 1, and the column counts characters, as the output of the command does, and not the units of a text of JavaScript.

#### Scenario: A fault with a place and one without

- **WHEN** `things` is called with a `main.pleand` that holds `let a = missing`, and with the texts of `examples/shop` without its `sum`
- **THEN** the first gives one fault with the file `main.pleand` and the place `{ line: 1, column: 9 }`, the second one with the file `migrations/sum` and the place `null`, and each `message` is what `pleand generate` prints after `error: `

#### Scenario: A character that is two units of JavaScript before the fault

- **WHEN** a line of `main.pleand` is `let a = ("👕", missing)`
- **THEN** the column of the fault is 15

#### Scenario: The same fault from each function

- **WHEN** the three functions are called with that `main.pleand`
- **THEN** the three answers are equal

### Requirement: The things are an object with each thing at its address

Without a fault `things` gives `{ kind: "things", things }`. Each key of `things` is an address such as `shop.shirt`, and its value is `{ provider, type, fields }`. Each key of `fields` is the name of a written field, and its value is a value as the next requirement says. The order of the keys means nothing.

#### Scenario: The example project

- **WHEN** `things` is called with the texts of `examples/shop`
- **THEN** the answer has five things, and the one at `shop.shirt` is `{ provider: "cafe24", type: "Product", fields: { code: { kind: "text", value: "SHIRT" }, name: { kind: "text", value: "기본 셔츠" }, price: { kind: "int", value: "13000" }, category: { kind: "reference", value: "shop.tops" } } }`

#### Scenario: A project without a thing

- **WHEN** `things` is called with a `project.pleand` without a fault and nothing else
- **THEN** the answer is `{ kind: "things", things: {} }`

### Requirement: A value is an object with its kind and its value

Every value of a field, in a thing and in an operation, is `{ kind, value }`. A `Text` has the kind `text` and its text. An `Int` has the kind `int` and its digits as a text, after `-` when it is less than 0, because a number of JavaScript does not hold each number of 64 bits. A `Secret` has the kind `secret` and the name that `secret` was given. A reference has the kind `reference` and the address of its thing. A `Bool` has the kind `bool` and `true` or `false` as its value.

#### Scenario: A value of each kind

- **WHEN** a migration that was written by hand, with a `sum` that fits, makes a thing with a text that holds `"`, `{` and an end of line, the numbers `9223372036854775807` and `-4`, `secret("KEY")` and a reference to `shop.tops`, the next one deletes it, and `planAfter` is called with the first one
- **THEN** the `fields` of the deletion hold `{ kind: "text", value }` with that text, `{ kind: "int", value: "9223372036854775807" }`, `{ kind: "int", value: "-4" }`, `{ kind: "secret", value: "KEY" }` and `{ kind: "reference", value: "shop.tops" }`

#### Scenario: The values of a thing, of a making and of a change

- **WHEN** `things`, `planAfter` with `null` and `planAfter` with `0001_first` are called with the texts of `examples/shop`
- **THEN** `shop.shirt` has the `name` `{ kind: "text", value: "기본 셔츠" }`, the `price` `{ kind: "int", value: "13000" }` and the `category` `{ kind: "reference", value: "shop.tops" }` in the first answer and in its making in the second, and both sides of the change of its `price` in the third are of the kind `int`

#### Scenario: A field that holds `false`

- **WHEN** `things` is called with the texts of `examples/shop` in which `shirt` has `display: true` and `selling: false` too
- **THEN** the `display` of `shop.shirt` is `{ kind: "bool", value: true }`, and its `selling` is `{ kind: "bool", value: false }`

### Requirement: `generate` takes the answers of a person and gives the files or what is missing

`answers` is an object with four keys, each of which may be left out: `name`, the name of the migration; `renames`, a list of `{ from, to }` with two addresses; `noOtherRename`, which is `true` when no other thing has a new address; and `agreesToDeletions`, which is `true` when each deletion is agreed to. They mean what `--name`, `--rename`, `--no-rename` and `--delete` mean. A key whose value is `undefined` is a key that is left out, and `false` in `noOtherRename` or `agreesToDeletions` means what the key left out means. Without a fault the answer is one of these:

- `{ kind: "migration", name, files }`, with the name of the migration with its number, and each of its three files at its path,
- `{ kind: "nothing" }`, when nothing differs,
- `{ kind: "questions", needsAName, renames, deletions }`, when an answer is missing: `renames` lists each pair that may be a rename as `{ from, to }`, and `deletions` each address that would be deleted,
- `{ kind: "refused", renames }`, when a rename cannot be one, with `{ from, to, message }` for each.

When more than one of these holds, the answer is the first of `refused`, `nothing` and `questions` that does, in the order of `pleand generate`.

#### Scenario: A migration

- **WHEN** `generate` is called with the texts of `examples/shop` as they were before its second migration, with the state of now, and with `{ name: "tees" }`
- **THEN** the answer has the name `0002_tees`, and its `files` have the keys `migrations/0002_tees.migration`, `migrations/snapshot` and `migrations/sum` and the texts of these files in `examples/shop`

#### Scenario: Nothing differs

- **WHEN** `generate` is called with the texts of `examples/shop` and `{ name: "again" }`
- **THEN** the answer is `{ kind: "nothing" }`

#### Scenario: Answers that are missing, and the ones that settle them

- **WHEN** `shop.tops` is gone, the equal `shop.top_wear` is new and `shop.shirt` is gone, and `generate` is called with `{}`, with `{ name: "wear", noOtherRename: true }`, and with `{ name: "wear", renames: [{ from: "shop.tops", to: "shop.top_wear" }], agreesToDeletions: true }`
- **THEN** the first answer is `{ kind: "questions", needsAName: true, renames: [{ from: "shop.tops", to: "shop.top_wear" }], deletions: ["shop.shirt"] }`, the second is of the kind `questions` with `needsAName: false`, no pair, and both `shop.tops` and `shop.shirt` among its `deletions`, and the third is of the kind `migration`

#### Scenario: A rename that cannot be one

- **WHEN** `generate` is called with the texts of `examples/shop`, a rename from `shop.shirt`, which stays, to `shop.top_wear`, and one from `shop.cap`, which no migration made, to `shop.hat`
- **THEN** the answer is of the kind `refused`, with both pairs, a `message` that says that the project still manages `shop.shirt`, and one that says that no migration made `shop.cap`

#### Scenario: Two pairs that may be a rename

- **WHEN** `shop.tops` and `shop.shirt` are gone, the equal `shop.top_wear` and `shop.basic_shirt` are new, and `generate` is called with `{ name: "wear" }`
- **THEN** the answer is of the kind `questions`, with `needsAName: false`, both `{ from: "shop.tops", to: "shop.top_wear" }` and `{ from: "shop.shirt", to: "shop.basic_shirt" }` among its `renames`, and `deletions: []`

#### Scenario: A rename that cannot be one, beside answers that are missing

- **WHEN** `shop.tops` is gone, the equal `shop.top_wear` is new, and `generate` is called with `{ renames: [{ from: "shop.shirt", to: "shop.top_wear" }] }`, where `shop.shirt` stays
- **THEN** the answer is of the kind `refused`, with that one pair

#### Scenario: Boxes that are not ticked, and a name that is not written

- **WHEN** `shop.tops` is gone, the equal `shop.top_wear` is new and `shop.shirt` is gone, and `generate` is called with `{ name: undefined, renames: undefined, noOtherRename: false, agreesToDeletions: false }`
- **THEN** the answer is equal to the one that `{}` gives

### Requirement: `planAfter` takes the name of a migration or `null` and gives the plan

`migration` is the name of the last migration that an environment has, or `null` for an environment that has none. Without a fault the answer is `{ kind: "plan", migrations, operationsOneByOne, operations }`, or `{ kind: "unknownMigration", last }` when the texts hold no such migration, where `last` is the name of the last one or `null`. `migrations` lists the names, `operationsOneByOne` is the count of their operations before folding, and `operations` lists what is left in its order. An operation has `kind`, `address`, `type` and `sent`, and by its kind:

- `create` and `delete` have `fields`, with a value at the name of each field,
- `update` has `changes`, with `{ before, after }` at the name of each field that differs, where each side is a value, or `null` when the field is not managed on it,
- `rename` has `from`, the address before.

#### Scenario: The makings and the change of the example project

- **WHEN** `planAfter` is called with the texts of `examples/shop` and `0001_first`
- **THEN** the answer has `migrations: ["0002_tees"]`, `operationsOneByOne: 4` and four operations, the first of which is a `create` of the `Product` `shop.tee_S` with its four fields, and the last one is `{ kind: "update", address: "shop.shirt", type: "Product", sent: true, changes: { price: { before: { kind: "int", value: "12000" }, after: { kind: "int", value: "13000" } } } }`

#### Scenario: A rename, a field that is no longer managed and a deletion

- **WHEN** the migration after the named one renames the category `shop.a` to `shop.b`, stops managing the `stock` `40` of a product, begins to manage the `stock` of another one with `7`, and deletes the category `shop.f` with the `name` `F`
- **THEN** the operations are `{ kind: "rename", address: "shop.b", type: "Category", sent: false, from: "shop.a" }`, an `update` with `sent: false` whose `stock` is `{ before: { kind: "int", value: "40" }, after: null }`, an `update` with `sent: true` whose `stock` is `{ before: null, after: { kind: "int", value: "7" } }`, and `{ kind: "delete", address: "shop.f", type: "Category", sent: true, fields: { name: { kind: "text", value: "F" } } }`

#### Scenario: No migration before, none after and one that is not there

- **WHEN** `planAfter` is called with the texts of `examples/shop` and `null`, `0002_tees` and `nothing`, and with a `project.pleand` alone and `0001_first`
- **THEN** the first plan holds both migrations, `operationsOneByOne: 6` and five operations, the second is `{ kind: "plan", migrations: [], operationsOneByOne: 0, operations: [] }`, the third answer is `{ kind: "unknownMigration", last: "0002_tees" }`, and the fourth is `{ kind: "unknownMigration", last: null }`

### Requirement: An argument of another form throws, and nothing of it is dropped

A function throws an `Error` whose message says what is wrong when an argument is not of the form that this spec gives, before it looks at the project. `files` that is no plain object, such as a `Map`, a list or an instance of a class, is of another form. The next call answers as if that one had not been made.

#### Scenario: Files of another form

- **WHEN** `things` is called without an argument, with `null`, with a list, with a text, with a `Map` and with an instance of a class that each hold the texts of `examples/shop` at their paths, with a number or `undefined` at the path `main.pleand`, and with one half of a character of two units in the text there or in a path
- **THEN** each call throws an `Error` whose message says what is wrong, and a call with the texts of `examples/shop` after it gives its things

#### Scenario: Answers of another form

- **WHEN** `generate` is called with the texts of `examples/shop` and no answers, with `{ delete: true }`, `{ agreesToDeletions: "yes" }`, `{ name: "Tees" }`, `{ name: null }`, `{ noOtherRename: 1 }`, `{ renames: {} }`, `{ renames: [{ from: "shop.a" }] }`, `{ renames: [{ from: "shop.a", to: "shop.b", type: "Product" }] }` or `{ renames: [{ from: "shop", to: "shop.b" }] }`
- **THEN** each call throws an `Error` whose message says what is wrong, and the ones for a key, a name or an address name it

#### Scenario: A migration of another form

- **WHEN** `planAfter` is called with the texts of `examples/shop` and no migration, or with the number `1`
- **THEN** each call throws an `Error` whose message says what is wrong

#### Scenario: An argument of another form beside a project with a fault

- **WHEN** `main.pleand` holds `let a = missing`, and `generate` is called with `{ name: "Tees" }` and `planAfter` with the number `1`
- **THEN** both calls throw an `Error`, and neither gives the fault

### Requirement: No text of a project ends the module

However deep, long or costly a project is, a call gives its things or its faults, and the next call answers.

#### Scenario: The projects that are hard for the command

- **WHEN** `things`, `generate` with `{}` and `planAfter` with `null` are called with each project of these scenarios of the spec `check-command`: "A row and a nesting of 200,000 parts", "A file that is long and not deep", "A type that doubles with each line", "10,000 items that each name the next", "10,000 types that each hold the next", "A project that asks for too much" and "A value of 1,000,000 levels, and a recursion of 1,000,000 calls"
- **THEN** each call gives the one fault that the scenario names, or the kinds `things`, `nothing` and `plan` where the command prints its line of result, and the call after it with the texts of `examples/shop` gives its things

#### Scenario: A text at the deepest level

- **WHEN** `main.pleand` holds a value between 256 pairs of parentheses, and one between 257
- **THEN** the first gives the kind `things`, and the second one fault that says that the text is nested too deep

#### Scenario: Migrations that are long, and one that is deep

- **WHEN** `generate` is called with `{ name: "next" }` and a project whose snapshot holds 100,000 products that each have another `price` in `main.pleand`; and `planAfter` with `null` and a project of 10,000 migrations, of which the first makes a product and each other one changes its `price`, and a project whose one migration fits `sum` and holds 200,000 `(` before the value of a field
- **THEN** the first call gives the kind `migration`, the second a plan with one operation, and the third one fault of that migration, and the call after each with the texts of `examples/shop` gives its things

### Requirement: One script builds the module, and the checks call it from Node

`pnpm run javascript:build` writes `pleand.js`, `pleand_bg.wasm` and their declarations of types into `target/javascript/`, and needs the target `wasm32-unknown-unknown` of Rust. It runs `wasm-bindgen-cli` in the version that `Cargo.lock` has for `wasm-bindgen`, and when `target/` does not hold that version, it installs it there and nowhere else. `pnpm run javascript:check` builds it so, runs the tests of the other requirements of this spec in Node against what was built, and ends with another status than 0 when one fails. The tests of this requirement start the two scripts, and are not among the tests that `javascript:check` runs.

#### Scenario: A checkout without a folder `target`

- **WHEN** `pnpm run javascript:build` runs in a checkout without the folder `target`
- **THEN** it ends with 0, the folder `target/javascript` holds `pleand.js`, `pleand_bg.wasm`, `pleand.d.ts` and `pleand_bg.wasm.d.ts`, and git shows no change

#### Scenario: A build that fails after one that did not

- **WHEN** the folder `target/javascript` holds a module, and `pnpm run javascript:build` runs while a crate that the module needs does not compile
- **THEN** it ends with another status than 0, and the folder holds no module

#### Scenario: A Rust without the target

- **WHEN** `pnpm run javascript:build` runs with a Rust that lacks the target `wasm32-unknown-unknown`
- **THEN** it ends with another status than 0, and the folder `target/javascript` holds no module

#### Scenario: Another version of `wasm-bindgen-cli` in `target`

- **WHEN** `target/` holds `wasm-bindgen-cli` in another version than `Cargo.lock` has for `wasm-bindgen`, and `pnpm run javascript:build` runs
- **THEN** it ends with 0, and the `wasm-bindgen-cli` that it ran is in `target/` and has the version of `Cargo.lock`

#### Scenario: Another version of `wasm-bindgen-cli` in the Cargo folder of the person

- **WHEN** the Cargo folder of the person holds `wasm-bindgen-cli` in another version than `Cargo.lock` has, `target/` holds none, and `pnpm run javascript:build` runs
- **THEN** it ends with 0, the programs of that Cargo folder are as they were, and `target/` holds `wasm-bindgen-cli` in the version of `Cargo.lock`

#### Scenario: A change that a test of this spec refuses

- **WHEN** the folder `target/javascript` holds a module that passes the tests of this spec, a crate that the module needs is changed so that one of them fails, and `pnpm run javascript:check` runs, and runs again after the change was taken back
- **THEN** the first run ends with another status than 0, and the second with 0
