# generate-command

## Purpose

What `pleand generate` takes, what it prints, what it writes and how it ends.

## Requirements

### Requirement: `pleand generate` writes the next migration of a project

`pleand generate <folder>` takes the project in that folder, and without a folder the one where it runs, as `pleand check` does. It writes the migration, the snapshot and `sum` into the folder `migrations` at the top of the project, which it makes when it is not there. It prints one line with the path of the migration and the count of each kind of operation, and ends with 0.

#### Scenario: The first migration of a project

- **WHEN** `pleand generate shop --name first` runs, and `shop` manages two things and has no folder `migrations`
- **THEN** the command writes the three files, prints `wrote migrations/0001_first.migration: 2 to make`, and ends with 0, and `pleand check shop` ends with 0

#### Scenario: A migration with an operation of each kind

- **WHEN** `pleand generate --name next --rename shop.a=shop.b --delete` runs in a project with one rename, one thing that is new, two that are changed and one that is gone
- **THEN** the line says `1 to rename, 1 to make, 2 to change, 1 to delete`

#### Scenario: A branch that writes its migration again

- **WHEN** two branches each wrote a migration `0003`, the state of the project is the one of both, and the folder `migrations` is as one of the branches has it
- **THEN** `pleand generate --name winter` writes `0004_winter` with the operations of the other branch alone

### Requirement: When nothing differs the command writes nothing

It says so on one line and ends with 0, with `--name`, `--delete` and `--no-rename` and without them.

#### Scenario: A second run

- **WHEN** `pleand generate --name again --delete --no-rename` runs after a migration was written and nothing was changed, and then `pleand generate`
- **THEN** each prints `nothing to write: the migrations hold the state of the project`, changes no file of the folder `migrations`, and ends with 0

### Requirement: The command asks nothing, and says each answer that it lacks

When a name, an agreement to a deletion or an answer on a rename is missing, the command writes nothing, prints on the error output each answer that is missing with the option that gives it, and ends with 1. It does the same with a terminal and without one, and reads nothing from its input. It names each pair that may be a rename, and of the addresses that would be deleted ten at most, with the count of the others. `--rename` answers for its pair, and `--no-rename` for each pair that no `--rename` names.

#### Scenario: All answers are missing

- **WHEN** `pleand generate` runs in a project in which `shop.tops` is gone, the equal `shop.top_wear` is new, and `shop.shirt` is gone
- **THEN** the command prints on the error output that nothing was written, `--name <name>`, `--delete` with `shop.shirt`, and `--rename shop.tops=shop.top_wear` or `--no-rename`, ends with 1, and the folder of the project is as it was

#### Scenario: The answers are given

- **WHEN** the same command runs with `--name wear --rename shop.tops=shop.top_wear --delete`
- **THEN** the migration is written

#### Scenario: More than ten deletions

- **WHEN** `pleand generate --name less` runs in a project in which 12 things are gone
- **THEN** the command names 10 of the addresses and says `and 2 more`

#### Scenario: More than ten pairs that may be a rename

- **WHEN** `pleand generate --name more` runs in a project in which 12 things are gone and an equal one is new for each
- **THEN** the command prints the 12 options such as `--rename shop.a=shop.b`

#### Scenario: One rename, and no other

- **WHEN** two things are gone, an equal one is new for each, and `pleand generate --name wear --rename shop.tops=shop.top_wear --no-rename --delete` runs
- **THEN** the migration renames `shop.tops`, and makes and deletes a thing for the other pair

#### Scenario: A terminal, and an input that holds an answer

- **WHEN** the command of the first scenario runs in a terminal, and with an input that holds `y` and an end of line
- **THEN** both print what the first scenario says, and end with 1 without an answer

### Requirement: A project with a fault gets no migration

The command first does what `pleand check` does up to the references and the environments, and prints the same faults in the same form. Then it looks at the folder `migrations`, and a file that does not fit `sum` is a fault. With a fault, and with a rename that cannot be one, it writes nothing and ends with 1.

#### Scenario: A fault of the state, of the folder and of an answer

- **WHEN** `pleand generate --name next` runs in a project whose `main.pleand` has a reference that finds no entry, in one whose first migration was changed by hand, and, with `--rename shop.a=shop.b`, in one where `shop.a` stays
- **THEN** each prints one fault on the error output, writes nothing, and ends with 1

#### Scenario: Faults of the state beside a migration that was changed

- **WHEN** a project has a reference that finds no entry, an environment that lacks a target, and a migration that was changed by hand
- **THEN** `pleand generate --name next` prints what `pleand check` prints, the two faults of the state

### Requirement: A file that cannot be read or written is told

The command prints the path and the reason that the system gives, and ends with 1.

#### Scenario: A folder that cannot be written

- **WHEN** the system does not let the command make the folder `migrations`
- **THEN** it prints the path and the reason of the system, and ends with 1

#### Scenario: A file that cannot be read

- **WHEN** a folder stands in the place of the file `migrations/snapshot`
- **THEN** `pleand generate` and `pleand check` each print that path and the reason of the system, and end with 1

### Requirement: A run that was cut leaves a folder that is told, or no change

The migration is written first, then the snapshot and then `sum`. A migration that is there is not written over.

#### Scenario: A run that was cut after the migration

- **WHEN** the folder holds the new migration, and the snapshot and `sum` from before
- **THEN** `pleand check` and `pleand generate` each print one fault, that names the new migration

#### Scenario: A run that may not write one of the files

- **WHEN** a project has a migration, its state was changed, and the system refuses to write `snapshot`, or `sum`
- **THEN** the folder holds the new migration with the snapshot and the `sum` from before, or the new migration and the new snapshot with the `sum` from before

#### Scenario: A migration that another run wrote meanwhile

- **WHEN** a file with the name of the migration is made after the command read the folder
- **THEN** that file keeps its text, neither the snapshot nor `sum` is written, and the command prints the path and the reason of the system and ends with 1

### Requirement: Another command line of `generate` prints the usage and ends with 2

An option that it does not know, an option without its value, `--name` or `--no-rename` or `--delete` given twice, more than one folder, a name that no value could have in a file of the state, and a `--rename` that is not two addresses with `=` between them, print the usage on the error output, after what is wrong, and write nothing. A folder that is no project ends with 2 as it does for `pleand check`.

#### Scenario: Each of these command lines

- **WHEN** `pleand generate` runs with `--names first`, with `--name`, with `--name a --name b`, with `--delete --delete`, with `--no-rename --no-rename`, with `one two`, with `--name Tees`, with `--name my-tees`, with `--rename`, with `--rename shop.a`, and with `--rename shop=shop.b`
- **THEN** each prints what is wrong and the usage on the error output, writes nothing, and ends with 2

#### Scenario: A folder that is no project

- **WHEN** `pleand generate nothing --name first` runs, where `nothing` does not exist, and where it is a folder without `project.pleand`
- **THEN** each prints what `pleand check nothing` prints, and ends with 2
