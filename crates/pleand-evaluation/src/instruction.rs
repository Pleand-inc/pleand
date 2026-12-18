use crate::values::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arithmetic {
    Add,
    Subtract,
    Multiply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Comparison {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Over {
    Map,
    Filter,
    FlatMap,
    Fold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Instruction {
    Constant(Value),
    Local(usize),
    Captured(usize),
    Item(usize),
    Text(usize),
    List(usize),
    Tuple(usize),
    Record { plan: usize, takes: usize },
    Function { function: usize, captured: usize },
    Field(usize),
    Call(usize),
    Negate,
    Not,
    Arithmetic(Arithmetic),
    Comparison(Comparison),
    Begin(Over),
    Next { over: Over, skip: usize },
    Keep(Over),
    Back(usize),
    Zip,
    Contains,
    Length,
    And(usize),
    Or(usize),
    Unless(usize),
    Skip(usize),
    Fits { pattern: usize, skip: usize },
    DropBelow(usize),
    Return,
    Impossible(&'static str),
}

impl Instruction {
    pub(crate) fn takes(self) -> usize {
        match self {
            Self::Constant(_)
            | Self::Local(_)
            | Self::Captured(_)
            | Self::Item(_)
            | Self::Next { .. }
            | Self::Keep(_)
            | Self::Back(_)
            | Self::Skip(_)
            | Self::Fits { .. }
            | Self::Impossible(_) => 0,
            Self::Field(_)
            | Self::Negate
            | Self::Not
            | Self::Length
            | Self::And(_)
            | Self::Or(_)
            | Self::Unless(_)
            | Self::Return => 1,
            Self::Arithmetic(_)
            | Self::Comparison(_)
            | Self::Zip
            | Self::Contains
            | Self::Begin(Over::Map | Over::Filter | Over::FlatMap) => 2,
            Self::Begin(Over::Fold) => 3,
            Self::Text(count) | Self::List(count) | Self::Tuple(count) => count,
            Self::Record { takes, .. } => takes,
            Self::Function { captured, .. } => captured,
            Self::Call(arguments) => arguments + 1,
            Self::DropBelow(count) => count + 1,
        }
    }

    pub(crate) fn gives(self) -> usize {
        match self {
            Self::Next { .. }
            | Self::Keep(_)
            | Self::Back(_)
            | Self::Skip(_)
            | Self::Fits { .. }
            | Self::And(_)
            | Self::Or(_)
            | Self::Unless(_)
            | Self::Return => 0,
            Self::Constant(_)
            | Self::Local(_)
            | Self::Captured(_)
            | Self::Item(_)
            | Self::Impossible(_)
            | Self::Field(_)
            | Self::Negate
            | Self::Not
            | Self::Length
            | Self::Arithmetic(_)
            | Self::Comparison(_)
            | Self::Zip
            | Self::Contains
            | Self::Begin(_)
            | Self::Text(_)
            | Self::List(_)
            | Self::Tuple(_)
            | Self::Record { .. }
            | Self::Function { .. }
            | Self::Call(_)
            | Self::DropBelow(_) => 1,
        }
    }
}

impl Instruction {
    pub(crate) fn skipping(self, count: usize) -> Self {
        match self {
            Self::Next { over, skip: _ } => Self::Next { over, skip: count },
            Self::And(_) => Self::And(count),
            Self::Or(_) => Self::Or(count),
            Self::Unless(_) => Self::Unless(count),
            Self::Skip(_) => Self::Skip(count),
            Self::Fits { pattern, skip: _ } => Self::Fits {
                pattern,
                skip: count,
            },
            Self::Constant(_)
            | Self::Local(_)
            | Self::Captured(_)
            | Self::Item(_)
            | Self::Text(_)
            | Self::List(_)
            | Self::Tuple(_)
            | Self::Record { .. }
            | Self::Function { .. }
            | Self::Field(_)
            | Self::Call(_)
            | Self::Negate
            | Self::Not
            | Self::Arithmetic(_)
            | Self::Comparison(_)
            | Self::Begin(_)
            | Self::Keep(_)
            | Self::Back(_)
            | Self::Zip
            | Self::Contains
            | Self::Length
            | Self::DropBelow(_)
            | Self::Return
            | Self::Impossible(_) => self,
        }
    }
}
