# Design

## Context

- A provider is a table in `crates/pleand/src/providers.rs`: its types, and for each field a name, a type and whether it is required, optional or assigned. The type of a field is one of `Text`, `Int`, `Secret` and a thing of the provider (`crates/pleand-types/src/provider.rs`).
- The language has the type `Bool`, and the evaluation gives such a value. `crates/pleand-state/src/held.rs` refuses it in a field of a thing, and the reader of migrations takes `true` for a keyword that is no value: a snapshot with `stock: true` gave the fault "`true` is a keyword and no name" when it was tried.
- Two blocks with one thing each fold as the plan of two services needs it. That was tried with `cafe24::Product` in both blocks and `stock` in the place of `selling`.
- The spec `names-of-a-project` already says that a name is given once in a file, and the specs `environments-of-a-project` and `migrations-of-a-project` already speak of a second provider. Their tests give one of their own.
- Read before it: the domains of Home on cafe24 and on Naver Commerce, which hold what the pages of both services said between 2026-12-14 and 2026-12-18. The pages that a field rests on are linked below. They were not read again for this unit, and no request was sent to a service.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- A person writes whether a product is on sale, in one word for both services, and the difference comes into a migration.
- A person writes the products of a store of Naver Commerce beside those of a shop of cafe24, in one project.
- A `Bool` goes through each place that a text or a number goes through, and stays a `Bool` there.

**Non-Goals:**

- The requests of a provider, and how it brings a value of a service into the form of the language.
- The sale state of a variant of a product, and a period of sale.
- A status that is more than on sale or not, such as a product that waits for an inspection.

## Decisions

### Whether a product is on sale is a `Bool`

- Reason: the service holds two values, and a text lets any word through: `selling: "stop"` would pass each check and be refused at the call.
- Rejected: a fixed set of values that a provider gives. It is a larger change of the language for the same two values.
- cafe24 takes `display` and `selling` as `T` or `F` ([making of a product](https://apidocs.cafe24.com/docs/admin/post-products)). `T` is `true` and `F` is `false`, and the provider turns one into the other when it gets its requests. A person writes no `"T"`.
- Cost: a status with a third value has no place in this field.

### A `Bool` is written `true` or `false` in each file

- Reason: the spec `files-of-migrations` writes a value as a file of the state writes it, and a reader of a migration then learns one form.
- Both words are keywords of the language, so no address and no other value begins with one, and the reader needs no look ahead.
- Another word, such as `True` or `yes`, is refused in a migration as it is in the snapshot, because the two files have one reader of values.
- A fault of the reader that lists the values that it expects names the two words too.

### The records hold a boolean of JSON, and their form stays 1

- Reason: the columns that hold fields and kept values are `jsonb`, so no table changes, and a query of a person compares with `true`. No command writes records yet, so no database holds records in the form before.
- Rejected: the texts `"true"` and `"false"`. A name of a product can be the text `true`, and the row would not say which of the two it is.
- What was there is written with the request and read back after a run that was cut. The fields of a target are read back too. Each of the two readings has to take a boolean, which a scenario of `records-of-an-environment` shows for each.
- What a service assigns to a thing stays a number or a text. No provider has an assigned field that is a `Bool`.

### A field that is left out is not `false`

- Reason: the language says that an optional field that is left out is not managed, whatever its type, and that the service keeps what it has. A product that was written before this unit has no `selling`, and nothing about its sale changes.
- To stop writing `selling: false` gives `selling: false => unmanaged`, which is not sent. It does not put the product on sale.

### `cafe24::Product` gets `display` and `selling`, both optional

- Reason: cafe24 holds the two apart, so a product can be shown and not sold. As optional fields they refuse no project that was written before.
- They stand after `stock` in the type. The fields of a line of a migration stand in the order of the type, so the lines of a project without them stay as they are.
- `selling` and `display` are those of the product. A variant has its own two in cafe24, and the type has no variants.

### The fields of `naver` have the names of `cafe24` where they mean the same

One thing has one name, so a person writes a field that both services have in the same way for both.

| Field | What it is in Naver Commerce | The page it rests on |
| --- | --- | --- |
| `Store.account` | `account_id`, the `accountUid` of the seller, with which the token of one store is asked for | [Token](https://apicenter.commerce.naver.com/docs/commerce-api/current/exchange-sellers-auth), [780](https://github.com/commerce-api-naver/commerce-api/discussions/780) |
| `Store.app` | the credentials of the application, as a secret | [Token](https://apicenter.commerce.naver.com/docs/commerce-api/current/exchange-sellers-auth) |
| `Product.code` | `sellerManagementCode`, the code of the seller's own | [3977](https://github.com/commerce-api-naver/commerce-api/discussions/3977) |
| `Product.name` | `name` of the origin product | [Making](https://apicenter.commerce.naver.com/docs/commerce-api/current/create-product-product) |
| `Product.price` | `salePrice` | [Making](https://apicenter.commerce.naver.com/docs/commerce-api/current/create-product-product) |
| `Product.stock` | `stockQuantity` | [Making](https://apicenter.commerce.naver.com/docs/commerce-api/current/create-product-product) |
| `Product.selling` | `statusType`: `SALE` for `true` and `SUSPENSION` for `false` | [Multi change](https://apicenter.commerce.naver.com/docs/commerce-api/current/update-multi-products-product) |
| `Product.number` | `originProductNo` | [11](https://github.com/commerce-api-naver/commerce-api/discussions/11) |

- The target is a `Store` and not a `Shop`, because the pages of Naver call it a store.
- `account` is required. The records refuse another account under the name of a target, and they can tell one only by a field that names it. A secret does not: its name may change.
- `app` is one secret, as in `cafe24::Shop`. Naver asks for an id and a secret of the application. What the variable holds for the two is left to the unit that asks for a token, which reads it first.
- `price` is an `Int`, as in `cafe24::Product`. The [bulk change](https://apicenter.commerce.naver.com/docs/commerce-api/current/bulk-update-origin-product-product) of Naver counts a sale price in won, which is paid in whole numbers. The type that the form of the making gives for `salePrice` was not looked up.
- A code has 20 characters at most in Naver Commerce, and several products may have one code. The check looks at neither, as it looks at no limit of cafe24. The unit that finds a product by its code meets both.

### `number` is the number of the origin product

- Reason: the name, the price, the stock and the sale belong to the origin product, and the change of several products takes its number.
- Rejected: the number of the channel product, which the seller centre shows. A product has one for each channel, and a channel product adds what this type does not have.
- Cost: a person who looks for the number of the records in the seller centre does not find it there.

### `selling` says what the seller wants, and not whether the stock is gone

- Naver Commerce has a third status, `OUTOFSTOCK`, which a stock of 0 gives whatever is sent, unless the status is `SUSPENSION` ([status](https://apicenter.commerce.naver.com/docs/commerce-api/current/read-channel-product-product)). A product that is sold out is one whose seller did not stop the sale, so it goes with `selling: true`.
- Reason: otherwise each product that is sold out would be a difference that nobody made, and a run with `Fail` would end on it.
- The unit of the requests of `naver` brings the statuses into this form. What it does with the ones that a seller cannot set is not decided here.

### The stock stays optional in both providers

- Reason: each order changes the stock outside the tool. A `stock` that is managed is a difference after each sale and ends a run with `Fail`, as the spec `values-of-a-service` says. A person who leaves it out keeps the rest of the product managed.
- Rejected: no `stock` in `naver::Product`. A person whose stock changes by hand alone has a use for it, and `cafe24::Product` has it.

### `naver::Product` has no `category` and no `display`

- `category` holds a thing of the same provider, and the [categories](https://apicenter.commerce.naver.com/docs/commerce-api/current/get-category-list-product) of Naver are made by Naver: three operations read them, and none writes. A person cannot manage one, and a reference needs an entry of the block.
- The display status of Naver belongs to the channel product, and every field of this type to the origin product.
- Neither is ruled out. Another optional field refuses no project.

### The tests of the fields of a provider run the command

- The tests of `pleand-types` give a table of `cafe24` of their own, so a field that `crates/pleand/src/providers.rs` lacks passes them. The scenarios of the two requirements on fields, and those on which names a provider gives, run `pleand check` on a project.
- Reason: the table that a person meets is the one of the command.
- Rejected: a crate that holds the tables, for the tests of the other crates to read. The crates of the language would then name a service in their dependencies (D-1).
- The other scenarios keep the tables of their tests.

### A `Bool` gets a case of its own in each type that holds a value of a field

- No function gets another duty, and no crate another dependency. A trial in a copy of the repository changed 22 source files.
- The matches over these types name each case, by a reading of the code, so the compiler names the places that lack the new one. It does not name three: `Held::of` in `crates/pleand-state/src/held.rs`, which lists a `Bool` among the values that no thing takes, `written_value` in `crates/pleand-syntax/src/parser/snapshot.rs`, which asks for one kind of word after the other, and the words of the fault in `crates/pleand-syntax/src/fault.rs`.
- Rejected: to hold a `Bool` as the text `true` or the number `1` after the evaluation. A file, a row and a comparison with the service could then not tell the two apart.

### No model and no proof for this unit

- The model of `models/carrying-out.qnt` holds a value as a number, and asks whether two are equal and whether a thing is there. A `Bool` adds no order of calls and no way in which a run can be cut.

## Risks / Trade-offs

- [A product cannot be made in either service from the fields of its type alone] → [Naver Commerce](https://apicenter.commerce.naver.com/docs/commerce-api/current/create-product-product) also asks for a category, images, a description, a notice and more, and [cafe24](https://apidocs.cafe24.com/docs/admin/post-products) for a supply price. No command makes a product yet, so nothing fails today. The section on what is open holds the options.
- [Naver takes `SALE` alone when a product is made] → A making with `selling: false` needs a second request there, and the spec `carrying-out-of-migrations` sends one for each operation. The unit of the requests of `naver` settles it. Its case is written down here, because this unit lets a person write it.
- [A sale that the service itself stops] → With `Fail` it ends the run, and with `Revert` the tool tries to open the sale again. A person who does not want either leaves `selling` out.
- [A project that has a file `naver.pleand`, or a `.pleand` file in a folder `naver`, at its top] → It is refused with a fault that names the file. A folder `naver` without such a file holds no module and gives no fault. `docs/language.md` has said that `naver` comes later.
- [The words `display` and `selling` in one product] → A product with `display: true` and `selling: false` is shown and cannot be bought. The tool does not warn, because cafe24 allows it.

## Open

Neither question is needed for this unit, and each has to be answered before a command sends the making of a product.

- What a product needs when it is made, beyond the fields of its type. The options: required fields that each project then has to add; optional fields, with a making refused before the first call when one is missing; or no making at all by a provider that lacks them, so that it takes only products that the service already holds.
- How a product that a service already holds comes under the tool. `docs/scope.md` holds this as not decided. Without an answer, the first migration of such a project makes each product again.

## Scenario review

One run searched the 15 requirements with 57 scenarios that the ten delta specs then held, from a reading. It returned 79 clauses, 8 clauses that no scenario shows or that the scenarios show in part, and 14 behaviors.

Ended: 2026-12-22T08:14:33Z

Cut:

- none. The deltas `types-of-a-project` and `names-of-a-project` were read whole, and of the other eight the text of each requirement and the names of its scenarios. That these eight keep the scenarios of the main specs was read from the names and not compared line by line.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| A path without a `use`, a file at the top and a file of `naver` that find no module (`names-of-a-project`) | | "A name of a file in a folder that bears the name of a provider", which names a path and `naver` too, and "A name of a file at the top that bears the name of a provider" |
| `Store` is a target and `Product` a thing (`types-of-a-project`) | | "A store as a target and a product as a thing" |
| `Shop` is a target, and `Category` and `Product` are things (`types-of-a-project`) | | "A shop as a target, and a category and a product as things" |
| "A file holds no value of a secret" (`files-of-migrations`) | | "A value of each kind", in which the variable of the secret has a value |
| "without a sign between them" (`plan-command`) | | "Two steps, in the folder where it runs", in which the making stands on the line right after the deletion |
| "the records hold the new one from the next step that uses the target" (`records-of-an-environment`) | | "A secret with another name, and a run without a step of its target" |
| The row of a deleted thing "counts as written by the tool when each managed field has that value" (`records-of-an-environment`) | | "Two deleted products, of which a person changed one" |
| What is not compared, with `Revert` (`values-of-a-service`) | | "What is not compared, with `Revert`" |
| A block of a `cafe24::Shop` holds a `naver::Product` without a fault | "The fault stands at the value of the target, and names the block and both providers" (`environments-of-a-project`), a requirement that the delta did not hold before | "A product of `naver` in the block of a shop of `cafe24`" |
| A product that leaves `selling` or `display` out is taken as `false` | "The line of a making and a line of the snapshot hold no field that the state leaves out" (`files-of-migrations`) | "A product that writes neither `display` nor `selling`" |
| The making of such a product writes `false` | The same sentence | The same scenario |
| The line of a making ends with `display: unmanaged, selling: unmanaged` | The same sentence | The same scenario |
| Two products that differ in `display` alone are equal | "Two things are equal when they have one type, write the same fields, and hold equal values in them" (`references-of-a-project`, a requirement that this unit does not change) | "Entries that differ", which names `display` too |
| A migration with `selling: True` is read as `true` | "Another word than `true` and `false` is no `Bool`, and reading it is a fault, in a migration as in the snapshot" (`files-of-migrations`) | "A word that is neither `true` nor `false`", which names a migration too |
| The products of a block become those of `naver` at the same addresses, and `generate` writes changes | "A block whose things are of another provider than its things in the snapshot gives one fault" (`migrations-of-a-project`), a requirement that the delta did not hold before | "Products of another provider at the addresses of the snapshot", beside "Things of another provider in a block" of the main spec |
| A change of `display` alone, or of `selling` from `false` to `true`, gives no operation | "a thing whose address stays is changed in the fields that differ" (`migrations-of-a-project`, a requirement that this unit does not change) | "A sale state that is changed, one that starts to be managed and one that stops", which names both |
| The row of a product that was made without `display` and `selling` holds both with `null` | "A field that is not managed, or no longer, is left out" (`records-of-an-environment`) | "A product in a category", whose row holds neither |

Asked:

No behavior was asked of a team member. Each one that nothing written forbade was decided as the design says, or is not settled by this unit.

- A folder `naver` at the top without a `.pleand` file gives no fault. This is wanted, because such a folder holds no module ("Risks / Trade-offs"), and the proposal speaks of the files.
- A migration that holds `selling: True` is refused, as the snapshot is ("A `Bool` is written `true` or `false` in each file").
- A `naver::Product` that is sold out is a difference of `selling` at each run with `Fail`: not settled by this unit, in which no command reads a service. `selling: true` covers a product that is sold out, and the unit of the requests of `naver` brings the statuses of the service into that form ("`selling` says what the seller wants, and not whether the stock is gone").

Dropped:

- `selling` goes from `true` to `false` in one migration and stops being managed in the next one, and the two are folded to `selling: true => unmanaged`. The requirement "Migrations are divided into steps where folding would give another state" divides there for a field of any type: "a field that is not managed at the end, of a thing that is there at the end, when the last value that the field had in the step is another one than at the start" (`specs/folding-of-migrations/spec.md:98`). Its scenario "A field that was written and is no longer managed" (line 125) shows it with a `stock`.
- The plan counts `selling: false => unmanaged` among the operations to send and does not mark it. The requirement "An operation that the service does not see is told apart" holds the mark and the count for each field (`specs/plan-command/spec.md:40`), and its scenario "A rename and a field that is no longer managed" (line 42) shows both with a `stock`.
- The tool wrote `true`, a person set `false`, a migration changes `true` to `false`, and the run ends well and keeps no row. The specs allow it for a value of any type. It is no difference, because a difference is "another one than the migrations of the folder give it in the end" (`specs/values-of-a-service/spec.md:107`), which "A change that a person took over into the files" (line 109) shows with a price. No row is kept, because only a value "that is another value than the new one is kept" (line 54), which "A value that is there already" (line 76) shows with a price.

Not searched: each scenario and each sentence that the table names as added or changed, and the two requirements that came into the deltas with it, "An environment names a target of the provider of the things" and "A block keeps its provider".
