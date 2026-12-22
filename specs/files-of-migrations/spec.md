# files-of-migrations

## Purpose

How the files of the folder `migrations` are written, and how a file that was changed after it was written is found.

## Requirements

### Requirement: A migration file holds its name, the migration before it and its operations

The first line is `migration` and the name of the file without `.migration`, the second is `after` and the name of the migration before it, or `after nothing`, and the third is empty. Each operation stands on one line. The fields of a thing stand in the order in which its type has them, whatever the order in which a person wrote them. The file ends with an end of line.

#### Scenario: The migrations of the example project

- **WHEN** `examples/shop` is written as it was before its second migration, its migration is written with the name `first`, and then the state of `main.pleand` is, with the name `tees`
- **THEN** the two files are `examples/shop/migrations/0001_first.migration` and `examples/shop/migrations/0002_tees.migration`, byte for byte

#### Scenario: An operation of each kind

- **WHEN** a migration renames `shop.a` to `shop.b`, makes the category `shop.tops`, changes the `stock` of `shop.b` from nothing managed to `40`, and deletes the category `shop.old`
- **THEN** its lines after the third are `rename shop.a => shop.b`, `create shop.tops Category { name: "A" }`, `update shop.b { stock: unmanaged => 40 }` and `delete shop.old Category { name: "B" }`

#### Scenario: Fields that a person wrote in another order

- **WHEN** two new products write their `price` and their `category`, one in this order and the other in the opposite one
- **THEN** the line of each has `price` before `category`, and so has its line in the snapshot

### Requirement: A value is written as a file of the state writes it

A text stands between double quotes with `\{`, `\}`, `\"`, `\\` and `\n` for those characters, a number is written in digits, a `Bool` as `true` or `false`, a secret as `secret("NAME")`, and a reference as the address of its thing. The line of a making and a line of the snapshot hold no field that the state leaves out. Another word than `true` and `false` is no `Bool`, and reading it is a fault, in a migration as in the snapshot. A file holds no value of a secret.

#### Scenario: A value of each kind

- **WHEN** a thing is made with a text that holds `"`, `{`, `}`, `\`, an end of line, a tab and letters of Korean, with the number `-4`, with `true`, with `false`, with `secret("KEY")` and with a reference to `shop.tops`, and the variable `KEY` holds `hidden`
- **THEN** its line holds each of them in that form, the thing stands on one line, and no file of the folder `migrations` holds `hidden`

#### Scenario: A sale state that is written and read back

- **WHEN** a migration makes the product `shop.shirt` with `display: true` and `selling: false`, and the next one changes `selling` to `true` and stops managing `display`
- **THEN** the line of the making ends with `display: true, selling: false }`, the line of the change is `update shop.shirt { display: true => unmanaged, selling: false => true }`, the line of the snapshot ends with `selling: true }` and holds no `display`, and reading the three files gives these values

#### Scenario: A product that writes neither `display` nor `selling`

- **WHEN** the two migrations of `examples/shop` are written, whose products leave out the optional fields `display` and `selling` of their type
- **THEN** the making of `shop.shirt` is the line `create shop.shirt Product { code: "SHIRT", name: "기본 셔츠", price: 12000, category: shop.tops }`, and the migrations, the snapshot and `sum` are the files of `examples/shop/migrations`, byte for byte

#### Scenario: A word that is neither `true` nor `false`

- **WHEN** the file `snapshot` holds a product with `selling: True`, or with `selling: yes`, or a migration makes a product with one of them, and `sum` fits it
- **THEN** reading it gives one fault, with its line and its column in `migrations/snapshot`, or in the file of the migration

### Requirement: The number of a migration counts up from `0001`

The name of a file is the number, `_` and the name that the person gave. The number has four digits, and more after `9999`. It is one more than the greatest number in the folder.

#### Scenario: The first, the second and one after 9999

- **WHEN** a migration is written with the name `tees` into a folder without a migration, into one with `0001_first`, and into one whose last migration is `9999_last`
- **THEN** it is named `0001_tees`, `0002_tees` and `10000_tees`

### Requirement: The snapshot holds the state after the last migration

Its first line is `snapshot` and the name of the last migration, and the second is empty. Each thing stands on one line with its address, its type with the provider, and its written fields, in the order of the addresses. Reading it gives the state that was written. A field that the type of the provider does not have is read as it stands, because a later version of a provider may have other fields.

#### Scenario: The snapshot of the example project

- **WHEN** the second migration of `examples/shop` is written
- **THEN** the snapshot starts with the lines `snapshot 0002_tees` and an empty one, holds five lines from `shop.shirt cafe24::Product { … }` to `shop.tops cafe24::Category { name: "상의" }`, and is `examples/shop/migrations/snapshot`, byte for byte

#### Scenario: A snapshot that is read back

- **WHEN** a snapshot is written of things that hold a value of each kind, and is read
- **THEN** the things are the ones that were written

#### Scenario: A snapshot that the tool did not write

- **WHEN** the file `snapshot` holds one of these and `sum` fits it: no first line of a snapshot, a first line with another migration than the last one, a line without an address, a value that is computed, such as `1 + 1`, a reference to an address that the snapshot does not hold, and one address twice
- **THEN** reading it gives one fault, with its line and its column in `migrations/snapshot`

#### Scenario: A field that the provider has no more

- **WHEN** the snapshot holds a product with a `price` and a field `color` that the type `Product` does not have, and the project manages the product with the same `price`
- **THEN** there is no fault, and the one operation changes `color` from its value to `unmanaged`

### Requirement: `sum` holds a hash for each migration and for the snapshot

It has one line for each migration in the order of their numbers, with its name and a hash, and a last line with `snapshot` and a hash. A hash is the SHA-256 of three parts, written as 64 digits of base 16: the hash of the line before it, which is empty in the first line, with an end of line; the name with an end of line; and the bytes of the file. An end of line counts the same when it is written as a carriage return and an end of line, as git writes it on Windows.

#### Scenario: The sum of the example project

- **WHEN** the two migrations of `examples/shop` are written
- **THEN** `sum` has three lines, for `0001_first`, `0002_tees` and `snapshot`, and is `examples/shop/migrations/sum`, byte for byte

#### Scenario: A folder that git wrote on Windows

- **WHEN** each end of line of each file of the folder has a carriage return before it
- **THEN** the folder is as it was written

### Requirement: A folder that is not as it was written is a fault

Each of these is a fault: a migration or a snapshot whose hash is another one, a migration that `sum` does not name, a migration that `sum` names and that is not there, a migration, a snapshot or a `sum` without the two others, and a `sum` that cannot be read or that holds a line more than these. Each file whose name ends with `.migration` is a migration. The fault names the first file that does not fit, and no second file is told. It says that a person gives the folder `migrations` the files that git has, takes out of it the files that git does not have, and runs `pleand generate` again. Other files in the folder are not looked at. A folder without a migration, without a snapshot and without a `sum` is as one that is not there.

#### Scenario: One change of each kind

- **WHEN** one of these is done to the folder of `examples/shop`: a digit of `0001_first.migration` is changed, a line of `snapshot` is changed, `0002_tees.migration` is taken out, a file `0003_more.migration` is put in, a file `draft.migration` is put in, `sum` is taken out, `snapshot` is taken out, a digit of a hash in `sum` is changed, a line of `sum` is written twice, and `sum` is emptied
- **THEN** each gives one fault, that names the file that does not fit and what a person does then, and for a change of `0001_first.migration` it is that file and not `0002_tees.migration`

#### Scenario: One file alone

- **WHEN** the folder `migrations` holds `0001_first.migration` alone, `snapshot` alone, or `sum` alone
- **THEN** each gives one fault

#### Scenario: Two branches that each wrote a migration

- **WHEN** one branch wrote `0003_sale.migration`, another wrote `0003_winter.migration`, and the folder holds both, with a `sum` that has the line of each of them
- **THEN** there is one fault, at the second of the two

#### Scenario: A file beside the migrations

- **WHEN** the folder `migrations` holds a file `README.md` and nothing else, and when it stands beside the migrations
- **THEN** there is no fault

### Requirement: A migration is read back

Reading a migration that the tool wrote gives its name, the migration before it and its operations, with the values that were written. An end of line may have a carriage return before it, as git writes it on Windows.

#### Scenario: Each kind of operation is read back

- **WHEN** a migration is written that renames a thing, makes one with a value of each kind, makes one without a field, changes a field of each kind of value, starts and stops managing a field, and deletes a thing, and is read
- **THEN** the name, the migration before it and the operations are the ones that were written

#### Scenario: A migration that git wrote on Windows

- **WHEN** each end of line of that migration has a carriage return before it
- **THEN** it is read as the same migration

### Requirement: A file that is no migration is a fault

A file of the folder that fits `sum` and whose words are not those of a migration gives one fault with its line and its column. So does one whose first line names another file, and one whose second line names another migration than the one before it in the folder. Spaces, ends of line and comments between the words are read as in a file of the state.

#### Scenario: A migration that the tool did not write

- **WHEN** a file of the folder holds one of these and `sum` fits it: no first line of a migration, a first line with another name, no second line, a second line with another migration, an operation that the tool does not know, an operation without its address, a change without `=>`, a change from `unmanaged` to `unmanaged`, and a value that is computed, such as `1 + 1`
- **THEN** reading it gives one fault, with its line and its column in that file

### Requirement: A migration fits the state that it meets

The state before the first migration is empty, and each operation changes the state that those before it left. A fault names the file, with the line and the column of the operation, when an operation makes a thing or gives a name at an address that is taken, changes, renames or deletes a thing that is not there, has another value before than the state, deletes a thing as one of another type, or leaves a reference to an address where nothing stands. Things that refer to each other in a circle are not looked for: the tool writes no such migration, and `pleand check` refuses a project with one.

#### Scenario: The migrations of the example project

- **WHEN** the two migrations of `examples/shop` are gone through
- **THEN** the state after the first one holds `shop.tops` and `shop.shirt` with the price `12000`, and the state after the second one is the one of `examples/shop/migrations/snapshot`

#### Scenario: An operation that does not fit

- **WHEN** a migration that fits `sum` does one of these: makes a thing at an address that is taken, renames to an address that is taken, changes, renames or deletes a thing that is not there, changes a price from another value than the state has, changes a field from `unmanaged` that is managed, deletes a thing with another field than the state has, deletes a product as a `Category`, makes a product whose `category` is an address where nothing stands, and deletes a category to which a product still refers
- **THEN** each gives one fault, at that operation, that says which of these it is

### Requirement: The migrations give the snapshot

After the last migration the state is the one of the snapshot. A snapshot that differs is a fault that names the first address that differs.

#### Scenario: A snapshot that the migrations do not give

- **WHEN** the files fit `sum`, and the snapshot has another price than the migrations give for two products, lacks a thing, or holds one more
- **THEN** there is one fault of `migrations/snapshot`, that names the address, and for the two products the first of their addresses
