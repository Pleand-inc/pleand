## MODIFIED Requirements

### Requirement: The records hold each thing as it was last written

A thing has one row, with its address, its provider, its type, its fields, what the service gave to it, whether it is there, and the migration whose state it has. A field holds the value that was sent: a text, a number, or `true` or `false` as JSON has them, for a reference what the service gave to the thing that it refers to, and for a secret its name. A field that is not managed, or no longer, is left out. The row of a deleted thing stays and says that it is gone.

#### Scenario: A product in a category

- **WHEN** a run carries out both migrations of the example project together, and the service gives the number `28` to `shop.tops`
- **THEN** a query of the database finds one row of `shop.shirt`, which is there, with the provider `cafe24`, the type `Product`, the migration `0002_tees`, the number that the service gave, and the fields `name` `"기본 셔츠"`, `price` `13000` and `category` `{"number": 28}`, and neither `display` nor `selling`, which the product leaves out

#### Scenario: A thing that is renamed, changed and deleted

- **WHEN** runs rename a product, change its price and stop managing its `stock`, and delete it
- **THEN** one row has the new address after the first, the new price and no `stock` after the second, and says after the third that the thing is gone

#### Scenario: A secret in a field

- **WHEN** a thing has a field `secret("KEY")`, and the variable `KEY` holds `hidden`
- **THEN** its row holds the name `KEY`, and no table of the schema holds `hidden`

#### Scenario: A product that is shown and not sold

- **WHEN** a run makes a product with `display: true` and `selling: false`
- **THEN** a query of the database finds in the fields of its row `display` with `true` and `selling` with `false`, each as a boolean of JSON and not as a text

### Requirement: A target stays the account that the records know

The records hold each target with the provider, the type and the fields with which it was first used, and for a secret its name. When the environment names another provider or another type for it, another value of a field, a field that the records do not hold, or lacks one that they hold, the records are refused, and the message names the target, what differs and both sides. The name of a secret may change, and the records hold the new one from the next step that uses the target.

#### Scenario: Another account under the same name

- **WHEN** the records hold things of the target `shop` with the provider `one`, the type `Shop` and the `mall` `first`, and the environment names for `shop` another provider, another type, the `mall` `second`, the same `mall` with a `number` beside it, or no `mall`
- **THEN** each of the five is refused with a message that names `shop`, what differs and both sides

#### Scenario: A secret with another name

- **WHEN** the environment names `secret("NEW_APP")` where the records hold `APP`, and a run carries out a migration with things of that target
- **THEN** the run goes on, and the records hold `NEW_APP`

#### Scenario: A secret with another name, and a run without a step of its target

- **WHEN** the environment names `secret("NEW_APP")` for the target `shop` where the records hold `APP`, and a run carries out a migration with things of another target alone
- **THEN** the run ends well, and the records hold `APP` for `shop`

#### Scenario: A `Bool` in a target

- **WHEN** the records hold the target `shop` with a field `is_test` that is `false`, and the environment names `true` for it, and then `false` again
- **THEN** the first is refused with a message that names `shop`, `is_test`, `false` and `true`, and the second is taken

### Requirement: The records hold each value that was written over

The table `pleand.kept` has one row for each value that a change wrote over, and one for each thing that was deleted. A row holds the thing as `pleand.things` knows it, with the address that it had then, the field, the value, whether the tool had written that value, the migration whose state the request gave, and the time of the request. A value counts as written by the tool when it is the one that the tool had last written. The row of a deleted thing names no field, and counts as written by the tool when each managed field has that value. Rows are only added: no run changes one or takes one out. A value stands in the form that it has in `pleand.things`.

#### Scenario: The history of a price

- **WHEN** runs with `Revert` make a product with the price `1`, change it to `2`, write `2` back after a person had set `5`, and delete the product
- **THEN** a query of `pleand.kept` for that product finds in the order of their time three rows: the field `price` with `1` of the tool and the second migration, the field `price` with `5` that the tool had not written and the second migration, and no field with the whole product and the migration of the deletion

#### Scenario: A reference and an empty field

- **WHEN** a product moves from the category with the number `28` to another one, and its `stock`, which the service had left empty, gets `4`
- **THEN** the kept values are `{"number": 28}` and `null`

#### Scenario: A thing that was renamed

- **WHEN** a product gets another price, is renamed, and gets another price again
- **THEN** both values are found by the making of the product, the first with its old address and the second with the new one

#### Scenario: Two deleted products, of which a person changed one

- **WHEN** the tool wrote the `price` `12000` and `selling` `true` for two products, a person set `selling` to `false` for the second one in the service, and a run deletes both
- **THEN** `pleand.kept` has one row for each deletion, which names no field, and the row of the first product says that the tool had written it, and the one of the second product that it had not

#### Scenario: A sale that a person stopped, and a run that was cut

- **WHEN** the tool wrote `selling` `true`, a person set it to `false` in the service, a run with `Revert` is cut after it wrote its change into the records and before the service got it, and the next run with `Revert` ends well
- **THEN** the service has `true`, the row of the product holds `true`, and `pleand.kept` has one row of that product, with the field `selling` and the value `false`, a boolean of JSON, that the tool had not written
