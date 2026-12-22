## MODIFIED Requirements

### Requirement: A value is written as a file of the state writes it

A text stands between double quotes with `\{`, `\}`, `\"`, `\\` and `\n` for those characters, a number is written in digits, a `Bool` as `true` or `false`, a secret as `secret("NAME")`, and a reference as the address of its thing. The line of a making and a line of the snapshot hold no field that the state leaves out. Another word than `true` and `false` is no `Bool`, and reading it is a fault, in a migration as in the snapshot. A file holds no value of a secret.

#### Scenario: A value of each kind

- **WHEN** a thing is made with a text that holds `"`, `{`, `}`, `\`, an end of line, a tab and letters of Korean, with the number `-4`, with `true`, with `false`, with `secret("KEY")` and with a reference to `shop.tops`, and the variable `KEY` holds `hidden`
- **THEN** its line holds each of them in that form, the thing stands on one line, and no file of the folder `migrations` holds `hidden`

#### Scenario: A sale state that is written and read back

- **WHEN** a migration makes the product `shop.shirt` with `display: true` and `selling: false`, and the next one changes `selling` to `true` and stops managing `display`
- **THEN** the line of the making ends with `display: true, selling: false }`, the line of the change is `update shop.shirt { display: true => unmanaged, selling: false => true }`, the line of the snapshot ends with `selling: true }` and holds no `display`, and reading the three files gives these values

#### Scenario: A product that writes neither `display` nor `selling`

- **WHEN** the two migrations of `examples/shop` are written, whose products leave out the optional fields `display` and `selling` of their type
- **THEN** the making of `shop.shirt` is the line `create shop.shirt Product { code: "SHIRT", name: "기본 셔츠", price: 12000, category: shop.tops }`, and the migrations, the snapshot and `sum` are the files of `examples/shop/migrations`, byte for byte

#### Scenario: A word that is neither `true` nor `false`

- **WHEN** the file `snapshot` holds a product with `selling: True`, or with `selling: yes`, or a migration makes a product with one of them, and `sum` fits it
- **THEN** reading it gives one fault, with its line and its column in `migrations/snapshot`, or in the file of the migration
