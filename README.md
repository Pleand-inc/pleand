# pleand

A language for the state of external services.

A person writes the state that a service is to have, such as the products of a shop. The tool compares that state with the one it wrote last, writes the difference as a migration file, and carries the file out as calls of the API of the service, with as few calls as give the same result.

Built so far: `pleand check <folder>` reads each `.pleand` file of a project and prints the first fault of the text of each. When the text has none, it prints each name that means nothing, that is given twice or that stands in a circle. When the names have none, it prints each value whose type does not fit its place and each `match` that misses a value, when the types have none, each recursion that may not end, when the recursion has none, each value that cannot be computed, such as a division by zero, when the values have none, each reference to a thing that the project does not manage and each environment that lacks a name, and when these have none, a migration that was changed after it was written, or that no migration holds the state. Without a fault it says how many things the project manages.

`pleand generate <folder>` compares the state with the one after the last migration and writes the difference as the next migration. It deletes nothing and renames nothing without an option that says so.

`pleand plan <folder> --after <migration>` prints what an environment would get whose last migration is that one. It folds the migrations after it: a price that was changed ten times is one change.

No command calls a service yet.

```sh
cargo run --package pleand -- check examples/shop
cargo run --package pleand -- generate examples/shop --name <name>
cargo run --package pleand -- plan examples/shop --after nothing
```

The language is settled as a document first:

- [The language](docs/language.md): what a person writes, what the tool writes, and what each command does.
- [Principles](docs/principles.md): the sentences that are kept whatever is built.
- [Scope](docs/scope.md): what is built first, what is out, and what is not decided.
- [Decisions](docs/decisions.md): the reasons.
- [`examples/shop`](examples/shop): the files of one project.

## Checks

```sh
pnpm install
pnpm run comments:check
pnpm run workflows:check
pnpm run specs:check
pnpm run format:check
pnpm run lock:check
pnpm run lint:check
pnpm run tests:check
```

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
