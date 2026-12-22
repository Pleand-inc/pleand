## MODIFIED Requirements

### Requirement: A value is a difference when neither the records nor the migrations have it

With `Fail` and `Revert` a run compares each managed field of each managed thing. It is a difference when the service has another value than the one that was last written, and another one than the migrations of the folder give it in the end. A field that they no longer manage in the end, one that they only begin to manage, and a thing that they delete in the end, are not compared. A reference is compared with what the service gave to the thing that is referred to.

#### Scenario: A change that a person took over into the files

- **WHEN** the tool wrote the price `12000`, a person changed it to `15000` in the service, and `0003_price` changes `12000` to `15000`
- **THEN** a run with `Fail` goes on and ends well

#### Scenario: A value that nobody changed

- **WHEN** the service has the price `12000` that the tool wrote, and a migration changes it to `13000`
- **THEN** runs with `Fail` and with `Revert` find no difference and send one change

#### Scenario: A field that the migrations begin to manage, with `Fail`

- **WHEN** a migration begins to manage the `stock` with `10`, and the service holds `7`
- **THEN** a run with `Fail` goes on, and `7` is kept

#### Scenario: The ways to let a change stand

- **WHEN** a person changed a price in the service, and a migration stops managing that price, or deletes the product
- **THEN** a run with `Fail` goes on in both cases, and after the deletion the price of the person is in the kept row

#### Scenario: What is not compared, with `Revert`

- **WHEN** a person changed a price in the service, and a migration stops managing that price, or deletes the product, or a migration begins to manage the `stock` with `10` where the service holds `7`
- **THEN** a run with `Revert` writes no value back: it sends nothing in the first case, the deletion alone in the second one, and the change of the `stock` alone in the third one

#### Scenario: A product that was moved to another category

- **WHEN** a person moves a product to a category that the tool does not manage
- **THEN** a run with `Revert` moves it back, and a run with `Fail` ends with that product, the field `category`, what the service gave to the category that the tool had written, and what it has now

#### Scenario: A sale that a person stopped

- **WHEN** the tool wrote `selling` `true` for two products, and a person set it to `false` for one of them in the service
- **THEN** a run with `Fail` ends with that product, the field `selling`, `true` as the value that was last written and `false` as the one that the service has, and names no other product, and a run with `Revert` sends one change, that writes `true` back
