use std::fmt;

use pleand_state::Address;

use crate::plan::Origin;
use crate::starts::Starts;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationOfTheRecords {
    pub name: String,
    pub hash: String,
    pub is_carried_out: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThingOfTheRecords {
    pub origin: Origin,
    pub address: Address,
    pub after: String,
    pub is_there: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordsOfAnEnvironment {
    pub migrations: Vec<MigrationOfTheRecords>,
    pub things: Vec<ThingOfTheRecords>,
}

#[derive(Debug, Clone, Default)]
pub struct Standing {
    pub(crate) starts: Starts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordsDoNotFit {
    OtherText { migration: String },
    NotInTheFolder { migration: String },
    AfterAnother { migration: String, other: String },
    NoMigrationMakes { address: Address },
    NoRowOf { address: Address },
    IsGone { address: Address, after: String },
    IsThere { address: Address, after: String },
}

impl Standing {
    #[must_use]
    pub fn count_of_the_things_ahead(&self) -> usize {
        self.starts.count_of_the_ahead()
    }
}

impl fmt::Display for RecordsDoNotFit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OtherText { migration } => write!(
                formatter,
                "`{migration}` was carried out with other text than the folder has"
            ),
            Self::NotInTheFolder { migration } => write!(
                formatter,
                "the environment has `{migration}` and the folder does not"
            ),
            Self::AfterAnother { migration, other } => write!(
                formatter,
                "the environment has `{migration}` and lacks `{other}`, which stands before it in the folder"
            ),
            Self::NoMigrationMakes { address } => write!(
                formatter,
                "the records hold `{address}`, which none of their migrations makes"
            ),
            Self::NoRowOf { address } => write!(
                formatter,
                "the records lack `{address}`, which their migrations make"
            ),
            Self::IsGone { address, after } => write!(
                formatter,
                "the records say that `{address}` is there, and after `{after}` it is gone"
            ),
            Self::IsThere { address, after } => write!(
                formatter,
                "the records say that `{address}` is gone, and after `{after}` it is there"
            ),
        }
    }
}
