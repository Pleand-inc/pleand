# folding-of-migrations

## Purpose

Which operations are left when several migrations are carried out together, so that a target ends in the state that each of them by itself would give, with fewer operations.

## Requirements

### Requirement: A thing gets one operation in a step

A step is a row of migrations that are folded together. Its operations lead from the state before its first migration to the state after its last one. A thing that is made in the step is made once, with the fields that it has at the end. A thing that was there before is changed once, from the values at the start to the values at the end. A field with the same value at both is no part of the change, and a thing without another field gets no operation. A thing that is made and deleted in the step gets no operation. A thing that was there and is deleted is deleted with the fields that it had at the start.

#### Scenario: A thing that is made and then changed, renamed or deleted

- **WHEN** one migration makes three products, and the next one changes the price of the first, renames the second and deletes the third
- **THEN** the step makes the first with the new price and the second at its new address, and nothing else

#### Scenario: A thing that was there and is changed more than once

- **WHEN** a product was there with the `price` `1` and without a `stock`, and migrations change the price to `2` and then to `3`, and then begin to manage the `stock` with `40`
- **THEN** the step changes the `price` from `1` to `3` and the `stock` from `unmanaged` to `40`, in one operation

#### Scenario: A change that is taken back

- **WHEN** a migration changes the `price` from `1` to `2`, and the next one changes it from `2` to `1`
- **THEN** the step has no operation, and when the second one also changes the `stock` from `40` to `41`, the step changes the `stock` alone

#### Scenario: A thing that was there and is changed and then deleted

- **WHEN** a product was there with the `price` `1`, and migrations change the price to `2` and then delete the product
- **THEN** the step deletes it with the `price` `1`, and nothing else

#### Scenario: A sale that is stopped and opened again

- **WHEN** a product was there with `selling` `true`, one migration changes it to `false`, and the next one changes it back to `true`
- **THEN** the step has no operation, and when the first one also changes `display` from `unmanaged` to `false`, the step changes `display` alone

### Requirement: The renames of a step are carried out at once

A thing that was there and has another address at the end is renamed once, from the address at the start to the one at the end. The renames come first, in the order of the addresses at the start, and every other operation names the addresses at the end. A thing that is deleted is not renamed, and every operation names it by its address at the start.

#### Scenario: A thing that is renamed twice

- **WHEN** a category is renamed from `shop.a` to `shop.b` and then to `shop.c`, and a product that refers to it is changed after that
- **THEN** the step renames `shop.a` to `shop.c` and changes the product, and the reference to the category is no change

#### Scenario: Two things that change their names

- **WHEN** migrations rename `shop.a` to `shop.t`, `shop.b` to `shop.a`, and `shop.t` to `shop.b`
- **THEN** the step renames `shop.a` to `shop.b` and then `shop.b` to `shop.a`

#### Scenario: A renamed thing that is changed, and a new thing that refers to it

- **WHEN** one migration changes the `name` of the category `shop.b`, and the next one renames it to `shop.a` and makes a product of that category
- **THEN** the step renames `shop.b` to `shop.a`, makes the product with the `category` `shop.a`, and changes the `name` of `shop.a`, in that order

#### Scenario: A thing that is renamed and then deleted

- **WHEN** a product is renamed from `shop.a` to `shop.b`, and the next migration deletes `shop.b`
- **THEN** the step deletes `shop.a`, and nothing else

#### Scenario: A thing that leaves a category that is renamed and then deleted

- **WHEN** the category `shop.a` is renamed to `shop.b`, and the next migration moves a product from `shop.b` to the category `shop.new` and deletes `shop.b`
- **THEN** the step changes the `category` of the product from `shop.a` to `shop.new` and deletes `shop.a`

#### Scenario: A new thing at an address that was left

- **WHEN** a product is renamed from `shop.a` to `shop.b`, and the next migration makes a category at `shop.a`
- **THEN** there is one step, that renames the product and makes the category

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

### Requirement: A folded row of migrations gives the state that they give one by one

The things, their fields and the values that a service keeps of fields that are no longer managed are the same. After every operation each reference names a thing that is there, and no thing refers to itself through others. No row gets more operations by being folded.

#### Scenario: Every short history of small states

- **WHEN** each history of two migrations over two addresses whose things have a number or none and one another as parent or not, each of two migrations over three addresses whose things have one of the others as parent or none, each of three migrations over two addresses whose things have a number or none, and each of four migrations over three addresses whose things have no field, with every choice of renames, is carried out one by one and folded
- **THEN** both give the same state of the service and of the managed things, each state between is one in which every reference names a thing that is there and no thing refers to itself through others, and the folded one has no more operations, and no more of those that are sent

### Requirement: Migrations are folded whatever their count

No count of migrations, no count of things and no depth of references ends the program.

#### Scenario: 100,000 things in ten migrations

- **WHEN** ten migrations each change the price of the same 100,000 products
- **THEN** there is one step with 100,000 changes, each from the first to the last price

#### Scenario: 10,000 migrations

- **WHEN** 10,000 migrations each change the price of one product
- **THEN** there is one step with one change

#### Scenario: 100,000 categories, each in the one before it

- **WHEN** one migration makes 100,000 categories of which each is the `parent` of the next, the next one changes the `name` of each, and a third one deletes them all
- **THEN** the first two give one step with 100,000 makings, the last two one step with 100,000 deletions, and all three one step without an operation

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
