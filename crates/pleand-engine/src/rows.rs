use std::collections::BTreeMap;

use pleand_state::{Address, FieldOfAThing};
use serde::{Deserialize, Serialize, Serializer};

use crate::request::Value;
use crate::there::WhatWasThere;

const NULL_CHARACTER: char = '\0';

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Part {
    Int(i64),
    Text(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assigned(pub BTreeMap<String, Part>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub(crate) enum FieldInARow {
    Int(i64),
    Bool(bool),
    Text(String),
    Secret { secret: String },
    Thing(Assigned),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum FieldOfATarget {
    Int(i64),
    Bool(bool),
    Text(String),
    Secret { secret: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct TargetRow {
    pub(crate) name: String,
    pub(crate) provider: String,
    #[serde(rename = "type")]
    pub(crate) ty: String,
    pub(crate) fields: BTreeMap<String, FieldOfATarget>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct MigrationRow {
    pub(crate) name: String,
    pub(crate) place: usize,
    pub(crate) hash: String,
    pub(crate) is_carried_out: bool,
}

fn in_writing<S: Serializer>(address: &Address, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(address)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct ThingRow {
    pub(crate) made_in: String,
    #[serde(serialize_with = "in_writing")]
    pub(crate) made_at: Address,
    #[serde(serialize_with = "in_writing")]
    pub(crate) address: Address,
    pub(crate) provider: String,
    #[serde(rename = "type")]
    pub(crate) ty: String,
    pub(crate) fields: BTreeMap<String, FieldInARow>,
    pub(crate) assigned: Assigned,
    pub(crate) after: String,
    pub(crate) is_there: bool,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct RequestRow {
    pub(crate) made_in: String,
    #[serde(serialize_with = "in_writing")]
    pub(crate) made_at: Address,
    #[serde(serialize_with = "in_writing")]
    pub(crate) address: Address,
    pub(crate) kind: String,
    pub(crate) after: String,
    pub(crate) there: WhatWasThere,
}

pub(crate) fn is_kept(text: &str) -> bool {
    !text.contains(NULL_CHARACTER)
}

impl MigrationRow {
    pub(crate) fn carried_out(self) -> Self {
        Self {
            is_carried_out: true,
            ..self
        }
    }
}

impl From<Value> for FieldInARow {
    fn from(value: Value) -> Self {
        match value {
            Value::Int(number) => Self::Int(number),
            Value::Bool(value) => Self::Bool(value),
            Value::Text(text) => Self::Text(text),
            Value::Secret(secret) => Self::Secret { secret },
            Value::Thing(assigned) => Self::Thing(assigned),
        }
    }
}

impl FieldOfATarget {
    pub(crate) fn of(field: &FieldOfAThing) -> Option<Self> {
        match field {
            FieldOfAThing::Int(number) => Some(Self::Int(*number)),
            FieldOfAThing::Bool(value) => Some(Self::Bool(*value)),
            FieldOfAThing::Text(text) => Some(Self::Text(text.clone())),
            FieldOfAThing::Secret(name) => Some(Self::Secret {
                secret: name.clone(),
            }),
            FieldOfAThing::Reference(_) => None,
        }
    }
}
