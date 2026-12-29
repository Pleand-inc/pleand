# names-of-a-project

## Purpose

What each name in the files of a project means: the module of a file, the names that a file brings in, the names in reach of an expression, and the faults of a name that is not found, that is given twice or that stands in a circle. It reads the trees that the spec `text-of-a-file` gives. It does not say what a type holds, whether a field exists, or whether a recursion ends.

## Requirements

### Requirement: A file is a module that its path names

The module of a file is its path from the folder of the project without `.pleand`, with `::` in the place of each `/`. Each part of that path has the form of the name of a module. A file whose path has another part is a fault of that file, without a place, that names the part.

#### Scenario: A file at the top and a file in a folder

- **WHEN** a project holds `main.pleand` and `catalog/tees.pleand`
- **THEN** their modules are `main` and `catalog::tees`

#### Scenario: A part of a path that is no name of a module

- **WHEN** a project holds one of `Catalog/tees.pleand`, `catalog/my-tees.pleand`, `catalog/tees.v2.pleand` and `catalog/match.pleand`
- **THEN** the check gives a fault of that file that has no place, names the part `Catalog`, `my-tees`, `tees.v2` or `match`, and says that a part of the path of a module is a name that starts with a lower-case letter

### Requirement: A provider is a module that the tool holds

The tool holds two providers. The module `cafe24` gives the types `Shop`, `Category` and `Product`, the module `naver` gives the types `Store` and `Product`, and neither gives another name.

#### Scenario: The types of a provider

- **WHEN** a file holds `use cafe24::{Category, Product}` and `let shop = cafe24::Shop { mall: "test-mall" }`, and another file holds `use naver::Product` and `let store = naver::Store { account: "test-store" }`
- **THEN** `Category`, `Product` and `cafe24::Shop` of the first file mean those types of the provider `cafe24`, and `Product` and `naver::Store` of the second one those of the provider `naver`

#### Scenario: A name that the provider does not give, and a provider that the tool does not hold

- **WHEN** a file holds one of `let a: cafe24::Order = b`, `let a = cafe24::product`, `let a: naver::Category = b`, `let a: naver::Shop = b` and `use other::Product`, with `b` given
- **THEN** the check gives a fault at `Order`, or at `product`, that says that `cafe24` gives no such name, at `Category`, or at `Shop`, that says that `naver` gives no such name, and at `other` that says that the project holds no such module

#### Scenario: The products of both providers in one file

- **WHEN** a file holds `fn a(product: cafe24::Product) -> Text { product.code }` and `fn b(product: naver::Product) -> Text { product.code }`, and another file holds `use cafe24::Product` and then `use naver::Product`
- **THEN** each path of the first file means the type of its provider, and the check gives one fault, in the second file at the `Product` of `naver`, that says that the file gives the name on line 1

### Requirement: No file at the top of a project bears the name of a provider

At the top of a project, a file whose module is the name of a provider, and a file in a folder of that name, are faults of that file, without a place. Such a file is no module, and a `use` or a path that names it finds none.

#### Scenario: A name of a file in a folder that bears the name of a provider

- **WHEN** a project holds `cafe24/items.pleand` with `let item = 1`, and `main.pleand` holds `use cafe24::items::item`, or `let a = cafe24::items::item`, or the same with `naver` in the place of `cafe24`
- **THEN** the check gives, beside the fault of `cafe24/items.pleand`, or of `naver/items.pleand`, a fault in `main.pleand` at `cafe24::items`, or at `naver::items`, that says that the project holds no such module

#### Scenario: A name of a file at the top that bears the name of a provider

- **WHEN** a project holds `cafe24.pleand` with `let item = 1`, and `main.pleand` holds `use cafe24::item`, or `let a = cafe24::item`, or the same with `naver` in the place of `cafe24`
- **THEN** the check gives, beside the fault of `cafe24.pleand`, or of `naver.pleand`, a fault in `main.pleand` at `item` that says that `cafe24`, or `naver`, gives no such name

#### Scenario: A file at the top that bears the name of a provider

- **WHEN** a project holds `cafe24.pleand`, `cafe24/items.pleand`, `naver.pleand` or `naver/items.pleand`
- **THEN** the check gives a fault of that file that has no place and says that `cafe24`, or `naver`, is the module of a provider

#### Scenario: A file below the top that bears the name of a provider

- **WHEN** a project holds `catalog/cafe24.pleand`
- **THEN** its module is `catalog::cafe24`, and the check gives no fault for its name

### Requirement: `use` brings in names at the top of a module

The path of a `use` before its last name, or before its braces, names a module: a file of the project or a provider. Each name that the `use` brings in is a name that a `let`, a `fn`, a `struct` or an `enum` gives at the top of that file, or a type of that provider. A `use` brings in no module, no variant, and no name that the file of that module itself brings in or gives below its top, and a file brings in no name of its own module. A name that a `use` with a fault names counts as brought in, without a meaning, so that a use of that name is no second fault.

#### Scenario: Names of a file

- **WHEN** `catalog/tees.pleand` holds `fn tee`, `let tees`, `struct Price` and `enum Size`, and `main.pleand` holds `use catalog::tees::{tee, tees, Price}` and `use catalog::tees::Size`
- **THEN** in `main.pleand` the names `tee`, `tees`, `Price` and `Size` mean those four items of `catalog/tees.pleand`

#### Scenario: A module that the project does not hold

- **WHEN** a file holds `use catalog::hats::hat` and the project holds no `catalog/hats.pleand`
- **THEN** the check gives a fault at `catalog::hats` that says that the project holds no such module

#### Scenario: A name that the module does not give

- **WHEN** a file holds `use catalog::tees::hat`, or `use cafe24::Order`, and the module gives no such name
- **THEN** the check gives a fault at `hat`, or at `Order`, that names the module and says that it gives no such name

#### Scenario: A name that the module brings in itself, or gives below its top

- **WHEN** `catalog/tees.pleand` holds `use cafe24::Product` and `fn tee() -> Int { let base = 1; base }`, and `main.pleand` holds `use catalog::tees::Product`, or `use catalog::tees::base`
- **THEN** the check gives a fault at `Product`, or at `base`, that says that `catalog::tees` gives no such name

#### Scenario: A use of a name that a `use` with a fault names

- **WHEN** a file holds `use catalog::hats::hat` and `let a = hat`, and the project holds no `catalog/hats.pleand`
- **THEN** the check gives the one fault at `catalog::hats`, and none at the `hat` of the `let`

#### Scenario: A module or a variant in the place of a name

- **WHEN** a file holds `use catalog::tees`, where `catalog/tees.pleand` is a file and `catalog.pleand` is none
- **THEN** the check gives a fault at `catalog` that says that the project holds no such module, that `catalog::tees` is a module, and that a `use` brings in names of a module

#### Scenario: A variant in the place of a name

- **WHEN** a file holds `use catalog::tees::Size::S`
- **THEN** the reader refuses the text at `Size`, as the spec `text-of-a-file` says of an upper-case name where a module is named, and the names are not checked

#### Scenario: A name of the file's own module

- **WHEN** `catalog/tees.pleand` holds `use catalog::tees::tee`
- **THEN** the check gives a fault at `catalog::tees` that says that a file brings in no name of its own module

### Requirement: Built-in names are in reach in every file

Without a `use`, every file has in reach the types `Text`, `Int`, `Decimal`, `Bool`, `List`, `Option`, `Secret`, `Records`, `Later` and `OnDrift`, the variants `Some` and `None` of `Option` and `Fail`, `Revert` and `Ignore` of `OnDrift`, and the functions `div`, `rem`, `round`, `range`, `secret` and `postgres`. No other name is built in.

#### Scenario: Built-in names in the files of the example project

- **WHEN** the check reads `examples/shop`
- **THEN** `postgres`, `secret` and `Fail` of `project.pleand` mean the built-in names, and the check gives no fault

#### Scenario: Each built-in name

- **WHEN** a file holds `let a: List<Option<Later<Records>>> = b`, `let c: (Text, Int, Decimal, Bool, Secret, OnDrift) = d`, and `let e = [div(1, 2), rem(1, 2), round(f, 0), range(0, 1), secret("A"), postgres(g), Some(1), None, Fail, Revert, Ignore]`, with `b`, `d`, `f` and `g` given at its top
- **THEN** the check gives no fault, and each of the 21 names means the built-in name

#### Scenario: A name that is not built in

- **WHEN** a file holds `let a = min(1, 2)`, or `let a: Map = b` with `b` given
- **THEN** the check gives a fault at `min` that says that no such name is in reach, or at `Map` that says that no such type is in reach

### Requirement: A file gives each name at its top once

The names that the `let`, `fn`, `struct` and `enum` items of one file give and the names that its `use` items bring in differ from each other and from the built-in names. For a name that is given again the check gives a fault at the later place that names the line of the earlier one, or says that the name is built in.

#### Scenario: Two items of one name

- **WHEN** a file holds one of: `let tee = 1` and `let tee = 2`; `let tee = 1` and `fn tee() -> Int { 2 }`; `struct Size { }` and `enum Size { S }`
- **THEN** the check gives a fault at the second name that says that the file gives the name on line 1

#### Scenario: A name that is brought in twice, or brought in and given

- **WHEN** a file holds one of: `use catalog::tees::{tee, tee}`; `use catalog::tees::tee` and `use catalog::hats::tee`; `use catalog::tees::tee` and `let tee = 1`
- **THEN** the check gives a fault at the second `tee` that says that the file gives the name on line 1

#### Scenario: A built-in name that is given again

- **WHEN** a file holds one of `let range = 1`, `fn secret() -> Int { 1 }`, `struct Text { }`, `enum Option { No }` and `use catalog::tees::div`
- **THEN** the check gives a fault at that name that says that the name is built in

### Requirement: A lower-case name in an expression means a name in reach

In reach of an expression are the built-in names, the names that its file gives at its top, wherever in the file they stand, and, around the expression: the parameters of the function, between parentheses or between pipes; the `let` lines that stand before it in a block; and the names that the pattern of its case gives. An entry of a `manage` block that is a name alone is an expression of that name, and what follows `..` in a `manage` block and in a record is an expression. A name that is not in reach is a fault at that name. The name after a point, the name of a field of a record and the name of an entry of a block are no names in reach, and this spec looks none of them up.

#### Scenario: Each kind of name in reach

- **WHEN** a file holds `use catalog::tees::tee`, `let total = sum(prices)`, `let prices = [1, 2]`, and `fn sum(list: List<Int>) -> Int { let base = 0; match list { [] => base, [first, ..rest] => first + list.fold(base, |so_far, price| so_far + price + range(0, 1).len()) } }`, and `let basic = tee(total)`
- **THEN** the check gives no fault: `tee` means the name that the `use` brings in, `sum` and `prices` mean the items that stand after their use, `list` the parameter, `base` the `let` line, `first` the name of the pattern, `so_far` and `price` the parameters between pipes, and `range` the built-in function

#### Scenario: A name in a text and a name alone in a `manage` block

- **WHEN** `main.pleand` holds `let tops = 1`, `let label = "top {tops} {hats}"` and `manage shop { tops, hats }`
- **THEN** the check gives two faults, at the `hats` of the text and at the `hats` of the block, and none for either `tops`

#### Scenario: A name after two points

- **WHEN** `main.pleand` holds `struct Price { amount: Int }`, `let price = Price { amount: 1 }`, `let a = Price { amount: 2, ..gone }` and `manage shop { ..lost }`
- **THEN** the check gives two faults, at `gone` and at `lost`

#### Scenario: A name that this spec does not look up

- **WHEN** a file holds `struct Price { amount: Int }`, `let price = Price { cost: 1 }`, `let a = price.number` and `let b = [1].size()`, and `project.pleand` holds `environment develop { anything: 1 }`
- **THEN** the check gives no fault for `cost`, `number`, `size` and `anything`

#### Scenario: A name that is not in reach

- **WHEN** a file holds one of: `let a = missing`; `fn f() -> Int { let a = b; let b = 1; a }`; `fn f() -> Int { let a = a; a }`; `fn f(x: Int) -> Int { 1 }` and `let a = x`; `let a = { let b = 1; b } + b`; `let a = match c { [first] => 1, _ => first }` with `c` given; `let a = c.map(|x| 1) + x` with `c` given
- **THEN** the check gives a fault, at `missing`, at the `b` of the first line, at the second `a`, at the `x` of the `let`, at the last `b`, at the last `first`, and at the last `x`, that says that no such name is in reach

### Requirement: A name is not given again where it is in reach

A parameter, a `let` line and a name of a pattern take no name that is in reach at their place, and two parameters of one function and two names of one pattern differ. The fault stands at the parameter, the `let` line or the name of the pattern, and never at a name at the top of the file, wherever that one stands; of two that are not at the top, it stands at the later. It says where the other name is given: on which line, or that it is built in.

#### Scenario: A name that is in reach

- **WHEN** a file holds `let tops = 1` on its first line and one of: `fn f(tops: Int) -> Int { 1 }`; `fn f() -> Int { let tops = 2; 3 }`; `let a = match b { [tops] => 1, _ => 2 }` with `b` given; `let a = c.map(|tops| 1)` with `c` given; `fn f(x: Int) -> Int { let x = 1; x }`; `fn f() -> Int { let x = 1; let x = 2; x }`; `fn f(range: Int) -> Int { 1 }`
- **THEN** the check gives a fault at the later name: for the first four that `tops` is given on line 1, for the next two that `x` is given on its line, and for the last that `range` is built in

#### Scenario: A name that a `use` brings in, a function, and an item that stands later

- **WHEN** a file holds on its first line `fn f(tee: Int, g: Int, tops: Int) -> Int { 1 }`, on its second `use catalog::tees::tee`, on its third `fn g() -> Int { 1 }` and on its fourth `let tops = 1`
- **THEN** the check gives three faults, each on line 1: at `tee` that the name is given on line 2, at `g` that it is given on line 3, and at `tops` that it is given on line 4

#### Scenario: One name twice among parameters or in a pattern

- **WHEN** a file holds one of `fn f(x: Int, x: Int) -> Int { 1 }`, `let a = c.fold(0, |x, x| 1)` and `let a = match c { (x, x) => 1 }`, with `c` given
- **THEN** the check gives a fault at the second `x`

#### Scenario: One name in two places that do not reach each other

- **WHEN** a file holds `fn f(x: Int) -> Int { x }`, `fn g(x: Int) -> Int { x }` and `let a = match c { [x] => x, [x, _] => x, _ => 0 }`, with `c` given
- **THEN** the check gives no fault

### Requirement: An upper-case name in an expression or in a pattern means a variant

A name alone that starts with an upper-case letter, with or without values or patterns between parentheses, means the variant of that name of an enum in reach: an enum of the file, one that a `use` brings in, or a built-in one. When no enum in reach has the variant, or more than one has, the check gives a fault at the name, which names the enums that have it in the order of their names. `Enum::Variant` names the variant of that enum, and is a fault at the variant when the enum has none of that name, and at the name of the enum when no enum of that name is in reach.

#### Scenario: One enum in reach has the variant

- **WHEN** a file holds `use catalog::tees::Colour`, where `catalog/tees.pleand` holds `enum Colour { Red }`, and `enum Size { S, M }`, `enum Shipping { Free, Fixed(Int) }`, `let a = [S, M]`, `let b = match Fixed(3000) { Free => None, Fixed(amount) => Some(amount) }` and `let c = Red`
- **THEN** `S` and `M` mean the variants of `Size`, `Free` and `Fixed` those of `Shipping` in the expression and in the patterns, `None` and `Some` those of `Option`, and `Red` the variant of the enum that the `use` brings in

#### Scenario: Two enums in reach have the variant

- **WHEN** a file holds `enum Size { S, M }`, `enum Speed { S, F }`, `enum Maybe { None }`, and one of `let a = S`, `let a = None` and `let a = match b { S => 1, _ => 2 }` with `b` given
- **THEN** the check gives a fault at that name that names the two enums in the order of their names, `Size` and `Speed`, or `Maybe` and `Option`, and says that the variant is written with its enum

#### Scenario: A variant with its enum

- **WHEN** that file holds `let a = [Size::S, Speed::S, Option::None, Maybe::None]` and `let c = match b { Size::S => 1, _ => 2 }`
- **THEN** the check gives no fault, and each name means the variant of the enum that it is written with

#### Scenario: No enum in reach has the variant

- **WHEN** a file holds `struct Price { amount: Int }`, `enum Size { S }`, and one of `let a = XL`, `let a = Size::XL`, `let a = Price` and `let a = match b { XL => 1, _ => 2 }` with `b` given
- **THEN** the check gives a fault at `XL`, or at `Price`, that says that no enum in reach has such a variant, for `Size::XL` that `Size` has none, and for `Price` that `Price` is a type

#### Scenario: A variant with a name that is no enum in reach

- **WHEN** a file holds `struct Price { amount: Int }` and one of `let a = Hat::S` and `let a = Price::S`
- **THEN** the check gives a fault at `Hat` that says that no such enum is in reach, or at `Price` that says that `Price` is no enum

### Requirement: A name in the place of a type means a type in reach

Where a type is written, and before the braces of a record, a name means a built-in type, a `struct` or an `enum` of the file, or a type that a `use` brings in. Any other name there is a fault at that name.

#### Scenario: Each kind of type

- **WHEN** a file holds `use cafe24::Product`, `struct Price { amount: Int, size: Size }`, `enum Size { S, Both(Size, Price) }`, `fn f(p: Product, q: List<Price>) -> fn(Size) -> (Price, Text) { g }` with `g` given, and `let a = Price { amount: 1, size: S }`
- **THEN** the check gives no fault: `Product` means the type of the provider, `Price` and `Size` the items of the file, in the fields, in the variant, in the parameters, in the result and before the braces of the record

#### Scenario: A name that is no type in reach

- **WHEN** a file holds `enum Size { S }`, `let size = 1`, and one of `let a: Colour = 1`, `let a: int = 1`, `let a: S = 1`, `let a: List<Colour> = b`, `struct Price { amount: Money }`, `let a = Colour { red: 1 }` and `let a = size { s: 1 }`
- **THEN** the check gives a fault at `Colour`, `int`, `S`, `Colour`, `Money`, `Colour` or `size`, that says that no such type is in reach

### Requirement: A path names a name of a module without a `use`

A path is one name or more that start with a lower-case letter, which name a module, and after them a name that starts with a lower-case letter, which is a value that a `let` or a `fn` gives at the top of that module, or one that starts with an upper-case letter, which is a type that a `struct` or an `enum` gives at its top or that a provider gives, or the name of such an enum, `::` and a variant. A name that the file of the module brings in with a `use` is no name that the module gives. A path that names a type where an expression stands, a value or a variant where a type stands, or a value or a type where a pattern stands is a fault at the whole path that says what was expected. The check gives a fault at the module when no file and no provider is that module or the module is the one of the file, at the name when the module gives none such, and at the whole path when it has another form.

#### Scenario: Each form of a path

- **WHEN** `catalog/tees.pleand` holds `fn tee`, `struct Price` and `enum Size { S }`, and `main.pleand` holds `let a = catalog::tees::tee(catalog::tees::Size::S)`, `let b: catalog::tees::Price = catalog::tees::Price { amount: 1 }`, `let c: cafe24::Product = d` with `d` given, and `let e = match f { catalog::tees::Size::S => 1 }` with `f` given
- **THEN** the check gives no fault, and each path means that item, that variant or that type of the provider

#### Scenario: A path to nothing

- **WHEN** a file holds one of `let a = catalog::hats::hat`, `let a = catalog::tees::hat`, `let a: catalog::tees::Hat = b`, `let a = catalog::tees::Size::XL` and `let a: cafe24::Order = b`, with `b` given, and the project holds `catalog/tees.pleand` with `enum Size { S }` and no `catalog/hats.pleand`
- **THEN** the check gives a fault at `catalog::hats`, at `hat`, at `Hat`, at `XL` or at `Order`, that says that the project holds no such module, or that the module, or the enum, gives no such name

#### Scenario: A path to a name that the module brings in

- **WHEN** `catalog/tees.pleand` holds `use cafe24::Product`, and `main.pleand` holds `let a: catalog::tees::Product = b` with `b` given
- **THEN** the check gives a fault at `Product` that says that `catalog::tees` gives no such name

#### Scenario: A path in the wrong place

- **WHEN** `catalog/tees.pleand` holds `fn tee`, `struct Price` and `enum Size { S }`, and `main.pleand` holds one of `let a = catalog::tees::Price`, `let a: catalog::tees::tee = b`, `let a: catalog::tees::Size::S = b`, `let a = match b { catalog::tees::tee => 1, _ => 2 }` and `let a = match b { catalog::tees::Price => 1, _ => 2 }`, with `b` given
- **THEN** the check gives a fault at the whole path that says that a value was expected, for the next two that no such type is in reach, and for the last two that a pattern names a variant

#### Scenario: A path of another form

- **WHEN** a file holds one of `let a = catalog::Size::s`, `let a = Catalog::Tees::Size::S` and `let a = Size::s`
- **THEN** the check gives a fault at the whole path that says which forms a path has

#### Scenario: A path to the file's own module

- **WHEN** `catalog/tees.pleand` holds `let tees = [catalog::tees::tee(S)]`
- **THEN** the check gives a fault at `catalog::tees` that says that a file names the names of its own module without a path

### Requirement: The files of a project use each other in no circle

A file uses another file when a `use` or a path of it names the module of that file. Files that use each other, directly or through other files, are a group, and for each group the check gives one fault: in the file of the group whose path comes first, at the first place where it names a file of the group, with the modules of the group in the order of their paths.

#### Scenario: Two files that use each other

- **WHEN** `catalog/hats.pleand` holds `use catalog::tees::tee` and `catalog/tees.pleand` holds `let hats = catalog::hats::hat`, and each gives the name that the other names
- **THEN** the check gives one fault, in `catalog/hats.pleand` at `catalog::tees`, that names the modules `catalog::hats` and `catalog::tees`

#### Scenario: Three files in a ring

- **WHEN** `a.pleand` uses `b`, `b.pleand` uses `c` and `c.pleand` uses `a`
- **THEN** the check gives one fault, in `a.pleand` at `b`, that names `a`, `b` and `c`

#### Scenario: Two groups, and a file that names two files of its group

- **WHEN** `a.pleand` uses `main`, then `c` and then `b`, where `main.pleand` uses no file, `b.pleand` uses `a`, `c.pleand` uses `b`, and `x.pleand` and `y.pleand` use each other
- **THEN** the check gives two faults: in `a.pleand` at `c`, with the modules `a`, `b` and `c` in that order, and in `x.pleand` at `y`, with `x` and `y`

#### Scenario: A file that two files use

- **WHEN** `main.pleand` and `catalog/hats.pleand` each use `catalog::tees`, and `main.pleand` uses `catalog::hats`
- **THEN** the check gives no fault

### Requirement: The names at the top of a file use each other in no circle

A `let` or a `fn` at the top of a file uses a name at the top of the same file when its value or its body names it. A `let` that uses itself, and names that use each other, directly or through other names, are a group, and for each group the check gives one fault: at the first place where the item of the group that stands first names an item of the group, with the names of the group in the order of their places. A `fn` that uses no name of a group but its own is no fault of this spec.

#### Scenario: A `let` that uses itself

- **WHEN** a file holds `let a = a + 1`
- **THEN** the check gives a fault at the second `a` that says that `a` uses itself

#### Scenario: Names that use each other

- **WHEN** a file holds one of: `let a = b` and `let b = a`; `let a = f(1)`, `fn f(x: Int) -> Int { g(x) }` and `fn g(x: Int) -> Int { a + x }`; `fn f(x: Int) -> Int { g(x) }` and `fn g(x: Int) -> Int { f(x) }`
- **THEN** the check gives one fault, at the first use of the first item, that names `a` and `b`, or `a`, `f` and `g`, or `f` and `g`

#### Scenario: Two groups, and an item that names two items of its group

- **WHEN** a file holds, in this order, `let a = one + c + b`, `let one = 1`, `let b = a`, `let c = b`, `let x = y` and `let y = x`
- **THEN** the check gives two faults: at the `c` of the first line, with the names `a`, `b` and `c` in that order, and at the `y` of the fifth, with `x` and `y`

#### Scenario: A `fn` that uses its own name

- **WHEN** a file holds `fn total(prices: List<Int>) -> Int { match prices { [] => 0, [first, ..rest] => first + total(rest) } }` and `fn forever(n: Int) -> Int { forever(n + 1) }`
- **THEN** the check gives no fault for either

### Requirement: The names inside one declaration differ

In one `struct` no two fields have one name, in one `enum` no two variants, in one record no two fields, in one `manage` block no two entries that are written with a name, and in one `environment` block no two entries. No two `manage` blocks name one target, and no two `environment` blocks have one name. The check gives a fault at the later name that names the line of the earlier one.

#### Scenario: Each kind of name that is given twice

- **WHEN** a file holds one of `struct Price { amount: Int, amount: Int }`, `enum Size { S, S }`, `let a = Price { amount: 1, amount: 2 }`, `manage shop { tops, tops: shirt }`, `environment develop { on_drift: Fail, on_drift: Ignore }`, two blocks `manage shop { }`, and two blocks `environment develop { }`
- **THEN** the check gives a fault at the second `amount`, `S`, `amount`, `tops`, `on_drift`, `shop` or `develop`, that says that the name is given on line 1

#### Scenario: One name in two declarations

- **WHEN** a file holds `struct Price { amount: Int }`, `struct Fee { amount: Int }`, `enum Size { S }` and `enum Speed { S }`
- **THEN** the check gives no fault
