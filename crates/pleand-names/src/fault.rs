use std::fmt;

use pleand_syntax::{Placed, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub file: String,
    pub problem: Problem,
    pub span: Option<Span>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    PartOfAPath(String),
    ModuleOfAProvider(String),
    NoSuchModule(String),
    UseOfAModule {
        missing: String,
        module: String,
    },
    NoSuchName {
        module: String,
        name: String,
    },
    UseOfItsOwnModule(String),
    PathToItsOwnModule(String),
    PathOfAnotherForm,
    NotInReach(String),
    NoSuchType(String),
    TypeInPlaceOfAValue(String),
    NoVariantInAPattern(String),
    GivenAgain {
        name: String,
        line: usize,
    },
    BuiltInGivenAgain(String),
    NoEnumHasTheVariant(String),
    TypeInPlaceOfAVariant(String),
    VariantOfSeveralEnums {
        variant: String,
        enums: Vec<String>,
    },
    NoSuchVariant {
        enumeration: String,
        variant: String,
    },
    NoSuchEnum(String),
    NotAnEnum(String),
    FilesInACircle(Vec<String>),
    NameUsesItself(String),
    NamesInACircle(Vec<String>),
}

fn listed(names: &[String]) -> String {
    let mut quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    let last = quoted.pop().unwrap_or_default();
    format!("{} and {last}", quoted.join(", "))
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PartOfAPath(part) => write!(
                formatter,
                "a part of the path of a module is a name that starts with a lower-case letter, and is no keyword: `{part}` is none"
            ),
            Self::ModuleOfAProvider(provider) => write!(
                formatter,
                "`{provider}` is the module of a provider, and no file or folder at the top of a project bears its name"
            ),
            Self::NoSuchModule(module) => {
                write!(formatter, "the project holds no module `{module}`")
            }
            Self::UseOfAModule { missing, module } => write!(
                formatter,
                "the project holds no module `{missing}`: `{module}` is a module, and a `use` brings in names of a module"
            ),
            Self::NoSuchName { module, name } => {
                write!(formatter, "`{module}` gives no name `{name}`")
            }
            Self::UseOfItsOwnModule(module) => write!(
                formatter,
                "a file brings in no name of its own module `{module}`"
            ),
            Self::PathToItsOwnModule(module) => write!(
                formatter,
                "a file names the names of its own module `{module}` without a path"
            ),
            Self::PathOfAnotherForm => formatter.write_str(
                "a path is modules and a value, modules and a type, modules, an enum and a variant, or an enum and a variant, where a module and a value start with a lower-case letter and a type, an enum and a variant with an upper-case one",
            ),
            Self::NotInReach(name) => write!(formatter, "no name `{name}` is in reach"),
            Self::NoSuchType(name) => write!(formatter, "no type `{name}` is in reach"),
            Self::TypeInPlaceOfAValue(name) => {
                write!(formatter, "`{name}` is a type, and a value was expected")
            }
            Self::NoVariantInAPattern(name) => {
                write!(formatter, "a pattern names a variant, and `{name}` is none")
            }
            Self::GivenAgain { name, line } => {
                write!(formatter, "the file gives `{name}` on line {line} already")
            }
            Self::BuiltInGivenAgain(name) => write!(formatter, "`{name}` is a built-in name"),
            Self::NoEnumHasTheVariant(name) => {
                write!(formatter, "no enum in reach has a variant `{name}`")
            }
            Self::TypeInPlaceOfAVariant(name) => write!(
                formatter,
                "no enum in reach has a variant `{name}`, and `{name}` is a type"
            ),
            Self::VariantOfSeveralEnums { variant, enums } => write!(
                formatter,
                "the enums {} have a variant `{variant}`, and the variant is written with its enum",
                listed(enums)
            ),
            Self::NoSuchVariant {
                enumeration,
                variant,
            } => write!(formatter, "`{enumeration}` has no variant `{variant}`"),
            Self::NoSuchEnum(name) => write!(formatter, "no enum `{name}` is in reach"),
            Self::NotAnEnum(name) => write!(formatter, "`{name}` is no enum"),
            Self::FilesInACircle(modules) => write!(
                formatter,
                "the modules {} use each other in a circle",
                listed(modules)
            ),
            Self::NameUsesItself(name) => write!(formatter, "`{name}` uses itself"),
            Self::NamesInACircle(names) => write!(
                formatter,
                "the names {} use each other in a circle",
                listed(names)
            ),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.problem)
    }
}

impl Placed for Fault {
    fn span(&self) -> Option<Span> {
        self.span
    }
}
