use std::fmt;

use pleand_syntax::{Placed, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub file: String,
    pub problem: Problem,
    pub span: Span,
    pub reached_from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    IntBeyond64Bits(String),
    DecimalBeyond38Digits(String),
    DivisionByZero(String),
    PlacesBelowZero(i64),
    ListsOfTwoLengths(usize, usize),
    NoNameOfAnEntry(String),
    NameGivenTwice { name: String, block: String },
    MoreSteps(usize),
    MoreValues(usize),
    MistakeOfPleand(&'static str),
}

fn in_groups(number: usize) -> String {
    let digits = number.to_string();
    let mut written = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            written.push(',');
        }
        written.push(digit);
    }
    written
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IntBeyond64Bits(operation) => write!(
                formatter,
                "the result of `{operation}` leaves the 64 bits of an `Int`"
            ),
            Self::DecimalBeyond38Digits(operation) => write!(
                formatter,
                "the result of `{operation}` has more than 38 digits, the most that a `Decimal` holds"
            ),
            Self::DivisionByZero(operation) => {
                write!(formatter, "`{operation}` divides by zero")
            }
            Self::PlacesBelowZero(places) => write!(
                formatter,
                "`round` takes 0 places or more, and {places} is given"
            ),
            Self::ListsOfTwoLengths(one, other) => write!(
                formatter,
                "`zip` takes two lists of one length, and these hold {} and {}",
                in_groups(*one),
                in_groups(*other)
            ),
            Self::NoNameOfAnEntry(name) => write!(
                formatter,
                "an entry cannot have the name {name}: it starts with a lower-case letter or `_`, goes on with letters of ASCII, digits and `_`, and is no word of the language"
            ),
            Self::NameGivenTwice { name, block } => {
                write!(formatter, "`{block}` has two things of the name `{name}`")
            }
            Self::MoreSteps(limit) => write!(
                formatter,
                "the evaluation of the project takes more than {} steps",
                in_groups(*limit)
            ),
            Self::MoreValues(limit) => write!(
                formatter,
                "the evaluation of the project holds more than {} values",
                in_groups(*limit)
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
        write!(formatter, "{}", self.problem)?;
        self.reached_from
            .iter()
            .try_for_each(|item| write!(formatter, ", in the value of {item}"))
    }
}

impl Placed for Fault {
    fn span(&self) -> Option<Span> {
        Some(self.span)
    }
}
