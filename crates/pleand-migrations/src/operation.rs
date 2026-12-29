use std::fmt;

use pleand_state::{Address, FieldOfAThing, Thing};
use pleand_syntax::written_text;

pub(crate) const NO_MIGRATION: &str = "nothing";

const NOT_MANAGED: &str = "unmanaged";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThingOfAMigration {
    pub address: Address,
    pub ty: String,
    pub fields: Vec<(String, FieldOfAThing)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub field: String,
    pub before: Option<FieldOfAThing>,
    pub after: Option<FieldOfAThing>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Rename {
        from: Address,
        to: Address,
    },
    Create(ThingOfAMigration),
    Update {
        address: Address,
        changes: Vec<Change>,
    },
    Delete(ThingOfAMigration),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migration {
    pub name: String,
    pub operations: Vec<Operation>,
}

impl From<&Thing> for ThingOfAMigration {
    fn from(thing: &Thing) -> Self {
        Self {
            address: thing.address.clone(),
            ty: thing.ty.clone(),
            fields: thing.fields.clone(),
        }
    }
}

impl fmt::Display for ThingOfAMigration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields = written_fields(&self.fields);
        write!(formatter, "{} {} {fields}", self.address, self.ty)
    }
}

impl Operation {
    #[must_use]
    pub fn is_sent(&self) -> bool {
        match self {
            Self::Rename { .. } => false,
            Self::Create(_) | Self::Delete(_) => true,
            Self::Update { changes, .. } => changes.iter().any(|change| change.after.is_some()),
        }
    }
}

fn written_value(field: &FieldOfAThing) -> String {
    match field {
        FieldOfAThing::Text(text) => written_text(text),
        FieldOfAThing::Int(number) => number.to_string(),
        FieldOfAThing::Bool(value) => value.to_string(),
        FieldOfAThing::Secret(name) => format!("secret({})", written_text(name)),
        FieldOfAThing::Reference(address) => address.to_string(),
    }
}

fn between_braces(parts: &[String]) -> String {
    if parts.is_empty() {
        return String::from("{ }");
    }
    format!("{{ {} }}", parts.join(", "))
}

pub(crate) fn written_fields(fields: &[(String, FieldOfAThing)]) -> String {
    let fields: Vec<String> = fields
        .iter()
        .map(|(name, field)| format!("{name}: {}", written_value(field)))
        .collect();
    between_braces(&fields)
}

pub(crate) fn written_side(side: Option<&FieldOfAThing>) -> String {
    side.map_or_else(|| NOT_MANAGED.to_owned(), written_value)
}

fn written_changes(changes: &[Change]) -> String {
    let changes: Vec<String> = changes
        .iter()
        .map(|change| {
            format!(
                "{}: {} => {}",
                change.field,
                written_side(change.before.as_ref()),
                written_side(change.after.as_ref())
            )
        })
        .collect();
    between_braces(&changes)
}

impl fmt::Display for Operation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rename { from, to } => write!(formatter, "rename {from} => {to}"),
            Self::Create(thing) => write!(formatter, "create {thing}"),
            Self::Update { address, changes } => {
                write!(formatter, "update {address} {}", written_changes(changes))
            }
            Self::Delete(thing) => write!(formatter, "delete {thing}"),
        }
    }
}

impl Migration {
    pub(crate) fn written_after(&self, last: Option<&str>) -> String {
        let mut lines = vec![
            format!("migration {}", self.name),
            format!("after {}", last.unwrap_or(NO_MIGRATION)),
            String::new(),
        ];
        lines.extend(self.operations.iter().map(ToString::to_string));
        lines.push(String::new());
        lines.join("\n")
    }
}
