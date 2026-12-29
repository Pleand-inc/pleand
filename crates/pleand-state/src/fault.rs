use std::fmt;

use pleand_syntax::{Placed, Span};

use crate::thing::Address;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub file: String,
    pub problem: Problem,
    pub span: Option<Span>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    NoEntry {
        address: Address,
        field: String,
        thing: String,
    },
    EqualEntries {
        later: Address,
        first: Address,
    },
    SecondProvider {
        address: Address,
        provider: String,
        first: String,
    },
    NoEnvironment,
    NameOfNoTarget(String),
    EnvironmentLacks {
        environment: String,
        names: Vec<String>,
    },
    TargetOfAnotherProvider {
        target: String,
        provider: String,
        things: String,
    },
    MistakeOfPleand(&'static str),
}

impl Fault {
    pub(crate) fn of_a_file(file: &str, problem: Problem) -> Self {
        Self {
            file: file.to_owned(),
            problem,
            span: None,
        }
    }

    pub(crate) fn place(&self) -> (&str, Option<usize>) {
        (&self.file, self.span.map(|span| span.start))
    }
}

fn listed(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    match quoted.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, others)) => format!("{} and {last}", others.join(", ")),
        None => String::new(),
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoEntry {
                address,
                field,
                thing,
            } => write!(
                formatter,
                "the field `{field}` of `{address}` holds `{thing}`, and no entry of `{}` is equal to it",
                address.target
            ),
            Self::EqualEntries { later, first } => write!(
                formatter,
                "`{later}` is equal to `{first}`, and a block holds a thing once"
            ),
            Self::SecondProvider {
                address,
                provider,
                first,
            } => write!(
                formatter,
                "`{address}` is a thing of `{provider}`, and the entries of `{}` before it are things of `{first}`",
                address.target
            ),
            Self::NoEnvironment => {
                formatter.write_str("the file holds one `environment` block or more")
            }
            Self::NameOfNoTarget(name) => write!(
                formatter,
                "no target has the name `{name}`, which means something else in an environment"
            ),
            Self::EnvironmentLacks { environment, names } => write!(
                formatter,
                "the environment `{environment}` does not name {}",
                listed(names)
            ),
            Self::TargetOfAnotherProvider {
                target,
                provider,
                things,
            } => write!(
                formatter,
                "`{target}` is a target of `{provider}`, and the things of `{target}` are of `{things}`"
            ),
            Self::MistakeOfPleand(cause) => write!(
                formatter,
                "this is a mistake of `pleand` and not of the file: {cause}"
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
