# Spec Delta

## MODIFIED Requirements

### Requirement: An expression is nested 256 levels deep at most

Each expression, pattern and type that stands inside another is one level deeper, in whichever way it is written: between signs, after `!` or `-`, after `else`, after the pipes of a function, after `->` in a type, as a side of an operator, or as the value before a call, before a field or before a function over it. The levels are counted from the value and from the type that an item holds: the pattern of a case stands one level below its `match`, and a block after `else` one level below its `if`. Beyond 256 levels the reader gives a fault, so that no tree that it gives is deeper than 256 levels. A row is counted by how deep its parts stand in the tree, and not by how many they are.

#### Scenario: 256 levels

- **WHEN** a file holds `let a =`, 256 times `(`, `1`, and 256 times `)`
- **THEN** the reader gives the tree of the file

#### Scenario: 257 levels of an expression, of a pattern and of a type

- **WHEN** a file holds one of: `let a =`, 257 times `(`, `1`, and 257 times `)`; a case whose pattern is 257 times `[`, `_`, and 257 times `]`; and `let a:`, 257 times `List<`, `Int`, 257 times `>`, and `= b`
- **THEN** the reader gives a fault that says that the text is nested too deep

#### Scenario: 256 levels of a type

- **WHEN** a file holds `let a:`, 256 times `List<`, `Int`, 256 times `>`, and `= b`
- **THEN** the reader gives the tree of the file, in which `Int` stands 256 levels deep

#### Scenario: A pattern stands one level below its `match`

- **WHEN** a file holds `let a = match b {`, a case whose pattern is 255 times or 256 times `[`, `_`, and as many `]`, and `}`
- **THEN** the reader gives the tree of the file for 255 times, in which `_` stands 255 levels below the pattern and 256 below the `match`, and for 256 times a fault that says that the text is nested too deep

#### Scenario: 256 and 257 levels in each other way

- **WHEN** a file holds one of these, 256 times and 257 times: `!` before `b`; `- ` before `b`; `|x| ` before `1`, each with another name; and `fn() -> ` before `Int` in the place of a type
- **THEN** the reader gives the tree of the file for 256 times, and for 257 times a fault that says that the text is nested too deep

#### Scenario: An `if` after `else`, many times

- **WHEN** a file holds `let a =`, then 100 times or 257 times `if b { 1 } else `, and `{ 1 }`
- **THEN** the reader gives the tree of the file for 100 times, and for 257 times a fault that says that the text is nested too deep

#### Scenario: A block after `else` is a level, and its value another

- **WHEN** a file holds `let a =`, then 128 times or 129 times `if b { 1 } else { `, then `c`, and as many ` }`
- **THEN** the reader gives the tree of the file for 128 times, in which `c` stands 256 levels deep, and for 129 times a fault that says that the text is nested too deep

#### Scenario: A row of 256 parts

- **WHEN** a file holds one of: `let a = b` and 256 times ` + b`; `let a = b` and 256 times `.x`; `let a = b` and 256 times `()`; `let a = b` and 256 times `.m()`
- **THEN** the reader gives the tree of the file, in which `b` stands 256 levels deep

#### Scenario: A row of 257 parts

- **WHEN** a file holds one of: `let a = b` and 257 times ` + b`; `let a = b` and 257 times `.x`; `let a = b` and 257 times `()`; `let a = b` and 257 times `.m()`
- **THEN** the reader gives one fault, at the 257th part, that says that the text is nested too deep

#### Scenario: A row inside parentheses

- **WHEN** a file holds `let a =`, 200 times `(`, `b`, 57 times ` + b`, and 200 times `)`
- **THEN** the reader gives a fault at the 57th ` + b` that says that the text is nested too deep

#### Scenario: A row over a value that is nested in another way

- **WHEN** a file holds `let a = (`, 200 times `!`, `b)`, and 55 times or 56 times `.x`
- **THEN** the reader gives the tree of the file for 55 times, and for 56 times a fault at the 56th `.x` that says that the text is nested too deep: the parentheses, the 200 `!` and the parts of the row are counted together

#### Scenario: A row of two kinds of operators

- **WHEN** a file holds `let a = b * b` and 150 times ` + b * b`
- **THEN** the reader gives the tree of the file: the row holds 301 operators, and its first `b` stands 151 levels deep

#### Scenario: Rows that stand beside each other

- **WHEN** a file holds `let a = [` and 300 times `b + b + b,` and `]`, and 300 lines `let c = b.x.x.x`
- **THEN** the reader gives the tree of the file
