use std::fmt;

use crate::fault::Problem;
use crate::tree::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    Use,
    Let,
    Fn,
    Struct,
    Enum,
    Match,
    If,
    Else,
    Manage,
    Environment,
    True,
    False,
}

impl Keyword {
    const ALL: [Self; 12] = [
        Self::Use,
        Self::Let,
        Self::Fn,
        Self::Struct,
        Self::Enum,
        Self::Match,
        Self::If,
        Self::Else,
        Self::Manage,
        Self::Environment,
        Self::True,
        Self::False,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Use => "use",
            Self::Let => "let",
            Self::Fn => "fn",
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Match => "match",
            Self::If => "if",
            Self::Else => "else",
            Self::Manage => "manage",
            Self::Environment => "environment",
            Self::True => "true",
            Self::False => "false",
        }
    }

    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|keyword| keyword.word() == word)
    }
}

impl fmt::Display for Keyword {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.word())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    OpenBrace,
    CloseBrace,
    Less,
    Greater,
    LessOrEqual,
    GreaterOrEqual,
    Equals,
    DoubleEquals,
    NotEquals,
    Not,
    Plus,
    Minus,
    Star,
    And,
    Or,
    Pipe,
    Comma,
    Colon,
    DoubleColon,
    Semicolon,
    Point,
    TwoPoints,
    Arrow,
    FatArrow,
}

impl Sign {
    const ALL: [Self; 28] = [
        Self::OpenParen,
        Self::CloseParen,
        Self::OpenBracket,
        Self::CloseBracket,
        Self::OpenBrace,
        Self::CloseBrace,
        Self::Less,
        Self::Greater,
        Self::LessOrEqual,
        Self::GreaterOrEqual,
        Self::Equals,
        Self::DoubleEquals,
        Self::NotEquals,
        Self::Not,
        Self::Plus,
        Self::Minus,
        Self::Star,
        Self::And,
        Self::Or,
        Self::Pipe,
        Self::Comma,
        Self::Colon,
        Self::DoubleColon,
        Self::Semicolon,
        Self::Point,
        Self::TwoPoints,
        Self::Arrow,
        Self::FatArrow,
    ];

    fn text(self) -> &'static str {
        match self {
            Self::OpenParen => "(",
            Self::CloseParen => ")",
            Self::OpenBracket => "[",
            Self::CloseBracket => "]",
            Self::OpenBrace => "{",
            Self::CloseBrace => "}",
            Self::Less => "<",
            Self::Greater => ">",
            Self::LessOrEqual => "<=",
            Self::GreaterOrEqual => ">=",
            Self::Equals => "=",
            Self::DoubleEquals => "==",
            Self::NotEquals => "!=",
            Self::Not => "!",
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Star => "*",
            Self::And => "&&",
            Self::Or => "||",
            Self::Pipe => "|",
            Self::Comma => ",",
            Self::Colon => ":",
            Self::DoubleColon => "::",
            Self::Semicolon => ";",
            Self::Point => ".",
            Self::TwoPoints => "..",
            Self::Arrow => "->",
            Self::FatArrow => "=>",
        }
    }

    pub(crate) fn of(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|sign| sign.text() == text)
    }
}

impl fmt::Display for Sign {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.text())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kind {
    Name(String),
    Keyword(Keyword),
    Int(i64),
    Decimal(String),
    Sign(Sign),
    TextOpen,
    TextChars(String),
    InterpolationOpen,
    InterpolationClose,
    TextClose,
    End,
    Fault(Problem),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub(crate) kind: Kind,
    pub(crate) span: Span,
}
