# carrying-out-of-migrations

## Purpose

In which order the requests to a service and the writes of the records stand, so that an environment ends in the state of the migrations, nothing is made twice, and a run that was cut is gone on with.

## Requirements

### Requirement: A run carries out each step that the environment lacks

It sends one request for each operation that the service sees, in the order in which `folding-of-migrations` gives them, and each after the answer of the one before it. A rename, and a change in which fields are only no longer managed, change the records when their turn comes and send nothing. A thing that is renamed and gets another operation in the same step gets its new address with that operation. After the last operation of a step, and at once in a step without one, its migrations stand in the records as carried out. A run ends well when no step is left.

#### Scenario: The example project in a new environment

- **WHEN** a run carries out the migrations of the example project in a new environment, and then another run starts
- **THEN** the first one sends five makings, the category first and each after the answer of the one before it, and the records hold both migrations as carried out, and the second one sends nothing and ends well

#### Scenario: Operations that the service does not see

- **WHEN** a migration renames one product and stops managing the `stock` of another one
- **THEN** the run sends nothing, and the records hold the new address, no `stock`, and the migration as carried out

#### Scenario: A step without an operation

- **WHEN** `0003_sale` changes a price and `0004_back` changes it back
- **THEN** the run sends nothing, the records hold both as carried out, and the next run has nothing to carry out

#### Scenario: Two steps

- **WHEN** one migration deletes the product `shop.sale`, and the next one makes a category at `shop.sale`
- **THEN** the deletion is sent before the making, and the first migration stands as carried out before the making is sent

### Requirement: A request holds what the service gave to the things in it

The request of a change or of a deletion holds what the service gave to that thing when it was made, and each request holds, for a reference, what the service gave to the thing that is referred to. A change holds only the fields that get another value. For a secret a request holds the name, and the engine does not read its variable.

#### Scenario: A product that gets another category and is deleted

- **WHEN** the service gave the number `28` to `shop.tops` and `29` to `shop.new`, and one run makes `shop.shirt` in `shop.tops`, for which the service gives `105`, the next one moves it to `shop.new`, and a third one deletes it
- **THEN** the making holds the `category` with the number `28`, the change names the thing with the number `105` and holds the `category` with the number `29` and no other field, and the deletion names the number `105`

#### Scenario: A secret in a request

- **WHEN** a thing with a field `secret("KEY")` is made, and the process has no variable `KEY`
- **THEN** the request holds the name `KEY`

### Requirement: A request stands in the records before it goes out

The records hold the thing, the kind of the request and its time until its result is written. The result of a request and the request after it are written together.

#### Scenario: A run that stops before a request goes out

- **WHEN** a run over the five makings of the example project is stopped before the third request goes out, or a run before its change or its deletion goes out
- **THEN** the records hold each thing whose request was answered with what the service gave to it, and the next request with its thing, its kind and its time as one without an answer

#### Scenario: The answer of one request and the next request

- **WHEN** the answer of the second making was taken
- **THEN** the second thing and the third request were written in one transaction

### Requirement: A run that loses its records ends

When a write of the records fails, the run sends nothing more and ends. The message holds the reason, the thing and the kind of the last request, and what its answer was. Before the first request it holds the reason alone.

#### Scenario: A database that ends the connection after an answer

- **WHEN** the database ends the connection after the service made the third of five things
- **THEN** the message names that thing and says that the service made it and that the records do not hold it, and the next run finds the thing and makes the other two

#### Scenario: A database that takes no writes

- **WHEN** a run starts in a new environment whose database takes no writes
- **THEN** it ends with a message that holds the code `25006` of the database, and not with one that names another run

### Requirement: A request that the service refuses ends the run

The thing stays in the records as it was, the request is taken out of them, and the run ends with the address of the thing, the kind of the request and the words of the service. What was carried out before it stays. The next run plans from there, so a later migration that corrects the thing is folded with the one that was refused.

#### Scenario: A name that the service does not take

- **WHEN** the service refuses the making of the second product of `0002_tees`, and a person then changes the name of that product, which gives the migration `0003_name`
- **THEN** the first run ends with that address, with `create` and with the words of the service, and the next one sends one making of that product with its new name, sends nothing for the first product, and ends well

#### Scenario: A refusal that stays

- **WHEN** the next run starts without a new migration
- **THEN** it sends the same request first, without waiting, and ends as the first one did

### Requirement: A request without an answer ends the run

When no answer comes in the time that a request has, or the answer does not say whether the request was carried out, the request stays in the records, and the run ends with a message that names the thing and the kind of the request and says that it is not known what became of it.

#### Scenario: An answer that does not come, and one that says nothing

- **WHEN** the service gives no answer to the third of five makings, or answers it with a failure of its own
- **THEN** the run ends with that message, sends neither the fourth nor the fifth, and the records hold two things and the third request

### Requirement: The next run finds out what became of a request without an answer

It first waits until the request can no longer be on its way. Then it looks at the service for a thing that was to be made: one that is there is written into the records with what the service gave to it, and one that is not there is made. A thing that the service had before the request was written down is not the one that was to be made. When more than one fits, the run ends with the address of the thing and says so, and the request stays. Of a change it reads the fields that were sent. It counts as carried out when the service has a value that was sent in place of another one, and in no field still the other one. A thing that was to be deleted and is no longer there counts as deleted. Otherwise the request is taken out of the records, and the run goes on as if it had never gone out. Of the values that stood in the records with a change, each one that the service no longer has is then kept too. A change of secrets alone cannot be read and is sent again.

#### Scenario: A making whose answer is lost

- **WHEN** the service makes a product and its answer is lost, or the request is lost before it reaches the service
- **THEN** the next run looks for the product, sends no making in the first case and one in the second, the service has it once, and the records hold it with the number that the service gave

#### Scenario: A look long after the request

- **WHEN** a making got no answer, and the next run starts an hour later
- **THEN** it looks for things that were made since the time at which the request was written down, an hour ago

#### Scenario: A change and a deletion whose answer is lost

- **WHEN** the answer of a change is lost, and later the one of a deletion, each after the service carried it out, or before it reached the service
- **THEN** the next run sends no second request in the first case and one in the second, and the value that was there and the whole of the deleted thing are kept once

#### Scenario: A request that arrives late

- **WHEN** a run ends without the answer of a making, the next run starts at once, and the making reaches the service while that run waits
- **THEN** that run finds the thing and makes no second one

#### Scenario: A value that a person set after the request

- **WHEN** a person had changed a price to `3`, a run with `Revert` sends the price `2` of the migrations, the answer is lost, and the person then sets `4`
- **THEN** the next run keeps `3`, keeps `4` when it writes `2` again, and both are values that the tool had not written

#### Scenario: A later migration that takes the change back

- **WHEN** the answer of a change of a price from `1` to `2` is lost, and a later migration changes it back to `1`
- **THEN** the next run sends `1` when the service has `2`, and nothing when it has `1`

#### Scenario: An equal product of a person

- **WHEN** the answer of a making is lost, and the service also holds an equal product that a person made before that request, or one that a person made after it
- **THEN** the next run writes the number of the product of the request in the first case, and ends in the second one with the address of the product, saying that two things fit, and the request stays in the records

#### Scenario: A change of two fields of which a person changed one

- **WHEN** a change of a name and a price is carried out, its answer is lost, and a person then changes the name
- **THEN** the next run counts the change as carried out, with `Fail` it names the name alone as a difference, and with `Revert` it writes the name back and keeps the one of the person

#### Scenario: A change of which the service has one half

- **WHEN** after such a lost change the service has the new name and the old price
- **THEN** the next run sends the change again

#### Scenario: A change of a secret

- **WHEN** the answer of a change is lost that holds a secret alone
- **THEN** the next run sends it again

### Requirement: A run that was cut is gone on with from any place

Wherever runs stop, also when the folder gets further migrations between them, the run that ends well leaves the service and the records in the state that the migrations give, with no thing made twice, where no person changed the service. No request after a cut repeats one whose result was written. Requests that are free of each other may go out in another order than without the cut.

#### Scenario: A program that ends at each place

- **WHEN** runs over a history in which things are made, changed, renamed and deleted in two steps, and one thing is renamed and changed in the same step, are cut after each write and after each request, and the next run carries out the rest
- **THEN** the service and the records are each time as after one run without a cut, and each operation whose result was written is sent once

#### Scenario: Every state of the model

- **WHEN** the model `models/carrying-out.qnt` is gone through with each value of `on_drift`, with two runs, two things of which one refers to the other, two migrations that are merged at any time, a person who changes values at any time, faults, and requests that arrive late
- **THEN** in each state nothing was made twice, no request was refused for its order, and each value of the person that a request wrote over stands in the records. Each run that ended well left the service as the migrations say, but for the values of the person with `Ignore` and those that came after the last reading. With `Fail` no change wrote over a value of the person that was there when the thing was read

#### Scenario: Each safeguard taken away from the model

- **WHEN** the model is run without one of these: the request in the records before it goes out, the look for what was made, the wait for a late request, the time after which a request is not sent, the number of a run, the order of the operations, the reading before a change, the reading of a change without an answer, and the keeping of a value that may have been written over
- **THEN** each of the nine finds a state in which one of these is broken

#### Scenario: The paths of the model in the code

- **WHEN** paths of the model are replayed against the engine, a database and an imitation of a service
- **THEN** after each act the records and the service hold what the model holds

### Requirement: A request goes out only within its time

The time of a request begins before it is written down. A making that did not go out within it is written down again with a new time, and then goes out. A change or a deletion is taken out of the records, and its thing is read again before it is written down again.

#### Scenario: A computer that slept before a request went out

- **WHEN** the time of a request is over before it went out, and no other run started
- **THEN** the records hold the same request with a later time, it goes out once, and the run ends well, and before a change or a deletion the thing was read a second time

#### Scenario: A value that a person set while the computer slept

- **WHEN** the time of a change is over before it went out, and a person set another value meanwhile
- **THEN** a run with `Fail` ends with that difference, the records hold no request, and nothing is kept

### Requirement: A run that another one replaced writes nothing and sends nothing more

Each run takes the next number in the records, and each of its writes asks that this number is still the last one. When it is not, the run ends with a message that another run has taken over.

#### Scenario: A run that was asleep

- **WHEN** a run stops before a request goes out, or after the answer of one, another run starts after the time that a request can be on its way and ends well, and then the first one goes on
- **THEN** the first one sends nothing, changes no row, and ends with the message that another run has taken over, and each thing is made once

### Requirement: A run starts when no other one is at work

When the last run wrote that it ended, the next one starts at once. Otherwise it waits until nothing has been written for as long as a request can be on its way, and then takes over. When something is written while it waits, it ends with a message that another run is at work, and the other run goes on.

#### Scenario: After a run that ended, and after one that was cut

- **WHEN** a run starts after one that ended well, after one that a refusal ended, and after one that was cut without a word
- **THEN** the first two start at once, and the third one says how long it waits, takes over when that time since the last write is over and not before, and goes on

#### Scenario: Beside a run that is at work

- **WHEN** a run starts while another one sends requests
- **THEN** it ends with the message that another run is at work, having written nothing, and the other one ends well

#### Scenario: Two runs at the same moment in a new environment

- **WHEN** two runs start at the same moment on a database without records
- **THEN** one of them ends well, the other one ends with the message that another run is at work or has taken over, or finds nothing left to do, and each thing is made once

### Requirement: What can be refused is refused before the first request

Records that are refused as `records-of-an-environment` says, and an operation on a target that the environment does not name, end a run before it writes and before it sends anything. The second one is told with the environment and the name of the target.

#### Scenario: A block that was taken out, and an environment without its target

- **WHEN** a migration deletes the things of the block `old`, and the environment names `records` and `shop` alone
- **THEN** the run ends with a message that names `old` and the environment, and the records and the service are as they were

#### Scenario: Each kind of records that are refused

- **WHEN** a run starts with records in another form, of another environment, with another hash of a migration, with another account of a target, and with a row that a person took out
- **THEN** each run sends nothing, and the records are as they were
