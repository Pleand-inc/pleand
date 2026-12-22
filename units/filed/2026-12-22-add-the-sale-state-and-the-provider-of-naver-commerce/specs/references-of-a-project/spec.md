## MODIFIED Requirements

### Requirement: No two entries of one block are equal

Each entry that is equal to an earlier one gives one fault, which stands at the later entry and names its address and that of the first entry of them. One list after `..` gives one fault of this kind at most, which stands at that list. A field that holds a thing of which a block has two entries gives no fault of its own.

#### Scenario: Two entries that are equal

- **WHEN** a block is `manage shop { tops, more: tops }`, or `manage shop { tops, ..[("more", tops)] }`
- **THEN** the check gives one fault, at `tops` after `more:` or at the list after `..`, that names `shop.more` and `shop.tops`

#### Scenario: Three entries that are equal, and a field that holds their thing

- **WHEN** a block is `manage shop { tops, more: tops, last: tops, shirt: cafe24::Product { code: "S", name: "S", price: 1, category: tops } }`
- **THEN** the check gives two faults: at the `tops` of `more`, which names `shop.more` and `shop.tops`, and at the `tops` of `last`, which names `shop.last` and `shop.tops`

#### Scenario: A list after `..` that gives equal entries

- **WHEN** a block holds `..range(0, 100).map(|n| ("tee_{n}", tops))`
- **THEN** the check gives one fault, at that list, that names `shop.tee_1` and `shop.tee_0`

#### Scenario: Entries that differ

- **WHEN** a block holds two products of which one writes `stock: 0` and the other leaves it out, two of which one writes `selling: false`, or `display: false`, and the other leaves it out, or two of which one writes `selling: true`, or `display: true`, and the other `false` in that field, with the same values in the other fields
- **THEN** the check gives no fault

#### Scenario: Equal entries of two blocks

- **WHEN** one category is an entry of the block `shop` and of the block `other`
- **THEN** the check gives no fault

### Requirement: A fault writes a thing in short

The thing is written as a file writes it, with a thing that it holds as its type and `{ … }`. Of a text that is longer than 40 characters the first 40 are written, and `…` after them.

#### Scenario: A thing that holds a thing, and a long text

- **WHEN** the missing thing is a category whose `name` has 41 characters and whose `parent` is another category
- **THEN** the message writes the first 40 characters of the name and `…`, and `parent: Category { … }`

#### Scenario: A value of each other kind

- **WHEN** the missing thing holds a number, the `Bool` `true`, the secret `secret("NAME")`, the text `a "b"` and a text of 40 characters
- **THEN** the message writes the number, `true`, `secret("NAME")`, `"a \"b\""` and the whole text of 40 characters
