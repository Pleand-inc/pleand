# pleand

A language for the state of external services.

A person writes the state that a service is to have, such as the products of a shop. The tool compares that state with the one it wrote last, writes the difference as a migration file, and carries the file out as calls of the API of the service, with as few calls as give the same result.

Nothing is built yet. The language is settled as a document first:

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
```

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
