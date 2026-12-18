## MODIFIED Requirements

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

### Requirement: Without a fault the command says what it checked and ends with 0

When no file has a fault, the command prints one line on the standard output with the count of the files that it read, the words that their text, their names, their types, their recursion, their values, their references and their environments were checked, the count of the things that their `manage` blocks hold together, and that their migrations were not checked. It ends with 0.

#### Scenario: The example project

- **WHEN** `pleand check examples/shop` runs in the repository
- **THEN** the command prints `checked the text, the names, the types, the recursion, the values, the references and the environments of 2 files, which manage 5 things; their migrations were not checked`, prints nothing on the error output, and ends with 0

#### Scenario: One file and one thing, and two blocks

- **WHEN** `pleand check` runs in a project that holds `project.pleand` alone, with an environment that names `records`, in one whose `main.pleand` manages one thing, and in one whose `main.pleand` holds two `manage` blocks of one thing each, where the environment names each target
- **THEN** the line of result holds `of 1 file, which manages 0 things`, `of 2 files, which manage 1 thing` and `of 2 files, which manage 2 things`
