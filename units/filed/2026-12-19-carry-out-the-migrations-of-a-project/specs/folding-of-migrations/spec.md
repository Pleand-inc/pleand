# folding-of-migrations

## ADDED Requirements

### Requirement: A step starts from what each thing has

A run that was cut leaves things that have the state of the end of its step while the others do not. Planned from there, a thing that is ahead gets what leads from its own state to the end of the step, and nothing when it is there already. A thing that was deleted is not made again, and one that was made is not made twice. No step ends before a thing that is ahead.

#### Scenario: A step of which a part was carried out

- **WHEN** a step makes three products and deletes a fourth one, the first product was made and the fourth one was deleted before the cut, and no migration was added
- **THEN** what is left is the making of the second and of the third product

#### Scenario: A migration that was added after the cut

- **WHEN** a step changes the `price` of two products from `1` to `2`, the first was changed before the cut, and a further migration changes both from `2` to `3`
- **THEN** there is one step, that changes the first from `2` to `3` and the second from `1` to `3`

#### Scenario: A thing that is ahead of where folding divides

- **WHEN** folding divides after the second migration, and the records hold a product that the third one makes, as made
- **THEN** the step goes up to the third migration, and does not make the product again

#### Scenario: Every short history of small states with cuts

- **WHEN** each history of the scenario "Every short history of small states" is carried out with a cut after each number of operations up to three and with each number of its migrations in the folder, the histories of two migrations with a second cut of the same kind, and then to its end
- **THEN** the service and the managed things are as after the migrations one by one, and no step ends before a thing that is ahead

## MODIFIED Requirements

### Requirement: The operations of a step stand in the order of one migration

After the renames comes what is made, then what is changed and then what is deleted. A thing is made after each thing that it refers to, changed after each changed thing that it refers to, directly or through others, and deleted after each thing that referred to it was deleted or changed. What none of this puts in an order stands in the order in which the migrations of the step first name it. A step of one migration that `pleand generate` wrote has the operations of its file, in their order.

#### Scenario: A product that gets a later category

- **WHEN** one migration makes a product, the next one makes a category and puts the product into it, and a third one makes another category, moves the product there and deletes the first category
- **THEN** the step makes the other category and then the product in it, and nothing else

#### Scenario: A category that is replaced over three migrations

- **WHEN** the category `shop.old` with the category `shop.part` in it and two products of `shop.part` were there, one migration changes the `price` of the second product, the next one makes `shop.new` and moves both products there, and a third one deletes `shop.part` and `shop.old`
- **THEN** the step makes `shop.new`, changes the second product, changes the first one, deletes `shop.part` and deletes `shop.old`

#### Scenario: A category that moves below one that was below it, through one that stays

- **WHEN** `shop.low` is in `shop.top` and `shop.middle` is in `shop.low`, one migration changes the name of `shop.top`, and the next one takes `shop.low` out of `shop.top` and puts `shop.top` into `shop.middle`
- **THEN** the step changes `shop.low` first and `shop.top` after it, and has no operation for `shop.middle`

#### Scenario: Things that are free of each other

- **WHEN** one migration makes the product `shop.z`, and the next one makes the product `shop.a`
- **THEN** the step makes `shop.z` and then `shop.a`

#### Scenario: Each migration of the short histories by itself

- **WHEN** each migration of the histories of "Every short history of small states" is a step by itself
- **THEN** the step has the operations of its file, in their order

### Requirement: Migrations are divided into steps where folding would give another state

Two things divide. One is a thing that was there at the start of a step and is deleted in it, when another thing has at the end the address that it had at the start. The other is a field that is not managed at the end, of a thing that is there at the end, when the last value that the field had in the step is another one than at the start. A step takes one migration at least, and goes up to the last one after which neither is the case. The next step begins after it.

#### Scenario: An address that gets another thing

- **WHEN** the product `shop.sale` was there, one migration deletes it, and the next one makes a product with the same fields at `shop.sale`
- **THEN** there are two steps, the first deletes the product and the second makes one

#### Scenario: An address that gets another thing in one migration that a person wrote

- **WHEN** a person wrote a migration with a `sum` that fits, which deletes the product `shop.sale` and makes another one at that address, and the next migration changes the `price` of the second one
- **THEN** the plan has two steps, the first with the making and the deletion and the second with the change

#### Scenario: An address that gets another thing and is left again

- **WHEN** the same two migrations are followed by a third one that deletes `shop.sale`
- **THEN** there is one step, that deletes the product that was there

#### Scenario: An address that gets another thing after its thing was renamed

- **WHEN** the product `shop.a` was there and is renamed to `shop.b`, the next migration deletes it, and a third one makes a product at `shop.b`
- **THEN** there is one step, that makes `shop.b` and deletes `shop.a`, and when the third one makes it at `shop.a`, there are two steps

#### Scenario: An address whose first thing was made in the same step

- **WHEN** nothing was at `shop.sale`, one migration makes a product there, the next one deletes it, and a third one makes a category there
- **THEN** there is one step, that makes the category

#### Scenario: A field that was written and is no longer managed

- **WHEN** one migration changes the `stock` of a product from `unmanaged` to `40`, and the next one from `40` to `unmanaged`
- **THEN** there are two steps, one for each of the changes

#### Scenario: A field that is made with a thing and is no longer managed

- **WHEN** one migration makes a product with the `stock` `40`, and the next one changes the `stock` from `40` to `unmanaged`
- **THEN** there are two steps, the first makes the product with the `stock` and the second stops managing it

#### Scenario: A field that is no longer managed and was not written

- **WHEN** the `stock` of a product was `40` at the start, one migration changes its `price` and the next one its `stock` from `40` to `unmanaged`
- **THEN** there is one step, with one change of both fields

#### Scenario: A field that is written, and whose value or thing does not stay

- **WHEN** one migration changes the `stock` of a product from `40` to `50`, and the next ones do one of these: change it back to `40` and then to `unmanaged`, change it to `unmanaged` and then from `unmanaged` to `60`, and change it to `unmanaged` and then delete the product
- **THEN** there is one step for each, that changes the `stock` from `40` to `unmanaged`, changes it from `40` to `60`, and deletes the product with the `stock` `40`
