## ADDED Requirements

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
