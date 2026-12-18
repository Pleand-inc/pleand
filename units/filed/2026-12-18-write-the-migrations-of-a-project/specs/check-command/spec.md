## ADDED Requirements

### Requirement: The command checks the folder `migrations` of a project whose state has no fault

When neither the references nor the environments have a fault, the command checks the folder `migrations` as the spec `files-of-migrations` says. It prints the fault in the form of the others, without a line when it has no place, and ends with 1.

#### Scenario: A migration that was changed by hand

- **WHEN** `pleand check shop` runs in a copy of the example project in which a price in `migrations/0002_tees.migration` was changed
- **THEN** the command prints one fault of two lines, the second of which is ` --> migrations/0002_tees.migration`, prints nothing on the standard output, and ends with 1

#### Scenario: A fault of a reference or of an environment keeps the migrations from being checked

- **WHEN** a migration was changed by hand, and `main.pleand` holds an entry that refers to a thing that no entry holds, or an environment lacks the target of a block
- **THEN** the command prints that one fault, and none of the migration

### Requirement: The command refuses a state that no migration holds

When the folder `migrations` has no fault, the command compares the state with the snapshot as the spec `migrations-of-a-project` says. It prints each fault of that comparison, as a fault of `main.pleand` without a line. When there is none and the state differs from the snapshot, it prints one fault of the file `migrations/snapshot`, that names `pleand generate`. A question that `pleand generate` would have is no fault of its own. The command ends with 1.

#### Scenario: A state that no migration holds

- **WHEN** `pleand check shop` runs in a copy of the example project in which the price of `shirt` was changed and `tops` is named `top_wear` in the block, and in one without the folder `migrations`
- **THEN** each prints one fault of two lines, with ` --> migrations/snapshot`, that names `pleand generate`, and ends with 1

#### Scenario: A thing of another type at an address

- **WHEN** the snapshot of a project holds the product `shop.sale`, and `main.pleand` manages the category `shop.sale`
- **THEN** the command prints the one fault that names `shop.sale`, `Product` and `Category`, with ` --> main.pleand`, and ends with 1

## MODIFIED Requirements

### Requirement: The command reads each `.pleand` file of the project

The command reads every file whose name ends with `.pleand` in the folder of the project and in the folders below it, in the order of their paths. Below the folder of the project it reads no `.pleand` file in the folder `migrations` at the top or below that folder, nothing in a folder whose name starts with `.`, and nothing through a symbolic link. The path by which the folder of the project was given does not count.

#### Scenario: Files at the top and in a folder

- **WHEN** a project holds `project.pleand`, `main.pleand`, `catalog/tees.pleand`, `catalog/migrations/sale.pleand` and `notes.txt`
- **THEN** the command reads `catalog/migrations/sale.pleand`, `catalog/tees.pleand`, `main.pleand` and `project.pleand`, in that order, and not `notes.txt`

#### Scenario: A file in `migrations`, in a hidden folder, and behind a link

- **WHEN** a project also holds `migrations/old.pleand`, `migrations/old/sale.pleand`, `.cache/copy.pleand`, and a symbolic link `outside` to a folder that holds `other.pleand`, each of those files with a fault in its text
- **THEN** the command reads none of them and reports no fault of them

#### Scenario: A project that is given by a path with a point

- **WHEN** `pleand check .` runs in the folder of a project, or `pleand check ../shop` runs beside it
- **THEN** the command reads the files of that project

### Requirement: Without a fault the command says what it checked and ends with 0

When nothing has a fault, the command prints one line on the standard output with the count of the files that it read, the count of the things that their `manage` blocks hold together, and the count of the migrations. It ends with 0.

#### Scenario: The example project

- **WHEN** `pleand check examples/shop` runs in the repository
- **THEN** the command prints `checked 2 files, which manage 5 things, and 2 migrations`, prints nothing on the error output, and ends with 0

#### Scenario: One file and one thing, and two blocks

- **WHEN** `pleand check` runs in a project that holds `project.pleand` alone, with an environment that names `records`, in one whose `main.pleand` manages one thing that one migration makes, and in one whose `main.pleand` holds two `manage` blocks of one thing each that two migrations make, where the environment names each target
- **THEN** the line of result is `checked 1 file, which manages 0 things, and 0 migrations`, `checked 2 files, which manage 1 thing, and 1 migration` and `checked 2 files, which manage 2 things, and 2 migrations`

### Requirement: Another command line prints the usage and ends with 2

`pleand` without a command, with a command that it does not know, with more than one argument after `check`, or with an argument after `check` that starts with `-`, prints on the error output the commands that it has, and ends with 2. What `generate` refuses is in the spec `generate-command`.

#### Scenario: No command

- **WHEN** `pleand` runs without an argument
- **THEN** it prints the usage on the error output, which names `check` and `generate`, and ends with 2

#### Scenario: An unknown command

- **WHEN** `pleand migrate --env develop` runs
- **THEN** it prints on the error output that `migrate` is no command of this version, with the usage, and ends with 2

#### Scenario: Two folders, and an argument that starts with `-`

- **WHEN** `pleand check shop other` runs, or `pleand check --help`
- **THEN** it prints the usage on the error output and ends with 2
