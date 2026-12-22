# records-of-an-environment

## Purpose

What the database of an environment holds, how the tool gets to it, and which records it refuses.

## Requirements

### Requirement: The records stand in the schema `pleand` of the database that `records` names

A database without that schema is the one of a new environment. The first run that carries out makes the schema, and reading the records makes nothing. Records that are read while another run makes them are found whole or not at all. What else the database holds is neither read nor changed.

#### Scenario: A new environment beside the tables of an application

- **WHEN** a database holds a table `public.products` with one row and no schema `pleand`, the address is one of a role that may make a schema and may not read that table, the records are read, and then a run carries out the migrations of the example project
- **THEN** the reading finds a new environment and leaves no schema, the run makes the schema and ends well, and `public.products` holds the same row

#### Scenario: Records that are read while another run makes them

- **WHEN** the records are read again and again while another connection makes the schema `pleand` with its tables
- **THEN** each reading finds a new environment or the records, and none refuses a schema without records

### Requirement: Records in a form that the tool does not know are refused

The records hold the number of the form of their tables. Another number than the one of the tool, and a schema `pleand` without such a number, are refused, and the message says which of the two it is.

#### Scenario: Records of a later version, and a schema that something else made

- **WHEN** the records hold the number after the one that the tool knows, or the database holds a schema `pleand` with one table of another program
- **THEN** each is refused with its own message, and the schema is as it was

### Requirement: An address that gives no connection is told without being shown

`postgres(secret("NAME"))` takes the address of the database from the variable `NAME`. A variable that is not there or is empty, an address that cannot be read and a database that does not answer within the time of the `connect_timeout` of the address, or within 10 seconds without one, are told with the name of the variable and what is wrong. When the database refuses the connection, the message holds the code of its reason. No message holds the address, the password, the role, the host or the name of the database.

#### Scenario: Each address that gives no connection

- **WHEN** the variable is not there, is empty, holds `no address`, holds the address of a port where nothing listens, of a host that stays silent with a `connect_timeout` of one second, of a database that does not exist, or an address with a wrong password
- **THEN** each is told with the name of the variable and what is wrong, the one with the silent host after about a second, the last two with the codes `3D000` and `28P01`, and no message holds a part of the address

### Requirement: A connection with TLS is made only to a server whose certificate is valid

The certificate and the name of the server are checked whenever TLS is used, whatever `sslmode` says. `sslmode=verify-full` and `sslmode=verify-ca` are taken as `sslmode=require`, which gives no connection without TLS. Without `sslmode` and with `prefer`, TLS is used when the server has it, and with `disable` it is not used. Another value is an address that cannot be read.

#### Scenario: A server whose certificate is not valid

- **WHEN** a server has a certificate that it signed itself, or one that an authority gave for another name, and the address holds no `sslmode` or one of `prefer`, `require`, `verify-ca` and `verify-full`
- **THEN** no connection is made in any of the ten cases, and the reason names the certificate

#### Scenario: A server without TLS

- **WHEN** the server has no TLS, and the address holds no `sslmode` or one of `disable`, `prefer`, `require`, `verify-ca`, `verify-full` and `allow`
- **THEN** the first three connect, the next three tell that the server has no TLS, and the last one is told as an address that cannot be read

#### Scenario: A server with a valid certificate

- **WHEN** the server has a valid certificate, and the address holds no `sslmode` or one of `prefer`, `require` and `verify-full`
- **THEN** each connection is made with TLS

### Requirement: The records belong to one environment

They hold the name of the environment for which they were made. For another name they are refused, and the message names both. Whether they are the newest ones of their environment is not looked for.

#### Scenario: A copy of the database of another environment

- **WHEN** the variable of `develop` holds the address of a copy of the records of `main`
- **THEN** the message says that the records are those of `main` and not of `develop`, and the copy is as it was

#### Scenario: An older copy of the same environment

- **WHEN** the records of `main` are put back to a copy from before `0002_tees`, which the environment has
- **THEN** they are taken, and `0002_tees` is to be carried out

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

### Requirement: A migration that the records hold is the one of the folder

The records hold the name and the hash of each migration from the moment when a run begins to carry it out, and the time at which it was carried out to its end. Together they are the first ones of the folder, in their order. When one of them has another hash there, or stands at another place or not at all, the records are refused, and the message names the first such migration.

#### Scenario: A migration that was carried out

- **WHEN** a run carried out `0001_first`, and the next one was cut in the step of `0002_tees`
- **THEN** the records hold both with their hashes, and a time for the first alone

#### Scenario: Migrations that were changed after they were carried out

- **WHEN** the records hold `0001_first` and `0002_tees`, and a person changed `0002_tees`, or both of them, and made `sum` fit
- **THEN** the message says that `0002_tees`, or in the second case `0001_first`, was carried out with other text

#### Scenario: A checkout that lacks a migration

- **WHEN** the records hold `0001_first` and `0002_tees`, and the folder holds `0001_first` alone
- **THEN** the message says that the environment has `0002_tees` and the folder does not

#### Scenario: A migration of another branch that was carried out first

- **WHEN** the records hold `0001_first` and `0002_tees`, and the folder holds `0001_first`, `0002_price` and `0003_tees`
- **THEN** the message says that the environment has `0002_tees` and the folder does not

#### Scenario: Records that lack an earlier migration

- **WHEN** the records hold `0002_tees` alone, and the folder holds `0001_first` before it
- **THEN** the message says that the environment has `0002_tees` and lacks `0001_first`, which stands before it

#### Scenario: A migration that a cut run had begun

- **WHEN** a run was cut in the step of `0002_tees`, and the folder then holds `0002_tees` with other text
- **THEN** the message names `0002_tees`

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

### Requirement: Records that the migrations do not give are refused

A row of a thing that no migration makes, a thing that the migrations of the records leave and that has no row, and a row that says otherwise than its migration whether its thing is there are told with the address. A row that this tool does not write so, such as one whose fields are a list, is told with its name and what is wrong. The fields of a row and what the service gave are not compared.

#### Scenario: Rows that a person changed

- **WHEN** a person deletes the row of `shop.shirt` from the records, adds a row of a thing that no migration made, gives a row a migration before the one that made its thing or one that the records do not hold, or marks `shop.shirt` as gone, or as there after its deletion
- **THEN** each is refused with the address of that thing

#### Scenario: A row that the tool did not write so

- **WHEN** after a run that was cut the fields of a target or what the service gave to a thing are a list, an address has no target, the kind of the request is `move`, or the request deletes a thing that no migration deletes
- **THEN** each is refused with the name of the row and what is wrong with it

#### Scenario: A field that a person changed in the records

- **WHEN** a person changes the price in the row of `shop.shirt`, and a migration changes the name of that product
- **THEN** the run sends the name alone, and the row holds the fields that the migrations give

### Requirement: A text that the records cannot keep is refused

PostgreSQL keeps no text with the character U+0000. A field of a thing that is to be carried out, the name of a secret in it and a field of a target with that character are refused, and the message names the thing or the target and the field.

#### Scenario: A text with the character U+0000

- **WHEN** a migration to carry out makes a product whose name, or the name of whose secret, holds U+0000, or the `mall` of the target `shop` holds it
- **THEN** each is refused before the first request, with the address of the product or the name `shop` and with the field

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
