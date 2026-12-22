use pleand_state::{Address, FieldOfAThing};
use pleand_syntax::{
    read_migration, KindOfAnOperation, Span, WrittenAddress, WrittenContent, WrittenValue,
};

use crate::folder::Problem;
use crate::operation::{Change, Operation, ThingOfAMigration, NO_MIGRATION};

pub(crate) struct OperationInAFile {
    pub(crate) operation: Operation,
    pub(crate) word: Span,
}

pub(crate) fn address_of(written: &WrittenAddress) -> Address {
    Address {
        target: written.target.clone(),
        name: written.name.clone(),
    }
}

pub(crate) fn value_of(written: WrittenValue) -> FieldOfAThing {
    match written {
        WrittenValue::Text(text) => FieldOfAThing::Text(text),
        WrittenValue::Int(number) => FieldOfAThing::Int(number),
        WrittenValue::Bool(value) => FieldOfAThing::Bool(value),
        WrittenValue::Secret(name) => FieldOfAThing::Secret(name),
        WrittenValue::Reference(address) => FieldOfAThing::Reference(address_of(&address)),
    }
}

fn thing_of(written: WrittenContent) -> ThingOfAMigration {
    ThingOfAMigration {
        address: address_of(&written.address),
        ty: written.ty.text,
        fields: written
            .fields
            .into_iter()
            .map(|field| (field.name, value_of(field.value)))
            .collect(),
    }
}

fn operation_of(written: KindOfAnOperation) -> Operation {
    match written {
        KindOfAnOperation::Rename { from, to } => Operation::Rename {
            from: address_of(&from),
            to: address_of(&to),
        },
        KindOfAnOperation::Create(content) => Operation::Create(thing_of(content)),
        KindOfAnOperation::Update { address, changes } => Operation::Update {
            address: address_of(&address),
            changes: changes
                .into_iter()
                .map(|change| Change {
                    field: change.field,
                    before: change.before.map(value_of),
                    after: change.after.map(value_of),
                })
                .collect(),
        },
        KindOfAnOperation::Delete(content) => Operation::Delete(thing_of(content)),
    }
}

pub(crate) fn operations_in(
    bytes: &[u8],
    name: &str,
    last: Option<&str>,
) -> Result<Vec<OperationInAFile>, Problem> {
    let migration = read_migration(bytes).map_err(Problem::Text)?;
    if migration.name.text != name {
        return Err(Problem::OtherName {
            named: migration.name.text,
            span: migration.name.span,
        });
    }
    let before = last.unwrap_or(NO_MIGRATION);
    if migration.after.text != before {
        return Err(Problem::AfterAnother {
            before: before.to_owned(),
            span: migration.after.span,
        });
    }
    Ok(migration
        .operations
        .into_iter()
        .map(|operation| OperationInAFile {
            operation: operation_of(operation.kind),
            word: operation.word,
        })
        .collect())
}
