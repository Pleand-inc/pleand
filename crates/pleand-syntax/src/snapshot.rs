use crate::fault::Fault;
use crate::lexer::tokens_of_plain_values;
use crate::parser::Parser;
use crate::tree::{Name, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub migration: Name,
    pub things: Vec<WrittenThing>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenThing {
    pub address: WrittenAddress,
    pub provider: Name,
    pub ty: Name,
    pub fields: Vec<WrittenField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenAddress {
    pub target: String,
    pub name: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenField {
    pub name: String,
    pub value: WrittenValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WrittenValue {
    Text(String),
    Int(i64),
    Bool(bool),
    Secret(String),
    Reference(WrittenAddress),
}

pub(crate) fn name_at(text: &str, span: Span) -> Name {
    Name {
        text: text
            .get(span.start..span.end)
            .unwrap_or_default()
            .to_owned(),
        span,
    }
}

pub fn read_snapshot(bytes: &[u8]) -> Result<Snapshot, Fault> {
    let text = std::str::from_utf8(bytes).map_err(Fault::NotUtf8)?;
    let mut parser = Parser::new(tokens_of_plain_values(text));
    Ok(Snapshot {
        migration: name_at(text, parser.first_line_of_a_snapshot()?),
        things: parser.written_things()?,
    })
}
