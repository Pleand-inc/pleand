# pleand

A language for the state of external services.

A person writes the state that a service is to have, such as the products of a shop. The tool compares that state with the one it wrote last, writes the difference as a migration file, and carries the file out as calls of the API of the service, with as few calls as give the same result.

Built so far: `pleand check <folder>` reads each `.pleand` file of a project and prints the first fault of the text of each. When the text has none, it prints each name that means nothing, that is given twice or that stands in a circle. When the names have none, it prints each value whose type does not fit its place and each `match` that misses a value, when the types have none, each recursion that may not end, when the recursion has none, each value that cannot be computed, such as a division by zero, when the values have none, each reference to a thing that the project does not manage and each environment that lacks a name, and when these have none, a migration that was changed after it was written, or that no migration holds the state. Without a fault it says how many things the project manages.

`pleand generate <folder>` compares the state with the one after the last migration and writes the difference as the next migration. It deletes nothing and renames nothing without an option that says so.

`pleand plan <folder> --after <migration>` prints what an environment would get whose last migration is that one. It folds the migrations after it: a price that was changed ten times is one change. `pleand plan <folder> --env <name>` prints the same from the records of an environment, a database of PostgreSQL whose address stands in the variable that `project.pleand` names.

The engine that carries migrations out, one call after the other, is there as a library with its records, and goes on after a run that was cut without making a thing twice.

A program that holds the texts of a project in memory gets the same answers as data: from Rust through the crate `pleand-project`, and from JavaScript through [a module of WebAssembly](#the-module-for-javascript).

No command calls a service yet.

```sh
cargo run --package pleand -- check examples/shop
cargo run --package pleand -- generate examples/shop --name <name>
cargo run --package pleand -- plan examples/shop --after nothing
cargo run --package pleand -- plan examples/shop --env develop
```

The language is settled as a document first:

- [The language](docs/language.md): what a person writes, what the tool writes, and what each command does.
- [Principles](docs/principles.md): the sentences that are kept whatever is built.
- [Scope](docs/scope.md): what is built first, what is out, and what is not decided.
- [Decisions](docs/decisions.md): the reasons.
- [`examples/shop`](examples/shop): the files of one project.

## The module for JavaScript

```sh
rustup target add wasm32-unknown-unknown
pnpm run javascript:build
```

The second command writes the module `pleand.js`, `pleand_bg.wasm` and their declarations of types into `target/javascript/`. The first time it also installs `wasm-bindgen-cli` into `target/`, which takes some minutes. The module is not in a registry of packages, and the shapes of its answers may change with each version.

This program prints what an environment would get whose last migration is `0001_first`:

```js
import { globSync, readFileSync } from "node:fs";

import { initSync, planAfter } from "./target/javascript/pleand.js";

initSync({ module: readFileSync("target/javascript/pleand_bg.wasm") });

const paths = globSync("{*.pleand,migrations/*}", { cwd: "examples/shop" });
const files = Object.fromEntries(
  paths.map((path) => [path, readFileSync(`examples/shop/${path}`, "utf8")]),
);

const plan = planAfter(files, "0001_first");
for (const { kind, address } of plan.operations ?? []) {
  console.log(kind, address);
}
```

- `things(files)` gives the managed things, `generate(files, answers)` the files of the next migration, and `planAfter(files, migration)` the plan. The `kind` of an answer says which one it is, and is `faults` when the project has a fault. The [spec](specs/module-for-javascript/spec.md) gives each shape.
- The module uses nothing that Node alone gives. In a browser, the program fetches the bytes of `pleand_bg.wasm` itself.
- A call blocks the program until it answers, and a project can ask for so much that this takes some 20 seconds. A program that takes the texts of others calls the module in a worker, which it can end.

## Checks

```sh
pnpm install
pnpm run comments:check
pnpm run workflows:check
pnpm run specs:check
pnpm run format:check
pnpm run lock:check
pnpm run lint:check
pnpm run types:check
pnpm run tests:check
pnpm run javascript:check
pnpm run javascript:scripts:check
```

`pnpm run check` runs them all in this order. The last two need the target `wasm32-unknown-unknown` of Rust. The last one tries the scripts that build and check the module, in a copy of the repository, and takes several minutes.

`pnpm run specs:check` downloads the release of `spec-units` that `released-tools.json` names into the cache folder of the user.

The tests of `pnpm run tests:check` need a PostgreSQL 18, Java 21 and the packages of `pnpm install`.

- They start the PostgreSQL by themselves with Docker, as the container `pleand-tests`, and leave it for the next run. `docker rm --force pleand-tests` takes it away.
- Without Docker, `PLEAND_TEST_DATABASE` gives the address of a role that may make databases and roles on a server that asks for a password. Each test makes a database of its own and takes it away.
- Java runs the model of `models/`. Quint loads what it needs for that, about 200 MB, at its first run.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
