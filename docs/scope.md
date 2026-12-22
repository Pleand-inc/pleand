# Scope

A change of a sentence here changes what `pleand` does next, and not what it is. What does not change is in the [principles](principles.md), the grammar and the commands are in the [language](language.md), and the reasons are in the [decisions](decisions.md).

This is the state on 2026-12-22.

## What is built first

- S-1 The language is settled as a document, [language](language.md), before any code. Each part that is built gets its spec under `specs/`, and the document follows the spec from then on.
- S-2 The first parts are the state files, the engine and one provider. Functions and the types that a person declares come after them, and the grammar holds them from the start.
- S-3 The tool is written in Rust. Its rules are modelled in Quint, and the parts that the release of cargo-anneal at hand can read are proved with it.

## Services

- S-4 The first provider is of cafe24, and the second is of Naver Commerce. Both write the products of a shop first.
- S-5 Providers are compiled into the tool. A provider that another person writes comes in through this repository.
- S-6 Out for now: a provider as a separate program, as a WebAssembly module or as data.

## Callers

- S-9 A program that holds the texts of a project calls the tool without a folder: from Rust through the crate `pleand-project`, and from JavaScript through a module of WebAssembly. It gets the faults, the things, the files of the next migration and the plan after a migration. It gets no records and no call of a service.

## Publishing

- S-7 The repository is public from its first commit. It names no shop, no customer, no account and no service that is not public.
- S-8 Out for now: a release to a registry of packages, and a promise of what stays the same between versions.

## Not decided

- The store in which writes of the provider of Naver Commerce are tried. Naver gives no test environment.
- A reference from a thing of one target to a thing of another. Until it is decided, such a reference is a fault.
- Types and functions that take a type as a parameter, written by a person. The built-in functions over lists have them.
- A command that reads the things that a service already holds into a state file.
- What the making of a product holds beyond the fields of its type. A service asks for more than those fields when a product is made, such as a category, images and a description.
- The form of a provider of a service that is not a shop.
- Support in editors: highlighting and a language server.

## Decided while building

- The fields and the types of the things of each provider, and the field by which a provider finds a thing that it made.
- The width at which the formatter breaks a line.
