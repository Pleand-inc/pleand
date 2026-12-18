# Design

## Context

Read on 2026-12-18, with `develop` at 3ee67ca:

- `pleand-syntax` reads the text of one file into a tree in which each node holds the offsets of its start and its end. It checks the case of a name where a name is declared, and not in a path.
- `pleand check` reads each file of a project, gives one fault a file, and says in its line of result that types and references were not checked.
- `docs/language.md` says which names are in reach of a function, that each file is a module, that a provider is a module that the tool holds, that a variant is written with its enum when two enums in reach have it, and that files and names at the top form no circle.
- Domains of Home that were read: `language-implementation` and `configuration-languages`. Neither holds a fact on the reach of a name or on a name that is given again.

The unit decides at the level of code and of architecture. It has no screen, and its output on a terminal is text that the level of content does not cover.

## Goals / Non-Goals

**Goals:**

- Each name in a file of a project means one thing, or the check gives a fault at it.
- The files of `examples/shop` pass the check of names, by a test.

**Non-Goals:**

- What a type holds: the fields of a record and of a thing, the functions over a list, the count of the types between angle brackets, a type that holds itself.
- The target of a `manage` block against the entries of the environments.
- Whether the recursion of a function ends.
- A hint that names a near name for one that is not found.

## Decisions

### A crate of its own finds the names, between the reader and the program

- `pleand-names` takes the modules of a project, each as its path and its tree, and the providers, and gives the names of the project or the list of faults. It depends on `pleand-syntax` and on nothing else, and `pleand` depends on both.
- Reason: the rules of names change apart from the grammar and from the finding of files, and the unit of the types reads the result without the program.
- Rejected: a module of `pleand-syntax`. The reader would then know of projects and providers.

### The result is, for each file, what the name at each place means

- The names of a project hold for each file a table from the offset of a name to its meaning: a built-in name, an item of a module, a type of a provider, a variant of an enum, a parameter, a `let` line or a name of a pattern.
- Reason: the tree owns no reference to another tree, and the unit of the types asks what a name means by its place. The tests of this unit read the same table.

### A provider is given to the crate as its name and the names of its types

- The program holds that table for `cafe24`, and the crate holds the name of no provider.
- Reason: the unit of the first provider moves the table to the provider without a change of this crate.

### A name is not given again where it is in reach

- A parameter, a `let` line and a name of a pattern take no name of the top of the file, no built-in name and no name of a block or of a function around them.
- Reason: one name means one thing wherever a person reads it, and a ban that is lifted later breaks no file, while a ban that comes later would.
- Rejected: a later name hides the earlier one, as in Rust. A person who reads a value then has to find which `let` of that name is the nearest.
- Cost: a pattern cannot take the name of an item of the file, and a built-in name that is added later breaks a file that gives that name. S-8 promises nothing between versions.

### The check gives each fault of names, and not the first

- Reason: the tree of a file is whole when the names are checked, and one name that is not found says nothing false of another. The reader stops at its first fault because the text after it cannot be trusted.

### The names are checked when every file was read without a fault

- Reason: a file without a tree gives no names, and each `use` of it would be reported as a name that is not found.
- Cost: a person sees the faults of names after the last fault of the text is gone.

### The case of its names splits a path

- The names that start with a lower-case letter name the module, up to the last of them when no upper-case name follows, which is then a value.
- Reason: the name of a module and of a value is lower-case and the name of a type and of a variant upper-case, so a path is read in one way without looking a name up.

### A variant alone is found by its name among the enums in reach

- Reason: `docs/language.md` says so, and the type that an expression is expected to have is known only to the unit of the types.
- Cost: `None` is written `Option::None` in a file that brings in an enum with a variant `None`.

### A `use` brings in no module and no variant

- Reason: `docs/language.md` gives two forms of `use`, each with a name at the top of a module. A module is named by its whole path, and a variant by its enum.

### A group of files or of names that use each other gets one fault

- The fault stands in the first file, or at the first item, of the group, and names each member.
- Reason: a circle has no one place that is at fault, and a fault for each member would say one thing several times.
- A circle of names that passes through another file is a circle of files, so the circle of names is looked for in one file.

### A function that names itself is left to the unit of the recursion

- The line of result says that the recursion was not checked.
- Reason: whether such a use is the accepted form depends on the patterns around it, which B-4 gives to a check of its own.

### The type of `on_drift` is named `OnDrift`

- Reason: `Fail`, `Revert` and `Ignore` are variants, and a variant belongs to an enum that a person can name when another enum in reach has one of those names.

### The tree of a file gives the line of a place

- `pleand-syntax` keeps the starts of the lines of a file in its tree, and gives the line of an offset.
- Reason: the fault of a name that is given again names the line of the earlier one, and the crate of the names gets trees and no text.

### The walk follows a row of operators, calls and fields in a loop

- Reason: the reader counts such a row as one level, so a row is as long as its file, and a walk that descends for each part would use the stack for each.
- Cost: the tree of such a row is still dropped part by part. With 200,000 operators in one row, `pleand check` of a build without optimization ended with an overflow of the stack of its main thread, by a run of 2026-12-18. The limit that takes this away is a change of the spec `text-of-a-file`, and is no part of this unit.

### The names are checked on a thread of their own

- The program checks the names on a thread with a stack of 16 MB, as it reads each file. When that thread cannot be started, the program says that the names could not be checked, prints no line of result and ends with 1.
- Reason: the walk descends as deep as the reader did.
- Cost: no test starts the program where a thread cannot be started, and the test of a file that is nested 256 levels deep also passes on the main thread of a test run, which has 8 MB.

### Two orders of paths that differ only for a path with a fault

- The faults of the text come in the order in which the command reads the files, which compares paths part by part, and the faults of names in the order of the paths as texts.
- Reason: the two orders differ only where a part of a path holds `-` or `.`, and such a part is a fault of its file.
- Cost: with such a file in a project, the files of its faults of names are not in the order of the faults of the text.

### No model and no proof for this unit

- Reason: finding a name has no state between calls and no order of steps that a model of Quint describes. Whether cargo-anneal reads the code that walks a tree was not tried.

## Answers to the questions of the levels

- Responsibility: `pleand-names` takes trees and gives meanings or faults, and reads no file. The program finds the files, gives each its module, and prints.
- Mixed reasons to change: the reach of a name changes in `pleand-names`, the grammar in `pleand-syntax`, and the output in `pleand`.
- External values: the paths of the files, which the crate checks as the names of modules, and the trees, which the reader made.
- The combined path: the scenarios of `check-command` run the program on folders of files, and one of them on `examples/shop`.
- Owner of a rule: the spec `names-of-a-project` owns the rules of names from its merge on, and `docs/language.md` follows it.
- Dependencies: `pleand` depends on `pleand-names` and on `pleand-syntax`, `pleand-names` on `pleand-syntax`, and never the other way.
- Compatibility: nothing reads the result but this repository, and no version is promised (S-8).
- Partial failure: a fault of one name does not keep the other names from being checked, and a fault of the text of one file keeps the names of every file from being checked.

## Scenario review

One run searched 16 requirements with 45 scenarios. It returned 64 clauses, 14 clauses that no scenario shows or that the scenarios show in part, and 8 behaviors.

Ended: 2026-12-18T04:13:12Z

Cut:

- Split: the requirement "A provider is a module that the tool holds" stated two behaviors, the types that a provider gives and the ban on a file that bears its name, and became that requirement and "No file at the top of a project bears the name of a provider", each with its scenarios.
- Nothing else was cut: each other requirement of the two delta specs states one behavior, and no scenario joins two requirements.

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| The 14 clauses: a fault of a file without a place, twice; that a provider gives no other name; a name that a module brings in or gives below its top; a name that a `use` brings in, a function and a later item against a parameter; an enum that a `use` brings in; two groups, the first place and the order of the members, for files and for names; the kinds of fault that keep the names from being checked; and a fault without a place before the others | None was needed: the requirement held the clause | A scenario for each, or the missing things named in the scenario that showed the rest |
| A name after `..` in a `manage` block or in a record is not looked up | The proposal: a state file that names a value that no file gives passes the check today | The requirement on names in reach says that what follows `..` is an expression, and "A name after two points" rejects it |
| `Hat::S` gives no fault when no enum `Hat` is in reach | The proposal: a name is found among the built-in names, the names at the top of the file and the names that a `use` brings in | The requirement on variants gives a fault at the name of the enum, and "A variant with a name that is no enum in reach" rejects it |
| The name after a point gives a fault as a name that is not in reach | The proposal: not in this change, the fields of a record and of a thing | The requirement on names in reach says which names it does not look up, and "A name that this spec does not look up" rejects it |

Asked:

- Five behaviors that nothing written allowed or forbade were not asked one by one. The session settled each with a sentence of a requirement and a scenario, and puts them to the team member together, with the approval of the proposal: the tool holds one provider; no name is built in beyond the list; a name that a `use` with a fault names gives no second fault where it is used; the fault of a name that is given again stands at the parameter, the `let` line or the name of the pattern, and never at the top of the file; and a path names no name that the file of its module brings in.

Dropped:

- none

Not searched: every scenario and sentence that the rows above and the list under Asked added, and what the building added after the search: the order in which the enums of a variant are named, the fault of a path in the wrong place, a file that is no module, and the scenario of a variant in a `use`, which the reader refuses.
