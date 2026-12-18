#![cfg(test)]

use pleand_migrations::Operation;

pub fn with_the_fields_in_order(operation: &Operation) -> Operation {
    let mut operation = operation.clone();
    match &mut operation {
        Operation::Rename { .. } => {}
        Operation::Create(thing) | Operation::Delete(thing) => {
            thing.fields.sort_by(|(one, _), (other, _)| one.cmp(other));
        }
        Operation::Update { changes, .. } => {
            changes.sort_by(|one, other| one.field.cmp(&other.field));
        }
    }
    operation
}
