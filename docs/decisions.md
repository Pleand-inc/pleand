# Decisions

The entries are about the [principles](principles.md), the [scope](scope.md) and the [language](language.md). An entry is found by the number of its sentence, or by the name of its section of the language.

A sentence of those documents without an entry here was written without a decision between options.

## Principles

### A-1, A-2 A person writes the state, and the tool writes each migration

- Reason: not recorded.
- Rejected: no migration file, with the calls computed from the state at each run. Not recorded why.

### B-1 The language has a grammar of its own

- Reason: not recorded.
- Rejected: HCL. Not recorded why.

### B-2, B-3, B-4 The language is typed and pure, has functions, and accepts a recursion only in a form that is checked to end

- Reason: a language that is typed and pure is checked before anything runs, so functions need not be given up for safety. Tools that began with declarations alone added computation later: Atlas added loops and variables, and Prisma added a builder in TypeScript.
- Rejected: declarations and references alone. A shop with hundreds of similar products gives a long file, and the computation comes in later from outside the language.
- Rejected: recursion without a check. A file could run without end, and the tool would need a limit on time.
- Cost: a type checker, an evaluator and the check that a recursion ends, by an estimate 6,000 to 8,000 lines of Rust more than declarations alone. The release of cargo-anneal at hand hardly proves a type checker or an evaluator, so tests and models carry them.

### B-5 The evaluation ends before the first call of a service

- Reason: Terraform refuses a plan when the key of an object rests on a value that a service gives after a call. When every computation is over before the first call, each thing has its address before anything is sent.

### B-6 Every thing is a value, and a `manage` block names the things

- Reason: not recorded.
- Rejected: a declaration with a name of its own for each thing, with functions that return values. It gives a reader two notions, the declaration and the value.
- Cost: a value has no name, so a reference is found by an equal value, and no two managed things of one target are equal.

### C-3 The value that was there is kept before it is written over

- Reason: a person whose work in a service was written over asks where it is, and it can then be found and given back.

### C-5 A change made outside the tool is handled as the environment says, and the run fails when the environment says nothing

- Reason: a tool for many users does not write silently over a value that an operator set by hand.
- Rejected: taking the change back when the environment says nothing.
- Rejected: no value when the environment says nothing, so that each environment writes one.
- Cost: after a change by hand, each run fails until a person acts on it.

### D-1, D-2 A provider is compiled into the tool and sends no request

- Reason: each provider at hand is written by the makers of the tool, the tool is one program to hand out, and it runs no code of another party. The engine holds the limits of a service, the folding of calls and the tokens in any form, so a provider needs no network, and can be moved out of the tool later.
- Rejected: a separate program for each provider. It needs a program for each platform, signatures and matching versions, it is not isolated, and fake providers were published in 2026.
- Rejected: a WebAssembly module for each provider. The standard way for a module to send a request was experimental when it was read.
- Rejected: a provider written as data. It worked where the things of a service share one shape, and the first two services differ in how a change is written.
- Cost: another person adds a service only through this repository, and a fix of one provider is a release of the whole tool.

## Scope

### S-1 The language is settled as a document before any code

- Reason: the shape of a language is changed in a document within minutes, and in a parser with its tests within a unit of work.
- Rejected: the thinnest thing that runs to the end first. It settles the grammar only for the part that it needs.
- Rejected: the parser and the formatter first.
- Cost: nothing runs until the next unit of work, and a fault that only a parser finds stays in the document until then.

### S-3 Rust, Quint and cargo-anneal

- Reason: not recorded.

### S-4 cafe24 first, then Naver Commerce

- Reason: not recorded.

### S-7 The repository is public from its first commit

- Reason: not recorded.

### The name `pleand`

- Reason: not recorded.
- Rejected: `settings-as-code`. The words name a category, as "infrastructure as code" does, and not a thing.
- Rejected: `commerce-as-code`. Another vendor uses the words for an idea of its own, and the tool is meant for services that are not shops too.
- Rejected: `trueup`. A company bears the name.

## The language

### Expressions: a `Decimal` holds 38 digits, and a result that needs more is a fault

- Reason: 38 digits are the most that each whole number of 128 bits with a sign holds, and no digit is dropped without a word.
- Rejected: digits without an end. Each product adds up the places of both factors.

### Expressions: `zip` refuses two lists of different lengths

- Reason: the values that are left over would be dropped without a word, and a list of products that loses its last one gives a migration that deletes that product.
- Cost: who wants the shorter length writes it.

### Functions: an evaluation has a limit on its steps and one on the values that it holds

- Reason: that a recursion ends says nothing of when. A count from the files alone gives the same answer on each computer, as B-3 asks.
- Rejected: a limit on time. A project would pass on one computer and fail on another.
- Rejected: no limit. The system ends the program when the memory is full, and nothing says which line asked for it.
- Rejected: one limit. One on steps that keeps the memory small refuses a search of 3,000 values in 3,000.
- Cost: a project that is right and passes a limit is refused.

### Functions: a `let` at the top is evaluated, also when nothing uses it

- Reason: a person sees a mistake in the line where it was made, and not in the week in which something uses it.

### Environments: the things are written only to a target that the environment names

- Reason: a tool that knows no account cannot hold a list of the accounts that it must not touch. The one who uses it names the targets, and the tool refuses the rest before a call.

### Migrations: the state after the last migration is kept in `migrations/snapshot`

- Reason: `generate` then needs no service and no database, and the same commit gives the same migration on each computer.
- Rejected: the state of the service as what the written state is compared with. `generate` would call a service, and a change made outside the tool would come into a migration unseen.
- Rejected: a replay of every migration at each `generate`. The result is the same file, computed again each time.

### Migrations: `migrations/sum` holds one hash for each migration

- Reason: a changed migration is found without the records, and two branches of git that each add a migration cannot be merged without a conflict that a person sees.

### Migrations: a rename is asked, and never guessed

- Reason: a name that is gone and a name that is new are a rename or a deletion with a making, and the written state does not say which. A wrong guess deletes a thing of a service.

### Carrying out: the result of each operation is written as it comes

- Reason: a run that was cut is carried on from the first operation without a result, and no operation that ended is sent again.
