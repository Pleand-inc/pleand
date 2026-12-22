# project-in-memory

## Purpose

What a program gets that holds the texts of a project in memory and has no folder for them: the faults, the managed things, the files of the next migration and the plan after a migration, as the commands give them. In this spec the library is the crate `pleand-project`. How a JavaScript program calls it, and the shape of the data there, is in the spec `module-for-javascript`.

## Requirements

### Requirement: A project is given as texts with their paths

The library takes each file as its text and its path from the folder of the project, with `/` between the parts of the path. It takes them as a map from the path to the text, so a path has one text. It looks at the texts that `pleand check` would read if they stood at those paths: those whose path ends with `.pleand`, but for the ones below `migrations` at the top and the ones below a folder whose name starts with `.`; and of `migrations` at the top the files right in it that are named `snapshot`, `sum` or end with `.migration`. It looks at no other text.

#### Scenario: Texts that the command would not read

- **WHEN** the texts of `examples/shop` are given, and beside them `notes.txt`, `migrations/README.md`, `migrations/old.pleand`, `migrations/old/0001_first.migration` and `.cache/copy.pleand`, each with the text `@`
- **THEN** each answer is the one without those five

#### Scenario: A folder `migrations` that is not at the top

- **WHEN** the texts of `examples/shop` are given, and beside them `catalog/migrations/sale.pleand` with the text `@`
- **THEN** there is one fault, of `catalog/migrations/sale.pleand`

#### Scenario: The files of `migrations` that the command reads

- **WHEN** the next migration is asked for the texts of `examples/shop` with another price in `migrations/0001_first.migration`, with another price in `migrations/snapshot`, and without `migrations/sum`
- **THEN** each gives one fault, of `migrations/0001_first.migration`, of `migrations/snapshot` and of `migrations/sum`

### Requirement: The files stand in the order of their paths, however they are given

Two paths are compared part by part, as the command compares them.

#### Scenario: A file and a folder of one name

- **WHEN** `main.pleand`, `catalog.pleand` and `catalog/tees.pleand` each hold `let a = @`, and are given in each of their orders
- **THEN** there are three faults, of `catalog/tees.pleand`, `catalog.pleand` and `main.pleand`, in that order

#### Scenario: A capital letter, a sign and a letter outside ASCII

- **WHEN** `나.pleand`, `a.pleand`, `a-b.pleand` and `B.pleand` each hold `let a = @`
- **THEN** there are four faults, of `B.pleand`, `a-b.pleand`, `a.pleand` and `나.pleand`, in that order, as `pleand generate` prints them for the same files

### Requirement: A path that no file of a folder has is a fault

A path with an empty part, or with the part `.` or `..`, is a fault of that path without a place, whatever its ending. It stands among the faults of the texts, so no later check is made.

#### Scenario: Each such path

- **WHEN** the texts of `examples/shop` are given, and beside them one with the path `./main.pleand`, `/main.pleand`, `catalog//tees.pleand`, `../main.pleand`, `catalog/../notes.txt` or the empty path
- **THEN** there is one fault, whose file is that path and which has no place, and no thing

#### Scenario: Such a path beside faults of the texts and a fault of a name

- **WHEN** `bags.pleand` and `main.pleand` each hold `let a = @`, `tees.pleand` holds `let b = lost`, and a text has the path `catalog//tees.pleand`
- **THEN** there are three faults, of `bags.pleand`, `catalog//tees.pleand` and `main.pleand`, in that order, and none for `lost`

### Requirement: Texts without `project.pleand` are one fault

The fault is of the file `project.pleand`, has no place and says that the project holds no such file. Nothing else is checked.

#### Scenario: A project without it, and no text at all

- **WHEN** `main.pleand` is given alone with the text `@`, `catalog/project.pleand` is given alone, or no text is given
- **THEN** there is that one fault

### Requirement: The faults are those of the command, as data

For the things and for the next migration the library gives each fault that `pleand generate` prints for the same files, and for a plan each one that `pleand plan --after` prints, in the same order. A fault holds its file, its place when it has one, and its message. The place is the line and the column that the command prints, and the message is what the command prints after `error: `.

#### Scenario: A fault of each check

- **WHEN** a project has one of these and no other fault: a `@` in a text; a `manage` block in a module; a name that means nothing; a value of another type than its place; a recursion that may not end; a division by zero; a reference that finds no entry; an environment that lacks the target of a block; a digit of a migration that was changed; a line of the snapshot that is no thing while `sum` fits; and a category at the address where the snapshot holds a product, and its things and its next migration are asked for
- **THEN** each of the two answers is one fault, whose file, place and message are those that `pleand generate --name next` prints for the same files in a folder

#### Scenario: Several faults, and one that a check before it hides

- **WHEN** `catalog/tees.pleand` holds `let a = missing` on its first line and `let b = gone` on its second, `main.pleand` holds `let c = lost` and `let d: Int = "1"`, and the things and the next migration are asked for
- **THEN** each of the two answers is three faults, at 1:9 and 2:9 of `catalog/tees.pleand` and at 1:9 of `main.pleand`, in that order, and none for `"1"`

#### Scenario: Faults that only a plan has

- **WHEN** a plan is asked for texts whose price no migration holds, for texts in which `sum` fits and the second migration changes a thing that no migration made, and for texts in which `sum` fits and the snapshot and `main.pleand` have another price than the migrations give
- **THEN** each gives the one fault that `pleand plan --after nothing` prints: of `migrations/snapshot` without a place, of that operation in the second migration with its place, and of `migrations/snapshot` without a place

### Requirement: Without a fault the library gives the managed things

Each thing has its address, its provider, its type and the fields that the state writes, each with its value. A field that is left out is not among them. A reference is the address of its thing.

#### Scenario: The example project

- **WHEN** the things of the texts of `examples/shop` are asked for
- **THEN** there are `shop.tops`, `shop.shirt`, `shop.tee_S`, `shop.tee_M` and `shop.tee_L`, and `shop.shirt` is a `Product` of `cafe24` with the `code` `SHIRT`, the `name` `기본 셔츠`, the `price` `13000` and the `category` `shop.tops`, and without a `stock`

#### Scenario: A project without a thing

- **WHEN** the texts hold a `project.pleand` without a fault and nothing else
- **THEN** there is no fault and no thing

### Requirement: A state that no migration holds gives its things

`pleand check` refuses such a state, because it is asked whether a project is finished. A program asks for the things of a state before it makes the migration of it, so this is no fault there.

#### Scenario: A price that was changed

- **WHEN** the things are asked for the texts of `examples/shop` with the price `14000` for `shirt`, and for its texts without those of `migrations`
- **THEN** there is no fault, and the price of `shop.shirt` is `14000` in the first and `13000` in the second

### Requirement: The library gives the files of the next migration

From a name and the answers on renames and deletions it gives the name of the migration with its number, and the paths and the texts of the three files that `pleand generate` would write for the same files and the same answers. It changes nothing of what it was given.

#### Scenario: The migrations of the example project

- **WHEN** the texts of `examples/shop` are given as they were before its second migration, with the state of now and the name `tees`
- **THEN** the migration is `0002_tees`, and the three files are `migrations/0002_tees.migration`, `migrations/snapshot` and `migrations/sum`, each with the text that `examples/shop` holds, byte for byte, and the texts that were given are as they were

#### Scenario: The files put beside the texts

- **WHEN** the three files of a next migration are put among the texts that they were made from, and take the place of the ones with their paths
- **THEN** a next migration of these texts has nothing to write, and the plan after the migration before has the operations of the new one

#### Scenario: A rename and a deletion that are answered

- **WHEN** `shop.tops` is gone and the equal `shop.top_wear` is new, `shop.shirt` is gone, and the answers are the name `wear`, the rename of `shop.tops` to `shop.top_wear` and an agreement to the deletions
- **THEN** the migration holds one `rename` and one `delete`

#### Scenario: One rename, and no other

- **WHEN** two things are gone, an equal one is new for each, and the answers are the name `wear`, the rename of `shop.tops` to `shop.top_wear`, that there is no other rename, and an agreement to the deletions
- **THEN** the migration renames `shop.tops`, and makes and deletes a thing for the other pair

### Requirement: What keeps a migration from being made is told as data

When nothing differs, the library says so, with a name and without one. When answers are missing, it gives each one: whether the name is missing, each pair that may be a rename, and each address that would be deleted. When a rename cannot be one, it gives each such pair with the reason that the command prints. In each of these cases there are no files. The library tells the first of these that holds, and it alone, in the order of `pleand generate`: a fault of the project, a rename that cannot be one, that nothing differs, and the answers that are missing.

#### Scenario: Nothing differs

- **WHEN** the next migration of `examples/shop` is asked for with the name `again` and without a name
- **THEN** both say that nothing differs, and there are no files

#### Scenario: All answers are missing

- **WHEN** `shop.tops` is gone, the equal `shop.top_wear` is new, `shop.shirt` is gone, and no answer is given
- **THEN** the name is missing, the one pair is `shop.tops` with `shop.top_wear`, and the one address that would be deleted is `shop.shirt`, and there are no files

#### Scenario: The name alone is missing

- **WHEN** one price differs, and no answer is given
- **THEN** the name is missing, and there is no pair and no address

#### Scenario: Twelve deletions

- **WHEN** 12 things are gone, and the name `less` is given
- **THEN** all 12 addresses are given, and the name is not missing

#### Scenario: Twelve pairs that may be a rename

- **WHEN** 12 things are gone, an equal one is new for each, and the name `more` is given
- **THEN** all 12 pairs are given, and there is no address that would be deleted

#### Scenario: A rename that is refused

- **WHEN** for the texts of `examples/shop` the renames of `shop.shirt`, which stays, to `shop.top_wear` and of `shop.cap`, which no migration made, to `shop.hat` are given together, and each case of the scenario "Pairs that cannot be a rename" of the spec `migrations-of-a-project` is given by itself
- **THEN** the first gives both pairs, with the reasons that the project still manages `shop.shirt` and that no migration made `shop.cap`, each other one gives the pair that is refused with the reason that `pleand generate` prints, and there are no files

#### Scenario: A rename that is refused, beside missing answers and beside a fault

- **WHEN** `shop.tops` is gone, the equal `shop.top_wear` is new, and the rename of `shop.shirt`, which stays, to `shop.top_wear` is the one answer, once with these texts and once with `let a = missing` in `main.pleand` too
- **THEN** the first gives that pair with its reason and no answer that is missing, and the second gives the one fault at `missing` and no pair

### Requirement: A name and an address of an answer have the form that a file gives them

A name of a migration that no value could have in a file of the state, and an address that is not two such names with `.` between them, are refused before the project is looked at. The refusal names what was given.

#### Scenario: Names and addresses of another form

- **WHEN** the name is `Tees`, `my-tees`, `match`, `../tees` or empty, or an address of a rename is `shop`, `shop.Tops` or `shop.a.b`
- **THEN** each is refused, also when the project has a fault, the refusal names that name or that address, and there are no files

### Requirement: The library gives the plan after a migration

It gives the names of the migrations after the named one, or of all of them when none is named, the count of their operations, and the operations that are left after folding, as the spec `folding-of-migrations` says and in the order in which `pleand plan --after` prints them. Each operation has its kind, its address, the type of its thing, and whether it is sent. A making has the fields of the thing, and a deletion those that the thing had. A change has for each field that differs the value before and the value after, where a side that is not managed has no value. A rename has the address before too, and its own address is the new one.

#### Scenario: An environment that has the first migration

- **WHEN** the plan after `0001_first` is asked for the texts of `examples/shop`
- **THEN** it holds the migration `0002_tees`, the count 4, and four operations of the type `Product` that are sent, in this order: the makings of `shop.tee_S`, `shop.tee_M` and `shop.tee_L` with their fields, and the change of the `price` of `shop.shirt` from `12000` to `13000`

#### Scenario: A new environment

- **WHEN** the plan is asked for the texts of `examples/shop` without a named migration
- **THEN** it holds both migrations, the count 6 and five makings, and `shop.shirt` has the `price` `13000`

#### Scenario: An operation of each kind

- **WHEN** a migration after the named one renames the category `shop.a` to `shop.b`, makes the product `shop.c`, stops managing the `stock` `40` of `shop.d`, changes the `price` of `shop.e` and begins to manage its `stock`, and deletes the category `shop.f`, in this order
- **THEN** there are five operations, in that order: the rename has the address `shop.b` and the address before `shop.a` and is not sent; the making is sent and has the fields of its thing; the change of `shop.d` has `40` before and nothing after and is not sent; the change of `shop.e` is sent, and its `stock` has nothing before; the deletion is sent and has the fields of its thing; and the rename and the deletion have the type `Category` and the others `Product`

#### Scenario: Nothing after the last migration

- **WHEN** the plan after `0002_tees` is asked for the texts of `examples/shop`
- **THEN** it holds no migration, the count 0 and no operation

#### Scenario: A change that a later migration takes back

- **WHEN** two migrations after the named one change a price and change it back
- **THEN** the plan holds the two migrations, the count 2 and no operation

### Requirement: A migration that the texts do not hold is told with the last one

When no migration has the name after which a plan is asked for, there is no plan. The library says so, and gives the name of the last migration when there is one.

#### Scenario: A name that no migration has

- **WHEN** the plan after `0003_price` is asked for the texts of `examples/shop`, and the plan after `0001_first` for a project without a migration and without a thing
- **THEN** both give no plan and say that there is no such migration, the first with `0002_tees` as the last one and the second with none

### Requirement: The library reads nothing but what it is given

It reads no file, no folder, no variable of the process, no clock and no database, and writes none of them. It writes nothing to the output and the error output of the process, a fault neither. It keeps nothing from one call to the next, so the same texts give the same answer.

#### Scenario: Variables and a folder beside the program

- **WHEN** a program asks for the things, the next migration and the plan of `examples/shop` with a changed price, once in an empty folder without the variables that its secrets name, and once, a second or more later, in a folder that holds another project and with those variables set, the ones of the records to the address of a port that counts connections
- **THEN** the answers are the same, none holds the value of a variable, both folders and the variables are as they were, and no connection was made

#### Scenario: A program that prints nothing itself

- **WHEN** a program that prints nothing asks for the things, the next migration and the plan of `examples/shop`, and of a project whose `main.pleand` holds `let a = missing`
- **THEN** the output and the error output of its process are empty

#### Scenario: Two projects one after the other

- **WHEN** one process asks for the things of one project, then of one with a fault, and then of the first one again
- **THEN** the first and the third answer are the same
