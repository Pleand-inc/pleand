## MODIFIED Requirements

### Requirement: The next run finds out what became of a request without an answer

It first waits until the request can no longer be on its way. Then it looks at the service for a thing that was to be made: one that is there is written into the records with what the service gave to it, and one that is not there is made. A thing that the service had before the request was written down is not the one that was to be made. When more than one fits, the run ends with the address of the thing and says so, and the request stays. Of a change it reads the fields that were sent. It counts as carried out when the service has a value that was sent in place of another one, and in no field still the other one. A thing that was to be deleted and is no longer there counts as deleted. Otherwise the request is taken out of the records, and the run goes on as if it had never gone out. The values that stood in the records with a change are then kept too, unless the service still has each of them. A change of secrets alone cannot be read and is sent again.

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
