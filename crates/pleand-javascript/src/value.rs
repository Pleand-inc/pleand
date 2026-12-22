use std::collections::BTreeMap;

use pleand_state::FieldOfAThing;
use serde::Serialize;

pub type Fields = BTreeMap<String, Value>;

#[derive(Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Value {
    Text(String),
    Int(String),
    Bool(bool),
    Secret(String),
    Reference(String),
}

pub fn value_of(field: &FieldOfAThing) -> Value {
    match field {
        FieldOfAThing::Text(text) => Value::Text(text.clone()),
        FieldOfAThing::Int(number) => Value::Int(number.to_string()),
        FieldOfAThing::Bool(value) => Value::Bool(*value),
        FieldOfAThing::Secret(name) => Value::Secret(name.clone()),
        FieldOfAThing::Reference(address) => Value::Reference(address.to_string()),
    }
}

pub fn fields_of(fields: &[(String, FieldOfAThing)]) -> Fields {
    fields
        .iter()
        .map(|(name, field)| (name.clone(), value_of(field)))
        .collect()
}
