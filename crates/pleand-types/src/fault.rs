use std::fmt;

use pleand_syntax::{Placed, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub file: String,
    pub problem: Problem,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    CountOfTypes {
        name: String,
        takes: usize,
        given: usize,
    },
    NoValue(String),
    Misfit {
        taken: String,
        given: String,
    },
    PatternMisfit {
        value: String,
        pattern: String,
    },
    NotKnown(String),
    NotKnownBefore {
        value: String,
        field: String,
    },
    OperatorDoesNotTake {
        operator: String,
        given: String,
    },
    NotCompared {
        given: String,
        holds: String,
    },
    NotInAText(String),
    LeftOut {
        record: String,
        fields: Vec<String>,
    },
    NoSuchField {
        ty: String,
        field: String,
    },
    NoFields(String),
    Assigned(String),
    CountOfArguments {
        takes: usize,
        given: usize,
    },
    CountOfParameters {
        takes: usize,
        given: usize,
    },
    NotAFunction(String),
    NoFunctionOverAList(String),
    NotAList(String),
    CountOfPatterns {
        variant: String,
        holds: usize,
        given: usize,
    },
    NotAThing(String),
    NotAListOfThings(String),
    NotATarget(String),
    TooDeep,
    HoldsItself,
    Missing(String),
    NotReached,
    TooManyCases,
}

fn counted(count: usize, noun: &str) -> String {
    match count {
        0 => format!("no {noun}"),
        1 => format!("1 {noun}"),
        _ => format!("{count} {noun}s"),
    }
}

fn are_given(count: usize) -> String {
    match count {
        0 => "none is given".to_owned(),
        1 => "1 is given".to_owned(),
        _ => format!("{count} are given"),
    }
}

fn listed(names: &[String]) -> String {
    let mut quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    let last = quoted.pop().unwrap_or_default();
    if quoted.is_empty() {
        return last;
    }
    format!("{} and {last}", quoted.join(", "))
}

impl Problem {
    fn of_a_count(&self) -> Option<String> {
        match self {
            Self::CountOfTypes { name, takes, given } => Some(format!(
                "`{name}` takes {} between angle brackets, and {}",
                counted(*takes, "type"),
                are_given(*given)
            )),
            Self::CountOfArguments { takes, given } => Some(format!(
                "the function takes {}, and {}",
                counted(*takes, "parameter"),
                are_given(*given)
            )),
            Self::CountOfParameters { takes, given } => Some(format!(
                "this place takes a function of {}, and this one has {}",
                counted(*takes, "parameter"),
                counted(*given, "parameter")
            )),
            Self::CountOfPatterns {
                variant,
                holds,
                given,
            } => Some(format!(
                "`{variant}` holds {}, and the pattern has {}",
                counted(*holds, "value"),
                counted(*given, "pattern")
            )),
            Self::NoValue(_)
            | Self::Misfit { .. }
            | Self::PatternMisfit { .. }
            | Self::NotKnown(_)
            | Self::NotKnownBefore { .. }
            | Self::OperatorDoesNotTake { .. }
            | Self::NotCompared { .. }
            | Self::NotInAText(_)
            | Self::LeftOut { .. }
            | Self::NoSuchField { .. }
            | Self::NoFields(_)
            | Self::Assigned(_)
            | Self::NotAFunction(_)
            | Self::NoFunctionOverAList(_)
            | Self::NotAList(_)
            | Self::NotAThing(_)
            | Self::NotAListOfThings(_)
            | Self::NotATarget(_)
            | Self::TooDeep
            | Self::HoldsItself
            | Self::Missing(_)
            | Self::NotReached
            | Self::TooManyCases => None,
        }
    }

    fn of_another_kind(&self) -> String {
        match self {
            Self::CountOfTypes { .. }
            | Self::CountOfArguments { .. }
            | Self::CountOfParameters { .. }
            | Self::CountOfPatterns { .. } => String::new(),
            Self::NoValue(name) => format!(
                "no value of `{name}` can be written, because each needs another value of it"
            ),
            Self::Misfit { taken, given } => {
                format!("this place takes `{taken}`, and the value is `{given}`")
            }
            Self::PatternMisfit { value, pattern } => {
                format!("the value is `{value}`, and the pattern is one for `{pattern}`")
            }
            Self::NotKnown(value) => format!(
                "the type of `{value}` is not known, and is to be written, as in `let a: List<Int> = []`"
            ),
            Self::NotKnownBefore { value, field } => format!(
                "the type of {value} is not known before `.{field}`, and is to be written, as in `let a: fn(Text) -> Int = |b| 1`"
            ),
            Self::OperatorDoesNotTake { operator, given } => {
                format!("`{operator}` does not take `{given}`")
            }
            Self::NotCompared { given, holds } => {
                format!("`{given}` cannot be compared, because it holds {holds}")
            }
            Self::NotInAText(given) => format!("a text does not take `{given}`"),
            Self::LeftOut { record, fields } => {
                format!("`{record}` is written without {}", listed(fields))
            }
            Self::NoSuchField { ty, field } => format!("`{ty}` has no field `{field}`"),
            Self::NoFields(name) => format!("`{name}` has no fields"),
            Self::Assigned(field) => {
                format!("the service assigns `{field}`, and no file writes it")
            }
            Self::NotAFunction(given) => format!("`{given}` is no function"),
            Self::NoFunctionOverAList(name) => format!("a list has no function `{name}`"),
            Self::NotAList(given) => format!(
                "a function after a point is one over a list, and the value before it is `{given}`"
            ),
            Self::NotAThing(given) => format!(
                "an entry of a `manage` block takes a thing of a provider, and the value is `{given}`"
            ),
            Self::NotAListOfThings(given) => format!(
                "`..` in a `manage` block takes a list of pairs of a `Text` and a thing of a provider, and the value is `{given}`"
            ),
            Self::NotATarget(given) => format!(
                "this entry of an `environment` block takes a target of a provider, and the value is `{given}`"
            ),
            Self::TooDeep => {
                "the type of this value is nested too deep: 256 levels at most".to_owned()
            }
            Self::HoldsItself => "the type of this value would hold itself".to_owned(),
            Self::Missing(value) => format!("no case of this `match` takes `{value}`"),
            Self::NotReached => {
                "no value reaches this case: the cases before it take each".to_owned()
            }
            Self::TooManyCases => {
                "this `match` has too many cases to check together, and is to be split".to_owned()
            }
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = self.of_a_count().unwrap_or_else(|| self.of_another_kind());
        formatter.write_str(&message)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.problem)
    }
}

impl Placed for Fault {
    fn span(&self) -> Option<Span> {
        Some(self.span)
    }
}
