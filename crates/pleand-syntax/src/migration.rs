use crate::fault::Fault;
use crate::lexer::tokens_of_plain_values;
use crate::parser::Parser;
use crate::snapshot::{name_at, WrittenAddress, WrittenField, WrittenValue};
use crate::tree::{Name, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenMigration {
    pub name: Name,
    pub after: Name,
    pub operations: Vec<WrittenOperation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenOperation {
    pub word: Span,
    pub kind: KindOfAnOperation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KindOfAnOperation {
    Rename {
        from: WrittenAddress,
        to: WrittenAddress,
    },
    Create(WrittenContent),
    Update {
        address: WrittenAddress,
        changes: Vec<WrittenChange>,
    },
    Delete(WrittenContent),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenContent {
    pub address: WrittenAddress,
    pub ty: Name,
    pub fields: Vec<WrittenField>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenChange {
    pub field: String,
    pub before: Option<WrittenValue>,
    pub after: Option<WrittenValue>,
}

pub fn read_migration(bytes: &[u8]) -> Result<WrittenMigration, Fault> {
    let text = std::str::from_utf8(bytes).map_err(Fault::NotUtf8)?;
    let mut parser = Parser::new(tokens_of_plain_values(text));
    Ok(WrittenMigration {
        name: name_at(text, parser.first_line_of_a_migration()?),
        after: name_at(text, parser.second_line_of_a_migration()?),
        operations: parser.written_operations()?,
    })
}
