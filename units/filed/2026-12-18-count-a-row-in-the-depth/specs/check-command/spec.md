# Spec Delta

## ADDED Requirements

### Requirement: The command ends with a status of its own, however deep the text of a file is nested

A text that is nested deeper than the spec `text-of-a-file` allows is one fault of its file, whatever its length, and the command ends with 1 and by no signal of the system.

#### Scenario: A row and a nesting of 200,000 parts

- **WHEN** `main.pleand` holds a line `let b = 1` after a line that is one of: `let a = b` and 200,000 times ` + b`; `let a = b` and 200,000 times `.x`; `let a = b` and 200,000 times `()`; `let a = b` and 200,000 times `.m()`; `let a =`, 200,000 times `(`, `1` and 200,000 times `)`; and `let a =`, 200,000 times `!`, and `b`
- **THEN** the command prints one fault, of four lines, that says that the text is nested too deep, with ` --> main.pleand:1:`, and ends with 1

#### Scenario: A file that is long and not deep

- **WHEN** `main.pleand` holds `let a = [`, 200,000 times `1,` and `]`
- **THEN** the command prints its line of result and ends with 0
