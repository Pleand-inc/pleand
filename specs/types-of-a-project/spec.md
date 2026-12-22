# types-of-a-project

## Purpose

Which type each expression of a project has, which values a place takes, and the faults of a value that stands where its type is not taken. It reads the trees that the spec `text-of-a-file` gives and the meanings that the spec `names-of-a-project` gives. It does not say whether a `match` covers every value, whether a recursion ends, what a value is, or whether a target and a reference are found.

## Requirements

### Requirement: A type is written with as many types as it takes

`List`, `Option` and `Later` take one type between angle brackets. Every other type takes none: the other built-in types, a `struct`, an `enum` and a type of a provider.

#### Scenario: Each type with its count

- **WHEN** a file holds `enum Size { S, M }`, `struct Price { amount: Int }` and `fn f(a: List<Int>, b: Option<Size>, c: Later<Int>, d: Price, e: cafe24::Product, g: (Text, Decimal), h: fn(Int) -> Bool) -> Int { 1 }`
- **THEN** the check gives no fault

#### Scenario: Another count

- **WHEN** a file holds `enum Size { S, M }`, `struct Price { amount: Int }` and `fn f(a: <type>) -> Int { 1 }`, where the type is each of `List`, `Option<Int, Int>`, `Later`, `Text<Int>`, `Int<Int>`, `Decimal<Int>`, `Bool<Int>`, `Secret<Int>`, `Records<Int>`, `OnDrift<Int>`, `Price<Int>`, `Size<Int>` and `cafe24::Product<Int>`
- **THEN** the check gives a fault at that type that says how many types it takes

### Requirement: A value of each `struct` and `enum` can be written

A `struct` or an `enum` that holds itself, also through other types, is a fault when each way to write a value of it needs another value of it first. An empty list, `None`, a variant that holds no such value, and a function end such a row. The fault stands at the name of the type, and each type of a group whose types hold each other gets its own. A type that holds such a type and is not held by it gets none.

#### Scenario: A type that holds itself where it can end

- **WHEN** a file holds one of `struct Branch { name: Text, below: List<Branch> }`, `struct Link { next: Option<Link> }`, `enum Tree { Leaf, Node(Tree, Tree) }` and `struct Step { next: fn() -> Step }`
- **THEN** the check gives no fault

#### Scenario: A type that holds itself without an end

- **WHEN** a file holds one of `struct Loop { next: Loop }`, `struct Pair { both: (Int, Pair) }` and `enum Chain { Next(Chain) }`
- **THEN** the check gives a fault at `Loop`, `Pair` or `Chain` that says that no value of it can be written, because each needs another

#### Scenario: Two types that hold each other

- **WHEN** a file holds `struct One { two: Two }` and `struct Two { one: One }`
- **THEN** the check gives a fault at `One` and a fault at `Two`

#### Scenario: A type that holds one without a value

- **WHEN** a file holds `struct Loop { next: Loop }` and `struct Outer { loop: Loop }`
- **THEN** the check gives one fault, at the name `Loop` of the first

### Requirement: The provider `cafe24` gives the fields of its types

| Type | Kind | Fields |
| --- | --- | --- |
| `Shop` | target | `mall: Text` and `app: Secret`, required |
| `Category` | thing | `name: Text`, required; `number: Int`, assigned |
| `Product` | thing | `code: Text`, `name: Text` and `price: Int`, required; `category: Category`, `stock: Int`, `display: Bool` and `selling: Bool`, optional; `number: Int`, assigned |

A required field is written. An optional field may be left out. An assigned field is never written.

#### Scenario: Each field that is written

- **WHEN** a file holds `let a = cafe24::Category { name: "A" }`, `let b = cafe24::Product { code: "B", name: "B", price: 1 }`, `let c = cafe24::Product { code: "C", name: "C", price: 1, category: a, stock: 2, display: true, selling: false }`, `let d = cafe24::Shop { mall: "test-mall", app: secret("APP") }`, `let e: Later<Int> = a.number`, `let g: Later<Int> = b.number` and `let h: List<Option<Bool>> = [c.display, c.selling]`
- **THEN** the check gives no fault

#### Scenario: A required field that is left out

- **WHEN** a file holds one of `let a = cafe24::Category { }`, `let a = cafe24::Product { name: "A", price: 1 }`, `let a = cafe24::Product { code: "A", price: 1 }`, `let a = cafe24::Product { code: "A", name: "A" }`, `let a = cafe24::Shop { app: secret("APP") }` and `let a = cafe24::Shop { mall: "test-mall" }`
- **THEN** the check gives a fault at the type of the record that names the field: `name`, `code`, `name`, `price`, `mall` or `app`

#### Scenario: An assigned field that is written

- **WHEN** a file holds one of `let a = cafe24::Category { name: "A", number: 1 }` and `let a = cafe24::Product { code: "A", name: "A", price: 1, number: 1 }`
- **THEN** the check gives a fault at `number` that says that the service assigns it

#### Scenario: A display or a sale state that is no `Bool`

- **WHEN** a file holds one of `let a = cafe24::Product { code: "A", name: "A", price: 1, selling: "T" }`, `let a = cafe24::Product { code: "A", name: "A", price: 1, display: 0 }` and `let a = cafe24::Product { code: "A", name: "A", price: 1, selling: Some(true) }`
- **THEN** the check gives one fault, at `"T"`, at `0` or at `Some(true)`, that names `Bool` and `Text`, `Bool` and `Int`, or `Bool` and `Option<Bool>`

#### Scenario: A shop as a target, and a category and a product as things

- **WHEN** `project.pleand` holds `environment develop { records: postgres(secret("A")), shop: cafe24::Shop { mall: "test-mall", app: secret("APP") } }`, and `main.pleand` holds `manage shop { a: cafe24::Category { name: "A" }, b: cafe24::Product { code: "B", name: "B", price: 1 } }`
- **THEN** the check gives no fault of a type

### Requirement: A value stands only where its type is taken

A value of one type never stands for a value of another. The type of a value is compared with the one that its place takes: the type that a `let` writes, the result of a `fn`, a parameter, a field, and a value inside a variant. Where the place of a list takes a type, each entry is compared with the one that it gives; elsewhere each entry is compared with the first. A fault stands at the value and names both types.

#### Scenario: Each place that takes a type

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }`, `struct Price { amount: Int }`, `fn half(n: Int) -> Int { n }` and one of `let a: Int = "1"`, `fn f() -> Int { "1" }`, `let a = half("1")`, `let a = Price { amount: "1" }`, `let a = Fixed("1")` and `let a = [1, "1"]`
- **THEN** the check gives one fault, at `"1"`, that names `Int` and `Text`

#### Scenario: A list whose type is written

- **WHEN** a file holds `let a: List<Int> = ["1", 1]`
- **THEN** the check gives one fault, at `"1"`, that names `Int` and `Text`

#### Scenario: Types that are near each other

- **WHEN** a file holds `let a = cafe24::Category { name: "A" }`, `let b = cafe24::Product { code: "B", name: "B", price: 1 }` and one of `let c: Decimal = 1`, `let c: Option<Int> = 1`, `let c: List<Int> = [1.5]`, `let c: (Int, Int) = (1, 1, 1)`, `let c: cafe24::Category = b` and `let c = cafe24::Product { code: "C", name: "C", price: 1, category: b }`
- **THEN** the check gives one fault, that names the type that is taken and the one that is given

#### Scenario: Two types of one form

- **WHEN** a file holds `struct Width { size: Int }`, `struct Height { size: Int }` and `let a: Width = Height { size: 1 }`
- **THEN** the check gives a fault at `Height { size: 1 }` that names `Width` and `Height`

#### Scenario: Two types of one name

- **WHEN** `one.pleand` and `two.pleand` each hold `struct Price { amount: Int }`, and `main.pleand` holds `let a: one::Price = two::Price { amount: 1 }`
- **THEN** the check gives a fault at `two::Price { amount: 1 }` that names `one::Price` and `two::Price`

### Requirement: The type of a `let` and of a parameter between pipes is found from the item that holds it

A `let` without a type has the type of its value. A parameter between pipes has the type that the place of its function takes, or the one that its uses inside the same item give it. Each has one type. Where the item leaves a type open, the fault stands at the `[]`, the `None` or the parameter that left it open, and says to write the type. What another item does with a value gives it no type. The type of a value is found wherever its item stands: after its use in the file, or in another file.

#### Scenario: A value without a written type

- **WHEN** a file holds `let total: Int = price`, `let price = 9000`, `let names: List<Text> = tens.map(|n| "{n}")` and `let tens = [10, 20]`
- **THEN** the check gives no fault

#### Scenario: A value of another file

- **WHEN** `catalog/tees.pleand` holds `let count = 3`, and `main.pleand` holds `let a: Text = catalog::tees::count`
- **THEN** the check gives a fault in `main.pleand` at `catalog::tees::count` that names `Text` and `Int`

#### Scenario: A type that a later line of the block gives

- **WHEN** a file holds `let a = { let same = |x| x; same(1) }`
- **THEN** the check gives no fault, and `a` has the type `Int`

#### Scenario: A function that is used at two types

- **WHEN** a file holds `let a = { let same = |x| x; let one = same(1); same("1") }`
- **THEN** the check gives a fault at `"1"` that names `Int` and `Text`

#### Scenario: A type that the item leaves open

- **WHEN** a file holds one of `let a = []`, `let a = None`, `let a = [].len()` and `let a = |x| x`
- **THEN** the check gives a fault at `[]`, at `None`, at `[]` or at the `x` between the pipes, that says that its type is not known and is to be written

#### Scenario: A type that only another item would give

- **WHEN** a file holds `let sizes = []` and `let count = sizes.contains(1)`
- **THEN** the check gives one fault, at `[]`

#### Scenario: An open type that is written

- **WHEN** a file holds `let a: List<Int> = []`, `let b: Option<Int> = None` and `let c: fn(Int) -> Int = |x| x`
- **THEN** the check gives no fault

### Requirement: An operator takes values of the types that it is for

`+`, `-` and `*` take two `Int` or two `Decimal` and give that type. `-` before a value takes an `Int` or a `Decimal`. `!`, `&&` and `||` take `Bool`. `<`, `<=`, `>` and `>=` take two `Int`, two `Decimal` or two `Text`. The comparisons, `==` and `!=` among them, give a `Bool`. Where the two sides of an operator that takes two values of one type differ, that is its one fault, and it stands at the right side, or at the part of that side that differs. The fault of a type that an operator does not take stands at the left side, and for `!`, `&&`, `||` and the `-` before a value at the side that has that type.

#### Scenario: Each operator with a type that it takes

- **WHEN** a file holds `let a = [1 + 2 * 3 - -4]`, `let b = [1.5 + 2.5 * 3.5 - -4.5]` and `let c = [!true && false || 1 < 2, 1.5 <= 2.5, "a" > "b", 2 >= 1, 1 == 1, 1 != 1]`
- **THEN** the check gives no fault, and the values have the types `List<Int>`, `List<Decimal>` and `List<Bool>`

#### Scenario: Two sides of different types

- **WHEN** a file holds one of `let a = 1 + 1.5`, `let a = 1.5 * 1`, `let a = "a" + 1`, `let a = 1 < "2"`, `let a = 1 == 1.5` and `let a = 1 != "1"`
- **THEN** the check gives one fault, at the right side, that names both types

#### Scenario: A type that the operator does not take

- **WHEN** a file holds one of `let a = "a" + "b"`, `let a = true - false`, `let a = "a" * "b"`, `let a = -"a"`, `let a = !1`, `let a = 1 && true`, `let a = true || 1`, `let a = true < false`, `let a = true <= false`, `let a = true > false` and `let a = true >= false`
- **THEN** the check gives one fault that names the operator and the type that it does not take, at the `1` of `true || 1`, at the value after `-` and `!`, and at the left side of each other one

#### Scenario: An operator between parameters

- **WHEN** a file holds `let a: fn(Int, Int) -> Int = |x, y| x + y` and `let b: fn(Text, Text) -> Text = |x, y| x + y`
- **THEN** the check gives one fault, in `b`, that says that `+` does not take `Text`

### Requirement: `==`, `!=` and `contains` compare values that can be compared

They take two values of one type that holds, at any depth, no function, no `Secret`, no `Records` and no `Later`. The assigned fields of a thing are not looked at. The fault of a type that cannot be compared stands at the left side, and for `contains` at the list.

#### Scenario: Types that can be compared

- **WHEN** a file holds `struct Price { amount: Int, discount: Option<Decimal> }`, `struct Branch { below: List<Branch> }`, `let a = Price { amount: 1 } == Price { amount: 2 }`, `let b = Branch { below: [] } != Branch { below: [] }`, `let c = cafe24::Category { name: "A" } == cafe24::Category { name: "B" }` and `let d = [(1, "a")].contains((1, "b"))`
- **THEN** the check gives no fault

#### Scenario: Types that cannot

- **WHEN** a file holds `struct Rule { name: Text, apply: fn(Int) -> Int }`, `fn f(a: Rule, b: Later<Int>, c: List<Secret>, d: Records) -> Bool { <comparison> }`, where the comparison is one of `a == a`, `b != b`, `c == c`, `d == d` and `[a].contains(a)`
- **THEN** the check gives a fault that says that the type cannot be compared, and names what it holds: a function, `Later`, `Secret`, `Records` or a function

#### Scenario: A type that holds such a value deeper

- **WHEN** a file holds `enum Key { Open, Held(Secret) }`, `struct Door { keys: List<Key> }` and `fn f(a: Option<Secret>, b: (Int, Secret), c: Key, d: Option<Door>) -> Bool { <comparison> }`, where the comparison is each of `a == a`, `b == b`, `c == c` and `d == d`
- **THEN** the check gives a fault that says that the type cannot be compared, and names `Secret`

#### Scenario: Two values of different types

- **WHEN** a file holds one of `let a = [1] == ["1"]`, `let a = "1" != 1` and `let a = [1].contains("1")`
- **THEN** the check gives one fault, at `"1"`, at `1` or at `"1"`, that names `Int` and `Text`

### Requirement: A text takes the values that have one written form

`{expression}` inside a text takes a `Text`, an `Int`, a `Decimal`, or a value of an enum none of whose variants holds a value.

#### Scenario: Each type that a text takes

- **WHEN** a file holds `enum Size { S, M }`, `let size = S`, `let name = "a"` and `let a = "{name} {1} {1.5} {size} {Fail}"`
- **THEN** the check gives no fault

#### Scenario: A type that a text does not take

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }`, `fn f(a: Bool, b: Shipping, c: List<Int>, d: Secret, e: Later<Int>, g: Option<Text>) -> Text { "{<name>}" }`, where the name is each of `a`, `b`, `c`, `d`, `e` and `g`
- **THEN** the check gives a fault at that name that says that a text does not take its type

### Requirement: The sides of an `if` and the cases of a `match` have one type

The condition of an `if` is a `Bool`. Both sides of an `if`, and the values of the cases of a `match`, have one type, which is the type of the whole. Where the place of the whole takes a type, each side is compared with that one; elsewhere each side is compared with the first. The fault stands at the value of the side that differs, and the whole gets none of its own.

#### Scenario: One type

- **WHEN** a file holds `let a: Int = if 1 < 2 { 1 } else if true { 2 } else { 3 }` and `let b: Text = match a { 1 => "one", _ => "more" }`
- **THEN** the check gives no fault

#### Scenario: A condition of another type

- **WHEN** a file holds `let a = if 1 { 1 } else { 2 }`
- **THEN** the check gives a fault at the `1` of the condition that names `Bool` and `Int`

#### Scenario: Sides and cases of two types

- **WHEN** a file holds one of `let a = if true { 1 } else { "2" }`, `let a = if true { 1 } else if false { 2 } else { "2" }` and `let a = match 1 { 1 => 1, _ => "2" }`
- **THEN** the check gives one fault, at `"2"`, that names `Int` and `Text`

#### Scenario: A whole whose type is written

- **WHEN** a file holds one of `let a: Int = if true { "1" } else { 2 }` and `let a: Int = match 1 { 1 => "1", _ => 2 }`
- **THEN** the check gives one fault, at `"1"`, that names `Int` and `Text`

### Requirement: A record of a `struct` is written with each of its fields

A record names a `struct` or a type of a provider. It writes each field of its type that is not an `Option`, and no field that the type does not have. `..value` at its end takes a value of the same type, from which the fields come that are not written.

#### Scenario: Records with each field, without an `Option` and over another value

- **WHEN** a file holds `struct Price { amount: Int, discount: Option<Int> }`, `struct Empty { }`, `let a = Price { amount: 1, discount: Some(1) }`, `let b = Price { amount: 1 }`, `let c = Price { amount: 2, ..a }`, `let d = Price { ..a }` and `let e = Empty { }`
- **THEN** the check gives no fault

#### Scenario: A field that is left out, and one that the type does not have

- **WHEN** a file holds `struct Price { amount: Int, tax: Int }` and one of `let a = Price { amount: 1 }` and `let a = Price { amount: 1, tax: 1, size: 1 }`
- **THEN** the check gives a fault at the type of the record that names `tax`, or one at `size` that says that `Price` has no such field

#### Scenario: Two fields that are left out

- **WHEN** a file holds `struct Price { amount: Int, tax: Int }` and `let a = Price { }`
- **THEN** the check gives one fault, that names `amount` and `tax`

#### Scenario: A value of another type after `..`

- **WHEN** a file holds `struct Price { amount: Int }`, `struct Cost { amount: Int }`, `let a = Cost { amount: 1 }` and `let b = Price { ..a }`
- **THEN** the check gives one fault, at the `a` after `..`, that names `Price` and `Cost`

#### Scenario: A record of a thing over another thing

- **WHEN** a file holds `let a = cafe24::Product { code: "A", name: "A", price: 1, stock: 1 }` and `let b = cafe24::Product { code: "B", ..a }`
- **THEN** the check gives no fault

#### Scenario: A name that is no `struct`

- **WHEN** a file holds `enum Size { S, M }` and one of `let a = Size { }` and `let a = Text { }`
- **THEN** the check gives a fault at `Size` or at `Text` that says that it has no fields

### Requirement: A point and a name read a field

`value.name` reads a field of a `struct` or of a type of a provider, and has the type of the field. An optional field of a provider gives an `Option` of its type. An assigned field gives a `Later` of its type. The type of the value has to be known from what stands before the point: the item up to there.

#### Scenario: Each kind of field

- **WHEN** a file holds `struct Price { amount: Int, discount: Option<Int> }`, `let price = Price { amount: 1 }`, `let shirt = cafe24::Product { code: "A", name: "A", price: 1, stock: 1 }`, `let a: Int = price.amount`, `let b: Option<Int> = price.discount`, `let c: Text = shirt.name`, `let d: Option<Int> = shirt.stock`, `let e: Option<cafe24::Category> = shirt.category` and `let g: Later<Int> = shirt.number`
- **THEN** the check gives no fault

#### Scenario: A field that the type does not have

- **WHEN** a file holds `struct Price { amount: Int }`, `let price = Price { amount: 1 }` and one of `let a = price.size`, `let a = (1, 2).first` and `let a = "a".length`
- **THEN** the check gives a fault at `size`, at `first` or at `length` that names the type and says that it has no such field

#### Scenario: A field of a parameter

- **WHEN** a file holds `struct Price { amount: Int }`, `let a = [Price { amount: 1 }].map(|p| p.amount)`, `let b: fn(Price) -> Int = |p| p.amount` and `let c = { let read = |p| p.amount; read(Price { amount: 1 }) }`
- **THEN** the check gives one fault, in `c`, at the `p` before `.amount`, that says that its type is not known there and is to be written

### Requirement: A call gives each parameter of a function one value

A call takes a value whose type is a function, and one argument for each of its parameters. Its type is the result of the function. A variant that holds values is a function of them that gives its enum, and a variant that holds none is a value of its enum. The name of a `fn`, of a built-in function and of a variant that holds values can stand where a function is taken.

#### Scenario: Calls of each kind of function

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }`, `fn twice(n: Int) -> Int { n * 2 }`, `let a: Shipping = Fixed(twice(1))`, `let b: List<Shipping> = [1, 2].map(Fixed)`, `let c: List<Int> = [1].map(twice)`, `let d: List<Secret> = ["A"].map(secret)`, `let e: Shipping = Free`, `let g: List<Option<Int>> = [1].map(Some)` and `let h: Int = { let add = |x, y| x + y; add(1, 2) }`
- **THEN** the check gives no fault

#### Scenario: Another count of arguments

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }`, `fn add(a: Int, b: Int) -> Int { a + b }` and one of `let c = add(1)`, `let c = add(1, 2, 3)`, `let c = Fixed()` and `let c: fn(Int) -> Int = |x, y| x`
- **THEN** the check gives one fault, at the call or at the function between pipes, that says how many parameters are taken and how many are given

#### Scenario: A value that is no function

- **WHEN** a file holds `enum Size { S, M }` and one of `let a = 1(2)`, `let a = S()` and `let a = "a"(1)`
- **THEN** the check gives a fault at `1`, at `S` or at `"a"` that names its type and says that it is no function

#### Scenario: A variant without its values

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }` and `let a: Shipping = Fixed`
- **THEN** the check gives a fault at `Fixed` that names `Shipping` and `fn(Int) -> Shipping`

### Requirement: The functions over a list have one type each

A value before a point, a name and arguments is a list. Where its type is open, this makes it a list. For a `List<T>`:

| Function | Takes | Gives |
| --- | --- | --- |
| `map` | `fn(T) -> U` | `List<U>` |
| `filter` | `fn(T) -> Bool` | `List<T>` |
| `flat_map` | `fn(T) -> List<U>` | `List<U>` |
| `fold` | a start of type `U`, and `fn(U, T) -> U` | `U` |
| `zip` | `List<U>` | `List<(T, U)>` |
| `contains` | `T` | `Bool` |
| `len` | nothing | `Int` |

#### Scenario: Each function over a list

- **WHEN** a file holds `let n = [1, 2]`, `let a: List<Text> = n.map(|x| "{x}")`, `let b: List<Int> = n.filter(|x| x > 1)`, `let c: List<Int> = n.flat_map(|x| [x, x])`, `let d: Decimal = n.fold(0.5, |sum, x| sum + 1.5)`, `let e: List<(Int, Text)> = n.zip(["a"])`, `let g: Bool = n.contains(1)`, `let h: Int = n.len()` and `let i: List<Int> = n.fold([], |all, x| [x])`
- **THEN** the check gives no fault

#### Scenario: A function that gives another type

- **WHEN** a file holds `let n = [1, 2]` and one of `let a = n.filter(|x| x)`, `let a = n.flat_map(|x| x)` and `let a = n.fold(0, |sum, x| "{x}")`
- **THEN** the check gives one fault, at the value of the function between pipes, that names the type that is taken and the one that is given

#### Scenario: An argument that the function does not take

- **WHEN** a file holds `let n = [1, 2]` and one of `let a = n.map(1)`, `let a = n.zip(1)`, `let a = n.contains("1")` and `let a = n.len(1)`
- **THEN** the check gives one fault: at the argument, with the type that is taken and the one that is given, and for `len` at the call, with the words that it takes no parameter and one is given

#### Scenario: A parameter that a function over a list makes a list

- **WHEN** a file holds `let a: Int = { let count = |xs| xs.len(); count([1]) }`
- **THEN** the check gives no fault

#### Scenario: A name that is no function over a list

- **WHEN** a file holds `let a = [1].sort()`
- **THEN** the check gives a fault at `sort` that says that a list has no such function

#### Scenario: A value that is no list

- **WHEN** a file holds `struct Rule { apply: fn(Int) -> Int }`, `let rule = Rule { apply: |x| x }` and one of `let a = "a".len()` and `let a = rule.apply(1)`
- **THEN** the check gives a fault at `"a"` or at `rule` that names its type and says that a function after a point is one over a list

#### Scenario: A function that a field holds

- **WHEN** a file holds `struct Rule { apply: fn(Int) -> Int }`, `let rule = Rule { apply: |x| x }` and `let a: Int = (rule.apply)(1)`
- **THEN** the check gives no fault

### Requirement: The built-in functions have one type each

`div` and `rem` take two `Int` and give an `Int`. `round` takes a `Decimal` and an `Int` and gives a `Decimal`. `range` takes two `Int` and gives a `List<Int>`. `secret` takes a `Text` and gives a `Secret`. `postgres` takes a `Secret` and gives a `Records`.

#### Scenario: Each built-in function

- **WHEN** a file holds `let a: Int = div(7, 2) + rem(7, 2)`, `let b: Decimal = round(1.25, 1)`, `let c: List<Int> = range(1, 4)`, `let d: Secret = secret("A")` and `let e: Records = postgres(d)`
- **THEN** the check gives no fault

#### Scenario: A value of another type

- **WHEN** a file holds one of `let a = div(1.5, 2)`, `let a = rem(7, 1.5)`, `let a = round(1, 1)`, `let a = range(1, "2")`, `let a = secret(1)` and `let a = postgres("A")`
- **THEN** the check gives one fault, at the argument whose type is not taken

### Requirement: A pattern has the type of the value that it stands for

A number, a text, `true` and `false` stand for an `Int`, a `Text` and a `Bool`. A variant stands for its enum, with one pattern for each value that it holds. A tuple of patterns stands for a tuple of as many values, and a list of patterns for a list. A name has the type of the value that it stands for, and the name after `..` the type of the list.

#### Scenario: Each pattern

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }` and `fn f(a: Int, b: Text, c: Bool, d: Shipping, e: (Int, Text), g: List<Int>) -> Int { match a { 1 => match b { "a" => 1, _ => 2 }, -1 => match c { true => 1, false => 2 }, x => match d { Free => x, Fixed(n) => match e { (m, t) => match g { [] => n + m, [first, ..rest] => first + rest.len() } } } } }`
- **THEN** the check gives no fault

#### Scenario: A pattern of another type

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }`, `enum Size { S, M }` and one of `let a = match 1 { "1" => 1, _ => 2 }`, `let a = match "1" { 1 => 1, _ => 2 }`, `let a = match 1 { true => 1, _ => 2 }`, `let a = match S { Free => 1, _ => 2 }`, `let a = match (1, 2) { (b, c, d) => 1, _ => 2 }`, `let a = match 1 { [] => 1, _ => 2 }` and `let a = match Fixed(1) { Fixed("1") => 1, _ => 2 }`
- **THEN** the check gives one fault, at the pattern whose type is not that of its value, that names both types

#### Scenario: A variant with another count of patterns

- **WHEN** a file holds `enum Shipping { Free, Fixed(Int) }` and one of `let a = match Fixed(1) { Fixed => 1, _ => 2 }`, `let a = match Fixed(1) { Fixed(b, c) => 1, _ => 2 }` and `let a = match Fixed(1) { Free(b) => 1, _ => 2 }`
- **THEN** the check gives one fault, at that pattern, that says how many values the variant holds

### Requirement: An entry of a `manage` block is a thing

The value of an entry, and the value of a name that stands alone, is a thing of a provider. The value after `..` is a list of pairs of a `Text` and a thing.

#### Scenario: Each form of an entry

- **WHEN** `main.pleand` holds `let tops = cafe24::Category { name: "A" }`, `let more = ["a"].map(|key| (key, cafe24::Category { name: key }))` and `manage shop { tops, other: cafe24::Category { name: "B" }, ..more }`
- **THEN** the check gives no fault

#### Scenario: A value that is no thing

- **WHEN** `main.pleand` holds `let count = 1`, `let place = cafe24::Shop { mall: "a", app: secret("A") }`, `let names = ["a"]`, `let pairs = [("a", 1)]`, `let numbers = [(1, cafe24::Category { name: "A" })]` and one of `manage shop { count }`, `manage shop { a: 1 }`, `manage shop { place }`, `manage shop { ..names }`, `manage shop { ..pairs }` and `manage shop { ..numbers }`
- **THEN** the check gives a fault at `count`, at `1`, at `place`, at `names`, at `pairs` or at `numbers` that names its type and says what an entry takes

### Requirement: An entry of an `environment` block has the type of its name

`records` is a `Records`, `on_drift` is an `OnDrift`, and every other entry is a target of a provider.

#### Scenario: Each entry

- **WHEN** `project.pleand` holds `environment develop { records: postgres(secret("A")), on_drift: Ignore, shop: cafe24::Shop { mall: "a", app: secret("B") } }`
- **THEN** the check gives no fault

#### Scenario: A value of another type

- **WHEN** `project.pleand` holds one of `environment develop { records: secret("A") }`, `environment develop { on_drift: "fail" }`, `environment develop { shop: 1 }` and `environment develop { shop: cafe24::Category { name: "A" } }`
- **THEN** the check gives a fault at the value that names its type and says what the entry takes

### Requirement: The check gives each fault of a type, and no fault that follows from another

A value with a fault has no known type, and a place that takes it, an operator, a call and a field give no second fault for it. Nor does a type that such a value leaves open, a name of a pattern with a fault, and a type that is written with another count of types than it takes. A `let` with a written type, and a call of a `fn`, keep the type that is written. The other items are checked after a fault.

#### Scenario: Faults of their own

- **WHEN** a file holds `let a: Int = "1"`, `let b: Text = 2` and `fn f(n: Int) -> Int { "{!n}" }`
- **THEN** the check gives four faults: at `"1"`, at `2`, at `n` and at `"{!n}"`

#### Scenario: A value with a fault that is used

- **WHEN** a file holds `let a = 1 + "1"`, `let b: Text = a`, `let c = a.name`, `let d = [a, 1]`, `let e = a(1)`, `let g = match a { "x" => 1, _ => 2 }`, `let h = "{a}"`, `let i = a + 1` and `let j = a.map(|x| x)`
- **THEN** the check gives one fault, at the `"1"` of `a`

#### Scenario: A value that is open and stands in a wrong place

- **WHEN** a file holds `let a: Int = []`
- **THEN** the check gives one fault, at `[]`, that names `Int` and a list

#### Scenario: A name of a pattern with a fault

- **WHEN** a file holds `let a = match (1, 2) { (b, c, d) => d, _ => 2 }`
- **THEN** the check gives one fault, at `(b, c, d)`

#### Scenario: A parameter whose type has a fault

- **WHEN** a file holds `fn f(a: List) -> Int { a.len() }`
- **THEN** the check gives one fault, at `List`

#### Scenario: A written type after a fault

- **WHEN** a file holds `let a: Int = "1"`, `let b: Text = a`, `fn f() -> Int { "1" }` and `let c: Text = f()`
- **THEN** the check gives four faults: at each `"1"`, at the `a` of `b` and at `f()`

### Requirement: A type is nested 256 levels deep at most

`Int` is one level, and a type that stands inside another is one level deeper. A `struct`, an `enum` and a type of a provider are named in a type, and what they hold adds no level. Beyond 256 levels the fault stands at the value whose type is too deep.

#### Scenario: A type that grows with each item

- **WHEN** a file holds `let a0 = 1`, and then for each number from 1 to 255 a line such as `let a1 = [a0]`, in which each list holds the value of the line before
- **THEN** the check gives no fault, and with the lines `let a256 = [a255]` and `let a257 = [a256]` after them it gives one fault, at `[a255]`, that says that its type is nested too deep

#### Scenario: A type that grows with each line of a block

- **WHEN** a file holds `let a = { let b0 = 1; let b1 = [b0]; … let b300 = [b299]; 1 }`
- **THEN** the check gives one fault, at `[b255]`

#### Scenario: Types that each hold the next

- **WHEN** a file holds 300 lines such as `struct A0 { next: A1 }`, `struct A300 { last: Int }` after them, and `fn f(a: A0) -> List<A0> { [a] }`
- **THEN** the check gives no fault

### Requirement: No type that is found holds itself

A value whose type would have to hold that same type is a fault, at the value that would make it so.

#### Scenario: A function that is given itself

- **WHEN** a file holds `let a = |x| x(x)`
- **THEN** the check gives one fault, at the second `x` of `x(x)`, that says that its type would hold itself

### Requirement: A fault writes a type as a file writes it

A type in a fault has the form that a file gives it, such as `List<(Text, Product)>` and `fn(Int) -> Bool`. A type of another file and of a provider bears its name alone, and bears its module before it when two types of one name stand in the fault. A part that is not known is written as `_`.

#### Scenario: A type of each form

- **WHEN** `cuts.pleand` holds `struct Cut { size: Int }`, and `main.pleand` holds `let a: Bool = ("a", [cafe24::Category { name: "A" }])`, `let b: Bool = div`, `let c: Bool = cuts::Cut { size: 1 }` and `let d: Bool = [None]`
- **THEN** the faults name `(Text, List<Category>)`, `fn(Int, Int) -> Int`, `Cut` and `List<Option<_>>`

### Requirement: A fault writes a type down to its fourth level

What stands below the fourth level of a type is written as `…`. Of a tuple and of the parameters of a function the first eight are written, and one `…` stands for the others.

#### Scenario: A type of four levels and one of more

- **WHEN** a file holds `let a: Bool = [[[1]]]` and `let b: Bool = [[[[1]]]]`
- **THEN** the faults name `List<List<List<Int>>>` and `List<List<List<List<…>>>>`

#### Scenario: More than eight parts

- **WHEN** a file holds `let a: Bool = (1, 2, 3, 4, 5, 6, 7, 8)`, `let b: Bool = (1, 2, 3, 4, 5, 6, 7, 8, 9)`, and `let c: Bool = f` with a `fn f` that takes nine parameters of the type `Int` and gives an `Int`
- **THEN** the faults name `(Int, Int, Int, Int, Int, Int, Int, Int)`, `(Int, Int, Int, Int, Int, Int, Int, Int, …)` and `fn(Int, Int, Int, Int, Int, Int, Int, Int, …) -> Int`

### Requirement: The provider `naver` gives the fields of its types

| Type | Kind | Fields |
| --- | --- | --- |
| `Store` | target | `account: Text` and `app: Secret`, required |
| `Product` | thing | `code: Text`, `name: Text` and `price: Int`, required; `stock: Int` and `selling: Bool`, optional; `number: Int`, assigned |

A required field is written. An optional field may be left out. An assigned field is never written.

#### Scenario: Each field of a store and of a product

- **WHEN** a file holds `let a = naver::Store { account: "test-store", app: secret("APP") }`, `let b = naver::Product { code: "B", name: "B", price: 1 }`, `let c = naver::Product { code: "C", name: "C", price: 1, stock: 2, selling: false }`, `let d: Option<Bool> = c.selling`, `let e: Option<Int> = c.stock` and `let g: Later<Int> = b.number`
- **THEN** the check gives no fault

#### Scenario: A field of a store or of a product that is left out

- **WHEN** a file holds one of `let a = naver::Store { app: secret("APP") }`, `let a = naver::Store { account: "test-store" }`, `let a = naver::Product { name: "A", price: 1 }`, `let a = naver::Product { code: "A", price: 1 }` and `let a = naver::Product { code: "A", name: "A" }`
- **THEN** the check gives a fault at the type of the record that names the field: `account`, `app`, `code`, `name` or `price`

#### Scenario: The number of a product that is written

- **WHEN** a file holds `let a = naver::Product { code: "A", name: "A", price: 1, number: 1 }`
- **THEN** the check gives a fault at `number` that says that the service assigns it

#### Scenario: A sale state that is no `Bool`

- **WHEN** a file holds one of `let a = naver::Product { code: "A", name: "A", price: 1, selling: "SALE" }` and `let a = naver::Product { code: "A", name: "A", price: 1, selling: 1 }`
- **THEN** the check gives one fault, at `"SALE"` or at the `1` after `selling:`, that names `Bool` and `Text`, or `Bool` and `Int`

#### Scenario: A field that only `cafe24` gives

- **WHEN** a file holds one of `let a = naver::Product { code: "A", name: "A", price: 1, display: true }`, `let a = naver::Product { code: "A", name: "A", price: 1, category: cafe24::Category { name: "A" } }` and `let a = naver::Store { account: "test-store", app: secret("APP"), mall: "test-mall" }`
- **THEN** the check gives a fault at `display`, at `category` or at `mall` that says that the type has no such field

#### Scenario: A store as a target and a product as a thing

- **WHEN** `project.pleand` holds `environment develop { records: postgres(secret("A")), store: naver::Store { account: "test-store", app: secret("APP") } }`, and `main.pleand` holds `manage store { a: naver::Product { code: "A", name: "A", price: 1 } }`
- **THEN** the check gives no fault of a type
