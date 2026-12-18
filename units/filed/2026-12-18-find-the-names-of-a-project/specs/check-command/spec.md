# Spec Delta

## MODIFIED Requirements

### Requirement: The command prints the fault of each file and ends with 1 when a file has one

For each file whose text has a fault, the command prints that fault on the error output, in the form that the spec `text-of-a-file` gives, with the path of the file from the folder of the project as its file. A file or a folder that cannot be read is a fault of its own, with the reason that the system gives. A fault of one file does not keep the others from being read. When no file has a fault of those kinds or of the place of an item, the command checks the names of the project as the spec `names-of-a-project` says, and prints each fault of a name in the same form: the files in the order of their paths, and in one file a fault without a place first and the others in the order of their places. When a file has a fault the command prints no line of result and ends with 1.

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

### Requirement: Without a fault the command says what it checked and ends with 0

When no file has a fault, the command prints one line on the standard output with the count of the files that it read and the words that their text and their names were checked, and that their types, their recursion and their references were not. It ends with 0.

#### Scenario: The example project

- **WHEN** `pleand check examples/shop` runs in the repository
- **THEN** the command prints `checked the text and the names of 2 files; their types, their recursion and their references were not checked`, prints nothing on the error output, and ends with 0
