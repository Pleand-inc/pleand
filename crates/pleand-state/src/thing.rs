use std::fmt;

use pleand_evaluation::{Value, Values};
use pleand_syntax::written_text;

use crate::held::{thing_of, Held, StoredThing};

const LONGEST_TEXT: usize = 40;
const NO_PROVIDER: &str = "a thing is of no provider";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Address {
    pub target: String,
    pub name: String,
}

impl fmt::Display for Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.target, self.name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FieldOfAThing {
    Text(String),
    Int(i64),
    Bool(bool),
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

pub(crate) fn provider_and_type(name: &str) -> Result<(&str, &str), &'static str> {
    name.split_once("::").ok_or(NO_PROVIDER)
}

pub(crate) fn provider_of(values: &Values, value: Value) -> Result<&str, &'static str> {
    let (provider, _) = provider_and_type(thing_of(value)?.type_in(values))?;
    Ok(provider)
}

fn shortened(text: &str) -> String {
    let first: String = text.chars().take(LONGEST_TEXT).collect();
    if first.len() == text.len() {
        return written_text(text);
    }
    written_text(&format!("{first}…"))
}

fn in_short(values: &Values, held: Held) -> Result<String, &'static str> {
    Ok(match held {
        Held::Text(text) => shortened(values.text(text)),
        Held::Int(number) => number.to_string(),
        Held::Bool(value) => value.to_string(),
        Held::Secret(name) => format!("secret({})", written_text(values.text(name))),
        Held::Thing(thing) => {
            format!("{} {{ … }}", provider_and_type(thing.type_in(values))?.1)
        }
    })
}

pub(crate) fn thing_in_short(values: &Values, thing: StoredThing) -> Result<String, &'static str> {
    let fields = thing
        .fields_in(values)?
        .into_iter()
        .map(|(name, held)| Ok(format!(" {name}: {}", in_short(values, held)?)))
        .collect::<Result<Vec<_>, _>>()?;
    let (_, ty) = provider_and_type(thing.type_in(values))?;
    Ok(format!("{ty} {{{} }}", fields.join(",")))
}
