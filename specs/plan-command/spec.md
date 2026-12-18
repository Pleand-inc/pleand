# plan-command

## Purpose

What `pleand plan` takes, what it prints and how it ends.

## Requirements

### Requirement: `pleand plan --after` prints what an environment would get

`pleand plan <folder> --after <migration>` takes the project in that folder, and without a folder the one where it runs, as `pleand check` does. It folds the migrations after the named one, or all of them after the word `nothing`, as the spec `folding-of-migrations` says. It prints a line with the count and the names of these migrations, of which it names ten at most, a line with the count of their operations and of those that are sent after folding, and each operation that is left on a line of its own, in the form of a migration. The operations of a step stand after those of the step before it, without a sign between them. The command ends with 0. It writes no file and reads no variable of the environment.

#### Scenario: A new environment

- **WHEN** `pleand plan examples/shop --after nothing` runs
- **THEN** it prints `2 migrations to carry out (0001_first, 0002_tees)`, `6 operations -> 5 to send`, and then the makings of `shop.tops`, of `shop.shirt` with the price `13000` and of the three others, and ends with 0, and the second of these lines is `  create shop.shirt Product { code: "SHIRT", name: "기본 셔츠", price: 13000, category: shop.tops }`

#### Scenario: An environment that has the first migration

- **WHEN** `pleand plan examples/shop --after 0001_first` runs
- **THEN** it prints `1 migration to carry out (0002_tees)`, `4 operations -> 4 to send`, and the four operations of `0002_tees`

#### Scenario: More than ten migrations

- **WHEN** 12 migrations are to be carried out
- **THEN** the first line names the first ten and says `and 2 more`

#### Scenario: Two steps, in the folder where it runs

- **WHEN** `pleand plan --after 0001_first` runs in the folder of a project whose second migration deletes the product `shop.sale` and whose third one makes the category `shop.sale`
- **THEN** it prints `2 operations -> 2 to send`, the deletion and then the making

#### Scenario: The files and the variables

- **WHEN** `pleand plan --after nothing` runs in a project whose `project.pleand` names two secrets, once with their variables set and once without
- **THEN** it prints the same, no line holds the value of a variable, and each file of the project is as it was

### Requirement: An operation that the service does not see is told apart

A rename, and a change in which each field is only no longer managed, change the records and are not sent. The line of such an operation ends with `(not sent)`, and the count of those that are sent leaves it out.

#### Scenario: A rename and a field that is no longer managed

- **WHEN** one migration renames a product, stops managing the `stock` of another one, changes the price of a third one, and stops managing the `stock` of a fourth one whose price it changes
- **THEN** the second line says `4 operations -> 2 to send`, and the lines of the first two end with `(not sent)` and no other line does

### Requirement: With nothing to carry out the command says so

When no migration stands after the named one, it prints one line and ends with 0. Migrations of which no operation is left are to be carried out, because the records of an environment hold which migrations it has.

#### Scenario: An environment that has every migration

- **WHEN** `pleand plan examples/shop --after 0002_tees` runs, and `pleand plan --after nothing` in a project without a migration and without a thing
- **THEN** each prints `nothing to carry out`, and ends with 0

#### Scenario: Two migrations of which the second takes the first back

- **WHEN** `0003_sale` changes a price, `0004_back` changes it back, and `pleand plan --after 0002_tees` runs
- **THEN** it prints `2 migrations to carry out (0003_sale, 0004_back)` and `2 operations -> 0 to send`, and ends with 0

### Requirement: A project with a fault gets no plan

The command first does what `pleand check` does, and prints the same faults in the same form. Then it goes through the migrations from the first one, whatever stands after `--after`. A migration that cannot be read or does not fit is a fault, and so is a snapshot that the migrations do not give, as the spec `files-of-migrations` says. With a fault it prints nothing on the standard output and ends with 1.

#### Scenario: A state that no migration holds

- **WHEN** `pleand plan shop --after nothing` runs in a copy of the example project in which a price of `main.pleand` was changed
- **THEN** it prints what `pleand check shop` prints, and ends with 1

#### Scenario: A migration that does not fit

- **WHEN** the files of a project fit `sum`, its second migration changes a thing that no migration made, and the command runs with `--after 0002_tees`
- **THEN** the command prints one fault with the line of that operation in the file of the migration, prints nothing on the standard output, and ends with 1

#### Scenario: A migration that cannot be read, and a snapshot that the migrations do not give

- **WHEN** the files of a project fit `sum`, and a line of its first migration is `move shop.a`, or the price of a product that its last migration makes is another one there than in the snapshot and in `main.pleand`
- **THEN** `pleand check` ends with 0, and `pleand plan --after nothing` prints one fault, of that line and of `migrations/snapshot`, and ends with 1

### Requirement: The migration after `--after` is one of the folder

A name that no migration of the folder has is told on the error output with the name of the last migration, and the command ends with 1.

#### Scenario: A migration that the folder does not have

- **WHEN** `pleand plan examples/shop --after 0003_price` runs
- **THEN** the command prints on the error output that the folder has no migration `0003_price` and that the last one is `0002_tees`, prints nothing on the standard output, and ends with 1

#### Scenario: A folder without a migration

- **WHEN** `pleand plan --after 0001_first` runs in a project without a migration and without a thing
- **THEN** the command prints on the error output that the folder has no migration, and ends with 1

### Requirement: Another command line of `plan` prints the usage and ends with 2

An option that it does not know, `--after` without a value, given twice or left out, and more than one folder print the usage on the error output, after what is wrong. A folder that is no project ends with 2 as it does for `pleand check`.

#### Scenario: Each of these command lines

- **WHEN** `pleand plan` runs without an option, with `--env develop`, with `--after`, with `--after nothing --after nothing`, and with `one two --after nothing`
- **THEN** each prints what is wrong and then the usage on the error output, and ends with 2

#### Scenario: A folder that is no project

- **WHEN** `pleand plan --after nothing` runs in a folder without `project.pleand`
- **THEN** it prints what `pleand check` prints there, and ends with 2
