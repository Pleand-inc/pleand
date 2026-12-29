## MODIFIED Requirements

### Requirement: What a run that did not carry out everything left is told

The operations are those that are left, and lines between the second one and the operations tell what the records hold beside them. When the last run did not write that it ended, a line says so, with the time since its last write in whole seconds, minutes, hours or days: it is at work, or it was cut. When things already have the state of a later migration than the environment, a line gives their count. When a request has no answer, a line names its kind and its thing, and says that the next run looks at the service for what became of it first.

#### Scenario: A run that was cut in the second migration

- **WHEN** a run over `0002_tees` was cut after the making of `shop.tee_S` was written and the one of `shop.tee_M` was sent
- **THEN** the command prints `4 operations -> 3 to send`, then a line that says that the last run did not end and when it last wrote, one with 1 thing that is ahead, and one that says that the answer of `create shop.tee_M` is not known and that the next run looks at the service first, and then the makings of `shop.tee_M` and `shop.tee_L` and the change of `shop.shirt`

#### Scenario: A run that was cut with nothing to carry out

- **WHEN** the records hold both migrations, and a run that began after that was cut
- **THEN** the command prints `develop: nothing to carry out`, and below it the line on the last run

#### Scenario: The time since the last write

- **WHEN** the last write of a run that was cut is 30 seconds, 1 minute 10 seconds, 59 minutes 10 seconds, 1 hour, 23 hours 50 minutes, 24 hours, or 3 days 5 hours ago
- **THEN** the line tells the seconds, `1 minute`, `59 minutes`, `1 hour`, `23 hours`, `1 day` and `3 days`

#### Scenario: A refusal in the second migration

- **WHEN** the service refused the making of `shop.tee_M` after the one of `shop.tee_S`
- **THEN** the command prints the line with 1 thing that is ahead and neither of the two others, and the same operations

#### Scenario: A change without an answer that a later migration takes back

- **WHEN** the answer of a change of the price of `shop.shirt` from `1` to `2` is lost, the run ended, and a later migration changes it back to `1`
- **THEN** the second line ends with `0 to send`, and the line below it says that the answer of `update shop.shirt` is not known and that the next run looks at the service first
