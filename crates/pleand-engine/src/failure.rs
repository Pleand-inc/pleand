use std::fmt;

use pleand_migrations::RecordsDoNotFit;
use pleand_state::Address;

use crate::comparison::Difference;
use crate::reading::WhyNotRead;
use crate::request::Kind;
use crate::store::Reason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DifferenceOfATarget {
    Provider {
        held: String,
        named: String,
    },
    Type {
        held: String,
        named: String,
    },
    Field {
        field: String,
        held: Option<String>,
        named: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusedRecords {
    OfAnotherProgram,
    InAnotherForm {
        held: i64,
        known: i64,
    },
    OfAnotherEnvironment {
        held: String,
        named: String,
    },
    DoNotFit(RecordsDoNotFit),
    OfAnotherTarget {
        target: String,
        difference: DifferenceOfATarget,
    },
    WithoutATarget {
        environment: String,
        target: String,
    },
    NotRead {
        row: String,
        reason: String,
    },
    NullCharacter {
        place: String,
        field: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhatBecameOfIt {
    CarriedOut,
    Refused,
    NotKnown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastRequest {
    pub address: Address,
    pub kind: Kind,
    pub what_became_of_it: WhatBecameOfIt,
}

#[derive(Debug)]
pub enum Failure {
    Records(RefusedRecords),
    RecordsNotRead(Reason),
    RecordsLost {
        reason: Reason,
        last: Option<LastRequest>,
    },
    AnotherRunIsAtWork,
    AnotherRunTookOver,
    Refused {
        address: Address,
        kind: Kind,
        words: String,
    },
    NotKnown {
        address: Address,
        kind: Kind,
    },
    MoreThanOneFits {
        address: Address,
        count: usize,
    },
    Differs(Vec<Difference>),
    NotRead {
        target: String,
        ty: String,
        why: Box<WhyNotRead>,
    },
}

impl RefusedRecords {
    pub(crate) fn not_read(row: &impl fmt::Display, reason: &impl fmt::Display) -> Self {
        Self::NotRead {
            row: row.to_string(),
            reason: reason.to_string(),
        }
    }
}

impl From<RefusedRecords> for Failure {
    fn from(refused: RefusedRecords) -> Self {
        Self::Records(refused)
    }
}

impl From<RecordsDoNotFit> for Failure {
    fn from(fault: RecordsDoNotFit) -> Self {
        Self::Records(RefusedRecords::DoNotFit(fault))
    }
}

fn side(value: Option<&String>) -> String {
    value.map_or_else(|| String::from("nothing"), |value| format!("`{value}`"))
}

impl fmt::Display for DifferenceOfATarget {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Provider { held, named } => write!(
                formatter,
                "the provider `{held}`, and the environment names `{named}`"
            ),
            Self::Type { held, named } => write!(
                formatter,
                "the type `{held}`, and the environment names `{named}`"
            ),
            Self::Field { field, held, named } => write!(
                formatter,
                "{} as its `{field}`, and the environment names {}",
                side(held.as_ref()),
                side(named.as_ref())
            ),
        }
    }
}

impl fmt::Display for RefusedRecords {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OfAnotherProgram => formatter.write_str(
                "the database has a schema `pleand` that holds no records of this tool",
            ),
            Self::InAnotherForm { held, known } => write!(
                formatter,
                "the records have the form {held}, and this version of the tool knows the form {known}"
            ),
            Self::OfAnotherEnvironment { held, named } => write!(
                formatter,
                "the records are those of the environment `{held}` and not of `{named}`"
            ),
            Self::DoNotFit(fault) => write!(formatter, "{fault}"),
            Self::OfAnotherTarget { target, difference } => write!(
                formatter,
                "the target `{target}` is another account: the records hold {difference}"
            ),
            Self::WithoutATarget {
                environment,
                target,
            } => write!(
                formatter,
                "the environment `{environment}` names no target `{target}`, and the migrations to carry out change things there"
            ),
            Self::NotRead { row, reason } => write!(
                formatter,
                "the row of `{row}` in the records is not as this tool writes it: {reason}"
            ),
            Self::NullCharacter { place, field } => write!(
                formatter,
                "the field `{field}` of `{place}` holds the character U+0000, which the records cannot keep"
            ),
        }
    }
}

impl fmt::Display for LastRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { address, kind, .. } = self;
        match self.what_became_of_it {
            WhatBecameOfIt::CarriedOut => write!(
                formatter,
                "The service carried out `{kind} {address}`, and the records do not hold it"
            ),
            WhatBecameOfIt::Refused => write!(
                formatter,
                "The service refused `{kind} {address}`, and the records do not hold that"
            ),
            WhatBecameOfIt::NotKnown => {
                write!(formatter, "`{kind} {address}` got no answer")
            }
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Records(refused) => write!(formatter, "{refused}"),
            Self::RecordsNotRead(reason) => {
                write!(formatter, "the records could not be read: {reason}")
            }
            Self::RecordsLost { reason, last } => {
                write!(formatter, "the records could not be written: {reason}")?;
                match last {
                    Some(last) => write!(
                        formatter,
                        ". {last}. The next run finds out what became of it"
                    ),
                    None => Ok(()),
                }
            }
            Self::AnotherRunIsAtWork => {
                formatter.write_str("another run is at work in this environment")
            }
            Self::AnotherRunTookOver => {
                formatter.write_str("another run has taken over this environment")
            }
            Self::Refused {
                address,
                kind,
                words,
            } => write!(formatter, "the service refused `{kind} {address}`: {words}"),
            Self::NotKnown { address, kind } => write!(
                formatter,
                "`{kind} {address}` got no answer, and it is not known what became of it. The next run finds out"
            ),
            Self::MoreThanOneFits { address, count } => write!(
                formatter,
                "the service has {count} things that fit `{address}`, whose making got no answer, and the records can take one. Delete those that are not wanted there, and start again"
            ),
            Self::Differs(differences) => {
                formatter.write_str("the service is not as the tool left it:")?;
                differences
                    .iter()
                    .try_for_each(|difference| write!(formatter, "\n  {difference}"))
            }
            Self::NotRead { target, ty, why } => {
                write!(formatter, "the things of the type `{ty}` in `{target}` could not be read: {why}")
            }
        }
    }
}
