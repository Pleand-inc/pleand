# Proposal

## Why

A person who keeps the products of a shop in `pleand` cannot write whether a product is on sale. `cafe24::Product` has no field for it, and no field of a provider takes `true` or `false`. To stop a sale, that person goes to the admin of the service, and the state files, the migrations and the records say nothing of it.

A person who sells the same products in Naver Commerce cannot write them there at all. The tool holds the provider `cafe24` alone, and `use naver::Product` is a fault. `docs/scope.md` names Naver Commerce as the second provider (S-4).

## What Changes

- A field of a provider can be a `Bool`. A person writes `true` or `false` in it. A migration, the snapshot and a plan write the same words, and the records hold the value as a boolean of JSON. It is compared, folded, kept and written back as a text or a number is.
- `cafe24::Product` gets the optional fields `display`, whether the shop shows the product, and `selling`, whether it sells it.
- The tool holds a second provider, `naver`. Its target is `naver::Store` with an `account` and an `app`. Its thing is `naver::Product` with a `code`, a `name` and a `price`, the optional fields `stock` and `selling`, and a `number` that the service assigns.
- A field that is left out stays not managed, as before: a product without `selling` is not a product that is off sale.
- One project can manage the products of both services, each in a block of its own. A file that uses both products writes `cafe24::Product` and `naver::Product`, because `use` brings one name in once.
- `docs/language.md` names both providers and says how a `Bool` stands in a thing, in a migration and in the records. `docs/decisions.md` gets the decisions of this unit that last.
- Not in this change: a request to a service. A provider gives types here, and no command calls a service.
- Not in this change: the other fields that a service asks for when a product is made, such as the category and the images of Naver Commerce, and the taking over of products that a service already holds. Both are open, and the design says with which options.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `names-of-a-project`: the tool holds two providers, and a file `naver.pleand` and a `.pleand` file in a folder `naver` at the top of a project are refused.
- `types-of-a-project`: the fields of `cafe24::Product` with `display` and `selling`, and the fields of `naver`.
- `references-of-a-project`: two things that differ in a `Bool` are not equal, and a fault writes a `Bool`.
- `environments-of-a-project`: a target is given with a `Bool`, and a product of `naver` in the block of a shop of `cafe24` is a fault.
- `files-of-migrations`: how a `Bool` is written and read back.
- `migrations-of-a-project`: a `Bool` that changes, starts to be managed and stops, and a block whose products become those of the other provider is a fault.
- `folding-of-migrations`: a `Bool` that is changed and changed back is no operation.
- `plan-command`: the plan of a project with the products of both services.
- `records-of-an-environment`: a `Bool` in a thing, in a target and among the kept values.
- `values-of-a-service`: a `Bool` that a person changed in the service is a difference.

## Impact

- The crates `pleand-types`, `pleand-state`, `pleand-syntax`, `pleand-migrations`, `pleand-engine` and `pleand` change. The code of `pleand-names`, `pleand-recursion` and `pleand-evaluation` does not: it takes providers of any name, and values that are a `Bool`.
- A project without the new fields gives the same migrations, snapshot and `sum` as before, byte for byte.
- A project with a file `naver.pleand`, or with a `.pleand` file in a folder `naver`, at its top passes `pleand check` today and is refused after this change. Its owner gives the file or the folder another name.
- A version of the tool from before this change refuses a migration or a snapshot that holds `true` or `false`, with the line of the word.
- The number of the form of the records stays 1.
- No new dependency.
