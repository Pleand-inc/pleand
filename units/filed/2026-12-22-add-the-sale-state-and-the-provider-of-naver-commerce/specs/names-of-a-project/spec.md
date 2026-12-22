## MODIFIED Requirements

### Requirement: A provider is a module that the tool holds

The tool holds two providers. The module `cafe24` gives the types `Shop`, `Category` and `Product`, the module `naver` gives the types `Store` and `Product`, and neither gives another name.

#### Scenario: The types of a provider

- **WHEN** a file holds `use cafe24::{Category, Product}` and `let shop = cafe24::Shop { mall: "test-mall" }`, and another file holds `use naver::Product` and `let store = naver::Store { account: "test-store" }`
- **THEN** `Category`, `Product` and `cafe24::Shop` of the first file mean those types of the provider `cafe24`, and `Product` and `naver::Store` of the second one those of the provider `naver`

#### Scenario: A name that the provider does not give, and a provider that the tool does not hold

- **WHEN** a file holds one of `let a: cafe24::Order = b`, `let a = cafe24::product`, `let a: naver::Category = b`, `let a: naver::Shop = b` and `use other::Product`, with `b` given
- **THEN** the check gives a fault at `Order`, or at `product`, that says that `cafe24` gives no such name, at `Category`, or at `Shop`, that says that `naver` gives no such name, and at `other` that says that the project holds no such module

#### Scenario: The products of both providers in one file

- **WHEN** a file holds `fn a(product: cafe24::Product) -> Text { product.code }` and `fn b(product: naver::Product) -> Text { product.code }`, and another file holds `use cafe24::Product` and then `use naver::Product`
- **THEN** each path of the first file means the type of its provider, and the check gives one fault, in the second file at the `Product` of `naver`, that says that the file gives the name on line 1

### Requirement: No file at the top of a project bears the name of a provider

At the top of a project, a file whose module is the name of a provider, and a file in a folder of that name, are faults of that file, without a place. Such a file is no module, and a `use` or a path that names it finds none.

#### Scenario: A name of a file in a folder that bears the name of a provider

- **WHEN** a project holds `cafe24/items.pleand` with `let item = 1`, and `main.pleand` holds `use cafe24::items::item`, or `let a = cafe24::items::item`, or the same with `naver` in the place of `cafe24`
- **THEN** the check gives, beside the fault of `cafe24/items.pleand`, or of `naver/items.pleand`, a fault in `main.pleand` at `cafe24::items`, or at `naver::items`, that says that the project holds no such module

#### Scenario: A name of a file at the top that bears the name of a provider

- **WHEN** a project holds `cafe24.pleand` with `let item = 1`, and `main.pleand` holds `use cafe24::item`, or `let a = cafe24::item`, or the same with `naver` in the place of `cafe24`
- **THEN** the check gives, beside the fault of `cafe24.pleand`, or of `naver.pleand`, a fault in `main.pleand` at `item` that says that `cafe24`, or `naver`, gives no such name

#### Scenario: A file at the top that bears the name of a provider

- **WHEN** a project holds `cafe24.pleand`, `cafe24/items.pleand`, `naver.pleand` or `naver/items.pleand`
- **THEN** the check gives a fault of that file that has no place and says that `cafe24`, or `naver`, is the module of a provider

#### Scenario: A file below the top that bears the name of a provider

- **WHEN** a project holds `catalog/cafe24.pleand`
- **THEN** its module is `catalog::cafe24`, and the check gives no fault for its name
