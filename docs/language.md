# The language

What a person writes in `pleand`, what the tool writes, and what each command does. This document states what is to be built. A part that is built has its spec under `specs/`, and where the two differ the spec holds: the reading of [the text of a file](../specs/text-of-a-file/spec.md), what [the names of a project](../specs/names-of-a-project/spec.md) mean, [the types of a project](../specs/types-of-a-project/spec.md), [the cases of a `match`](../specs/cases-of-a-match/spec.md), [the recursion of a project](../specs/recursion-of-a-project/spec.md), [the values of a project](../specs/values-of-a-project/spec.md), [the references of a project](../specs/references-of-a-project/spec.md), [the environments of a project](../specs/environments-of-a-project/spec.md), [the migrations of a project](../specs/migrations-of-a-project/spec.md), [the files of migrations](../specs/files-of-migrations/spec.md), [the folding of migrations](../specs/folding-of-migrations/spec.md), [the records of an environment](../specs/records-of-an-environment/spec.md), [the carrying out of migrations](../specs/carrying-out-of-migrations/spec.md), [`pleand check`](../specs/check-command/spec.md), [`pleand generate`](../specs/generate-command/spec.md) and [`pleand plan`](../specs/plan-command/spec.md).

The sentences that do not change are in the [principles](principles.md), what is in and out is in the [scope](scope.md), and the reasons are in the [decisions](decisions.md). The folder [`examples/shop`](../examples/shop) holds the state file, the environments and the two migrations of this document. Its types `Shop`, `Category` and `Product` are those of the provider `cafe24`, which [Things](#things) describes.

## The files of a project

```text
project.pleand            the environments, written by a person
main.pleand               the state, written by a person
catalog/tees.pleand       a module, written by a person
migrations/
  0001_first.migration    written by the tool
  0002_tees.migration
  snapshot                the state after the last migration, written by the tool
  sum                     a hash for each migration and for the snapshot, written by the tool
```

The folder that holds `project.pleand` is the project. A person changes no file of `migrations/`.

## A state file

```text
use cafe24::{Category, Product}

enum Size { S, M, L }

let tops = Category { name: "상의" }

let shirt = Product {
  code: "SHIRT",
  name: "기본 셔츠",
  price: 13000,
  category: tops,
}

fn tee(size: Size) -> Product {
  Product {
    code: "TEE-{size}",
    name: "티셔츠 {size}",
    price: 9000,
    category: tops,
  }
}

let tees = [S, M, L].map(|size| ("tee_{size}", tee(size)))

manage shop {
  tops,
  shirt,
  ..tees,
}
```

Every thing is a value. `let` gives a value a name, `fn` computes one, and `manage` says which values are things of a target.

## The text of a file

- A file is a text of UTF-8. Spaces, tabs, carriage returns and ends of lines separate words and mean nothing else. `//` starts a comment that ends with the line.
- A name starts with a letter of ASCII or `_`, and goes on with letters of ASCII, digits and `_`. The name of a value, a function, a parameter, a field, an entry, a module, a target or an environment starts with a lower-case letter or `_`, and the name of a type or of a variant with an upper-case letter.
- These words are no names: `use`, `let`, `fn`, `struct`, `enum`, `match`, `if`, `else`, `manage`, `environment`, `true` and `false`.
- A file is a row of items, and each item starts with one of `use`, `let`, `fn`, `struct`, `enum`, `manage` and `environment`. A `let` at the top of a file ends where the next item starts.
- Entries that stand between two signs are separated by commas, and a comma may follow the last entry: the fields of a record and of a `struct`, the variants of an `enum`, the cases of a `match`, the parameters and the arguments of a function, the values of a list and of a tuple, the names of a `use`, the entries of a `manage` and of an `environment` block, the patterns of a variant, of a tuple and of a list, the types between `<` and `>` and between parentheses, and the parameters between pipes.
- A text stands between double quotes on one line and holds any character of Unicode. `{expression}` inside a text puts a value in, and that expression holds no text of its own. `\{`, `\}`, `\"` and `\\` stand for the character itself and `\n` for an end of line. A `}` that closes no expression, and `\` before another character, are faults.
- An expression, a pattern or a type is nested 256 levels deep at most. The levels are counted from the value and from the type that an item holds. A part of a row counts as a level: the left side of an operator, and the value before a call, a field or a function over it. So `a + a + …` holds 256 `+` at most, and a longer sum is written as a list that is folded. A block after `else` and the pattern of a case count as a level too.

## Types

| Type | Values |
| --- | --- |
| `Text` | `"기본 셔츠"` |
| `Int` | `12000`, a whole number of 64 bits with a sign |
| `Decimal` | `9.90`, a decimal number of 38 digits at most that is kept exactly |
| `Bool` | `true`, `false` |
| `List<T>` | `[S, M, L]` |
| `Option<T>` | `Some(9000)`, `None` |
| `(A, B)` | `("tee_S", tee(S))`, a tuple of two values or more |
| a `struct` | `Price { amount: 9000 }` |
| an `enum` | `S`, `Fixed(3000)` |
| `fn(A) -> B` | `tee`, or a function written with pipes: `\|size\| tee(size)` |
| `Secret` | `secret("CAFE24_APP")` |
| `Records` | `postgres(secret("RECORDS_URL"))` |
| `Later<T>` | `shirt.number`, a value that a service assigns |

- A person declares a type with `struct` or `enum`:

  ```text
  struct Price { amount: Int, discount: Option<Int> }

  enum Shipping { Free, Fixed(Int) }
  ```

- A `struct` may have no field. An `enum` has one variant or more.
- `fn() -> Int` is the type of a function without a parameter.
- A field of a `struct` whose type is an `Option` may be left out, and is then `None`. What a field that is left out means in a thing is in [Things](#things).
- `Price { amount: 8000, ..price }` is `price` with another `amount`.
- A variant is written alone, such as `S`, when one enum in reach has a variant of that name, and with its enum, such as `Size::S`, when two have. The enums in reach are those of the file, those that a `use` brings in, and the built-in ones: `Option`, and `OnDrift` with `Fail`, `Revert` and `Ignore`.
- In one `struct` no two fields have one name, in one `enum` no two variants, and in one record no two fields.
- The parameters and the result of a `fn` carry their types. The type of a `let` and of the parameters between pipes is found from the item that holds them, and `let price: Int = 9000` writes it. A type that the item leaves open is to be written: `let sizes = []` is refused, and `let sizes: List<Size> = []` is not. A function between pipes has one type: one that was called with an `Int` takes no `Text` after it.
- The type of a value is known before a field of it is read. `let amount = |price| price.amount` is refused, and `let amount: fn(Price) -> Int = |price| price.amount` is not.
- A value of each `struct` and `enum` can be written: `struct Link { next: Option<Link> }` is allowed, and `struct Loop { next: Loop }`, each value of which needs another one, is refused.
- A `struct` and an `enum` do not hold themselves in a parameter of a function, directly or through another type: `enum Loop { Again(fn(Loop) -> Int) }` is refused, because a function that takes a `Loop` could go on without end and never name itself. `enum Step { Done, More(fn() -> Step) }` is allowed.
- The type of a value is nested 256 levels deep at most. A `struct` and an `enum` count as one level, whatever they hold.
- Each expression is checked against its type before anything is evaluated. A value of one type never stands for another: an `Int` is not a `Decimal`, and a `Product` is not a `Category`.

## Expressions

- From the tightest to the loosest: `!` and `-` before one value; `*`; `+` and `-`; `==`, `!=`, `<`, `<=`, `>` and `>=`; `&&`; `||`. `*`, `+`, `-`, `&&` and `||` group from the left, and two comparisons do not stand in a row without parentheses. A call and a field bind tighter than `!` and `-` before the value: `!sizes.contains(S)` negates the result of `contains`.
- `+`, `-` and `*` take two `Int` or two `Decimal`. `div(a, b)` and `rem(a, b)` take two `Int`: `div` rounds toward zero, and `rem` has the sign of `a`. `round(d, places)` gives a `Decimal` with that many places, and rounds a half away from zero. The language has no other division.
- A result that leaves the 64 bits of an `Int` is a fault, and so are a division by zero, a `Decimal` of more than 38 digits and `round` with fewer than 0 places. The digits of a `Decimal` are counted before and after its point together, without the zeros before its first digit on the left of the point and without the zeros at its end on the right of it. No result is rounded but by `round`.
- An `if` evaluates one of its sides, a `match` the value of one case, and `&&` and `||` their right side only when the left one does not settle the result. Everything else that is written is evaluated, each `let` line among it, whether something uses it or not.
- Two `Decimal` are equal when they are the same number: `9.90 == 9.9`. In a text a `Decimal` is written without zeros at its end.
- `==` and `!=` compare two values of one type that holds no function, no `Secret`, no `Records` and no `Later`. `<`, `<=`, `>` and `>=` compare two `Int`, two `Decimal` or two `Text`. `&&`, `||` and `!` take `Bool`.
- `{expression}` inside a text takes a `Text`, an `Int`, a `Decimal`, or a value of an enum none of whose variants holds a value, which gives the name of its variant.
- `if` has an `else`, and both sides have one type: `if size == L { 10000 } else { 9000 }`. Another `if` may follow `else`: `if b { 1 } else if c { 2 } else { 3 }`.
- `match` covers every case of its value, and some value reaches each of its cases. A case after others that take every value it could take is refused.

  ```text
  fn fee(shipping: Shipping) -> Int {
    match shipping {
      Free => 0,
      Fixed(amount) => amount,
    }
  }
  ```

- A case of a `match` starts with a pattern: `_`, which fits any value; a name, which fits any value and names it; an `Int`, with or without `-` before it, a `Text` without an expression in it, or a `Bool`; a variant, by its name or by a path, with a pattern for each value that it holds; a tuple of patterns; and for a list `[]`, `[first, second]` with one pattern for each value, and `[first, ..rest]`, in which `rest` names the list after the first value.
- The cases of a `match` are compared with each other in 10,000,000 steps at most. A `match` that needs more, such as one over 61 `Bool` whose cases each look at another pair of them, is refused and is to be split.
- A record between braces that stands in the condition of an `if` or as the value of a `match` is written between parentheses, so that the `{` after the condition opens the block.
- A block is `let` lines, each ended by `;`, and one last expression, which is its value: `{ let base = 9000; base + fee(shipping) }`. A block stands wherever an expression stands.
- Parentheses around two expressions or more are a tuple. Parentheses around one expression group it and hold no comma.
- `.` followed by a name and `(` calls a function over a list: `map`, `filter`, `flat_map`, `fold`, `zip`, `contains` and `len`, as in `prices.len()`. `.` followed by a name alone reads a field. `range(1, 4)` is `[1, 2, 3]`.
- `zip` takes two lists of one length. Two lists of different lengths are a fault, so that no value is dropped without a word.

## Functions

- A function is its parameters and one expression. It changes nothing, and it reads only what is in reach: its parameters, the `let` lines of its blocks that stand before the place, the names that the pattern of a case gives, the names at the top of its file, wherever they stand, the names that its file brings in with `use`, and the built-in names.
- The built-in names are the types of the table in [Types](#types) and `OnDrift`, their variants, and the functions `div`, `rem`, `round`, `range`, `secret` and `postgres`.
- A name is not given again where it is in reach: a parameter, a `let` line and a name of a pattern take no name of the top of the file, no built-in name and no name of a block or of a function around them. A file gives each name at its top once.
- A function may call itself only on a part of what one of its parameters holds, given to that same parameter, and it is one parameter for all of its calls. A part is smaller than what holds it, so such a function ends.

  ```text
  fn total(prices: List<Int>) -> Int {
    match prices {
      [] => 0,
      [first, ..rest] => first + total(rest),
    }
  }
  ```

  ```text
  fn forever(n: Int) -> Int { forever(n + 1) }
  ```

  The check accepts `total` and refuses `forever`. What counts down a number is written with `range` and `fold`.

- A part is taken out of a value in one of three ways: by the pattern of a `match`, as a value inside a variant, a tuple or a list, or as the rest of a list after one value or more; by reading a field; and by `map`, `filter`, `flat_map` or `fold`, which give each value of a list to the function between pipes that is written there. A part of a part is a part, and a `let` line gives it another name. What a call, an operator, an `if`, a `match` or a block gives is no part.

  ```text
  struct Branch { name: Text, children: List<Branch> }

  fn count(branch: Branch) -> Int {
    branch.children.fold(1, |sum, child| sum + count(child))
  }
  ```

- A function uses its own name in such a call and in no other way: it does not hand itself to another function. `children.map(count)` inside `count` is refused, and `children.map(|child| count(child))` is not.
- Apart from such a call, the names at the top of the files of a project form no circle: no `let` and no `fn` uses a name that uses it back, through however many names.
- So the evaluation of a project that the check accepts ends, and the check does not say after how long. An evaluation takes 1,000,000,000 steps and holds 10,000,000 values at most, and a project that needs more, such as one with `range(1, 9000000000000000000)`, is a fault. Both are counted from the files alone, so a project passes on each computer or on none. A step is about one expression that is evaluated or one value that is compared. A value that is held counts until the evaluation ends, also when nothing needs it any more.
- Nothing in the language reads a clock, a random number, the network, a variable of the environment or a file. `use` is the one way in which a file takes in another.

## Modules

- Each file is a module, and every name at its top can be used from another file. `catalog/tees.pleand` is the module `catalog::tees`.
- `use catalog::tees::{tee, tees}` brings names in, and `use catalog::tees::tee` one name. `catalog::tees::tee` names one without a `use`.
- A `use` and a path name what a `let`, a `fn`, a `struct` or an `enum` gives at the top of a module, or a type of a provider. They name no module, and no name that the module itself brings in. A `use` brings in no variant; a path names one after its enum, as in `catalog::tees::Size::S`.
- Each part of the path of a file is a name that starts with a lower-case letter: `catalog/my-tees.pleand` is refused.
- A file below the top of a project is a module whatever its name: `catalog/main.pleand` is the module `catalog::main`, and holds no `manage` block.
- A provider is a module that the tool holds. There are two: `cafe24`, and `naver` for Naver Commerce. No `.pleand` file at the top of a project bears the name of a provider, and a folder there that bears one holds no `.pleand` file.
- A `use` brings one name in once, so a file that uses the products of both providers writes `cafe24::Product` and `naver::Product`.
- A circle of files that use each other is refused.

## Things

- A provider gives the types of its things and the type of its target. `cafe24` gives the things `Category` and `Product` and the target `Shop`, and `naver` the thing `Product` and the target `Store`. The spec on [the types of a project](../specs/types-of-a-project/spec.md) holds the fields of each.
- A field of a thing is required, optional or assigned.
  - A required field is written.
  - An optional field that is left out is not managed, whatever its type: the tool does not write it, and the service keeps what it has. An optional field whose type is an `Option` and that is written as `None` is managed, and the service is to hold no value in it. A `Bool` that is left out is not `false`: a product without `selling` is not one that is off sale, and to take `selling: false` out of a file does not put the product on sale.
  - An assigned field, such as the number that a shop gives a product, is never written.
- Reading an optional field gives an `Option<T>`, because the field may have been left out. `shirt.stock` is an `Option<Int>`, and a `match` gives what holds without it.
- Reading an assigned field gives a `Later<T>`: `shirt.number` is the number of the managed thing that is equal to `shirt`, found as a reference is. A field of another thing takes a `Later` when that is its type. Nothing is computed from one: no text, no comparison, no operator and no `if` takes it, and no pattern but `_` and a name fits it.
- A field that both providers have has one name, and means the same in both. These need a word:

  | Field | What it says |
  | --- | --- |
  | `selling` | Whether the seller sells the product. A product of `naver` that is sold out, and whose sale the seller did not stop, has `true` |
  | `display` | Whether the shop shows the product, which `cafe24` holds apart from its sale. `naver::Product` has no such field |
  | `stock` | How many are left. Each order changes it in the service, so a `stock` that is written is a difference after each sale, which `on_drift` handles. Left out, it is not managed |
  | `number` | The number that the service gives the product. For `naver` it is that of the origin product, `originProductNo`, and not the one that the seller centre shows |

## `manage`

```text
manage shop {
  tops,
  shirt,
  basic: Product { code: "BASIC", name: "무지 티", price: 7000, category: tops },
  ..tees,
}
```

- `manage <target> { … }` stands in `main.pleand`, once for each target.
- An entry is a name with a value. `tops` alone stands for `tops: tops`. `..tees` puts in each pair of a `List<(Text, T)>`, and the text of each pair has the form of a name of a value and is no word of the language. A block holds such entries at any place, and as many as it needs.
- The name of an entry is the address of the thing: `shop.shirt`. No two entries of one block have one name. Name an entry by what the thing is, such as `tee_S`. When entries are named by their place in a list and one is taken out, each thing after it gets the address of the one before it, and the migration changes all of them.
- The value of an entry is a thing of the provider of the target, so the things of one block are of one provider. A project that keeps the products of both services has a block for each:

  ```text
  manage shop {
    shirt: cafe24::Product { code: "SHIRT", name: "기본 셔츠", price: 12000, selling: true },
  }

  manage store {
    shirt: naver::Product { code: "SHIRT", name: "기본 셔츠", price: 12000, selling: false },
  }
  ```

- A field that holds another thing, such as `category: tops`, is a reference. The tool finds the entry of the same block that is equal to it: the same type, with equal written fields, where two `Later` are equal when they read the same field of equal things. When no entry is equal, the check fails and names the entry, the field and the thing that was looked for. So that one entry is found, no two entries of one block are equal. Two entries of two blocks may be.
- The result of a project is its `manage` blocks: for each address, a thing with its written fields. Nothing of a service was read to compute it.

## Secrets

- `secret("NAME")` names a secret and holds none. When a command needs the value, it reads the variable `NAME` of the environment of its own process.
- A `Secret` can be named, handed on and held like any value, as in `let app = secret("CAFE24_APP")`, and nothing shows it or looks into it: no text, no comparison, no operator and no `if` takes it, and no pattern but `_` and a name fits it. A migration, the snapshot and the records hold the name, and no output holds the value.

## Environments

```text
environment develop {
  records:  postgres(secret("DEVELOP_RECORDS_URL")),
  on_drift: Fail,
  shop:     cafe24::Shop { mall: "test-mall", app: secret("CAFE24_APP") },
}

environment main {
  records: postgres(secret("MAIN_RECORDS_URL")),
  shop:    cafe24::Shop { mall: "real-mall", app: secret("CAFE24_APP") },
}
```

- `project.pleand` holds one `environment` block or more, and nothing else.
- `records` is written in each environment. It names the store of the environment, a database of PostgreSQL, with `postgres`, which takes the `Secret` of its address. The section on the records says what it holds.
- `on_drift` is `Fail`, `Revert` or `Ignore`, the variants of the built-in type `OnDrift`, and `Fail` when it is left out.
- No two `environment` blocks have one name, and no two entries of one block.
- Every other entry is a target, and no target is named `records` or `on_drift`. Each environment names each target that `main.pleand` manages, with the type of target of the provider whose things the block holds. It may name a target that no block manages: the things of a block that was taken out are deleted there.
- A command calls a target of the environment that it was given, and no other account of any service.

## Migrations

`pleand generate` evaluates the state, compares it with `migrations/snapshot`, and writes the difference as the next migration:

```text
migration 0002_tees
after 0001_first

create shop.tee_S Product { code: "TEE-S", name: "티셔츠 S", price: 9000, category: shop.tops }
create shop.tee_M Product { code: "TEE-M", name: "티셔츠 M", price: 9000, category: shop.tops }
create shop.tee_L Product { code: "TEE-L", name: "티셔츠 L", price: 9000, category: shop.tops }
update shop.shirt { price: 12000 => 13000 }
```

- A migration holds only operations of the tool, with plain values. It holds no function and no request of a service.
- The first line is `migration` and the name of the file without `.migration`: a number of four digits, or of more after `9999`, which counts up from `0001`, `_`, and the name that `--name` gives. The second line is `after` and the migration before it, or `after nothing` in the first migration. Without a `migrations/snapshot`, the state before is empty.
- The operations are `create <address> <type> { fields }`, `update <address> { field: old => new }`, `delete <address> <type> { fields }` and `rename <address> => <address>`. A field that starts or stops being managed has `unmanaged` on one side: `update shop.shirt { stock: unmanaged => 40 }`.
- The fields of a thing stand in the order in which its type has them, whatever the order in the state file. A reference is written as an address, such as `shop.tops`, a `Later` as an address with its field, such as `shop.shirt.number`, a secret as `secret("NAME")`, and a `Bool` as `true` or `false`, as in `update shop.shirt { selling: true => false }`.
- The operations stand in an order in which each can be carried out: the renames, what is made, what is changed, and what is deleted. A thing is made after the things that it refers to, changed after the changed ones among them, and deleted after the things that referred to it.
- An address keeps its type, and a block keeps its provider: a thing of another type gets another name, and things of another provider get a block of another name. After a migration that deleted the thing of an address, the next one may make a thing of any type there.
- When nothing differs, `generate` writes nothing and says so.

`generate` asks nothing. When it lacks an answer, it writes nothing and prints each answer that it lacks with the option that gives it:

- `--name <name>` names the migration.
- `--delete` agrees to the deletions.
- `--rename old=new` says that the thing of an address that is gone has a new address now, and writes a `rename`. An answer is needed for each address that is gone while a new address of the same block holds an equal thing. The option also takes two things of one type that differ, and what differs is an `update` after the `rename`.
- `--no-rename` says that no other thing has a new address. It writes a `delete` and a `create`, and does not agree to the deletion.

### The snapshot and `sum`

`generate` also writes `migrations/snapshot`, the state that the migrations give together. It names the last migration, and holds one thing a line in the order of the addresses, with the provider before the type:

```text
snapshot 0001_first

shop.shirt cafe24::Product { code: "SHIRT", name: "기본 셔츠", price: 12000, category: shop.tops }
shop.tops cafe24::Category { name: "상의" }
```

`migrations/sum` holds the name and a hash of each migration, and in its last line those of `snapshot`. A hash also covers the line before it, so a file that was changed, taken out or put in no longer fits `sum`. `pleand check`, `pleand generate` and `pleand plan` then name the first file that does not fit, and a person gives the folder `migrations` the files that git has, and no other migration.

Two branches of git that each add a migration both change the last line of `sum`, so git reports their merge as a conflict. The later branch takes its own migration out, takes `snapshot` and `sum` as the other branch has them, and runs `pleand generate` again. The new migration then holds what the later branch changes after the other one.

### Folding

An environment can lack several migrations, and what they leave together is less than what each of them holds. `pleand plan --env <name>` reads the records of an environment and prints it. `pleand plan --after <migration>` needs no records: it prints it for an environment whose last migration is that one, and with `--after nothing` for a new environment:

```text
$ pleand plan examples/shop --after nothing
2 migrations to carry out (0001_first, 0002_tees)
6 operations -> 5 to send
  create shop.tops Category { name: "상의" }
  create shop.shirt Product { code: "SHIRT", name: "기본 셔츠", price: 13000, category: shop.tops }
  create shop.tee_S Product { code: "TEE-S", name: "티셔츠 S", price: 9000, category: shop.tops }
  create shop.tee_M Product { code: "TEE-M", name: "티셔츠 M", price: 9000, category: shop.tops }
  create shop.tee_L Product { code: "TEE-L", name: "티셔츠 L", price: 9000, category: shop.tops }
```

- A thing gets one operation in place of many. One that is made and then changed is made with its last fields, one that is changed twice is changed once, one that is changed and then deleted is deleted, and one whose change is taken back, or that is made and then deleted, gets none.
- A `rename` is no call, because a service does not know an address, and neither is an `update` in which fields are only no longer managed. The plan shows them with `(not sent)`. The renames are carried out at once, and a thing that is renamed and then deleted is deleted at the address that the environment knows.
- The migrations are divided into steps, which are folded and carried out one after the other, where one step would leave another state: when a thing is deleted and another one gets its address, and when a field is written and then no longer managed.
- `plan` first finds what `check` finds. It then goes through every migration, and a migration that does not fit the ones before it is a fault, and so is a snapshot that the migrations do not give. `check` does not look for these two.

## Carrying out

`pleand migrate --env develop` brings the targets of an environment to the state of the migrations:

```text
$ pleand migrate --env develop
develop: 2 migrations to carry out (0002_tees, 0003_price)
5 operations -> 4 calls
  create shop.tee_S    done
  create shop.tee_M    done
  create shop.tee_L    done
  update shop.shirt    done (kept the price 12000)
```

Here `0003_price` changes the price of `shop.shirt` once more, and the two changes of that price go out as one call.

1. It fails before any call when a migration does not fit `sum`, when the records do not fit the project, as the next section says, when an operation needs a target that the environment does not name, or when another run is at work.
2. It takes the migrations that the records do not hold as carried out, in their order, and folds their operations as the section on folding says.
3. With `Fail` or `Revert` it reads the managed fields of each managed thing. A field differs when the service has neither the value that was last written nor the one that the migrations give it in the end. So a run goes on when a person took the value of the service over into the state file, when the files no longer manage the field, and when they delete the thing. With `Fail`, a difference ends the run before any write, and the output names each thing, field and value. With `Revert`, each difference is written back, in one call with a change of the first step or in a call of its own before it. With `Ignore` it reads only the things that this run changes or deletes.
4. Before it changes a thing, it reads the fields that it changes, and before it deletes one, the whole thing. A reading is used for one call and for a short time, which the provider sets, and then the thing is read again. What the service held stands in the records before the call goes out. What a person changes between the reading and the call is written over and not kept.
5. It sends the calls in the order of the operations, within the limits of the service, and each one after the answer of the one before it. A call stands in the records before it goes out, and its result before the next one goes out.
6. A call that the service refuses ends the run with the words of the service. What was carried out before it stays. When a later migration corrects the thing, the next `migrate` folds the two.
7. A run that was cut is gone on with by the next `migrate`, which folds again from what each thing has. When the answer of the last call is not known, it first waits until that call can no longer be on its way. Then it sends the request with which the provider finds a thing that was made, and makes the thing only when it is not there. After a change or a deletion it reads the thing, and sends the call again only when the service does not have its result. A change of secrets alone is sent again without a look.
8. A thing that a person deleted in the service is not made again. With `Fail` and `Revert` the run ends before any write and names it, and with `Ignore` it ends when a change of that thing comes. When the files delete the thing too, the run writes down that it is gone and sends nothing for it.

### The records

The store of an environment is the schema `pleand` of its database. The first `migrate` makes it, and what else the database holds is neither read nor changed.

| Table | What it holds |
| --- | --- |
| `pleand.environment` | The name of the environment, the number of the last run, whether that run wrote that it ended, and the time of the last write |
| `pleand.targets` | Each target with its provider, its type and its fields |
| `pleand.migrations` | Each migration with its hash, its place in the folder and the time at which it was carried out |
| `pleand.things` | Each thing with its address, its fields as they were last sent, what the service gave to it, such as its number, the migration whose state it has, and whether it is there |
| `pleand.request` | The call whose answer is not known, with the values that it writes over |
| `pleand.kept` | Each value that was written over, with its thing, its field, the migration, the time, and whether the tool had written it. A deleted thing is one row that names no field and holds the whole thing as the service gave it |

- A field that is a reference holds what the service gave to the thing that it refers to, a secret its name, and a `Bool` a boolean of JSON. The row of a deleted thing stays, with `is_there` `false`.
- A row of `pleand.kept` is never changed or taken out, so the table grows with each change. `null` is a field that was empty in the service. Of a secret the row says only that the field held one. The whole of a thing holds none of the fields that the provider knows as secrets.
- Records of another environment are refused. So are records with a migration that the folder does not have or has with other text, with a target that is another account, such as another `mall`, and with a row that the migrations do not give. The fields of a row are not compared with the migrations.
- The records are not asked whether they are the newest. A database that is put back to an older copy, as when a branch of a database is reset, no longer knows what was made after that copy, and the next `migrate` makes it again.
- The address is that of a PostgreSQL, such as `postgres://role:password@host/database?sslmode=require`. With TLS the certificate and the name of the server are always checked. No message shows a part of the address.

`pleand plan --env` also tells what a run left that did not carry out everything:

```text
$ pleand plan examples/shop --env develop
develop: 1 migration to carry out (0002_tees)
4 operations -> 3 to send
the last run did not write that it ended: it is at work, or it was cut. Its last write was 3 minutes ago
1 thing already has the state of a later migration
the answer of `create shop.tee_M` is not known, and the next run looks at the service for what became of it first
  create shop.tee_M Product { code: "TEE-M", name: "티셔츠 M", price: 9000, category: shop.tops }
  create shop.tee_L Product { code: "TEE-L", name: "티셔츠 L", price: 9000, category: shop.tops }
  update shop.shirt { price: 12000 => 13000 }
```

## Commands

| Command | What it does | Calls a service |
| --- | --- | --- |
| `pleand check` | Checks the text of the files, the types, the recursion, the values, the references and the environments, that the files of `migrations` fit `sum`, and that `generate` has nothing to write | No |
| `pleand fmt` | Writes each file in the one form of the formatter. `--check` changes nothing and fails on a file that is not in it | No |
| `pleand generate` | Writes the next migration, or says which answers it lacks | No |
| `pleand plan --after <migration>` | Prints what an environment with that last migration would get, from the files of the project alone | No |
| `pleand plan --env <name>` | Prints what `migrate` would carry out, from the records of the environment, and writes nothing | No |
| `pleand migrate --env <name>` | Carries out the migrations that the environment lacks | Yes |
| `pleand drift --env <name>` | Prints each managed field that differs from what was last written, and changes nothing | Reads |
| `pleand history <address> --env <name>` | Prints each value of the thing that was written over, with its time and its migration, and the line that gives it back when it is put into the state file | No |

A command ends with 0 when it did what it was asked and found no fault, and with another status otherwise. `drift` ends with 1 when a field differs.

A program that holds the texts of a project in memory gets the faults, the things, the next migration and the plan after a migration without a folder and without a command. The spec on [a project in memory](../specs/project-in-memory/spec.md) says what a program in Rust gets, and the one on [the module for JavaScript](../specs/module-for-javascript/spec.md) the shape of each answer there.

## Faults

A fault says what was expected, names the file, the line and the column, shows the line, and marks the faulty part. The column counts characters. A fault of a whole file or folder names its path alone.

```text
error: this place takes `Category`, and the value is `Product`
 --> main.pleand:9:13
  category: shirt,
            ^^^^^
```

A part that goes on after its line is marked up to the end of that line. A type is written down to its fourth level, a tuple and the parameters of a function up to the eighth, and `…` stands for the rest.

`pleand check` gives one fault of the text a file at most, and reads the other files after a fault. When no file has a fault of its text, it gives each fault of a name, when no name has one, each fault of a type, when no type has one, each fault of the recursion, when the recursion has none, the faults of the values, when the values have none, the faults of the references and of the environments, and when these have none, the first fault of the folder `migrations`, or that no migration holds the state. One mistake gives one fault: what follows from a value with a fault is not told, and a thing that many entries refer to and no entry holds is told once. The value of a `let` at the top and of an entry ends at its first fault, and a fault that stands in a function names the `let` or the entry that called it.
