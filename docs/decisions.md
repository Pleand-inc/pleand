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

### Migrations: the snapshot is a text in the form of the state

- Reason: a person reads a change of the snapshot in git as the change of the state. The lines stand in the order of the addresses, so entries that change places in `main.pleand` change no line.
- Rejected: JSON. Each value would get a second form, and a migration is read in this one anyway.

### Migrations: `migrations/sum` holds a hash for each migration and for the snapshot

- Reason: a changed migration is found without the records, and two branches of git that each add a migration cannot be merged without a conflict that a person sees. The next migration is the difference from the snapshot, so a changed snapshot would give a wrong one without a word.
- Cost: a person who changes a file and `sum` with it is not found.

### Migrations: the operations are renames, makings, changes and deletions, in this order

- Reason: each reference then names a thing that is there after every operation, and no thing refers to itself through others. A test carries the operations out between each two of 121 small states.
- Rejected: the changes in the order of the entries. Two categories that change places are then each the parent of the other for a moment.
- Cost: a thing is made before another one is deleted, and a service may refuse two things with one code.

### Migrations: `generate` asks nothing, and says each answer that it lacks

- Reason: one command line gives one result in a terminal, in a script and on a runner, and it can be kept.
- Rejected: a question in a terminal, and options elsewhere. Two ways to answer are two things to build, and a person who is asked learns no line for the next run.
- Cost: a person who renames a thing runs the command twice.

### Migrations: a person says what is a rename, and the tool never guesses

- Reason: a name that is gone and a name that is new are a rename or a deletion with a making, and the written state does not say which. A wrong guess deletes a thing of a service.
- Rejected: an answer for each two things that are similar. What is similar enough is a guess, and 100 products that were replaced would give 10,000 pairs.
- Cost: 100 equal things that get another name need 100 options, which the command prints.

### Migrations: an address keeps its type, and a block its provider

- Reason: a thing of another type is a deletion and a making. What referred to the address may refer to it still, and then no order keeps each reference on a thing that is there. Things of the provider before could not be deleted, because no environment names their target any more.

### Migrations: the later of two branches runs `generate` again

- Reason: with the snapshot of the other branch, the difference is what the later branch changes after it.
- Rejected: a command that puts a migration behind another one. The values before its changes would be wrong where both branches changed one field.
- Cost: the answers on renames and deletions are given again.

### Folding: what several migrations leave is the difference of two states

- Reason: one rule gives the operations of one migration and of many, and a thing gets one operation at most, because it is compared once. A thing is followed from migration to migration, and not found by its address: one that was deleted and one that was made later at the same address have two numbers at the service, and orders hang on the number.
- Rejected: a list of operations in which two at a time become one, as Django does. Each pair of kinds needs a rule, and each rule needs to know what may stand between the two.

### Folding: the migrations are divided into steps where one step would leave another state

- Reason: at an address that gets another thing, one operation cannot say both the deletion and the making. A field that was written and is then no longer managed keeps the written value at the service, and the difference of the two states does not hold that value.
- Rejected: an operation that writes a value and stops managing it. It would be a form that no migration has, for a case that is rare.
- Cost: a thing that changes on both sides of such a place gets two operations, and a folder in which every migration divides takes time with the square of their count.

### Folding: what is free of each other stands in the order in which the migrations name it

- Reason: the plan of one migration then has the operations of its file, in the order in which they were reviewed.
- Rejected: the order of the addresses. A plan of one migration would differ from its file.

### Folding: `plan --after` needs no environment

- Reason: the records of an environment need a secret, and a pull request from a fork has none.
- Cost: an option beside `--env`, and a person says which migration is the last one of the environment.

### Carrying out: the result of each operation is written as it comes

- Reason: a run that was cut is carried on from the first operation without a result, and no operation that ended is sent again.
