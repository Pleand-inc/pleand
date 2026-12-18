# recursion-of-a-project

## Purpose

Whether the evaluation of each function of a project ends: which calls of a function to itself are accepted, and which types may hold themselves. It reads the trees that the spec `text-of-a-file` gives and the meanings that the spec `names-of-a-project` gives, of a project whose names and types have no fault. Functions that call each other are a fault of `names-of-a-project`. It does not say how long an evaluation takes.

## Requirements

### Requirement: A function calls itself on a part of what a parameter holds

A call of a `fn` to itself, wherever it stands in the body of that `fn`, gives at least one parameter a part of the value that the same parameter holds. At each call that gives no parameter one, the check gives a fault that names the function and says that the call gives no parameter a part of what it holds.

#### Scenario: The rest of a list

- **WHEN** a file holds `fn total(prices: List<Int>) -> Int { match prices { [] => 0, [first, ..rest] => first + total(rest) } }`
- **THEN** the check gives no fault

#### Scenario: One parameter of two gets a part

- **WHEN** a file holds `fn f(a: List<Int>, n: Int) -> Int { match a { [] => n, [_, ..rest] => f(rest, n + 1) } }`
- **THEN** the check gives no fault

#### Scenario: A number that changes with each call

- **WHEN** a file holds `fn forever(n: Int) -> Int { forever(n + 1) }`, or `fn down(n: Int) -> Int { match n { 0 => 0, _ => down(n - 1) } }`
- **THEN** the check gives one fault, at `forever(n + 1)` or at `down(n - 1)`, that names `forever` or `down` and says that the call gives no parameter a part of what it holds

#### Scenario: A part of another parameter

- **WHEN** a file holds `fn f(a: List<Int>, b: List<Int>) -> Int { match a { [] => 0, [_, ..rest] => f(b, rest) } }`
- **THEN** the check gives one fault, at `f(b, rest)`

#### Scenario: A function without a parameter

- **WHEN** a file holds `fn f() -> Int { f() }`
- **THEN** the check gives one fault, at `f()`

#### Scenario: Two calls without a part

- **WHEN** a file holds `fn f(n: Int) -> Int { f(n) + f(1) }`
- **THEN** the check gives two faults, at `f(n)` and at `f(1)`

#### Scenario: A call as the argument of another

- **WHEN** a file holds `fn f(a: List<Int>) -> List<Int> { match a { [] => [], [_, ..rest] => f(f(rest)) } }`
- **THEN** the check gives one fault, at `f(f(rest))`

#### Scenario: A call inside a function between pipes

- **WHEN** a file holds `fn f(a: List<Int>) -> List<Int> { match a { [] => [], [_, ..rest] => [1, 2].flat_map(|n| f(rest)) } }`, or the same with `f(a)` in place of `f(rest)`
- **THEN** the check gives no fault for the first, and one for the second, at `f(a)`

#### Scenario: A call in each other place of a body

- **WHEN** a file holds `struct Price { amount: Int }` and a `fn f(n: Int) -> Int` whose body is one of `let m = f(n); m`, `let text = "{f(n)}"; 1`, `if f(n) == 1 { 1 } else { 2 }`, `if true { f(n) } else { 2 }`, `if true { 1 } else { f(n) }`, `match f(n) { _ => 1 }`, `let price = Price { amount: f(n) }; 1`, `-f(n)`, `[f(n)].len()` and `let pair = (f(n), 1); 1`
- **THEN** the check gives one fault, at `f(n)`

### Requirement: A part is taken out of a value by a pattern, a field or a function over a list

A part of a value is what one of these gives:

- a name that a pattern of a `match` over the value gives to what stands inside a variant, a tuple or a list, and the name of the rest of a list after one value or more;
- a field that is read from the value;
- the parameter that takes the values of the list, in a function between pipes that is written as the argument of `map`, `filter`, `flat_map` or `fold` over the value.

A part of a part is a part of the value. A name that a `let` line gives to a value or to a part stands for it, and so does a name that a pattern gives to the whole of it. When the value of a `match` is a tuple that is written there, each pattern inside a pattern of a tuple stands against the value at its place. Nothing else is a part: not the value itself, and not what an operator, a call, a function over a list, an `if`, a `match` or a block gives, nor what is taken out of that.

#### Scenario: What a pattern names

- **WHEN** a file holds `enum Tree { Leaf, Node(Tree, (Int, Tree)) }` and `fn f(tree: Tree) -> Int { match tree { Leaf => 1, Node(left, (_, right)) => f(left) + f(right) } }`, or `enum Many { Of(List<Many>) }` and `fn g(many: Many) -> Int { match many { Of([]) => 1, Of([first, ..others]) => g(first) } }`
- **THEN** the check gives no fault

#### Scenario: The rest after two values

- **WHEN** a file holds `fn f(a: List<Int>) -> Int { match a { [_, _, ..rest] => f(rest), _ => 0 } }`
- **THEN** the check gives no fault

#### Scenario: A part of a part

- **WHEN** a file holds `fn f(a: List<Int>) -> Int { match a { [] => 0, [_, ..rest] => match rest { [] => 1, [_, ..more] => f(more) } } }`
- **THEN** the check gives no fault

#### Scenario: A field

- **WHEN** a file holds `struct Branch { name: Text, up: Option<Branch> }` and `fn height(branch: Branch) -> Int { match branch.up { None => 1, Some(up) => 1 + height(up) } }`
- **THEN** the check gives no fault

#### Scenario: The values of a list in a function between pipes

- **WHEN** a file holds `struct Branch { name: Text, children: List<Branch> }` and one of `fn f(branch: Branch) -> Int { branch.children.map(|child| f(child)).len() }`, the same with `filter(|child| f(child) == 1)`, the same with `flat_map(|child| [f(child)])`, and `fn f(branch: Branch) -> Int { branch.children.fold(1, |sum, child| sum + f(child)) }`
- **THEN** the check gives no fault

#### Scenario: The sum of a `fold`

- **WHEN** a file holds that `struct` and `fn f(branch: Branch) -> Branch { branch.children.fold(branch, |sum, child| f(sum)) }`
- **THEN** the check gives one fault, at `f(sum)`

#### Scenario: A `let` line

- **WHEN** a file holds `fn f(a: List<Int>) -> Int { match a { [] => 0, [_, ..rest] => { let more = rest; f(more) } } }`, or `fn g(a: List<Int>) -> Int { let b = a; match b { [] => 0, [_, ..rest] => g(rest) } }`
- **THEN** the check gives no fault

#### Scenario: A name that a pattern gives to the whole

- **WHEN** the body of `fn f(a: List<Int>) -> Int` is `match a { all => match all { [] => 0, [_, ..rest] => f(rest) } }`, or `match a { [] => 0, [_, ..rest] => match rest { more => f(more) } }`
- **THEN** the check gives no fault

#### Scenario: Two parameters in the value of a `match`

- **WHEN** a file holds `fn same(a: List<Int>, b: List<Int>) -> Bool { match (a, b) { ([], []) => true, ([x, ..p], [y, ..q]) => x == y && same(p, q), _ => false } }`
- **THEN** the check gives no fault

#### Scenario: The whole under another name

- **WHEN** the body of `fn f(a: List<Int>) -> Int` is one of `match a { all => f(all) }`, `match a { [..rest] => f(rest) }` and `let b = a; f(b)`
- **THEN** the check gives one fault, at the call of `f`

#### Scenario: What something else gives

- **WHEN** a file holds `fn cut(a: List<Int>) -> List<Int> { a }` and `fn f(a: List<Int>) -> Int { match a { [] => 0, [_, ..rest] => f(…) } }` with one of `cut(rest)`, `rest.filter(|n| n > 0)`, `rest.map(|n| n)`, `rest.flat_map(|n| [n])`, `rest.fold(rest, |sum, n| sum)`, `if true { rest } else { rest }`, `match rest { all => all }` and `{ rest }` in place of `…`, or `fn f(n: Int) -> Int { f(n - 1) }`
- **THEN** the check gives one fault, at that call of `f`

#### Scenario: A pattern, a field and a function over a list over what a call gives

- **WHEN** a file holds `struct Branch { name: Text, children: List<Branch> }`, `fn twin(branch: Branch) -> Branch { branch }`, `fn cut(a: List<Int>) -> List<Int> { a }`, and `fn f(a: List<Int>) -> Int { match cut(a) { [] => 0, [_, ..rest] => f(rest) } }` or `fn f(branch: Branch) -> Int { twin(branch).children.map(|child| f(child)).len() }`
- **THEN** the check gives one fault, at `f(rest)` or at `f(child)`

### Requirement: The calls of a function to itself take parts of one parameter

One parameter gets a part of what it holds in every call of a function to itself. When each call gives some parameter a part, and no parameter gets one in all of them, the check gives one fault for the function: at the first call, in the order of their places, that leaves no parameter which it and each call before it give a part. The fault names the function and says that its calls take parts of different parameters.

#### Scenario: Parts of two parameters in turn

- **WHEN** a file holds `fn f(a: List<Int>, b: List<Int>) -> Int { match a { [_, ..rest] => f(rest, [1, 2]), [] => match b { [_, ..more] => f([1, 2], more), [] => 0 } } }`
- **THEN** the check gives one fault, at `f([1, 2], more)`, that names `f` and says that its calls take parts of different parameters

#### Scenario: The third call of four

- **WHEN** a file holds `fn f(a: List<Int>, b: List<Int>) -> Int { match (a, b) { ([_, ..p], [_, ..q]) => f(p, q) + f(p, b) + f(a, q) + f(p, [1]), _ => 0 } }`
- **THEN** the check gives one fault, at `f(a, q)`

#### Scenario: One parameter that each call gives a part

- **WHEN** a file holds `fn f(a: List<Int>, b: List<Int>) -> Int { match (a, b) { ([_, ..p], [_, ..q]) => f(p, q) + f([1], q), _ => 0 } }`
- **THEN** the check gives no fault

#### Scenario: A call without a part beside calls of different parameters

- **WHEN** a file holds `fn f(a: List<Int>, b: List<Int>) -> Int { match (a, b) { ([_, ..p], [_, ..q]) => f(p, b) + f(a, q) + f(a, b), _ => 0 } }`
- **THEN** the check gives one fault, at `f(a, b)`

### Requirement: A function uses its own name only to call itself

Inside its body a `fn` names itself only as what is called. At each other place where it does, the check gives a fault that names the function and says that it uses its own name without calling it.

#### Scenario: Its own name as an argument and in a `let` line

- **WHEN** a file holds `fn f(a: List<Int>) -> Int { a.map(|n| [n]).map(f).len() }`, or `fn g(a: List<Int>) -> Int { let again = g; again(a) }`
- **THEN** the check gives one fault, at the `f` in `map(f)` or at the `g` after `again =`, that names the function and says that it uses its own name without calling it

#### Scenario: Its own name at two places

- **WHEN** a file holds `fn f(a: List<Int>) -> Int { let one = f; let two = f; 1 }`
- **THEN** the check gives two faults, one at each `f` after `=`

#### Scenario: Another function that uses the name

- **WHEN** a file holds `fn one(n: Int) -> Int { n }` and `let all = [1, 2].map(one)`
- **THEN** the check gives no fault

### Requirement: A type holds itself in no parameter of a function

A `struct` or an `enum` holds each type that is written in its declaration, at any depth, and each type that such a type holds. When it holds itself, neither it nor a type that holds it and that it holds is written, inside its declaration, in the parameters of a function type, at any depth. At each place where one is, the check gives a fault that names the type that is written there and says that a type does not hold itself in a parameter of a function.

#### Scenario: A type that takes itself

- **WHEN** a file holds `enum Loop { Again(fn(Loop) -> Int) }`, or `struct Loop { next: fn(Loop) -> Int }`
- **THEN** the check gives one fault, at the `Loop` between the parentheses of `fn`, that names `Loop` and says that a type does not hold itself in a parameter of a function

#### Scenario: Through another type

- **WHEN** a file holds `struct One { two: Option<Two> }` and `struct Two { next: fn(One) -> Int }`
- **THEN** the check gives one fault, at the `One` of the second line, that names `One`

#### Scenario: Deeper in the parameters

- **WHEN** a file holds one of `struct Loop { next: fn(Int, List<(Loop, Int)>) -> Int }`, `struct Loop { next: fn(fn(Loop) -> Int) -> Int }` and `struct Loop { next: Option<fn() -> fn(Loop) -> Int> }`
- **THEN** the check gives one fault, at the second `Loop`

#### Scenario: Two places

- **WHEN** a file holds `struct Loop { one: fn(Loop) -> Int, two: fn(Loop) -> Int }`
- **THEN** the check gives two faults, one at each `Loop` between the parentheses of `fn`

#### Scenario: A type that holds itself and takes another

- **WHEN** a file holds `struct Price { amount: Int }` and `struct Branch { price: Price, children: List<Branch>, fits: fn(Price) -> Bool }`
- **THEN** the check gives no fault

#### Scenario: In the result of a function, and a type that does not hold itself

- **WHEN** a file holds `enum Step { Done, More(fn() -> Step) }`, `struct Price { amount: Int }` and `struct Rule { fits: fn(Price) -> Bool }`
- **THEN** the check gives no fault
