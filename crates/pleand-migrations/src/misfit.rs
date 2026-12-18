use std::fmt;

use pleand_state::{Address, FieldOfAThing};

use crate::operation::written_side;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Misfit {
    AddressIsTaken(Address),
    NothingIsThere(Address),
    ReferenceToNothing(Address),
    StillReferredTo {
        address: Address,
        by: Option<Address>,
    },
    OtherType {
        address: Address,
        held: String,
        given: String,
    },
    OtherValue(Box<OtherValue>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherValue {
    pub address: Address,
    pub field: String,
    pub held: Option<FieldOfAThing>,
    pub given: Option<FieldOfAThing>,
}

impl fmt::Display for Misfit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AddressIsTaken(address) => {
                write!(formatter, "`{address}` is taken by another thing")
            }
            Self::NothingIsThere(address) => write!(formatter, "nothing is at `{address}`"),
            Self::ReferenceToNothing(address) => {
                write!(formatter, "a field refers to `{address}`, where nothing is")
            }
            Self::StillReferredTo {
                address,
                by: Some(other),
            } => write!(formatter, "`{other}` still refers to `{address}`"),
            Self::StillReferredTo { address, by: None } => {
                write!(formatter, "another thing still refers to `{address}`")
            }
            Self::OtherType {
                address,
                held,
                given,
            } => write!(formatter, "`{address}` is a `{held}`, and not a `{given}`"),
            Self::OtherValue(other) => write!(
                formatter,
                "the field `{}` of `{}` is `{}`, and not `{}`",
                other.field,
                other.address,
                written_side(other.held.as_ref()),
                written_side(other.given.as_ref())
            ),
        }
    }
}
