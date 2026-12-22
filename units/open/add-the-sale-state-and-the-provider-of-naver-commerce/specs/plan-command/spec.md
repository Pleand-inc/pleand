## MODIFIED Requirements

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
