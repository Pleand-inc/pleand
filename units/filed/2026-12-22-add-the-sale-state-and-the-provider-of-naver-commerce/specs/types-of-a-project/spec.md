## ADDED Requirements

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

## MODIFIED Requirements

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
