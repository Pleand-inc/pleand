## ADDED Requirements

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
