## MODIFIED Requirements

### Requirement: Another command line prints the usage and ends with 2

`pleand` without a command, with a command that it does not know, with more than one argument after `check`, or with an argument after `check` that starts with `-`, prints on the error output the commands that it has, and ends with 2. What `generate` refuses is in the spec `generate-command`, and what `plan` refuses in the spec `plan-command`.

#### Scenario: No command

- **WHEN** `pleand` runs without an argument
- **THEN** it prints the usage on the error output, which names `check`, `generate` and `plan`, and ends with 2

#### Scenario: An unknown command

- **WHEN** `pleand migrate --env develop` runs
- **THEN** it prints on the error output that `migrate` is no command of this version, with the usage, and ends with 2

#### Scenario: Two folders, and an argument that starts with `-`

- **WHEN** `pleand check shop other` runs, or `pleand check --help`
- **THEN** it prints the usage on the error output and ends with 2
