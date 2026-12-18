## Purpose

Which entry of a `manage` block is meant by a field that holds another thing, so that a migration can write that field as an address.

## ADDED Requirements

### Requirement: Each entry of a `manage` block is given with its address, its type and its written fields

The address is the name of the block, a point and the name of the entry. The entries stand in the order of the blocks and of their entries. A field that was left out is not given. A field that holds a thing is given as the address of an entry, and every other field with its value.

#### Scenario: The things of a project

- **WHEN** `main.pleand` holds `manage shop { tops: cafe24::Category { name: "A" }, shirt: cafe24::Product { code: "S", name: "S", price: 1, category: cafe24::Category { name: "A" } } }`
- **THEN** the things are `shop.tops`, a `Category` with the `name` `"A"`, and `shop.shirt`, a `Product` with the `code` `"S"`, the `name` `"S"`, the `price` `1` and the `category` `shop.tops`

### Requirement: A field that holds a thing refers to the entry of its block that is equal to that thing

Two things are equal when they have one type, write the same fields, and hold equal values in them. Where the thing was made, and whether its entry stands before or after the field, changes nothing.

#### Scenario: Entries before and after, by name and written again

- **WHEN** a block holds the product `shirt` with `category: tops`, then the entry `tops`, and then the product `tee` whose `category` is written again with the fields of `tops`
- **THEN** both fields refer to `shop.tops`

#### Scenario: An entry that `..` gives

- **WHEN** a block holds `..["A", "B"].map(|name| ("of_{name}", cafe24::Category { name: name }))` and a product whose `category` is `cafe24::Category { name: "B" }`
- **THEN** that field refers to `shop.of_B`

#### Scenario: An entry that refers to another

- **WHEN** a block holds a category `all`, a category `tops` whose `parent` is `all`, and a product whose `category` is `tops`
- **THEN** the `category` refers to `shop.tops` and the `parent` to `shop.all`

### Requirement: A thing in a field that no entry of the block is equal to is a fault

The fault stands at the entry that holds the field, and names the address of the entry, the field and the thing. What the missing thing holds is not looked for.

#### Scenario: What stands in the place of the entry

- **WHEN** the `category` of `shop.shirt` is `cafe24::Category { name: "A" }`, and beside it the block `shop` holds nothing, a category with the name `B`, or a category with the name `A` that writes a `parent` too
- **THEN** the check gives one fault, at the entry `shirt`, that names `shop.shirt`, `category` and `Category { name: "A" }`

#### Scenario: An entry of another block

- **WHEN** the `category` of `shop.shirt` is a category that is an entry of the block `other` alone
- **THEN** the check gives one fault, at the entry `shirt`

#### Scenario: A missing thing that holds another

- **WHEN** the `category` of `shop.shirt` is a category whose `parent` is `all`, and the block holds neither
- **THEN** the check gives one fault, that names the category of `shirt`

### Requirement: One thing that is missing gives one fault for a block

The fault stands at the first entry of the block that refers to the thing.

#### Scenario: Entries that refer to one missing thing, and one that refers to another

- **WHEN** 100 entries of a block hold products of the category `A`, one holds a product of the category `B`, and no entry holds either category
- **THEN** the check gives two faults: at the first of the 100 entries and at the one entry

### Requirement: No two entries of one block are equal

The fault stands at the later entry, or at the list after `..` that gives it, and names the addresses of both.

#### Scenario: Two entries that are equal

- **WHEN** a block is `manage shop { tops, more: tops }`, or `manage shop { tops, ..[("more", tops)] }`
- **THEN** the check gives one fault, at `tops` after `more:` or at the list after `..`, that names `shop.more` and `shop.tops`

#### Scenario: Entries that differ

- **WHEN** a block holds two products of which one writes `stock: 0` and the other leaves it out, with the same values in the other fields
- **THEN** the check gives no fault

#### Scenario: Equal entries of two blocks

- **WHEN** one category is an entry of the block `shop` and of the block `other`
- **THEN** the check gives no fault

### Requirement: The references of each project that can be evaluated are found

How many things a project holds, and how deep a thing holds others, gives no fault of its own and does not end the program.

#### Scenario: 100,000 things that refer to one

- **WHEN** a block holds one category and 100,000 products whose `category` is that category
- **THEN** each field refers to the category

#### Scenario: A thing that holds others 100,000 levels deep

- **WHEN** an entry is a category whose `parent` has a `parent`, and so on for 100,000 levels, and the block holds no other entry
- **THEN** the check gives one fault, that names the `parent` of that entry

### Requirement: A fault writes a thing in short

The thing is written as a file writes it, with a thing that it holds as its type and `{ … }`. Of a text that is longer than 40 characters the first 40 are written, and `…` after them.

#### Scenario: A thing that holds a thing, and a long text

- **WHEN** the missing thing is a category whose `name` has 41 characters and whose `parent` is another category
- **THEN** the message writes the first 40 characters of the name and `…`, and `parent: Category { … }`
