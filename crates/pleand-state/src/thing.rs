use std::fmt;

use pleand_evaluation::{Value, Values};
use pleand_syntax::written_text;

const LONGEST_TEXT: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    pub target: String,
    pub name: String,
}

impl fmt::Display for Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.target, self.name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldOfAThing {
    Text(String),
    Int(i64),
    Secret(String),
    Reference(Address),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thing {
    pub address: Address,
    pub provider: String,
    pub ty: String,
    pub fields: Vec<(String, FieldOfAThing)>,
}

pub(crate) fn provider_and_type(name: &str) -> (&str, &str) {
    name.split_once("::").unwrap_or(("", name))
}

pub(crate) fn provider_of(values: &Values, value: Value) -> String {
    let Value::Record { ty, start } = value else {
        return String::new();
    };
    let (name, _) = values.record(ty, start);
    provider_and_type(name).0.to_owned()
}

fn shortened(text: &str) -> String {
    let first: String = text.chars().take(LONGEST_TEXT).collect();
    if first.len() == text.len() {
        return written_text(text);
    }
    written_text(&format!("{first}…"))
}

fn value_in_short(values: &Values, value: Value) -> String {
    match value {
        Value::Text(text) => shortened(values.text(text)),
        Value::Int(number) => number.to_string(),
        Value::Secret(name) => format!("secret({})", written_text(values.text(name))),
        Value::Record { ty, start } => {
            let (name, _) = values.record(ty, start);
            format!("{} {{ … }}", provider_and_type(name).1)
        }
        Value::Decimal(_)
        | Value::Bool(_)
        | Value::List(_)
        | Value::Tuple(_)
        | Value::Variant { .. }
        | Value::Function { .. }
        | Value::Records(_)
        | Value::Later { .. }
        | Value::LeftOut => "…".to_owned(),
    }
}

pub(crate) fn thing_in_short(values: &Values, ty: usize, start: usize) -> String {
    let (name, fields) = values.record(ty, start);
    let fields: Vec<String> = fields
        .into_iter()
        .map(|(field, value)| format!(" {field}: {}", value_in_short(values, value)))
        .collect();
    format!("{} {{{} }}", provider_and_type(name).1, fields.join(","))
}
