# migrations-of-a-project

## Purpose

Which operations lead from the state after the last migration to the state that a person wrote, so that carrying them out gives the written state.

## Requirements

### Requirement: The operations are the difference between two states by address

The state before is the one that the snapshot holds, and is empty without a snapshot. A thing whose address is new is made, a thing whose address is gone is deleted, and a thing whose address stays is changed in the fields that differ and in no other. The order of the entries in `main.pleand`, and the way in which a value was computed, make no difference.

#### Scenario: The first migration

- **WHEN** there is no snapshot, and the project manages the category `shop.tops` and the product `shop.shirt` of that category
- **THEN** the operations make `shop.tops` with its fields and then `shop.shirt` with its fields, whose `category` is `shop.tops`

#### Scenario: A change, a thing that is new and a thing that is gone

- **WHEN** the snapshot holds the products `shop.a`, `shop.b` and `shop.c`, and the project manages `shop.a` with another `price`, `shop.b` as it was, and `shop.d`, a product with another `code` than `shop.c`
- **THEN** the operations make `shop.d`, change the `price` of `shop.a` and no other field, and delete `shop.c` with the fields that the snapshot holds

#### Scenario: The same things in another order, computed in another way

- **WHEN** the project manages the things of the snapshot in another order, and one that was written out comes from a function now
- **THEN** there is no operation

### Requirement: A change gives the value before and the value after

A field that the state before did not write, or that the written state leaves out, has the word `unmanaged` on that side. The fields stand in the order in which the type of the provider has them.

#### Scenario: A field that is changed, one that starts to be managed and one that stops

- **WHEN** the snapshot holds a product with the `price` `12000` and the `category` `shop.tops`, and the project writes the `price` `13000` and the `stock` `40` and no `category`
- **THEN** the operation changes `price` from `12000` to `13000`, `category` from `shop.tops` to `unmanaged`, and `stock` from `unmanaged` to `40`, in that order

#### Scenario: A sale state that is changed, one that starts to be managed and one that stops

- **WHEN** the snapshot holds five products, one with `selling` `true`, one without `selling`, two with `selling` `false` and one with `display` `true`, and the project writes `selling: false` for the first two, no `selling` for the third, `selling: true` for the fourth and `display: false` for the fifth
- **THEN** there are five changes and no other operation, of `selling` from `true` to `false`, from `unmanaged` to `false`, from `false` to `unmanaged` and from `false` to `true`, and of `display` from `true` to `false`

### Requirement: The operations stand in an order in which each can be carried out

The renames come first, in the order of the addresses that are gone, and then what is made, what is changed and what is deleted. A thing is made after each thing that it refers to, and changed after each changed thing that it refers to, directly or through others. A thing is deleted after each thing that referred to it was deleted or changed. What is made and what is changed is found by going through the things of the project in the order of the entries, each right after those that it refers to. What is deleted is found by going through the things before in the order of their addresses, each right after those that referred to it. After every operation, each reference of a thing that is there names a thing that is there, and no thing refers to itself through others.

#### Scenario: Things that refer to each other

- **WHEN** there is no snapshot, and a block holds the product `shirt` with `category: tops`, then the category `tops` with `parent: all`, then the category `other`, and then the category `all`
- **THEN** the operations make `all`, `tops`, `shirt` and `other`, in that order

#### Scenario: A category that is replaced

- **WHEN** the snapshot holds the category `shop.old`, the category `shop.part` with the `parent` `shop.old`, and the product `shop.shirt` of `shop.part`, and the project manages `shop.shirt` with the new category `shop.new` and neither `shop.old` nor `shop.part`
- **THEN** the operations make `shop.new`, change the `category` of `shop.shirt`, delete `shop.part` and then delete `shop.old`

#### Scenario: Two categories that change places

- **WHEN** the snapshot holds the category `shop.all`, `shop.part` with the `parent` `shop.all` and `shop.tops` with the `parent` `shop.part`, and the block holds `part` with `parent: tops` before `tops` with `parent: all`
- **THEN** the operations change `shop.tops` and then `shop.part`

#### Scenario: Renames, and deletions that are free of each other

- **WHEN** the person names the rename of `shop.y` to `shop.a` and then the one of `shop.x` to `shop.b`, one thing is new, the `name` of one is changed, and the snapshot holds `shop.c` and `shop.d`, which are gone and refer to nothing
- **THEN** the operations rename `shop.x`, rename `shop.y`, make the new thing, change the one, delete `shop.c` and delete `shop.d`

#### Scenario: Every pair of small states

- **WHEN** the operations from one state to another are carried out one by one, for every pair of states of three addresses of one type, in each of which an address is missing or holds a thing with one of two names and no parent or one of the other two as its `parent`, with no two equal things and no thing that is its own parent through others
- **THEN** after each operation every reference names a thing that is there and no thing refers to itself through others, and after the last one the state is the second one

### Requirement: An equal thing at a new address is a rename only when a person says so

A thing that is gone and a thing of the same block that is new are equal when they have one type and the same fields with equal values, where a field that refers to a thing that is renamed counts as equal to one that refers to its new address. Each such pair is a question. Until it is answered there are no operations. A rename is one operation, and the references to a renamed thing are no change.

#### Scenario: A pair that is renamed, and one that is not

- **WHEN** the category `shop.tops` of the snapshot is gone and the equal category `shop.top_wear` is new, a product refers to each of them in its state, and the answer is a rename
- **THEN** the one operation renames `shop.tops` to `shop.top_wear`, and when the answer is no rename, the operations make `shop.top_wear`, change the `category` of the product, and delete `shop.tops`

#### Scenario: Two renames of which one refers to the other

- **WHEN** the category `shop.tops` and the product `shop.shirt` of that category are gone, and the equal category `shop.top_wear` and an equal product `shop.basic_shirt` of `shop.top_wear` are new
- **THEN** there are two questions, one for each pair, and no operations, and with a rename for both the operations are the two renames

#### Scenario: A thing that is nearly equal, an equal one of another block and one that is equal to a thing that stays

- **WHEN** a product is gone, and one of these is new: a product with another `price`, one with the same fields that writes its `stock` too, an equal product in another block, a category, and a product that is equal to what a product whose address stays was before
- **THEN** there is no question of a rename

### Requirement: A person may name a rename whose two things differ

The two addresses are of one block, the first is gone, the second is new, and both things have one type. The fields that differ are changed after the rename. The name answers for both addresses: neither of them is part of a question any more. A pair of addresses that is not so is refused, with what is wrong, and gives no operations.

#### Scenario: A rename with another price

- **WHEN** the product `shop.shirt` is gone, the product `shop.basic_shirt` is new with another `price`, and the person names that rename
- **THEN** the operations rename `shop.shirt` to `shop.basic_shirt` and then change the `price` of `shop.basic_shirt`

#### Scenario: A rename that is named beside an equal thing

- **WHEN** the product `shop.a` is gone, the new product `shop.c` is equal to it, the new product `shop.b` has another `price`, and the person names the rename of `shop.a` to `shop.b`
- **THEN** there is no question, and the operations rename `shop.a` to `shop.b`, make `shop.c` and change the `price` of `shop.b`

#### Scenario: Pairs that cannot be a rename

- **WHEN** the person names one of these renames: from an address that stays, from an address that the snapshot does not hold, to an address that stays, to an address that the project does not manage, to an address of another block, from a category to a product, two renames from one address, and two renames to one address
- **THEN** each of them is refused with a message that names the addresses and says which of these it is, and there are no operations

### Requirement: A deletion is written only after a person agreed to it

Each thing that would be deleted is a question until the person agrees to the deletions. One answer covers all of them. An answer on a rename is no agreement to a deletion.

#### Scenario: A deletion without an agreement

- **WHEN** a product is gone, nothing is new, and the person did not agree to a deletion
- **THEN** there is one question that names the address of the product, and no operation

#### Scenario: No rename, without an agreement to the deletion

- **WHEN** a product is gone, an equal one is new, and the person answered that there is no rename and nothing else
- **THEN** there is one question, on the deletion

#### Scenario: One agreement to two deletions

- **WHEN** two products are gone, nothing is new, and the person agreed to the deletions
- **THEN** there is no question, and the operations delete both

### Requirement: An address keeps its type

A thing whose address stays and whose type is another one of the same provider is a fault, that names the address and both types. There are no operations. An address that the snapshot does not hold takes a thing of any type, also when an earlier migration deleted a thing there.

#### Scenario: A category at the address of a product

- **WHEN** the snapshot holds the product `shop.sale`, and the project manages the category `shop.sale` and a thing that is new
- **THEN** there is one fault, that names `shop.sale`, `Product` and `Category` and says that a thing of another type gets another name, and there are no operations

#### Scenario: An address whose thing was deleted before

- **WHEN** a migration made the product `shop.sale`, the next one deleted it, and the project manages the category `shop.sale`
- **THEN** there is no fault, and the one operation makes the category

### Requirement: A block keeps its provider

A block whose things are of another provider than its things in the snapshot gives one fault, that names the block and both providers, and no fault of a type. There are no operations.

#### Scenario: Things of another provider in a block

- **WHEN** the snapshot holds two things of `cafe24` in the block `shop`, and the project manages two things of `naver` in it, at one address of the snapshot and at a new one
- **THEN** there is one fault, that names `shop`, `cafe24` and `naver`, and there are no operations

#### Scenario: A block that was empty

- **WHEN** the snapshot holds no thing of the block `shop`, and the project manages a thing of `naver` in it
- **THEN** there is no fault

#### Scenario: Products of another provider at the addresses of the snapshot

- **WHEN** the snapshot holds the `cafe24::Product` `shop.shirt` and the `cafe24::Product` `shop.tee`, and the project manages at each of the two addresses a `naver::Product` with the same `code`, `name` and `price`
- **THEN** there is one fault, that names `shop`, `cafe24` and `naver`, and there are no operations

### Requirement: The operations are found for each project that the checks before accept

No count of things and no depth of references ends the program.

#### Scenario: 100,000 things that each change

- **WHEN** the snapshot holds 100,000 products, and the project manages them with another `price`
- **THEN** there are 100,000 changes, in the order of the entries

#### Scenario: 100,000 things that are gone beside as many equal ones that are new

- **WHEN** each of the 100,000 products of the snapshot has another address in the project
- **THEN** there are 100,000 questions of a rename

#### Scenario: A thing that refers to others 100,000 levels deep

- **WHEN** there is no snapshot, and the project manages 100,001 categories, each the `parent` of the one before
- **THEN** the operations make them from the last to the first
