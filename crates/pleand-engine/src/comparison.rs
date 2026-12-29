use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

use pleand_migrations::Origin;
use pleand_state::{Address, OnDrift};

use crate::failure::Failure;
use crate::reading::{Found, ThingRead, ThingToRead, WhatToRead};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Difference {
    Value {
        address: Address,
        field: String,
        written: Found,
        found: Found,
    },
    Gone {
        address: Address,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct Group {
    pub(crate) what: WhatToRead,
    pub(crate) origins: Vec<Origin>,
}

pub(crate) struct FieldToCompare {
    pub(crate) name: String,
    pub(crate) written: Found,
    pub(crate) wanted: Option<Found>,
}

#[derive(Default)]
pub(crate) struct ManagedThing {
    pub(crate) is_there_in_the_end: bool,
    pub(crate) fields: Vec<FieldToCompare>,
}

#[derive(Default)]
pub(crate) struct Comparison {
    pub(crate) left: VecDeque<Group>,
    differences: Vec<(Origin, Difference)>,
}

impl Difference {
    fn address(&self) -> &Address {
        match self {
            Self::Value { address, .. } | Self::Gone { address } => address,
        }
    }

    fn field(&self) -> Option<&String> {
        match self {
            Self::Value { field, .. } => Some(field),
            Self::Gone { .. } => None,
        }
    }
}

impl Group {
    pub(crate) fn of((target, ty): &(String, String), things: Vec<(Origin, ThingToRead)>) -> Self {
        let (origins, things) = things.into_iter().unzip();
        Self {
            what: WhatToRead {
                target: target.clone(),
                ty: ty.clone(),
                things,
            },
            origins,
        }
    }

    pub(crate) fn names_no_field(&self) -> bool {
        self.what.things.iter().all(|thing| thing.fields.is_empty())
    }
}

impl ManagedThing {
    pub(crate) fn differences_from(
        &self,
        address: &Address,
        read: Option<&ThingRead>,
    ) -> Vec<Difference> {
        let Some(read) = read else {
            let gone = Difference::Gone {
                address: address.clone(),
            };
            return self
                .is_there_in_the_end
                .then_some(gone)
                .into_iter()
                .collect();
        };
        self.fields
            .iter()
            .filter_map(|field| Some((field, read.fields.get(&field.name)?)))
            .filter(|(field, found)| {
                **found != field.written && Some(*found) != field.wanted.as_ref()
            })
            .map(|(field, found)| Difference::Value {
                address: address.clone(),
                field: field.name.clone(),
                written: field.written.clone(),
                found: found.clone(),
            })
            .collect()
    }
}

impl Comparison {
    pub(crate) fn takes(&mut self, thing: &Origin, differences: Vec<Difference>) {
        let differences = differences.into_iter();
        self.differences
            .extend(differences.map(|difference| (thing.clone(), difference)));
    }

    pub(crate) fn fields_to_write_back(
        self,
        on_drift: OnDrift,
    ) -> Result<BTreeMap<Origin, BTreeSet<String>>, Failure> {
        let mut fields: BTreeMap<Origin, BTreeSet<String>> = BTreeMap::new();
        let mut told = Vec::new();
        for (thing, difference) in self.differences {
            match (on_drift, difference.field()) {
                (OnDrift::Revert, Some(field)) => {
                    fields.entry(thing).or_default().insert(field.clone());
                }
                (OnDrift::Fail | OnDrift::Ignore, _) | (OnDrift::Revert, None) => {
                    told.push(difference);
                }
            }
        }
        if told.is_empty() {
            return Ok(fields);
        }
        told.sort_by(|one, other| one.address().cmp(other.address()));
        Err(Failure::Differs(told))
    }
}

impl fmt::Display for Difference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Value {
                address,
                field,
                written,
                found,
            } => write!(
                formatter,
                "{address} {field}: the tool wrote {written}, and the service has {found}"
            ),
            Self::Gone { address } => {
                write!(formatter, "{address}: the service has no such thing")
            }
        }
    }
}
