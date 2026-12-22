use std::fmt;

use pleand_migrations::Operation;
use pleand_state::Address;

use crate::rows::Assigned;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Create,
    Update,
    Delete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Int(i64),
    Bool(bool),
    Secret(String),
    Thing(Assigned),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    Create {
        fields: Vec<(String, Value)>,
    },
    Update {
        thing: Assigned,
        fields: Vec<(String, Value)>,
    },
    Delete {
        thing: Assigned,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub address: Address,
    pub ty: String,
    pub body: Body,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    CarriedOut(Assigned),
    NotThere,
    Refused(String),
    NotKnown,
}

const CREATE: &str = "create";
const UPDATE: &str = "update";
const DELETE: &str = "delete";

impl Kind {
    pub(crate) fn of(operation: &Operation) -> Option<Self> {
        match operation {
            Operation::Create(_) => Some(Self::Create),
            Operation::Update { .. } => Some(Self::Update),
            Operation::Delete(_) => Some(Self::Delete),
            Operation::Rename { .. } => None,
        }
    }

    pub(crate) fn read(text: &str) -> Option<Self> {
        match text {
            CREATE => Some(Self::Create),
            UPDATE => Some(Self::Update),
            DELETE => Some(Self::Delete),
            _ => None,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Create => CREATE,
            Self::Update => UPDATE,
            Self::Delete => DELETE,
        })
    }
}

impl Request {
    #[must_use]
    pub fn kind(&self) -> Kind {
        match self.body {
            Body::Create { .. } => Kind::Create,
            Body::Update { .. } => Kind::Update,
            Body::Delete { .. } => Kind::Delete,
        }
    }
}
