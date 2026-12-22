# Design

## Context

- The checks of a project, the comparison with the snapshot, the making of a migration and the folding take values and give values: `pleand_syntax::read`, `pleand_names::names_of`, `pleand_types::faults_of`, `pleand_recursion::faults_of`, `Program::of`, `pleand_state::project_of`, `History`, `Difference` and `Past`. None of them reads a folder.
- The crate `pleand` is a program without a library. It alone holds the order of these checks and what a fault of each does (`state.rs`), the types of the providers (`providers.rs`), the rule on which block stands in which file (`placement.rs`), the comparison (`comparison.rs`), what the answers of a person lead to (`generate.rs`), and what is asked of a plan (`plan.rs`). `state.rs` turns each fault into printed text as soon as it is found.
- For `wasm32-unknown-unknown` all crates build but `pleand-engine` and `pleand`. Both fail at `getrandom`, which the connection to the records brings.
- A trial crate with `wasm-bindgen`, `js-sys`, `serde` and `serde_json` took objects of JavaScript and gave objects back. It passed the levels of Clippy that the repository sets, and added no package to `Cargo.lock` but itself.
- A trial module over the crates of the repository had 1.3 MB. In Node, one call that checked a project with one changed price, made the migration of it and gave the plan took 7 and 12 ms at 100 products, 57 and 50 ms at 1,000, and 222 and 262 ms at 5,000, in two runs.
- That module answered each hard project of the spec `check-command` that the delta names, and 256 levels of parentheses, on the stack of the main thread of Node 26, and answered the call after each. The process held 442 MB at most. A project that ran into the limit of 1,000,000,000 steps took 21 seconds until its fault.
- A second trial module, with the calls that `generate` and `planAfter` make of the crates, answered the same projects of `check-command` for things, migration and plan, and the call after each. It wrote the migration of 100,000 changed prices in 1.8 seconds, planned 10,000 migrations in 0.1 seconds, and gave one fault for a migration with 200,000 `(` before a value. The process held 822 MB at the end.

The unit decides at the levels of code and of architecture. It has no screen.

## Goals / Non-Goals

**Goals:**

- One way from the texts of a project to an answer, for the commands and for each other caller.
- Data that a caller can rest on without reading the output of a command.
- A module that runs where there is no file system.

**Non-Goals:**

- The records, and with them `pleand plan --env` and what becomes of a plan. A caller names the last migration of an environment itself.
- Calls of a service.
- A release to a registry, and a promise about two versions.
- Declarations of the shapes in TypeScript. The declarations that `wasm-bindgen` writes give `any` for each argument and answer. The spec holds the shapes, and a second statement of them would need a check of its own that both say the same.
- To write a state file from values. A program that changes a price writes the text of `main.pleand` itself.

## Decisions

### A crate `pleand-project` holds the way from the texts to an answer, and the commands go through it

- It gets the order of the checks, the types of the providers, the rule on the blocks, the rule on which paths are files of a project, the comparison, the making of the next migration with its answers, and the plan after a migration. `pleand` keeps the command line, the walk through the folder, the reading and the writing of files, the printing, and the records.
- Its inputs are texts with paths, the answers of a person, and the name of a migration. Its results are the types that the crates below hold now: `Thing`, `Operation`, `NewFile`, `Questions`, `RefusedRename`. It changes no state and keeps none, and it writes nothing to the output or the error output of the process.
- A file or a folder that the command cannot read is a fault that the command makes itself, beside the faults of the library. Such an entry has no text, so it is not among the texts that the library gets, and two of them below one folder stay two faults.
- Reason: a rule that stands in two callers is changed in one of them and not in the other. With one owner the specs of the commands also hold for the library, and their tests go through it.
- Rejected: a library beside the program in the crate `pleand`. It would depend on `pleand-engine`, which does not build for the module.
- Rejected: to start the command from the other program. It needs a folder, a process and a program for each system, and gives lines in place of data.

### A fault is data until it is printed

- `pleand-project` gives each fault with its file, its message and its place in the text, whichever check it is of. The command prints it with `pleand_syntax::printed`, as now, and the module turns it into the line and the column. `pleand_syntax` gives the line and the column to both, so they are counted in one place.
- The library gives no name to the kind of a fault. A program shows the message and goes to the place.
- Reason: there are six types of faults in the crates below, and the output needs only these three things of each. A name for each kind would be a list to keep for a use that no one has asked for.
- Cost: a program that wants to act on one kind of fault cannot tell it apart.

### The state is given first, and the migrations are taken after it

- The library has a step from the texts of the files to the state, and one from the state and the texts of `migrations` to the comparison. The command reads the folder `migrations` between the two. A caller with all texts in memory goes both at once.
- A path that the command found and could not read comes into the first step with the reason of the system in place of its text. So it stands among the faults of the texts in the order of the paths, as now.
- Reason: the specs of the commands say that a fault of the state keeps the folder `migrations` from being checked, and a file there that cannot be read is not told before one.

### The library starts no thread

- The command calls the library on a thread with a stack of 16 MB, as it does now for the parts of it. The module runs on the stack of the program that calls it.
- The module is built with optimization and in no other way. In a build without it, the frames of the parser are larger, and 256 levels can pass a stack of 1 MB.

### Texts are given with the paths that they have in the folder of a project, those of `migrations` too

- Reason: the paths of a fault, of the files of a next migration and of what is handed in are then the same words. A caller puts the new files beside the others and has the next project.
- The library takes them as a map from the path to the text. The object that the module takes cannot hold one path twice, so the library needs no rule on two texts of one path.
- A folder can hold two files whose names are not UTF-8 and are shown as one path, such as `a\xfe.pleand` and `a\xff.pleand`. The command printed a fault for each before, and prints one now, because the two stand at one path of the map; a fault inside the one of the two texts that the map does not keep is not told. The project is refused as before, for the name. Accepted: a path of a text is a text, and a list in place of the map would bring back the rule on two texts of one path for every caller.
- Texts that the command would not read are not looked at, so a caller may hand in everything that it has.
- A path with an empty part, with `.` or with `..` is a fault, because no file of a folder has it. Left alone, `./main.pleand` would count as a file in a hidden folder and be passed over, and the next migration would delete each thing of the project.
- Rejected: one object for the state files and one for the migrations. The caller would take apart and join what the paths say already.

### `things` gives the things of a state that no migration holds

- `pleand check` refuses that state, and `pleand generate` does not. The things follow `generate`.
- Reason: a program that changes a price sees what the state is before it makes the migration. A caller learns whether a migration is missing from `generate`, which says that nothing differs.
- The plan refuses such a state, as `pleand plan` does.

### A-1 stays as it is

- A program that writes the text of the state for a person who chose the values on a screen is the pen of that person. The person still decides the state. The tool writes the migration, and the program puts it away as it got it.
- So the answer of `generate` holds the texts of the files, and no function takes a migration or an operation that a caller made.

### `records` stays required in each environment

- A caller that never reads records writes `postgres(secret("NAME"))` with a name of its own. Nothing here reads the variable.
- Reason: a rule on the text that holds for one caller and not for another would make two languages of one.

### The interface for JavaScript is `wasm-bindgen`, in a crate of its own

- `pleand-javascript` holds the shape of the data, the reading of the arguments and nothing else. It depends on `pleand-project`, and nothing depends on it.
- Reason: the lint of the repository forbids unsafe code, and an interface of C, which also ran in Node, needs it. The packages are in the lock file already.
- The data goes through the text of JSON on both sides, with `serde` on the side of Rust. `pleand-project` does not know the shape.
- Rejected: `serde-wasm-bindgen`, which makes the objects without a text between. It would be a new package. Which one is faster was not measured.
- `JSON.stringify` leaves out a key whose value is `undefined`. A text that is missing by a mistake of the caller would then be a file that is not there, and its things would be deleted. The crate therefore looks at each value of `files` before it writes the text of JSON.

### The shape follows the types of the crates, with the words of the migrations

- `create`, `update`, `delete` and `rename` are the words of a migration file, and `from` and `to` those of an answer. `before` and `after` are the fields of `Change`.
- A thing stands at its address, a field at its name and a file at its path, because a caller looks each of them up by it. Operations, faults and names of migrations are lists, because their order means something.
- `Operation` holds no type for a change. `OperationOfAPlan` does, and each operation of a plan gets it from there. The provider is in neither, so a caller takes it from the things.
- A plan has no steps in its answer, because `pleand plan` prints none.
- Reason: a word that a person reads in a migration is then the word that a program meets.

### A value is `{ kind, value }`, and the digits of an `Int` are a text

- A `Bool` has the kind `bool` and `true` or `false` of JavaScript as its value.
- The unit `add-the-sale-state-and-the-provider-of-naver-commerce`, which lets a field of a provider hold a `Bool`, is built before this one. The scenario "A field that holds `false`" rests on it: it writes the fields `display` and `selling` that `cafe24::Product` gets there.
- Each case of `FieldOfAThing` gets one kind. The lint refuses a `match` that passes over a case, so a new kind of value does not compile until it has its kind here. When `FieldOfAThing` holds more cases at the build of this unit than the five of the delta, the requirement on values gets the line of each before the code.
- Reason: a number of JavaScript holds whole numbers exactly up to 9,007,199,254,740,991, and an `Int` has 64 bits. A price that was rounded on the way would be shown and compared wrongly without a word.
- Rejected: a `BigInt`. `JSON.stringify` throws at one, so a server could not hand an answer on.
- Rejected: a number of JavaScript, with a fault for a larger one. The plan of a project that the command accepts would fail in the module.
- Cost: a caller that computes with a price turns the text into a number itself.

### What is wrong with the project is an answer, and what is wrong with the call is thrown

- Faults, missing answers, a refused rename and a migration that is not there are answers. A person can cause each of them and is to see it.
- An argument of another form, a key that is not known, a name of a migration that no value could have and an address of another form are thrown as an `Error`. The command ends with 2 for them.
- `files` that is no plain object is thrown too: a `Map`, a list and an instance of a class. The text of JSON of a `Map` is `{}`, so the module would see a project without a file and say that `project.pleand` is missing, and nothing of the `Map`.
- A key of `answers` whose value is `undefined` is a key that is left out, and `false` in `noOtherRename` or `agreesToDeletions` means what the key left out means. A page hands in `false` from a box that is not ticked, and that is no mistake of the call.
- The rule on names and addresses moves from the command line into `pleand-project`. Otherwise a name such as `../tees` would come into a path through a caller that does not know the rule.

### The answers of `generate` come in the order in which the command tells them

- A fault of the project comes first, then a rename that cannot be one, then that nothing differs, and then the answers that are missing. The first that holds is told alone.
- `generated` in `crates/pleand/src/generate.rs` and `Difference::operations` in `crates/pleand-migrations/src/difference.rs` have that order now. The spec `generate-command` says that the faults of the state come before those of the folder `migrations`, and nothing of a refused rename beside an answer that is missing.
- Reason: the command goes through the library, and it keeps what it prints.

### The module is written for a program that loads the bytes itself

- `wasm-bindgen` writes it for the target `web`: an ES module that takes the bytes of the `.wasm` once, by `initSync`.
- Reason: the same two files run in Node, in a browser and in a worker. Each of these has its own way to the bytes.
- Rejected: the target `nodejs`. Its module is of CommonJS and reads the file that lies beside it, so it runs in Node alone, and a tool that joins the files of a program has to be told of that file.
- Rejected: the targets `bundler` and `module`. Both ran in Node 26 without the call of `initSync`, and both need a runtime or a tool that imports a `.wasm` file.
- Cost: one more call before the first one.

### One script builds the module and puts `wasm-bindgen-cli` into `target/`

- `scripts/build-javascript.ts` takes away the module of an earlier build, builds the crate, reads the version of `wasm-bindgen` from `Cargo.lock`, installs `wasm-bindgen-cli` of that version with `cargo install --locked --root` into a folder of `target/` when that folder does not hold it in that version, and runs the one of that folder. It looks at no `wasm-bindgen-cli` of another folder, and changes none.
- Reason: the program and the package have to be of one version, and the lock file is the one place that names it.
- Rejected: `wasm-bindgen-cli-support`, the library below that program, in a crate of the workspace. It took 38 seconds to build and needs no second install, but its description calls it an internal dependency, and it brings 24 packages into the lock file of the tool.
- Rejected: the program as a file that its makers have built. The script would hold an address and a hash for each system.
- Cost: the first build took 3 minutes longer on 4 cores, and so does each run of the workflow.
- The target of Rust is not installed by the script. `README.md` and the workflow name it.

### How another repository gets the module is left to it

- Reason: S-8 keeps a release to a registry out. The folder that the script writes is what a caller copies or builds from a checkout.

### What the scope says after the unit

- `docs/scope.md` gets a section "Callers" before "Publishing" with one sentence: "S-9 A program that holds the texts of a project calls the tool without a folder: from Rust through the crate `pleand-project`, and from JavaScript through a module of WebAssembly. It gets the faults, the things, the files of the next migration and the plan after a migration. It gets no records and no call of a service." The line with the day of the state is brought up to date.
- No other sentence changes. S-8 holds for the module and the crate as for the tool: neither is released to a registry, and the shapes of the data may change with each version. S-6 speaks of a provider as a WebAssembly module and not of the tool as one, and stays.
- `docs/principles.md` stays. `docs/decisions.md` gets an entry for S-9, for the digits of an `Int` and for `wasm-bindgen`. `docs/language.md` names both specs in its section on the commands. `README.md` gets a section on the module with its build, and a program of a few lines that prints a plan.

### How it is tried

- The tests of the three commands stay as they are, and each passes after the move.
- The scenarios of `project-in-memory` are tests of `pleand-project` in Rust. The ones that compare with a command stand among the tests of `pleand`, which can start it.
- The scenarios of `module-for-javascript` are tests in TypeScript that run in Node against the built module.
- The scenarios of "One script builds the module, and the checks call it from Node" start the two scripts. Their tests are a file of their own that `javascript:check` does not run, because a test that starts `javascript:check` from within it would start itself. `pnpm run check` and the workflow `check` run that file after `javascript:check`, as `javascript:scripts:check`: a test that no check runs is not kept.
- "A context without what Node gives" stands for a browser. The test makes a context with `vm.createContext({ TextDecoder, TextEncoder })`, loads `pleand.js` and the calling program into it as `vm.SourceTextModule`, and refuses each other import in `link`. Node runs it with `--experimental-vm-modules`, and calls that part of `node:vm` experimental. The files are made inside the context, because an object from outside has another `Object` as its prototype. The second trial module answered in such a context. No browser was run, and none is run by the checks.
- The script and these tests are held to the settings of `code-checks` for TypeScript. The repository gets Oxlint, Oxfmt, `tsrs` and the types of Node in the versions of `code-checks`.

## Risks / Trade-offs

- [The shapes change with a version] → S-8 promises nothing. The spec holds the shapes, so a change of one is seen in a delta.
- [Each call checks the whole project again] → A program that asks for the things, the next migration and the plan checks the texts three times. The module keeps nothing between calls, so no answer rests on texts of before.
- [A call blocks the thread of JavaScript until it answers] → A project at the limit of the steps took 21 seconds. A program that takes texts of others calls the module in a worker, which it can end. `README.md` says so.
- [The memory of a module of WebAssembly does not shrink] → After a large project the module keeps what it took. A worker that is ended gives it back.
- [A program that calls the module deep in its own calls] → The module has only what is left of the stack. JavaScript then throws a `RangeError`, as it does for its own functions. 10,000 calls of an empty function before a text of 256 levels did no harm in Node 26.
- [A mistake of `pleand` that stops the module] → The call throws an error of WebAssembly without a message, and the module is loaded again. Clippy refuses the forms of Rust that stop a program by intent.
- [The system gives the command no thread] → Today the reading of each file tells that as a fault of the file. With one thread around the library the command says once that the project could not be checked. No spec names the case.
- [The checks of the repository take longer] → By the install of `wasm-bindgen-cli` and one more build. The job has 30 minutes.

## Scenario review

One run searched 23 requirements with 52 scenarios from a reading: each one of the two delta specs. It returned 102 clauses, 33 clauses that no scenario shows or that the scenarios show in part, and 8 behaviors.

Ended: 2026-12-22T08:35:02Z

Cut:

- none. The text of each requirement and the names of its scenarios were read for it, and not the lines of the scenarios. `module-for-javascript`, "One script builds the module, and the checks call it from Node", names two scripts, of which the second runs the first, and was not split.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| Which files of `migrations` are looked at | none | "The files of `migrations` that the command reads" |
| Two parts of a path are compared as the command compares them | none | "A capital letter, a sign and a letter outside ASCII" |
| The fault of a path has no place | none | "Each such path" |
| The fault of a path stands among those of the texts, and no later check is made | none | "Such a path beside faults of the texts and a fault of a name" |
| The faults are given for the things and for the next migration | none | "A fault of each check" and "Several faults, and one that a check before it hides" |
| The answer that there is no other rename | none | "One rename, and no other" |
| The library changes nothing of what it was given | none | "The migrations of the example project" |
| Each pair that may be a rename, in the library and in the module | none | "Twelve pairs that may be a rename" and "Two pairs that may be a rename" |
| Each pair that is refused, with its reason, in the library and in the module | none | "A rename that is refused" and "A rename that cannot be one" |
| There are no files when no migration is made | none | "Nothing differs", "All answers are missing" and "A rename that is refused" |
| A refusal names what was given | none | "Names and addresses of another form" |
| The order of the operations of a plan, and the type of each | none | "An environment that has the first migration" and "An operation of each kind" |
| There is no plan after a migration that the texts do not hold | none | "A name that no migration has" |
| The library reads no clock and no database, and writes no variable and no database | none | "Variables and a folder beside the program" |
| The module reads no file for its bytes | none | "A context without what Node gives", from a folder without `pleand_bg.wasm` |
| The order of the keys of `files` means nothing | none | "The same files in two orders" |
| A value in a thing, in a making and in a change | none | "The values of a thing, of a making and of a change" |
| `operationsOneByOne` counts before folding | none | "No migration before, none after and one that is not there" |
| `before` is `null` for a field that was not managed | none | "A rename, a field that is no longer managed and a deletion" |
| The message of each `Error` says what is wrong | none | "Files of another form", "Answers of another form" and "A migration of another form" |
| An argument is looked at before the project | none | "An argument of another form beside a project with a fault" |
| `generate` and `planAfter`, and a text of `migrations`, with a project that is deep, long or costly | none | "The projects that are hard for the command" and "Migrations that are long, and one that is deep" |
| The declarations of types | none | "A checkout without a folder `target`" |
| The build needs the target of Rust | none | "A Rust without the target" |
| `javascript:check` builds the module, runs the tests against it and fails with one of them | none | "A change that a test of this spec refuses" |
| The library prints a fault on the error output of the process | The proposal: `crates/pleand` keeps the printing. The requirement now says that the library writes nothing to the output and the error output | "A program that prints nothing itself" |
| The import or a call fails in a browser, because the module uses what Node alone has | The proposal: a program in a browser cannot ask today. The requirement now says that the module uses nothing that Node alone gives | "A context without what Node gives" |
| The script uses a `wasm-bindgen-cli` in `target/` of another version than `Cargo.lock` has | The proposal: "in the version that `Cargo.lock` has". The requirement now says it | "Another version of `wasm-bindgen-cli` in `target`" |
| The script installs `wasm-bindgen-cli` into the Cargo folder of the person | The proposal: "The script puts the second one into `target/`". The requirement now says it | "Another version of `wasm-bindgen-cli` in the Cargo folder of the person" |

Asked:

No behavior was asked of a team member. Each that nothing written allowed or forbade was decided as this design says, and none was left as not settled.

- Two texts are given with one path, and the library takes the last one: the library takes a map from the path to the text ("Texts are given with the paths that they have in the folder of a project, those of `migrations` too"). A caller cannot give a path twice, so no scenario was added.
- A rename that cannot be one is not told when an answer is missing: it is told first ("The answers of `generate` come in the order in which the command tells them"). Neither `generate-command` nor `migrations-of-a-project` gives that order, by a reading of both. The code does: `crates/pleand-migrations/src/difference.rs`, lines 219 to 227, and `crates/pleand/src/generate.rs`, lines 111 to 127. The command, run with a rename that cannot be one, without a name and with a pair that may be a rename, printed the refused rename alone, and with a fault beside them the fault alone. "A rename that is refused, beside missing answers and beside a fault" and "A rename that cannot be one, beside answers that are missing" show it.
- `generate` throws for `false` or `undefined` at a key of `answers`: both mean what the key left out means ("What is wrong with the project is an answer, and what is wrong with the call is thrown"). "Boxes that are not ticked, and a name that is not written" shows it.
- `files` is a `Map`, and the module sees an object without keys: `files` that is no plain object throws (the same decision). "Files of another form" shows it.

Dropped:

- `module-for-javascript`, "Another kind of value of the language gets a kind of its own here, and the others stay as they are": taken out of the requirement, because it says what a later change does and no scenario can show it. In its place stand the kind `bool` and the scenario "A field that holds `false`", which rests on the unit that lets a field hold a `Bool`.

Not searched: each scenario that the table and the list "Asked" name as what shows or rejects something, in the form that it has now; the scenario "A field that holds `false`"; and the sentences that the requirements got: on the map of the texts, on the order of the answers in both specs, on the output of the process, on what Node alone gives, on the plain object, on `Bool`, on `undefined` and `false`, on `wasm-bindgen-cli`, and on the tests that `javascript:check` does not run.
