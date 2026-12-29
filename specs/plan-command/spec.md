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
- **THEN** it prints `2 operations -> 2 to send`, the deletion, and on the line right after it the making

#### Scenario: The files and the variables

- **WHEN** `pleand plan --after nothing` runs in a project whose `project.pleand` names two secrets, once with their variables set and once without
- **THEN** it prints the same, no line holds the value of a variable, and each file of the project is as it was

#### Scenario: The sale of a product in two services

- **WHEN** `main.pleand` manages the `cafe24::Product` `shop.shirt` and the `naver::Product` `store.shirt`, each with the price `12000` and `selling: true`, `pleand generate` writes this as `0001_first`, then with `selling: false` for both as `0002_stop`, and then with `selling: true` and the price `13000` for `store.shirt` as `0003_back`, and `pleand plan --after 0001_first` runs
- **THEN** it prints `2 migrations to carry out (0002_stop, 0003_back)`, `3 operations -> 2 to send`, `  update shop.shirt { selling: true => false }` and `  update store.shirt { price: 12000 => 13000 }`, and ends with 0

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

`plan` takes one of `--after` and `--env`. An option that it does not know, neither of the two or both, one of them without a value or given twice, and more than one folder print the usage on the error output, after what is wrong. A folder that is no project ends with 2 as it does for `pleand check`.

#### Scenario: Each of these command lines

- **WHEN** `pleand plan` runs without an option, with `--name develop`, with `--after`, with `--env`, with `--after nothing --after nothing`, with `--env develop --env develop`, with `--after nothing --env develop`, with `--after nothing --delete`, and with `one two --after nothing`
- **THEN** each prints what is wrong and then the usage on the error output, which names `--env`, and ends with 2

#### Scenario: A folder that is no project

- **WHEN** `pleand plan --after nothing` runs in a folder without `project.pleand`
- **THEN** it prints what `pleand check` prints there, and ends with 2

### Requirement: `pleand plan --env` prints what that environment would get

`pleand plan <folder> --env <name>` does what `pleand plan --after` does, from what the records of that environment hold. It prints the same lines, and the first one begins with the name of the environment and `: `. What the records hold of a run that did not carry out everything is told also when nothing is to be carried out. It writes nothing, neither a file nor the records.

#### Scenario: A new environment and one that has the first migration

- **WHEN** `pleand plan examples/shop --env develop` runs with a database without records, and with one whose records hold `0001_first`
- **THEN** the first one prints `develop: 2 migrations to carry out (0001_first, 0002_tees)` and what `--after nothing` prints below it, the second one `develop: 1 migration to carry out (0002_tees)` and what `--after 0001_first` prints below it, both end with 0, and the first database has no schema `pleand`

#### Scenario: An environment that has every migration

- **WHEN** the records hold both migrations
- **THEN** the command prints `develop: nothing to carry out`, and ends with 0

#### Scenario: What is there after the command

- **WHEN** the command runs with records that hold `0001_first`, and with those of a run that was cut
- **THEN** each file of the project and each row of the records is as it was

### Requirement: What a run that did not carry out everything left is told

The operations are those that are left, and lines between the second one and the operations tell what the records hold beside them. When the last run did not write that it ended, a line says so, with the time since its last write in whole seconds, minutes, hours or days: it is at work, or it was cut. When things already have the state of a later migration than the environment, a line gives their count. When a request has no answer, a line names its kind and its thing, and says that the next run looks at the service for what became of it first.

#### Scenario: A run that was cut in the second migration

- **WHEN** a run over `0002_tees` was cut after the making of `shop.tee_S` was written and the one of `shop.tee_M` was sent
- **THEN** the command prints `4 operations -> 3 to send`, then a line that says that the last run did not end and when it last wrote, one with 1 thing that is ahead, and one that says that the answer of `create shop.tee_M` is not known and that the next run looks at the service first, and then the makings of `shop.tee_M` and `shop.tee_L` and the change of `shop.shirt`

#### Scenario: A run that was cut with nothing to carry out

- **WHEN** the records hold both migrations, and a run that began after that was cut
- **THEN** the command prints `develop: nothing to carry out`, and below it the line on the last run

#### Scenario: The time since the last write

- **WHEN** the last write of a run that was cut is 30 seconds, 1 minute 10 seconds, 59 minutes 10 seconds, 1 hour, 23 hours 50 minutes, 24 hours, or 3 days 5 hours ago
- **THEN** the line tells the seconds, `1 minute`, `59 minutes`, `1 hour`, `23 hours`, `1 day` and `3 days`

#### Scenario: A refusal in the second migration

- **WHEN** the service refused the making of `shop.tee_M` after the one of `shop.tee_S`
- **THEN** the command prints the line with 1 thing that is ahead and neither of the two others, and the same operations

#### Scenario: A change without an answer that a later migration takes back

- **WHEN** the answer of a change of the price of `shop.shirt` from `1` to `2` is lost, the run ended, and a later migration changes it back to `1`
- **THEN** the second line ends with `0 to send`, and the line below it says that the answer of `update shop.shirt` is not known and that the next run looks at the service first

### Requirement: The environment after `--env` is one of the project

A name that no `environment` block has is told on the error output with the names that there are, and the command ends with 1.

#### Scenario: An environment that the project does not have

- **WHEN** `pleand plan examples/shop --env staging` runs
- **THEN** the command prints on the error output that the project has no environment `staging` and that it has `develop` and `main`, and ends with 1

### Requirement: Records that cannot be read or are refused end the command with 1

What `records-of-an-environment` tells, and an operation on a target that the environment does not name, stand on the error output, and nothing stands on the standard output. The faults that `pleand check` and the migrations give come first, and with one of them no connection is made.

#### Scenario: A variable that is not there

- **WHEN** `pleand plan examples/shop --env develop` runs without the variable `DEVELOP_RECORDS_URL`
- **THEN** it prints one line on the error output that names `DEVELOP_RECORDS_URL`, prints nothing on the standard output, and ends with 1

#### Scenario: Records that are refused, and a target that is not named

- **WHEN** the records are those of `main`, hold `0002_tees` with another hash, hold another `mall` for `shop`, or lack the row of `shop.tops`, or a migration deletes the things of a block `old` that `develop` does not name
- **THEN** each is told on the error output in one line, nothing stands on the standard output, and the command ends with 1

#### Scenario: A project with a fault

- **WHEN** the command runs in a copy of the example project in which a price of `main.pleand` was changed, or whose second migration changes a thing that no migration made while `sum` fits, once without the variable and once with the address of a port that counts connections
- **THEN** it prints what `pleand plan --after nothing` prints there, says nothing of the variable, ends with 1, and no connection was made
