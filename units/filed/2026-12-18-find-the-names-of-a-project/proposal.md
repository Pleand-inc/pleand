# Proposal

## Why

`pleand check` reads the text of each file and nothing of what the names in it mean. A state file that names a value that no file gives, a module that the project does not hold or a type that no provider has passes the check today. The types, the evaluation and the migrations each need to know what a name means before they can start.

## What Changes

- The repository gets the crate `pleand-names`. It takes the trees of the files of a project and the providers, and gives what each name means or the faults of the names.
- `pleand check` checks the names when every file was read without a fault, and prints each fault of a name, in the form of the faults of the text.
- A file is the module that its path names, and a provider is a module that the tool holds. `cafe24` gives the types `Shop`, `Category` and `Product`; their fields come with the unit of the types.
- A name is found among the built-in names, the names at the top of the file, the names that a `use` brings in, and the parameters, the `let` lines and the names of a pattern around it. A path names a name of a module without a `use`.
- A name is not given again where it is in reach: the language has no shadowing.
- An upper-case name alone is the variant of the one enum in reach that has it, and is written with its enum when two have it.
- The check refuses files that use each other in a circle, and names at the top of a file that use each other in a circle. A function that names itself is left to the unit of the recursion.
- `docs/language.md` is brought to say what the specs of this unit settle beyond it: the built-in names, among them the type `OnDrift`, the ban on a name given again, the forms of a path, what a `use` does not bring in, and the names that differ inside one declaration.
- The line that the command prints without a fault says that the text and the names were checked, and that the types, the recursion and the references were not.
- Not in this change: the fields of a record and of a thing, the functions over a list after a point, the count of the types between angle brackets, the target of a `manage` block against the environments, a type that holds itself, the recursion of a function, and the evaluation.

## Capabilities

### New Capabilities

- `names-of-a-project`: what each name in the files of a project means, and the faults of names.

### Modified Capabilities

- `check-command`: the command checks the names after the text, prints each fault of a name, and its line of result names what was checked.

## Impact

- New crate `crates/pleand-names`, and `crates/pleand` depends on it.
- `docs/language.md` and `README.md`.
- No command calls a service, and no file of a project is written.
