# Spec Delta

## Purpose

Whether the cases of a `match` take every value of its type, and whether each case can be reached. It reads a `match` whose value and whose patterns have the types that the spec `types-of-a-project` asks for.

## ADDED Requirements

### Requirement: The cases of a `match` take every value of its type

A `match` is a fault when a value of its type fits none of its patterns. The fault stands at the value of the `match` and names one such value as a pattern, with `_` in the place of a part that can be any value. Of several variants that are missing it names the one that its enum writes first. An `Int`, a `Text` and a `Decimal` have more values than can be listed, so a `match` of one of them is complete only with a pattern that fits any value. So is one of a type that no pattern can tell apart: a `struct`, a type of a provider, a function, a `Secret`, a `Records` and a `Later`.

#### Scenario: Cases that take every value

- **WHEN** a file holds `enum Size { S, M }`, `enum Shipping { Free, Fixed(Int) }` and `fn f(a: Size, b: Shipping, c: Bool, d: Option<Bool>, e: Int, g: (Size, Bool), h: List<Int>) -> Int { <match> }`, where the match is each of `match a { S => 1, M => 2 }`, `match b { Free => 1, Fixed(n) => n }`, `match c { true => 1, false => 2 }`, `match d { None => 1, Some(true) => 2, Some(false) => 3 }`, `match e { 1 => 1, n => n }`, `match g { (S, _) => 1, (M, true) => 2, (_, false) => 3 }`, `match h { [] => 1, [n] => n, [n, ..rest] => n }` and `match h { all => 1 }`
- **THEN** the check gives no fault

#### Scenario: A variant that no case takes

- **WHEN** a file holds `enum Size { S, M }`, `enum Shipping { Free, Fixed(Int) }` and one of `let a = match S { S => 1 }`, `let a = match Free { Free => 1 }` and `let a = match Fixed(1) { Free => 1, Fixed(1) => 2 }`
- **THEN** the check gives a fault at `S`, at `Free` or at `Fixed(1)` after `match` that names `M`, `Fixed(_)` and `Fixed(_)`

#### Scenario: Several variants that no case takes

- **WHEN** a file holds `enum Size { S, M, L, Xl }` and `let a = match S { M => 1 }`
- **THEN** the check gives one fault, that names `S` and not `L` or `Xl`

#### Scenario: A value inside another

- **WHEN** a file holds `enum Size { S, M }` and one of `let a = match (S, true) { (S, _) => 1, (_, true) => 2 }` and `let a = match Some(S) { None => 1, Some(S) => 2 }`
- **THEN** the check gives a fault that names `(M, false)` or `Some(M)`

#### Scenario: A list of a length that no case takes

- **WHEN** a file holds `let n = [1]` and one of `let a = match n { [] => 1 }`, `let a = match n { [_, ..rest] => 1 }`, `let a = match n { [] => 1, [_, _, ..rest] => 2 }` and `let a = match n { [] => 1, [_] => 2, [_, _] => 3 }`
- **THEN** the check gives a fault that names `[_, ..]`, `[]`, `[_]` or `[_, _, _, ..]`

#### Scenario: Numbers and texts without a case for the rest

- **WHEN** a file holds one of `let a = match 1 { 1 => 1, 2 => 2 }`, `let a = match "a" { "a" => 1 }` and `let a = match true { true => 1 }`
- **THEN** the check gives a fault that names `_`, `_` or `false`

#### Scenario: A value whose type has no pattern of its own

- **WHEN** a file holds `struct Price { amount: Int }` and `fn f(a: Price, b: Decimal, c: Secret, d: cafe24::Category, e: fn(Int) -> Int, g: Records, h: Later<Int>) -> Int { <match> }`, where the match is each of `match a { p => p.amount }`, `match b { _ => 1 }`, `match c { _ => 1 }`, `match d { _ => 1 }`, `match e { _ => 1 }`, `match g { _ => 1 }` and `match h { _ => 1 }`
- **THEN** the check gives no fault

### Requirement: Each case of a `match` can be reached

A case is a fault when each value that fits its pattern fits the pattern of a case before it. The fault stands at the pattern, and says that no value reaches it.

#### Scenario: A case after those that take its values

- **WHEN** a file holds `enum Size { S, M }` and one of `let a = match S { S => 1, M => 2, _ => 3 }`, `let a = match 1 { 1 => 1, 1 => 2, _ => 3 }`, `let a = match 1 { n => 1, 2 => 2 }`, `let a = match (S, 1) { (S, _) => 1, (S, 1) => 2, _ => 3 }` and `let a = match [1] { [] => 1, [_, ..rest] => 2, [_, _] => 3 }`
- **THEN** the check gives one fault, at `_`, at the second `1`, at `2`, at `(S, 1)` or at `[_, _]`, that says that no value reaches it

#### Scenario: A case that takes one value more

- **WHEN** a file holds `enum Size { S, M }` and `let a = match (S, 1) { (S, 1) => 1, (_, 1) => 2, _ => 3 }`
- **THEN** the check gives no fault

### Requirement: A `match` with a fault of a type is not looked at for its cases

When the value or a pattern of a `match` has a fault of its type, the check gives that fault and none on the cases of that `match`.

#### Scenario: A pattern of another type

- **WHEN** a file holds `let a = match 1 { "1" => 1 }`
- **THEN** the check gives one fault, at `"1"`, that names `Int` and `Text`

#### Scenario: A value with a fault

- **WHEN** a file holds `let a = match 1 + "1" { 2 => 1, 2 => 2 }`
- **THEN** the check gives one fault, at `"1"`

#### Scenario: A case whose value has a fault

- **WHEN** a file holds `enum Size { S, M }` and `let a = match S { S => 1 + "1" }`
- **THEN** the check gives two faults: at the `S` after `match` and at `"1"`

### Requirement: The check of one `match` has an end that is near

To tell whether the cases take every value, the check compares rows of patterns, and the rows of one `match` can double with each part of its value. It compares 10,000,000 rows at most for one `match`. Beyond them the check gives one fault at the value of the `match`, which says that it has too many cases to check together and is to be split, and none on its cases.

#### Scenario: A `match` whose rows double

- **WHEN** a file holds a `fn` whose parameter is a tuple of 61 `Bool`, with a `match` of it whose cases are, for each number from 1 to 30, one with `true` at that place and at the place 30 after it and one with `false` at both, then one with `true` and one with `false` at the last place, and `_` at each other place
- **THEN** the check gives that fault, at the parameter after `match`

#### Scenario: A `match` of many variants

- **WHEN** a file holds an enum of 1,000 variants and a `match` with one case for each
- **THEN** the check gives no fault

#### Scenario: Many cases beside a long one

- **WHEN** a file holds a `fn` whose parameter is a pair of a tuple of 4,000 `Int` and an `Int`, with a `match` of it that has one case with a number at each place, 4,000 cases such as `(_, 1)` and a last case `_`; or one whose parameter is a `List<Int>`, with one case of 4,000 numbers, 4,000 cases such as `[1]` and a last case `_`
- **THEN** the check gives that fault, at the parameter after `match`

#### Scenario: Rows that would double after each case was reached

- **WHEN** a file holds the `match` of "A `match` whose rows double" with a last case `_` in the place of its two last cases
- **THEN** the check gives no fault
