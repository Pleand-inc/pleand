use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use pleand_state::Address;
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::request::Value;
use crate::rows::{is_kept, Assigned, Part};

const THE_WHOLE: &str = "the whole";

const HOLDS_A_NULL_CHARACTER: &str = "it holds the character U+0000";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Found {
    Int(i64),
    Bool(bool),
    Text(String),
    Thing(Assigned),
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThingToRead {
    pub address: Address,
    pub assigned: Assigned,
    pub fields: BTreeSet<String>,
    pub wants_the_whole: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhatToRead {
    pub target: String,
    pub ty: String,
    pub things: Vec<ThingToRead>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThingOfTheService {
    pub fields: BTreeMap<String, Found>,
    pub whole: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerOfAReading {
    Things(Vec<Option<ThingOfTheService>>),
    Refused(String),
    NotKnown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhyNotRead {
    Refused(String),
    NotKnown,
    OtherCount {
        asked: usize,
        given: usize,
    },
    Lacks {
        address: Address,
        part: String,
    },
    NotKept {
        address: Address,
        part: String,
        reason: String,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct ThingRead {
    pub(crate) fields: BTreeMap<String, Found>,
    pub(crate) whole: Option<Box<RawValue>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PartOfAWhole {
    Text(String),
    List(Vec<PartOfAWhole>),
    Fields(BTreeMap<String, PartOfAWhole>),
    Other(IgnoredAny),
}

impl PartOfAWhole {
    fn is_kept(&self) -> bool {
        match self {
            Self::Text(text) => is_kept(text),
            Self::List(parts) => parts.iter().all(Self::is_kept),
            Self::Fields(fields) => fields
                .iter()
                .all(|(name, part)| is_kept(name) && part.is_kept()),
            Self::Other(_) => true,
        }
    }
}

fn whole_that_is_kept(text: String) -> Result<Box<RawValue>, String> {
    let parts: PartOfAWhole = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    if !parts.is_kept() {
        return Err(HOLDS_A_NULL_CHARACTER.to_owned());
    }
    RawValue::from_string(text).map_err(|error| error.to_string())
}

impl Found {
    pub(crate) fn of(value: &Value) -> Option<Self> {
        match value {
            Value::Text(text) => Some(Self::Text(text.clone())),
            Value::Int(number) => Some(Self::Int(*number)),
            Value::Bool(value) => Some(Self::Bool(*value)),
            Value::Thing(assigned) => Some(Self::Thing(assigned.clone())),
            Value::Secret(_) => None,
        }
    }

    fn is_kept(&self) -> bool {
        match self {
            Self::Text(text) => is_kept(text),
            Self::Int(_) | Self::Bool(_) | Self::Thing(_) | Self::Empty => true,
        }
    }
}

impl ThingToRead {
    fn read(&self, thing: ThingOfTheService) -> Result<ThingRead, WhyNotRead> {
        let mut fields = BTreeMap::new();
        for name in &self.fields {
            let found = thing.fields.get(name).ok_or_else(|| WhyNotRead::Lacks {
                address: self.address.clone(),
                part: format!("`{name}`"),
            })?;
            if !found.is_kept() {
                return Err(WhyNotRead::NotKept {
                    address: self.address.clone(),
                    part: format!("`{name}`"),
                    reason: HOLDS_A_NULL_CHARACTER.to_owned(),
                });
            }
            fields.insert(name.clone(), found.clone());
        }
        Ok(ThingRead {
            fields,
            whole: self.read_whole(thing.whole)?,
        })
    }

    fn read_whole(&self, whole: Option<String>) -> Result<Option<Box<RawValue>>, WhyNotRead> {
        if !self.wants_the_whole {
            return Ok(None);
        }
        let text = whole.ok_or_else(|| WhyNotRead::Lacks {
            address: self.address.clone(),
            part: THE_WHOLE.to_owned(),
        })?;
        let kept = whole_that_is_kept(text).map_err(|reason| WhyNotRead::NotKept {
            address: self.address.clone(),
            part: THE_WHOLE.to_owned(),
            reason,
        })?;
        Ok(Some(kept))
    }
}

impl WhatToRead {
    pub(crate) fn read(
        &self,
        answer: AnswerOfAReading,
    ) -> Result<Vec<Option<ThingRead>>, WhyNotRead> {
        let given = match answer {
            AnswerOfAReading::Things(things) => things,
            AnswerOfAReading::Refused(words) => return Err(WhyNotRead::Refused(words)),
            AnswerOfAReading::NotKnown => return Err(WhyNotRead::NotKnown),
        };
        if given.len() != self.things.len() {
            return Err(WhyNotRead::OtherCount {
                asked: self.things.len(),
                given: given.len(),
            });
        }
        self.things
            .iter()
            .zip(given)
            .map(|(asked, given)| given.map(|thing| asked.read(thing)).transpose())
            .collect()
    }
}

impl fmt::Display for Found {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("nothing"),
            Self::Int(number) => write!(formatter, "{number}"),
            Self::Bool(value) => write!(formatter, "{value}"),
            Self::Text(text) => write!(formatter, "{text:?}"),
            Self::Thing(Assigned(parts)) => {
                let parts: Vec<String> = parts
                    .iter()
                    .map(|(name, part)| match part {
                        Part::Int(number) => format!("{name}: {number}"),
                        Part::Text(text) => format!("{name}: {text:?}"),
                    })
                    .collect();
                write!(formatter, "{{ {} }}", parts.join(", "))
            }
        }
    }
}

impl fmt::Display for WhyNotRead {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(words) => write!(formatter, "the service refused it: {words}"),
            Self::NotKnown => formatter.write_str("the service gave no answer"),
            Self::OtherCount { asked, given } => write!(
                formatter,
                "the answer holds {given} things, and {asked} were asked for"
            ),
            Self::Lacks { address, part } => {
                write!(formatter, "the answer lacks {part} of `{address}`")
            }
            Self::NotKept {
                address,
                part,
                reason,
            } => write!(
                formatter,
                "the records cannot keep {part} of `{address}`: {reason}"
            ),
        }
    }
}
