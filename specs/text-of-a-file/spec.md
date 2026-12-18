# text-of-a-file

## Purpose

What the text of a `.pleand` file may be. The reader takes the text of one file and gives its tree, or one fault with its place. It does not say what a tree means: the types, the names that are found and the recursion are other specs.

## Requirements

### Requirement: A file is a text of UTF-8 that is read as words

The reader takes the bytes of a file as UTF-8 and reads them as words: names, numbers, texts and signs. Spaces, tabs, carriage returns and ends of lines separate words and mean nothing else. `//` starts a comment that ends with the line, and a comment is no word. A character that starts no word is a fault.

#### Scenario: A comment and blank lines between items

- **WHEN** a file holds `let a = 1`, a blank line, a line `// the price`, `let b = 2` and `let c = "x"`
- **THEN** its tree holds the three items `a`, `b` and `c` and nothing else

#### Scenario: Tabs and lines that end with a carriage return

- **WHEN** a file holds `let`, a tab, `a = 1`, a carriage return, an end of line, and `let b = 2`
- **THEN** its tree holds the two items `a` and `b`

#### Scenario: Bytes that are not UTF-8

- **WHEN** a file holds a byte sequence that is not UTF-8
- **THEN** the reader gives a fault that says that the file is not UTF-8

#### Scenario: A character that starts no word

- **WHEN** a file holds `let a = 1 @ 2`
- **THEN** the reader gives a fault at the `@`

### Requirement: A name is ASCII, and its first character says what it names

A name starts with a letter of ASCII or `_` and goes on with letters of ASCII, digits and `_`. Where a value, a function, a parameter, a field, an entry, a module, a target or an environment is named, the name starts with a lower-case letter or `_`. Where a type or a variant is declared, its name starts with an upper-case letter. `use`, `let`, `fn`, `struct`, `enum`, `match`, `if`, `else`, `manage`, `environment`, `true` and `false` are no names.

#### Scenario: An upper-case name where a lower-case one is expected

- **WHEN** a file holds one of `let Tops = 1`, `fn Fee() -> Int { 0 }`, `fn fee(Amount: Int) -> Int { 0 }`, `struct Price { Amount: Int }`, `let a = Price { Amount: 1 }`, `manage shop { Tops: tops }`, `use Catalog::tee`, `manage Shop { }` and `environment Develop { }`
- **THEN** the reader gives a fault at that name that says that such a name starts with a lower-case letter

#### Scenario: A lower-case name where a type or a variant is declared

- **WHEN** a file holds one of `enum size { S }`, `struct price { amount: Int }` and `enum Size { s }`
- **THEN** the reader gives a fault at that name that says that such a name starts with an upper-case letter

#### Scenario: A keyword where a name is expected

- **WHEN** a file holds `let`, one of the twelve words that are no names, and `= 1`
- **THEN** the reader gives a fault at that word

#### Scenario: A letter outside ASCII in a name

- **WHEN** a file holds `let 상의 = 1`, or `let top상의 = 1`
- **THEN** the reader gives a fault at the first character outside ASCII

### Requirement: A number is an `Int` or a `Decimal`

A row of digits is an `Int`. A row of digits, `.`, and a row of digits is a `Decimal`. An `Int` that does not fit 64 bits with a sign is a fault. A `Decimal` of more than 38 digits is a fault, where the digits before and after the point are counted together, without the zeros before its first digit on the left of the point and without the zeros at its end on the right of it. A number carries no sign of its own: `-` before it is an operator.

#### Scenario: A whole number

- **WHEN** a file holds `let price = 12000`
- **THEN** the value of `price` is the `Int` 12000

#### Scenario: A decimal number

- **WHEN** a file holds `let rate = 9.90`
- **THEN** the value of `rate` is a `Decimal` with the digits `9.90`

#### Scenario: A whole number beyond 64 bits

- **WHEN** a file holds `let big = 9223372036854775808`
- **THEN** the reader gives a fault at the number

#### Scenario: A decimal number of 38 and of 39 digits

- **WHEN** a file holds `let long =` and one of: `1.` and 37 times `1`; `0.` and 38 times `1`; 38 times `9` and `.0`; `00` before and `00` after the first of them; `1.` and 38 times `1`; `0.` and 39 times `1`; 39 times `9` and `.0`; `1`, 38 times `0` and `.0`; `0.`, 38 times `0` and `1`
- **THEN** the reader gives the tree of the file for the first four, and for the last five a fault at the number that says that a `Decimal` holds 38 digits

#### Scenario: A point without digits after it

- **WHEN** a file holds `let rate = 9.`
- **THEN** the reader gives a fault after the point

#### Scenario: A number after `-`

- **WHEN** a file holds `let debt = -5`
- **THEN** the value of `debt` is the negation of the `Int` 5

### Requirement: A text stands between double quotes on one line

A text starts and ends with `"` on one line and holds any other character of Unicode. `\{`, `\}`, `\"`, `\\` and `\n` stand for `{`, `}`, `"`, `\` and an end of line, and `\` before any other character is a fault. `{` starts an expression that ends at the `}` that closes it, and that expression holds no text. A `}` that closes no expression is a fault.

#### Scenario: Characters outside ASCII and each escape

- **WHEN** a file holds `let name = "기본 \"셔츠\" \{A\} \\\n"`
- **THEN** the value of `name` is one text, without an expression in it, of the characters `기본 "셔츠" {A} \` and an end of line

#### Scenario: An expression inside a text

- **WHEN** a file holds `let code = "TEE-{size}"`
- **THEN** the value of `code` is a text with the part `TEE-` and the expression `size`

#### Scenario: A text that is not closed on its line

- **WHEN** a line holds `let name = "기본` and the next line holds `셔츠"`
- **THEN** the reader gives a fault that says that the text is not closed, at the `"` that opens it

#### Scenario: An unknown escape

- **WHEN** a file holds `let name = "a\qb"`
- **THEN** the reader gives a fault at `\q`

#### Scenario: A text inside an expression of a text

- **WHEN** a file holds `let code = "TEE-{pick("S")}"`
- **THEN** the reader gives a fault at the `"` inside the braces

#### Scenario: A closing brace alone

- **WHEN** a file holds `let code = "TEE-}"`
- **THEN** the reader gives a fault at the `}` that says that `\}` writes the character

### Requirement: A file is a row of items

A file holds items and nothing else. An item starts with `use`, `let`, `fn`, `struct`, `enum`, `manage` or `environment`. A `let` at the top of a file ends where the next item starts or the file ends.

#### Scenario: An empty file

- **WHEN** a file holds no word
- **THEN** its tree holds no item

#### Scenario: A word that starts no item

- **WHEN** a file holds `tops = 1`
- **THEN** the reader gives a fault at `tops` that names the words that start an item

#### Scenario: A `let` that runs over two lines

- **WHEN** a file holds `let a = f` and on the next line `(1, 2)`, and then `let b = 3`
- **THEN** the value of `a` is the call of `f` with `1` and `2`, and `b` is the next item

### Requirement: `use` brings names of a module in

`use` is followed by a path of names joined by `::`. The path ends with one name, or with `::` and one name or more between braces.

#### Scenario: Several names of one module

- **WHEN** a file holds `use cafe24::{Category, Product}`
- **THEN** the item brings `Category` and `Product` of the module `cafe24` in

#### Scenario: One name

- **WHEN** a file holds `use catalog::tees::tee`
- **THEN** the item brings `tee` of the module `catalog::tees` in

#### Scenario: A path of one name

- **WHEN** a file holds `use cafe24`
- **THEN** the reader gives a fault that says that `use` names a module and a name of it

#### Scenario: Braces without a name

- **WHEN** a file holds `use cafe24::{}`
- **THEN** the reader gives a fault at the `}` that says that a name was expected

### Requirement: `let` gives a value a name

`let`, a name, an optional `:` with a type, `=`, and an expression.

#### Scenario: Without a type

- **WHEN** a file holds `let price = 9000`
- **THEN** the item names `price`, without a type, with the value `9000`

#### Scenario: With a type

- **WHEN** a file holds `let price: Int = 9000`
- **THEN** the item names `price` with the type `Int`

#### Scenario: A part that is missing

- **WHEN** a file holds one of `let = 9000`, `let price: = 9000`, `let price` and `let price =`
- **THEN** the reader gives a fault at the place of the missing part that says that a name, a type, `=` or an expression was expected

### Requirement: `fn` declares a function with the types of its parameters and of its result

`fn`, a name, the parameters between parentheses, each a name with `:` and a type, `->` with the type of the result, and a block.

#### Scenario: A function of one parameter

- **WHEN** a file holds `fn fee(shipping: Shipping) -> Int { 0 }`
- **THEN** the item is the function `fee` with the parameter `shipping` of the type `Shipping`, the result `Int`, and a block whose value is `0`

#### Scenario: A function without a parameter

- **WHEN** a file holds `fn base() -> Int { 9000 }`
- **THEN** the item is the function `base` without a parameter

#### Scenario: A part that is missing

- **WHEN** a file holds one of `fn (shipping: Shipping) -> Int { 0 }`, `fn fee(shipping) -> Int { 0 }`, `fn fee(shipping: Shipping) { 0 }` and `fn fee(shipping: Shipping) -> Int`
- **THEN** the reader gives a fault at the place of the missing part that says that a name, `:` with a type, `->` with a type or a block was expected

### Requirement: `struct` and `enum` declare a type

`struct`, a name, and between braces fields, or none, each a name with `:` and a type. `enum`, a name, and between braces one variant or more, each a name, alone or with one type or more between parentheses.

#### Scenario: A struct

- **WHEN** a file holds `struct Price { amount: Int, discount: Option<Int> }`
- **THEN** the item is the type `Price` with the fields `amount` and `discount`

#### Scenario: A struct without a field

- **WHEN** a file holds `struct Marker { }`
- **THEN** the item is the type `Marker` without a field

#### Scenario: An enum whose variants hold nothing, one value or two

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int), Tiered(Int, Int) }`
- **THEN** the item is the type `Shipping` with three variants, of which `Fixed` holds one type and `Tiered` two

#### Scenario: A part that is missing

- **WHEN** a file holds one of `struct { amount: Int }`, `enum { Free }`, `struct Price { amount }`, `enum Shipping { }` and `enum Shipping { Fixed() }`
- **THEN** the reader gives a fault at the place of the missing part that says that a name, `:` with a type, a variant or a type was expected

### Requirement: A type is written as a name, with types between angle brackets, as a tuple or as a function

A type is a name, or a path of names joined by `::`, with or without types between `<` and `>`; two types or more between parentheses; or `fn`, types between parentheses, or none, `->` and a type.

#### Scenario: Each form of a type

- **WHEN** a file holds `let a: List<(Text, cafe24::Product)> = b`, `let f: fn(Size) -> Option<Int> = g` and `let h: fn() -> Int = base`
- **THEN** the type of `a` is `List` of a tuple of `Text` and `cafe24::Product`, the type of `f` is a function from `Size` to `Option` of `Int`, and the type of `h` is a function without a parameter to `Int`

#### Scenario: One type between parentheses

- **WHEN** a file holds `let a: (Int) = 1`
- **THEN** the reader gives a fault that says that a tuple holds two types or more

### Requirement: Operators bind in six levels

From the tightest to the loosest: `!` and `-` before one value; `*`; `+` and `-`; `==`, `!=`, `<`, `<=`, `>` and `>=`; `&&`; `||`. `*`, `+`, `-`, `&&` and `||` group from the left. Two comparisons do not stand in a row. Parentheses around one expression group it.

#### Scenario: A product binds tighter than a sum and than a difference

- **WHEN** a file holds `let a = 1 + 2 * 3` and `let b = 1 - 2 * 3`
- **THEN** the value of `a` is the sum of `1` and the product of `2` and `3`, and the value of `b` is the difference of `1` and that product

#### Scenario: A sign and `!` bind tighter than a product and than a comparison

- **WHEN** a file holds `let a = -2 * 3` and `let b = !c == d`
- **THEN** the value of `a` is the product of the negation of `2`, and `3`, and the value of `b` compares the negation of `c` with `d`

#### Scenario: A sum and a difference bind tighter than each comparison

- **WHEN** a file holds `let a = b + 1 OP c - 1`, where `OP` is one of `==`, `!=`, `<`, `<=`, `>` and `>=`
- **THEN** the value of `a` compares the sum of `b` and `1` with the difference of `c` and `1`

#### Scenario: A comparison binds tighter than `&&`, and `&&` tighter than `||`

- **WHEN** a file holds `let a = b || c && d == e`
- **THEN** the value of `a` is `b` or the conjunction of `c` and the comparison of `d` and `e`

#### Scenario: Each operator that groups from the left

- **WHEN** a file holds `let a = b OP c OP d`, where `OP` is one of `*`, `+`, `-`, `&&` and `||`
- **THEN** the value of `a` joins the joining of `b` and `c` with `d`

#### Scenario: Parentheses

- **WHEN** a file holds `let a = (1 + 2) * 3`
- **THEN** the value of `a` is the product of the sum of `1` and `2`, and `3`

#### Scenario: Two comparisons in a row

- **WHEN** a file holds `let a = 1 < 2 < 3`
- **THEN** the reader gives a fault at the second `<`

### Requirement: A value is followed by calls, fields and functions over it

A name, or a path of names joined by `::`, names a value. After a value, `(` with expressions, or none, calls it, `.` with a name reads a field, and `.` with a name and `(` with expressions, or none, calls a function over it. They are read from the left, and they bind tighter than `!` and `-` before the value.

#### Scenario: A call, a field and a function over a value in a row

- **WHEN** a file holds `let a = catalog::tees::tee(S).price` and `let n = prices.filter(big).len()`
- **THEN** the value of `a` is the field `price` of the call of `catalog::tees::tee` with `S`, and the value of `n` is `len` over `filter` with `big` over `prices`

#### Scenario: `!` and `-` before a value that is followed by a call or a field

- **WHEN** a file holds `let a = !sizes.contains(S)` and `let b = -price.amount`
- **THEN** the value of `a` is the negation of `contains` over `sizes`, and the value of `b` is the negation of the field `amount` of `price`

#### Scenario: A point without a name after it

- **WHEN** a file holds `let a = shirt.`
- **THEN** the reader gives a fault that says that a name was expected after the point

### Requirement: A record names its type and its fields

A record is the name of a type, or a path to one, and between braces fields, or none, each a name with `:` and an expression, with or without a last entry `..` and an expression.

#### Scenario: Fields

- **WHEN** a file holds `let tops = Category { name: "상의" }` and `let shop = cafe24::Shop { mall: "test-mall" }`
- **THEN** the value of `tops` is a record of the type `Category` with the field `name`, and the value of `shop` is a record of the type `cafe24::Shop` with the field `mall`

#### Scenario: Fields over another record

- **WHEN** a file holds `let cheap = Price { amount: 8000, ..price }`
- **THEN** the value of `cheap` is a record of the type `Price` with the field `amount`, over `price`

#### Scenario: An entry after the record that it is over

- **WHEN** a file holds `let cheap = Price { ..price, amount: 8000 }`
- **THEN** the reader gives a fault after `..price` that says that it is the last entry

#### Scenario: A field without a value

- **WHEN** a file holds `let tops = Category { name }`
- **THEN** the reader gives a fault after `name` that says that `:` was expected

### Requirement: Brackets hold a list, and parentheses a tuple of two values or more

`[` and `]` hold the values of a list, or none. `(` and `)` around two expressions or more are a tuple. Parentheses around one expression hold no comma.

#### Scenario: A list, an empty list and a tuple

- **WHEN** a file holds `let sizes = [S, M, L]`, `let none = []` and `let pair = ("tee_S", 1)`
- **THEN** the values are a list of three values, a list without a value, and a tuple of two values

#### Scenario: Parentheses without a value, and with one value and a comma

- **WHEN** a file holds `let a = ()`, or `let a = (1,)`
- **THEN** the reader gives a fault at the `)` that says that an expression was expected

### Requirement: A function is written with pipes

`|`, one parameter or more, each a name, `|`, and an expression that runs as far as it can.

#### Scenario: One parameter and two

- **WHEN** a file holds `let a = sizes.map(|size| tee(size))` and `let b = prices.fold(0, |sum, price| sum + price)`
- **THEN** the argument of `map` is a function of `size` whose value is the call of `tee`, and the last argument of `fold` is a function of `sum` and `price` whose value is their sum

#### Scenario: Pipes without a parameter, and pipes without an expression

- **WHEN** a file holds `let a = sizes.map(|| 1)`, or `let a = sizes.map(|size|)`
- **THEN** the reader gives a fault, at `||` in the first and at the `)` in the second

### Requirement: `if` has a condition, a block and an `else`

`if`, an expression, a block, `else`, and a block or another `if`.

#### Scenario: Two sides

- **WHEN** a file holds `let a = if size == L { 10000 } else { 9000 }`
- **THEN** the value of `a` is an `if` with the condition `size == L` and one block for each side

#### Scenario: A chain

- **WHEN** a file holds `let a = if b { 1 } else if c { 2 } else { 3 }`
- **THEN** the `else` side of the first `if` is the second `if`

#### Scenario: A part that is missing

- **WHEN** a file holds one of `let a = if else { 2 }`, `let a = if b else { 2 }`, `let a = if b { 1 }` and `let a = if b { 1 } else 2`
- **THEN** the reader gives a fault at the place of the missing part that says that an expression, a block, `else`, or a block or an `if` was expected

### Requirement: `match` has a value and cases

`match`, an expression, and between braces one case or more, each a pattern, `=>` and an expression.

#### Scenario: Two cases

- **WHEN** a file holds `let a = match shipping { Free => 0, Fixed(amount) => amount }`
- **THEN** the value of `a` is a `match` over `shipping` with two cases

#### Scenario: A part that is missing

- **WHEN** a file holds one of `let a = match => 0`, `let a = match shipping { }`, `let a = match shipping { Free 0 }` and `let a = match shipping { Free => }`
- **THEN** the reader gives a fault at the place of the missing part that says that an expression, a pattern, `=>` or an expression was expected

### Requirement: A pattern has one of eight forms

`_`; a name that starts with a lower-case letter; an `Int`, with or without `-` before it, a text without an expression in it, `true` or `false`; a variant, by its name or by a path, alone or with patterns between parentheses; two patterns or more between parentheses; `[]`; patterns between brackets; and patterns between brackets of which the last entry is `..` and a name.

#### Scenario: Each form

- **WHEN** a file holds a `match` with the cases `_`, `amount`, `1`, `-1`, `"free"`, `true`, `false`, `Free`, `Fixed(amount)`, `Shipping::Free`, `Shipping::Fixed(amount)`, `(first, _)`, `[]`, `[one, two]` and `[first, ..rest]`
- **THEN** the patterns are read as any value, a name, two numbers, a text, two `Bool`, a variant alone, a variant with one pattern, the same two by a path, a tuple, an empty list, a list of two, and a list with the rest named `rest`

#### Scenario: A text with an expression as a pattern

- **WHEN** a case starts with `"TEE-{size}"`
- **THEN** the reader gives a fault at the `{`

#### Scenario: The rest of a list before its end

- **WHEN** a case starts with `[..rest, last]`
- **THEN** the reader gives a fault after `..rest` that says that it is the last entry

#### Scenario: The rest of a list without a name

- **WHEN** a case starts with `[first, ..]`
- **THEN** the reader gives a fault that says that a name was expected after `..`

### Requirement: A record in a condition stands between parentheses

In the condition of an `if` and in the value of a `match`, outside any parentheses, brackets and braces, a `{` after a name opens the block of the `if` or the cases of the `match`, and not a record.

#### Scenario: A name before the block of an `if` and before the cases of a `match`

- **WHEN** a file holds `let a = if size == L { 10000 } else { 9000 }` and `let b = match size { S => 1, _ => 2 }`
- **THEN** the condition is `size == L` with the block `{ 10000 }`, and the value of the `match` is `size` with two cases

#### Scenario: A record between parentheses, brackets or braces in a condition

- **WHEN** a file holds `let a = if price == (Price { amount: 1 }) { 1 } else { 2 }`, `let b = if prices == [Price { amount: 1 }] { 1 } else { 2 }` and `let c = if { Price { amount: 1 } } == price { 1 } else { 2 }`
- **THEN** each condition compares with a record of the type `Price`: alone, in a list, and as the value of a block

### Requirement: A block is `let` lines and one last expression

`{`, `let` lines that each end with `;`, one expression, and `}`. A `let` line is a `let` as an item writes it. A block stands wherever an expression stands.

#### Scenario: `let` lines, one with a type, and a value

- **WHEN** a file holds `fn total(shipping: Shipping) -> Int { let base: Int = 9000; let extra = fee(shipping); base + extra }`
- **THEN** the block holds the line `base` with the type `Int`, the line `extra`, and the value `base + extra`

#### Scenario: A block as a value and as the expression of a case

- **WHEN** a file holds `let a = { let b = 1; b }` and `let c = match shipping { Free => { 0 }, _ => 1 }`
- **THEN** the value of `a` is a block with one line, and the expression of the first case is a block

#### Scenario: A `let` line without `;`

- **WHEN** a file holds `fn total() -> Int { let base = 9000 base }`
- **THEN** the reader gives a fault at the second `base`

#### Scenario: A block without a last expression

- **WHEN** a file holds `fn total() -> Int { let base = 9000; }`
- **THEN** the reader gives a fault at the `}` that says that an expression was expected

### Requirement: `manage` names a target and its entries

`manage`, the name of a target, and between braces entries, or none, in any order: a name alone, a name with `:` and an expression, or `..` and an expression.

#### Scenario: Each form of an entry, with two spreads

- **WHEN** a file holds `manage shop { ..tees, tops, basic: tee(S), ..more }`
- **THEN** the item is a `manage` block of the target `shop` with the spread of `tees`, the entry `tops` alone, the entry `basic` with a value, and the spread of `more`, in that order

#### Scenario: Without an entry

- **WHEN** a file holds `manage shop { }`
- **THEN** the item is a `manage` block of the target `shop` without an entry

#### Scenario: Without a target

- **WHEN** a file holds `manage { tops }`
- **THEN** the reader gives a fault at the `{` that says that the name of a target was expected

### Requirement: `environment` names an environment and its entries

`environment`, a name, and between braces entries, or none, each a name with `:` and an expression.

#### Scenario: Entries

- **WHEN** a file holds `environment develop { on_drift: Fail, shop: cafe24::Shop { mall: "test-mall" } }`
- **THEN** the item is the environment `develop` with the entries `on_drift` and `shop`

#### Scenario: A part that is missing

- **WHEN** a file holds `environment { on_drift: Fail }`, or `environment develop { shop }`
- **THEN** the reader gives a fault, at the `{` that says that a name was expected in the first, and after `shop` that says that `:` was expected in the second

### Requirement: Entries are separated by commas, and a comma may follow the last

Entries that stand between two signs are separated by `,`, and one `,` may follow the last entry: the fields of a record and of a `struct`, the variants of an `enum`, the cases of a `match`, the parameters and the arguments of a function, the values of a list and of a tuple, the names of a `use`, the entries of a `manage` and of an `environment` block, the patterns of a variant, of a tuple and of a list, the types between `<` and `>` and between parentheses, and the parameters between pipes.

#### Scenario: A comma after the last entry of each kind

- **WHEN** each kind of entries that the requirement names is written with a `,` after its last entry, as in `[S, M, L,]`, `Price { amount: 1, ..price, }`, `[first, ..rest,]`, `List<Int,>` and `|sum, price,| sum`
- **THEN** the reader gives the same tree as without that `,`

#### Scenario: Two entries without a comma

- **WHEN** two entries of one of the kinds that the requirement names stand without a `,` between them, as in `[S M]`
- **THEN** the reader gives a fault at the second entry that says that `,` or the closing sign was expected

#### Scenario: Two commas in a row

- **WHEN** a file holds `let sizes = [S,, M]`
- **THEN** the reader gives a fault at the second `,`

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

### Requirement: The reader gives the first fault of a file

The reader stops at the first place where the text is not what this spec allows, and gives one fault: a message that says what was expected, and the offsets in bytes at which the faulty part starts and ends. A fault of bytes that are not UTF-8 has no offsets.

#### Scenario: Two faults in one file

- **WHEN** a file holds `let a = @` and on the next line `let b = @`
- **THEN** the reader gives one fault, at the first `@`

#### Scenario: A fault at the end of the file

- **WHEN** a file ends with `let a =`
- **THEN** the reader gives a fault that says that an expression was expected, at the end of the last line

#### Scenario: The offsets of a part after characters of several bytes

- **WHEN** a file holds `let a = ["상의", 9223372036854775808]`
- **THEN** the fault starts at the offset 19 and ends at the offset 38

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
