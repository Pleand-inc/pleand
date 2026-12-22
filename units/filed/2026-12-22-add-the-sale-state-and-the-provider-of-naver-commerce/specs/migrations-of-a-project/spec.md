## MODIFIED Requirements

### Requirement: A change gives the value before and the value after

A field that the state before did not write, or that the written state leaves out, has the word `unmanaged` on that side. The fields stand in the order in which the type of the provider has them.

#### Scenario: A field that is changed, one that starts to be managed and one that stops

- **WHEN** the snapshot holds a product with the `price` `12000` and the `category` `shop.tops`, and the project writes the `price` `13000` and the `stock` `40` and no `category`
- **THEN** the operation changes `price` from `12000` to `13000`, `category` from `shop.tops` to `unmanaged`, and `stock` from `unmanaged` to `40`, in that order

#### Scenario: A sale state that is changed, one that starts to be managed and one that stops

- **WHEN** the snapshot holds five products, one with `selling` `true`, one without `selling`, two with `selling` `false` and one with `display` `true`, and the project writes `selling: false` for the first two, no `selling` for the third, `selling: true` for the fourth and `display: false` for the fifth
- **THEN** there are five changes and no other operation, of `selling` from `true` to `false`, from `unmanaged` to `false`, from `false` to `unmanaged` and from `false` to `true`, and of `display` from `true` to `false`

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
