# check-command

## Purpose

What `pleand check` reads, what it prints and how it ends. In this spec the command checks the text of the files of a project. The checks of what the files mean are added by the specs that hold them.

## Requirements

### Requirement: `pleand check` takes the folder of a project

`pleand check <folder>` checks the project in that folder, and `pleand check` the one in the folder where it runs. A project is a folder that holds a file `project.pleand`. The command does not look in the folders above. When the path is no folder, or the folder holds no `project.pleand`, the command says so on the error output, checks no file, and ends with 2.

#### Scenario: A folder that is given

- **WHEN** `pleand check shop` runs where the folder `shop` holds `project.pleand`
- **THEN** the command checks the project in `shop`

#### Scenario: No folder is given

- **WHEN** `pleand check` runs in a folder that holds `project.pleand`
- **THEN** the command checks the project in that folder

#### Scenario: A folder without `project.pleand`, below a project

- **WHEN** `pleand check` runs in the folder `shop/catalog`, which holds no `project.pleand`, while `shop` holds one
- **THEN** the command prints on the error output that the folder holds no `project.pleand`, checks no file, and ends with 2

#### Scenario: A path that is no folder

- **WHEN** `pleand check missing` runs where nothing is named `missing`, or `pleand check shop/main.pleand` runs
- **THEN** the command prints on the error output that the path is no folder, checks no file, and ends with 2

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

### Requirement: The command prints the fault of each file and ends with 1 when a file has one

For each file whose text has a fault, the command prints that fault on the error output, in the form that the spec `text-of-a-file` gives, with the path of the file from the folder of the project as its file. A file or a folder that cannot be read is a fault of its own, with the reason that the system gives. A fault of one file does not keep the others from being read. When no file has a fault of those kinds or of the place of an item, the command checks the names of the project as the spec `names-of-a-project` says, and prints each fault of a name in the same form: the files in the order of their paths, and in one file a fault without a place first and the others in the order of their places. When no name has a fault either, the command checks the types of the project as the specs `types-of-a-project` and `cases-of-a-match` say, and prints each fault of them in that form and that order. When no type has a fault either, the command checks the recursion of the project as the spec `recursion-of-a-project` says, and prints each fault of it in that form and that order. When the recursion has no fault either, the command evaluates the project as the spec `values-of-a-project` says, and prints each fault of it in that form and that order. When no value has a fault either, the command finds the references of the project as the spec `references-of-a-project` says and checks its environments as the spec `environments-of-a-project` says, and prints each fault of both in that form and that order. When a file has a fault the command prints no line of result and ends with 1.

#### Scenario: Two files with a fault each

- **WHEN** `pleand check shop` runs, `shop/main.pleand` and `shop/catalog/tees.pleand` each hold a `@` on their first line, and `shop/project.pleand` holds no fault
- **THEN** the command prints two faults of four lines each, the first with ` --> catalog/tees.pleand:1:` and the second with ` --> main.pleand:1:`, prints nothing on the standard output, and ends with 1

#### Scenario: A file and a folder that cannot be read

- **WHEN** the command may not read `main.pleand` and may not list the folder `catalog`, and the other files hold no fault
- **THEN** the command prints on the error output, for each of the two, that it could not be read, with the reason that the system gives, and ends with 1

#### Scenario: Faults of names in two files

- **WHEN** `catalog/tees.pleand` holds `let a = missing` on its first line and `let b = gone` on its second, `main.pleand` holds `let c = lost`, and no file has a fault of its text
- **THEN** the command prints three faults of four lines each, with ` --> catalog/tees.pleand:1:9`, ` --> catalog/tees.pleand:2:9` and ` --> main.pleand:1:9`, in that order, prints nothing on the standard output, and ends with 1

#### Scenario: A fault of a file without a place comes before its faults of names

- **WHEN** `catalog/my-tees.pleand` holds `let a = missing`, and no file has a fault of its text
- **THEN** the command prints two faults for that file: first the one of two lines that names the part `my-tees`, and then the one at `missing`

#### Scenario: A fault of another kind keeps the names from being checked

- **WHEN** `main.pleand` holds `let c = lost` and no fault of its text, and one of these holds: `catalog/tees.pleand` holds `let a = @`; `catalog/tees.pleand` holds `manage shop { }`; the command may not read `catalog/tees.pleand`
- **THEN** the command prints the one fault of `catalog/tees.pleand`, and none for `lost`

#### Scenario: Faults of types in two files

- **WHEN** `catalog/tees.pleand` holds `let a: Int = "1"` on its first line, `main.pleand` holds `let b = match true { true => 1 }` on its first line and `let c: Text = 1` on its second, and no file has a fault of its text or of a name
- **THEN** the command prints three faults of four lines each, with ` --> catalog/tees.pleand:1:14`, ` --> main.pleand:1:15` and ` --> main.pleand:2:15`, in that order, prints nothing on the standard output, and ends with 1

#### Scenario: A fault of a name keeps the types from being checked

- **WHEN** `catalog/tees.pleand` holds `let a = missing`, and `main.pleand` holds `let b: Int = "1"`
- **THEN** the command prints the one fault of `catalog/tees.pleand`, and none for `"1"`

#### Scenario: Faults of the recursion in two files

- **WHEN** `catalog/tees.pleand` holds `struct Loop { next: fn(Loop) -> Int }`, `main.pleand` holds `fn f(n: Int) -> Int { f(n) }` on its first line, `struct Loop { next: fn(Loop) -> Int }` on its second and `fn g(n: Int) -> Int { let again = g; 1 }` on its third, and no file has a fault of its text, of a name or of a type
- **THEN** the command prints four faults of four lines each, with ` --> catalog/tees.pleand:1:24`, ` --> main.pleand:1:23`, ` --> main.pleand:2:24` and ` --> main.pleand:3:35`, in that order, prints nothing on the standard output, and ends with 1

#### Scenario: A fault of another check keeps the recursion from being checked

- **WHEN** `main.pleand` holds `fn f(n: Int) -> Int { f(n) }`, and `catalog/tees.pleand` holds one of `let a: Int = "1"`, `let a = match true { true => 1 }`, `let a = missing` and `let a = @`
- **THEN** the command prints the one fault of `catalog/tees.pleand`, and none for `f(n)`

#### Scenario: Faults of the values in two files

- **WHEN** `catalog/tees.pleand` holds `let a = div(1, 0)`, `main.pleand` holds `let b = 9223372036854775807 + 1` on its first line and `manage shop { ..[("Tee", cafe24::Category { name: "A" })] }` on its second, and no file has a fault of its text, of a name, of a type or of the recursion
- **THEN** the command prints three faults of four lines each, with ` --> catalog/tees.pleand:1:9`, ` --> main.pleand:1:9` and ` --> main.pleand:2:17`, in that order, prints nothing on the standard output, and ends with 1

#### Scenario: A fault in a function that stands after another fault

- **WHEN** `main.pleand` holds `let a = f(1)` on its first line, `let b = div(2, 0)` on its second and `fn f(n: Int) -> Int { div(n, 0) }` on its third
- **THEN** the command prints two faults of four lines each, with ` --> main.pleand:2:9` and ` --> main.pleand:3:23`, in that order

#### Scenario: A fault of the recursion keeps the project from being evaluated

- **WHEN** `catalog/tees.pleand` holds `fn f(n: Int) -> Int { f(n) }`, and `main.pleand` holds `let a = div(1, 0)`
- **THEN** the command prints the one fault of `catalog/tees.pleand`, and none for `div(1, 0)`

#### Scenario: Faults of the references and of the environments

- **WHEN** the block of `main.pleand` holds on three lines an entry that refers to a thing that no entry holds, an entry that is equal to an earlier one, and an entry that refers to another thing that no entry holds, and an environment of `project.pleand` names no `records`
- **THEN** the command prints four faults of four lines each, the three of `main.pleand` in the order of their lines and then the one of `project.pleand`, prints nothing on the standard output, and ends with 1

#### Scenario: A fault of a value keeps the references and the environments from being checked

- **WHEN** `main.pleand` holds `let a = div(1, 0)` and an entry that refers to a thing that no entry holds, and `project.pleand` holds `environment develop { }`
- **THEN** the command prints the one fault at `div(1, 0)`

### Requirement: A `manage` block stands in `main.pleand`, and an `environment` block in `project.pleand`

In a file whose text has no fault, the command gives one fault, at the first item that stands in the wrong file: a `manage` block in a file other than `main.pleand` at the top of the project, an `environment` block in a file other than `project.pleand` at the top of the project, or an item of that `project.pleand` that is no `environment` block. The fault stands at the first word of the item. A `manage` block in that `project.pleand` gets the fault of an item that is no `environment` block.

#### Scenario: A `manage` block in a module

- **WHEN** `catalog/tees.pleand`, or `catalog/main.pleand`, holds `manage shop { }`
- **THEN** the command prints a fault at that `manage` that says that a `manage` block stands in `main.pleand` at the top of the project, and ends with 1

#### Scenario: An `environment` block outside `project.pleand`

- **WHEN** `main.pleand`, or `catalog/project.pleand`, holds `environment develop { }`
- **THEN** the command prints a fault at that `environment` that says that an `environment` block stands in `project.pleand` at the top of the project, and ends with 1

#### Scenario: A `let` in `project.pleand`

- **WHEN** `project.pleand` holds `let mall = "test-mall"` before its `environment` block
- **THEN** the command prints a fault at that `let` that says that `project.pleand` holds `environment` blocks alone, and ends with 1

#### Scenario: A `manage` block in `project.pleand`

- **WHEN** `project.pleand` holds `manage shop { }` after its `environment` block
- **THEN** the command prints a fault at that `manage` that says that `project.pleand` holds `environment` blocks alone, and ends with 1

#### Scenario: Two blocks in the wrong file

- **WHEN** `catalog/tees.pleand` holds two `manage` blocks
- **THEN** the command prints one fault for that file, at the first of the two

#### Scenario: A block in the wrong file after a fault of the text

- **WHEN** `catalog/tees.pleand` holds `manage shop { }` and after it `let a = @`
- **THEN** the command prints one fault for that file, at the `@`

### Requirement: Without a fault the command says what it checked and ends with 0

When nothing has a fault, the command prints one line on the standard output with the count of the files that it read, the count of the things that their `manage` blocks hold together, and the count of the migrations. It ends with 0.

#### Scenario: The example project

- **WHEN** `pleand check examples/shop` runs in the repository
- **THEN** the command prints `checked 2 files, which manage 5 things, and 2 migrations`, prints nothing on the error output, and ends with 0

#### Scenario: One file and one thing, and two blocks

- **WHEN** `pleand check` runs in a project that holds `project.pleand` alone, with an environment that names `records`, in one whose `main.pleand` manages one thing that one migration makes, and in one whose `main.pleand` holds two `manage` blocks of one thing each that two migrations make, where the environment names each target
- **THEN** the line of result is `checked 1 file, which manages 0 things, and 0 migrations`, `checked 2 files, which manage 1 thing, and 1 migration` and `checked 2 files, which manage 2 things, and 2 migrations`

### Requirement: Another command line prints the usage and ends with 2

`pleand` without a command, with a command that it does not know, with more than one argument after `check`, or with an argument after `check` that starts with `-`, prints on the error output the commands that it has, and ends with 2. What `generate` refuses is in the spec `generate-command`, and what `plan` refuses in the spec `plan-command`.

#### Scenario: No command

- **WHEN** `pleand` runs without an argument
- **THEN** it prints the usage on the error output, which names `check`, `generate` and `plan`, and ends with 2

#### Scenario: An unknown command

- **WHEN** `pleand migrate --env develop` runs
- **THEN** it prints on the error output that `migrate` is no command of this version, with the usage, and ends with 2

#### Scenario: Two folders, and an argument that starts with `-`

- **WHEN** `pleand check shop other` runs, or `pleand check --help`
- **THEN** it prints the usage on the error output and ends with 2

### Requirement: The command ends with a status of its own, however deep the text of a file is nested

A text that is nested deeper than the spec `text-of-a-file` allows is one fault of its file, whatever its length, and the command ends with 1 and by no signal of the system.

#### Scenario: A row and a nesting of 200,000 parts

- **WHEN** `main.pleand` holds a line `let b = 1` after a line that is one of: `let a = b` and 200,000 times ` + b`; `let a = b` and 200,000 times `.x`; `let a = b` and 200,000 times `()`; `let a = b` and 200,000 times `.m()`; `let a =`, 200,000 times `(`, `1` and 200,000 times `)`; and `let a =`, 200,000 times `!`, and `b`
- **THEN** the command prints one fault, of four lines, that says that the text is nested too deep, with ` --> main.pleand:1:`, and ends with 1

#### Scenario: A file that is long and not deep

- **WHEN** `main.pleand` holds `let a = [`, 200,000 times `1,` and `]`
- **THEN** the command prints its line of result and ends with 0

### Requirement: The command ends with a status of its own, however large the types of a project are

No row of items and no size of a type makes the command end by a signal of the system, or take a time that doubles with each line.

#### Scenario: A type that doubles with each line

- **WHEN** `main.pleand` holds `let a0 = (1, 1)`, for each number from 1 to 100 a line such as `let a1 = (a0, a0)`, in which each tuple holds the value of the line before twice, and `let same = a100 == a100`
- **THEN** the command prints its line of result and ends with 0

#### Scenario: A fault that names such a type

- **WHEN** `main.pleand` holds the lines of the scenario before and `let b: Int = a100`
- **THEN** the command prints one fault, of four lines, at `a100`, whose first line has less than 1,000 characters, and ends with 1

#### Scenario: 10,000 items that each name the next

- **WHEN** `main.pleand` holds 10,000 lines such as `let a0 = a1`, and `let a10000 = 1` after them
- **THEN** the command prints its line of result and ends with 0

#### Scenario: 10,000 types that each hold the next

- **WHEN** `main.pleand` holds 10,000 lines such as `struct A0 { next: A1 }`, `struct A10000 { last: Int }` after them, and `fn same(one: A0, other: A0) -> Bool { one == other }`
- **THEN** the command prints its line of result and ends with 0

### Requirement: The command ends with a status of its own, however much a project computes

No value, however deep it is or however large it would be, and no recursion makes the command end by a signal of the system.

#### Scenario: A project that asks for too much

- **WHEN** `main.pleand` holds `let a = range(1, 9000000000000000000)`
- **THEN** the command prints one fault, of four lines, with ` --> main.pleand:1:9`, and ends with 1

#### Scenario: A value of 1,000,000 levels, and a recursion of 1,000,000 calls

- **WHEN** `main.pleand` holds `struct Link { next: Option<Link> }`, `let chain = range(0, 1000000).fold(Link { }, |link, n| Link { next: Some(link) })`, and one of two: `let other = range(0, 1000000).fold(Link { }, |link, n| Link { next: Some(link) })` and `let same = chain == other`; or `fn depth(link: Link) -> Int { match link.next { None => 0, Some(next) => 1 + depth(next) } }` and `let deep = depth(chain)`
- **THEN** the command prints its line of result and ends with 0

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
