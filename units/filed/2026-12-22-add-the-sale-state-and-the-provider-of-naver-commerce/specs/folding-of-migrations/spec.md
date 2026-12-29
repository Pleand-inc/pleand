## MODIFIED Requirements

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
