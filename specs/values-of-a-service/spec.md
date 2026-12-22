# values-of-a-service

## Purpose

What a run reads of a service, what it does with a value that a person changed there, and which values it keeps before it writes over them.

## Requirements

### Requirement: A thing is read before it is changed or deleted

A run reads a thing after each earlier request for it and before its change or its deletion goes out, and between the answer of the reading and that request lies at most the time that the provider gives. What a person changes in that time is written over and not kept. Of a thing to be changed it reads the fields that the change holds, and of a thing to be deleted the whole. It asks for no other field. The making of a thing needs no reading.

#### Scenario: A change, a deletion and a making

- **WHEN** a run changes the price of one product, deletes another one and makes a third one, with `Ignore`
- **THEN** it reads the price of the first, the whole of the second and nothing of the third, each reading before the request for that thing

#### Scenario: A reading that is too old

- **WHEN** two products are read together, one to be changed and one to be deleted, and the answer of the change takes longer than the time that the provider gives
- **THEN** the second one is read again before its deletion goes out, and with a quick answer it is not, and a request that waits longer than that time after its reading does not go out

#### Scenario: A thing that gets two requests in one run

- **WHEN** one step changes a price, the next one changes it again, and a third one deletes the product
- **THEN** the product is read before each of the three requests

#### Scenario: A reading that takes long

- **WHEN** each reading takes longer than the time that the provider gives
- **THEN** the run reads the thing once and then sends its change

### Requirement: One reading takes things of one type, as many as the provider says

A reading names things of one target and one type, with what the service gave to each, and no more than the count that the provider gives. It is filled, whatever the order of the things: at the start with all managed things of that type, and before a request with those whose turn comes next in the step. After each reading the run writes the time into the records, so that another run sees that this one is at work.

#### Scenario: Five products and two categories

- **WHEN** two categories and five products of one target, whose addresses alternate, and one product of another target are compared, and a reading takes three things
- **THEN** there are four readings: the two categories, three products, two products, and the product of the other target, each thing with the number that the service gave to it

#### Scenario: Things of two types that a step changes

- **WHEN** a run with `Ignore` changes two products and a category of one target in one step
- **THEN** the two products are read in one reading and the category in another

#### Scenario: Another run beside many readings

- **WHEN** the readings of a run take longer together than a request can be on its way, and each of them takes less
- **THEN** another run that starts meanwhile ends with the message that another run is at work, and the first one goes on

### Requirement: The values that are written over are kept

Before a change goes out, the records hold, with the request, the values that the service has in its fields. When the change was carried out, each of them that is another value than the new one is kept: with the thing, the field, the value, the migration that wrote over it, the time, and whether it is the value that the tool had last written. A field that the service leaves empty is kept as empty. Of a change that the service refused, and of one that never reached it, nothing is kept.

#### Scenario: A price of the tool and a name of a person

- **WHEN** the tool wrote the `name` and the `price` `12000`, a person then changed the `name` by hand, and a run with `Ignore` carries out `0003_both`, which changes both
- **THEN** two values are kept for that product with `0003_both` and the time: for the field `price` `12000` as one that the tool had written, and for the field `name` the one of the person as one that it had not

#### Scenario: A field that the migrations begin to manage

- **WHEN** a migration begins to manage the `stock` of a product, and the service holds `7`, or nothing, in it
- **THEN** `7`, or that it was empty, is kept as a value that the tool had not written

#### Scenario: A run that stops before its change goes out

- **WHEN** a run is cut after it wrote its change into the records and before the service got it
- **THEN** the records hold the values that were there with the request and none among the kept ones, and after the next run each of them is kept once

#### Scenario: A value that the tool had written earlier

- **WHEN** the tool wrote the price `1` and then `2`, a person sets `1` again, and a run with `Ignore` writes `3`
- **THEN** `1` is kept as a value that the tool had not written

#### Scenario: A value that is there already

- **WHEN** a change holds a name and a price, and the service already has that price
- **THEN** the name that was there is kept, and no price

#### Scenario: A change that the service refuses

- **WHEN** the service refuses a change
- **THEN** nothing is kept of it, and the records hold no request

### Requirement: A thing that is deleted is kept whole

Before a deletion goes out, the records hold, with the request, the thing as the service gives it, with the fields that no migration manages and without those that the provider knows as secrets. When the deletion was carried out, it is kept with the thing, the migration, the time, and whether each managed field had the value that the tool had last written. Of a deletion that the service refused, and of one that never reached it, nothing is kept.

#### Scenario: A product with a field that is not managed

- **WHEN** a run deletes a product whose `price` is managed, and to which a person gave a description in the service
- **THEN** the row that is kept for that product with the migration and the time holds the price and the description, and says that the managed fields were those of the tool, or that they were not when the person had changed the price

#### Scenario: A deletion that does not happen

- **WHEN** the service refuses the deletion of a product, or the run is cut before the deletion goes out
- **THEN** no row is kept, and the records hold the whole product with the request in the second case alone

#### Scenario: A thing with a secret that the service shows

- **WHEN** the service gives a deleted thing with a field that the provider knows as a secret
- **THEN** no table of the records holds its value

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

### Requirement: With `Fail` a difference ends the run before it writes

The run reads all managed things first. Then it ends before its first request, with one line for each difference: the address, the field, the value that was last written and the one that the service has. The service and the things in the records are as before. A difference that appears only in a reading between two requests ends the run in the same way, and what was carried out before it stays. The run writes that it ended, so the next one starts at once. `Fail` also holds for an environment that does not name `on_drift`.

#### Scenario: Two values that a person changed

- **WHEN** a person changed the price of one product and the name of another one, and a run has a change of a third one to carry out
- **THEN** runs with `Fail` and in an environment that does not name `on_drift` end with a message that gives for each of the two the address, the field, the value that was last written and the one of the person, they send nothing, the rows of the things are as before, and a run that starts right after does not wait

#### Scenario: A change by hand while the run is at work

- **WHEN** a person changes the price of the second product after the things were compared and before that product is read again for its change
- **THEN** the run ends with that difference, the change of the first product stays, and that of the second one is not sent

#### Scenario: Nothing to carry out

- **WHEN** the environment has every migration, and a person changed a price
- **THEN** a run with `Fail` ends with that difference

### Requirement: With `Revert` a difference is written back

The run gives each such field the value of the migrations, and keeps the value that was there. A thing that the first step changes gets both in one request. Each other thing gets a change of its own, before the requests of the first step, also when a later step changes it. A run without a step sends those changes alone.

#### Scenario: A thing that is changed, and one that is not

- **WHEN** a person changed the names of two products, and a migration changes the price of the first one
- **THEN** the run sends first the change of the second product and then one of the first product with its name and its price, and both names of the person are kept as values that the tool had not written

#### Scenario: Nothing to carry out

- **WHEN** the environment has every migration, and a person changed a price
- **THEN** a run with `Revert` writes the price back, and the next run sends nothing

#### Scenario: A run that is cut while it writes back

- **WHEN** such a run is cut before its change goes out, or after the service carried it out and before the answer
- **THEN** the next run leaves the price of the migrations in the service, and the price of the person is kept once

### Requirement: With `Ignore` a run looks for no difference

It reads only what it changes or deletes, keeps what it writes over, and leaves every other value as it is.

#### Scenario: A value that a person changed

- **WHEN** a person changed the name of a product, and a migration changes its price
- **THEN** the run sends the price alone, reads that price and no other product, keeps the price that was there, and the name of the person stays

### Requirement: A thing that the service no longer has ends the run

When a managed thing is gone from the service and the migrations do not delete it in the end, a run with `Fail` or `Revert` ends before its first request and names the thing. It is not made again. A run with one of the three also ends when it finds this in the reading before a change of that thing. What was carried out before it stays.

#### Scenario: A product that is gone when its change comes

- **WHEN** a run has the changes of two products to carry out, and a person deletes the second one after the first change, or with `Ignore` before the run
- **THEN** the run sends the first change, ends with a message that names the second product, and its row is as before

#### Scenario: A product that a person deleted

- **WHEN** a person deleted a product in the service, and a run has the change of another one to carry out
- **THEN** with `Fail` and with `Revert` it ends with a message that names the product and says that the service has no such thing, having sent nothing, and with `Ignore` it ends well

### Requirement: A thing to be deleted that is already gone counts as deleted

Whatever `on_drift` is, no request is sent for it, neither its deletion nor a change of an earlier step, and nothing is kept of it.

#### Scenario: A product that a person deleted and that the files give up

- **WHEN** a person deleted a product in the service, and the migrations delete it, or change it in one step and delete it in the next one
- **THEN** a run with each of the three sends no deletion, the records say that the product is gone, and no row is kept

### Requirement: A field that holds a secret is neither compared nor kept

The service is not asked for a field that is a secret before or after the change. A change of it goes out without a value that was there, and the kept values say that the field held a secret.

#### Scenario: A secret that is changed

- **WHEN** a migration changes a field from `secret("OLD")` to `secret("NEW")`
- **THEN** no reading names that field, and the row that is kept for it holds no value and says that it was a secret

### Requirement: A reading without an answer ends the run

When a reading is refused, gets no answer, or gives a text that the records cannot keep, the run ends with the target, the type of the things and what is wrong. It sends nothing more, and the next run starts at once. A request whose answer was still looked for stays in the records, with the values that were there.

#### Scenario: A service that does not answer

- **WHEN** the reading before the second of three changes fails
- **THEN** the first change stays, the run ends with that message, the records hold no request, and the next run starts without waiting, reads again and carries out the other two

#### Scenario: Each other reading that gives nothing

- **WHEN** the service refuses a reading, or gives the text of a field or the whole of a thing with the character U+0000
- **THEN** the run ends with the target, the type and what is wrong, and sends nothing

#### Scenario: A reading that fails while a lost change is looked for

- **WHEN** a change was carried out and its answer was lost, and the reading of the next run fails
- **THEN** the records hold the request with the values that were there, and the run after it keeps them
