# Spec Delta

## MODIFIED Requirements

### Requirement: A printed fault shows its line and its column

Printed, a fault with offsets is four lines: `error: <message>`; ` --> <file>:<line>:<column>`; the line of the text; and a line that holds, for each character before the faulty part, a space, or a tab where the text holds a tab, and then one `^` for each character of the part that stands on that line, or one `^` when no character of it does. The end of a line is no character of it. The line and the column count from 1, and the column counts characters, not bytes. A fault without offsets is the two lines `error: <message>` and ` --> <file>`.

#### Scenario: A fault at the end of a line

- **WHEN** the file `main.pleand` holds the one line `let a =`
- **THEN** the second line of the printed fault is ` --> main.pleand:1:8`, and its last line is 7 spaces and one `^`

#### Scenario: A fault after characters outside ASCII

- **WHEN** the file `main.pleand` holds on its second line `let name = "상의" @`
- **THEN** the printed fault is `error:` with the message, ` --> main.pleand:2:17`, that line, and a line of 16 spaces and one `^`

#### Scenario: A part of several characters after a tab

- **WHEN** the first line of `main.pleand` is a tab and `let big = 9223372036854775808`
- **THEN** the second line of the printed fault is ` --> main.pleand:1:12`, and its last line is a tab, 10 spaces and 19 times `^`

#### Scenario: A file that is not UTF-8

- **WHEN** the file `main.pleand` is not UTF-8
- **THEN** the printed fault is `error:` with the message, and ` --> main.pleand`

#### Scenario: A part that goes on after its line

- **WHEN** a fault stands at the value of `let a: Int = [`, `1` and `]`, which are the three lines of `main.pleand`, with `\n` or with `\r\n` at the end of each
- **THEN** the printed fault is four lines, the third is `let a: Int = [`, and the last is 13 spaces and one `^`
