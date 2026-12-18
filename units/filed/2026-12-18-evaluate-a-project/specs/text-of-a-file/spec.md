## MODIFIED Requirements

### Requirement: A number is an `Int` or a `Decimal`

A row of digits is an `Int`. A row of digits, `.`, and a row of digits is a `Decimal`. An `Int` that does not fit 64 bits with a sign is a fault. A `Decimal` of more than 38 digits is a fault, where the digits before and after the point are counted together, without the zeros before its first digit on the left of the point and without the zeros at its end on the right of it. A number carries no sign of its own: `-` before it is an operator.

#### Scenario: A whole number

- **WHEN** a file holds `let price = 12000`
- **THEN** the value of `price` is the `Int` 12000

#### Scenario: A decimal number

- **WHEN** a file holds `let rate = 9.90`
- **THEN** the value of `rate` is a `Decimal` with the digits `9.90`

#### Scenario: A whole number beyond 64 bits

- **WHEN** a file holds `let big = 9223372036854775808`
- **THEN** the reader gives a fault at the number

#### Scenario: A decimal number of 38 and of 39 digits

- **WHEN** a file holds `let long =` and one of: `1.` and 37 times `1`; `0.` and 38 times `1`; 38 times `9` and `.0`; `00` before and `00` after the first of them; `1.` and 38 times `1`; `0.` and 39 times `1`; 39 times `9` and `.0`; `1`, 38 times `0` and `.0`; `0.`, 38 times `0` and `1`
- **THEN** the reader gives the tree of the file for the first four, and for the last five a fault at the number that says that a `Decimal` holds 38 digits

#### Scenario: A point without digits after it

- **WHEN** a file holds `let rate = 9.`
- **THEN** the reader gives a fault after the point

#### Scenario: A number after `-`

- **WHEN** a file holds `let debt = -5`
- **THEN** the value of `debt` is the negation of the `Int` 5
