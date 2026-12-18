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
    NoPart(String),
    PartsOfDifferentParameters(String),
    NameNotCalled(String),
    InAParameterOfAFunction(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPart(function) => write!(
                formatter,
                "`{function}` calls itself, and this call gives no parameter a part of what it holds, such as the rest of a list"
            ),
            Self::PartsOfDifferentParameters(function) => write!(
                formatter,
                "the calls of `{function}` to itself take parts of different parameters, and one parameter is to get a part in each"
            ),
            Self::NameNotCalled(function) => {
                write!(formatter, "`{function}` uses its own name without calling it")
            }
            Self::InAParameterOfAFunction(ty) => write!(
                formatter,
                "a type does not hold itself in a parameter of a function, and `{ty}` does here"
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
        Some(self.span)
    }
}
