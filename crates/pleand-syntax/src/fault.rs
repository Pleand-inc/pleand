use std::fmt;
use std::num::ParseIntError;
use std::str::Utf8Error;

use crate::token::{Keyword, Sign};
use crate::tree::Span;

pub(crate) const DEEPEST_LEVEL: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    NotUtf8(Utf8Error),
    Text { problem: Problem, span: Span },
}

impl Fault {
    pub(crate) fn at(problem: Problem, span: Span) -> Self {
        Self::Text { problem, span }
    }

    #[must_use]
    pub fn span(&self) -> Option<Span> {
        match self {
            Self::NotUtf8(_) => None,
            Self::Text { span, .. } => Some(*span),
        }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUtf8(cause) => write!(formatter, "the file is not UTF-8: {cause}"),
            Self::Text { problem, .. } => write!(formatter, "{problem}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    NoWord(char),
    OutsideAscii,
    IntTooLarge(ParseIntError),
    NoDigitsAfterPoint,
    DecimalTooLong,
    TextNotClosed,
    UnknownEscape,
    TextInExpressionOfText,
    LoneClosingBrace,
    NotAnItem,
    LowerCase,
    UpperCase,
    Keyword(Keyword),
    UseOfAModule,
    Expected(Expected),
    ShortTupleOfTypes,
    ShortTupleOfPatterns,
    ExpressionInPattern,
    ExpressionInAPlainText,
    AfterTheLastEntry,
    TwoComparisons,
    TooDeep,
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWord(character) => write!(formatter, "`{character}` starts no word"),
            Self::OutsideAscii => {
                formatter.write_str("a name holds letters of ASCII, digits and `_` only")
            }
            Self::IntTooLarge(cause) => write!(
                formatter,
                "an `Int` holds 64 bits with a sign, and this number does not fit: {cause}"
            ),
            Self::NoDigitsAfterPoint => formatter.write_str("digits were expected after the point"),
            Self::DecimalTooLong => {
                formatter.write_str("a `Decimal` holds 38 digits at most, and this number has more")
            }
            Self::TextNotClosed => formatter.write_str("the text is not closed on its line"),
            Self::UnknownEscape => formatter
                .write_str("an escape is one of `\\{`, `\\}`, `\\\"`, `\\\\` and `\\n`"),
            Self::TextInExpressionOfText => {
                formatter.write_str("an expression inside a text holds no text")
            }
            Self::LoneClosingBrace => formatter
                .write_str("this `}` closes no expression, and `\\}` writes the character"),
            Self::NotAnItem => formatter.write_str(
                "an item starts with `use`, `let`, `fn`, `struct`, `enum`, `manage` or `environment`",
            ),
            Self::LowerCase => {
                formatter.write_str("such a name starts with a lower-case letter or `_`")
            }
            Self::UpperCase => formatter.write_str("such a name starts with an upper-case letter"),
            Self::Keyword(keyword) => write!(formatter, "`{keyword}` is a keyword and no name"),
            Self::UseOfAModule => formatter.write_str("`use` names a module and a name of it"),
            Self::Expected(expected) => write!(formatter, "expected {expected}"),
            Self::ShortTupleOfTypes => formatter.write_str("a tuple holds two types or more"),
            Self::ShortTupleOfPatterns => formatter.write_str("a tuple holds two patterns or more"),
            Self::ExpressionInPattern => {
                formatter.write_str("a text in a pattern holds no expression")
            }
            Self::ExpressionInAPlainText => {
                formatter.write_str("a text of this file holds no expression")
            }
            Self::AfterTheLastEntry => {
                formatter.write_str("an entry that starts with `..` is the last entry")
            }
            Self::TwoComparisons => formatter.write_str(
                "two comparisons do not stand in a row, and parentheses group one of them",
            ),
            Self::TooDeep => write!(
                formatter,
                "the text is nested too deep: {DEEPEST_LEVEL} levels at most"
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    Name,
    NameOfATarget,
    NameAfterPoint,
    NameAfterDots,
    Type,
    ColonAndType,
    ResultType,
    Expression,
    Pattern,
    Block,
    BlockOrIf,
    Else,
    Variant,
    FirstLineOfASnapshot,
    FirstLineOfAMigration,
    SecondLineOfAMigration,
    Operation,
    Address,
    TypeWithItsProvider,
    PlainValue,
    Sign(Sign),
    CommaOr(Sign),
}

impl fmt::Display for Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name => formatter.write_str("a name"),
            Self::NameOfATarget => formatter.write_str("the name of a target"),
            Self::NameAfterPoint => formatter.write_str("a name after the point"),
            Self::NameAfterDots => formatter.write_str("a name after `..`"),
            Self::Type => formatter.write_str("a type"),
            Self::ColonAndType => formatter.write_str("`:` and a type"),
            Self::ResultType => formatter.write_str("`->` and the type of the result"),
            Self::Expression => formatter.write_str("an expression"),
            Self::Pattern => formatter.write_str("a pattern"),
            Self::Block => formatter.write_str("a block"),
            Self::BlockOrIf => formatter.write_str("a block or `if`"),
            Self::Else => formatter.write_str("`else`"),
            Self::Variant => formatter.write_str("a variant"),
            Self::FirstLineOfASnapshot => {
                formatter.write_str("`snapshot` and the name of the last migration")
            }
            Self::FirstLineOfAMigration => {
                formatter.write_str("`migration` and the name of this migration")
            }
            Self::SecondLineOfAMigration => formatter
                .write_str("`after` and the name of the migration before this one, or `nothing`"),
            Self::Operation => formatter.write_str("`rename`, `create`, `update` or `delete`"),
            Self::Address => formatter.write_str("an address, such as `shop.tops`"),
            Self::TypeWithItsProvider => {
                formatter.write_str("a type with its provider, such as `cafe24::Product`")
            }
            Self::PlainValue => formatter
                .write_str("a text, a number, `true`, `false`, `secret(\"NAME\")` or an address"),
            Self::Sign(sign) => write!(formatter, "`{sign}`"),
            Self::CommaOr(sign) => write!(formatter, "`,` or `{sign}`"),
        }
    }
}
