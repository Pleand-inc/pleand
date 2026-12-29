use std::fmt;

use pleand_state::Address;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rename {
    pub from: Address,
    pub to: Address,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answers {
    pub renames: Vec<Rename>,
    pub no_other_rename: bool,
    pub deletions: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Questions {
    pub renames: Vec<Rename>,
    pub deletions: Vec<Address>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Open {
    Refused(Vec<RefusedRename>),
    Questions(Questions),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefusedRename {
    pub rename: Rename,
    pub why: WhyRefused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhyRefused {
    OldIsStillManaged,
    OldIsNotHeld,
    NewIsHeldAlready,
    NewIsNotManaged,
    OtherBlock,
    OtherType { old: String, new: String },
    OldTwice,
    NewTwice,
}

impl fmt::Display for RefusedRename {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Rename { from, to } = &self.rename;
        write!(formatter, "`{from}` cannot be renamed to `{to}`: ")?;
        match &self.why {
            WhyRefused::OldIsStillManaged => {
                write!(formatter, "the project still manages `{from}`")
            }
            WhyRefused::OldIsNotHeld => write!(formatter, "no migration made `{from}`"),
            WhyRefused::NewIsHeldAlready => {
                write!(formatter, "`{to}` is there already and is no new address")
            }
            WhyRefused::NewIsNotManaged => {
                write!(formatter, "the project does not manage `{to}`")
            }
            WhyRefused::OtherBlock => formatter.write_str("a thing stays in its block"),
            WhyRefused::OtherType { old, new } => write!(
                formatter,
                "the first is a `{old}` and the second is a `{new}`"
            ),
            WhyRefused::OldTwice => write!(formatter, "`{from}` is renamed twice"),
            WhyRefused::NewTwice => write!(formatter, "two things are renamed to `{to}`"),
        }
    }
}
