# values-of-a-project

## Purpose

What the evaluation of a project gives: a value for each `let` at the top of a file, the things of each `manage` block with their names, and the values of each `environment` block. It reads the trees that the spec `text-of-a-file` gives and the meanings that the spec `names-of-a-project` gives, of a project whose names, types and recursion have no fault. It finds no reference and calls no service.

## Requirements

### Requirement: Each `let` at the top of a file gets a value

A `let` at the top of a file is evaluated whether something uses it or not, and wherever it stands among the items that use it.

#### Scenario: A `let` that nothing uses

- **WHEN** a file holds `let a = div(1, 0)` and nothing else
- **THEN** the evaluation gives a fault at `div(1, 0)`

#### Scenario: A value that stands after its use, and one of another file

- **WHEN** `main.pleand` holds `let a = b + catalog::prices::base` and after it `let b = 1`, and `catalog/prices.pleand` holds `let base = 2`
- **THEN** the value of `a` is 3

### Requirement: The body of a function is evaluated when the function is called

This holds for a `fn` and for a function between pipes. A call gives each parameter the value of its argument.

#### Scenario: A function that nothing calls

- **WHEN** a file holds `fn f(n: Int) -> Int { div(n, 0) }` and `let g: fn(Int) -> Int = |n| div(n, 0)`
- **THEN** the evaluation gives no fault

#### Scenario: Two calls with other arguments

- **WHEN** a file holds `fn f(n: Int, m: Int) -> Int { n - m }`, `let g: fn(Int, Int) -> Int = |n, m| n - m` and `let a = [f(5, 3), f(3, 5), g(5, 3), g(3, 5)]`
- **THEN** the value of `a` is `[2, -2, 2, -2]`

### Requirement: A function reads the names that were in reach where it was written

A function between pipes keeps the values that its names had when it was made. A `fn`, a variant that holds values, and a built-in function are values too, and calling one through another name gives what calling it gives.

#### Scenario: Two functions from one place

- **WHEN** a file holds `fn adder(n: Int) -> fn(Int) -> Int { |x| x + n }`, `let two = adder(2)`, `let ten = adder(10)` and `let a = (two(1), ten(1))`
- **THEN** the value of `a` is `(3, 11)`

#### Scenario: A `fn`, a variant and a built-in function that are handed on

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }`, `fn double(n: Int) -> Int { n * 2 }`, `let half = div`, `let a = [1, 2].map(double)`, `let b = [1, 2].map(Fixed)` and `let c = half(7, 2)`
- **THEN** the values are `[2, 4]`, `[Fixed(1), Fixed(2)]` and 3

#### Scenario: A `fn` of another file that reads a name of its own file

- **WHEN** `catalog/prices.pleand` holds `let base = 100` and `fn more(n: Int) -> Int { base + n }`, and `main.pleand` holds `let base = 1` and `let a = catalog::prices::more(5)`
- **THEN** the value of `a` is 105

### Requirement: `+`, `-` and `*` over `Int` give an `Int` of 64 bits or a fault

They give the sum, the difference and the product, and `-` before a value gives its negation. A result that 64 bits with a sign do not hold is a fault at the operation, whose message writes the operation with its values.

#### Scenario: Results that fit

- **WHEN** a file holds `let a = 2 + 3 * 4 - 1`, `let b = 7`, `let c = -b` and `let d = -9223372036854775807 - 1`
- **THEN** the values of `a`, `c` and `d` are 13, -7 and -9223372036854775808

#### Scenario: Results that do not

- **WHEN** a file holds `let least = -9223372036854775807 - 1` and one of `let a = 9223372036854775807 + 1`, `let a = least - 1`, `let a = 9223372036854775807 * 2` and `let a = -least`
- **THEN** the evaluation gives one fault, at the value of `a`, that says that the result leaves the 64 bits of an `Int` and writes `9223372036854775807 + 1`, `-9223372036854775808 - 1`, `9223372036854775807 * 2` or `-(-9223372036854775808)`

### Requirement: `div` rounds toward zero, and `rem` gives what `div` leaves

`rem(a, b)` is 0 or has the sign of `a`. A second number that is 0 is a fault at the call, and so is the one quotient that 64 bits do not hold.

#### Scenario: Each pair of signs

- **WHEN** a file holds `let a = [div(7, 2), div(-7, 2), div(7, -2), div(-7, -2)]` and `let b = [rem(7, 2), rem(-7, 2), rem(7, -2), rem(-7, -2)]`
- **THEN** the values are `[3, -3, -3, 3]` and `[1, -1, 1, -1]`

#### Scenario: A division by zero

- **WHEN** a file holds one of `let a = div(7, 0)` and `let a = rem(7, 0)`
- **THEN** the evaluation gives a fault at the call that says that it divides by zero and writes `div(7, 0)` or `rem(7, 0)`

#### Scenario: The least `Int` and -1

- **WHEN** a file holds `let least = -9223372036854775807 - 1`, `let a = rem(least, -1)` and `let b = div(least, -1)`
- **THEN** the value of `a` is 0, and the evaluation gives one fault, at `div(least, -1)`, that says that the result leaves the 64 bits of an `Int`

### Requirement: `+`, `-` and `*` over `Decimal` are exact, and a result of more than 38 digits is a fault

The digits of a `Decimal` are counted before and after its point together, without the zeros before its first digit on the left of the point and without the zeros at its end on the right of it. No result is rounded. The fault stands at the operation, and its message writes the operation with its values.

#### Scenario: Results that a binary number would miss

- **WHEN** a file holds `let a = 0.1 + 0.2 == 0.3`, `let b = 1.1 * 1.1`, `let c = 1.0 - 0.9`, `let d = 1.5` and `let e = -d`
- **THEN** the values of `a`, `b`, `c` and `e` are `true`, 1.21, 0.1 and -1.5

#### Scenario: Products of 38 and of 39 digits

- **WHEN** a file holds `let a = 0.0000000000000000001 * 0.0000000000000000001` and `let b = 1.0000000000000000001 * 1.0000000000000000001`, whose factors have 19 places, and `let c = 0.0000000000000000001 * 0.00000000000000000001`, whose factors have 19 and 20
- **THEN** the value of `a` is 1 at the 38th place after the point, and the evaluation gives two faults, at the values of `b` and of `c`, that say that the result has more than 38 digits and write both factors

#### Scenario: A sum and a difference of 39 digits, and zeros that are not counted

- **WHEN** a file holds `let big = 99999999999999999999999999999999999999.0`, which has 38 digits before its point, `let a = big - 1.0`, `let b = big + 1.0`, `let c = 0.50 * 0.20` and `let d = -big - 1.0`
- **THEN** the value of `a` is 99999999999999999999999999999999999998, the value of `c` is 0.1, and the evaluation gives two faults, at the values of `b` and of `d`

### Requirement: `round` gives a `Decimal` with as many places as it is asked for

A half is rounded away from zero. A `Decimal` with no more places than asked is given as it is. Fewer than 0 places are a fault at the call.

#### Scenario: Halves and places

- **WHEN** a file holds `let a = [round(2.345, 2), round(2.5, 0), round(-2.5, 0), round(2.4, 0), round(1.5, 3), round(1.5, 100)]`
- **THEN** the value is the list of 2.35, 3, -3, 2, 1.5 and 1.5

#### Scenario: Places below zero

- **WHEN** a file holds `let a = round(12345.0, -2)`
- **THEN** the evaluation gives a fault at the call that says that `round` takes 0 places or more and names -2

### Requirement: `<`, `<=`, `>` and `>=` compare numbers by their size and texts by their characters

Two `Text` are compared by the code points of Unicode, from the first that differs, and a text that ends before a difference is the smaller one.

#### Scenario: Numbers

- **WHEN** a file holds `let a = [1 < 2, 2 < 2, 2 <= 2, 3 <= 2, 3 > 2, 2 > 2, 2 >= 2, 2 >= 3, -2 < -1]` and `let b = [1.5 < 1.25, 1.25 < 1.5, 10.0 > 9.9, -1.5 < 1.0, 1.50 <= 1.5, 1.5 >= 1.50, 1.25 >= 1.5]`
- **THEN** the values are `[true, false, true, false, true, false, true, false, true]` and `[false, true, true, true, true, true, false]`

#### Scenario: Texts

- **WHEN** a file holds `let a = ["B" < "a", "a" < "ab", "ab" < "b", "가" < "나", "z" < "가", "a" < "a"]` and `let b = ["a" <= "a", "b" <= "a", "b" > "a", "a" > "a", "a" >= "a", "a" >= "b"]`
- **THEN** the values are `[true, true, true, true, true, false]` and `[true, false, true, false, true, false]`

### Requirement: `==` compares what two values hold

It is true when both sides hold the same: the same number, the same characters, the same variant with equal values, and lists, tuples and records with equal parts in the same places. Two things are equal when the same fields of both are written, with equal values. `!=` gives the opposite.

#### Scenario: Values that hold no other

- **WHEN** a file holds `let a = [1 == 1, 1 == 2, 1 != 1, 1 != 2]`, `let b = [9.90 == 9.9, 9.9 == 9.8]`, `let c = ["a" == "a", "a" == "A"]` and `let d = [true == true, true == false, Fail == Fail, Fail == Revert]`
- **THEN** the values are `[true, false, false, true]`, `[true, false]`, `[true, false]` and `[true, false, true, false]`

#### Scenario: Values that hold others

- **WHEN** a file holds `struct Price { amount: Int, discount: Option<Int> }`, `let a = [(1, "a")] == [(1, "a")]`, `let b = [1, 2] == [2, 1]`, `let c = [1] == [1, 1]`, `let d = [Some(1) == None, Some(1) == Some(1), Some(1) == Some(2)]`, `let e = [(1, 2) == (1, 3), (1, 2) == (2, 1)]`, `let f = Price { amount: 1 } == Price { amount: 1, discount: None }` and `let g = Price { amount: 1 } == Price { amount: 2 }`
- **THEN** the values are `true`, `false`, `false`, `[false, true, false]`, `[false, false]`, `true` and `false`

#### Scenario: Things

- **WHEN** a file holds `let tee = cafe24::Product { code: "T", name: "T", price: 1 }`, `let a = tee == cafe24::Product { code: "T", name: "T", price: 1 }`, `let b = tee == cafe24::Product { code: "T", name: "T", price: 1, stock: 0 }` and `let c = tee == cafe24::Product { code: "T", name: "T", price: 2 }`
- **THEN** the values of `a`, `b` and `c` are `true`, `false` and `false`

### Requirement: `if`, `match`, `&&` and `||` evaluate only the part that they need

An `if` evaluates one of its sides, and a `match` the value of one case. `&&` evaluates its right side when the left is `true`, and `||` when the left is `false`. Everything else that an expression holds is evaluated, and so is each `let` line of a block, whether something uses it or not.

#### Scenario: A division that is kept from zero

- **WHEN** a file holds `let n = 0`, `let a = if n == 0 { 0 } else { div(1, n) }`, `let b = match n { 0 => 0, m => div(1, m) }`, `let c = n != 0 && div(1, n) > 0` and `let d = n == 0 || div(1, n) > 0`
- **THEN** the values of `a`, `b`, `c` and `d` are 0, 0, `false` and `true`

#### Scenario: Each pair of sides

- **WHEN** a file holds `let a = [true && true, true && false, false && true, false || true, true || false, false || false, !true, !false]` and `let b = if false { 1 } else if true { 2 } else { 3 }`
- **THEN** the values are `[true, false, false, true, true, false, false, true]` and 2

#### Scenario: A line of a block that nothing uses

- **WHEN** a file holds `let a = { let b = div(1, 0); 1 }`
- **THEN** the evaluation gives a fault at `div(1, 0)`

#### Scenario: A part that nothing reads

- **WHEN** a file holds `struct Pair { one: Int, two: Int }`, `fn one(n: Int) -> Int { 1 }` and one of `let a = one(div(1, 0))`, `let a = [1, div(1, 0)].len()`, `let a = match (1, div(1, 0)) { (n, _) => n }` and `let a = Pair { one: 1, two: div(1, 0) }.one`
- **THEN** the evaluation gives a fault at `div(1, 0)`

### Requirement: A `match` gives the value of the first case that fits

The cases are tried in their order. A pattern fits a value when each part of it that is no name and no `_` is equal to the part of the value at its place, and a list when its length fits too. A name of the pattern stands for the part of the value at its place, and the name after `..` for the list of the values that are left.

#### Scenario: Each kind of pattern

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }`, `fn f(n: Int) -> Text { match n { 1 => "one", -1 => "less", _ => "more" } }`, `fn g(s: Shipping) -> Int { match s { Free => 0, Fixed(n) => n } }`, `fn h(p: (Text, Bool)) -> Int { match p { ("a", true) => 1, ("a", _) => 2, (_, held) => if held { 3 } else { 4 } } }`, `let a = [1, -1, 5].map(f)`, `let b = [Free, Fixed(7)].map(g)` and `let c = [("a", true), ("a", false), ("b", true), ("b", false)].map(h)`
- **THEN** the values are `["one", "less", "more"]`, `[0, 7]` and `[1, 2, 3, 4]`

#### Scenario: Lists

- **WHEN** a file holds `fn f(n: List<Int>) -> List<Int> { match n { [] => [0], [one] => [one, one], [one, two] => [two, one], [_, ..rest] => rest } }` and `let a = [[], [1], [1, 2], [1, 2, 3]].map(f)`
- **THEN** the value of `a` is `[[0], [1, 1], [2, 1], [2, 3]]`

#### Scenario: Two cases that fit

- **WHEN** a file holds `let a = match (1, 2) { (1, _) => "first", (_, 2) => "second", _ => "none" }`
- **THEN** the value of `a` is `"first"`

### Requirement: An expression in a text stands for its written form

A `Text` is put in as it is, an `Int` with its digits and `-` before it when it is below 0, a `Decimal` the same way without zeros at its end after the point and without a point that no digit follows, and a variant as its name.

#### Scenario: Each type that a text takes

- **WHEN** a file holds `enum Size { S, M }`, `let name = "기본"`, `let size = M` and `let a = "{name}: {12} {-5} {9.90} {10.0} {-0.5} {size} {Fail}"`
- **THEN** the value of `a` is `"기본: 12 -5 9.9 10 -0.5 M Fail"`

### Requirement: A record holds the fields that it writes and those of the value after `..`

A field that is written stands in place of the one of the value after `..`. A field of a `struct` that is left out, which is one whose type is an `Option`, is `None`. A field of a thing that is left out is held as left out, also when the value after `..` left it out, and an assigned field is never held.

#### Scenario: A field that is left out of a `struct`, and one that is written again

- **WHEN** a file holds `struct Price { amount: Int, discount: Option<Int> }`, `let price = Price { amount: 9000 }`, `let a = price.discount`, `let sale = Price { discount: Some(500), ..price }` and `let b = (sale.amount, sale.discount)`
- **THEN** the values of `a` and `b` are `None` and `(9000, Some(500))`

#### Scenario: A thing that is written from another

- **WHEN** `main.pleand` holds `let tee = cafe24::Product { code: "T", name: "T", price: 1 }` and `manage shop { tee, more: cafe24::Product { code: "M", stock: 4, ..tee } }`
- **THEN** `tee` holds the fields `code`, `name` and `price`, and `more` holds `code` with `"M"`, `name` with `"T"`, `price` with 1 and `stock` with 4, and neither holds `category` or `number`

### Requirement: A field of a thing is read as written, as left out, or as assigned later

Reading a required field gives its value. Reading an optional field gives `Some` of its value when it is written, and `None` when it was left out. Reading an assigned field gives a value that names the thing and the field, and no number.

#### Scenario: An optional field

- **WHEN** a file holds `let tee = cafe24::Product { code: "T", name: "T", price: 1, stock: 4 }`, `let a = (tee.price, tee.stock)` and `let b = cafe24::Product { stock: 0, ..tee }.category`
- **THEN** the values of `a` and `b` are `(1, Some(4))` and `None`

#### Scenario: An assigned field

- **WHEN** a file holds `let tops = cafe24::Category { name: "상의" }` and `let a = tops.number`
- **THEN** the value of `a` names the field `number` of a thing that is equal to `tops`

### Requirement: A function over a list goes through the list in its order

| Function | Gives |
| --- | --- |
| `map` | What the function gives for each value |
| `filter` | The values for which the function gives `true` |
| `flat_map` | The lists that the function gives for each value, put together |
| `fold` | What the function gives for the last value, where it takes the start for the first value and what it gave before for each other one; the start when the list is empty |
| `zip` | A pair for each place, of the values of both lists there |
| `contains` | Whether a value of the list is equal to the one given |
| `len` | How many values the list holds |

#### Scenario: Each function

- **WHEN** a file holds `let n = [1, 2, 3]`, `let a = n.map(|x| x * 2)`, `let b = n.filter(|x| x != 2)`, `let c = n.flat_map(|x| [x, -x])`, `let d = n.fold("0", |all, x| "{all}{x}")`, `let e = n.zip(["a", "b", "c"])`, `let f = [n.contains(3), n.contains(4)]` and `let g = n.len()`
- **THEN** the values are `[2, 4, 6]`, `[1, 3]`, `[1, -1, 2, -2, 3, -3]`, `"0123"`, `[(1, "a"), (2, "b"), (3, "c")]`, `[true, false]` and 3

#### Scenario: An empty list

- **WHEN** a file holds `let n: List<Int> = []`, `let a = n.map(|x| div(x, 0))`, `let b = n.filter(|x| true)`, `let c = n.flat_map(|x| [x])`, `let d = n.fold(5, |sum, x| sum + x)`, `let e = n.zip(n)`, `let f = n.contains(1)` and `let g = n.len()`
- **THEN** the values are `[]`, `[]`, `[]`, 5, `[]`, `false` and 0

#### Scenario: A list of a list

- **WHEN** a file holds `let a = [[1, 2], [], [3]].flat_map(|x| x)`
- **THEN** the value of `a` is `[1, 2, 3]`

### Requirement: `zip` takes two lists of one length

Two lists of different lengths are a fault at the call that names both lengths.

#### Scenario: A second list that is shorter, and one that is longer

- **WHEN** a file holds one of `let a = [1, 2, 3].zip(["a"])` and `let a = [1].zip(["a", "b", "c"])`
- **THEN** the evaluation gives a fault at the call that names the lengths 3 and 1, or 1 and 3

### Requirement: `range` gives each number from the first to the one before the second

It gives an empty list when the second number is not larger than the first.

#### Scenario: Four ranges

- **WHEN** a file holds `let a = [range(1, 4), range(-1, 1), range(2, 2), range(4, 1)]`
- **THEN** the value is `[[1, 2, 3], [-1, 0], [], []]`

### Requirement: A secret is held by its name

`secret` gives a value that holds the name, and `postgres` one that holds that secret. The evaluation reads no variable of the environment.

#### Scenario: A name that is computed

- **WHEN** `project.pleand` holds `environment develop { records: postgres(secret("RECORDS_{1 + 1}")) }`, and the process has no variable `RECORDS_2`, or one with a value
- **THEN** the value of `records` holds the secret of the name `RECORDS_2` and no value of a variable, and the evaluation gives no fault

### Requirement: A `manage` block gives its things with their names, in the order of its entries

A name that stands alone names its own value, and an entry with a value names that value. `..` gives each pair of its list in the order of the list: the text is the name, and the other part the thing.

#### Scenario: Each form of an entry

- **WHEN** `main.pleand` holds `let tops = cafe24::Category { name: "A" }`, `let more = ["b", "c"].map(|key| (key, cafe24::Category { name: key }))` and `manage shop { ..more, tops, other: cafe24::Category { name: "D" } }`
- **THEN** the block `shop` gives `b`, `c`, `tops` and `other`, in that order, which are the categories with the names `"b"`, `"c"`, `"A"` and `"D"`

#### Scenario: Two blocks, and one without an entry

- **WHEN** `main.pleand` holds `let tops = cafe24::Category { name: "A" }`, `manage shop { tops }`, `manage other { tops }` and `manage empty { }`
- **THEN** the evaluation gives three blocks: `shop` and `other` with one thing each, named `tops`, and `empty` with none

### Requirement: A name that `..` gives is one that an entry could be written with

A name that the reader would not take as the name of an entry, as the spec `text-of-a-file` says, is a fault at the value after `..` that writes the name as a file writes a text: `\n` stands for an end of line.

#### Scenario: Texts that are no name of an entry

- **WHEN** `main.pleand` holds `manage shop { ..[("<name>", cafe24::Category { name: "A" })] }`, where the name is each of nothing, `Tee`, `tee S`, `1tee`, `tee-s`, `상의` and `let`
- **THEN** the evaluation gives a fault at the list that says that an entry cannot have that name, and writes it

#### Scenario: A name with an end of line

- **WHEN** `main.pleand` holds the same with the name `tee\nS`
- **THEN** the message of the fault holds `"tee\nS"`, and is one line

#### Scenario: Texts that are

- **WHEN** `main.pleand` holds the same with each of `tee`, `_tee`, `tee_S` and `t1`
- **THEN** the evaluation gives no fault

### Requirement: No two things of one block have one name

A name that a block has already is a fault at the later of the two entries that names the name. One list after `..` that gives a name twice is a fault at that list.

#### Scenario: A name that is there already

- **WHEN** `main.pleand` holds `let tee = cafe24::Category { name: "A" }`, `let more = [("tee", cafe24::Category { name: "B" })]` and one of `manage shop { tee, ..more }`, `manage shop { ..more, tee }`, `manage shop { ..more, ..more }` and `manage shop { ..[("tee", tee), ("tee", tee)] }`
- **THEN** the evaluation gives one fault that names `tee`: at `more`, at `tee`, at the second `more`, or at the list

#### Scenario: One name in two blocks

- **WHEN** `main.pleand` holds `let tee = cafe24::Category { name: "A" }`, `manage shop { ..[("tee", tee)] }` and `manage other { tee }`
- **THEN** the evaluation gives no fault

### Requirement: An `environment` block gives each of its entries a value

The values stand under the names of the entries, and are computed as those of any other item. An `on_drift` that is left out is `Fail`.

#### Scenario: An environment with a target

- **WHEN** `project.pleand` holds `environment develop { on_drift: Revert, shop: cafe24::Shop { mall: "test-{names::mall}", app: secret("APP") } }`, and `names.pleand` holds `let mall = "mall"`
- **THEN** the block `develop` gives `on_drift` with `Revert`, and `shop` with a `Shop` whose `mall` is `"test-mall"` and whose `app` is the secret of the name `APP`

#### Scenario: An environment without `on_drift`

- **WHEN** `project.pleand` holds `environment develop { records: postgres(secret("A")) }`
- **THEN** the block `develop` gives `records` with that value and `on_drift` with `Fail`

#### Scenario: An entry that cannot be computed

- **WHEN** `project.pleand` holds `environment develop { shop: cafe24::Shop { mall: "{div(1, 0)}", app: secret("APP") } }`
- **THEN** the evaluation gives a fault at `div(1, 0)`

### Requirement: One mistake gives one fault

The evaluation of a `let` at the top or of an entry ends at its first fault. The parts of an expression are evaluated in the order in which they are written, each before the expression that takes it. The other items are evaluated all the same. An item that uses the value of one with a fault gets none of its own, and a place that is reached from several items gets one fault, for the first of them in the order of the files and of their items.

#### Scenario: Two items with a fault each

- **WHEN** a file holds `let a = div(1, 0)` and `let b = div(2, 0)`
- **THEN** the evaluation gives two faults, at `div(1, 0)` and at `div(2, 0)`, in that order

#### Scenario: An item that uses one with a fault

- **WHEN** `main.pleand` holds `let b = a + 1`, `let a = div(1, 0)` and `manage shop { ..[("tee_{b}", cafe24::Category { name: "A" })] }`
- **THEN** the evaluation gives one fault, at `div(1, 0)`

#### Scenario: One place that two items reach

- **WHEN** a file holds `fn f(n: Int) -> Int { div(n, 0) }`, `let a = f(1)` and `let b = f(2)`
- **THEN** the evaluation gives one fault, at `div(n, 0)`, that writes `div(1, 0)`

#### Scenario: One place that items of two files reach

- **WHEN** `catalog/prices.pleand` holds `fn f(n: Int) -> Int { div(n, 0) }` and `let a = f(1)`, and `main.pleand` holds `let b = catalog::prices::f(2)`
- **THEN** the evaluation gives one fault, at `div(n, 0)`, that writes `div(1, 0)`

#### Scenario: Two faults in one item

- **WHEN** `main.pleand` holds one of `let a = [div(1, 0), div(2, 0)]`, `let a = div(div(1, 0), 0)` and `manage shop { tee: cafe24::Category { name: "{div(1, 0)} {div(2, 0)}" } }`
- **THEN** the evaluation gives one fault, at `div(1, 0)`

### Requirement: A fault in a function names the item that called it

When a fault stands outside the `let` or the entry whose value was computed, its message names that `let`, or that entry with its block, and its file. An entry that starts with `..` is named by its line. When the fault stands inside, the message names no item.

#### Scenario: A `let` and an entry that call a function of another file

- **WHEN** `catalog/prices.pleand` holds `fn half(n: Int) -> Int { div(n, 0) }`, and `main.pleand` holds one of `let a = catalog::prices::half(4)` and `manage shop { tee: cafe24::Product { code: "T", name: "T", price: catalog::prices::half(4) } }`
- **THEN** the evaluation gives a fault at `div(n, 0)` of `catalog/prices.pleand` whose message names `a`, or `tee` of `shop`, and `main.pleand`

#### Scenario: A list after `..` that calls a function of another file

- **WHEN** `catalog/tees.pleand` holds `fn all(n: Int) -> List<(Text, cafe24::Category)> { [("tee", cafe24::Category { name: "{div(1, n)}" })] }`, and `main.pleand` holds on its three lines `manage shop {`, `..catalog::tees::all(0)` and `}`
- **THEN** the evaluation gives a fault at `div(1, n)` whose message names `..` on line 2 of `shop`, and `main.pleand`

#### Scenario: A fault inside the item

- **WHEN** `main.pleand` holds `let a = div(4, 0)` or `manage shop { tee: cafe24::Category { name: "{div(4, 0)}" } }`
- **THEN** the message of the fault holds neither `main.pleand` nor the name of the item

### Requirement: An evaluation takes 1,000,000,000 steps at most

The evaluation of a project counts at least one step for each expression that it evaluates, for each value that it gives to a function or compares, and for each 32 bytes of a text that it compares. The count depends on the files of the project alone. Two sides of a comparison that are one and the same value are equal without a look into them. Beyond the limit the evaluation of the whole project ends with one more fault, at the expression that it was evaluating, that names the limit.

#### Scenario: A comparison that doubles with each line

- **WHEN** a file holds `let a0 = (1, 1)` and `let b0 = (1, 1)`, for each number from 1 to 60 the lines such as `let a1 = (a0, a0)` and `let b1 = (b0, b0)`, and `let same = a60 == b60`
- **THEN** the evaluation gives one fault, at `a60 == b60`, that says that the project takes more than 1,000,000,000 steps

#### Scenario: Each other kind of work

- **WHEN** a file holds `fn twice(n: List<Int>) -> Int { match n { [] => 1, [_, ..rest] => twice(rest) + twice(rest) } }`, `let many = range(0, 100000)`, `fn long(start: Text) -> Text { range(0, 20).fold(start, |all, x| "{all}{all}") }`, and one of `let a = twice(range(0, 60))`, `let a = many.map(|x| many.filter(|y| false).len())`, `let a = many.map(|x| many.contains(-1))` and `let a = { let one = long("a"); let two = long("a"); many.map(|x| one == two) }`
- **THEN** the evaluation gives one fault that says that the project takes more than 1,000,000,000 steps

#### Scenario: A value that is compared with itself

- **WHEN** a file holds the lines of `a0` to `a60` of the scenario before and `let same = a60 == a60`
- **THEN** the value of `same` is `true`

#### Scenario: One project twice

- **WHEN** a project whose evaluation meets the limit is evaluated twice
- **THEN** both evaluations give the same fault at the same place

#### Scenario: 3,000 values that are each looked for in 3,000

- **WHEN** a file holds `let codes = range(0, 3000).map(|n| "TEE-{n}")` and `let found = codes.map(|code| codes.filter(|other| other == code).len())`
- **THEN** `found` is a list of 3,000 times 1

#### Scenario: A fault before the limit, and one after it

- **WHEN** a file holds `let y = div(1, 0)`, after it the lines of the first scenario, and after them `let z = div(2, 0)`
- **THEN** the evaluation gives two faults, at `div(1, 0)` and at `a60 == b60`

### Requirement: An evaluation holds 10,000,000 values at most

The evaluation counts each value that a list, a tuple, a record, a variant or a function holds, one for each text and one more for each 32 bytes of it, and each value and each call that waits for another one. Each counts until the evaluation of the project ends, but those that wait count only while they do. Beyond the limit the evaluation of the whole project ends with one more fault, at the expression that it was evaluating, that names the limit. The count depends on the files of the project alone, and is taken before the values are made.

#### Scenario: A list that no computer holds

- **WHEN** a file holds `let a = range(1, 9000000000000000000).len()` and after it `let z = div(1, 0)`
- **THEN** the evaluation gives one fault, at `range(1, 9000000000000000000)`, that says that the project holds more than 10,000,000 values

#### Scenario: A text and a list that double with each line

- **WHEN** a file holds one of two: `let a0 = "ab"` and for each number from 1 to 60 a line such as `let a1 = "{a0}{a0}"`; or `let a0 = [1, 1]` and for each number from 1 to 60 a line such as `let a1 = [a0, a0].flat_map(|x| x)`
- **THEN** the evaluation gives one fault that says that the project holds more than 10,000,000 values

#### Scenario: Each kind of value that holds another

- **WHEN** a file holds `struct Price { amount: Int }`, `enum Shipping { Free, Fixed(Int) }` and `let a = range(0, 4000000).map(|n| <value>)`, where the value is each of `n`, `(n, 1)`, `Price { amount: n }`, `Fixed(n)`, `"{n}"` and `{ let more: fn(Int) -> Int = |m| m + n; more }`
- **THEN** the evaluation gives no fault for `n`, and for each of the others one that says that the project holds more than 10,000,000 values

#### Scenario: Values that nothing needs any more

- **WHEN** a file holds `let a = range(0, 4000).map(|n| range(0, 4000).len())`
- **THEN** the evaluation gives one fault that says that the project holds more than 10,000,000 values

#### Scenario: Two recursions of 1,000,000 calls, one after the other

- **WHEN** a file holds `fn total(n: List<Int>) -> Int { match n { [] => 0, [first, ..rest] => first + total(rest) } }`, `let a = total(range(0, 1000000))` and `let b = total(range(0, 1000000))`
- **THEN** the values of `a` and `b` are 499999500000

#### Scenario: A recursion of 5,000,000 calls

- **WHEN** a file holds the same `total` and `let a = total(range(0, 5000000))`
- **THEN** the evaluation gives one fault that says that the project holds more than 10,000,000 values

#### Scenario: 10,000 things

- **WHEN** `main.pleand` holds `let tops = cafe24::Category { name: "A" }`, `fn tee(n: Int) -> cafe24::Product { cafe24::Product { code: "TEE-{n}", name: "티셔츠 {n}", price: 9000, category: tops } }` and `manage shop { tops, ..range(0, 10000).map(|n| ("tee_{n}", tee(n))) }`
- **THEN** the block `shop` gives 10,001 things
